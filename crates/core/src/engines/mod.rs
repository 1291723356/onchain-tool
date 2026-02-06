//! 业务引擎模块

pub mod address_screener;
pub mod ai_signal;
pub mod backtesting;
pub mod discovery;
pub mod liquidity_monitor;
pub mod monitor;
pub mod signal_processor;
pub mod technical_signal;
pub mod token_analyzer;
pub mod trending;

pub use address_screener::{AddressScreener, GradeDistribution, ImportResult};
pub use ai_signal::{AiSignalEngine, TransactionInput};
pub use backtesting::{
    BacktestConfig, BacktestEngine, BacktestResult, BacktestSignal, BacktestTrade, EquityPoint,
    NewTokenSnipeStrategy, Position, PriceCandle, RsiBottomStrategy, SmartMoneyFollowStrategy,
    StrategyDecision, TradingStrategy,
};
pub use discovery::{DiscoveryEngine, DiscoveryStats, NewPairFilter};
pub use liquidity_monitor::{
    CacheStats, LiquidityChangeRecord, LiquidityEventType, LiquidityMonitor,
    LiquidityMonitorConfig, PriceImpactLevel, PriceImpactResult,
};
pub use monitor::{MonitorConfig, MonitorEngine};
pub use signal_processor::{SignalProcessor, SignalProcessorConfig};
pub use technical_signal::{TechnicalAnalysisResult, TechnicalSignalConfig, TechnicalSignalEngine};
pub use token_analyzer::{QuickRiskResult, TokenAnalysisResult, TokenAnalyzer};
pub use trending::{AllTrending, TrendingAnalyzer, TrendingStats};
