//! Solana 链扫描器 - 通过 WebSocket 实时监控 Solana 链上交易

use super::{ChainScanner, ScanEvent, ScannerConfig, ScannerStats};
use crate::scanner::smart_money_tracker::SmartMoneyTracker;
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

/// Raydium AMM 程序地址
const RAYDIUM_AMM_PROGRAM: &str = "675kPX9MHTjS2zt1qfr1NYHuzeLXfQM9H24wFSUt1Mp8";
/// Raydium CLMM 程序地址
const RAYDIUM_CLMM_PROGRAM: &str = "CAMMCzo5YL8w4VFF8KVHrK22GGUsp5VTaW7grrKgrWqK";
/// Orca Whirlpool 程序地址
const ORCA_WHIRLPOOL_PROGRAM: &str = "whirLbMiicVdio4qvUfM5KAg6Ct8VwpYzGff3uctyCc";
/// Jupiter Aggregator V6 程序地址
const JUPITER_V6_PROGRAM: &str = "JUP6LkbZbjS1jKKwapdHNy74zcZ3tLUZoi5QNyVTaV4";
/// SPL Token 程序地址
const SPL_TOKEN_PROGRAM: &str = "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA";
/// Pump.fun 程序地址
const PUMP_FUN_PROGRAM: &str = "6EF8rrecthR5Dkzon8Nwu78hRvfCKubJ14M5uBEwF6P";

/// Solana 扫描器
pub struct SolanaScanner {
    config: ScannerConfig,
    running: AtomicBool,
    stats: Arc<RwLock<ScannerStats>>,
    smart_money: Arc<RwLock<HashSet<String>>>,
    smart_money_tracker: Arc<SmartMoneyTracker>,
    start_time: Arc<RwLock<Option<Instant>>>,
    subscription_ids: Arc<RwLock<Vec<u64>>>,
}

impl SolanaScanner {
    pub fn new(config: ScannerConfig) -> Self {
        let smart_money = config.smart_money_addresses.clone();
        Self {
            config: config.clone(),
            running: AtomicBool::new(false),
            stats: Arc::new(RwLock::new(ScannerStats {
                chain: "solana".to_string(),
                ..Default::default()
            })),
            smart_money: Arc::new(RwLock::new(smart_money)),
            smart_money_tracker: Arc::new(SmartMoneyTracker::new(
                config.multi_buy_window_seconds,
                config.multi_buy_min_count,
            )),
            start_time: Arc::new(RwLock::new(None)),
            subscription_ids: Arc::new(RwLock::new(Vec::new())),
        }
    }

    /// 连接 WebSocket 并开始监听
    async fn connect_and_listen(
        &self,
        event_tx: broadcast::Sender<ScanEvent>,
    ) -> anyhow::Result<()> {
        info!("Connecting to Solana WebSocket: {}", self.config.ws_url);

        let (ws_stream, _) = connect_async(&self.config.ws_url).await?;
        let (mut write, mut read) = ws_stream.split();

        // 订阅 Raydium AMM 程序日志
        let subscribe_raydium = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "logsSubscribe",
            "params": [
                {"mentions": [RAYDIUM_AMM_PROGRAM]},
                {"commitment": "confirmed"}
            ]
        });

        // 订阅 Orca Whirlpool 程序日志
        let subscribe_orca = json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "logsSubscribe",
            "params": [
                {"mentions": [ORCA_WHIRLPOOL_PROGRAM]},
                {"commitment": "confirmed"}
            ]
        });

        // 订阅 Jupiter 程序日志
        let subscribe_jupiter = json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "logsSubscribe",
            "params": [
                {"mentions": [JUPITER_V6_PROGRAM]},
                {"commitment": "confirmed"}
            ]
        });

        // 订阅 Pump.fun 程序日志
        let subscribe_pump = json!({
            "jsonrpc": "2.0",
            "id": 4,
            "method": "logsSubscribe",
            "params": [
                {"mentions": [PUMP_FUN_PROGRAM]},
                {"commitment": "confirmed"}
            ]
        });

        // 订阅 slot 更新 (用于跟踪区块)
        let subscribe_slot = json!({
            "jsonrpc": "2.0",
            "id": 5,
            "method": "slotSubscribe"
        });

        write
            .send(Message::Text(subscribe_raydium.to_string()))
            .await?;
        write
            .send(Message::Text(subscribe_orca.to_string()))
            .await?;
        write
            .send(Message::Text(subscribe_jupiter.to_string()))
            .await?;
        write
            .send(Message::Text(subscribe_pump.to_string()))
            .await?;
        write
            .send(Message::Text(subscribe_slot.to_string()))
            .await?;

        info!("Solana WebSocket subscriptions sent");

        // 发送状态事件
        let _ = event_tx.send(ScanEvent::ScannerStatus {
            chain: Chain::Solana,
            status: "connected".to_string(),
            block_number: 0,
            message: "Connected to Solana WebSocket".to_string(),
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
                    // 发送心跳 - Solana 使用 getHealth
                    let ping = json!({
                        "jsonrpc": "2.0",
                        "id": 999,
                        "method": "getHealth"
                    });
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

        // 处理订阅确认
        if let Some(result) = msg.get("result") {
            if let Some(sub_id) = result.as_u64() {
                let mut subs = self.subscription_ids.write().await;
                subs.push(sub_id);
                debug!("Subscription confirmed: {}", sub_id);
            }
            return Ok(());
        }

        // 处理通知
        if msg.get("method") == Some(&json!("logsNotification")) {
            if let Some(params) = msg.get("params") {
                if let Some(result) = params.get("result") {
                    self.handle_logs_notification(result, event_tx).await?;
                }
            }
        } else if msg.get("method") == Some(&json!("slotNotification")) {
            if let Some(params) = msg.get("params") {
                if let Some(result) = params.get("result") {
                    self.handle_slot_notification(result).await?;
                }
            }
        }

        Ok(())
    }

    /// 处理日志通知
    async fn handle_logs_notification(
        &self,
        result: &Value,
        event_tx: &broadcast::Sender<ScanEvent>,
    ) -> anyhow::Result<()> {
        let value = result.get("value");
        if value.is_none() {
            return Ok(());
        }
        let value = value.unwrap();

        let signature = value
            .get("signature")
            .and_then(|s| s.as_str())
            .unwrap_or("");

        let logs = value
            .get("logs")
            .and_then(|l| l.as_array())
            .cloned()
            .unwrap_or_default();

        let err = value.get("err");
        if err.is_some() && !err.unwrap().is_null() {
            // 交易失败，跳过
            return Ok(());
        }

        let mut stats = self.stats.write().await;
        stats.transactions_scanned += 1;
        drop(stats);

        // 解析日志以确定交易类型
        let tx_info = self.parse_transaction_logs(&logs, signature).await?;

        if let Some(info) = tx_info {
            // 检查是否是聪明钱交易
            let smart_money = self.smart_money.read().await;
            let is_smart_money = smart_money.contains(&info.wallet_address);
            drop(smart_money);

            if is_smart_money {
                if info.amount_usd >= self.config.min_smart_money_tx_usd {
                    let event = ScanEvent::SmartMoneyTrade {
                        chain: Chain::Solana,
                        wallet_address: info.wallet_address.clone(),
                        wallet_grade: "A".to_string(),
                        token_address: info.token_address.clone(),
                        token_symbol: info.token_symbol.clone(),
                        is_buy: info.is_buy,
                        amount_usd: info.amount_usd,
                        tx_hash: signature.to_string(),
                        block_number: info.slot,
                    };

                    let mut stats = self.stats.write().await;
                    stats.smart_money_trades += 1;
                    stats.events_emitted += 1;
                    drop(stats);

                    let _ = event_tx.send(event);

                    // 记录到追踪器
                    if info.is_buy {
                        self.smart_money_tracker
                            .record_buy(
                                &info.token_address,
                                &info.token_symbol,
                                &info.wallet_address,
                                info.amount_usd,
                            )
                            .await;
                    }
                }
            } else if info.amount_usd >= self.config.min_large_tx_usd {
                let event = ScanEvent::LargeTransaction {
                    chain: Chain::Solana,
                    token_address: info.token_address.clone(),
                    token_symbol: info.token_symbol.clone(),
                    is_buy: info.is_buy,
                    amount_usd: info.amount_usd,
                    tx_hash: signature.to_string(),
                    block_number: info.slot,
                };

                let mut stats = self.stats.write().await;
                stats.large_transactions += 1;
                stats.events_emitted += 1;
                drop(stats);

                let _ = event_tx.send(event);
            }

            // 检查是否是新池创建
            if info.is_new_pool {
                let event = ScanEvent::NewPairCreated {
                    chain: Chain::Solana,
                    token_address: info.token_address.clone(),
                    pair_address: info.pool_address.clone(),
                    dex: info.dex.clone(),
                    initial_liquidity: info.amount_usd,
                    creator: info.wallet_address.clone(),
                    tx_hash: signature.to_string(),
                    block_number: info.slot,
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

    /// 处理 slot 通知
    async fn handle_slot_notification(&self, result: &Value) -> anyhow::Result<()> {
        let slot = result.get("slot").and_then(|s| s.as_u64()).unwrap_or(0);

        let mut stats = self.stats.write().await;
        stats.current_block = slot;
        drop(stats);

        debug!("New Solana slot: {}", slot);

        Ok(())
    }

    /// 解析交易日志
    async fn parse_transaction_logs(
        &self,
        logs: &[Value],
        signature: &str,
    ) -> anyhow::Result<Option<SolanaTransactionInfo>> {
        let mut info = SolanaTransactionInfo::default();
        info.signature = signature.to_string();

        let mut found_swap = false;
        let mut found_new_pool = false;

        for log in logs {
            let log_str = log.as_str().unwrap_or("");

            // 检测 Raydium swap
            if log_str.contains("Program 675kPX9MHTjS2zt1qfr1NYHuzeLXfQM9H24wFSUt1Mp8") {
                info.dex = "Raydium".to_string();
                if log_str.contains("Instruction: Swap") || log_str.contains("ray_log") {
                    found_swap = true;
                }
                if log_str.contains("Instruction: Initialize") {
                    found_new_pool = true;
                }
            }

            // 检测 Orca swap
            if log_str.contains("Program whirLbMiicVdio4qvUfM5KAg6Ct8VwpYzGff3uctyCc") {
                info.dex = "Orca".to_string();
                if log_str.contains("Instruction: Swap") {
                    found_swap = true;
                }
                if log_str.contains("Instruction: InitializePool") {
                    found_new_pool = true;
                }
            }

            // 检测 Jupiter swap
            if log_str.contains("Program JUP6LkbZbjS1jKKwapdHNy74zcZ3tLUZoi5QNyVTaV4") {
                info.dex = "Jupiter".to_string();
                if log_str.contains("Instruction: Route")
                    || log_str.contains("Instruction: SharedAccountsRoute")
                {
                    found_swap = true;
                }
            }

            // 检测 Pump.fun
            if log_str.contains("Program 6EF8rrecthR5Dkzon8Nwu78hRvfCKubJ14M5uBEwF6P") {
                info.dex = "Pump.fun".to_string();
                if log_str.contains("Instruction: Buy") {
                    found_swap = true;
                    info.is_buy = true;
                }
                if log_str.contains("Instruction: Sell") {
                    found_swap = true;
                    info.is_buy = false;
                }
                if log_str.contains("Instruction: Create") {
                    found_new_pool = true;
                }
            }

            // 解析 Token 转账以获取金额
            if log_str.contains("Transfer") {
                // 简化处理 - 实际需要解析具体金额
                info.amount_usd = 1000.0; // 占位符
            }

            // 尝试提取账户地址
            if log_str.starts_with("Program log: ") {
                // 解析程序日志中的地址信息
                self.extract_addresses_from_log(log_str, &mut info);
            }
        }

        if found_swap || found_new_pool {
            info.is_new_pool = found_new_pool;
            // 如果没有检测到买卖方向，默认为买入
            if !found_new_pool && info.dex != "Pump.fun" {
                info.is_buy = true; // 需要更精确的解析
            }
            Ok(Some(info))
        } else {
            Ok(None)
        }
    }

    /// 从日志中提取地址信息
    fn extract_addresses_from_log(&self, log: &str, info: &mut SolanaTransactionInfo) {
        // 简化实现 - 实际需要更复杂的解析
        // Solana 地址是 base58 编码，长度约 32-44 字符
        let parts: Vec<&str> = log.split_whitespace().collect();
        for part in parts {
            if part.len() >= 32 && part.len() <= 44 && part.chars().all(|c| c.is_alphanumeric()) {
                // 可能是地址
                if info.wallet_address.is_empty() {
                    info.wallet_address = part.to_string();
                } else if info.token_address.is_empty() {
                    info.token_address = part.to_string();
                } else if info.pool_address.is_empty() {
                    info.pool_address = part.to_string();
                }
            }
        }
    }

    /// 获取交易详情 (通过 HTTP RPC)
    async fn get_transaction_details(&self, signature: &str) -> anyhow::Result<Option<Value>> {
        let client = reqwest::Client::new();
        let request = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "getTransaction",
            "params": [
                signature,
                {
                    "encoding": "jsonParsed",
                    "maxSupportedTransactionVersion": 0
                }
            ]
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

/// Solana 交易信息
#[derive(Debug, Default)]
struct SolanaTransactionInfo {
    signature: String,
    wallet_address: String,
    token_address: String,
    token_symbol: String,
    pool_address: String,
    dex: String,
    is_buy: bool,
    is_new_pool: bool,
    amount_usd: f64,
    slot: u64,
}

#[async_trait]
impl ChainScanner for SolanaScanner {
    fn chain(&self) -> Chain {
        Chain::Solana
    }

    async fn start(&self, event_tx: broadcast::Sender<ScanEvent>) -> anyhow::Result<()> {
        if self.running.load(Ordering::Relaxed) {
            return Ok(());
        }

        self.running.store(true, Ordering::Relaxed);
        *self.start_time.write().await = Some(Instant::now());

        info!("Starting Solana scanner...");

        // 主循环 - 自动重连
        while self.running.load(Ordering::Relaxed) {
            match self.connect_and_listen(event_tx.clone()).await {
                Ok(_) => {
                    info!("Solana scanner connection closed normally");
                }
                Err(e) => {
                    error!("Solana scanner error: {}", e);
                    let mut stats = self.stats.write().await;
                    stats.errors += 1;
                    stats.last_error = Some(e.to_string());
                }
            }

            if self.running.load(Ordering::Relaxed) {
                info!(
                    "Reconnecting to Solana in {} seconds...",
                    self.config.reconnect_delay_secs
                );
                sleep(Duration::from_secs(self.config.reconnect_delay_secs)).await;
            }
        }

        Ok(())
    }

    async fn stop(&self) -> anyhow::Result<()> {
        info!("Stopping Solana scanner...");
        self.running.store(false, Ordering::Relaxed);
        Ok(())
    }

    fn is_running(&self) -> bool {
        self.running.load(Ordering::Relaxed)
    }

    async fn add_smart_money(&self, address: String) {
        let mut smart_money = self.smart_money.write().await;
        smart_money.insert(address.clone());
        info!("Added smart money address to Solana scanner: {}", address);
    }

    async fn remove_smart_money(&self, address: &str) {
        let mut smart_money = self.smart_money.write().await;
        smart_money.remove(address);
        info!(
            "Removed smart money address from Solana scanner: {}",
            address
        );
    }

    async fn get_current_block(&self) -> anyhow::Result<u64> {
        let stats = self.stats.read().await;
        Ok(stats.current_block)
    }

    fn get_stats(&self) -> ScannerStats {
        ScannerStats {
            chain: "solana".to_string(),
            is_running: self.running.load(Ordering::Relaxed),
            ..Default::default()
        }
    }
}
