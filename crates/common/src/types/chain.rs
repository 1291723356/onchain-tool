//! 链类型定义

use serde::{Deserialize, Serialize};
use std::fmt;

/// 支持的区块链类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Chain {
    Solana,
    Ethereum,
    Bsc,
    Base,
    Tron,
}

impl Chain {
    /// 获取链的显示名称
    pub fn display_name(&self) -> &'static str {
        match self {
            Chain::Solana => "Solana",
            Chain::Ethereum => "Ethereum",
            Chain::Bsc => "BSC",
            Chain::Base => "Base",
            Chain::Tron => "Tron",
        }
    }

    /// 获取链的原生代币符号
    pub fn native_token(&self) -> &'static str {
        match self {
            Chain::Solana => "SOL",
            Chain::Ethereum => "ETH",
            Chain::Bsc => "BNB",
            Chain::Base => "ETH",
            Chain::Tron => "TRX",
        }
    }

    /// 获取链的区块浏览器 URL 前缀
    pub fn explorer_url(&self) -> &'static str {
        match self {
            Chain::Solana => "https://solscan.io",
            Chain::Ethereum => "https://etherscan.io",
            Chain::Bsc => "https://bscscan.com",
            Chain::Base => "https://basescan.org",
            Chain::Tron => "https://tronscan.org",
        }
    }

    /// 从字符串解析链类型
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "sol" | "solana" => Some(Chain::Solana),
            "eth" | "ethereum" => Some(Chain::Ethereum),
            "bsc" | "bnb" => Some(Chain::Bsc),
            "base" => Some(Chain::Base),
            "tron" | "trx" => Some(Chain::Tron),
            _ => None,
        }
    }

    /// 获取所有支持的链
    pub fn all() -> Vec<Chain> {
        vec![
            Chain::Solana,
            Chain::Ethereum,
            Chain::Bsc,
            Chain::Base,
            Chain::Tron,
        ]
    }
}

impl fmt::Display for Chain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.display_name())
    }
}

impl Default for Chain {
    fn default() -> Self {
        Chain::Solana
    }
}
