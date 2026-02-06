//! 趋势聚合算法

use common::{Chain, Token, TrendingToken};
use std::collections::HashMap;

/// 趋势聚合算法
pub struct TrendingAggregator {
    /// 交易量权重
    pub volume_weight: f64,
    /// 聪明钱流入权重
    pub smart_money_weight: f64,
    /// 买入压力权重
    pub buy_pressure_weight: f64,
    /// 独立买家权重
    pub unique_buyers_weight: f64,
    /// 价格变化权重
    pub price_change_weight: f64,
}

impl Default for TrendingAggregator {
    fn default() -> Self {
        Self {
            volume_weight: 0.25,
            smart_money_weight: 0.30,
            buy_pressure_weight: 0.20,
            unique_buyers_weight: 0.15,
            price_change_weight: 0.10,
        }
    }
}

impl TrendingAggregator {
    pub fn new() -> Self {
        Self::default()
    }

    /// 计算趋势得分
    pub fn calculate_trending_score(&self, data: &TrendingData) -> f64 {
        let volume_score = self.normalize_volume_score(data.volume_24h, data.avg_volume);
        let smart_money_score = self.normalize_smart_money_score(data.smart_money_flow);
        let buy_pressure_score =
            self.calculate_buy_pressure_score(data.buy_volume, data.sell_volume);
        let unique_buyers_score = self.normalize_unique_buyers_score(data.unique_buyers_24h);
        let price_change_score = self.normalize_price_change_score(data.price_change_24h);

        let total = volume_score * self.volume_weight
            + smart_money_score * self.smart_money_weight
            + buy_pressure_score * self.buy_pressure_weight
            + unique_buyers_score * self.unique_buyers_weight
            + price_change_score * self.price_change_weight;

        total.clamp(0.0, 100.0)
    }

    /// 标准化交易量得分
    fn normalize_volume_score(&self, volume_24h: f64, avg_volume: f64) -> f64 {
        if avg_volume <= 0.0 {
            return if volume_24h > 0.0 { 50.0 } else { 0.0 };
        }

        let ratio = volume_24h / avg_volume;
        match ratio {
            r if r < 0.5 => r * 40.0,
            r if r < 1.0 => 20.0 + (r - 0.5) * 40.0,
            r if r < 2.0 => 40.0 + (r - 1.0) * 30.0,
            r if r < 5.0 => 70.0 + (r - 2.0) * 8.0,
            _ => 94.0 + (ratio - 5.0).min(1.0) * 6.0,
        }
    }

    /// 标准化聪明钱流入得分
    fn normalize_smart_money_score(&self, smart_money_flow: f64) -> f64 {
        // 聪明钱流入为正表示净买入
        if smart_money_flow <= 0.0 {
            // 净流出
            (50.0 + smart_money_flow / 10000.0).max(0.0)
        } else if smart_money_flow < 10_000.0 {
            50.0 + (smart_money_flow / 10_000.0) * 20.0
        } else if smart_money_flow < 100_000.0 {
            70.0 + ((smart_money_flow - 10_000.0) / 90_000.0) * 20.0
        } else {
            90.0 + ((smart_money_flow - 100_000.0) / 900_000.0).min(1.0) * 10.0
        }
    }

    /// 计算买入压力得分
    fn calculate_buy_pressure_score(&self, buy_volume: f64, sell_volume: f64) -> f64 {
        let total = buy_volume + sell_volume;
        if total <= 0.0 {
            return 50.0;
        }

        let buy_ratio = buy_volume / total;
        // 买入比例 0.5 为中性，越高越好
        match buy_ratio {
            r if r < 0.3 => r * 100.0,
            r if r < 0.5 => 30.0 + (r - 0.3) * 100.0,
            r if r < 0.7 => 50.0 + (r - 0.5) * 150.0,
            _ => 80.0 + (buy_ratio - 0.7) * 66.67,
        }
    }

    /// 标准化独立买家得分
    fn normalize_unique_buyers_score(&self, unique_buyers: u64) -> f64 {
        match unique_buyers {
            0..=10 => unique_buyers as f64 * 3.0,
            11..=50 => 30.0 + (unique_buyers - 10) as f64 * 1.0,
            51..=200 => 70.0 + (unique_buyers - 50) as f64 * 0.15,
            _ => 92.5 + ((unique_buyers - 200) as f64 * 0.01).min(7.5),
        }
    }

    /// 标准化价格变化得分
    fn normalize_price_change_score(&self, price_change: f64) -> f64 {
        // 价格上涨为正
        match price_change {
            p if p < -50.0 => 0.0,
            p if p < -20.0 => 10.0 + (p + 50.0) * 0.33,
            p if p < 0.0 => 20.0 + (p + 20.0) * 1.5,
            p if p < 20.0 => 50.0 + p * 1.5,
            p if p < 100.0 => 80.0 + (p - 20.0) * 0.25,
            _ => 100.0,
        }
    }

    /// 聚合趋势代币列表
    pub fn aggregate_trending(
        &self,
        tokens: Vec<Token>,
        data_map: HashMap<String, TrendingData>,
        previous_ranks: &HashMap<String, u32>,
    ) -> Vec<TrendingToken> {
        let mut trending_tokens: Vec<TrendingToken> = tokens
            .into_iter()
            .filter_map(|token| {
                let data = data_map.get(&token.address)?;
                let trending_score = self.calculate_trending_score(data);

                Some(TrendingToken {
                    token,
                    trending_score,
                    smart_money_flow: data.smart_money_flow,
                    buy_pressure: data.buy_volume / (data.buy_volume + data.sell_volume + 0.001),
                    unique_buyers_24h: data.unique_buyers_24h,
                    unique_sellers_24h: data.unique_sellers_24h,
                    large_txs_24h: data.large_txs_24h,
                    rank: 0,
                    rank_change: 0,
                })
            })
            .collect();

        // 按趋势得分排序
        trending_tokens.sort_by(|a, b| {
            b.trending_score
                .partial_cmp(&a.trending_score)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        // 分配排名并计算排名变化
        for (i, token) in trending_tokens.iter_mut().enumerate() {
            let new_rank = (i + 1) as u32;
            let old_rank = previous_ranks
                .get(&token.token.address)
                .copied()
                .unwrap_or(new_rank);
            token.rank = new_rank;
            token.rank_change = old_rank as i32 - new_rank as i32;
        }

        trending_tokens
    }

    /// 按链筛选趋势代币
    pub fn filter_by_chain(tokens: &[TrendingToken], chain: Chain) -> Vec<TrendingToken> {
        tokens
            .iter()
            .filter(|t| t.token.chain == chain)
            .cloned()
            .collect()
    }
}

/// 趋势数据
#[derive(Debug, Clone, Default)]
pub struct TrendingData {
    /// 24小时交易量
    pub volume_24h: f64,
    /// 平均交易量
    pub avg_volume: f64,
    /// 聪明钱净流入
    pub smart_money_flow: f64,
    /// 买入量
    pub buy_volume: f64,
    /// 卖出量
    pub sell_volume: f64,
    /// 24小时独立买家数
    pub unique_buyers_24h: u64,
    /// 24小时独立卖家数
    pub unique_sellers_24h: u64,
    /// 24小时大额交易数
    pub large_txs_24h: u64,
    /// 24小时价格变化百分比
    pub price_change_24h: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_trending_score() {
        let aggregator = TrendingAggregator::new();

        let data = TrendingData {
            volume_24h: 100_000.0,
            avg_volume: 50_000.0,
            smart_money_flow: 50_000.0,
            buy_volume: 70_000.0,
            sell_volume: 30_000.0,
            unique_buyers_24h: 100,
            unique_sellers_24h: 50,
            large_txs_24h: 10,
            price_change_24h: 30.0,
        };

        let score = aggregator.calculate_trending_score(&data);
        assert!(
            score > 60.0,
            "Strong trending token should have score > 60, got {}",
            score
        );
    }

    #[test]
    fn test_buy_pressure() {
        let aggregator = TrendingAggregator::new();

        // 高买入压力
        let high_pressure = aggregator.calculate_buy_pressure_score(80.0, 20.0);
        assert!(high_pressure > 70.0);

        // 低买入压力
        let low_pressure = aggregator.calculate_buy_pressure_score(20.0, 80.0);
        assert!(low_pressure < 30.0);
    }
}
