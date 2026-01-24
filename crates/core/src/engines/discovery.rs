//! 新代币发现引擎

use crate::algorithms::{TokenRiskAlgorithm, TokenRiskAnalysis};
use crate::services::{GmgnService, PumpToken, SnipedToken, SnipeSignal, SnipeSignalType};
use common::{Chain, NewPair, RiskLevel};
use std::sync::Arc;
use tracing::{debug, info, warn};

/// 新代币发现引擎
pub struct DiscoveryEngine {
    gmgn: Arc<GmgnService>,
    risk_algo: TokenRiskAlgorithm,
    /// 最小流动性阈值
    min_liquidity: f64,
    /// 最大风险评分
    max_risk_score: f64,
}

impl DiscoveryEngine {
    pub fn new(gmgn: Arc<GmgnService>) -> Self {
        Self {
            gmgn,
            risk_algo: TokenRiskAlgorithm::new(),
            min_liquidity: 5000.0,
            max_risk_score: 70.0,
        }
    }

    pub fn with_min_liquidity(mut self, liquidity: f64) -> Self {
        self.min_liquidity = liquidity;
        self
    }

    pub fn with_max_risk(mut self, risk: f64) -> Self {
        self.max_risk_score = risk;
        self
    }

    /// 获取新交易对
    pub async fn get_new_pairs(&self, chain: Chain, limit: u32) -> anyhow::Result<Vec<NewPair>> {
        let pairs = self.gmgn.get_new_pairs(chain, limit).await?;
        info!("Found {} new pairs on {}", pairs.len(), chain);
        Ok(pairs)
    }

    /// 获取筛选后的新交易对
    pub async fn get_filtered_pairs(
        &self,
        chain: Chain,
        filter: NewPairFilter,
    ) -> anyhow::Result<Vec<NewPair>> {
        let mut pairs = self.get_new_pairs(chain, 100).await?;

        // 应用筛选条件
        pairs.retain(|p| {
            // 流动性筛选
            if let Some(min_liq) = filter.min_liquidity {
                if p.current_liquidity < min_liq {
                    return false;
                }
            }
            if let Some(max_liq) = filter.max_liquidity {
                if p.current_liquidity > max_liq {
                    return false;
                }
            }

            // 风险筛选
            if let Some(max_risk) = filter.max_rug_risk {
                if p.rug_risk > max_risk {
                    return false;
                }
            }

            // 聪明钱筛选
            if filter.smart_money_only && !p.smart_money_bought {
                return false;
            }

            // DEX 筛选
            if let Some(ref dexes) = filter.dexes {
                if !dexes.iter().any(|d| d.eq_ignore_ascii_case(&p.dex)) {
                    return false;
                }
            }

            true
        });

        // 限制数量
        if let Some(limit) = filter.limit {
            pairs.truncate(limit as usize);
        }

        Ok(pairs)
    }

    /// 分析新交易对风险
    pub async fn analyze_pair_risk(&self, pair: &mut NewPair) -> anyhow::Result<()> {
        // 构建风险分析数据
        let risk_analysis = TokenRiskAnalysis {
            liquidity_usd: pair.current_liquidity,
            top10_holder_percent: 50.0, // 新币通常集中度较高
            top1_holder_percent: 20.0,
            is_verified: false, // 新币通常未验证
            has_mint_function: true, // 假设有
            has_blacklist: false,
            has_trading_cooldown: false,
            has_max_tx_limit: false,
            is_proxy: false,
            is_renounced: false,
            buy_sell_ratio: 2.0, // 新币买入多
            large_tx_percent: 30.0,
            bot_tx_percent: 40.0,
            token_age_hours: self.calculate_age_hours(pair),
        };

        let (risk_score, _) = self.risk_algo.calculate_risk_score(&pair.token, &risk_analysis);
        pair.rug_risk = risk_score;

        Ok(())
    }

    /// 计算代币年龄 (小时)
    fn calculate_age_hours(&self, pair: &NewPair) -> f64 {
        let now = chrono::Utc::now();
        let duration = now.signed_duration_since(pair.created_at);
        duration.num_minutes() as f64 / 60.0
    }

    /// 获取聪明钱关注的新币
    pub async fn get_smart_money_picks(
        &self,
        chain: Chain,
        limit: u32,
    ) -> anyhow::Result<Vec<NewPair>> {
        let filter = NewPairFilter {
            smart_money_only: true,
            min_liquidity: Some(self.min_liquidity),
            max_rug_risk: Some(self.max_risk_score),
            limit: Some(limit),
            ..Default::default()
        };

        self.get_filtered_pairs(chain, filter).await
    }

    /// 获取低风险新币
    pub async fn get_safe_new_pairs(
        &self,
        chain: Chain,
        limit: u32,
    ) -> anyhow::Result<Vec<NewPair>> {
        let mut pairs = self.get_new_pairs(chain, 50).await?;

        // 分析每个交易对的风险
        for pair in pairs.iter_mut() {
            if let Err(e) = self.analyze_pair_risk(pair).await {
                warn!("Failed to analyze pair risk: {}", e);
            }
        }

        // 按风险排序 (低风险优先)
        pairs.sort_by(|a, b| {
            a.rug_risk
                .partial_cmp(&b.rug_risk)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        // 只保留低风险的
        let safe_pairs: Vec<NewPair> = pairs
            .into_iter()
            .filter(|p| p.rug_risk < 50.0)
            .take(limit as usize)
            .collect();

        Ok(safe_pairs)
    }

    /// 获取发现统计
    pub async fn get_discovery_stats(&self, chain: Chain) -> anyhow::Result<DiscoveryStats> {
        let pairs = self.get_new_pairs(chain, 100).await?;

        let total = pairs.len() as u32;
        let with_smart_money = pairs.iter().filter(|p| p.smart_money_bought).count() as u32;
        let high_liquidity = pairs
            .iter()
            .filter(|p| p.current_liquidity >= 50000.0)
            .count() as u32;
        let total_liquidity: f64 = pairs.iter().map(|p| p.current_liquidity).sum();

        Ok(DiscoveryStats {
            chain,
            total_new_pairs: total,
            with_smart_money,
            high_liquidity,
            total_liquidity,
        })
    }

    // ==================== Pump.Fun 监控 ====================

    /// 获取 Pump.Fun 代币列表
    pub async fn get_pump_tokens(&self, chain: Chain, limit: u32) -> anyhow::Result<Vec<PumpToken>> {
        let tokens = self.gmgn.get_pump_tokens(chain, limit).await?;
        info!("Found {} Pump.fun tokens on {}", tokens.len(), chain);
        Ok(tokens)
    }

    /// 按联合曲线进度筛选 Pump.Fun 代币
    pub async fn get_pump_by_progress(
        &self,
        chain: Chain,
        min_progress: f64,
        max_progress: f64,
    ) -> anyhow::Result<Vec<PumpToken>> {
        let tokens = self.gmgn.get_pump_by_progress(chain, min_progress, max_progress).await?;
        info!(
            "Found {} Pump.fun tokens with progress {}-{}% on {}",
            tokens.len(),
            min_progress,
            max_progress,
            chain
        );
        Ok(tokens)
    }

    /// 获取即将毕业的 Pump.Fun 代币 (进度 80-100%)
    pub async fn get_graduating_pump_tokens(&self, chain: Chain) -> anyhow::Result<Vec<PumpToken>> {
        self.get_pump_by_progress(chain, 80.0, 100.0).await
    }

    /// 获取早期 Pump.Fun 代币 (进度 0-30%)
    pub async fn get_early_pump_tokens(&self, chain: Chain) -> anyhow::Result<Vec<PumpToken>> {
        self.get_pump_by_progress(chain, 0.0, 30.0).await
    }

    // ==================== 狙击信号检测 ====================

    /// 获取被狙击的代币
    pub async fn get_sniped_tokens(&self, chain: Chain, limit: u32) -> anyhow::Result<Vec<SnipedToken>> {
        let tokens = self.gmgn.get_sniped_tokens(chain, limit).await?;
        info!("Found {} sniped tokens on {}", tokens.len(), chain);
        Ok(tokens)
    }

    /// 检测新交易对的狙击信号
    pub async fn detect_snipe_signals(&self, pairs: &[NewPair]) -> anyhow::Result<Vec<SnipeSignal>> {
        let mut signals = Vec::new();

        for pair in pairs {
            // 检测早期买家聚集
            if pair.early_buyers >= 5 {
                let strength = self.calculate_early_buyer_strength(pair.early_buyers);
                signals.push(SnipeSignal {
                    token: pair.token.clone(),
                    signal_type: SnipeSignalType::EarlyBuyerCluster,
                    strength,
                    detected_at: chrono::Utc::now(),
                    related_wallets: Vec::new(),
                    description: format!(
                        "{} 个早期买家在代币创建后立即买入",
                        pair.early_buyers
                    ),
                });
            }

            // 检测聪明钱参与
            if pair.smart_money_bought {
                signals.push(SnipeSignal {
                    token: pair.token.clone(),
                    signal_type: SnipeSignalType::SmartMoneyEntry,
                    strength: 75.0,
                    detected_at: chrono::Utc::now(),
                    related_wallets: Vec::new(),
                    description: "聪明钱地址参与早期买入".to_string(),
                });
            }

            // 检测流动性异常
            if pair.current_liquidity > pair.initial_liquidity * 2.0 {
                let change_percent = (pair.current_liquidity / pair.initial_liquidity - 1.0) * 100.0;
                signals.push(SnipeSignal {
                    token: pair.token.clone(),
                    signal_type: SnipeSignalType::LiquidityAnomaly,
                    strength: (change_percent / 10.0).min(100.0),
                    detected_at: chrono::Utc::now(),
                    related_wallets: Vec::new(),
                    description: format!(
                        "流动性增长 {:.1}%，从 ${:.0} 到 ${:.0}",
                        change_percent, pair.initial_liquidity, pair.current_liquidity
                    ),
                });
            }
        }

        // 按强度排序
        signals.sort_by(|a, b| {
            b.strength
                .partial_cmp(&a.strength)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        Ok(signals)
    }

    /// 计算早期买家信号强度
    fn calculate_early_buyer_strength(&self, early_buyers: u32) -> f64 {
        // 5 个买家 = 50 分，每增加 1 个 +5 分，最高 100 分
        (50.0 + (early_buyers.saturating_sub(5) as f64 * 5.0)).min(100.0)
    }

    /// 获取高强度狙击信号
    pub async fn get_strong_snipe_signals(
        &self,
        chain: Chain,
        min_strength: f64,
    ) -> anyhow::Result<Vec<SnipeSignal>> {
        let pairs = self.get_new_pairs(chain, 50).await?;
        let signals = self.detect_snipe_signals(&pairs).await?;

        Ok(signals
            .into_iter()
            .filter(|s| s.strength >= min_strength)
            .collect())
    }

    /// 综合分析新代币机会
    pub async fn analyze_new_token_opportunity(
        &self,
        chain: Chain,
    ) -> anyhow::Result<TokenOpportunityAnalysis> {
        // 获取各类数据
        let new_pairs = self.get_new_pairs(chain, 20).await?;
        let pump_tokens = self.get_pump_tokens(chain, 20).await.unwrap_or_default();
        let sniped_tokens = self.get_sniped_tokens(chain, 20).await.unwrap_or_default();
        let snipe_signals = self.detect_snipe_signals(&new_pairs).await?;

        // 统计
        let total_new_pairs = new_pairs.len() as u32;
        let smart_money_picks = new_pairs.iter().filter(|p| p.smart_money_bought).count() as u32;
        let graduating_pumps = pump_tokens
            .iter()
            .filter(|p| p.bonding_curve_progress >= 80.0)
            .count() as u32;
        let strong_signals = snipe_signals.iter().filter(|s| s.strength >= 70.0).count() as u32;

        Ok(TokenOpportunityAnalysis {
            chain,
            total_new_pairs,
            smart_money_picks,
            graduating_pumps,
            strong_snipe_signals: strong_signals,
            top_opportunities: new_pairs.into_iter().take(5).collect(),
            top_pump_tokens: pump_tokens.into_iter().take(5).collect(),
            top_snipe_signals: snipe_signals.into_iter().take(5).collect(),
        })
    }
}

/// 新交易对筛选条件
#[derive(Debug, Clone, Default)]
pub struct NewPairFilter {
    pub min_liquidity: Option<f64>,
    pub max_liquidity: Option<f64>,
    pub max_rug_risk: Option<f64>,
    pub smart_money_only: bool,
    pub dexes: Option<Vec<String>>,
    pub limit: Option<u32>,
}

/// 发现统计
#[derive(Debug, serde::Serialize)]
pub struct DiscoveryStats {
    pub chain: Chain,
    pub total_new_pairs: u32,
    pub with_smart_money: u32,
    pub high_liquidity: u32,
    pub total_liquidity: f64,
}

/// 代币机会分析
#[derive(Debug, serde::Serialize)]
pub struct TokenOpportunityAnalysis {
    pub chain: Chain,
    pub total_new_pairs: u32,
    pub smart_money_picks: u32,
    pub graduating_pumps: u32,
    pub strong_snipe_signals: u32,
    pub top_opportunities: Vec<NewPair>,
    pub top_pump_tokens: Vec<PumpToken>,
    pub top_snipe_signals: Vec<SnipeSignal>,
}
