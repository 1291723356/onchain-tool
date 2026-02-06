//! 庄家检测算法模块

use chrono::{DateTime, Utc};
use common::Chain;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// 庄家行为模式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MarketMakerPattern {
    /// 协调买入：多钱包同时间窗口内相似金额买入
    CoordinatedBuying,
    /// 对倒洗盘：卖出后短时间内买回
    WashTrading,
    /// 拉盘砸盘：价格异常波动模式
    PumpAndDump,
}

impl MarketMakerPattern {
    pub fn display_name(&self) -> &'static str {
        match self {
            MarketMakerPattern::CoordinatedBuying => "协调买入",
            MarketMakerPattern::WashTrading => "对倒洗盘",
            MarketMakerPattern::PumpAndDump => "拉盘砸盘",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            MarketMakerPattern::CoordinatedBuying => {
                "多个钱包在短时间窗口内以相似金额买入，可能存在协调操作"
            }
            MarketMakerPattern::WashTrading => "卖出后短时间内买回，制造虚假交易量",
            MarketMakerPattern::PumpAndDump => "价格短时间内异常上涨后暴跌，典型的拉盘砸盘行为",
        }
    }
}

/// 庄家检测严重程度
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MarketMakerSeverity {
    /// 低风险
    Low,
    /// 中等风险
    Medium,
    /// 高风险
    High,
    /// 极高风险
    Critical,
}

impl MarketMakerSeverity {
    pub fn display_name(&self) -> &'static str {
        match self {
            MarketMakerSeverity::Low => "低",
            MarketMakerSeverity::Medium => "中等",
            MarketMakerSeverity::High => "高",
            MarketMakerSeverity::Critical => "极高",
        }
    }

    pub fn from_pattern_count(count: usize) -> Self {
        match count {
            0 => MarketMakerSeverity::Low,
            1 => MarketMakerSeverity::Medium,
            2 => MarketMakerSeverity::High,
            _ => MarketMakerSeverity::Critical,
        }
    }
}

/// 交易记录 (用于检测)
#[derive(Debug, Clone)]
pub struct TradeRecord {
    pub tx_hash: String,
    pub wallet_address: String,
    pub is_buy: bool,
    pub amount: f64,
    pub value_usd: f64,
    pub price: f64,
    pub timestamp: DateTime<Utc>,
}

/// 价格记录 (用于检测拉盘砸盘)
#[derive(Debug, Clone)]
pub struct PriceRecord {
    pub price: f64,
    pub timestamp: DateTime<Utc>,
}

/// 庄家检测结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketMakerDetection {
    /// 代币地址
    pub token_address: String,
    /// 链
    pub chain: Chain,
    /// 检测到的模式
    pub pattern: MarketMakerPattern,
    /// 严重程度
    pub severity: MarketMakerSeverity,
    /// 涉及的钱包地址
    pub involved_wallets: Vec<String>,
    /// 检测证据
    pub evidence: DetectionEvidence,
    /// 检测时间
    pub detected_at: DateTime<Utc>,
    /// 置信度 (0-100)
    pub confidence: f64,
}

/// 检测证据
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectionEvidence {
    /// 描述
    pub description: String,
    /// 相关交易哈希
    pub tx_hashes: Vec<String>,
    /// 时间窗口 (秒)
    pub time_window_seconds: u64,
    /// 额外数据
    pub extra_data: HashMap<String, String>,
}

/// 庄家检测综合结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketMakerAnalysis {
    /// 代币地址
    pub token_address: String,
    /// 链
    pub chain: Chain,
    /// 检测到的所有模式
    pub detections: Vec<MarketMakerDetection>,
    /// 总体严重程度
    pub overall_severity: MarketMakerSeverity,
    /// 是否存在庄家行为
    pub has_market_maker_activity: bool,
    /// 风险评分 (0-100)
    pub risk_score: f64,
    /// 分析时间
    pub analyzed_at: DateTime<Utc>,
}

/// 庄家检测器
pub struct MarketMakerDetector {
    /// 时间窗口 (秒) - 用于协调买入检测
    pub time_window_seconds: u64,
    /// 最小协调钱包数
    pub min_coordinated_wallets: u32,
    /// 金额相似度阈值 (百分比)
    pub amount_similarity_threshold: f64,
    /// 洗盘检测时间窗口 (秒)
    pub wash_trade_window_seconds: u64,
    /// 洗盘买回比例阈值
    pub wash_trade_buyback_threshold: f64,
    /// 拉盘砸盘价格涨幅阈值 (百分比)
    pub pump_price_threshold: f64,
    /// 拉盘砸盘价格跌幅阈值 (百分比)
    pub dump_price_threshold: f64,
    /// 拉盘砸盘时间窗口 (秒)
    pub pump_dump_window_seconds: u64,
}

impl Default for MarketMakerDetector {
    fn default() -> Self {
        Self {
            time_window_seconds: 300, // 5 分钟
            min_coordinated_wallets: 3,
            amount_similarity_threshold: 20.0, // 20% 相似度
            wash_trade_window_seconds: 600,    // 10 分钟
            wash_trade_buyback_threshold: 0.8, // 80% 买回
            pump_price_threshold: 50.0,        // 50% 涨幅
            dump_price_threshold: 30.0,        // 30% 跌幅
            pump_dump_window_seconds: 3600,    // 1 小时
        }
    }
}

impl MarketMakerDetector {
    pub fn new(time_window_seconds: u64, min_coordinated_wallets: u32) -> Self {
        Self {
            time_window_seconds,
            min_coordinated_wallets,
            ..Default::default()
        }
    }

    /// 综合分析庄家行为
    pub fn analyze(
        &self,
        token_address: &str,
        chain: Chain,
        trades: &[TradeRecord],
        prices: &[PriceRecord],
    ) -> MarketMakerAnalysis {
        let mut detections = Vec::new();

        // 检测协调买入
        if let Some(detection) = self.detect_coordinated_buying(token_address, chain, trades) {
            detections.push(detection);
        }

        // 检测对倒洗盘
        detections.extend(self.detect_wash_trading(token_address, chain, trades));

        // 检测拉盘砸盘
        if let Some(detection) = self.detect_pump_and_dump(token_address, chain, prices) {
            detections.push(detection);
        }

        // 计算总体严重程度
        let overall_severity = MarketMakerSeverity::from_pattern_count(detections.len());

        // 计算风险评分
        let risk_score = self.calculate_risk_score(&detections);

        MarketMakerAnalysis {
            token_address: token_address.to_string(),
            chain,
            has_market_maker_activity: !detections.is_empty(),
            detections,
            overall_severity,
            risk_score,
            analyzed_at: Utc::now(),
        }
    }

    /// 检测协调买入
    fn detect_coordinated_buying(
        &self,
        token_address: &str,
        chain: Chain,
        trades: &[TradeRecord],
    ) -> Option<MarketMakerDetection> {
        // 只分析买入交易
        let buy_trades: Vec<&TradeRecord> = trades.iter().filter(|t| t.is_buy).collect();

        if buy_trades.len() < self.min_coordinated_wallets as usize {
            return None;
        }

        // 按时间窗口分组
        let mut time_groups: HashMap<i64, Vec<&TradeRecord>> = HashMap::new();
        for trade in &buy_trades {
            let window_key = trade.timestamp.timestamp() / self.time_window_seconds as i64;
            time_groups.entry(window_key).or_default().push(trade);
        }

        // 检查每个时间窗口
        for (_, group) in time_groups {
            if group.len() < self.min_coordinated_wallets as usize {
                continue;
            }

            // 检查金额相似度
            let amounts: Vec<f64> = group.iter().map(|t| t.value_usd).collect();
            let avg_amount = amounts.iter().sum::<f64>() / amounts.len() as f64;

            let similar_count = amounts
                .iter()
                .filter(|&a| {
                    let diff = (a - avg_amount).abs() / avg_amount * 100.0;
                    diff <= self.amount_similarity_threshold
                })
                .count();

            if similar_count >= self.min_coordinated_wallets as usize {
                // 检测到协调买入
                let involved_wallets: Vec<String> = group
                    .iter()
                    .map(|t| t.wallet_address.clone())
                    .collect::<HashSet<_>>()
                    .into_iter()
                    .collect();

                let tx_hashes: Vec<String> = group.iter().map(|t| t.tx_hash.clone()).collect();

                let mut extra_data = HashMap::new();
                extra_data.insert("avg_amount".to_string(), format!("{:.2}", avg_amount));
                extra_data.insert(
                    "wallet_count".to_string(),
                    involved_wallets.len().to_string(),
                );

                return Some(MarketMakerDetection {
                    token_address: token_address.to_string(),
                    chain,
                    pattern: MarketMakerPattern::CoordinatedBuying,
                    severity: MarketMakerSeverity::High,
                    involved_wallets,
                    evidence: DetectionEvidence {
                        description: format!(
                            "检测到 {} 个钱包在 {} 秒内以相似金额 (平均 ${:.2}) 买入",
                            similar_count, self.time_window_seconds, avg_amount
                        ),
                        tx_hashes,
                        time_window_seconds: self.time_window_seconds,
                        extra_data,
                    },
                    detected_at: Utc::now(),
                    confidence: 85.0,
                });
            }
        }

        None
    }

    /// 检测对倒洗盘
    fn detect_wash_trading(
        &self,
        token_address: &str,
        chain: Chain,
        trades: &[TradeRecord],
    ) -> Vec<MarketMakerDetection> {
        let mut detections = Vec::new();

        // 按钱包分组
        let mut wallet_trades: HashMap<&str, Vec<&TradeRecord>> = HashMap::new();
        for trade in trades {
            wallet_trades
                .entry(&trade.wallet_address)
                .or_default()
                .push(trade);
        }

        // 检查每个钱包的交易模式
        for (wallet, wallet_trade_list) in wallet_trades {
            // 按时间排序
            let mut sorted_trades = wallet_trade_list.clone();
            sorted_trades.sort_by_key(|t| t.timestamp);

            // 查找卖出后快速买回的模式
            for i in 0..sorted_trades.len() {
                let trade = sorted_trades[i];
                if !trade.is_buy {
                    // 这是一笔卖出，查找后续买入
                    for j in (i + 1)..sorted_trades.len() {
                        let next_trade = sorted_trades[j];
                        let time_diff = (next_trade.timestamp - trade.timestamp).num_seconds();

                        if time_diff > self.wash_trade_window_seconds as i64 {
                            break;
                        }

                        if next_trade.is_buy {
                            // 检查买回比例
                            let buyback_ratio = next_trade.amount / trade.amount;
                            if buyback_ratio >= self.wash_trade_buyback_threshold {
                                let mut extra_data = HashMap::new();
                                extra_data.insert(
                                    "sell_amount".to_string(),
                                    format!("{:.4}", trade.amount),
                                );
                                extra_data.insert(
                                    "buy_amount".to_string(),
                                    format!("{:.4}", next_trade.amount),
                                );
                                extra_data.insert(
                                    "buyback_ratio".to_string(),
                                    format!("{:.2}%", buyback_ratio * 100.0),
                                );
                                extra_data
                                    .insert("time_diff_seconds".to_string(), time_diff.to_string());

                                detections.push(MarketMakerDetection {
                                    token_address: token_address.to_string(),
                                    chain,
                                    pattern: MarketMakerPattern::WashTrading,
                                    severity: MarketMakerSeverity::Medium,
                                    involved_wallets: vec![wallet.to_string()],
                                    evidence: DetectionEvidence {
                                        description: format!(
                                            "钱包 {} 在卖出后 {} 秒内买回 {:.2}% 的代币",
                                            &wallet[..8],
                                            time_diff,
                                            buyback_ratio * 100.0
                                        ),
                                        tx_hashes: vec![
                                            trade.tx_hash.clone(),
                                            next_trade.tx_hash.clone(),
                                        ],
                                        time_window_seconds: time_diff as u64,
                                        extra_data,
                                    },
                                    detected_at: Utc::now(),
                                    confidence: 75.0,
                                });
                                break;
                            }
                        }
                    }
                }
            }
        }

        detections
    }

    /// 检测拉盘砸盘
    fn detect_pump_and_dump(
        &self,
        token_address: &str,
        chain: Chain,
        prices: &[PriceRecord],
    ) -> Option<MarketMakerDetection> {
        if prices.len() < 3 {
            return None;
        }

        // 按时间排序
        let mut sorted_prices = prices.to_vec();
        sorted_prices.sort_by_key(|p| p.timestamp);

        // 查找价格峰值
        for i in 1..sorted_prices.len() - 1 {
            let prev_price = sorted_prices[i - 1].price;
            let peak_price = sorted_prices[i].price;
            let next_price = sorted_prices[i + 1].price;

            // 检查时间窗口
            let pump_time =
                (sorted_prices[i].timestamp - sorted_prices[i - 1].timestamp).num_seconds();
            let dump_time =
                (sorted_prices[i + 1].timestamp - sorted_prices[i].timestamp).num_seconds();

            if pump_time > self.pump_dump_window_seconds as i64
                || dump_time > self.pump_dump_window_seconds as i64
            {
                continue;
            }

            // 计算涨跌幅
            let pump_percent = if prev_price > 0.0 {
                ((peak_price - prev_price) / prev_price) * 100.0
            } else {
                0.0
            };

            let dump_percent = if peak_price > 0.0 {
                ((peak_price - next_price) / peak_price) * 100.0
            } else {
                0.0
            };

            // 检测拉盘砸盘
            if pump_percent >= self.pump_price_threshold
                && dump_percent >= self.dump_price_threshold
            {
                let mut extra_data = HashMap::new();
                extra_data.insert("pump_percent".to_string(), format!("{:.2}%", pump_percent));
                extra_data.insert("dump_percent".to_string(), format!("{:.2}%", dump_percent));
                extra_data.insert("peak_price".to_string(), format!("{:.8}", peak_price));
                extra_data.insert("pump_time_seconds".to_string(), pump_time.to_string());
                extra_data.insert("dump_time_seconds".to_string(), dump_time.to_string());

                return Some(MarketMakerDetection {
                    token_address: token_address.to_string(),
                    chain,
                    pattern: MarketMakerPattern::PumpAndDump,
                    severity: MarketMakerSeverity::Critical,
                    involved_wallets: vec![],
                    evidence: DetectionEvidence {
                        description: format!(
                            "检测到拉盘砸盘：价格在 {} 秒内上涨 {:.2}%，随后在 {} 秒内下跌 {:.2}%",
                            pump_time, pump_percent, dump_time, dump_percent
                        ),
                        tx_hashes: vec![],
                        time_window_seconds: (pump_time + dump_time) as u64,
                        extra_data,
                    },
                    detected_at: Utc::now(),
                    confidence: 90.0,
                });
            }
        }

        None
    }

    /// 计算风险评分
    fn calculate_risk_score(&self, detections: &[MarketMakerDetection]) -> f64 {
        if detections.is_empty() {
            return 0.0;
        }

        let mut score = 0.0;

        for detection in detections {
            let pattern_score = match detection.pattern {
                MarketMakerPattern::CoordinatedBuying => 30.0,
                MarketMakerPattern::WashTrading => 25.0,
                MarketMakerPattern::PumpAndDump => 45.0,
            };

            let severity_multiplier = match detection.severity {
                MarketMakerSeverity::Low => 0.5,
                MarketMakerSeverity::Medium => 0.75,
                MarketMakerSeverity::High => 1.0,
                MarketMakerSeverity::Critical => 1.25,
            };

            score += pattern_score * severity_multiplier * (detection.confidence / 100.0);
        }

        score.min(100.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;

    fn create_test_trade(
        wallet: &str,
        is_buy: bool,
        amount: f64,
        value_usd: f64,
        seconds_ago: i64,
    ) -> TradeRecord {
        TradeRecord {
            tx_hash: format!("0x{}", wallet),
            wallet_address: wallet.to_string(),
            is_buy,
            amount,
            value_usd,
            price: value_usd / amount,
            timestamp: Utc::now() - Duration::seconds(seconds_ago),
        }
    }

    #[test]
    fn test_coordinated_buying_detection() {
        let detector = MarketMakerDetector::default();

        // 创建协调买入的交易
        let trades = vec![
            create_test_trade("0xwallet1", true, 1000.0, 1000.0, 10),
            create_test_trade("0xwallet2", true, 1000.0, 1050.0, 20),
            create_test_trade("0xwallet3", true, 1000.0, 980.0, 30),
            create_test_trade("0xwallet4", true, 1000.0, 1020.0, 40),
        ];

        let result = detector.detect_coordinated_buying("0xtoken", Chain::Bsc, &trades);
        assert!(result.is_some());

        let detection = result.unwrap();
        assert_eq!(detection.pattern, MarketMakerPattern::CoordinatedBuying);
        assert!(detection.involved_wallets.len() >= 3);
    }

    #[test]
    fn test_wash_trading_detection() {
        let detector = MarketMakerDetector::default();

        // 创建洗盘交易
        let trades = vec![
            create_test_trade("0xwallet1", false, 1000.0, 1000.0, 300), // 卖出
            create_test_trade("0xwallet1", true, 900.0, 900.0, 100),    // 买回 90%
        ];

        let detections = detector.detect_wash_trading("0xtoken", Chain::Bsc, &trades);
        assert!(!detections.is_empty());
        assert_eq!(detections[0].pattern, MarketMakerPattern::WashTrading);
    }

    #[test]
    fn test_pump_and_dump_detection() {
        let detector = MarketMakerDetector::default();

        // 创建拉盘砸盘价格数据
        let now = Utc::now();
        let prices = vec![
            PriceRecord {
                price: 1.0,
                timestamp: now - Duration::hours(2),
            },
            PriceRecord {
                price: 2.0, // 100% 涨幅
                timestamp: now - Duration::hours(1),
            },
            PriceRecord {
                price: 1.2, // 40% 跌幅
                timestamp: now,
            },
        ];

        let result = detector.detect_pump_and_dump("0xtoken", Chain::Bsc, &prices);
        assert!(result.is_some());

        let detection = result.unwrap();
        assert_eq!(detection.pattern, MarketMakerPattern::PumpAndDump);
        assert_eq!(detection.severity, MarketMakerSeverity::Critical);
    }

    #[test]
    fn test_comprehensive_analysis() {
        let detector = MarketMakerDetector::default();

        let trades = vec![
            create_test_trade("0xwallet1", true, 1000.0, 1000.0, 10),
            create_test_trade("0xwallet2", true, 1000.0, 1050.0, 20),
            create_test_trade("0xwallet3", true, 1000.0, 980.0, 30),
        ];

        let prices = vec![
            PriceRecord {
                price: 1.0,
                timestamp: Utc::now() - Duration::hours(2),
            },
            PriceRecord {
                price: 1.5,
                timestamp: Utc::now() - Duration::hours(1),
            },
            PriceRecord {
                price: 1.3,
                timestamp: Utc::now(),
            },
        ];

        let analysis = detector.analyze("0xtoken", Chain::Bsc, &trades, &prices);
        assert!(!analysis.token_address.is_empty());
        assert!(analysis.risk_score >= 0.0 && analysis.risk_score <= 100.0);
    }
}
