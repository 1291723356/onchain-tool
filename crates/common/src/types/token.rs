//! 代币类型定义

use super::chain::Chain;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// 风险等级
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum RiskLevel {
    Safe,     // 0-15
    Low,      // 15-30
    Medium,   // 30-50
    High,     // 50-70
    Critical, // 70-100
}

impl RiskLevel {
    /// 从风险分数计算等级
    pub fn from_score(score: f64) -> Self {
        match score {
            s if s >= 70.0 => RiskLevel::Critical,
            s if s >= 50.0 => RiskLevel::High,
            s if s >= 30.0 => RiskLevel::Medium,
            s if s >= 15.0 => RiskLevel::Low,
            _ => RiskLevel::Safe,
        }
    }

    /// 获取风险等级的显示颜色
    pub fn color_class(&self) -> &'static str {
        match self {
            RiskLevel::Safe => "risk-safe",
            RiskLevel::Low => "risk-low",
            RiskLevel::Medium => "risk-medium",
            RiskLevel::High => "risk-high",
            RiskLevel::Critical => "risk-critical",
        }
    }

    /// 获取风险等级描述
    pub fn description(&self) -> &'static str {
        match self {
            RiskLevel::Safe => "安全",
            RiskLevel::Low => "低风险",
            RiskLevel::Medium => "中等风险",
            RiskLevel::High => "高风险",
            RiskLevel::Critical => "极高风险",
        }
    }
}

impl std::fmt::Display for RiskLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.description())
    }
}

/// 代币信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Token {
    pub address: String,
    pub chain: Chain,
    pub symbol: String,
    pub name: String,
    pub decimals: u8,
    pub total_supply: f64,
    pub price_usd: f64,
    pub market_cap: f64,
    pub volume_24h: f64,
    pub price_change_24h: f64,
    pub holders: u64,
    pub risk_score: f64,
    pub risk_level: RiskLevel,
    pub risk_factors: Vec<RiskFactor>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Token {
    pub fn new(address: String, chain: Chain, symbol: String, name: String) -> Self {
        let now = Utc::now();
        Self {
            address,
            chain,
            symbol,
            name,
            decimals: 18,
            total_supply: 0.0,
            price_usd: 0.0,
            market_cap: 0.0,
            volume_24h: 0.0,
            price_change_24h: 0.0,
            holders: 0,
            risk_score: 0.0,
            risk_level: RiskLevel::Safe,
            risk_factors: Vec::new(),
            created_at: now,
            updated_at: now,
        }
    }

    pub fn update_risk(&mut self, score: f64, factors: Vec<RiskFactor>) {
        self.risk_score = score;
        self.risk_level = RiskLevel::from_score(score);
        self.risk_factors = factors;
        self.updated_at = Utc::now();
    }
}

/// 风险因素
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskFactor {
    pub name: String,
    pub description: String,
    pub severity: RiskLevel,
    pub score_impact: f64,
}

/// 代币持仓信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenHolding {
    pub token: Token,
    pub amount: f64,
    pub value_usd: f64,
    pub avg_buy_price: f64,
    pub current_price: f64,
    pub unrealized_pnl: f64,
    pub unrealized_pnl_percent: f64,
    pub first_buy_at: DateTime<Utc>,
    pub last_trade_at: DateTime<Utc>,
}

/// 代币交易记录
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenTrade {
    pub tx_hash: String,
    pub token_address: String,
    pub chain: Chain,
    pub trade_type: TradeType,
    pub amount: f64,
    pub price_usd: f64,
    pub value_usd: f64,
    pub timestamp: DateTime<Utc>,
    pub wallet_address: String,
}

/// 交易类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TradeType {
    Buy,
    Sell,
}

/// 趋势代币信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrendingToken {
    pub token: Token,
    pub trending_score: f64,
    pub smart_money_flow: f64,
    pub buy_pressure: f64,
    pub unique_buyers_24h: u64,
    pub unique_sellers_24h: u64,
    pub large_txs_24h: u64,
    pub rank: u32,
    pub rank_change: i32,
}

/// 新代币/交易对信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewPair {
    pub token: Token,
    pub pair_address: String,
    pub dex: String,
    pub initial_liquidity: f64,
    pub current_liquidity: f64,
    pub created_at: DateTime<Utc>,
    pub smart_money_bought: bool,
    pub early_buyers: u32,
    pub rug_risk: f64,
}

/// 代币筛选条件
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TokenFilter {
    pub chain: Option<Chain>,
    pub min_market_cap: Option<f64>,
    pub max_market_cap: Option<f64>,
    pub min_volume_24h: Option<f64>,
    pub max_risk_score: Option<f64>,
    pub min_holders: Option<u64>,
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}
