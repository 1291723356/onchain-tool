//! 筹码分布分析算法

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// 筹码分析器
pub struct ChipsAnalyzer {
    /// 巨鲸持仓阈值 (%)
    pub whale_threshold_percent: f64,
    /// 集群检测最小钱包数
    pub min_cluster_size: usize,
    /// 关联交易时间窗口 (秒)
    pub correlation_time_window: i64,
    /// 洗盘判定回买时间阈值 (秒)
    pub wash_trade_rebuy_window: i64,
    /// 洗盘判定价格恢复阈值 (%)
    pub wash_trade_price_recovery: f64,
}

impl Default for ChipsAnalyzer {
    fn default() -> Self {
        Self {
            whale_threshold_percent: 1.0,
            min_cluster_size: 3,
            correlation_time_window: 300,    // 5分钟
            wash_trade_rebuy_window: 3600,   // 1小时
            wash_trade_price_recovery: 80.0, // 恢复80%
        }
    }
}

impl ChipsAnalyzer {
    pub fn new() -> Self {
        Self::default()
    }

    /// 分析筹码分布
    pub fn analyze(&self, holders: &[HolderInfo], total_supply: f64) -> ChipsAnalysis {
        if holders.is_empty() || total_supply <= 0.0 {
            return ChipsAnalysis::default();
        }

        // 按持仓量排序
        let mut sorted_holders = holders.to_vec();
        sorted_holders.sort_by(|a, b| {
            b.balance
                .partial_cmp(&a.balance)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        // 计算各层级持仓比例
        let top1_percent = self.calculate_top_percent(&sorted_holders, 1, total_supply);
        let top5_percent = self.calculate_top_percent(&sorted_holders, 5, total_supply);
        let top10_percent = self.calculate_top_percent(&sorted_holders, 10, total_supply);
        let top20_percent = self.calculate_top_percent(&sorted_holders, 20, total_supply);
        let top50_percent = self.calculate_top_percent(&sorted_holders, 50, total_supply);

        // 识别特殊持仓者
        let dev_holding = self.identify_dev_holding(&sorted_holders, total_supply);
        let sniper_holding = self.identify_sniper_holding(&sorted_holders, total_supply);
        let smart_money_holding = self.identify_smart_money_holding(&sorted_holders, total_supply);

        // 计算集中度评分
        let concentration_score =
            self.calculate_concentration_score(top1_percent, top10_percent, holders.len());

        // 识别巨鲸
        let whales = self.identify_whales(&sorted_holders, total_supply);

        // 分析持仓分布
        let distribution = self.analyze_distribution(&sorted_holders, total_supply);

        ChipsAnalysis {
            total_holders: holders.len() as u32,
            top1_percent,
            top5_percent,
            top10_percent,
            top20_percent,
            top50_percent,
            dev_holding_percent: dev_holding,
            sniper_holding_percent: sniper_holding,
            smart_money_holding_percent: smart_money_holding,
            concentration_score,
            whales,
            distribution,
            risk_level: self.assess_risk_level(concentration_score, top1_percent),
            warnings: self.generate_warnings(top1_percent, top10_percent, concentration_score),
        }
    }

    /// 计算Top N持仓比例
    fn calculate_top_percent(&self, holders: &[HolderInfo], n: usize, total_supply: f64) -> f64 {
        let top_balance: f64 = holders.iter().take(n).map(|h| h.balance).sum();
        (top_balance / total_supply) * 100.0
    }

    /// 识别DEV持仓
    fn identify_dev_holding(&self, holders: &[HolderInfo], total_supply: f64) -> f64 {
        let dev_balance: f64 = holders
            .iter()
            .filter(|h| h.is_dev || h.tags.contains(&"dev".to_string()))
            .map(|h| h.balance)
            .sum();
        (dev_balance / total_supply) * 100.0
    }

    /// 识别狙击手持仓
    fn identify_sniper_holding(&self, holders: &[HolderInfo], total_supply: f64) -> f64 {
        let sniper_balance: f64 = holders
            .iter()
            .filter(|h| h.is_sniper || h.tags.contains(&"sniper".to_string()))
            .map(|h| h.balance)
            .sum();
        (sniper_balance / total_supply) * 100.0
    }

    /// 识别聪明钱持仓
    fn identify_smart_money_holding(&self, holders: &[HolderInfo], total_supply: f64) -> f64 {
        let sm_balance: f64 = holders
            .iter()
            .filter(|h| h.is_smart_money || h.tags.contains(&"smart_money".to_string()))
            .map(|h| h.balance)
            .sum();
        (sm_balance / total_supply) * 100.0
    }

    /// 计算集中度评分 (0-100, 越高越集中/风险越高)
    fn calculate_concentration_score(&self, top1: f64, top10: f64, holder_count: usize) -> f64 {
        // Top1 权重
        let top1_score = match top1 {
            p if p >= 50.0 => 100.0,
            p if p >= 30.0 => 70.0 + (p - 30.0) * 1.5,
            p if p >= 10.0 => 30.0 + (p - 10.0) * 2.0,
            p => p * 3.0,
        };

        // Top10 权重
        let top10_score = match top10 {
            p if p >= 80.0 => 80.0,
            p if p >= 60.0 => 50.0 + (p - 60.0) * 1.5,
            p if p >= 40.0 => 20.0 + (p - 40.0) * 1.5,
            _ => 0.0,
        };

        // 持有者数量权重 (越少越集中)
        let holder_score = match holder_count {
            h if h < 50 => 50.0,
            h if h < 200 => 30.0,
            h if h < 1000 => 15.0,
            _ => 0.0,
        };

        (top1_score * 0.4 + top10_score * 0.4 + holder_score * 0.2).clamp(0.0, 100.0)
    }

    /// 识别巨鲸
    fn identify_whales(&self, holders: &[HolderInfo], total_supply: f64) -> Vec<WhaleInfo> {
        holders
            .iter()
            .filter(|h| (h.balance / total_supply) * 100.0 >= self.whale_threshold_percent)
            .map(|h| WhaleInfo {
                address: h.address.clone(),
                balance: h.balance,
                percent: (h.balance / total_supply) * 100.0,
                is_dev: h.is_dev,
                is_sniper: h.is_sniper,
                is_smart_money: h.is_smart_money,
                tags: h.tags.clone(),
            })
            .collect()
    }

    /// 分析持仓分布
    fn analyze_distribution(
        &self,
        holders: &[HolderInfo],
        total_supply: f64,
    ) -> HoldingDistribution {
        let mut tiny = 0u32; // < 0.01%
        let mut small = 0u32; // 0.01% - 0.1%
        let mut medium = 0u32; // 0.1% - 1%
        let mut large = 0u32; // 1% - 5%
        let mut whale = 0u32; // > 5%

        for holder in holders {
            let percent = (holder.balance / total_supply) * 100.0;
            match percent {
                p if p >= 5.0 => whale += 1,
                p if p >= 1.0 => large += 1,
                p if p >= 0.1 => medium += 1,
                p if p >= 0.01 => small += 1,
                _ => tiny += 1,
            }
        }

        HoldingDistribution {
            tiny_holders: tiny,
            small_holders: small,
            medium_holders: medium,
            large_holders: large,
            whale_holders: whale,
        }
    }

    /// 评估风险等级
    fn assess_risk_level(&self, concentration_score: f64, top1_percent: f64) -> ChipsRiskLevel {
        if top1_percent >= 50.0 || concentration_score >= 80.0 {
            ChipsRiskLevel::Critical
        } else if top1_percent >= 30.0 || concentration_score >= 60.0 {
            ChipsRiskLevel::High
        } else if top1_percent >= 15.0 || concentration_score >= 40.0 {
            ChipsRiskLevel::Medium
        } else {
            ChipsRiskLevel::Low
        }
    }

    /// 生成警告
    fn generate_warnings(&self, top1: f64, top10: f64, concentration: f64) -> Vec<String> {
        let mut warnings = Vec::new();

        if top1 >= 50.0 {
            warnings.push(format!("单一地址持仓过高 ({:.1}%)，极高砸盘风险", top1));
        } else if top1 >= 30.0 {
            warnings.push(format!("最大持仓地址占比 {:.1}%，存在砸盘风险", top1));
        }

        if top10 >= 80.0 {
            warnings.push(format!("Top10持仓占比 {:.1}%，筹码高度集中", top10));
        }

        if concentration >= 70.0 {
            warnings.push("筹码集中度过高，建议谨慎".to_string());
        }

        warnings
    }

    /// 检测钱包集群
    pub fn detect_clusters(&self, trades: &[TradeInfo]) -> Vec<WalletCluster> {
        let mut clusters: Vec<WalletCluster> = Vec::new();
        let mut processed: HashSet<String> = HashSet::new();

        // 按时间排序
        let mut sorted_trades = trades.to_vec();
        sorted_trades.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));

        // 查找时间相近的交易
        for i in 0..sorted_trades.len() {
            if processed.contains(&sorted_trades[i].wallet_address) {
                continue;
            }

            let mut cluster_wallets: Vec<String> = vec![sorted_trades[i].wallet_address.clone()];
            let base_time = sorted_trades[i].timestamp;

            for j in (i + 1)..sorted_trades.len() {
                let time_diff = (sorted_trades[j].timestamp - base_time).num_seconds().abs();

                if time_diff <= self.correlation_time_window
                    && sorted_trades[j].is_buy == sorted_trades[i].is_buy
                    && !processed.contains(&sorted_trades[j].wallet_address)
                {
                    cluster_wallets.push(sorted_trades[j].wallet_address.clone());
                }
            }

            if cluster_wallets.len() >= self.min_cluster_size {
                for addr in &cluster_wallets {
                    processed.insert(addr.clone());
                }

                let cluster_type = self.classify_cluster(&cluster_wallets, trades);
                let total_value: f64 = trades
                    .iter()
                    .filter(|t| cluster_wallets.contains(&t.wallet_address))
                    .map(|t| t.value_usd)
                    .sum();

                clusters.push(WalletCluster {
                    id: format!("cluster_{}", clusters.len()),
                    wallets: cluster_wallets,
                    cluster_type,
                    total_value_usd: total_value,
                    detected_at: Utc::now(),
                    confidence: 0.7, // 基础置信度
                });
            }
        }

        clusters
    }

    /// 分类集群类型
    fn classify_cluster(&self, wallets: &[String], trades: &[TradeInfo]) -> ClusterType {
        // 检查是否都是早期买入
        let early_buys = trades
            .iter()
            .filter(|t| wallets.contains(&t.wallet_address) && t.is_buy && t.is_early)
            .count();

        if early_buys == wallets.len() {
            return ClusterType::Sniper;
        }

        // 检查是否有大量相同时间的交易
        let same_time_trades = trades
            .iter()
            .filter(|t| wallets.contains(&t.wallet_address))
            .count();

        if same_time_trades > wallets.len() * 2 {
            return ClusterType::Bot;
        }

        ClusterType::Related
    }

    /// 判断是洗盘还是砸盘
    pub fn analyze_selling_pattern(
        &self,
        wallet: &str,
        trades: &[TradeInfo],
        price_history: &[PricePoint],
    ) -> SellingPatternAnalysis {
        // 找出该钱包的卖出交易
        let sells: Vec<&TradeInfo> = trades
            .iter()
            .filter(|t| t.wallet_address == wallet && !t.is_buy)
            .collect();

        if sells.is_empty() {
            return SellingPatternAnalysis {
                pattern: SellingPattern::None,
                confidence: 0.0,
                details: "无卖出记录".to_string(),
            };
        }

        // 检查卖出后是否回买
        let mut rebuy_count = 0;
        let mut total_sells = 0;

        for sell in &sells {
            total_sells += 1;

            // 查找卖出后的回买
            let rebuy = trades.iter().find(|t| {
                t.wallet_address == wallet
                    && t.is_buy
                    && t.timestamp > sell.timestamp
                    && (t.timestamp - sell.timestamp).num_seconds() <= self.wash_trade_rebuy_window
            });

            if rebuy.is_some() {
                rebuy_count += 1;
            }
        }

        let rebuy_rate = rebuy_count as f64 / total_sells as f64;

        // 检查价格是否快速恢复
        let price_recovered = self.check_price_recovery(sells.last().unwrap(), price_history);

        // 判断模式
        if rebuy_rate >= 0.7 && price_recovered {
            SellingPatternAnalysis {
                pattern: SellingPattern::WashTrading,
                confidence: rebuy_rate,
                details: format!(
                    "洗盘特征：{:.0}%卖出后回买，价格快速恢复",
                    rebuy_rate * 100.0
                ),
            }
        } else if rebuy_rate < 0.3 && !price_recovered {
            SellingPatternAnalysis {
                pattern: SellingPattern::Dumping,
                confidence: 1.0 - rebuy_rate,
                details: format!("砸盘特征：仅{:.0}%回买，价格未恢复", rebuy_rate * 100.0),
            }
        } else {
            SellingPatternAnalysis {
                pattern: SellingPattern::Mixed,
                confidence: 0.5,
                details: "混合模式，无法明确判断".to_string(),
            }
        }
    }

    /// 检查价格是否恢复
    fn check_price_recovery(&self, sell: &TradeInfo, price_history: &[PricePoint]) -> bool {
        let sell_price = sell.price_usd;

        // 找卖出后的价格
        let after_prices: Vec<&PricePoint> = price_history
            .iter()
            .filter(|p| p.timestamp > sell.timestamp)
            .take(10)
            .collect();

        if after_prices.is_empty() {
            return false;
        }

        // 检查是否恢复到卖出价格的指定比例
        let recovery_threshold = sell_price * (self.wash_trade_price_recovery / 100.0);
        after_prices.iter().any(|p| p.price >= recovery_threshold)
    }

    /// 追踪筹码流向
    pub fn track_chips_flow(&self, trades: &[TradeInfo]) -> ChipsFlowAnalysis {
        let mut inflow: HashMap<String, f64> = HashMap::new();
        let mut outflow: HashMap<String, f64> = HashMap::new();

        for trade in trades {
            if trade.is_buy {
                *inflow.entry(trade.wallet_address.clone()).or_insert(0.0) += trade.value_usd;
            } else {
                *outflow.entry(trade.wallet_address.clone()).or_insert(0.0) += trade.value_usd;
            }
        }

        // 计算净流入
        let mut net_flow: Vec<(String, f64)> = Vec::new();
        let all_wallets: HashSet<String> = inflow.keys().chain(outflow.keys()).cloned().collect();

        for wallet in all_wallets {
            let in_val = inflow.get(&wallet).unwrap_or(&0.0);
            let out_val = outflow.get(&wallet).unwrap_or(&0.0);
            net_flow.push((wallet, in_val - out_val));
        }

        net_flow.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

        let top_accumulators: Vec<(String, f64)> = net_flow
            .iter()
            .filter(|(_, v)| *v > 0.0)
            .take(10)
            .cloned()
            .collect();

        let top_distributors: Vec<(String, f64)> = net_flow
            .iter()
            .filter(|(_, v)| *v < 0.0)
            .take(10)
            .map(|(a, v)| (a.clone(), v.abs()))
            .collect();

        let total_inflow: f64 = inflow.values().sum();
        let total_outflow: f64 = outflow.values().sum();

        ChipsFlowAnalysis {
            total_inflow_usd: total_inflow,
            total_outflow_usd: total_outflow,
            net_flow_usd: total_inflow - total_outflow,
            top_accumulators,
            top_distributors,
            flow_direction: if total_inflow > total_outflow {
                FlowDirection::Accumulating
            } else {
                FlowDirection::Distributing
            },
        }
    }
}

/// 持仓者信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HolderInfo {
    pub address: String,
    pub balance: f64,
    pub is_dev: bool,
    pub is_sniper: bool,
    pub is_smart_money: bool,
    pub tags: Vec<String>,
}

/// 筹码分析结果
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ChipsAnalysis {
    pub total_holders: u32,
    pub top1_percent: f64,
    pub top5_percent: f64,
    pub top10_percent: f64,
    pub top20_percent: f64,
    pub top50_percent: f64,
    pub dev_holding_percent: f64,
    pub sniper_holding_percent: f64,
    pub smart_money_holding_percent: f64,
    pub concentration_score: f64,
    pub whales: Vec<WhaleInfo>,
    pub distribution: HoldingDistribution,
    pub risk_level: ChipsRiskLevel,
    pub warnings: Vec<String>,
}

/// 巨鲸信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WhaleInfo {
    pub address: String,
    pub balance: f64,
    pub percent: f64,
    pub is_dev: bool,
    pub is_sniper: bool,
    pub is_smart_money: bool,
    pub tags: Vec<String>,
}

/// 持仓分布
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HoldingDistribution {
    pub tiny_holders: u32,   // < 0.01%
    pub small_holders: u32,  // 0.01% - 0.1%
    pub medium_holders: u32, // 0.1% - 1%
    pub large_holders: u32,  // 1% - 5%
    pub whale_holders: u32,  // > 5%
}

/// 筹码风险等级
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChipsRiskLevel {
    Low,
    #[default]
    Medium,
    High,
    Critical,
}

/// 交易信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeInfo {
    pub wallet_address: String,
    pub is_buy: bool,
    pub value_usd: f64,
    pub price_usd: f64,
    pub timestamp: DateTime<Utc>,
    pub is_early: bool,
}

/// 钱包集群
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WalletCluster {
    pub id: String,
    pub wallets: Vec<String>,
    pub cluster_type: ClusterType,
    pub total_value_usd: f64,
    pub detected_at: DateTime<Utc>,
    pub confidence: f64,
}

/// 集群类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClusterType {
    MarketMaker,
    Sniper,
    Related,
    Bot,
    Unknown,
}

/// 价格点
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PricePoint {
    pub price: f64,
    pub timestamp: DateTime<Utc>,
}

/// 卖出模式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SellingPattern {
    WashTrading, // 洗盘
    Dumping,     // 砸盘
    Mixed,       // 混合
    None,        // 无
}

/// 卖出模式分析
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SellingPatternAnalysis {
    pub pattern: SellingPattern,
    pub confidence: f64,
    pub details: String,
}

/// 筹码流向
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FlowDirection {
    Accumulating,
    Distributing,
    Neutral,
}

/// 筹码流向分析
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChipsFlowAnalysis {
    pub total_inflow_usd: f64,
    pub total_outflow_usd: f64,
    pub net_flow_usd: f64,
    pub top_accumulators: Vec<(String, f64)>,
    pub top_distributors: Vec<(String, f64)>,
    pub flow_direction: FlowDirection,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_holders() -> Vec<HolderInfo> {
        vec![
            HolderInfo {
                address: "whale1".to_string(),
                balance: 30_000_000.0,
                is_dev: true,
                is_sniper: false,
                is_smart_money: false,
                tags: vec!["dev".to_string()],
            },
            HolderInfo {
                address: "whale2".to_string(),
                balance: 15_000_000.0,
                is_dev: false,
                is_sniper: true,
                is_smart_money: false,
                tags: vec!["sniper".to_string()],
            },
            HolderInfo {
                address: "holder1".to_string(),
                balance: 5_000_000.0,
                is_dev: false,
                is_sniper: false,
                is_smart_money: true,
                tags: vec!["smart_money".to_string()],
            },
            HolderInfo {
                address: "holder2".to_string(),
                balance: 1_000_000.0,
                is_dev: false,
                is_sniper: false,
                is_smart_money: false,
                tags: vec![],
            },
        ]
    }

    #[test]
    fn test_chips_analysis() {
        let analyzer = ChipsAnalyzer::new();
        let holders = create_test_holders();
        let total_supply = 100_000_000.0;

        let analysis = analyzer.analyze(&holders, total_supply);

        assert_eq!(analysis.total_holders, 4);
        assert_eq!(analysis.top1_percent, 30.0);
        assert!(analysis.concentration_score > 50.0);
        assert!(!analysis.whales.is_empty());
    }

    #[test]
    fn test_whale_identification() {
        let analyzer = ChipsAnalyzer::new();
        let holders = create_test_holders();
        let total_supply = 100_000_000.0;

        let analysis = analyzer.analyze(&holders, total_supply);

        // whale1 (30%) and whale2 (15%) should be identified as whales
        assert!(analysis.whales.len() >= 2);
    }
}
