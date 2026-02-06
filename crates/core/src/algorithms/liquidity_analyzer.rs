//! 流动性池分析算法

use serde::{Deserialize, Serialize};

/// 流动性分析器
pub struct LiquidityAnalyzer {
    /// 最小健康流动性 (USD)
    pub min_healthy_liquidity: f64,
    /// 高风险流动性阈值 (USD)
    pub high_risk_liquidity_threshold: f64,
    /// 滑点警告阈值 (%)
    pub slippage_warning_threshold: f64,
}

impl Default for LiquidityAnalyzer {
    fn default() -> Self {
        Self {
            min_healthy_liquidity: 50_000.0,
            high_risk_liquidity_threshold: 10_000.0,
            slippage_warning_threshold: 5.0,
        }
    }
}

impl LiquidityAnalyzer {
    pub fn new() -> Self {
        Self::default()
    }

    /// 分析流动性池
    pub fn analyze(&self, pool: &PoolData) -> LiquidityAnalysis {
        let depth_score = self.calculate_depth_score(pool.total_liquidity_usd);
        let balance_score =
            self.calculate_balance_score(pool.base_reserve, pool.quote_reserve, pool.price_usd);
        let volume_ratio = self.calculate_volume_ratio(pool.volume_24h, pool.total_liquidity_usd);
        let health_score = self.calculate_health_score(depth_score, balance_score, volume_ratio);

        let slippage_1k = self.estimate_slippage(1_000.0, pool);
        let slippage_5k = self.estimate_slippage(5_000.0, pool);
        let slippage_10k = self.estimate_slippage(10_000.0, pool);

        let maker_cost = self.estimate_maker_cost(pool);
        let risk_level = self.assess_risk_level(pool, health_score);

        LiquidityAnalysis {
            pool_address: pool.pair_address.clone(),
            token_address: pool.token_address.clone(),
            dex: pool.dex.clone(),
            total_liquidity_usd: pool.total_liquidity_usd,
            base_reserve: pool.base_reserve,
            quote_reserve: pool.quote_reserve,
            price_usd: pool.price_usd,
            depth_score,
            balance_score,
            volume_ratio,
            health_score,
            slippage_estimates: SlippageEstimates {
                amount_1k: slippage_1k,
                amount_5k: slippage_5k,
                amount_10k: slippage_10k,
            },
            maker_cost_estimate: maker_cost,
            risk_level,
            warnings: self.generate_warnings(pool, health_score, slippage_5k),
        }
    }

    /// 计算池子深度评分 (0-100)
    fn calculate_depth_score(&self, liquidity_usd: f64) -> f64 {
        match liquidity_usd {
            l if l >= 1_000_000.0 => 100.0,
            l if l >= 500_000.0 => 90.0 + (l - 500_000.0) / 500_000.0 * 10.0,
            l if l >= 100_000.0 => 70.0 + (l - 100_000.0) / 400_000.0 * 20.0,
            l if l >= 50_000.0 => 50.0 + (l - 50_000.0) / 50_000.0 * 20.0,
            l if l >= 10_000.0 => 20.0 + (l - 10_000.0) / 40_000.0 * 30.0,
            l if l >= 1_000.0 => 5.0 + (l - 1_000.0) / 9_000.0 * 15.0,
            _ => 0.0,
        }
    }

    /// 计算池子平衡度评分 (0-100)
    fn calculate_balance_score(&self, base_reserve: f64, quote_reserve: f64, price: f64) -> f64 {
        if base_reserve <= 0.0 || quote_reserve <= 0.0 || price <= 0.0 {
            return 0.0;
        }

        // 计算理论上的平衡比例
        let base_value = base_reserve * price;
        let total_value = base_value + quote_reserve;

        if total_value <= 0.0 {
            return 0.0;
        }

        let base_ratio = base_value / total_value;
        // 理想情况下 base_ratio 应该接近 0.5
        let deviation = (base_ratio - 0.5).abs();

        // 偏差越小，分数越高
        (1.0 - deviation * 2.0).max(0.0) * 100.0
    }

    /// 计算交易量/流动性比率
    fn calculate_volume_ratio(&self, volume_24h: f64, liquidity: f64) -> f64 {
        if liquidity <= 0.0 {
            return 0.0;
        }
        volume_24h / liquidity
    }

    /// 计算综合健康度评分 (0-100)
    fn calculate_health_score(
        &self,
        depth_score: f64,
        balance_score: f64,
        volume_ratio: f64,
    ) -> f64 {
        // 交易量比率评分
        let volume_score = match volume_ratio {
            r if r >= 2.0 => 100.0,
            r if r >= 1.0 => 80.0 + (r - 1.0) * 20.0,
            r if r >= 0.5 => 60.0 + (r - 0.5) * 40.0,
            r if r >= 0.1 => 30.0 + (r - 0.1) * 75.0,
            r => r * 300.0,
        };

        // 加权平均
        depth_score * 0.5 + balance_score * 0.2 + volume_score * 0.3
    }

    /// 估算滑点 (%)
    pub fn estimate_slippage(&self, amount_usd: f64, pool: &PoolData) -> f64 {
        if pool.total_liquidity_usd <= 0.0 {
            return 100.0;
        }

        // 使用恒定乘积公式估算滑点
        // 滑点 ≈ amount / (2 * liquidity) * 100
        let slippage = (amount_usd / (2.0 * pool.total_liquidity_usd)) * 100.0;

        // 考虑池子深度的非线性影响
        let depth_factor = if pool.total_liquidity_usd < 10_000.0 {
            2.0
        } else if pool.total_liquidity_usd < 50_000.0 {
            1.5
        } else {
            1.0
        };

        (slippage * depth_factor).min(100.0)
    }

    /// 估算庄家成本位
    pub fn estimate_maker_cost(&self, pool: &PoolData) -> Option<MakerCostEstimate> {
        if pool.total_liquidity_usd <= 0.0 || pool.price_usd <= 0.0 {
            return None;
        }

        // 假设庄家提供了大部分流动性
        // 估算其平均成本
        let estimated_maker_liquidity_percent = 0.7; // 假设庄家占70%流动性
        let maker_liquidity = pool.total_liquidity_usd * estimated_maker_liquidity_percent;

        // 庄家的代币数量估算
        let maker_tokens = pool.base_reserve * estimated_maker_liquidity_percent;

        // 如果庄家在当前价格附近添加流动性，其成本约为当前价格
        // 但通常庄家会在更低价格添加，所以估算一个折扣
        let estimated_cost = pool.price_usd * 0.8; // 假设成本是当前价格的80%

        Some(MakerCostEstimate {
            estimated_cost_price: estimated_cost,
            estimated_liquidity_usd: maker_liquidity,
            estimated_token_amount: maker_tokens,
            break_even_price: estimated_cost * 1.1, // 考虑手续费后的盈亏平衡点
            confidence: 0.5,                        // 这只是估算，置信度不高
        })
    }

    /// 评估风险等级
    fn assess_risk_level(&self, pool: &PoolData, health_score: f64) -> LiquidityRiskLevel {
        if pool.total_liquidity_usd < self.high_risk_liquidity_threshold {
            return LiquidityRiskLevel::Critical;
        }

        if health_score >= 80.0 {
            LiquidityRiskLevel::Low
        } else if health_score >= 60.0 {
            LiquidityRiskLevel::Medium
        } else if health_score >= 40.0 {
            LiquidityRiskLevel::High
        } else {
            LiquidityRiskLevel::Critical
        }
    }

    /// 生成警告信息
    fn generate_warnings(
        &self,
        pool: &PoolData,
        health_score: f64,
        slippage_5k: f64,
    ) -> Vec<String> {
        let mut warnings = Vec::new();

        if pool.total_liquidity_usd < self.high_risk_liquidity_threshold {
            warnings.push(format!(
                "流动性极低 (${:.0})，交易风险极高",
                pool.total_liquidity_usd
            ));
        } else if pool.total_liquidity_usd < self.min_healthy_liquidity {
            warnings.push(format!(
                "流动性不足 (${:.0})，建议小额交易",
                pool.total_liquidity_usd
            ));
        }

        if slippage_5k > self.slippage_warning_threshold {
            warnings.push(format!(
                "$5000交易滑点过高 ({:.1}%)，建议分批交易",
                slippage_5k
            ));
        }

        if health_score < 40.0 {
            warnings.push("池子健康度较低，请谨慎交易".to_string());
        }

        warnings
    }

    /// 检测流动性变化
    pub fn detect_liquidity_change(&self, before: f64, after: f64) -> Option<LiquidityChangeEvent> {
        if before <= 0.0 {
            return None;
        }

        let change_percent = ((after - before) / before) * 100.0;
        let change_usd = after - before;

        // 只有显著变化才报告
        if change_percent.abs() < 5.0 && change_usd.abs() < 1000.0 {
            return None;
        }

        let event_type = if change_percent > 0.0 {
            LiquidityChangeType::Add
        } else {
            LiquidityChangeType::Remove
        };

        let severity = match change_percent.abs() {
            p if p >= 50.0 => LiquidityChangeSeverity::Critical,
            p if p >= 20.0 => LiquidityChangeSeverity::High,
            p if p >= 10.0 => LiquidityChangeSeverity::Medium,
            _ => LiquidityChangeSeverity::Low,
        };

        Some(LiquidityChangeEvent {
            event_type,
            change_percent,
            change_usd,
            liquidity_before: before,
            liquidity_after: after,
            severity,
        })
    }
}

/// 池子数据
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PoolData {
    pub pair_address: String,
    pub token_address: String,
    pub dex: String,
    pub base_reserve: f64,
    pub quote_reserve: f64,
    pub total_liquidity_usd: f64,
    pub price_usd: f64,
    pub volume_24h: f64,
}

/// 流动性分析结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiquidityAnalysis {
    pub pool_address: String,
    pub token_address: String,
    pub dex: String,
    pub total_liquidity_usd: f64,
    pub base_reserve: f64,
    pub quote_reserve: f64,
    pub price_usd: f64,
    pub depth_score: f64,
    pub balance_score: f64,
    pub volume_ratio: f64,
    pub health_score: f64,
    pub slippage_estimates: SlippageEstimates,
    pub maker_cost_estimate: Option<MakerCostEstimate>,
    pub risk_level: LiquidityRiskLevel,
    pub warnings: Vec<String>,
}

/// 滑点估算
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SlippageEstimates {
    pub amount_1k: f64,
    pub amount_5k: f64,
    pub amount_10k: f64,
}

/// 庄家成本估算
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MakerCostEstimate {
    pub estimated_cost_price: f64,
    pub estimated_liquidity_usd: f64,
    pub estimated_token_amount: f64,
    pub break_even_price: f64,
    pub confidence: f64,
}

/// 流动性风险等级
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LiquidityRiskLevel {
    Low,
    Medium,
    High,
    Critical,
}

impl LiquidityRiskLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            LiquidityRiskLevel::Low => "low",
            LiquidityRiskLevel::Medium => "medium",
            LiquidityRiskLevel::High => "high",
            LiquidityRiskLevel::Critical => "critical",
        }
    }
}

/// 流动性变化类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LiquidityChangeType {
    Add,
    Remove,
}

/// 流动性变化严重程度
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LiquidityChangeSeverity {
    Low,
    Medium,
    High,
    Critical,
}

/// 流动性变化事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiquidityChangeEvent {
    pub event_type: LiquidityChangeType,
    pub change_percent: f64,
    pub change_usd: f64,
    pub liquidity_before: f64,
    pub liquidity_after: f64,
    pub severity: LiquidityChangeSeverity,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_pool() -> PoolData {
        PoolData {
            pair_address: "0xpair123".to_string(),
            token_address: "0xtoken123".to_string(),
            dex: "uniswap".to_string(),
            base_reserve: 1_000_000.0,
            quote_reserve: 100_000.0,
            total_liquidity_usd: 200_000.0,
            price_usd: 0.1,
            volume_24h: 50_000.0,
        }
    }

    #[test]
    fn test_analyze_healthy_pool() {
        let analyzer = LiquidityAnalyzer::new();
        let pool = create_test_pool();

        let analysis = analyzer.analyze(&pool);

        assert!(analysis.health_score > 50.0);
        // With 200k liquidity, risk level should be Low or Medium
        assert!(
            analysis.risk_level == LiquidityRiskLevel::Low
                || analysis.risk_level == LiquidityRiskLevel::Medium
        );
        assert!(analysis.warnings.len() < 3);
    }

    #[test]
    fn test_analyze_low_liquidity_pool() {
        let analyzer = LiquidityAnalyzer::new();
        let mut pool = create_test_pool();
        pool.total_liquidity_usd = 5_000.0;

        let analysis = analyzer.analyze(&pool);

        // Low liquidity should result in lower health score
        assert!(analysis.health_score < 60.0);
        assert_eq!(analysis.risk_level, LiquidityRiskLevel::Critical);
        assert!(!analysis.warnings.is_empty());
    }

    #[test]
    fn test_slippage_estimation() {
        let analyzer = LiquidityAnalyzer::new();
        let pool = create_test_pool();

        let slippage_1k = analyzer.estimate_slippage(1_000.0, &pool);
        let slippage_10k = analyzer.estimate_slippage(10_000.0, &pool);

        assert!(slippage_1k < slippage_10k);
        assert!(slippage_1k < 1.0); // 1k in 200k pool should have low slippage
    }

    #[test]
    fn test_liquidity_change_detection() {
        let analyzer = LiquidityAnalyzer::new();

        // 大幅撤出流动性
        let event = analyzer.detect_liquidity_change(100_000.0, 30_000.0);
        assert!(event.is_some());
        let event = event.unwrap();
        assert_eq!(event.event_type, LiquidityChangeType::Remove);
        assert_eq!(event.severity, LiquidityChangeSeverity::Critical);

        // 小幅变化 (1% change, less than 5% threshold and less than $1000)
        let event = analyzer.detect_liquidity_change(100_000.0, 99_500.0);
        assert!(event.is_none());
    }
}
