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
