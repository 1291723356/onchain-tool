//! 数据库模型定义

use chrono::{DateTime, Utc};
use common::{
    AddressGrade, Chain, RiskFactor, RiskLevel, Signal, SignalStrength, SignalType, Token,
    WalletAddress, WalletStats,
};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

/// 数据库地址行
#[derive(Debug, Clone, FromRow)]
pub struct AddressRow {
    pub id: String,
    pub address: String,
    pub chain: String,
    pub label: Option<String>,
    pub tags: String,
    pub score: f64,
    pub grade: String,
    pub total_trades: i64,
    pub winning_trades: i64,
    pub win_rate: f64,
    pub total_pnl: f64,
    pub realized_pnl: f64,
    pub unrealized_pnl: f64,
    pub avg_holding_time: f64,
    pub max_profit: f64,
    pub max_loss: f64,
    pub pnl_7d: f64,
    pub pnl_30d: f64,
    pub active_tokens: i32,
    pub created_at: String,
    pub updated_at: String,
}

impl From<AddressRow> for WalletAddress {
    fn from(row: AddressRow) -> Self {
        let tags: Vec<String> = serde_json::from_str(&row.tags).unwrap_or_default();
        let chain = Chain::from_str(&row.chain).unwrap_or_default();
        let grade = match row.grade.as_str() {
            "S" => AddressGrade::S,
            "A" => AddressGrade::A,
            "B" => AddressGrade::B,
            "C" => AddressGrade::C,
            _ => AddressGrade::D,
        };

        WalletAddress {
            id: uuid::Uuid::parse_str(&row.id).unwrap_or_else(|_| uuid::Uuid::new_v4()),
            address: row.address,
            chain,
            label: row.label,
            tags,
            score: row.score,
            grade,
            stats: WalletStats {
                total_trades: row.total_trades as u64,
                winning_trades: row.winning_trades as u64,
                win_rate: row.win_rate,
                total_pnl: row.total_pnl,
                realized_pnl: row.realized_pnl,
                unrealized_pnl: row.unrealized_pnl,
                avg_holding_time: row.avg_holding_time,
                max_profit: row.max_profit,
                max_loss: row.max_loss,
                pnl_7d: row.pnl_7d,
                pnl_30d: row.pnl_30d,
                active_tokens: row.active_tokens as u32,
            },
            created_at: DateTime::parse_from_rfc3339(&row.created_at)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now()),
            updated_at: DateTime::parse_from_rfc3339(&row.updated_at)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now()),
        }
    }
}

/// 数据库代币行
#[derive(Debug, Clone, FromRow)]
pub struct TokenRow {
    pub address: String,
    pub chain: String,
    pub symbol: String,
    pub name: String,
    pub decimals: i32,
    pub total_supply: f64,
    pub price_usd: f64,
    pub market_cap: f64,
    pub volume_24h: f64,
    pub price_change_24h: f64,
    pub holders: i64,
    pub risk_score: f64,
    pub risk_level: String,
    pub risk_factors: String,
    pub created_at: String,
    pub updated_at: String,
}

impl From<TokenRow> for Token {
    fn from(row: TokenRow) -> Self {
        let chain = Chain::from_str(&row.chain).unwrap_or_default();
        let risk_level = match row.risk_level.as_str() {
            "Critical" => RiskLevel::Critical,
            "High" => RiskLevel::High,
            "Medium" => RiskLevel::Medium,
            "Low" => RiskLevel::Low,
            _ => RiskLevel::Safe,
        };
        let risk_factors: Vec<RiskFactor> =
            serde_json::from_str(&row.risk_factors).unwrap_or_default();

        Token {
            address: row.address,
            chain,
            symbol: row.symbol,
            name: row.name,
            decimals: row.decimals as u8,
            total_supply: row.total_supply,
            price_usd: row.price_usd,
            market_cap: row.market_cap,
            volume_24h: row.volume_24h,
            price_change_24h: row.price_change_24h,
            holders: row.holders as u64,
            risk_score: row.risk_score,
            risk_level,
            risk_factors,
            created_at: DateTime::parse_from_rfc3339(&row.created_at)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now()),
            updated_at: DateTime::parse_from_rfc3339(&row.updated_at)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now()),
        }
    }
}

/// 数据库信号行
#[derive(Debug, Clone, FromRow)]
pub struct SignalRow {
    pub id: String,
    pub signal_type: String,
    pub strength: String,
    pub chain: String,
    pub token_address: String,
    pub token_symbol: String,
    pub wallet_address: Option<String>,
    pub wallet_grade: Option<String>,
    pub tx_hash: Option<String>,
    pub amount_usd: f64,
    pub price_at_signal: f64,
    pub description: String,
    pub ai_analysis: Option<String>,
    pub confidence: f64,
    pub created_at: String,
    pub is_read: i32,
}

impl From<SignalRow> for Signal {
    fn from(row: SignalRow) -> Self {
        let signal_type = match row.signal_type.as_str() {
            "smart_money_buy" => SignalType::SmartMoneyBuy,
            "smart_money_sell" => SignalType::SmartMoneySell,
            "large_transaction" => SignalType::LargeTransaction,
            "new_token_early_buy" => SignalType::NewTokenEarlyBuy,
            "abnormal_flow" => SignalType::AbnormalFlow,
            "whale_activity" => SignalType::WhaleActivity,
            "trending_breakout" => SignalType::TrendingBreakout,
            "rsi_oversold_buy" => SignalType::RsiOversoldBuy,
            "rsi_overbought_sell" => SignalType::RsiOverboughtSell,
            "rsi_volume_buy" => SignalType::RsiVolumeBuy,
            "rsi_volume_sell" => SignalType::RsiVolumeSell,
            "market_maker_detected" => SignalType::MarketMakerDetected,
            "new_smart_money_discovered" => SignalType::NewSmartMoneyDiscovered,
            _ => SignalType::SmartMoneyBuy,
        };
        let strength = match row.strength.as_str() {
            "VeryStrong" => SignalStrength::VeryStrong,
            "Strong" => SignalStrength::Strong,
            "Moderate" => SignalStrength::Moderate,
            _ => SignalStrength::Weak,
        };
        let chain = Chain::from_str(&row.chain).unwrap_or_default();

        Signal {
            id: uuid::Uuid::parse_str(&row.id).unwrap_or_else(|_| uuid::Uuid::new_v4()),
            signal_type,
            strength,
            chain,
            token_address: row.token_address,
            token_symbol: row.token_symbol,
            wallet_address: row.wallet_address,
            wallet_grade: row.wallet_grade,
            tx_hash: row.tx_hash,
            amount_usd: row.amount_usd,
            price_at_signal: row.price_at_signal,
            description: row.description,
            ai_analysis: row.ai_analysis,
            confidence: row.confidence,
            created_at: DateTime::parse_from_rfc3339(&row.created_at)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now()),
            is_read: row.is_read != 0,
        }
    }
}

/// 监控列表项类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WatchlistItemType {
    Address,
    Token,
}

/// 监控列表行
#[derive(Debug, Clone, FromRow)]
pub struct WatchlistRow {
    pub id: String,
    pub item_type: String,
    pub item_address: String,
    pub chain: String,
    pub label: Option<String>,
    pub notify_on_trade: i32,
    pub notify_on_large_tx: i32,
    pub min_amount_usd: f64,
    pub created_at: String,
}

/// 监控列表项
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WatchlistItem {
    pub id: uuid::Uuid,
    pub item_type: WatchlistItemType,
    pub item_address: String,
    pub chain: Chain,
    pub label: Option<String>,
    pub notify_on_trade: bool,
    pub notify_on_large_tx: bool,
    pub min_amount_usd: f64,
    pub created_at: DateTime<Utc>,
}

impl From<WatchlistRow> for WatchlistItem {
    fn from(row: WatchlistRow) -> Self {
        let item_type = match row.item_type.as_str() {
            "token" => WatchlistItemType::Token,
            _ => WatchlistItemType::Address,
        };
        let chain = Chain::from_str(&row.chain).unwrap_or_default();

        WatchlistItem {
            id: uuid::Uuid::parse_str(&row.id).unwrap_or_else(|_| uuid::Uuid::new_v4()),
            item_type,
            item_address: row.item_address,
            chain,
            label: row.label,
            notify_on_trade: row.notify_on_trade != 0,
            notify_on_large_tx: row.notify_on_large_tx != 0,
            min_amount_usd: row.min_amount_usd,
            created_at: DateTime::parse_from_rfc3339(&row.created_at)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now()),
        }
    }
}

/// 钱包交易记录行
#[derive(Debug, Clone, FromRow)]
pub struct WalletTradeRow {
    pub id: String,
    pub wallet_address: String,
    pub token_address: String,
    pub chain: String,
    pub is_buy: i32,
    pub amount: f64,
    pub price_usd: f64,
    pub value_usd: f64,
    pub tx_hash: String,
    pub block_number: i64,
    pub timestamp: String,
}

/// 钱包交易记录
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WalletTrade {
    pub id: String,
    pub wallet_address: String,
    pub token_address: String,
    pub chain: Chain,
    pub is_buy: bool,
    pub amount: f64,
    pub price_usd: f64,
    pub value_usd: f64,
    pub tx_hash: String,
    pub block_number: u64,
    pub timestamp: DateTime<Utc>,
}

impl WalletTrade {
    pub fn new(
        wallet_address: String,
        token_address: String,
        chain: Chain,
        is_buy: bool,
        amount: f64,
        price_usd: f64,
        tx_hash: String,
        block_number: u64,
    ) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            wallet_address,
            token_address,
            chain,
            is_buy,
            amount,
            price_usd,
            value_usd: amount * price_usd,
            tx_hash,
            block_number,
            timestamp: Utc::now(),
        }
    }
}

impl From<WalletTradeRow> for WalletTrade {
    fn from(row: WalletTradeRow) -> Self {
        let chain = Chain::from_str(&row.chain).unwrap_or_default();

        WalletTrade {
            id: row.id,
            wallet_address: row.wallet_address,
            token_address: row.token_address,
            chain,
            is_buy: row.is_buy != 0,
            amount: row.amount,
            price_usd: row.price_usd,
            value_usd: row.value_usd,
            tx_hash: row.tx_hash,
            block_number: row.block_number as u64,
            timestamp: DateTime::parse_from_rfc3339(&row.timestamp)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now()),
        }
    }
}

// ==================== v4.0 新增模型 ====================

/// 技术信号行
#[derive(Debug, Clone, FromRow)]
pub struct TechnicalSignalRow {
    pub id: String,
    pub chain: String,
    pub token_address: String,
    pub signal_type: String,
    pub rsi_value: f64,
    pub volume_change: Option<f64>,
    pub price_change: Option<f64>,
    pub strength: String,
    pub confidence: f64,
    pub created_at: String,
}

/// 技术信号
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TechnicalSignal {
    pub id: String,
    pub chain: Chain,
    pub token_address: String,
    pub signal_type: String,
    pub rsi_value: f64,
    pub volume_change: Option<f64>,
    pub price_change: Option<f64>,
    pub strength: String,
    pub confidence: f64,
    pub created_at: DateTime<Utc>,
}

impl From<TechnicalSignalRow> for TechnicalSignal {
    fn from(row: TechnicalSignalRow) -> Self {
        TechnicalSignal {
            id: row.id,
            chain: Chain::from_str(&row.chain).unwrap_or_default(),
            token_address: row.token_address,
            signal_type: row.signal_type,
            rsi_value: row.rsi_value,
            volume_change: row.volume_change,
            price_change: row.price_change,
            strength: row.strength,
            confidence: row.confidence,
            created_at: DateTime::parse_from_rfc3339(&row.created_at)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now()),
        }
    }
}

/// 庄家检测记录行
#[derive(Debug, Clone, FromRow)]
pub struct MarketMakerDetectionRow {
    pub id: String,
    pub chain: String,
    pub token_address: String,
    pub pattern_type: String,
    pub severity: String,
    pub involved_wallets: String,
    pub evidence: String,
    pub confidence: f64,
    pub detected_at: String,
}

/// 庄家检测记录
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketMakerDetectionRecord {
    pub id: String,
    pub chain: Chain,
    pub token_address: String,
    pub pattern_type: String,
    pub severity: String,
    pub involved_wallets: Vec<String>,
    pub evidence: serde_json::Value,
    pub confidence: f64,
    pub detected_at: DateTime<Utc>,
}

impl From<MarketMakerDetectionRow> for MarketMakerDetectionRecord {
    fn from(row: MarketMakerDetectionRow) -> Self {
        MarketMakerDetectionRecord {
            id: row.id,
            chain: Chain::from_str(&row.chain).unwrap_or_default(),
            token_address: row.token_address,
            pattern_type: row.pattern_type,
            severity: row.severity,
            involved_wallets: serde_json::from_str(&row.involved_wallets).unwrap_or_default(),
            evidence: serde_json::from_str(&row.evidence).unwrap_or(serde_json::json!({})),
            confidence: row.confidence,
            detected_at: DateTime::parse_from_rfc3339(&row.detected_at)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now()),
        }
    }
}

/// 聪明钱候选行
#[derive(Debug, Clone, FromRow)]
pub struct SmartMoneyCandidateRow {
    pub id: String,
    pub address: String,
    pub chain: String,
    pub early_buy_count: i32,
    pub success_rate: f64,
    pub avg_profit: f64,
    pub confidence: f64,
    pub status: String,
    pub discovered_at: String,
    pub verified_at: Option<String>,
    pub promoted_at: Option<String>,
}

/// 聪明钱候选
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SmartMoneyCandidateRecord {
    pub id: String,
    pub address: String,
    pub chain: Chain,
    pub early_buy_count: u32,
    pub success_rate: f64,
    pub avg_profit: f64,
    pub confidence: f64,
    pub status: String,
    pub discovered_at: DateTime<Utc>,
    pub verified_at: Option<DateTime<Utc>>,
    pub promoted_at: Option<DateTime<Utc>>,
}

impl From<SmartMoneyCandidateRow> for SmartMoneyCandidateRecord {
    fn from(row: SmartMoneyCandidateRow) -> Self {
        SmartMoneyCandidateRecord {
            id: row.id,
            address: row.address,
            chain: Chain::from_str(&row.chain).unwrap_or_default(),
            early_buy_count: row.early_buy_count as u32,
            success_rate: row.success_rate,
            avg_profit: row.avg_profit,
            confidence: row.confidence,
            status: row.status,
            discovered_at: DateTime::parse_from_rfc3339(&row.discovered_at)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now()),
            verified_at: row.verified_at.and_then(|s| {
                DateTime::parse_from_rfc3339(&s)
                    .map(|dt| dt.with_timezone(&Utc))
                    .ok()
            }),
            promoted_at: row.promoted_at.and_then(|s| {
                DateTime::parse_from_rfc3339(&s)
                    .map(|dt| dt.with_timezone(&Utc))
                    .ok()
            }),
        }
    }
}

/// 价格历史行
#[derive(Debug, Clone, FromRow)]
pub struct PriceHistoryRow {
    pub id: String,
    pub chain: String,
    pub token_address: String,
    pub price_usd: f64,
    pub volume_24h: f64,
    pub market_cap: Option<f64>,
    pub open_price: Option<f64>,
    pub close_price: Option<f64>,
    pub high_price: Option<f64>,
    pub low_price: Option<f64>,
    pub timestamp: String,
}

/// 价格历史
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceHistory {
    pub id: String,
    pub chain: Chain,
    pub token_address: String,
    pub price_usd: f64,
    pub volume_24h: f64,
    pub market_cap: Option<f64>,
    pub open_price: Option<f64>,
    pub close_price: Option<f64>,
    pub high_price: Option<f64>,
    pub low_price: Option<f64>,
    pub timestamp: DateTime<Utc>,
}

impl From<PriceHistoryRow> for PriceHistory {
    fn from(row: PriceHistoryRow) -> Self {
        PriceHistory {
            id: row.id,
            chain: Chain::from_str(&row.chain).unwrap_or_default(),
            token_address: row.token_address,
            price_usd: row.price_usd,
            volume_24h: row.volume_24h,
            market_cap: row.market_cap,
            open_price: row.open_price,
            close_price: row.close_price,
            high_price: row.high_price,
            low_price: row.low_price,
            timestamp: DateTime::parse_from_rfc3339(&row.timestamp)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now()),
        }
    }
}

// ==================== v5.0 新增模型 ====================

/// 流动性池行
#[derive(Debug, Clone, FromRow)]
pub struct LiquidityPoolRow {
    pub id: String,
    pub chain: String,
    pub token_address: String,
    pub pair_address: String,
    pub dex: String,
    pub base_token: String,
    pub quote_token: String,
    pub base_reserve: f64,
    pub quote_reserve: f64,
    pub total_liquidity_usd: f64,
    pub price_usd: f64,
    pub health_score: f64,
    pub maker_cost_estimate: Option<f64>,
    pub created_at: String,
    pub updated_at: String,
}

/// 流动性池
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiquidityPool {
    pub id: String,
    pub chain: Chain,
    pub token_address: String,
    pub pair_address: String,
    pub dex: String,
    pub base_token: String,
    pub quote_token: String,
    pub base_reserve: f64,
    pub quote_reserve: f64,
    pub total_liquidity_usd: f64,
    pub price_usd: f64,
    pub health_score: f64,
    pub maker_cost_estimate: Option<f64>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<LiquidityPoolRow> for LiquidityPool {
    fn from(row: LiquidityPoolRow) -> Self {
        LiquidityPool {
            id: row.id,
            chain: Chain::from_str(&row.chain).unwrap_or_default(),
            token_address: row.token_address,
            pair_address: row.pair_address,
            dex: row.dex,
            base_token: row.base_token,
            quote_token: row.quote_token,
            base_reserve: row.base_reserve,
            quote_reserve: row.quote_reserve,
            total_liquidity_usd: row.total_liquidity_usd,
            price_usd: row.price_usd,
            health_score: row.health_score,
            maker_cost_estimate: row.maker_cost_estimate,
            created_at: DateTime::parse_from_rfc3339(&row.created_at)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now()),
            updated_at: DateTime::parse_from_rfc3339(&row.updated_at)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now()),
        }
    }
}

/// 流动性事件类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LiquidityEventType {
    Add,
    Remove,
    Swap,
}

impl LiquidityEventType {
    pub fn as_str(&self) -> &'static str {
        match self {
            LiquidityEventType::Add => "add",
            LiquidityEventType::Remove => "remove",
            LiquidityEventType::Swap => "swap",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "add" => LiquidityEventType::Add,
            "remove" => LiquidityEventType::Remove,
            "swap" => LiquidityEventType::Swap,
            _ => LiquidityEventType::Swap,
        }
    }
}

/// 流动性历史行
#[derive(Debug, Clone, FromRow)]
pub struct LiquidityHistoryRow {
    pub id: String,
    pub pool_id: String,
    pub chain: String,
    pub event_type: String,
    pub amount_usd: f64,
    pub base_amount: f64,
    pub quote_amount: f64,
    pub liquidity_before: f64,
    pub liquidity_after: f64,
    pub tx_hash: Option<String>,
    pub wallet_address: Option<String>,
    pub timestamp: String,
}

/// 流动性历史
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiquidityHistory {
    pub id: String,
    pub pool_id: String,
    pub chain: Chain,
    pub event_type: LiquidityEventType,
    pub amount_usd: f64,
    pub base_amount: f64,
    pub quote_amount: f64,
    pub liquidity_before: f64,
    pub liquidity_after: f64,
    pub tx_hash: Option<String>,
    pub wallet_address: Option<String>,
    pub timestamp: DateTime<Utc>,
}

impl From<LiquidityHistoryRow> for LiquidityHistory {
    fn from(row: LiquidityHistoryRow) -> Self {
        LiquidityHistory {
            id: row.id,
            pool_id: row.pool_id,
            chain: Chain::from_str(&row.chain).unwrap_or_default(),
            event_type: LiquidityEventType::from_str(&row.event_type),
            amount_usd: row.amount_usd,
            base_amount: row.base_amount,
            quote_amount: row.quote_amount,
            liquidity_before: row.liquidity_before,
            liquidity_after: row.liquidity_after,
            tx_hash: row.tx_hash,
            wallet_address: row.wallet_address,
            timestamp: DateTime::parse_from_rfc3339(&row.timestamp)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now()),
        }
    }
}

/// 隐世聪明钱行
#[derive(Debug, Clone, FromRow)]
pub struct HiddenSmartMoneyRow {
    pub id: String,
    pub address: String,
    pub chain: String,
    pub source_address: String,
    pub correlation_count: i32,
    pub correlation_rate: f64,
    pub avg_profit: f64,
    pub win_rate: f64,
    pub confidence: f64,
    pub status: String,
    pub discovered_at: String,
    pub verified_at: Option<String>,
}

/// 隐世聪明钱
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HiddenSmartMoney {
    pub id: String,
    pub address: String,
    pub chain: Chain,
    pub source_address: String,
    pub correlation_count: u32,
    pub correlation_rate: f64,
    pub avg_profit: f64,
    pub win_rate: f64,
    pub confidence: f64,
    pub status: String,
    pub discovered_at: DateTime<Utc>,
    pub verified_at: Option<DateTime<Utc>>,
}

impl From<HiddenSmartMoneyRow> for HiddenSmartMoney {
    fn from(row: HiddenSmartMoneyRow) -> Self {
        HiddenSmartMoney {
            id: row.id,
            address: row.address,
            chain: Chain::from_str(&row.chain).unwrap_or_default(),
            source_address: row.source_address,
            correlation_count: row.correlation_count as u32,
            correlation_rate: row.correlation_rate,
            avg_profit: row.avg_profit,
            win_rate: row.win_rate,
            confidence: row.confidence,
            status: row.status,
            discovered_at: DateTime::parse_from_rfc3339(&row.discovered_at)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now()),
            verified_at: row.verified_at.and_then(|s| {
                DateTime::parse_from_rfc3339(&s)
                    .map(|dt| dt.with_timezone(&Utc))
                    .ok()
            }),
        }
    }
}

/// DEV类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeployerType {
    /// 优质DEV：成功率>30%，无跑路记录
    Quality,
    /// 普通DEV：成功率10-30%
    Normal,
    /// 连续发盘者：部署>10个，成功率<10%
    SerialDeployer,
    /// 跑路专业户：跑路率>50%
    Rugger,
    /// 新DEV：首次部署
    New,
}

impl DeployerType {
    pub fn as_str(&self) -> &'static str {
        match self {
            DeployerType::Quality => "quality",
            DeployerType::Normal => "normal",
            DeployerType::SerialDeployer => "serial_deployer",
            DeployerType::Rugger => "rugger",
            DeployerType::New => "new",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "quality" => DeployerType::Quality,
            "normal" => DeployerType::Normal,
            "serial_deployer" => DeployerType::SerialDeployer,
            "rugger" => DeployerType::Rugger,
            _ => DeployerType::New,
        }
    }
}

/// DEV信誉行
#[derive(Debug, Clone, FromRow)]
pub struct DeployerReputationRow {
    pub id: String,
    pub address: String,
    pub chain: String,
    pub total_deployments: i32,
    pub successful_tokens: i32,
    pub rugged_tokens: i32,
    pub success_rate: f64,
    pub rug_rate: f64,
    pub reputation_score: f64,
    pub dev_type: String,
    pub is_blacklisted: i32,
    pub is_whitelisted: i32,
    pub first_deployment_at: Option<String>,
    pub last_deployment_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

/// DEV信誉
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeployerReputation {
    pub id: String,
    pub address: String,
    pub chain: Chain,
    pub total_deployments: u32,
    pub successful_tokens: u32,
    pub rugged_tokens: u32,
    pub success_rate: f64,
    pub rug_rate: f64,
    pub reputation_score: f64,
    pub dev_type: DeployerType,
    pub is_blacklisted: bool,
    pub is_whitelisted: bool,
    pub first_deployment_at: Option<DateTime<Utc>>,
    pub last_deployment_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<DeployerReputationRow> for DeployerReputation {
    fn from(row: DeployerReputationRow) -> Self {
        DeployerReputation {
            id: row.id,
            address: row.address,
            chain: Chain::from_str(&row.chain).unwrap_or_default(),
            total_deployments: row.total_deployments as u32,
            successful_tokens: row.successful_tokens as u32,
            rugged_tokens: row.rugged_tokens as u32,
            success_rate: row.success_rate,
            rug_rate: row.rug_rate,
            reputation_score: row.reputation_score,
            dev_type: DeployerType::from_str(&row.dev_type),
            is_blacklisted: row.is_blacklisted != 0,
            is_whitelisted: row.is_whitelisted != 0,
            first_deployment_at: row.first_deployment_at.and_then(|s| {
                DateTime::parse_from_rfc3339(&s)
                    .map(|dt| dt.with_timezone(&Utc))
                    .ok()
            }),
            last_deployment_at: row.last_deployment_at.and_then(|s| {
                DateTime::parse_from_rfc3339(&s)
                    .map(|dt| dt.with_timezone(&Utc))
                    .ok()
            }),
            created_at: DateTime::parse_from_rfc3339(&row.created_at)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now()),
            updated_at: DateTime::parse_from_rfc3339(&row.updated_at)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now()),
        }
    }
}

/// DEV部署的代币行
#[derive(Debug, Clone, FromRow)]
pub struct DeployerTokenRow {
    pub id: String,
    pub deployer_address: String,
    pub token_address: String,
    pub chain: String,
    pub token_symbol: Option<String>,
    pub token_name: Option<String>,
    pub max_market_cap: f64,
    pub current_market_cap: f64,
    pub is_rugged: i32,
    pub rug_type: Option<String>,
    pub deployed_at: String,
    pub rugged_at: Option<String>,
}

/// DEV部署的代币
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeployerToken {
    pub id: String,
    pub deployer_address: String,
    pub token_address: String,
    pub chain: Chain,
    pub token_symbol: Option<String>,
    pub token_name: Option<String>,
    pub max_market_cap: f64,
    pub current_market_cap: f64,
    pub is_rugged: bool,
    pub rug_type: Option<String>,
    pub deployed_at: DateTime<Utc>,
    pub rugged_at: Option<DateTime<Utc>>,
}

impl From<DeployerTokenRow> for DeployerToken {
    fn from(row: DeployerTokenRow) -> Self {
        DeployerToken {
            id: row.id,
            deployer_address: row.deployer_address,
            token_address: row.token_address,
            chain: Chain::from_str(&row.chain).unwrap_or_default(),
            token_symbol: row.token_symbol,
            token_name: row.token_name,
            max_market_cap: row.max_market_cap,
            current_market_cap: row.current_market_cap,
            is_rugged: row.is_rugged != 0,
            rug_type: row.rug_type,
            deployed_at: DateTime::parse_from_rfc3339(&row.deployed_at)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now()),
            rugged_at: row.rugged_at.and_then(|s| {
                DateTime::parse_from_rfc3339(&s)
                    .map(|dt| dt.with_timezone(&Utc))
                    .ok()
            }),
        }
    }
}

/// 筹码分布行
#[derive(Debug, Clone, FromRow)]
pub struct ChipsDistributionRow {
    pub id: String,
    pub chain: String,
    pub token_address: String,
    pub total_holders: i32,
    pub top1_percent: f64,
    pub top5_percent: f64,
    pub top10_percent: f64,
    pub top20_percent: f64,
    pub top50_percent: f64,
    pub dev_holding_percent: f64,
    pub sniper_holding_percent: f64,
    pub smart_money_holding_percent: f64,
    pub concentration_score: f64,
    pub updated_at: String,
}

/// 筹码分布
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChipsDistribution {
    pub id: String,
    pub chain: Chain,
    pub token_address: String,
    pub total_holders: u32,
    pub top1_percent: f64,
    pub top5_percent: f64,
    pub top10_percent: f64,
    pub top20_percent: f64,
    pub top50_percent: f64,
    pub dev_holding_percent: f64,
    pub sniper_holding_percent: f64,
    pub smart_money_holding_percent: f64,
    pub concentration_score: f64,
    pub updated_at: DateTime<Utc>,
}

impl From<ChipsDistributionRow> for ChipsDistribution {
    fn from(row: ChipsDistributionRow) -> Self {
        ChipsDistribution {
            id: row.id,
            chain: Chain::from_str(&row.chain).unwrap_or_default(),
            token_address: row.token_address,
            total_holders: row.total_holders as u32,
            top1_percent: row.top1_percent,
            top5_percent: row.top5_percent,
            top10_percent: row.top10_percent,
            top20_percent: row.top20_percent,
            top50_percent: row.top50_percent,
            dev_holding_percent: row.dev_holding_percent,
            sniper_holding_percent: row.sniper_holding_percent,
            smart_money_holding_percent: row.smart_money_holding_percent,
            concentration_score: row.concentration_score,
            updated_at: DateTime::parse_from_rfc3339(&row.updated_at)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now()),
        }
    }
}

/// 钱包集群类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClusterType {
    /// 庄家集群
    MarketMaker,
    /// 狙击手集群
    Sniper,
    /// 关联钱包
    Related,
    /// 机器人集群
    Bot,
    /// 未知
    Unknown,
}

impl ClusterType {
    pub fn as_str(&self) -> &'static str {
        match self {
            ClusterType::MarketMaker => "market_maker",
            ClusterType::Sniper => "sniper",
            ClusterType::Related => "related",
            ClusterType::Bot => "bot",
            ClusterType::Unknown => "unknown",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "market_maker" => ClusterType::MarketMaker,
            "sniper" => ClusterType::Sniper,
            "related" => ClusterType::Related,
            "bot" => ClusterType::Bot,
            _ => ClusterType::Unknown,
        }
    }
}

/// 钱包集群行
#[derive(Debug, Clone, FromRow)]
pub struct WalletClusterRow {
    pub id: String,
    pub chain: String,
    pub token_address: String,
    pub cluster_id: String,
    pub wallet_addresses: String,
    pub total_holding_percent: f64,
    pub cluster_type: String,
    pub confidence: f64,
    pub detected_at: String,
}

/// 钱包集群
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WalletCluster {
    pub id: String,
    pub chain: Chain,
    pub token_address: String,
    pub cluster_id: String,
    pub wallet_addresses: Vec<String>,
    pub total_holding_percent: f64,
    pub cluster_type: ClusterType,
    pub confidence: f64,
    pub detected_at: DateTime<Utc>,
}

impl From<WalletClusterRow> for WalletCluster {
    fn from(row: WalletClusterRow) -> Self {
        WalletCluster {
            id: row.id,
            chain: Chain::from_str(&row.chain).unwrap_or_default(),
            token_address: row.token_address,
            cluster_id: row.cluster_id,
            wallet_addresses: serde_json::from_str(&row.wallet_addresses).unwrap_or_default(),
            total_holding_percent: row.total_holding_percent,
            cluster_type: ClusterType::from_str(&row.cluster_type),
            confidence: row.confidence,
            detected_at: DateTime::parse_from_rfc3339(&row.detected_at)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now()),
        }
    }
}

/// 回测结果行
#[derive(Debug, Clone, FromRow)]
pub struct BacktestResultRow {
    pub id: String,
    pub strategy_name: String,
    pub strategy_params: String,
    pub chain: Option<String>,
    pub start_date: String,
    pub end_date: String,
    pub initial_capital: f64,
    pub final_capital: f64,
    pub total_return: f64,
    pub total_trades: i32,
    pub winning_trades: i32,
    pub losing_trades: i32,
    pub win_rate: f64,
    pub profit_factor: f64,
    pub max_drawdown: f64,
    pub sharpe_ratio: Option<f64>,
    pub sortino_ratio: Option<f64>,
    pub avg_trade_return: f64,
    pub avg_win: f64,
    pub avg_loss: f64,
    pub created_at: String,
}

/// 回测结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BacktestResult {
    pub id: String,
    pub strategy_name: String,
    pub strategy_params: serde_json::Value,
    pub chain: Option<Chain>,
    pub start_date: DateTime<Utc>,
    pub end_date: DateTime<Utc>,
    pub initial_capital: f64,
    pub final_capital: f64,
    pub total_return: f64,
    pub total_trades: u32,
    pub winning_trades: u32,
    pub losing_trades: u32,
    pub win_rate: f64,
    pub profit_factor: f64,
    pub max_drawdown: f64,
    pub sharpe_ratio: Option<f64>,
    pub sortino_ratio: Option<f64>,
    pub avg_trade_return: f64,
    pub avg_win: f64,
    pub avg_loss: f64,
    pub created_at: DateTime<Utc>,
}

impl From<BacktestResultRow> for BacktestResult {
    fn from(row: BacktestResultRow) -> Self {
        BacktestResult {
            id: row.id,
            strategy_name: row.strategy_name,
            strategy_params: serde_json::from_str(&row.strategy_params)
                .unwrap_or(serde_json::json!({})),
            chain: row.chain.and_then(|c| Chain::from_str(&c)),
            start_date: DateTime::parse_from_rfc3339(&row.start_date)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now()),
            end_date: DateTime::parse_from_rfc3339(&row.end_date)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now()),
            initial_capital: row.initial_capital,
            final_capital: row.final_capital,
            total_return: row.total_return,
            total_trades: row.total_trades as u32,
            winning_trades: row.winning_trades as u32,
            losing_trades: row.losing_trades as u32,
            win_rate: row.win_rate,
            profit_factor: row.profit_factor,
            max_drawdown: row.max_drawdown,
            sharpe_ratio: row.sharpe_ratio,
            sortino_ratio: row.sortino_ratio,
            avg_trade_return: row.avg_trade_return,
            avg_win: row.avg_win,
            avg_loss: row.avg_loss,
            created_at: DateTime::parse_from_rfc3339(&row.created_at)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now()),
        }
    }
}

/// 回测交易行
#[derive(Debug, Clone, FromRow)]
pub struct BacktestTradeRow {
    pub id: String,
    pub backtest_id: String,
    pub token_address: String,
    pub chain: String,
    pub entry_price: f64,
    pub exit_price: f64,
    pub position_size: f64,
    pub pnl: f64,
    pub pnl_percent: f64,
    pub entry_time: String,
    pub exit_time: String,
    pub entry_reason: Option<String>,
    pub exit_reason: Option<String>,
}

/// 回测交易
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BacktestTrade {
    pub id: String,
    pub backtest_id: String,
    pub token_address: String,
    pub chain: Chain,
    pub entry_price: f64,
    pub exit_price: f64,
    pub position_size: f64,
    pub pnl: f64,
    pub pnl_percent: f64,
    pub entry_time: DateTime<Utc>,
    pub exit_time: DateTime<Utc>,
    pub entry_reason: Option<String>,
    pub exit_reason: Option<String>,
}

impl From<BacktestTradeRow> for BacktestTrade {
    fn from(row: BacktestTradeRow) -> Self {
        BacktestTrade {
            id: row.id,
            backtest_id: row.backtest_id,
            token_address: row.token_address,
            chain: Chain::from_str(&row.chain).unwrap_or_default(),
            entry_price: row.entry_price,
            exit_price: row.exit_price,
            position_size: row.position_size,
            pnl: row.pnl,
            pnl_percent: row.pnl_percent,
            entry_time: DateTime::parse_from_rfc3339(&row.entry_time)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now()),
            exit_time: DateTime::parse_from_rfc3339(&row.exit_time)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now()),
            entry_reason: row.entry_reason,
            exit_reason: row.exit_reason,
        }
    }
}

// ==================== v6.0 新增模型 (Phase 19-20) ====================

/// 安全边际等级
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SafetyLevel {
    /// 优秀 (80-100)
    Excellent,
    /// 良好 (60-79)
    Good,
    /// 中等 (40-59)
    Medium,
    /// 较差 (20-39)
    Poor,
    /// 危险 (0-19)
    Danger,
}

impl SafetyLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            SafetyLevel::Excellent => "Excellent",
            SafetyLevel::Good => "Good",
            SafetyLevel::Medium => "Medium",
            SafetyLevel::Poor => "Poor",
            SafetyLevel::Danger => "Danger",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "Excellent" => SafetyLevel::Excellent,
            "Good" => SafetyLevel::Good,
            "Medium" => SafetyLevel::Medium,
            "Poor" => SafetyLevel::Poor,
            "Danger" => SafetyLevel::Danger,
            _ => SafetyLevel::Medium,
        }
    }

    pub fn from_score(score: f64) -> Self {
        if score >= 80.0 {
            SafetyLevel::Excellent
        } else if score >= 60.0 {
            SafetyLevel::Good
        } else if score >= 40.0 {
            SafetyLevel::Medium
        } else if score >= 20.0 {
            SafetyLevel::Poor
        } else {
            SafetyLevel::Danger
        }
    }
}

/// 买入建议
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BuyAdvice {
    /// 最佳买入点：当前价格 ≤ 庄家成本位
    Best,
    /// 安全买入：当前价格 ≤ 庄家成本位 × 1.5
    Safe,
    /// 风险买入：当前价格 ≤ 庄家成本位 × 2
    Risky,
    /// 避免买入：当前价格 > 庄家成本位 × 2
    Avoid,
}

impl BuyAdvice {
    pub fn as_str(&self) -> &'static str {
        match self {
            BuyAdvice::Best => "Best",
            BuyAdvice::Safe => "Safe",
            BuyAdvice::Risky => "Risky",
            BuyAdvice::Avoid => "Avoid",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "Best" => BuyAdvice::Best,
            "Safe" => BuyAdvice::Safe,
            "Risky" => BuyAdvice::Risky,
            "Avoid" => BuyAdvice::Avoid,
            _ => BuyAdvice::Risky,
        }
    }

    pub fn from_price_ratio(ratio: f64) -> Self {
        if ratio <= 1.0 {
            BuyAdvice::Best
        } else if ratio <= 1.5 {
            BuyAdvice::Safe
        } else if ratio <= 2.0 {
            BuyAdvice::Risky
        } else {
            BuyAdvice::Avoid
        }
    }
}

/// 安全边际评分行
#[derive(Debug, Clone, FromRow)]
pub struct SafetyMarginScoreRow {
    pub id: String,
    pub chain: String,
    pub token_address: String,
    pub current_price: f64,
    pub maker_cost_price: Option<f64>,
    pub chips_concentration_score: f64,
    pub liquidity_depth_score: f64,
    pub dev_reputation_score: f64,
    pub safety_margin_score: f64,
    pub safety_level: String,
    pub buy_advice: String,
    pub price_to_cost_ratio: Option<f64>,
    pub advice_reason: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

/// 安全边际评分
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SafetyMarginScore {
    pub id: String,
    pub chain: Chain,
    pub token_address: String,
    pub current_price: f64,
    pub maker_cost_price: Option<f64>,
    pub chips_concentration_score: f64,
    pub liquidity_depth_score: f64,
    pub dev_reputation_score: f64,
    pub safety_margin_score: f64,
    pub safety_level: SafetyLevel,
    pub buy_advice: BuyAdvice,
    pub price_to_cost_ratio: Option<f64>,
    pub advice_reason: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<SafetyMarginScoreRow> for SafetyMarginScore {
    fn from(row: SafetyMarginScoreRow) -> Self {
        SafetyMarginScore {
            id: row.id,
            chain: Chain::from_str(&row.chain).unwrap_or_default(),
            token_address: row.token_address,
            current_price: row.current_price,
            maker_cost_price: row.maker_cost_price,
            chips_concentration_score: row.chips_concentration_score,
            liquidity_depth_score: row.liquidity_depth_score,
            dev_reputation_score: row.dev_reputation_score,
            safety_margin_score: row.safety_margin_score,
            safety_level: SafetyLevel::from_str(&row.safety_level),
            buy_advice: BuyAdvice::from_str(&row.buy_advice),
            price_to_cost_ratio: row.price_to_cost_ratio,
            advice_reason: row.advice_reason,
            created_at: DateTime::parse_from_rfc3339(&row.created_at)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now()),
            updated_at: DateTime::parse_from_rfc3339(&row.updated_at)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now()),
        }
    }
}

/// 叙事类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NarrativeType {
    /// 短期热点
    ShortTerm,
    /// 中期趋势
    MidTerm,
    /// 长期叙事
    LongTerm,
}

impl NarrativeType {
    pub fn as_str(&self) -> &'static str {
        match self {
            NarrativeType::ShortTerm => "ShortTerm",
            NarrativeType::MidTerm => "MidTerm",
            NarrativeType::LongTerm => "LongTerm",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "ShortTerm" => Some(NarrativeType::ShortTerm),
            "MidTerm" => Some(NarrativeType::MidTerm),
            "LongTerm" => Some(NarrativeType::LongTerm),
            _ => None,
        }
    }
}

/// 注意力趋势
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AttentionTrend {
    /// 快速上升
    RapidRise,
    /// 上升
    Rising,
    /// 稳定
    Stable,
    /// 下降
    Falling,
    /// 快速下降
    RapidFall,
}

impl AttentionTrend {
    pub fn as_str(&self) -> &'static str {
        match self {
            AttentionTrend::RapidRise => "RapidRise",
            AttentionTrend::Rising => "Rising",
            AttentionTrend::Stable => "Stable",
            AttentionTrend::Falling => "Falling",
            AttentionTrend::RapidFall => "RapidFall",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "RapidRise" => AttentionTrend::RapidRise,
            "Rising" => AttentionTrend::Rising,
            "Stable" => AttentionTrend::Stable,
            "Falling" => AttentionTrend::Falling,
            "RapidFall" => AttentionTrend::RapidFall,
            _ => AttentionTrend::Stable,
        }
    }
}

/// 注意力指标行
#[derive(Debug, Clone, FromRow)]
pub struct AttentionMetricsRow {
    pub id: String,
    pub chain: String,
    pub token_address: String,
    pub internal_query_count: i32,
    pub internal_query_score: f64,
    pub social_mentions: i32,
    pub social_sentiment: f64,
    pub social_score: f64,
    pub narrative_type: Option<String>,
    pub narrative_score: f64,
    pub narrative_analysis: Option<String>,
    pub total_attention_score: f64,
    pub attention_trend: String,
    pub created_at: String,
    pub updated_at: String,
}

/// 注意力指标
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttentionMetrics {
    pub id: String,
    pub chain: Chain,
    pub token_address: String,
    pub internal_query_count: u32,
    pub internal_query_score: f64,
    pub social_mentions: u32,
    pub social_sentiment: f64,
    pub social_score: f64,
    pub narrative_type: Option<NarrativeType>,
    pub narrative_score: f64,
    pub narrative_analysis: Option<String>,
    pub total_attention_score: f64,
    pub attention_trend: AttentionTrend,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<AttentionMetricsRow> for AttentionMetrics {
    fn from(row: AttentionMetricsRow) -> Self {
        AttentionMetrics {
            id: row.id,
            chain: Chain::from_str(&row.chain).unwrap_or_default(),
            token_address: row.token_address,
            internal_query_count: row.internal_query_count as u32,
            internal_query_score: row.internal_query_score,
            social_mentions: row.social_mentions as u32,
            social_sentiment: row.social_sentiment,
            social_score: row.social_score,
            narrative_type: row.narrative_type.and_then(|s| NarrativeType::from_str(&s)),
            narrative_score: row.narrative_score,
            narrative_analysis: row.narrative_analysis,
            total_attention_score: row.total_attention_score,
            attention_trend: AttentionTrend::from_str(&row.attention_trend),
            created_at: DateTime::parse_from_rfc3339(&row.created_at)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now()),
            updated_at: DateTime::parse_from_rfc3339(&row.updated_at)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now()),
        }
    }
}

/// 注意力历史行
#[derive(Debug, Clone, FromRow)]
pub struct AttentionHistoryRow {
    pub id: String,
    pub chain: String,
    pub token_address: String,
    pub attention_score: f64,
    pub internal_score: f64,
    pub social_score: f64,
    pub narrative_score: f64,
    pub timestamp: String,
}

/// 注意力历史
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttentionHistory {
    pub id: String,
    pub chain: Chain,
    pub token_address: String,
    pub attention_score: f64,
    pub internal_score: f64,
    pub social_score: f64,
    pub narrative_score: f64,
    pub timestamp: DateTime<Utc>,
}

impl From<AttentionHistoryRow> for AttentionHistory {
    fn from(row: AttentionHistoryRow) -> Self {
        AttentionHistory {
            id: row.id,
            chain: Chain::from_str(&row.chain).unwrap_or_default(),
            token_address: row.token_address,
            attention_score: row.attention_score,
            internal_score: row.internal_score,
            social_score: row.social_score,
            narrative_score: row.narrative_score,
            timestamp: DateTime::parse_from_rfc3339(&row.timestamp)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now()),
        }
    }
}
