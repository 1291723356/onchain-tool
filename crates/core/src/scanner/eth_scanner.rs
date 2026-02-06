//! Ethereum 链扫描器 - 通过 WebSocket 实时监控 ETH 链上交易

use super::{ChainScanner, ScanEvent, ScannerConfig, ScannerStats};
use crate::scanner::smart_money_tracker::SmartMoneyTracker;
use crate::scanner::transaction_parser::TransactionParser;
use async_trait::async_trait;
use common::Chain;
use futures::{SinkExt, StreamExt};
use serde_json::{json, Value};
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::{broadcast, RwLock};
use tokio::time::sleep;
use tokio_tungstenite::{connect_async, tungstenite::Message};
use tracing::{debug, error, info, warn};

/// Uniswap V2 Swap 事件签名
const UNISWAP_V2_SWAP: &str = "0xd78ad95fa46c994b6551d0da85fc275fe613ce37657fb8d5e3d130840159d822";
/// Uniswap V3 Swap 事件签名
const UNISWAP_V3_SWAP: &str = "0xc42079f94a6350d7e6235f29174924f928cc2ac818eb64fed8004e115fbcca67";
/// PairCreated 事件签名 (Uniswap V2 Factory)
const PAIR_CREATED: &str = "0x0d3648bd0f6ba80134a33ba9275ac585d9d315f0ad8355cddefde31afa28d0e9";
/// PoolCreated 事件签名 (Uniswap V3 Factory)
const POOL_CREATED: &str = "0x783cca1c0412dd0d695e784568c96da2e9c22ff989357a2e8b1d9b2b4e6b7118";

/// Ethereum 扫描器
pub struct EthScanner {
    config: ScannerConfig,
    running: AtomicBool,
    stats: Arc<RwLock<ScannerStats>>,
    smart_money: Arc<RwLock<HashSet<String>>>,
    smart_money_tracker: Arc<SmartMoneyTracker>,
    tx_parser: Arc<TransactionParser>,
    start_time: Arc<RwLock<Option<Instant>>>,
}

impl EthScanner {
    pub fn new(config: ScannerConfig) -> Self {
        let smart_money = config.smart_money_addresses.clone();
        Self {
            config: config.clone(),
            running: AtomicBool::new(false),
            stats: Arc::new(RwLock::new(ScannerStats {
                chain: "ethereum".to_string(),
                ..Default::default()
            })),
            smart_money: Arc::new(RwLock::new(smart_money)),
            smart_money_tracker: Arc::new(SmartMoneyTracker::new(
                config.multi_buy_window_seconds,
                config.multi_buy_min_count,
            )),
            tx_parser: Arc::new(TransactionParser::new(Chain::Ethereum)),
            start_time: Arc::new(RwLock::new(None)),
        }
    }

    /// 连接 WebSocket 并开始监听
    async fn connect_and_listen(
        &self,
        event_tx: broadcast::Sender<ScanEvent>,
    ) -> anyhow::Result<()> {
        info!("Connecting to Ethereum WebSocket: {}", self.config.ws_url);

        let (ws_stream, _) = connect_async(&self.config.ws_url).await?;
        let (mut write, mut read) = ws_stream.split();

        // 订阅 pending transactions
        let subscribe_pending = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "eth_subscribe",
            "params": ["newPendingTransactions"]
        });

        // 订阅新区块
        let subscribe_blocks = json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "eth_subscribe",
            "params": ["newHeads"]
        });

        // 订阅日志 (Uniswap V2/V3 Swap 和 PairCreated 事件)
        let subscribe_logs = json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "eth_subscribe",
            "params": ["logs", {
                "topics": [
                    [
                        UNISWAP_V2_SWAP,
                        UNISWAP_V3_SWAP,
                        PAIR_CREATED,
                        POOL_CREATED
                    ]
                ]
            }]
        });

        write
            .send(Message::Text(subscribe_pending.to_string()))
            .await?;
        write
            .send(Message::Text(subscribe_blocks.to_string()))
            .await?;
        write
            .send(Message::Text(subscribe_logs.to_string()))
            .await?;

        info!("Ethereum WebSocket subscriptions sent");

        // 发送状态事件
        let _ = event_tx.send(ScanEvent::ScannerStatus {
            chain: Chain::Ethereum,
            status: "connected".to_string(),
            block_number: 0,
            message: "Connected to Ethereum WebSocket".to_string(),
        });

        // 处理消息
        while self.running.load(Ordering::Relaxed) {
            tokio::select! {
                msg = read.next() => {
                    match msg {
                        Some(Ok(Message::Text(text))) => {
                            if let Err(e) = self.handle_message(&text, &event_tx).await {
                                warn!("Error handling message: {}", e);
                                let mut stats = self.stats.write().await;
                                stats.errors += 1;
                                stats.last_error = Some(e.to_string());
                            }
                        }
                        Some(Ok(Message::Ping(data))) => {
                            let _ = write.send(Message::Pong(data)).await;
                        }
                        Some(Err(e)) => {
                            error!("WebSocket error: {}", e);
                            break;
                        }
                        None => {
                            warn!("WebSocket connection closed");
                            break;
                        }
                        _ => {}
                    }
                }
                _ = sleep(Duration::from_secs(30)) => {
                    // 发送心跳
                    let ping = json!({"jsonrpc": "2.0", "id": 999, "method": "net_version", "params": []});
                    if write.send(Message::Text(ping.to_string())).await.is_err() {
                        break;
                    }
                }
            }
        }

        Ok(())
    }

    /// 处理 WebSocket 消息
    async fn handle_message(
        &self,
        text: &str,
        event_tx: &broadcast::Sender<ScanEvent>,
    ) -> anyhow::Result<()> {
        let msg: Value = serde_json::from_str(text)?;

        // 检查是否是订阅结果
        if msg.get("method") == Some(&json!("eth_subscription")) {
            if let Some(params) = msg.get("params") {
                let subscription = params.get("subscription").and_then(|s| s.as_str());
                let result = params.get("result");

                if let (Some(_sub), Some(result)) = (subscription, result) {
                    // 判断消息类型
                    if result.get("hash").is_some() && result.get("parentHash").is_some() {
                        // 新区块
                        self.handle_new_block(result, event_tx).await?;
                    } else if result.is_string() {
                        // Pending transaction hash
                        let tx_hash = result.as_str().unwrap();
                        self.handle_pending_tx(tx_hash, event_tx).await?;
                    } else if result.get("topics").is_some() {
                        // Log 事件
                        self.handle_log_event(result, event_tx).await?;
                    }
                }
            }
        }

        Ok(())
    }

    /// 处理新区块
    async fn handle_new_block(
        &self,
        block: &Value,
        event_tx: &broadcast::Sender<ScanEvent>,
    ) -> anyhow::Result<()> {
        let block_number = block
            .get("number")
            .and_then(|n| n.as_str())
            .and_then(|s| u64::from_str_radix(s.trim_start_matches("0x"), 16).ok())
            .unwrap_or(0);

        let mut stats = self.stats.write().await;
        stats.current_block = block_number;
        drop(stats);

        debug!("New Ethereum block: {}", block_number);

        // 检查是否有多聪明钱同时买入的情况
        let multi_buys = self.smart_money_tracker.check_multi_buys().await;
        for event in multi_buys {
            let _ = event_tx.send(event);
        }

        Ok(())
    }

    /// 处理 pending 交易
    async fn handle_pending_tx(
        &self,
        tx_hash: &str,
        event_tx: &broadcast::Sender<ScanEvent>,
    ) -> anyhow::Result<()> {
        // 获取交易详情
        let tx = self.get_transaction(tx_hash).await?;
        if tx.is_none() {
            return Ok(());
        }
        let tx = tx.unwrap();

        let mut stats = self.stats.write().await;
        stats.transactions_scanned += 1;
        drop(stats);

        // 解析交易
        let parsed = self.tx_parser.parse_transaction(&tx)?;
        if parsed.is_none() {
            return Ok(());
        }
        let parsed = parsed.unwrap();

        // 检查是否是聪明钱交易
        let smart_money = self.smart_money.read().await;
        let is_smart_money = smart_money.contains(&parsed.from.to_lowercase());
        drop(smart_money);

        if is_smart_money {
            // 聪明钱交易
            if parsed.value_usd >= self.config.min_smart_money_tx_usd {
                let event = ScanEvent::SmartMoneyTrade {
                    chain: Chain::Ethereum,
                    wallet_address: parsed.from.clone(),
                    wallet_grade: "A".to_string(), // TODO: 从数据库获取实际等级
                    token_address: parsed.token_address.clone(),
                    token_symbol: parsed.token_symbol.clone(),
                    is_buy: parsed.is_buy,
                    amount_usd: parsed.value_usd,
                    tx_hash: tx_hash.to_string(),
                    block_number: parsed.block_number,
                };

                let mut stats = self.stats.write().await;
                stats.smart_money_trades += 1;
                stats.events_emitted += 1;
                drop(stats);

                let _ = event_tx.send(event);

                // 记录到追踪器 (用于检测多聪明钱买入)
                if parsed.is_buy {
                    self.smart_money_tracker
                        .record_buy(
                            &parsed.token_address,
                            &parsed.token_symbol,
                            &parsed.from,
                            parsed.value_usd,
                        )
                        .await;
                }
            }
        } else if parsed.value_usd >= self.config.min_large_tx_usd {
            // 大额交易
            let event = ScanEvent::LargeTransaction {
                chain: Chain::Ethereum,
                token_address: parsed.token_address.clone(),
                token_symbol: parsed.token_symbol.clone(),
                is_buy: parsed.is_buy,
                amount_usd: parsed.value_usd,
                tx_hash: tx_hash.to_string(),
                block_number: parsed.block_number,
            };

            let mut stats = self.stats.write().await;
            stats.large_transactions += 1;
            stats.events_emitted += 1;
            drop(stats);

            let _ = event_tx.send(event);
        }

        Ok(())
    }

    /// 处理日志事件 (Swap, PairCreated 等)
    async fn handle_log_event(
        &self,
        log: &Value,
        event_tx: &broadcast::Sender<ScanEvent>,
    ) -> anyhow::Result<()> {
        let topics = log.get("topics").and_then(|t| t.as_array());
        if topics.is_none() {
            return Ok(());
        }
        let topics = topics.unwrap();

        if topics.is_empty() {
            return Ok(());
        }

        let topic0 = topics[0].as_str().unwrap_or("");

        match topic0 {
            // Uniswap V2 PairCreated 事件
            PAIR_CREATED => {
                self.handle_pair_created_v2(log, event_tx).await?;
            }
            // Uniswap V3 PoolCreated 事件
            POOL_CREATED => {
                self.handle_pool_created_v3(log, event_tx).await?;
            }
            _ => {}
        }

        Ok(())
    }

    /// 处理 Uniswap V2 新交易对创建事件
    async fn handle_pair_created_v2(
        &self,
        log: &Value,
        event_tx: &broadcast::Sender<ScanEvent>,
    ) -> anyhow::Result<()> {
        let address = log.get("address").and_then(|a| a.as_str()).unwrap_or("");
        let data = log.get("data").and_then(|d| d.as_str()).unwrap_or("");
        let topics = log.get("topics").and_then(|t| t.as_array());
        let tx_hash = log
            .get("transactionHash")
            .and_then(|h| h.as_str())
            .unwrap_or("");
        let block_number = log
            .get("blockNumber")
            .and_then(|n| n.as_str())
            .and_then(|s| u64::from_str_radix(s.trim_start_matches("0x"), 16).ok())
            .unwrap_or(0);

        if let Some(topics) = topics {
            if topics.len() >= 3 {
                let token0 = format!("0x{}", &topics[1].as_str().unwrap_or("")[26..]);
                let token1 = format!("0x{}", &topics[2].as_str().unwrap_or("")[26..]);

                // 解析 pair 地址 (从 data 中)
                let pair_address = if data.len() >= 66 {
                    format!("0x{}", &data[26..66])
                } else {
                    String::new()
                };

                // 确定哪个是新代币 (非 WETH/USDC/USDT/DAI)
                let stable_tokens = [
                    "0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2", // WETH
                    "0xa0b86991c6218b36c1d19d4a2e9eb0ce3606eb48", // USDC
                    "0xdac17f958d2ee523a2206206994597c13d831ec7", // USDT
                    "0x6b175474e89094c44da98b954eedeac495271d0f", // DAI
                ];

                let (new_token, _base_token) =
                    if stable_tokens.contains(&token0.to_lowercase().as_str()) {
                        (token1.clone(), token0.clone())
                    } else {
                        (token0.clone(), token1.clone())
                    };

                let event = ScanEvent::NewPairCreated {
                    chain: Chain::Ethereum,
                    token_address: new_token,
                    pair_address,
                    dex: self.identify_dex(address),
                    initial_liquidity: 0.0, // TODO: 获取实际流动性
                    creator: String::new(), // TODO: 获取创建者
                    tx_hash: tx_hash.to_string(),
                    block_number,
                };

                let mut stats = self.stats.write().await;
                stats.new_pairs_found += 1;
                stats.events_emitted += 1;
                drop(stats);

                let _ = event_tx.send(event);
            }
        }

        Ok(())
    }

    /// 处理 Uniswap V3 新池创建事件
    async fn handle_pool_created_v3(
        &self,
        log: &Value,
        event_tx: &broadcast::Sender<ScanEvent>,
    ) -> anyhow::Result<()> {
        let address = log.get("address").and_then(|a| a.as_str()).unwrap_or("");
        let data = log.get("data").and_then(|d| d.as_str()).unwrap_or("");
        let topics = log.get("topics").and_then(|t| t.as_array());
        let tx_hash = log
            .get("transactionHash")
            .and_then(|h| h.as_str())
            .unwrap_or("");
        let block_number = log
            .get("blockNumber")
            .and_then(|n| n.as_str())
            .and_then(|s| u64::from_str_radix(s.trim_start_matches("0x"), 16).ok())
            .unwrap_or(0);

        if let Some(topics) = topics {
            if topics.len() >= 3 {
                let token0 = format!("0x{}", &topics[1].as_str().unwrap_or("")[26..]);
                let token1 = format!("0x{}", &topics[2].as_str().unwrap_or("")[26..]);

                // 解析 pool 地址 (从 data 中，V3 格式不同)
                let pool_address = if data.len() >= 130 {
                    // V3 data: tickSpacing (32 bytes) + pool address (32 bytes)
                    format!("0x{}", &data[90..130])
                } else {
                    String::new()
                };

                // 确定哪个是新代币
                let stable_tokens = [
                    "0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2", // WETH
                    "0xa0b86991c6218b36c1d19d4a2e9eb0ce3606eb48", // USDC
                    "0xdac17f958d2ee523a2206206994597c13d831ec7", // USDT
                    "0x6b175474e89094c44da98b954eedeac495271d0f", // DAI
                ];

                let (new_token, _base_token) =
                    if stable_tokens.contains(&token0.to_lowercase().as_str()) {
                        (token1.clone(), token0.clone())
                    } else {
                        (token0.clone(), token1.clone())
                    };

                let event = ScanEvent::NewPairCreated {
                    chain: Chain::Ethereum,
                    token_address: new_token,
                    pair_address: pool_address,
                    dex: self.identify_dex(address),
                    initial_liquidity: 0.0,
                    creator: String::new(),
                    tx_hash: tx_hash.to_string(),
                    block_number,
                };

                let mut stats = self.stats.write().await;
                stats.new_pairs_found += 1;
                stats.events_emitted += 1;
                drop(stats);

                let _ = event_tx.send(event);
            }
        }

        Ok(())
    }

    /// 识别 DEX
    fn identify_dex(&self, factory_address: &str) -> String {
        match factory_address.to_lowercase().as_str() {
            "0x5c69bee701ef814a2b6a3edd4b1652cb9cc5aa6f" => "Uniswap V2".to_string(),
            "0x1f98431c8ad98523631ae4a59f267346ea31f984" => "Uniswap V3".to_string(),
            "0xc0aee478e3658e2610c5f7a4a2e1777ce9e4f2ac" => "SushiSwap".to_string(),
            "0x115934131916c8b277dd010ee02de363c09d037c" => "ShibaSwap".to_string(),
            _ => "Unknown DEX".to_string(),
        }
    }

    /// 获取交易详情
    async fn get_transaction(&self, tx_hash: &str) -> anyhow::Result<Option<Value>> {
        let client = reqwest::Client::new();
        let request = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "eth_getTransactionByHash",
            "params": [tx_hash]
        });

        let response = client
            .post(&self.config.http_url)
            .json(&request)
            .send()
            .await?
            .json::<Value>()
            .await?;

        Ok(response.get("result").cloned())
    }
}

#[async_trait]
impl ChainScanner for EthScanner {
    fn chain(&self) -> Chain {
        Chain::Ethereum
    }

    async fn start(&self, event_tx: broadcast::Sender<ScanEvent>) -> anyhow::Result<()> {
        if self.running.load(Ordering::Relaxed) {
            return Ok(());
        }

        self.running.store(true, Ordering::Relaxed);
        *self.start_time.write().await = Some(Instant::now());

        info!("Starting Ethereum scanner...");

        // 主循环 - 自动重连
        while self.running.load(Ordering::Relaxed) {
            match self.connect_and_listen(event_tx.clone()).await {
                Ok(_) => {
                    info!("Ethereum scanner connection closed normally");
                }
                Err(e) => {
                    error!("Ethereum scanner error: {}", e);
                    let mut stats = self.stats.write().await;
                    stats.errors += 1;
                    stats.last_error = Some(e.to_string());
                }
            }

            if self.running.load(Ordering::Relaxed) {
                info!(
                    "Reconnecting to Ethereum in {} seconds...",
                    self.config.reconnect_delay_secs
                );
                sleep(Duration::from_secs(self.config.reconnect_delay_secs)).await;
            }
        }

        Ok(())
    }

    async fn stop(&self) -> anyhow::Result<()> {
        info!("Stopping Ethereum scanner...");
        self.running.store(false, Ordering::Relaxed);
        Ok(())
    }

    fn is_running(&self) -> bool {
        self.running.load(Ordering::Relaxed)
    }

    async fn add_smart_money(&self, address: String) {
        let mut smart_money = self.smart_money.write().await;
        smart_money.insert(address.to_lowercase());
        info!("Added smart money address to Ethereum scanner: {}", address);
    }

    async fn remove_smart_money(&self, address: &str) {
        let mut smart_money = self.smart_money.write().await;
        smart_money.remove(&address.to_lowercase());
        info!(
            "Removed smart money address from Ethereum scanner: {}",
            address
        );
    }

    async fn get_current_block(&self) -> anyhow::Result<u64> {
        let stats = self.stats.read().await;
        Ok(stats.current_block)
    }

    fn get_stats(&self) -> ScannerStats {
        ScannerStats {
            chain: "ethereum".to_string(),
            is_running: self.running.load(Ordering::Relaxed),
            ..Default::default()
        }
    }
}
