//! Tron 链扫描器 - 通过 WebSocket/HTTP 实时监控 Tron 链上交易

use super::{ChainScanner, ScanEvent, ScannerConfig, ScannerStats};
use crate::scanner::smart_money_tracker::SmartMoneyTracker;
use async_trait::async_trait;
use common::Chain;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::{broadcast, RwLock};
use tokio::time::sleep;
use tracing::{debug, error, info, warn};

/// SunSwap V2 合约地址
const SUNSWAP_V2_ROUTER: &str = "TKzxdSv2FZKQrEqkKVgp5DcwEXBEKMg2Ax";
/// SunSwap V3 合约地址
const SUNSWAP_V3_ROUTER: &str = "TQAvWQpT9H916GckwWDJNhYZvQMkuRL7PN";
/// JustSwap 合约地址
const JUSTSWAP_ROUTER: &str = "TXF1xDbVGdxFGbovmmmXvBGu8ZiHqrnxhB";

/// Tron 扫描器
pub struct TronScanner {
    config: ScannerConfig,
    running: AtomicBool,
    stats: Arc<RwLock<ScannerStats>>,
    smart_money: Arc<RwLock<HashSet<String>>>,
    smart_money_tracker: Arc<SmartMoneyTracker>,
    start_time: Arc<RwLock<Option<Instant>>>,
    last_block: Arc<RwLock<u64>>,
}

impl TronScanner {
    pub fn new(config: ScannerConfig) -> Self {
        let smart_money = config.smart_money_addresses.clone();
        Self {
            config: config.clone(),
            running: AtomicBool::new(false),
            stats: Arc::new(RwLock::new(ScannerStats {
                chain: "tron".to_string(),
                ..Default::default()
            })),
            smart_money: Arc::new(RwLock::new(smart_money)),
            smart_money_tracker: Arc::new(SmartMoneyTracker::new(
                config.multi_buy_window_seconds,
                config.multi_buy_min_count,
            )),
            start_time: Arc::new(RwLock::new(None)),
            last_block: Arc::new(RwLock::new(0)),
        }
    }

    /// 轮询模式监听 (Tron 不支持标准 WebSocket 订阅)
    async fn poll_and_listen(&self, event_tx: broadcast::Sender<ScanEvent>) -> anyhow::Result<()> {
        info!("Starting Tron polling mode: {}", self.config.http_url);

        // 发送状态事件
        let _ = event_tx.send(ScanEvent::ScannerStatus {
            chain: Chain::Tron,
            status: "connected".to_string(),
            block_number: 0,
            message: "Connected to Tron API (polling mode)".to_string(),
        });

        let client = reqwest::Client::new();

        while self.running.load(Ordering::Relaxed) {
            // 获取最新区块
            match self.get_latest_block(&client).await {
                Ok(block_num) => {
                    let mut last = self.last_block.write().await;
                    if *last == 0 {
                        *last = block_num;
                    } else if block_num > *last {
                        // 处理新区块
                        for block in (*last + 1)..=block_num {
                            if let Err(e) = self.process_block(&client, block, &event_tx).await {
                                warn!("Error processing block {}: {}", block, e);
                            }
                        }
                        *last = block_num;
                    }
                    drop(last);

                    let mut stats = self.stats.write().await;
                    stats.current_block = block_num;
                }
                Err(e) => {
                    warn!("Error getting latest block: {}", e);
                    let mut stats = self.stats.write().await;
                    stats.errors += 1;
                    stats.last_error = Some(e.to_string());
                }
            }

            // 检查多聪明钱买入
            let multi_buys = self.smart_money_tracker.check_multi_buys().await;
            for event in multi_buys {
                let _ = event_tx.send(event);
            }

            // 轮询间隔 (Tron 出块约 3 秒)
            sleep(Duration::from_secs(3)).await;
        }

        Ok(())
    }

    /// 获取最新区块号
    async fn get_latest_block(&self, client: &reqwest::Client) -> anyhow::Result<u64> {
        let url = format!("{}/wallet/getnowblock", self.config.http_url);

        let response: Value = client
            .get(&url)
            .send()
            .await?
            .json()
            .await?;

        let block_num = response
            .get("block_header")
            .and_then(|h| h.get("raw_data"))
            .and_then(|r| r.get("number"))
            .and_then(|n| n.as_u64())
            .unwrap_or(0);

        Ok(block_num)
    }

    /// 处理区块
    async fn process_block(
        &self,
        client: &reqwest::Client,
        block_num: u64,
        event_tx: &broadcast::Sender<ScanEvent>,
    ) -> anyhow::Result<()> {
        let url = format!("{}/wallet/getblockbynum", self.config.http_url);

        let response: Value = client
            .post(&url)
            .json(&json!({"num": block_num}))
            .send()
            .await?
            .json()
            .await?;

        let transactions = response
            .get("transactions")
            .and_then(|t| t.as_array())
            .cloned()
            .unwrap_or_default();

        let tx_count = transactions.len();
        for tx in transactions {
            if let Err(e) = self.process_transaction(&tx, block_num, event_tx).await {
                debug!("Error processing transaction: {}", e);
            }
        }

        debug!("Processed Tron block {} with {} transactions", block_num, tx_count);

        Ok(())
    }

    /// 处理交易
    async fn process_transaction(
        &self,
        tx: &Value,
        block_num: u64,
        event_tx: &broadcast::Sender<ScanEvent>,
    ) -> anyhow::Result<()> {
        let tx_id = tx
            .get("txID")
            .and_then(|t| t.as_str())
            .unwrap_or("");

        let raw_data = tx.get("raw_data");
        if raw_data.is_none() {
            return Ok(());
        }
        let raw_data = raw_data.unwrap();

        let contract = raw_data
            .get("contract")
            .and_then(|c| c.as_array())
            .and_then(|c| c.first());

        if contract.is_none() {
            return Ok(());
        }
        let contract = contract.unwrap();

        let contract_type = contract
            .get("type")
            .and_then(|t| t.as_str())
            .unwrap_or("");

        // 只处理智能合约调用
        if contract_type != "TriggerSmartContract" {
            return Ok(());
        }

        let parameter = contract.get("parameter").and_then(|p| p.get("value"));
        if parameter.is_none() {
            return Ok(());
        }
        let parameter = parameter.unwrap();

        let owner_address = parameter
            .get("owner_address")
            .and_then(|a| a.as_str())
            .unwrap_or("");

        let contract_address = parameter
            .get("contract_address")
            .and_then(|a| a.as_str())
            .unwrap_or("");

        let data = parameter
            .get("data")
            .and_then(|d| d.as_str())
            .unwrap_or("");

        let mut stats = self.stats.write().await;
        stats.transactions_scanned += 1;
        drop(stats);

        // 检查是否是 DEX 交易
        let is_dex_tx = self.is_dex_contract(contract_address);
        if !is_dex_tx {
            return Ok(());
        }

        // 解析交易数据
        let tx_info = self.parse_dex_transaction(data, owner_address, contract_address);
        if tx_info.is_none() {
            return Ok(());
        }
        let tx_info = tx_info.unwrap();

        // 检查是否是聪明钱
        let smart_money = self.smart_money.read().await;
        let is_smart_money = smart_money.contains(&owner_address.to_string());
        drop(smart_money);

        if is_smart_money {
            if tx_info.amount_usd >= self.config.min_smart_money_tx_usd {
                let event = ScanEvent::SmartMoneyTrade {
                    chain: Chain::Tron,
                    wallet_address: owner_address.to_string(),
                    wallet_grade: "A".to_string(),
                    token_address: tx_info.token_address.clone(),
                    token_symbol: tx_info.token_symbol.clone(),
                    is_buy: tx_info.is_buy,
                    amount_usd: tx_info.amount_usd,
                    tx_hash: tx_id.to_string(),
                    block_number: block_num,
                };

                let mut stats = self.stats.write().await;
                stats.smart_money_trades += 1;
                stats.events_emitted += 1;
                drop(stats);

                let _ = event_tx.send(event);

                if tx_info.is_buy {
                    self.smart_money_tracker
                        .record_buy(
                            &tx_info.token_address,
                            &tx_info.token_symbol,
                            owner_address,
                            tx_info.amount_usd,
                        )
                        .await;
                }
            }
        } else if tx_info.amount_usd >= self.config.min_large_tx_usd {
            let event = ScanEvent::LargeTransaction {
                chain: Chain::Tron,
                token_address: tx_info.token_address.clone(),
                token_symbol: tx_info.token_symbol.clone(),
                is_buy: tx_info.is_buy,
                amount_usd: tx_info.amount_usd,
                tx_hash: tx_id.to_string(),
                block_number: block_num,
            };

            let mut stats = self.stats.write().await;
            stats.large_transactions += 1;
            stats.events_emitted += 1;
            drop(stats);

            let _ = event_tx.send(event);
        }

        Ok(())
    }

    /// 检查是否是 DEX 合约
    fn is_dex_contract(&self, address: &str) -> bool {
        let dex_contracts = [
            SUNSWAP_V2_ROUTER,
            SUNSWAP_V3_ROUTER,
            JUSTSWAP_ROUTER,
        ];
        dex_contracts.iter().any(|&c| c.eq_ignore_ascii_case(address))
    }

    /// 解析 DEX 交易
    fn parse_dex_transaction(
        &self,
        data: &str,
        _owner: &str,
        contract: &str,
    ) -> Option<TronTxInfo> {
        // 简化解析 - 实际需要解析 ABI 编码的数据
        // Swap 方法签名: swapExactTokensForTokens, swapTokensForExactTokens 等

        if data.len() < 8 {
            return None;
        }

        let method_id = &data[0..8];

        // 常见的 swap 方法 ID
        let is_swap = matches!(
            method_id,
            "38ed1739" | // swapExactTokensForTokens
            "8803dbee" | // swapTokensForExactTokens
            "7ff36ab5" | // swapExactETHForTokens
            "4a25d94a" | // swapTokensForExactETH
            "18cbafe5" | // swapExactTokensForETH
            "fb3bdb41"   // swapETHForExactTokens
        );

        if !is_swap {
            return None;
        }

        // 简化返回 - 实际需要解析具体参数
        Some(TronTxInfo {
            token_address: "unknown".to_string(),
            token_symbol: "UNKNOWN".to_string(),
            is_buy: true,
            amount_usd: 1000.0, // 占位符
            dex: self.identify_dex(contract),
        })
    }

    /// 识别 DEX
    fn identify_dex(&self, contract: &str) -> String {
        match contract {
            SUNSWAP_V2_ROUTER => "SunSwap V2".to_string(),
            SUNSWAP_V3_ROUTER => "SunSwap V3".to_string(),
            JUSTSWAP_ROUTER => "JustSwap".to_string(),
            _ => "Unknown DEX".to_string(),
        }
    }
}

/// Tron 交易信息
#[derive(Debug)]
struct TronTxInfo {
    token_address: String,
    token_symbol: String,
    is_buy: bool,
    amount_usd: f64,
    dex: String,
}

#[async_trait]
impl ChainScanner for TronScanner {
    fn chain(&self) -> Chain {
        Chain::Tron
    }

    async fn start(&self, event_tx: broadcast::Sender<ScanEvent>) -> anyhow::Result<()> {
        if self.running.load(Ordering::Relaxed) {
            return Ok(());
        }

        self.running.store(true, Ordering::Relaxed);
        *self.start_time.write().await = Some(Instant::now());

        info!("Starting Tron scanner...");

        while self.running.load(Ordering::Relaxed) {
            match self.poll_and_listen(event_tx.clone()).await {
                Ok(_) => {
                    info!("Tron scanner stopped normally");
                }
                Err(e) => {
                    error!("Tron scanner error: {}", e);
                    let mut stats = self.stats.write().await;
                    stats.errors += 1;
                    stats.last_error = Some(e.to_string());
                }
            }

            if self.running.load(Ordering::Relaxed) {
                info!(
                    "Reconnecting to Tron in {} seconds...",
                    self.config.reconnect_delay_secs
                );
                sleep(Duration::from_secs(self.config.reconnect_delay_secs)).await;
            }
        }

        Ok(())
    }

    async fn stop(&self) -> anyhow::Result<()> {
        info!("Stopping Tron scanner...");
        self.running.store(false, Ordering::Relaxed);
        Ok(())
    }

    fn is_running(&self) -> bool {
        self.running.load(Ordering::Relaxed)
    }

    async fn add_smart_money(&self, address: String) {
        let mut smart_money = self.smart_money.write().await;
        smart_money.insert(address.clone());
        info!("Added smart money address to Tron scanner: {}", address);
    }

    async fn remove_smart_money(&self, address: &str) {
        let mut smart_money = self.smart_money.write().await;
        smart_money.remove(address);
        info!("Removed smart money address from Tron scanner: {}", address);
    }

    async fn get_current_block(&self) -> anyhow::Result<u64> {
        let stats = self.stats.read().await;
        Ok(stats.current_block)
    }

    fn get_stats(&self) -> ScannerStats {
        ScannerStats {
            chain: "tron".to_string(),
            is_running: self.running.load(Ordering::Relaxed),
            ..Default::default()
        }
    }
}
