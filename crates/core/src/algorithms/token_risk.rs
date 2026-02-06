//! 代币风险评估算法

use common::{RiskFactor, RiskLevel, Token};

/// 代币风险评估算法
pub struct TokenRiskAlgorithm {
    /// 流动性权重
    pub liquidity_weight: f64,
    /// 持有者集中度权重
    pub holder_concentration_weight: f64,
    /// 合约风险权重
    pub contract_risk_weight: f64,
    /// 交易模式权重
    pub trading_pattern_weight: f64,
    /// 代币年龄权重
    pub token_age_weight: f64,
}

impl Default for TokenRiskAlgorithm {
    fn default() -> Self {
        Self {
            liquidity_weight: 0.25,
            holder_concentration_weight: 0.25,
            contract_risk_weight: 0.20,
            trading_pattern_weight: 0.15,
            token_age_weight: 0.15,
        }
    }
}

impl TokenRiskAlgorithm {
    pub fn new() -> Self {
        Self::default()
    }

    /// 计算代币风险评分 (0-100, 越高风险越大)
    pub fn calculate_risk_score(
        &self,
        token: &Token,
        analysis: &TokenRiskAnalysis,
    ) -> (f64, Vec<RiskFactor>) {
        let mut factors = Vec::new();
        let mut total_score = 0.0;

        // 1. 流动性风险
        let liquidity_risk =
            self.calculate_liquidity_risk(analysis.liquidity_usd, token.volume_24h);
        if liquidity_risk > 30.0 {
            factors.push(RiskFactor {
                name: "流动性风险".to_string(),
                description: format!(
                    "流动性 ${:.0}, 24h交易量 ${:.0}",
                    analysis.liquidity_usd, token.volume_24h
                ),
                severity: RiskLevel::from_score(liquidity_risk),
                score_impact: liquidity_risk * self.liquidity_weight,
            });
        }
        total_score += liquidity_risk * self.liquidity_weight;

        // 2. 持有者集中度风险
        let concentration_risk = self.calculate_holder_concentration_risk(
            analysis.top10_holder_percent,
            analysis.top1_holder_percent,
            token.holders,
        );
        if concentration_risk > 30.0 {
            factors.push(RiskFactor {
                name: "持仓集中风险".to_string(),
                description: format!(
                    "Top10持仓 {:.1}%, 最大持仓 {:.1}%",
                    analysis.top10_holder_percent, analysis.top1_holder_percent
                ),
                severity: RiskLevel::from_score(concentration_risk),
                score_impact: concentration_risk * self.holder_concentration_weight,
            });
        }
        total_score += concentration_risk * self.holder_concentration_weight;

        // 3. 合约风险
        let contract_risk = self.calculate_contract_risk(analysis);
        if contract_risk > 30.0 {
            factors.push(RiskFactor {
                name: "合约风险".to_string(),
                description: self.get_contract_risk_description(analysis),
                severity: RiskLevel::from_score(contract_risk),
                score_impact: contract_risk * self.contract_risk_weight,
            });
        }
        total_score += contract_risk * self.contract_risk_weight;

        // 4. 交易模式风险
        let trading_risk = self.calculate_trading_pattern_risk(analysis);
        if trading_risk > 30.0 {
            factors.push(RiskFactor {
                name: "交易模式异常".to_string(),
                description: format!(
                    "买卖比 {:.2}, 大额交易占比 {:.1}%",
                    analysis.buy_sell_ratio, analysis.large_tx_percent
                ),
                severity: RiskLevel::from_score(trading_risk),
                score_impact: trading_risk * self.trading_pattern_weight,
            });
        }
        total_score += trading_risk * self.trading_pattern_weight;

        // 5. 代币年龄风险
        let age_risk = self.calculate_age_risk(analysis.token_age_hours);
        if age_risk > 30.0 {
            factors.push(RiskFactor {
                name: "新代币风险".to_string(),
                description: format!("代币创建时间 {:.1} 小时", analysis.token_age_hours),
                severity: RiskLevel::from_score(age_risk),
                score_impact: age_risk * self.token_age_weight,
            });
        }
        total_score += age_risk * self.token_age_weight;

        (total_score.clamp(0.0, 100.0), factors)
    }

    /// 计算流动性风险
    fn calculate_liquidity_risk(&self, liquidity_usd: f64, volume_24h: f64) -> f64 {
        // 流动性越低，风险越高
        let liquidity_score = match liquidity_usd {
            l if l < 1_000.0 => 100.0,
            l if l < 10_000.0 => 80.0 - (l - 1_000.0) / 9_000.0 * 20.0,
            l if l < 100_000.0 => 60.0 - (l - 10_000.0) / 90_000.0 * 30.0,
            l if l < 1_000_000.0 => 30.0 - (l - 100_000.0) / 900_000.0 * 20.0,
            _ => 10.0,
        };

        // 交易量/流动性比率
        let volume_ratio = if liquidity_usd > 0.0 {
            volume_24h / liquidity_usd
        } else {
            0.0
        };

        // 交易量过低也是风险
        let volume_risk = if volume_ratio < 0.1 {
            30.0
        } else if volume_ratio < 0.5 {
            20.0
        } else {
            0.0
        };

        (liquidity_score + volume_risk) / 2.0
    }

    /// 计算持有者集中度风险
    fn calculate_holder_concentration_risk(
        &self,
        top10_percent: f64,
        top1_percent: f64,
        total_holders: u64,
    ) -> f64 {
        // Top1 持仓风险
        let top1_risk = match top1_percent {
            p if p > 50.0 => 100.0,
            p if p > 30.0 => 70.0 + (p - 30.0) * 1.5,
            p if p > 10.0 => 30.0 + (p - 10.0) * 2.0,
            _ => top1_percent * 3.0,
        };

        // Top10 持仓风险
        let top10_risk = match top10_percent {
            p if p > 80.0 => 80.0,
            p if p > 60.0 => 50.0 + (p - 60.0) * 1.5,
            p if p > 40.0 => 20.0 + (p - 40.0) * 1.5,
            _ => 0.0,
        };

        // 持有者数量风险
        let holder_risk = match total_holders {
            h if h < 50 => 50.0,
            h if h < 200 => 30.0,
            h if h < 1000 => 15.0,
            _ => 0.0,
        };

        (top1_risk * 0.4 + top10_risk * 0.4 + holder_risk * 0.2).clamp(0.0, 100.0)
    }

    /// 计算合约风险
    fn calculate_contract_risk(&self, analysis: &TokenRiskAnalysis) -> f64 {
        let mut risk: f64 = 0.0;

        if !analysis.is_verified {
            risk += 30.0;
        }
        if analysis.has_mint_function {
            risk += 25.0;
        }
        if analysis.has_blacklist {
            risk += 20.0;
        }
        if analysis.has_trading_cooldown {
            risk += 15.0;
        }
        if analysis.has_max_tx_limit {
            risk += 10.0;
        }
        if analysis.is_proxy {
            risk += 15.0;
        }
        if !analysis.is_renounced {
            risk += 10.0;
        }

        risk.clamp(0.0, 100.0)
    }

    /// 获取合约风险描述
    fn get_contract_risk_description(&self, analysis: &TokenRiskAnalysis) -> String {
        let mut issues = Vec::new();

        if !analysis.is_verified {
            issues.push("未验证");
        }
        if analysis.has_mint_function {
            issues.push("可增发");
        }
        if analysis.has_blacklist {
            issues.push("有黑名单");
        }
        if !analysis.is_renounced {
            issues.push("未放弃权限");
        }
        if analysis.is_proxy {
            issues.push("代理合约");
        }

        if issues.is_empty() {
            "合约安全".to_string()
        } else {
            issues.join(", ")
        }
    }

    /// 计算交易模式风险
    fn calculate_trading_pattern_risk(&self, analysis: &TokenRiskAnalysis) -> f64 {
        let mut risk: f64 = 0.0;

        // 买卖比异常
        if analysis.buy_sell_ratio < 0.3 || analysis.buy_sell_ratio > 3.0 {
            risk += 30.0;
        } else if analysis.buy_sell_ratio < 0.5 || analysis.buy_sell_ratio > 2.0 {
            risk += 15.0;
        }

        // 大额交易占比过高
        if analysis.large_tx_percent > 50.0 {
            risk += 30.0;
        } else if analysis.large_tx_percent > 30.0 {
            risk += 15.0;
        }

        // 机器人交易占比
        if analysis.bot_tx_percent > 50.0 {
            risk += 25.0;
        } else if analysis.bot_tx_percent > 30.0 {
            risk += 10.0;
        }

        risk.clamp(0.0, 100.0)
    }

    /// 计算代币年龄风险
    fn calculate_age_risk(&self, age_hours: f64) -> f64 {
        match age_hours {
            h if h < 1.0 => 90.0,
            h if h < 6.0 => 70.0,
            h if h < 24.0 => 50.0,
            h if h < 72.0 => 30.0,
            h if h < 168.0 => 15.0,
            _ => 0.0,
        }
    }

    /// 评估代币风险并更新
    pub fn assess_token(&self, token: &mut Token, analysis: &TokenRiskAnalysis) {
        let (score, factors) = self.calculate_risk_score(token, analysis);
        token.update_risk(score, factors);
    }
}

/// 代币风险分析数据
#[derive(Debug, Clone, Default)]
pub struct TokenRiskAnalysis {
    /// 流动性 (USD)
    pub liquidity_usd: f64,
    /// Top10 持有者占比
    pub top10_holder_percent: f64,
    /// 最大持有者占比
    pub top1_holder_percent: f64,
    /// 合约是否已验证
    pub is_verified: bool,
    /// 是否有增发功能
    pub has_mint_function: bool,
    /// 是否有黑名单功能
    pub has_blacklist: bool,
    /// 是否有交易冷却
    pub has_trading_cooldown: bool,
    /// 是否有最大交易限制
    pub has_max_tx_limit: bool,
    /// 是否是代理合约
    pub is_proxy: bool,
    /// 是否已放弃权限
    pub is_renounced: bool,
    /// 买卖比 (买入量/卖出量)
    pub buy_sell_ratio: f64,
    /// 大额交易占比
    pub large_tx_percent: f64,
    /// 机器人交易占比
    pub bot_tx_percent: f64,
    /// 代币年龄 (小时)
    pub token_age_hours: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_risk_scoring() {
        let algo = TokenRiskAlgorithm::new();
        let token = Token::new(
            "0x123".to_string(),
            common::Chain::Ethereum,
            "TEST".to_string(),
            "Test Token".to_string(),
        );

        // 高风险代币
        let high_risk_analysis = TokenRiskAnalysis {
            liquidity_usd: 5000.0,
            top10_holder_percent: 70.0,
            top1_holder_percent: 40.0,
            is_verified: false,
            has_mint_function: true,
            has_blacklist: true,
            token_age_hours: 2.0,
            ..Default::default()
        };

        let (score, factors) = algo.calculate_risk_score(&token, &high_risk_analysis);
        assert!(
            score > 50.0,
            "High risk token should have score > 50, got {}",
            score
        );
        assert!(!factors.is_empty(), "Should have risk factors");
    }

    #[test]
    fn test_low_risk_token() {
        let algo = TokenRiskAlgorithm::new();
        let token = Token::new(
            "0x456".to_string(),
            common::Chain::Ethereum,
            "SAFE".to_string(),
            "Safe Token".to_string(),
        );

        let low_risk_analysis = TokenRiskAnalysis {
            liquidity_usd: 1_000_000.0,
            top10_holder_percent: 30.0,
            top1_holder_percent: 5.0,
            is_verified: true,
            has_mint_function: false,
            has_blacklist: false,
            is_renounced: true,
            buy_sell_ratio: 1.0,
            large_tx_percent: 10.0,
            bot_tx_percent: 5.0,
            token_age_hours: 720.0,
            ..Default::default()
        };

        let (score, _) = algo.calculate_risk_score(&token, &low_risk_analysis);
        assert!(
            score < 30.0,
            "Low risk token should have score < 30, got {}",
            score
        );
    }
}
