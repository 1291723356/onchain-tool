//! DEX 服务共享类型定义

use common::Chain;
use serde::{Deserialize, Serialize};

/// DEX 来源
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DexSource {
    /// OKX DEX
    OkxDex,
    /// 1inch
    OneInch,
    /// 聚合最优
    Aggregated,
}

impl DexSource {
    pub fn display_name(&self) -> &'static str {
        match self {
            DexSource::OkxDex => "OKX DEX",
            DexSource::OneInch => "1inch",
            DexSource::Aggregated => "聚合",
        }
    }
}

/// 代币信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenInfo {
    /// 代币地址
    pub address: String,
    /// 代币符号
    pub symbol: String,
    /// 代币名称
    pub name: String,
    /// 小数位数
    pub decimals: u8,
    /// 链
    pub chain: Chain,
}

/// 交换报价参数
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwapQuoteParams {
    /// 链
    pub chain: Chain,
    /// 源代币地址
    pub from_token: String,
    /// 目标代币地址
    pub to_token: String,
    /// 交换数量 (最小单位，如 wei)
    pub amount: String,
    /// 滑点容忍度 (百分比，如 0.5 表示 0.5%)
    pub slippage: f64,
    /// 用户地址 (可选，用于获取更精确的报价)
    pub user_address: Option<String>,
}

/// DEX 报价
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DexQuote {
    /// 来源 DEX
    pub source: DexSource,
    /// 链
    pub chain: Chain,
    /// 源代币地址
    pub from_token: String,
    /// 目标代币地址
    pub to_token: String,
    /// 输入数量
    pub from_amount: String,
    /// 预期输出数量
    pub to_amount: String,
    /// 价格 (to_token/from_token)
    pub price: f64,
    /// 价格影响 (百分比)
    pub price_impact: f64,
    /// 预估 Gas 费用 (USD)
    pub gas_estimate_usd: f64,
    /// 交易路由
    pub routes: Vec<SwapRoute>,
    /// 报价有效期 (秒)
    pub valid_for_seconds: u64,
    /// 报价时间戳
    pub quoted_at: i64,
}

/// 交换路由
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwapRoute {
    /// 路由名称
    pub name: String,
    /// 路由占比 (百分比)
    pub percentage: f64,
    /// 路由步骤
    pub steps: Vec<RouteStep>,
}

/// 路由步骤
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RouteStep {
    /// DEX 名称
    pub dex_name: String,
    /// 源代币
    pub from_token: String,
    /// 目标代币
    pub to_token: String,
    /// 池地址
    pub pool_address: Option<String>,
}

/// 最优报价
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BestQuote {
    /// 最优报价
    pub quote: DexQuote,
    /// 所有报价
    pub all_quotes: Vec<DexQuote>,
    /// 节省金额 (相比最差报价)
    pub savings_usd: f64,
    /// 节省百分比
    pub savings_percent: f64,
}

/// DEX 服务错误
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DexError {
    /// 错误代码
    pub code: String,
    /// 错误消息
    pub message: String,
    /// 来源
    pub source: DexSource,
}

impl std::fmt::Display for DexError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "[{}] {}: {}",
            self.source.display_name(),
            self.code,
            self.message
        )
    }
}

impl std::error::Error for DexError {}

/// 链 ID 映射
pub fn chain_to_chain_id(chain: Chain) -> u64 {
    match chain {
        Chain::Ethereum => 1,
        Chain::Bsc => 56,
        Chain::Base => 8453,
        Chain::Solana => 0, // Solana 不使用 chain ID
        Chain::Tron => 0,   // Tron 不使用 chain ID
    }
}

/// 链名称映射 (用于 API)
pub fn chain_to_api_name(chain: Chain) -> &'static str {
    match chain {
        Chain::Ethereum => "ethereum",
        Chain::Bsc => "bsc",
        Chain::Base => "base",
        Chain::Solana => "solana",
        Chain::Tron => "tron",
    }
}

/// 原生代币地址
pub fn native_token_address(chain: Chain) -> &'static str {
    match chain {
        Chain::Ethereum | Chain::Bsc | Chain::Base => "0xEeeeeEeeeEeEeeEeEeEeeEEEeeeeEeeeeeeeEEeE",
        Chain::Solana => "So11111111111111111111111111111111111111112", // Wrapped SOL
        Chain::Tron => "T9yD14Nj9j7xAB4dbGeiX9h8unkKHxuWwb",            // WTRX
    }
}
