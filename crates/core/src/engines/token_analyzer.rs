//! 代币分析器

use crate::algorithms::{TokenRiskAlgorithm, TokenRiskAnalysis};
use crate::services::{GmgnService, GrokService};
use common::{AiAnalysisResponse, Chain, RiskLevel, Token, TokenFilter};
use db::Repository;
use std::sync::Arc;
use tracing::{debug, info, warn};

/// 代币分析器
pub struct TokenAnalyzer {
    gmgn: Arc<GmgnService>,
    grok: Option<Arc<GrokService>>,
    repo: Arc<Repository>,
    risk_algo: TokenRiskAlgorithm,
}

impl TokenAnalyzer {
    pub fn new(
        gmgn: Arc<GmgnService>,
        grok: Option<Arc<GrokService>>,
        repo: Arc<Repository>,
    ) -> Self {
        Self {
            gmgn,
            grok,
            repo,
            risk_algo: TokenRiskAlgorithm::new(),
        }
    }

    /// 分析代币
    pub async fn analyze_token(
        &self,
        address: &str,
        chain: Chain,
    ) -> anyhow::Result<TokenAnalysisResult> {
        // 获取代币基本信息
        let mut token = self.gmgn.get_token_info(address, chain).await?;

        // 获取风险分析数据 (这里使用模拟数据，实际应从链上获取)
        let risk_analysis = self.fetch_risk_analysis(address, chain).await;

        // 计算风险评分
        self.risk_algo.assess_token(&mut token, &risk_analysis);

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

        // 从 API 获取
        match self.gmgn.get_token_info(address, chain).await {
            Ok(token) => {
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
    async fn fetch_risk_analysis(&self, _address: &str, _chain: Chain) -> TokenRiskAnalysis {
        // TODO: 实际应从链上获取这些数据
        // 这里返回默认值，实际实现需要调用链上数据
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
    pub async fn quick_risk_check(&self, address: &str, chain: Chain) -> anyhow::Result<QuickRiskResult> {
        let token = self.gmgn.get_token_info(address, chain).await?;
        let risk_analysis = self.fetch_risk_analysis(address, chain).await;

        let (risk_score, risk_factors) = self.risk_algo.calculate_risk_score(&token, &risk_analysis);
        let risk_level = RiskLevel::from_score(risk_score);

        Ok(QuickRiskResult {
            address: address.to_string(),
            chain,
            symbol: token.symbol,
            risk_score,
            risk_level,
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
        let grok = self.grok.as_ref().ok_or_else(|| {
            anyhow::anyhow!("Grok AI service not configured")
        })?;

        let token = self.gmgn.get_token_info(address, chain).await?;
        let analysis = grok.analyze_token(&token, context).await?;

        Ok(analysis)
    }
}

/// 代币分析结果
#[derive(Debug)]
pub struct TokenAnalysisResult {
    pub token: Token,
    pub ai_analysis: Option<AiAnalysisResponse>,
}

/// 快速风险检查结果
#[derive(Debug, serde::Serialize)]
pub struct QuickRiskResult {
    pub address: String,
    pub chain: Chain,
    pub symbol: String,
    pub risk_score: f64,
    pub risk_level: RiskLevel,
    pub warnings: Vec<String>,
}
