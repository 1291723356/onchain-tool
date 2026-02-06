//! Base 链扫描器 - 通过 WebSocket 实时监控 Base 链上交易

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

/// Uniswap V2 Swap 事件签名 (Base 上的 BaseSwap 等)
const UNISWAP_V2_SWAP: &str = "0xd78ad95fa46c994b6551d0da85fc275fe613ce37657fb8d5e3d130840159d822";
/// Uniswap V3 Swap 事件签名
const UNISWAP_V3_SWAP: &str = "0xc42079f94a6350d7e6235f29174924f928cc2ac818eb64fed8004e115fbcca67";
/// PairCreated 事件签名
const PAIR_CREATED: &str = "0x0d3648bd0f6ba80134a33ba9275ac585d9d315f0ad8355cddefde31afa28d0e9";
/// PoolCreated 事件签名 (Uniswap V3)
const POOL_CREATED: &str = "0x783cca1c0412dd0d695e784568c96da2e9c22ff989357a2e8b1d9b2b4e6b7118";

/// Base 扫描器
pub struct BaseScanner {
    config: ScannerConfig,
    running: AtomicBool,
    stats: Arc<RwLock<ScannerStats>>,
    smart_money: Arc<RwLock<HashSet<String>>>,
    smart_money_tracker: Arc<SmartMoneyTracker>,
    tx_parser: Arc<TransactionParser>,
    start_time: Arc<RwLock<Option<Instant>>>,
}

impl BaseScanner {
    pub fn new(config: ScannerConfig) -> Self {
        let smart_money = config.smart_money_addresses.clone();
        Self {
            config: config.clone(),
            running: AtomicBool::new(false),
            stats: Arc::new(RwLock::new(ScannerStats {
                chain: "base".to_string(),
                ..Default::default()
            })),
            smart_money: Arc::new(RwLock::new(smart_money)),
            smart_money_tracker: Arc::new(SmartMoneyTracker::new(
                config.multi_buy_window_seconds,
                config.multi_buy_min_count,
            )),
            tx_parser: Arc::new(TransactionParser::new(Chain::Base)),
            start_time: Arc::new(RwLock::new(None)),
        }
    }

    /// 连接 WebSocket 并开始监听
    async fn connect_and_listen(
        &self,
        event_tx: broadcast::Sender<ScanEvent>,
    ) -> anyhow::Result<()> {
        info!("Connecting to Base WebSocket: {}", self.config.ws_url);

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

        // 订阅日志 (DEX Swap 和 PairCreated 事件)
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

        info!("Base WebSocket subscriptions sent");

        // 发送状态事件
        let _ = event_tx.send(ScanEvent::ScannerStatus {
            chain: Chain::Base,
            status: "connected".to_string(),
            block_number: 0,
            message: "Connected to Base WebSocket".to_string(),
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

        if msg.get("method") == Some(&json!("eth_subscription")) {
            if let Some(params) = msg.get("params") {
                let subscription = params.get("subscription").and_then(|s| s.as_str());
                let result = params.get("result");

                if let (Some(_sub), Some(result)) = (subscription, result) {
                    if result.get("hash").is_some() && result.get("parentHash").is_some() {
                        self.handle_new_block(result, event_tx).await?;
                    } else if result.is_string() {
                        let tx_hash = result.as_str().unwrap();
                        self.handle_pending_tx(tx_hash, event_tx).await?;
                    } else if result.get("topics").is_some() {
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

        debug!("New Base block: {}", block_number);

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
        let tx = self.get_transaction(tx_hash).await?;
        if tx.is_none() {
            return Ok(());
        }
        let tx = tx.unwrap();

        let mut stats = self.stats.write().await;
        stats.transactions_scanned += 1;
        drop(stats);

        let parsed = self.tx_parser.parse_transaction(&tx)?;
        if parsed.is_none() {
            return Ok(());
        }
        let parsed = parsed.unwrap();

        let smart_money = self.smart_money.read().await;
        let is_smart_money = smart_money.contains(&parsed.from.to_lowercase());
        drop(smart_money);

        if is_smart_money {
            if parsed.value_usd >= self.config.min_smart_money_tx_usd {
                let event = ScanEvent::SmartMoneyTrade {
                    chain: Chain::Base,
                    wallet_address: parsed.from.clone(),
                    wallet_grade: "A".to_string(),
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
            let event = ScanEvent::LargeTransaction {
                chain: Chain::Base,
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

    /// 处理日志事件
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
            PAIR_CREATED => {
                self.handle_pair_created(log, event_tx).await?;
            }
            POOL_CREATED => {
                self.handle_pool_created(log, event_tx).await?;
            }
            _ => {}
        }

        Ok(())
    }

    /// 处理新交易对创建事件
    async fn handle_pair_created(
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

                let pair_address = if data.len() >= 66 {
                    format!("0x{}", &data[26..66])
                } else {
                    String::new()
                };

                // Base 链上的稳定币/基础代币
                let stable_tokens = [
                    "0x4200000000000000000000000000000000000006", // WETH
                    "0x833589fcd6edb6e08f4c7c32d4f71b54bda02913", // USDC
                    "0xd9aaec86b65d86f6a7b5b1b0c42ffa531710b6ca", // USDbC
                ];

                let (new_token, _base_token) =
                    if stable_tokens.contains(&token0.to_lowercase().as_str()) {
                        (token1.clone(), token0.clone())
                    } else {
                        (token0.clone(), token1.clone())
                    };

                let event = ScanEvent::NewPairCreated {
                    chain: Chain::Base,
                    token_address: new_token,
                    pair_address,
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

    /// 处理 V3 池创建事件
    async fn handle_pool_created(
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

                let pool_address = if data.len() >= 130 {
                    format!("0x{}", &data[90..130])
                } else {
                    String::new()
                };

                let stable_tokens = [
                    "0x4200000000000000000000000000000000000006", // WETH
                    "0x833589fcd6edb6e08f4c7c32d4f71b54bda02913", // USDC
                ];

                let (new_token, _base_token) =
                    if stable_tokens.contains(&token0.to_lowercase().as_str()) {
                        (token1.clone(), token0.clone())
                    } else {
                        (token0.clone(), token1.clone())
                    };

                let event = ScanEvent::NewPairCreated {
                    chain: Chain::Base,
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
            "0x8909dc15e40173ff4699343b6eb8132c65e18ec6" => "Uniswap V2".to_string(),
            "0x33128a8fc17869897dce68ed026d694621f6fdfd" => "Uniswap V3".to_string(),
            "0xfda619b6d20975be80a10332cd39b9a4b0faa8bb" => "BaseSwap".to_string(),
            "0x327df1e6de05895d2ab08513aadd9313fe505d86" => "Aerodrome".to_string(),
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
impl ChainScanner for BaseScanner {
    fn chain(&self) -> Chain {
        Chain::Base
    }

    async fn start(&self, event_tx: broadcast::Sender<ScanEvent>) -> anyhow::Result<()> {
        if self.running.load(Ordering::Relaxed) {
            return Ok(());
        }

        self.running.store(true, Ordering::Relaxed);
        *self.start_time.write().await = Some(Instant::now());

        info!("Starting Base scanner...");

        while self.running.load(Ordering::Relaxed) {
            match self.connect_and_listen(event_tx.clone()).await {
                Ok(_) => {
                    info!("Base scanner connection closed normally");
                }
                Err(e) => {
                    error!("Base scanner error: {}", e);
                    let mut stats = self.stats.write().await;
                    stats.errors += 1;
                    stats.last_error = Some(e.to_string());
                }
            }

            if self.running.load(Ordering::Relaxed) {
                info!(
                    "Reconnecting to Base in {} seconds...",
                    self.config.reconnect_delay_secs
                );
                sleep(Duration::from_secs(self.config.reconnect_delay_secs)).await;
            }
        }

        Ok(())
    }

    async fn stop(&self) -> anyhow::Result<()> {
        info!("Stopping Base scanner...");
        self.running.store(false, Ordering::Relaxed);
        Ok(())
    }

    fn is_running(&self) -> bool {
        self.running.load(Ordering::Relaxed)
    }

    async fn add_smart_money(&self, address: String) {
        let mut smart_money = self.smart_money.write().await;
        smart_money.insert(address.to_lowercase());
        info!("Added smart money address to Base scanner: {}", address);
    }

    async fn remove_smart_money(&self, address: &str) {
        let mut smart_money = self.smart_money.write().await;
        smart_money.remove(&address.to_lowercase());
        info!("Removed smart money address from Base scanner: {}", address);
    }

    async fn get_current_block(&self) -> anyhow::Result<u64> {
        let stats = self.stats.read().await;
        Ok(stats.current_block)
    }

    fn get_stats(&self) -> ScannerStats {
        ScannerStats {
            chain: "base".to_string(),
            is_running: self.running.load(Ordering::Relaxed),
            ..Default::default()
        }
    }
}
