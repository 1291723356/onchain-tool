//! 安全边际评分算法 (Phase 20)
//!
//! 整合庄家成本位、筹码集中度、流动性深度、DEV信誉计算安全边际评分

use chrono::Utc;
use common::Chain;
use serde::{Deserialize, Serialize};
use tracing::debug;

/// 权重配置
const MM_COST_WEIGHT: f64 = 0.35; // 庄家成本位权重
const CHIPS_WEIGHT: f64 = 0.25; // 筹码集中度权重
const LIQUIDITY_WEIGHT: f64 = 0.20; // 流动性深度权重
const DEV_WEIGHT: f64 = 0.20; // DEV信誉权重

/// 安全边际等级
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SafetyLevel {
    /// 优秀 (80-100)
    Excellent,
    /// 良好 (60-79)
    Good,
    /// 中等 (40-59)
    Medium,
    /// 较差 (20-39)
    Poor,
    /// 危险 (0-19)
    Danger,
}

impl SafetyLevel {
    pub fn from_score(score: f64) -> Self {
        if score >= 80.0 {
            SafetyLevel::Excellent
        } else if score >= 60.0 {
            SafetyLevel::Good
        } else if score >= 40.0 {
            SafetyLevel::Medium
        } else if score >= 20.0 {
            SafetyLevel::Poor
        } else {
            SafetyLevel::Danger
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            SafetyLevel::Excellent => "安全边际优秀，风险极低",
            SafetyLevel::Good => "安全边际良好，风险较低",
            SafetyLevel::Medium => "安全边际中等，需谨慎",
            SafetyLevel::Poor => "安全边际较差，风险较高",
            SafetyLevel::Danger => "安全边际危险，风险极高",
        }
    }
}

/// 买入建议
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BuyAdvice {
    /// 最佳买入点：当前价格 ≤ 庄家成本位
    Best,
    /// 安全买入：当前价格 ≤ 庄家成本位 × 1.5
    Safe,
    /// 风险买入：当前价格 ≤ 庄家成本位 × 2
    Risky,
    /// 避免买入：当前价格 > 庄家成本位 × 2
    Avoid,
}

impl BuyAdvice {
    pub fn from_price_ratio(ratio: f64) -> Self {
        if ratio <= 1.0 {
            BuyAdvice::Best
        } else if ratio <= 1.5 {
            BuyAdvice::Safe
        } else if ratio <= 2.0 {
            BuyAdvice::Risky
        } else {
            BuyAdvice::Avoid
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            BuyAdvice::Best => "最佳买入点：当前价格低于或等于庄家成本位",
            BuyAdvice::Safe => "安全买入：当前价格在庄家成本位1.5倍以内",
            BuyAdvice::Risky => "风险买入：当前价格在庄家成本位2倍以内",
            BuyAdvice::Avoid => "避免买入：当前价格超过庄家成本位2倍",
        }
    }
}

/// 庄家成本位输入
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MakerCostInput {
    /// 估算的庄家成本价格
    pub cost_price: Option<f64>,
    /// 当前价格
    pub current_price: f64,
    /// 置信度 (0-1)
    pub confidence: f64,
}

/// 筹码集中度输入
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChipsConcentrationInput {
    /// Top10持仓占比
    pub top10_percent: f64,
    /// Top20持仓占比
    pub top20_percent: f64,
    /// DEV持仓占比
    pub dev_holding_percent: f64,
    /// 聪明钱持仓占比
    pub smart_money_percent: f64,
    /// 总持有人数
    pub total_holders: u32,
}

/// 流动性深度输入
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiquidityDepthInput {
    /// 总流动性 (USD)
    pub total_liquidity_usd: f64,
    /// 流动性健康分数 (0-100)
    pub health_score: f64,
    /// 1%滑点可交易金额
    pub slippage_1_percent: f64,
}

/// DEV信誉输入
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DevReputationInput {
    /// 信誉分数 (0-100)
    pub reputation_score: f64,
    /// 成功率
    pub success_rate: f64,
    /// 跑路率
    pub rug_rate: f64,
    /// 是否黑名单
    pub is_blacklisted: bool,
    /// 是否白名单
    pub is_whitelisted: bool,
}

/// 安全边际计算输入
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SafetyMarginInput {
    pub chain: Chain,
    pub token_address: String,
    pub maker_cost: Option<MakerCostInput>,
    pub chips: Option<ChipsConcentrationInput>,
    pub liquidity: Option<LiquidityDepthInput>,
    pub dev_reputation: Option<DevReputationInput>,
}

/// 安全边际计算结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SafetyMarginResult {
    pub chain: Chain,
    pub token_address: String,
    pub current_price: f64,
    pub maker_cost_price: Option<f64>,
    /// 庄家成本位分数 (0-100)
    pub maker_cost_score: f64,
    /// 筹码集中度分数 (0-100)
    pub chips_concentration_score: f64,
    /// 流动性深度分数 (0-100)
    pub liquidity_depth_score: f64,
    /// DEV信誉分数 (0-100)
    pub dev_reputation_score: f64,
    /// 综合安全边际分数 (0-100)
    pub safety_margin_score: f64,
    /// 安全等级
    pub safety_level: SafetyLevel,
    /// 买入建议
    pub buy_advice: BuyAdvice,
    /// 价格/成本比率
    pub price_to_cost_ratio: Option<f64>,
    /// 建议原因
    pub advice_reason: String,
    /// 各维度详情
    pub dimension_details: DimensionDetails,
    /// 计算时间
    pub calculated_at: chrono::DateTime<Utc>,
}

/// 各维度详情
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DimensionDetails {
    pub maker_cost_detail: String,
    pub chips_detail: String,
    pub liquidity_detail: String,
    pub dev_detail: String,
}

/// 安全边际计算器
pub struct SafetyMarginCalculator {
    /// 庄家成本位权重
    mm_cost_weight: f64,
    /// 筹码集中度权重
    chips_weight: f64,
    /// 流动性深度权重
    liquidity_weight: f64,
    /// DEV信誉权重
    dev_weight: f64,
}

impl Default for SafetyMarginCalculator {
    fn default() -> Self {
        Self::new()
    }
}

impl SafetyMarginCalculator {
    pub fn new() -> Self {
        Self {
            mm_cost_weight: MM_COST_WEIGHT,
            chips_weight: CHIPS_WEIGHT,
            liquidity_weight: LIQUIDITY_WEIGHT,
            dev_weight: DEV_WEIGHT,
        }
    }

    /// 自定义权重
    pub fn with_weights(
        mm_cost_weight: f64,
        chips_weight: f64,
        liquidity_weight: f64,
        dev_weight: f64,
    ) -> Self {
        let total = mm_cost_weight + chips_weight + liquidity_weight + dev_weight;
        Self {
            mm_cost_weight: mm_cost_weight / total,
            chips_weight: chips_weight / total,
            liquidity_weight: liquidity_weight / total,
            dev_weight: dev_weight / total,
        }
    }

    /// 计算安全边际
    pub fn calculate(&self, input: SafetyMarginInput) -> SafetyMarginResult {
        debug!(
            "计算安全边际: chain={:?}, token={}",
            input.chain, input.token_address
        );

        let current_price = input
            .maker_cost
            .as_ref()
            .map(|m| m.current_price)
            .unwrap_or(0.0);
        let maker_cost_price = input.maker_cost.as_ref().and_then(|m| m.cost_price);

        // 计算各维度分数
        let (maker_cost_score, maker_cost_detail) =
            self.calculate_maker_cost_score(&input.maker_cost);
        let (chips_score, chips_detail) = self.calculate_chips_score(&input.chips);
        let (liquidity_score, liquidity_detail) = self.calculate_liquidity_score(&input.liquidity);
        let (dev_score, dev_detail) = self.calculate_dev_score(&input.dev_reputation);

        // 计算综合分数
        let safety_margin_score = maker_cost_score * self.mm_cost_weight
            + chips_score * self.chips_weight
            + liquidity_score * self.liquidity_weight
            + dev_score * self.dev_weight;

        let safety_level = SafetyLevel::from_score(safety_margin_score);

        // 计算价格/成本比率和买入建议
        let (price_to_cost_ratio, buy_advice) =
            if let (Some(cost), true) = (maker_cost_price, current_price > 0.0) {
                if cost > 0.0 {
                    let ratio = current_price / cost;
                    (Some(ratio), BuyAdvice::from_price_ratio(ratio))
                } else {
                    (None, BuyAdvice::Risky)
                }
            } else {
                (None, BuyAdvice::Risky)
            };

        // 生成建议原因
        let advice_reason = self.generate_advice_reason(
            safety_level,
            buy_advice,
            maker_cost_score,
            chips_score,
            liquidity_score,
            dev_score,
        );

        SafetyMarginResult {
            chain: input.chain,
            token_address: input.token_address,
            current_price,
            maker_cost_price,
            maker_cost_score,
            chips_concentration_score: chips_score,
            liquidity_depth_score: liquidity_score,
            dev_reputation_score: dev_score,
            safety_margin_score,
            safety_level,
            buy_advice,
            price_to_cost_ratio,
            advice_reason,
            dimension_details: DimensionDetails {
                maker_cost_detail,
                chips_detail,
                liquidity_detail,
                dev_detail,
            },
            calculated_at: Utc::now(),
        }
    }

    /// 计算庄家成本位分数
    fn calculate_maker_cost_score(&self, input: &Option<MakerCostInput>) -> (f64, String) {
        match input {
            Some(maker) => {
                if let Some(cost_price) = maker.cost_price {
                    if cost_price <= 0.0 || maker.current_price <= 0.0 {
                        return (50.0, "价格数据无效".to_string());
                    }

                    let ratio = maker.current_price / cost_price;

                    // 价格/成本比率越低，分数越高
                    let base_score = if ratio <= 0.8 {
                        100.0 // 价格低于成本80%，极佳
                    } else if ratio <= 1.0 {
                        90.0 + (1.0 - ratio) * 50.0 // 90-100
                    } else if ratio <= 1.5 {
                        70.0 + (1.5 - ratio) * 40.0 // 70-90
                    } else if ratio <= 2.0 {
                        40.0 + (2.0 - ratio) * 60.0 // 40-70
                    } else if ratio <= 3.0 {
                        10.0 + (3.0 - ratio) * 30.0 // 10-40
                    } else {
                        10.0 * (1.0 / ratio).min(1.0) // 0-10
                    };

                    // 根据置信度调整
                    let score = base_score * (0.5 + 0.5 * maker.confidence);

                    let detail = format!(
                        "当前价格/庄家成本={:.2}x, 置信度={:.0}%",
                        ratio,
                        maker.confidence * 100.0
                    );

                    (score.min(100.0).max(0.0), detail)
                } else {
                    (50.0, "庄家成本位未知".to_string())
                }
            }
            None => (50.0, "无庄家成本数据".to_string()),
        }
    }

    /// 计算筹码集中度分数
    fn calculate_chips_score(&self, input: &Option<ChipsConcentrationInput>) -> (f64, String) {
        match input {
            Some(chips) => {
                // 筹码越分散越好
                let concentration_penalty = if chips.top10_percent > 80.0 {
                    40.0 // 极度集中
                } else if chips.top10_percent > 60.0 {
                    25.0
                } else if chips.top10_percent > 40.0 {
                    10.0
                } else {
                    0.0
                };

                // DEV持仓惩罚
                let dev_penalty = if chips.dev_holding_percent > 20.0 {
                    30.0
                } else if chips.dev_holding_percent > 10.0 {
                    15.0
                } else if chips.dev_holding_percent > 5.0 {
                    5.0
                } else {
                    0.0
                };

                // 聪明钱持仓加分
                let smart_money_bonus = (chips.smart_money_percent * 2.0).min(20.0);

                // 持有人数加分
                let holder_bonus = if chips.total_holders > 10000 {
                    15.0
                } else if chips.total_holders > 5000 {
                    10.0
                } else if chips.total_holders > 1000 {
                    5.0
                } else {
                    0.0
                };

                let score = (100.0 - concentration_penalty - dev_penalty
                    + smart_money_bonus
                    + holder_bonus)
                    .min(100.0)
                    .max(0.0);

                let detail = format!(
                    "Top10={:.1}%, DEV={:.1}%, 聪明钱={:.1}%, 持有人={}",
                    chips.top10_percent,
                    chips.dev_holding_percent,
                    chips.smart_money_percent,
                    chips.total_holders
                );

                (score, detail)
            }
            None => (50.0, "无筹码分布数据".to_string()),
        }
    }

    /// 计算流动性深度分数
    fn calculate_liquidity_score(&self, input: &Option<LiquidityDepthInput>) -> (f64, String) {
        match input {
            Some(liq) => {
                // 流动性金额评分
                let liquidity_score = if liq.total_liquidity_usd > 1_000_000.0 {
                    40.0
                } else if liq.total_liquidity_usd > 500_000.0 {
                    35.0
                } else if liq.total_liquidity_usd > 100_000.0 {
                    25.0
                } else if liq.total_liquidity_usd > 50_000.0 {
                    15.0
                } else if liq.total_liquidity_usd > 10_000.0 {
                    10.0
                } else {
                    5.0
                };

                // 健康分数贡献
                let health_contribution = liq.health_score * 0.4;

                // 滑点评分
                let slippage_score = if liq.slippage_1_percent > 50_000.0 {
                    20.0
                } else if liq.slippage_1_percent > 20_000.0 {
                    15.0
                } else if liq.slippage_1_percent > 10_000.0 {
                    10.0
                } else if liq.slippage_1_percent > 5_000.0 {
                    5.0
                } else {
                    0.0
                };

                let score = (liquidity_score + health_contribution + slippage_score)
                    .min(100.0)
                    .max(0.0);

                let detail = format!(
                    "流动性=${:.0}K, 健康度={:.0}, 1%滑点=${:.0}K",
                    liq.total_liquidity_usd / 1000.0,
                    liq.health_score,
                    liq.slippage_1_percent / 1000.0
                );

                (score, detail)
            }
            None => (50.0, "无流动性数据".to_string()),
        }
    }

    /// 计算DEV信誉分数
    fn calculate_dev_score(&self, input: &Option<DevReputationInput>) -> (f64, String) {
        match input {
            Some(dev) => {
                // 黑名单直接0分
                if dev.is_blacklisted {
                    return (0.0, "DEV在黑名单中".to_string());
                }

                // 白名单加分
                let whitelist_bonus = if dev.is_whitelisted { 20.0 } else { 0.0 };

                // 基础信誉分
                let base_score = dev.reputation_score * 0.5;

                // 成功率加分
                let success_bonus = dev.success_rate * 30.0;

                // 跑路率惩罚
                let rug_penalty = dev.rug_rate * 50.0;

                let score = (base_score + success_bonus + whitelist_bonus - rug_penalty)
                    .min(100.0)
                    .max(0.0);

                let detail = format!(
                    "信誉={:.0}, 成功率={:.0}%, 跑路率={:.0}%{}",
                    dev.reputation_score,
                    dev.success_rate * 100.0,
                    dev.rug_rate * 100.0,
                    if dev.is_whitelisted {
                        ", 白名单"
                    } else {
                        ""
                    }
                );

                (score, detail)
            }
            None => (50.0, "无DEV信誉数据".to_string()),
        }
    }

    /// 生成建议原因
    fn generate_advice_reason(
        &self,
        safety_level: SafetyLevel,
        buy_advice: BuyAdvice,
        maker_cost_score: f64,
        chips_score: f64,
        liquidity_score: f64,
        dev_score: f64,
    ) -> String {
        let mut reasons = Vec::new();

        // 分析各维度
        if maker_cost_score >= 70.0 {
            reasons.push("价格接近或低于庄家成本位");
        } else if maker_cost_score < 40.0 {
            reasons.push("价格远高于庄家成本位");
        }

        if chips_score >= 70.0 {
            reasons.push("筹码分布健康");
        } else if chips_score < 40.0 {
            reasons.push("筹码过度集中");
        }

        if liquidity_score >= 70.0 {
            reasons.push("流动性充足");
        } else if liquidity_score < 40.0 {
            reasons.push("流动性不足");
        }

        if dev_score >= 70.0 {
            reasons.push("DEV信誉良好");
        } else if dev_score < 40.0 {
            reasons.push("DEV信誉较差");
        }

        let level_desc = safety_level.description();
        let advice_desc = buy_advice.description();

        if reasons.is_empty() {
            format!("{}。{}", level_desc, advice_desc)
        } else {
            format!(
                "{}。{}。原因: {}",
                level_desc,
                advice_desc,
                reasons.join("; ")
            )
        }
    }

    /// 获取安全边际最佳代币列表
    pub fn rank_opportunities(&self, results: Vec<SafetyMarginResult>) -> Vec<SafetyMarginResult> {
        let mut ranked = results;

        // 按安全边际分数降序排列
        ranked.sort_by(|a, b| {
            b.safety_margin_score
                .partial_cmp(&a.safety_margin_score)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        // 过滤掉危险等级的代币
        ranked
            .into_iter()
            .filter(|r| r.safety_level != SafetyLevel::Danger)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_safety_level_from_score() {
        assert_eq!(SafetyLevel::from_score(85.0), SafetyLevel::Excellent);
        assert_eq!(SafetyLevel::from_score(65.0), SafetyLevel::Good);
        assert_eq!(SafetyLevel::from_score(45.0), SafetyLevel::Medium);
        assert_eq!(SafetyLevel::from_score(25.0), SafetyLevel::Poor);
        assert_eq!(SafetyLevel::from_score(10.0), SafetyLevel::Danger);
    }

    #[test]
    fn test_buy_advice_from_ratio() {
        assert_eq!(BuyAdvice::from_price_ratio(0.8), BuyAdvice::Best);
        assert_eq!(BuyAdvice::from_price_ratio(1.2), BuyAdvice::Safe);
        assert_eq!(BuyAdvice::from_price_ratio(1.8), BuyAdvice::Risky);
        assert_eq!(BuyAdvice::from_price_ratio(2.5), BuyAdvice::Avoid);
    }

    #[test]
    fn test_calculate_safety_margin() {
        let calculator = SafetyMarginCalculator::new();

        let input = SafetyMarginInput {
            chain: Chain::Sol,
            token_address: "test_token".to_string(),
            maker_cost: Some(MakerCostInput {
                cost_price: Some(1.0),
                current_price: 1.2,
                confidence: 0.8,
            }),
            chips: Some(ChipsConcentrationInput {
                top10_percent: 30.0,
                top20_percent: 45.0,
                dev_holding_percent: 5.0,
                smart_money_percent: 10.0,
                total_holders: 5000,
            }),
            liquidity: Some(LiquidityDepthInput {
                total_liquidity_usd: 200_000.0,
                health_score: 75.0,
                slippage_1_percent: 15_000.0,
            }),
            dev_reputation: Some(DevReputationInput {
                reputation_score: 70.0,
                success_rate: 0.4,
                rug_rate: 0.1,
                is_blacklisted: false,
                is_whitelisted: false,
            }),
        };

        let result = calculator.calculate(input);

        assert!(result.safety_margin_score > 0.0);
        assert!(result.safety_margin_score <= 100.0);
        assert_eq!(result.buy_advice, BuyAdvice::Safe);
    }
}
