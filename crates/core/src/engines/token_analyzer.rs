//! 代币分析器

use crate::algorithms::{TokenRiskAlgorithm, TokenRiskAnalysis};
use crate::services::{ContractAnalyzer, DataAggregator, GrokService, HoneypotDetector};
use common::{AiAnalysisResponse, Chain, RiskLevel, Token, TokenFilter};
use db::Repository;
use std::sync::Arc;
use tracing::{info, warn};

/// 代币分析器
pub struct TokenAnalyzer {
    data_aggregator: Arc<DataAggregator>,
    grok: Option<Arc<GrokService>>,
    repo: Arc<Repository>,
    risk_algo: TokenRiskAlgorithm,
    honeypot_detector: Option<Arc<HoneypotDetector>>,
    contract_analyzer: Option<Arc<ContractAnalyzer>>,
}

impl TokenAnalyzer {
    pub fn new(
        data_aggregator: Arc<DataAggregator>,
        grok: Option<Arc<GrokService>>,
        repo: Arc<Repository>,
    ) -> Self {
        Self {
            data_aggregator,
            grok,
            repo,
            risk_algo: TokenRiskAlgorithm::new(),
            honeypot_detector: None,
            contract_analyzer: None,
        }
    }

    /// Set honeypot detector
    pub fn with_honeypot_detector(mut self, detector: Arc<HoneypotDetector>) -> Self {
        self.honeypot_detector = Some(detector);
        self
    }

    /// Set contract analyzer
    pub fn with_contract_analyzer(mut self, analyzer: Arc<ContractAnalyzer>) -> Self {
        self.contract_analyzer = Some(analyzer);
        self
    }

    /// 分析代币
    pub async fn analyze_token(
        &self,
        address: &str,
        chain: Chain,
    ) -> anyhow::Result<TokenAnalysisResult> {
        // 获取代币基本信息 (使用 DataAggregator 自动降级)
        let (mut token, source) = self.data_aggregator.get_token_info(address, chain).await?;

        info!(
            "Token info fetched from {:?} for {} on {}",
            source, address, chain
        );

        // 获取风险分析数据
        let risk_analysis = self.fetch_risk_analysis(address, chain).await;

        // 计算风险评分
        self.risk_algo.assess_token(&mut token, &risk_analysis);

        // 蜜罐检测 (如果可用)
        let honeypot_result = if let Some(ref detector) = self.honeypot_detector {
            match detector.detect(address, chain).await {
                Ok(result) => {
                    // 如果是蜜罐，增加风险分数
                    if result.is_honeypot {
                        token.risk_score = (token.risk_score + 50.0).min(100.0);
                        token.risk_level = RiskLevel::from_score(token.risk_score);
                    }
                    Some(result)
                }
                Err(e) => {
                    warn!("Honeypot detection failed: {}", e);
                    None
                }
            }
        } else {
            None
        };

        // 合约分析 (如果可用)
        let contract_result = if let Some(ref analyzer) = self.contract_analyzer {
            match analyzer.analyze(address, chain).await {
                Ok(result) => {
                    // 根据合约风险调整代币风险
                    if !result.is_renounced {
                        token.risk_score = (token.risk_score + 10.0).min(100.0);
                    }
                    if result.has_mint {
                        token.risk_score = (token.risk_score + 15.0).min(100.0);
                    }
                    token.risk_level = RiskLevel::from_score(token.risk_score);
                    Some(result)
                }
                Err(e) => {
                    warn!("Contract analysis failed: {}", e);
                    None
                }
            }
        } else {
            None
        };

        // 保存到数据库
        self.repo.save_token(&token).await?;

        // AI 分析 (如果可用)
        let ai_analysis = if let Some(ref grok) = self.grok {
            match grok.analyze_token(&token, None).await {
                Ok(analysis) => Some(analysis),
                Err(e) => {
                    warn!("AI analysis failed: {}", e);
                    None
                }
            }
        } else {
            None
        };

        info!(
            "Analyzed token {} on {}: risk={:.1}, level={:?}",
            token.symbol, chain, token.risk_score, token.risk_level
        );

        Ok(TokenAnalysisResult {
            token,
            ai_analysis,
            honeypot_result,
            contract_result,
        })
    }

    /// 获取代币列表
    pub async fn get_tokens(&self, filter: TokenFilter) -> anyhow::Result<Vec<Token>> {
        let tokens = self.repo.get_tokens(filter).await?;
        Ok(tokens)
    }

    /// 获取代币详情
    pub async fn get_token(&self, address: &str, chain: Chain) -> anyhow::Result<Option<Token>> {
        // 先从数据库获取
        if let Ok(Some(token)) = self.repo.get_token(address, chain).await {
            return Ok(Some(token));
        }

        // 从 DataAggregator 获取
        match self.data_aggregator.get_token_info(address, chain).await {
            Ok((token, _)) => {
                self.repo.save_token(&token).await?;
                Ok(Some(token))
            }
            Err(_) => Ok(None),
        }
    }

    /// 批量分析代币
    pub async fn analyze_tokens(
        &self,
        addresses: Vec<(String, Chain)>,
    ) -> Vec<anyhow::Result<TokenAnalysisResult>> {
        let mut results = Vec::new();

        for (address, chain) in addresses {
            let result = self.analyze_token(&address, chain).await;
            results.push(result);
        }

        results
    }

    /// 获取风险分析数据
    async fn fetch_risk_analysis(&self, address: &str, chain: Chain) -> TokenRiskAnalysis {
        // 尝试从合约分析获取数据
        if let Some(ref analyzer) = self.contract_analyzer {
            if let Ok(result) = analyzer.analyze(address, chain).await {
                return TokenRiskAnalysis {
                    liquidity_usd: 100_000.0, // 默认值，实际应从链上获取
                    top10_holder_percent: 40.0,
                    top1_holder_percent: 10.0,
                    is_verified: result.is_verified,
                    has_mint_function: result.has_mint,
                    has_blacklist: result.has_blacklist,
                    has_trading_cooldown: result.has_cooldown,
                    has_max_tx_limit: false,
                    is_proxy: result.is_proxy,
                    is_renounced: result.is_renounced,
                    buy_sell_ratio: 1.2,
                    large_tx_percent: 15.0,
                    bot_tx_percent: 10.0,
                    token_age_hours: result.age_hours.unwrap_or(168.0),
                };
            }
        }

        // 返回默认值
        TokenRiskAnalysis {
            liquidity_usd: 100_000.0,
            top10_holder_percent: 40.0,
            top1_holder_percent: 10.0,
            is_verified: true,
            has_mint_function: false,
            has_blacklist: false,
            has_trading_cooldown: false,
            has_max_tx_limit: false,
            is_proxy: false,
            is_renounced: true,
            buy_sell_ratio: 1.2,
            large_tx_percent: 15.0,
            bot_tx_percent: 10.0,
            token_age_hours: 168.0,
        }
    }

    /// 快速风险检查
    pub async fn quick_risk_check(
        &self,
        address: &str,
        chain: Chain,
    ) -> anyhow::Result<QuickRiskResult> {
        let (token, _) = self.data_aggregator.get_token_info(address, chain).await?;
        let risk_analysis = self.fetch_risk_analysis(address, chain).await;

        let (risk_score, risk_factors) =
            self.risk_algo.calculate_risk_score(&token, &risk_analysis);
        let risk_level = RiskLevel::from_score(risk_score);

        // 添加蜜罐检测结果
        let is_honeypot = if let Some(ref detector) = self.honeypot_detector {
            detector
                .detect(address, chain)
                .await
                .map(|r| r.is_honeypot)
                .unwrap_or(false)
        } else {
            false
        };

        Ok(QuickRiskResult {
            address: address.to_string(),
            chain,
            symbol: token.symbol,
            risk_score,
            risk_level,
            is_honeypot,
            warnings: risk_factors.iter().map(|f| f.name.clone()).collect(),
        })
    }

    /// AI 深度分析
    pub async fn ai_deep_analysis(
        &self,
        address: &str,
        chain: Chain,
        context: Option<&str>,
    ) -> anyhow::Result<AiAnalysisResponse> {
        let grok = self
            .grok
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("Grok AI service not configured"))?;

        let (token, _) = self.data_aggregator.get_token_info(address, chain).await?;
        let analysis = grok.analyze_token(&token, context).await?;

        Ok(analysis)
    }
}

/// 代币分析结果
#[derive(Debug)]
pub struct TokenAnalysisResult {
    pub token: Token,
    pub ai_analysis: Option<AiAnalysisResponse>,
    pub honeypot_result: Option<crate::services::HoneypotResult>,
    pub contract_result: Option<crate::services::ContractRiskResult>,
}

/// 快速风险检查结果
#[derive(Debug, serde::Serialize)]
pub struct QuickRiskResult {
    pub address: String,
    pub chain: Chain,
    pub symbol: String,
    pub risk_score: f64,
    pub risk_level: RiskLevel,
    pub is_honeypot: bool,
    pub warnings: Vec<String>,
}
