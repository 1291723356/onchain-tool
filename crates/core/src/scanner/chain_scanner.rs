//! 链扫描器基础定义

use async_trait::async_trait;
use common::{Chain, Signal};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use tokio::sync::broadcast;

/// 扫描事件类型
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ScanEvent {
    /// 聪明钱交易
    SmartMoneyTrade {
        chain: Chain,
        wallet_address: String,
        wallet_grade: String,
        token_address: String,
        token_symbol: String,
        is_buy: bool,
        amount_usd: f64,
        tx_hash: String,
        block_number: u64,
    },
    /// 大额交易
    LargeTransaction {
        chain: Chain,
        token_address: String,
        token_symbol: String,
        is_buy: bool,
        amount_usd: f64,
        tx_hash: String,
        block_number: u64,
    },
    /// 新代币/交易对创建
    NewPairCreated {
        chain: Chain,
        token_address: String,
        pair_address: String,
        dex: String,
        initial_liquidity: f64,
        creator: String,
        tx_hash: String,
        block_number: u64,
    },
    /// 聪明钱早期买入新币
    SmartMoneyEarlyBuy {
        chain: Chain,
        wallet_address: String,
        wallet_grade: String,
        token_address: String,
        token_symbol: String,
        token_age_minutes: u64,
        amount_usd: f64,
        tx_hash: String,
    },
    /// 多个聪明钱同时买入 (强信号)
    MultipleSmartMoneyBuy {
        chain: Chain,
        token_address: String,
        token_symbol: String,
        smart_money_count: u32,
        total_amount_usd: f64,
        wallets: Vec<String>,
    },
    /// 异常资金流动
    AbnormalFlow {
        chain: Chain,
        token_address: String,
        token_symbol: String,
        flow_type: String,
        amount_usd: f64,
        description: String,
    },
    /// 流动性变化
    LiquidityChange {
        chain: Chain,
        pair_address: String,
        token_address: String,
        change_type: String, // "add" or "remove"
        amount_usd: f64,
        percent_change: f64,
    },
    /// 扫描器状态
    ScannerStatus {
        chain: Chain,
        status: String,
        block_number: u64,
        message: String,
    },
}

/// 扫描器配置
#[derive(Debug, Clone)]
pub struct ScannerConfig {
    /// RPC WebSocket URL
    pub ws_url: String,
    /// RPC HTTP URL (备用)
    pub http_url: String,
    /// API Key (如果需要)
    pub api_key: Option<String>,
    /// 监控的聪明钱地址
    pub smart_money_addresses: HashSet<String>,
    /// 最小交易金额 (USD) 触发大额交易事件
    pub min_large_tx_usd: f64,
    /// 最小交易金额 (USD) 触发聪明钱事件
    pub min_smart_money_tx_usd: f64,
    /// 新币早期买入时间窗口 (分钟)
    pub early_buy_window_minutes: u64,
    /// 多聪明钱买入时间窗口 (秒)
    pub multi_buy_window_seconds: u64,
    /// 多聪明钱买入最小数量
    pub multi_buy_min_count: u32,
    /// 是否监控新交易对
    pub watch_new_pairs: bool,
    /// 是否监控流动性变化
    pub watch_liquidity: bool,
    /// 重连延迟 (秒)
    pub reconnect_delay_secs: u64,
}

impl Default for ScannerConfig {
    fn default() -> Self {
        Self {
            ws_url: String::new(),
            http_url: String::new(),
            api_key: None,
            smart_money_addresses: HashSet::new(),
            min_large_tx_usd: 10_000.0,
            min_smart_money_tx_usd: 1_000.0,
            early_buy_window_minutes: 30,
            multi_buy_window_seconds: 300,
            multi_buy_min_count: 3,
            watch_new_pairs: true,
            watch_liquidity: true,
            reconnect_delay_secs: 5,
        }
    }
}

/// 链扫描器 trait
#[async_trait]
pub trait ChainScanner: Send + Sync {
    /// 获取链类型
    fn chain(&self) -> Chain;

    /// 启动扫描
    async fn start(&self, event_tx: broadcast::Sender<ScanEvent>) -> anyhow::Result<()>;

    /// 停止扫描
    async fn stop(&self) -> anyhow::Result<()>;

    /// 检查是否正在运行
    fn is_running(&self) -> bool;

    /// 添加聪明钱地址到监控列表
    async fn add_smart_money(&self, address: String);

    /// 移除聪明钱地址
    async fn remove_smart_money(&self, address: &str);

    /// 获取当前区块高度
    async fn get_current_block(&self) -> anyhow::Result<u64>;

    /// 获取扫描统计
    fn get_stats(&self) -> ScannerStats;
}

/// 扫描器统计
#[derive(Debug, Clone, Default, Serialize)]
pub struct ScannerStats {
    pub chain: String,
    pub is_running: bool,
    pub current_block: u64,
    pub transactions_scanned: u64,
    pub events_emitted: u64,
    pub smart_money_trades: u64,
    pub large_transactions: u64,
    pub new_pairs_found: u64,
    pub errors: u64,
    pub last_error: Option<String>,
    pub uptime_seconds: u64,
}
