//! 信号类型定义

use super::{chain::Chain, wallet::WalletAddress};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// 信号类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SignalType {
    /// 聪明钱买入
    SmartMoneyBuy,
    /// 聪明钱卖出
    SmartMoneySell,
    /// 大额交易
    LargeTransaction,
    /// 新代币早期买入
    NewTokenEarlyBuy,
    /// 异常资金流动
    AbnormalFlow,
    /// 鲸鱼活动
    WhaleActivity,
    /// 趋势突破
    TrendingBreakout,
    /// RSI 超卖买入
    RsiOversoldBuy,
    /// RSI 超买卖出
    RsiOverboughtSell,
    /// RSI + 成交量买入
    RsiVolumeBuy,
    /// RSI + 成交量卖出
    RsiVolumeSell,
    /// 庄家检测
    MarketMakerDetected,
    /// 新聪明钱发现
    NewSmartMoneyDiscovered,
}

impl SignalType {
    pub fn display_name(&self) -> &'static str {
        match self {
            SignalType::SmartMoneyBuy => "聪明钱买入",
            SignalType::SmartMoneySell => "聪明钱卖出",
            SignalType::LargeTransaction => "大额交易",
            SignalType::NewTokenEarlyBuy => "新币早期买入",
            SignalType::AbnormalFlow => "异常资金流",
            SignalType::WhaleActivity => "鲸鱼活动",
            SignalType::TrendingBreakout => "趋势突破",
            SignalType::RsiOversoldBuy => "RSI超卖买入",
            SignalType::RsiOverboughtSell => "RSI超买卖出",
            SignalType::RsiVolumeBuy => "RSI+量买入",
            SignalType::RsiVolumeSell => "RSI+量卖出",
            SignalType::MarketMakerDetected => "庄家检测",
            SignalType::NewSmartMoneyDiscovered => "新聪明钱",
        }
    }

    pub fn icon(&self) -> &'static str {
        match self {
            SignalType::SmartMoneyBuy => "💰",
            SignalType::SmartMoneySell => "📤",
            SignalType::LargeTransaction => "🐋",
            SignalType::NewTokenEarlyBuy => "🆕",
            SignalType::AbnormalFlow => "⚠️",
            SignalType::WhaleActivity => "🐳",
            SignalType::TrendingBreakout => "📈",
            SignalType::RsiOversoldBuy => "📉",
            SignalType::RsiOverboughtSell => "📊",
            SignalType::RsiVolumeBuy => "🔥",
            SignalType::RsiVolumeSell => "❄️",
            SignalType::MarketMakerDetected => "🎭",
            SignalType::NewSmartMoneyDiscovered => "🔍",
        }
    }

    /// 是否为技术分析信号
    pub fn is_technical(&self) -> bool {
        matches!(
            self,
            SignalType::RsiOversoldBuy
                | SignalType::RsiOverboughtSell
                | SignalType::RsiVolumeBuy
                | SignalType::RsiVolumeSell
        )
    }

    /// 是否为买入信号
    pub fn is_buy_signal(&self) -> bool {
        matches!(
            self,
            SignalType::SmartMoneyBuy
                | SignalType::NewTokenEarlyBuy
                | SignalType::RsiOversoldBuy
                | SignalType::RsiVolumeBuy
        )
    }

    /// 是否为卖出信号
    pub fn is_sell_signal(&self) -> bool {
        matches!(
            self,
            SignalType::SmartMoneySell | SignalType::RsiOverboughtSell | SignalType::RsiVolumeSell
        )
    }

    /// 是否为警告信号
    pub fn is_warning(&self) -> bool {
        matches!(
            self,
            SignalType::AbnormalFlow | SignalType::MarketMakerDetected
        )
    }
}

impl std::fmt::Display for SignalType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.display_name())
    }
}

/// 信号强度
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum SignalStrength {
    Weak,
    Moderate,
    Strong,
    VeryStrong,
}

impl SignalStrength {
    pub fn from_score(score: f64) -> Self {
        match score {
            s if s >= 80.0 => SignalStrength::VeryStrong,
            s if s >= 60.0 => SignalStrength::Strong,
            s if s >= 40.0 => SignalStrength::Moderate,
            _ => SignalStrength::Weak,
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            SignalStrength::Weak => "弱",
            SignalStrength::Moderate => "中等",
            SignalStrength::Strong => "强",
            SignalStrength::VeryStrong => "非常强",
        }
    }
}

/// 交易信号
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Signal {
    pub id: Uuid,
    pub signal_type: SignalType,
    pub strength: SignalStrength,
    pub chain: Chain,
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
    pub created_at: DateTime<Utc>,
    pub is_read: bool,
}

impl Signal {
    pub fn new(
        signal_type: SignalType,
        chain: Chain,
        token_address: String,
        token_symbol: String,
        description: String,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            signal_type,
            strength: SignalStrength::Moderate,
            chain,
            token_address,
            token_symbol,
            wallet_address: None,
            wallet_grade: None,
            tx_hash: None,
            amount_usd: 0.0,
            price_at_signal: 0.0,
            description,
            ai_analysis: None,
            confidence: 0.0,
            created_at: Utc::now(),
            is_read: false,
        }
    }

    pub fn with_wallet(mut self, address: &WalletAddress) -> Self {
        self.wallet_address = Some(address.address.clone());
        self.wallet_grade = Some(address.grade.to_string());
        self
    }

    pub fn with_strength(mut self, score: f64) -> Self {
        self.strength = SignalStrength::from_score(score);
        self.confidence = score;
        self
    }

    pub fn with_ai_analysis(mut self, analysis: String) -> Self {
        self.ai_analysis = Some(analysis);
        self
    }
}

/// AI 分析请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiAnalysisRequest {
    pub token_address: String,
    pub chain: Chain,
    pub context: Option<String>,
}

/// AI 分析响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiAnalysisResponse {
    pub token_address: String,
    pub chain: Chain,
    pub summary: String,
    pub risk_assessment: String,
    pub opportunity_score: f64,
    pub key_points: Vec<String>,
    pub recommendation: String,
    pub generated_at: DateTime<Utc>,
}

/// 信号筛选条件
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SignalFilter {
    pub chain: Option<Chain>,
    pub signal_types: Option<Vec<SignalType>>,
    pub min_strength: Option<SignalStrength>,
    pub min_amount_usd: Option<f64>,
    pub unread_only: Option<bool>,
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

/// WebSocket 信号消息
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum WsMessage {
    /// 新信号
    NewSignal(Signal),
    /// 价格更新
    PriceUpdate {
        token_address: String,
        chain: Chain,
        price: f64,
        change_24h: f64,
    },
    /// 心跳
    Ping,
    /// 心跳响应
    Pong,
    /// 订阅确认
    Subscribed { channels: Vec<String> },
    /// 错误
    Error { message: String },
}
