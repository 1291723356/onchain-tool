//! 关联分析算法 - 用于发现隐世聪明钱

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 关联分析器
pub struct CorrelationAnalyzer {
    /// 最小关联次数阈值
    pub min_correlation_count: u32,
    /// 最小关联率阈值 (%)
    pub min_correlation_rate: f64,
    /// 最小盈利率阈值 (%)
    pub min_profit_rate: f64,
    /// 最小置信度阈值
    pub min_confidence: f64,
    /// 分析时间窗口 (秒) - 在目标地址之前多久买入算"提前"
    pub time_window_seconds: i64,
}

impl Default for CorrelationAnalyzer {
    fn default() -> Self {
        Self {
            min_correlation_count: 3,
            min_correlation_rate: 30.0,
            min_profit_rate: 50.0,
            min_confidence: 0.6,
            time_window_seconds: 3600, // 1小时
        }
    }
}

impl CorrelationAnalyzer {
    pub fn new() -> Self {
        Self::default()
    }

    /// 分析目标聪明钱地址，发现隐世聪明钱
    pub fn analyze_correlations(
        &self,
        target_address: &str,
        target_trades: &[TradeRecord],
        all_trades: &[TradeRecord],
    ) -> CorrelationAnalysisResult {
        // 1. 筛选目标地址的高倍盈利代币
        let profitable_tokens = self.filter_profitable_tokens(target_address, target_trades);

        // 2. 对每个盈利代币，找出在目标之前买入的地址
        let mut early_buyers: HashMap<String, Vec<EarlyBuyInfo>> = HashMap::new();

        for token in &profitable_tokens {
            let target_buy_time =
                self.get_first_buy_time(target_address, &token.token_address, target_trades);

            if let Some(buy_time) = target_buy_time {
                // 找出在目标之前买入的地址
                let early_addresses = self.find_early_buyers(
                    &token.token_address,
                    buy_time,
                    all_trades,
                    target_address,
                );

                for (addr, info) in early_addresses {
                    early_buyers.entry(addr).or_default().push(info);
                }
            }
        }

        // 3. 统计每个地址的关联次数和关联率
        let total_tokens = profitable_tokens.len();
        let mut candidates: Vec<HiddenSmartMoneyCandidate> = Vec::new();

        for (address, buy_infos) in early_buyers {
            let correlation_count = buy_infos.len() as u32;
            let correlation_rate = if total_tokens > 0 {
                (correlation_count as f64 / total_tokens as f64) * 100.0
            } else {
                0.0
            };

            // 计算该地址的平均盈利
            let avg_profit = self.calculate_avg_profit(&address, all_trades);
            let win_rate = self.calculate_win_rate(&address, all_trades);

            // 计算置信度
            let confidence = self.calculate_confidence(
                correlation_count,
                correlation_rate,
                avg_profit,
                win_rate,
            );

            if correlation_count >= self.min_correlation_count
                && correlation_rate >= self.min_correlation_rate
                && confidence >= self.min_confidence
            {
                candidates.push(HiddenSmartMoneyCandidate {
                    address: address.clone(),
                    correlation_count,
                    correlation_rate,
                    avg_profit,
                    win_rate,
                    confidence,
                    correlated_tokens: buy_infos.iter().map(|i| i.token_address.clone()).collect(),
                    earliest_correlation: buy_infos.iter().map(|i| i.buy_time).min(),
                    latest_correlation: buy_infos.iter().map(|i| i.buy_time).max(),
                });
            }
        }

        // 按置信度排序
        candidates.sort_by(|a, b| {
            b.confidence
                .partial_cmp(&a.confidence)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        CorrelationAnalysisResult {
            target_address: target_address.to_string(),
            analyzed_tokens: total_tokens,
            profitable_tokens: profitable_tokens.len(),
            candidates,
            analysis_time: Utc::now(),
        }
    }

    /// 筛选高倍盈利代币
    fn filter_profitable_tokens(
        &self,
        address: &str,
        trades: &[TradeRecord],
    ) -> Vec<ProfitableToken> {
        let mut token_pnl: HashMap<String, TokenPnL> = HashMap::new();

        for trade in trades.iter().filter(|t| t.wallet_address == address) {
            let entry = token_pnl
                .entry(trade.token_address.clone())
                .or_insert(TokenPnL {
                    token_address: trade.token_address.clone(),
                    total_buy_value: 0.0,
                    total_sell_value: 0.0,
                    first_buy_time: None,
                });

            if trade.is_buy {
                entry.total_buy_value += trade.value_usd;
                if entry.first_buy_time.is_none() || trade.timestamp < entry.first_buy_time.unwrap()
                {
                    entry.first_buy_time = Some(trade.timestamp);
                }
            } else {
                entry.total_sell_value += trade.value_usd;
            }
        }

        token_pnl
            .into_values()
            .filter_map(|pnl| {
                if pnl.total_buy_value > 0.0 {
                    let profit_rate = ((pnl.total_sell_value - pnl.total_buy_value)
                        / pnl.total_buy_value)
                        * 100.0;
                    if profit_rate >= self.min_profit_rate {
                        return Some(ProfitableToken {
                            token_address: pnl.token_address,
                            profit_rate,
                            buy_value: pnl.total_buy_value,
                            sell_value: pnl.total_sell_value,
                        });
                    }
                }
                None
            })
            .collect()
    }

    /// 获取地址在某代币上的首次买入时间
    fn get_first_buy_time(
        &self,
        address: &str,
        token_address: &str,
        trades: &[TradeRecord],
    ) -> Option<DateTime<Utc>> {
        trades
            .iter()
            .filter(|t| t.wallet_address == address && t.token_address == token_address && t.is_buy)
            .map(|t| t.timestamp)
            .min()
    }

    /// 找出在目标时间之前买入的地址
    fn find_early_buyers(
        &self,
        token_address: &str,
        target_time: DateTime<Utc>,
        all_trades: &[TradeRecord],
        exclude_address: &str,
    ) -> HashMap<String, EarlyBuyInfo> {
        let mut early_buyers: HashMap<String, EarlyBuyInfo> = HashMap::new();
        let window_start = target_time - chrono::Duration::seconds(self.time_window_seconds);

        for trade in all_trades.iter().filter(|t| {
            t.token_address == token_address
                && t.is_buy
                && t.wallet_address != exclude_address
                && t.timestamp >= window_start
                && t.timestamp < target_time
        }) {
            early_buyers
                .entry(trade.wallet_address.clone())
                .or_insert(EarlyBuyInfo {
                    token_address: token_address.to_string(),
                    buy_time: trade.timestamp,
                    buy_value: trade.value_usd,
                    time_before_target: (target_time - trade.timestamp).num_seconds(),
                });
        }

        early_buyers
    }

    /// 计算地址的平均盈利率
    fn calculate_avg_profit(&self, address: &str, trades: &[TradeRecord]) -> f64 {
        let mut token_pnl: HashMap<String, (f64, f64)> = HashMap::new();

        for trade in trades.iter().filter(|t| t.wallet_address == address) {
            let entry = token_pnl
                .entry(trade.token_address.clone())
                .or_insert((0.0, 0.0));
            if trade.is_buy {
                entry.0 += trade.value_usd;
            } else {
                entry.1 += trade.value_usd;
            }
        }

        let profits: Vec<f64> = token_pnl
            .values()
            .filter(|(buy, _)| *buy > 0.0)
            .map(|(buy, sell)| ((sell - buy) / buy) * 100.0)
            .collect();

        if profits.is_empty() {
            0.0
        } else {
            profits.iter().sum::<f64>() / profits.len() as f64
        }
    }

    /// 计算地址的胜率
    fn calculate_win_rate(&self, address: &str, trades: &[TradeRecord]) -> f64 {
        let mut token_pnl: HashMap<String, (f64, f64)> = HashMap::new();

        for trade in trades.iter().filter(|t| t.wallet_address == address) {
            let entry = token_pnl
                .entry(trade.token_address.clone())
                .or_insert((0.0, 0.0));
            if trade.is_buy {
                entry.0 += trade.value_usd;
            } else {
                entry.1 += trade.value_usd;
            }
        }

        let total = token_pnl.len();
        if total == 0 {
            return 0.0;
        }

        let wins = token_pnl.values().filter(|(buy, sell)| sell > buy).count();
        (wins as f64 / total as f64) * 100.0
    }

    /// 计算置信度
    fn calculate_confidence(
        &self,
        correlation_count: u32,
        correlation_rate: f64,
        avg_profit: f64,
        win_rate: f64,
    ) -> f64 {
        // 关联次数权重 (0-0.3)
        let count_score = (correlation_count as f64 / 10.0).min(1.0) * 0.3;

        // 关联率权重 (0-0.3)
        let rate_score = (correlation_rate / 100.0).min(1.0) * 0.3;

        // 盈利率权重 (0-0.2)
        let profit_score = (avg_profit / 200.0).min(1.0).max(0.0) * 0.2;

        // 胜率权重 (0-0.2)
        let win_score = (win_rate / 100.0).min(1.0) * 0.2;

        count_score + rate_score + profit_score + win_score
    }

    /// 批量分析多个目标地址
    pub fn analyze_batch(
        &self,
        target_addresses: &[String],
        all_trades: &[TradeRecord],
    ) -> BatchAnalysisResult {
        let mut all_candidates: HashMap<String, AggregatedCandidate> = HashMap::new();

        for target in target_addresses {
            let target_trades: Vec<TradeRecord> = all_trades
                .iter()
                .filter(|t| t.wallet_address == *target)
                .cloned()
                .collect();

            let result = self.analyze_correlations(target, &target_trades, all_trades);

            for candidate in result.candidates {
                let entry = all_candidates.entry(candidate.address.clone()).or_insert(
                    AggregatedCandidate {
                        address: candidate.address.clone(),
                        total_correlations: 0,
                        source_addresses: Vec::new(),
                        avg_confidence: 0.0,
                        avg_profit: 0.0,
                        avg_win_rate: 0.0,
                    },
                );

                entry.total_correlations += candidate.correlation_count;
                entry.source_addresses.push(target.clone());
                entry.avg_confidence = (entry.avg_confidence
                    * (entry.source_addresses.len() - 1) as f64
                    + candidate.confidence)
                    / entry.source_addresses.len() as f64;
                entry.avg_profit = (entry.avg_profit * (entry.source_addresses.len() - 1) as f64
                    + candidate.avg_profit)
                    / entry.source_addresses.len() as f64;
                entry.avg_win_rate = (entry.avg_win_rate
                    * (entry.source_addresses.len() - 1) as f64
                    + candidate.win_rate)
                    / entry.source_addresses.len() as f64;
            }
        }

        let mut candidates: Vec<AggregatedCandidate> = all_candidates.into_values().collect();
        candidates.sort_by(|a, b| {
            b.source_addresses
                .len()
                .cmp(&a.source_addresses.len())
                .then_with(|| {
                    b.avg_confidence
                        .partial_cmp(&a.avg_confidence)
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
        });

        BatchAnalysisResult {
            analyzed_targets: target_addresses.len(),
            candidates,
            analysis_time: Utc::now(),
        }
    }
}

/// 交易记录
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeRecord {
    pub wallet_address: String,
    pub token_address: String,
    pub is_buy: bool,
    pub value_usd: f64,
    pub timestamp: DateTime<Utc>,
}

/// 代币PnL计算辅助结构
struct TokenPnL {
    token_address: String,
    total_buy_value: f64,
    total_sell_value: f64,
    first_buy_time: Option<DateTime<Utc>>,
}

/// 盈利代币
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfitableToken {
    pub token_address: String,
    pub profit_rate: f64,
    pub buy_value: f64,
    pub sell_value: f64,
}

/// 提前买入信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EarlyBuyInfo {
    pub token_address: String,
    pub buy_time: DateTime<Utc>,
    pub buy_value: f64,
    pub time_before_target: i64,
}

/// 隐世聪明钱候选
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HiddenSmartMoneyCandidate {
    pub address: String,
    pub correlation_count: u32,
    pub correlation_rate: f64,
    pub avg_profit: f64,
    pub win_rate: f64,
    pub confidence: f64,
    pub correlated_tokens: Vec<String>,
    pub earliest_correlation: Option<DateTime<Utc>>,
    pub latest_correlation: Option<DateTime<Utc>>,
}

/// 关联分析结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorrelationAnalysisResult {
    pub target_address: String,
    pub analyzed_tokens: usize,
    pub profitable_tokens: usize,
    pub candidates: Vec<HiddenSmartMoneyCandidate>,
    pub analysis_time: DateTime<Utc>,
}

/// 聚合候选
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AggregatedCandidate {
    pub address: String,
    pub total_correlations: u32,
    pub source_addresses: Vec<String>,
    pub avg_confidence: f64,
    pub avg_profit: f64,
    pub avg_win_rate: f64,
}

/// 批量分析结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchAnalysisResult {
    pub analyzed_targets: usize,
    pub candidates: Vec<AggregatedCandidate>,
    pub analysis_time: DateTime<Utc>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_trades() -> Vec<TradeRecord> {
        let now = Utc::now();
        vec![
            // 目标聪明钱的交易
            TradeRecord {
                wallet_address: "target".to_string(),
                token_address: "token1".to_string(),
                is_buy: true,
                value_usd: 1000.0,
                timestamp: now - chrono::Duration::hours(2),
            },
            TradeRecord {
                wallet_address: "target".to_string(),
                token_address: "token1".to_string(),
                is_buy: false,
                value_usd: 3000.0,
                timestamp: now - chrono::Duration::hours(1),
            },
            // 隐世聪明钱的交易 (在目标之前买入)
            TradeRecord {
                wallet_address: "hidden1".to_string(),
                token_address: "token1".to_string(),
                is_buy: true,
                value_usd: 500.0,
                timestamp: now - chrono::Duration::hours(3),
            },
            TradeRecord {
                wallet_address: "hidden1".to_string(),
                token_address: "token1".to_string(),
                is_buy: false,
                value_usd: 1500.0,
                timestamp: now - chrono::Duration::minutes(30),
            },
        ]
    }

    #[test]
    fn test_correlation_analysis() {
        let analyzer = CorrelationAnalyzer {
            min_correlation_count: 1,
            min_correlation_rate: 10.0,
            min_profit_rate: 50.0,
            min_confidence: 0.1,
            time_window_seconds: 7200,
        };

        let trades = create_test_trades();
        let target_trades: Vec<TradeRecord> = trades
            .iter()
            .filter(|t| t.wallet_address == "target")
            .cloned()
            .collect();

        let result = analyzer.analyze_correlations("target", &target_trades, &trades);

        assert_eq!(result.target_address, "target");
        assert!(result.profitable_tokens > 0);
    }
}
