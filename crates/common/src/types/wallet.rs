//! 钱包/地址类型定义

use super::chain::Chain;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// 地址评分等级
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum AddressGrade {
    D, // <40
    C, // 40-54
    B, // 55-69
    A, // 70-84
    S, // 85+
}

impl AddressGrade {
    /// 从分数计算等级
    pub fn from_score(score: f64) -> Self {
        match score {
            s if s >= 85.0 => AddressGrade::S,
            s if s >= 70.0 => AddressGrade::A,
            s if s >= 55.0 => AddressGrade::B,
            s if s >= 40.0 => AddressGrade::C,
            _ => AddressGrade::D,
        }
    }

    /// 获取等级的显示颜色 (CSS 类名)
    pub fn color_class(&self) -> &'static str {
        match self {
            AddressGrade::S => "grade-s",
            AddressGrade::A => "grade-a",
            AddressGrade::B => "grade-b",
            AddressGrade::C => "grade-c",
            AddressGrade::D => "grade-d",
        }
    }

    /// 获取等级描述
    pub fn description(&self) -> &'static str {
        match self {
            AddressGrade::S => "顶级聪明钱",
            AddressGrade::A => "优质地址",
            AddressGrade::B => "良好地址",
            AddressGrade::C => "普通地址",
            AddressGrade::D => "低质量地址",
        }
    }
}

impl std::fmt::Display for AddressGrade {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AddressGrade::S => write!(f, "S"),
            AddressGrade::A => write!(f, "A"),
            AddressGrade::B => write!(f, "B"),
            AddressGrade::C => write!(f, "C"),
            AddressGrade::D => write!(f, "D"),
        }
    }
}

/// 钱包地址信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WalletAddress {
    pub id: Uuid,
    pub address: String,
    pub chain: Chain,
    pub label: Option<String>,
    pub tags: Vec<String>,
    pub score: f64,
    pub grade: AddressGrade,
    pub stats: WalletStats,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl WalletAddress {
    pub fn new(address: String, chain: Chain) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            address,
            chain,
            label: None,
            tags: Vec::new(),
            score: 0.0,
            grade: AddressGrade::D,
            stats: WalletStats::default(),
            created_at: now,
            updated_at: now,
        }
    }

    pub fn update_score(&mut self, score: f64) {
        self.score = score;
        self.grade = AddressGrade::from_score(score);
        self.updated_at = Utc::now();
    }
}

/// 钱包统计数据
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WalletStats {
    /// 总交易次数
    pub total_trades: u64,
    /// 盈利交易次数
    pub winning_trades: u64,
    /// 胜率
    pub win_rate: f64,
    /// 总盈亏 (USD)
    pub total_pnl: f64,
    /// 已实现盈亏
    pub realized_pnl: f64,
    /// 未实现盈亏
    pub unrealized_pnl: f64,
    /// 平均持仓时间 (小时)
    pub avg_holding_time: f64,
    /// 最大单笔盈利
    pub max_profit: f64,
    /// 最大单笔亏损
    pub max_loss: f64,
    /// 7天盈亏
    pub pnl_7d: f64,
    /// 30天盈亏
    pub pnl_30d: f64,
    /// 活跃代币数量
    pub active_tokens: u32,
}

/// 地址筛选条件
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AddressFilter {
    pub chain: Option<Chain>,
    pub min_score: Option<f64>,
    pub max_score: Option<f64>,
    pub min_grade: Option<AddressGrade>,
    pub min_win_rate: Option<f64>,
    pub min_pnl: Option<f64>,
    pub tags: Option<Vec<String>>,
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

/// 地址排序方式
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AddressSortBy {
    #[default]
    Score,
    WinRate,
    TotalPnl,
    Pnl7d,
    Pnl30d,
    TotalTrades,
    CreatedAt,
}
