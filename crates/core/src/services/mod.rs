//! 服务模块

pub mod cache;
pub mod dex;
pub mod dexscreener;
pub mod gmgn;
pub mod grok;
pub mod python_gmgn;

// 新增开源服务模块
pub mod aggregator;
pub mod graph;
pub mod onchain;
pub mod security;

pub use cache::{CacheManager, CacheService};
pub use dexscreener::DexScreenerService;
pub use gmgn::{GmgnService, PumpToken, SnipeSignal, SnipeSignalType, SnipedToken};
pub use grok::GrokService;
pub use python_gmgn::PythonGmgnClient;

// 导出新服务
pub use aggregator::{DataAggregator, DataAggregatorConfig, DataSource};
pub use graph::{SubgraphClient, SubgraphConfig};
pub use onchain::{OnchainTokenService, OnchainWalletService, PriceService, ProviderManager};
pub use security::{
    ContractAnalyzer, ContractRiskLevel, ContractRiskResult, HoneypotDetector, HoneypotResult,
    HoneypotRisk,
};

// 导出 DEX 服务
pub use dex::{
    BestQuote, DexAggregator, DexQuote, DexSource, OkxDexService, OneInchService, SwapQuoteParams,
};

// 条件导出
#[cfg(feature = "evm")]
pub use onchain::EvmProvider;

#[cfg(feature = "solana")]
pub use onchain::SolanaProvider;
