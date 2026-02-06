//! 链上神器 - 核心业务逻辑库

pub mod algorithms;
pub mod engines;
pub mod scanner;
pub mod services;

// Re-export specific items to avoid ambiguity
pub use algorithms::{
    AddressScoringAlgorithm, ChipsAnalysis, ChipsAnalyzer, ChipsFlowAnalysis, ChipsRiskLevel,
    ClusterType, CombinedSignal, CorrelationAnalysisResult, CorrelationAnalyzer, DeployedToken,
    DeployerAnalysis, DeployerAnalyzer, DeployerRiskLevel, DeployerType, DetectionEvidence,
    FlowDirection, HiddenSmartMoneyCandidate, HolderInfo, HoldingDistribution, LiquidityAnalysis,
    LiquidityAnalyzer, LiquidityChangeEvent, LiquidityChangeSeverity, LiquidityChangeType,
    LiquidityRiskLevel, MakerCostEstimate, MarketMakerAnalysis, MarketMakerDetection,
    MarketMakerDetector, MarketMakerPattern, MarketMakerSeverity, PoolData, PriceRecord,
    RsiCalculator, RsiResult, RsiSignal, RugType, SlippageEstimates, SmartMoneyCandidate,
    SmartMoneyDiscovery, SmartMoneyWalletTrade, TechnicalSignalResult, TokenRiskAlgorithm,
    TokenRiskAnalysis, TradeRecord, TrendingAggregator, TrendingData, WhaleInfo,
};

pub use engines::{
    AddressScreener, AiSignalEngine, AllTrending, BacktestConfig, BacktestEngine, BacktestResult,
    BacktestSignal, BacktestTrade, CacheStats, DiscoveryEngine, DiscoveryStats, EquityPoint,
    GradeDistribution, ImportResult, LiquidityChangeRecord, LiquidityEventType, LiquidityMonitor,
    LiquidityMonitorConfig, MonitorConfig, MonitorEngine, NewPairFilter, NewTokenSnipeStrategy,
    Position, PriceCandle, PriceImpactLevel, PriceImpactResult, QuickRiskResult, RsiBottomStrategy,
    SignalProcessor, SignalProcessorConfig, SmartMoneyFollowStrategy, StrategyDecision,
    TechnicalAnalysisResult, TechnicalSignalConfig, TechnicalSignalEngine, TokenAnalysisResult,
    TokenAnalyzer, TradingStrategy, TransactionInput, TrendingAnalyzer, TrendingStats,
};

pub use scanner::*;
pub use services::*;
