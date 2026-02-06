//! DEV信誉分析算法

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// DEV分析器
pub struct DeployerAnalyzer {
    /// 成功市值阈值 (USD) - 达到此市值算成功
    pub success_market_cap_threshold: f64,
    /// 跑路判定阈值 - 市值下跌百分比
    pub rug_drop_threshold: f64,
    /// 跑路时间阈值 (小时) - 多快归零算跑路
    pub rug_time_threshold_hours: f64,
    /// 优质DEV成功率阈值
    pub quality_success_rate: f64,
    /// 连续发盘者部署数量阈值
    pub serial_deployer_count: u32,
    /// 跑路专业户跑路率阈值
    pub rugger_rug_rate: f64,
}

impl Default for DeployerAnalyzer {
    fn default() -> Self {
        Self {
            success_market_cap_threshold: 100_000.0, // 100K MC
            rug_drop_threshold: 90.0,                // 下跌90%
            rug_time_threshold_hours: 24.0,          // 24小时内
            quality_success_rate: 30.0,              // 30%成功率
            serial_deployer_count: 10,               // 10个以上部署
            rugger_rug_rate: 50.0,                   // 50%跑路率
        }
    }
}

impl DeployerAnalyzer {
    pub fn new() -> Self {
        Self::default()
    }

    /// 分析DEV信誉
    pub fn analyze(&self, deployer: &str, tokens: &[DeployedToken]) -> DeployerAnalysis {
        let total_deployments = tokens.len() as u32;

        if total_deployments == 0 {
            return DeployerAnalysis {
                address: deployer.to_string(),
                total_deployments: 0,
                successful_tokens: 0,
                rugged_tokens: 0,
                success_rate: 0.0,
                rug_rate: 0.0,
                reputation_score: 0.0,
                dev_type: DeployerType::New,
                risk_level: DeployerRiskLevel::Unknown,
                token_history: Vec::new(),
                warnings: vec!["新DEV，无历史记录".to_string()],
            };
        }

        // 分析每个代币
        let mut successful_tokens = 0u32;
        let mut rugged_tokens = 0u32;
        let mut token_history = Vec::new();

        for token in tokens {
            let analysis = self.analyze_token(token);
            if analysis.is_successful {
                successful_tokens += 1;
            }
            if analysis.is_rugged {
                rugged_tokens += 1;
            }
            token_history.push(analysis);
        }

        let success_rate = (successful_tokens as f64 / total_deployments as f64) * 100.0;
        let rug_rate = (rugged_tokens as f64 / total_deployments as f64) * 100.0;

        // 确定DEV类型
        let dev_type = self.determine_dev_type(total_deployments, success_rate, rug_rate);

        // 计算信誉评分 (-100 到 100)
        let reputation_score = self.calculate_reputation_score(
            success_rate,
            rug_rate,
            total_deployments,
            &token_history,
        );

        // 确定风险等级
        let risk_level = self.determine_risk_level(&dev_type, reputation_score);

        // 生成警告
        let warnings = self.generate_warnings(&dev_type, rug_rate, &token_history);

        DeployerAnalysis {
            address: deployer.to_string(),
            total_deployments,
            successful_tokens,
            rugged_tokens,
            success_rate,
            rug_rate,
            reputation_score,
            dev_type,
            risk_level,
            token_history,
            warnings,
        }
    }

    /// 分析单个代币
    fn analyze_token(&self, token: &DeployedToken) -> TokenAnalysis {
        let is_successful = token.max_market_cap >= self.success_market_cap_threshold;

        // 判断是否跑路
        let is_rugged = self.detect_rug(token);
        let rug_type = if is_rugged {
            Some(self.classify_rug_type(token))
        } else {
            None
        };

        // 计算存活时间
        let lifetime_hours = if let Some(rug_time) = token.rugged_at {
            (rug_time - token.deployed_at).num_hours() as f64
        } else {
            (Utc::now() - token.deployed_at).num_hours() as f64
        };

        TokenAnalysis {
            token_address: token.token_address.clone(),
            token_symbol: token.token_symbol.clone(),
            max_market_cap: token.max_market_cap,
            current_market_cap: token.current_market_cap,
            is_successful,
            is_rugged,
            rug_type,
            lifetime_hours,
            deployed_at: token.deployed_at,
        }
    }

    /// 检测是否跑路
    fn detect_rug(&self, token: &DeployedToken) -> bool {
        if token.max_market_cap <= 0.0 {
            return false;
        }

        // 市值下跌超过阈值
        let drop_percent =
            ((token.max_market_cap - token.current_market_cap) / token.max_market_cap) * 100.0;

        if drop_percent >= self.rug_drop_threshold {
            // 检查是否在短时间内发生
            if let Some(rug_time) = token.rugged_at {
                let hours_to_rug = (rug_time - token.deployed_at).num_hours() as f64;
                return hours_to_rug <= self.rug_time_threshold_hours;
            }
            // 如果没有明确的跑路时间，但市值已经归零，也算跑路
            return token.current_market_cap < 1000.0;
        }

        false
    }

    /// 分类跑路类型
    fn classify_rug_type(&self, token: &DeployedToken) -> RugType {
        let lifetime_hours = if let Some(rug_time) = token.rugged_at {
            (rug_time - token.deployed_at).num_hours() as f64
        } else {
            (Utc::now() - token.deployed_at).num_hours() as f64
        };

        if lifetime_hours < 1.0 {
            RugType::InstantRug // 1小时内跑路
        } else if lifetime_hours < 6.0 {
            RugType::QuickRug // 6小时内跑路
        } else if lifetime_hours < 24.0 {
            RugType::SlowRug // 24小时内跑路
        } else {
            RugType::DelayedRug // 超过24小时
        }
    }

    /// 确定DEV类型
    fn determine_dev_type(&self, total: u32, success_rate: f64, rug_rate: f64) -> DeployerType {
        if total == 1 {
            return DeployerType::New;
        }

        if rug_rate >= self.rugger_rug_rate {
            return DeployerType::Rugger;
        }

        if total >= self.serial_deployer_count && success_rate < 10.0 {
            return DeployerType::SerialDeployer;
        }

        if success_rate >= self.quality_success_rate && rug_rate < 10.0 {
            return DeployerType::Quality;
        }

        if success_rate >= 10.0 && success_rate < self.quality_success_rate {
            return DeployerType::Normal;
        }

        DeployerType::Normal
    }

    /// 计算信誉评分 (-100 到 100)
    fn calculate_reputation_score(
        &self,
        success_rate: f64,
        rug_rate: f64,
        total_deployments: u32,
        token_history: &[TokenAnalysis],
    ) -> f64 {
        // 基础分数基于成功率
        let base_score = (success_rate - 50.0) * 2.0; // -100 到 100

        // 跑路惩罚
        let rug_penalty = rug_rate * 1.5; // 最多 -150

        // 经验加成 (部署越多，权重越高)
        let experience_bonus = (total_deployments as f64).ln() * 5.0; // 对数增长

        // 最近表现加成/惩罚
        let recent_bonus = self.calculate_recent_performance(token_history);

        let score = base_score - rug_penalty + experience_bonus + recent_bonus;
        score.clamp(-100.0, 100.0)
    }

    /// 计算最近表现
    fn calculate_recent_performance(&self, token_history: &[TokenAnalysis]) -> f64 {
        if token_history.is_empty() {
            return 0.0;
        }

        // 取最近5个代币
        let recent: Vec<&TokenAnalysis> = token_history.iter().rev().take(5).collect();

        let recent_success = recent.iter().filter(|t| t.is_successful).count() as f64;
        let recent_rug = recent.iter().filter(|t| t.is_rugged).count() as f64;

        (recent_success - recent_rug) * 5.0 // -25 到 25
    }

    /// 确定风险等级
    fn determine_risk_level(
        &self,
        dev_type: &DeployerType,
        reputation_score: f64,
    ) -> DeployerRiskLevel {
        match dev_type {
            DeployerType::Rugger => DeployerRiskLevel::Critical,
            DeployerType::SerialDeployer => DeployerRiskLevel::High,
            DeployerType::New => DeployerRiskLevel::Unknown,
            DeployerType::Quality => {
                if reputation_score >= 50.0 {
                    DeployerRiskLevel::Low
                } else {
                    DeployerRiskLevel::Medium
                }
            }
            DeployerType::Normal => {
                if reputation_score >= 30.0 {
                    DeployerRiskLevel::Medium
                } else if reputation_score >= 0.0 {
                    DeployerRiskLevel::High
                } else {
                    DeployerRiskLevel::Critical
                }
            }
        }
    }

    /// 生成警告
    fn generate_warnings(
        &self,
        dev_type: &DeployerType,
        rug_rate: f64,
        token_history: &[TokenAnalysis],
    ) -> Vec<String> {
        let mut warnings = Vec::new();

        match dev_type {
            DeployerType::Rugger => {
                warnings.push(format!("高风险DEV：跑路率 {:.1}%", rug_rate));
            }
            DeployerType::SerialDeployer => {
                warnings.push("连续发盘者：大量部署，成功率极低".to_string());
            }
            DeployerType::New => {
                warnings.push("新DEV：无历史记录，请谨慎".to_string());
            }
            _ => {}
        }

        // 检查最近是否有跑路
        let recent_rugs: Vec<&TokenAnalysis> = token_history
            .iter()
            .rev()
            .take(3)
            .filter(|t| t.is_rugged)
            .collect();

        if !recent_rugs.is_empty() {
            warnings.push(format!("最近3个代币中有{}个跑路", recent_rugs.len()));
        }

        // 检查是否有快速跑路
        let instant_rugs = token_history
            .iter()
            .filter(|t| t.rug_type == Some(RugType::InstantRug))
            .count();

        if instant_rugs > 0 {
            warnings.push(format!("有{}次1小时内跑路记录", instant_rugs));
        }

        warnings
    }

    /// 判断是否应该加入黑名单
    pub fn should_blacklist(&self, analysis: &DeployerAnalysis) -> bool {
        matches!(analysis.dev_type, DeployerType::Rugger)
            || analysis.rug_rate >= 70.0
            || analysis.reputation_score <= -50.0
    }

    /// 判断是否应该加入白名单
    pub fn should_whitelist(&self, analysis: &DeployerAnalysis) -> bool {
        matches!(analysis.dev_type, DeployerType::Quality)
            && analysis.total_deployments >= 5
            && analysis.rug_rate < 5.0
            && analysis.reputation_score >= 60.0
    }
}

/// 已部署代币信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeployedToken {
    pub token_address: String,
    pub token_symbol: Option<String>,
    pub max_market_cap: f64,
    pub current_market_cap: f64,
    pub deployed_at: DateTime<Utc>,
    pub rugged_at: Option<DateTime<Utc>>,
}

/// 代币分析结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenAnalysis {
    pub token_address: String,
    pub token_symbol: Option<String>,
    pub max_market_cap: f64,
    pub current_market_cap: f64,
    pub is_successful: bool,
    pub is_rugged: bool,
    pub rug_type: Option<RugType>,
    pub lifetime_hours: f64,
    pub deployed_at: DateTime<Utc>,
}

/// DEV分析结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeployerAnalysis {
    pub address: String,
    pub total_deployments: u32,
    pub successful_tokens: u32,
    pub rugged_tokens: u32,
    pub success_rate: f64,
    pub rug_rate: f64,
    pub reputation_score: f64,
    pub dev_type: DeployerType,
    pub risk_level: DeployerRiskLevel,
    pub token_history: Vec<TokenAnalysis>,
    pub warnings: Vec<String>,
}

/// DEV类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeployerType {
    /// 优质DEV
    Quality,
    /// 普通DEV
    Normal,
    /// 连续发盘者
    SerialDeployer,
    /// 跑路专业户
    Rugger,
    /// 新DEV
    New,
}

impl DeployerType {
    pub fn as_str(&self) -> &'static str {
        match self {
            DeployerType::Quality => "quality",
            DeployerType::Normal => "normal",
            DeployerType::SerialDeployer => "serial_deployer",
            DeployerType::Rugger => "rugger",
            DeployerType::New => "new",
        }
    }
}

/// DEV风险等级
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeployerRiskLevel {
    Low,
    Medium,
    High,
    Critical,
    Unknown,
}

/// 跑路类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RugType {
    /// 1小时内跑路
    InstantRug,
    /// 6小时内跑路
    QuickRug,
    /// 24小时内跑路
    SlowRug,
    /// 超过24小时跑路
    DelayedRug,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_tokens() -> Vec<DeployedToken> {
        let now = Utc::now();
        vec![
            DeployedToken {
                token_address: "token1".to_string(),
                token_symbol: Some("T1".to_string()),
                max_market_cap: 500_000.0,
                current_market_cap: 200_000.0,
                deployed_at: now - chrono::Duration::days(30),
                rugged_at: None,
            },
            DeployedToken {
                token_address: "token2".to_string(),
                token_symbol: Some("T2".to_string()),
                max_market_cap: 50_000.0,
                current_market_cap: 100.0,
                deployed_at: now - chrono::Duration::days(20),
                rugged_at: Some(now - chrono::Duration::days(19)),
            },
            DeployedToken {
                token_address: "token3".to_string(),
                token_symbol: Some("T3".to_string()),
                max_market_cap: 200_000.0,
                current_market_cap: 150_000.0,
                deployed_at: now - chrono::Duration::days(10),
                rugged_at: None,
            },
        ]
    }

    #[test]
    fn test_deployer_analysis() {
        let analyzer = DeployerAnalyzer::new();
        let tokens = create_test_tokens();

        let analysis = analyzer.analyze("0xdev123", &tokens);

        assert_eq!(analysis.total_deployments, 3);
        assert_eq!(analysis.successful_tokens, 2); // token1 and token3 reached 100K
        assert!(analysis.rugged_tokens >= 1); // token2 rugged
    }

    #[test]
    fn test_new_dev() {
        let analyzer = DeployerAnalyzer::new();
        let analysis = analyzer.analyze("0xnewdev", &[]);

        assert_eq!(analysis.dev_type, DeployerType::New);
        assert_eq!(analysis.risk_level, DeployerRiskLevel::Unknown);
    }

    #[test]
    fn test_rugger_detection() {
        let analyzer = DeployerAnalyzer::new();
        let now = Utc::now();

        let rugged_tokens: Vec<DeployedToken> = (0..5)
            .map(|i| DeployedToken {
                token_address: format!("rug{}", i),
                token_symbol: Some(format!("RUG{}", i)),
                max_market_cap: 50_000.0,
                current_market_cap: 0.0,
                deployed_at: now - chrono::Duration::days(i as i64 * 5),
                rugged_at: Some(
                    now - chrono::Duration::days(i as i64 * 5) + chrono::Duration::hours(2),
                ),
            })
            .collect();

        let analysis = analyzer.analyze("0xrugger", &rugged_tokens);

        assert_eq!(analysis.dev_type, DeployerType::Rugger);
        assert_eq!(analysis.risk_level, DeployerRiskLevel::Critical);
        assert!(analyzer.should_blacklist(&analysis));
    }
}
