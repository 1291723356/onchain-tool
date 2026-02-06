//! 技术信号引擎

use crate::algorithms::{
    CombinedSignal, MarketMakerAnalysis, MarketMakerDetector, MarketMakerPattern, PriceRecord,
    RsiCalculator, RsiSignal, SmartMoneyCandidate, SmartMoneyDiscovery,
    TechnicalPricePoint as PricePoint, TradeRecord,
};
use common::{Chain, Signal, SignalType};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::debug;

/// 技术信号引擎配置
#[derive(Debug, Clone)]
pub struct TechnicalSignalConfig {
    /// RSI 周期
    pub rsi_period: usize,
    /// RSI 超买阈值
    pub rsi_overbought: f64,
    /// RSI 超卖阈值
    pub rsi_oversold: f64,
    /// 庄家检测时间窗口 (秒)
    pub mm_time_window_seconds: u64,
    /// 最小协调钱包数
    pub mm_min_coordinated_wallets: u32,
    /// 聪明钱发现回溯时间 (小时)
    pub sm_lookback_hours: u64,
    /// 最小早期买入次数
    pub sm_min_early_buys: u32,
}

impl Default for TechnicalSignalConfig {
    fn default() -> Self {
        Self {
            rsi_period: 14,
            rsi_overbought: 70.0,
            rsi_oversold: 30.0,
            mm_time_window_seconds: 300,
            mm_min_coordinated_wallets: 3,
            sm_lookback_hours: 168,
            sm_min_early_buys: 3,
        }
    }
}

/// 技术信号引擎
pub struct TechnicalSignalEngine {
    config: TechnicalSignalConfig,
    rsi_calculator: RsiCalculator,
    market_maker_detector: MarketMakerDetector,
    smart_money_discovery: SmartMoneyDiscovery,
    /// 价格历史缓存 (token_address -> prices)
    price_cache: Arc<RwLock<HashMap<String, Vec<PricePoint>>>>,
    /// 交易历史缓存 (token_address -> trades)
    trade_cache: Arc<RwLock<HashMap<String, Vec<TradeRecord>>>>,
}

impl TechnicalSignalEngine {
    pub fn new(config: TechnicalSignalConfig) -> Self {
        let rsi_calculator = RsiCalculator::new(config.rsi_period)
            .with_thresholds(config.rsi_overbought, config.rsi_oversold);

        let market_maker_detector = MarketMakerDetector::new(
            config.mm_time_window_seconds,
            config.mm_min_coordinated_wallets,
        );

        let smart_money_discovery =
            SmartMoneyDiscovery::new(config.sm_lookback_hours, config.sm_min_early_buys);

        Self {
            config,
            rsi_calculator,
            market_maker_detector,
            smart_money_discovery,
            price_cache: Arc::new(RwLock::new(HashMap::new())),
            trade_cache: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// 添加价格数据
    pub async fn add_price_data(&self, token_address: &str, price_point: PricePoint) {
        let mut cache = self.price_cache.write().await;
        let prices = cache.entry(token_address.to_string()).or_default();
        prices.push(price_point);

        // 保留最近 100 个数据点
        if prices.len() > 100 {
            prices.remove(0);
        }
    }

    /// 添加交易数据
    pub async fn add_trade_data(&self, token_address: &str, trade: TradeRecord) {
        let mut cache = self.trade_cache.write().await;
        let trades = cache.entry(token_address.to_string()).or_default();
        trades.push(trade);

        // 保留最近 1000 笔交易
        if trades.len() > 1000 {
            trades.remove(0);
        }
    }

    /// 分析代币技术指标
    pub async fn analyze_technical(
        &self,
        token_address: &str,
        chain: Chain,
    ) -> Option<TechnicalAnalysisResult> {
        let cache = self.price_cache.read().await;
        let prices = cache.get(token_address)?;

        if prices.len() < self.config.rsi_period + 2 {
            return None;
        }

        let technical_result = self.rsi_calculator.calculate_technical_signal(prices)?;

        Some(TechnicalAnalysisResult {
            token_address: token_address.to_string(),
            chain,
            rsi_value: technical_result.rsi.value,
            rsi_signal: technical_result.rsi.signal,
            volume_change: technical_result.volume_change,
            price_change: technical_result.price_change,
            is_bullish: technical_result.is_bullish,
            combined_signal: technical_result.combined_signal,
            strength: technical_result.strength,
        })
    }

    /// 生成技术信号
    pub async fn generate_technical_signals(
        &self,
        token_address: &str,
        token_symbol: &str,
        chain: Chain,
    ) -> Vec<Signal> {
        let mut signals = Vec::new();

        if let Some(analysis) = self.analyze_technical(token_address, chain).await {
            // RSI 超卖买入信号
            if analysis.rsi_signal == RsiSignal::Oversold {
                let mut signal = Signal::new(
                    SignalType::RsiOversoldBuy,
                    chain,
                    token_address.to_string(),
                    token_symbol.to_string(),
                    format!("RSI 超卖 ({:.1})，可能存在反弹机会", analysis.rsi_value),
                );
                signal = signal.with_strength(analysis.strength);
                signals.push(signal);
            }

            // RSI 超买卖出信号
            if analysis.rsi_signal == RsiSignal::Overbought {
                let mut signal = Signal::new(
                    SignalType::RsiOverboughtSell,
                    chain,
                    token_address.to_string(),
                    token_symbol.to_string(),
                    format!("RSI 超买 ({:.1})，可能存在回调风险", analysis.rsi_value),
                );
                signal = signal.with_strength(analysis.strength);
                signals.push(signal);
            }

            // RSI + 成交量组合信号
            if let Some(combined) = analysis.combined_signal {
                let (signal_type, description) = match combined {
                    CombinedSignal::RsiVolumeBuy => (
                        SignalType::RsiVolumeBuy,
                        format!(
                            "RSI 超卖 ({:.1}) + 成交量增加 ({:.1}%) + 阳线，强买入信号",
                            analysis.rsi_value, analysis.volume_change
                        ),
                    ),
                    CombinedSignal::RsiVolumeSell => (
                        SignalType::RsiVolumeSell,
                        format!(
                            "RSI 超买 ({:.1}) + 成交量减少 ({:.1}%)，潜在顶部信号",
                            analysis.rsi_value, analysis.volume_change
                        ),
                    ),
                };

                let mut signal = Signal::new(
                    signal_type,
                    chain,
                    token_address.to_string(),
                    token_symbol.to_string(),
                    description,
                );
                signal = signal.with_strength(analysis.strength + 10.0); // 组合信号加分
                signals.push(signal);
            }
        }

        signals
    }

    /// 检测庄家行为
    pub async fn detect_market_maker(
        &self,
        token_address: &str,
        chain: Chain,
    ) -> Option<MarketMakerAnalysis> {
        let trade_cache = self.trade_cache.read().await;
        let trades = trade_cache.get(token_address)?;

        let price_cache = self.price_cache.read().await;
        let prices = price_cache.get(token_address)?;

        // 转换价格数据格式
        let price_records: Vec<PriceRecord> = prices
            .iter()
            .map(|p| PriceRecord {
                price: p.close,
                timestamp: chrono::Utc::now(), // 简化处理
            })
            .collect();

        Some(
            self.market_maker_detector
                .analyze(token_address, chain, trades, &price_records),
        )
    }

    /// 生成庄家检测信号
    pub async fn generate_market_maker_signals(
        &self,
        token_address: &str,
        token_symbol: &str,
        chain: Chain,
    ) -> Vec<Signal> {
        let mut signals = Vec::new();

        if let Some(analysis) = self.detect_market_maker(token_address, chain).await {
            if analysis.has_market_maker_activity {
                for detection in &analysis.detections {
                    let description = match detection.pattern {
                        MarketMakerPattern::CoordinatedBuying => {
                            format!(
                                "检测到协调买入：{} 个钱包参与",
                                detection.involved_wallets.len()
                            )
                        }
                        MarketMakerPattern::WashTrading => "检测到对倒洗盘行为".to_string(),
                        MarketMakerPattern::PumpAndDump => {
                            "检测到拉盘砸盘模式，高风险警告".to_string()
                        }
                    };

                    let mut signal = Signal::new(
                        SignalType::MarketMakerDetected,
                        chain,
                        token_address.to_string(),
                        token_symbol.to_string(),
                        description,
                    );
                    signal = signal.with_strength(detection.confidence);
                    signals.push(signal);
                }
            }
        }

        signals
    }

    /// 发现聪明钱候选
    pub fn discover_smart_money(
        &self,
        all_trades: &[crate::algorithms::SmartMoneyWalletTrade],
        smart_money_addresses: &[String],
        token_peak_prices: &HashMap<String, f64>,
    ) -> Vec<SmartMoneyCandidate> {
        let result = self.smart_money_discovery.discover(
            all_trades,
            smart_money_addresses,
            token_peak_prices,
        );
        result.candidates
    }

    /// 生成聪明钱发现信号
    pub fn generate_smart_money_discovery_signals(
        &self,
        candidates: &[SmartMoneyCandidate],
    ) -> Vec<Signal> {
        candidates
            .iter()
            .filter(|c| c.confidence >= 70.0)
            .map(|candidate| {
                let mut signal = Signal::new(
                    SignalType::NewSmartMoneyDiscovered,
                    candidate.chain,
                    candidate.address.clone(),
                    "".to_string(),
                    format!(
                        "发现新聪明钱候选：早期买入 {} 次，成功率 {:.1}%，置信度 {:.1}%",
                        candidate.early_buy_count, candidate.success_rate, candidate.confidence
                    ),
                );
                signal = signal.with_strength(candidate.confidence);
                signal
            })
            .collect()
    }

    /// 清理过期缓存
    pub async fn cleanup_cache(&self) {
        let mut price_cache = self.price_cache.write().await;
        let mut trade_cache = self.trade_cache.write().await;

        // 清理空的缓存条目
        price_cache.retain(|_, v| !v.is_empty());
        trade_cache.retain(|_, v| !v.is_empty());

        debug!(
            "Cache cleanup: {} price entries, {} trade entries",
            price_cache.len(),
            trade_cache.len()
        );
    }
}

/// 技术分析结果
#[derive(Debug, Clone)]
pub struct TechnicalAnalysisResult {
    pub token_address: String,
    pub chain: Chain,
    pub rsi_value: f64,
    pub rsi_signal: RsiSignal,
    pub volume_change: f64,
    pub price_change: f64,
    pub is_bullish: bool,
    pub combined_signal: Option<CombinedSignal>,
    pub strength: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_engine_creation() {
        let engine = TechnicalSignalEngine::new(TechnicalSignalConfig::default());
        assert!(engine.price_cache.read().await.is_empty());
    }

    #[tokio::test]
    async fn test_add_price_data() {
        let engine = TechnicalSignalEngine::new(TechnicalSignalConfig::default());

        let price_point = PricePoint {
            price: 1.0,
            volume: 1000.0,
            open: 0.9,
            close: 1.0,
            high: 1.1,
            low: 0.85,
        };

        engine.add_price_data("0xtoken", price_point).await;

        let cache = engine.price_cache.read().await;
        assert!(cache.contains_key("0xtoken"));
        assert_eq!(cache.get("0xtoken").unwrap().len(), 1);
    }
}
