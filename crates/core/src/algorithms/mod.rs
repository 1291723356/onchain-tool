//! 算法模块

pub mod address_scoring;
pub mod chips_analyzer;
pub mod correlation_analyzer;
pub mod deployer_analyzer;
pub mod liquidity_analyzer;
pub mod market_maker;
pub mod safety_margin;
pub mod smart_money_discovery;
pub mod technical;
pub mod token_risk;
pub mod trending;

pub use address_scoring::AddressScoringAlgorithm;
pub use chips_analyzer::{
    ChipsAnalysis, ChipsAnalyzer, ChipsFlowAnalysis, ChipsRiskLevel, ClusterType, FlowDirection,
    HolderInfo, HoldingDistribution, PricePoint, SellingPattern, SellingPatternAnalysis,
    TradeInfo as ChipsTradeInfo, WalletCluster as ChipsWalletCluster, WhaleInfo,
};
pub use correlation_analyzer::{
    AggregatedCandidate, BatchAnalysisResult, CorrelationAnalysisResult, CorrelationAnalyzer,
    EarlyBuyInfo, HiddenSmartMoneyCandidate, ProfitableToken,
    TradeRecord as CorrelationTradeRecord,
};
pub use deployer_analyzer::{
    DeployedToken, DeployerAnalysis, DeployerAnalyzer, DeployerRiskLevel, DeployerType, RugType,
    TokenAnalysis as DeployerTokenAnalysis,
};
pub use liquidity_analyzer::{
    LiquidityAnalysis, LiquidityAnalyzer, LiquidityChangeEvent, LiquidityChangeSeverity,
    LiquidityChangeType, LiquidityRiskLevel, MakerCostEstimate, PoolData, SlippageEstimates,
};
pub use market_maker::{
    DetectionEvidence, MarketMakerAnalysis, MarketMakerDetection, MarketMakerDetector,
    MarketMakerPattern, MarketMakerSeverity, PriceRecord, TradeRecord,
};
pub use safety_margin::{
    BuyAdvice, ChipsConcentrationInput, DevReputationInput, DimensionDetails, LiquidityDepthInput,
    MakerCostInput, SafetyLevel, SafetyMarginCalculator, SafetyMarginInput, SafetyMarginResult,
};
pub use smart_money_discovery::{
    CandidateStatus, ConfidenceLevel, DiscoveryResult, EarlyBuyRecord, EarlyBuySummary,
    SmartMoneyCandidate, SmartMoneyDiscovery, WalletTrade as SmartMoneyWalletTrade,
};
pub use technical::{
    CombinedSignal, PricePoint as TechnicalPricePoint, RsiCalculator, RsiResult, RsiSignal,
    TechnicalSignalResult,
};
pub use token_risk::{TokenRiskAlgorithm, TokenRiskAnalysis};
pub use trending::{TrendingAggregator, TrendingData};
