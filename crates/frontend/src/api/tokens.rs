//! 代币 API

use common::types::{Chain, Token};
use serde::{Deserialize, Serialize};

use super::client::{ApiClient, ApiError};

/// 代币列表查询参数
#[derive(Debug, Clone, Serialize, Default)]
pub struct TokenListParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_market_cap: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_market_cap: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_volume_24h: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_risk_score: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_holders: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u32>,
}

/// AI 分析响应
#[derive(Debug, Clone, Deserialize)]
pub struct AiAnalysisResponse {
    pub token_address: String,
    pub chain: Chain,
    pub summary: String,
    pub risk_assessment: String,
    pub opportunity_score: f64,
    pub key_points: Vec<String>,
    pub recommendation: String,
}

/// 代币分析响应
#[derive(Debug, Clone, Deserialize)]
pub struct TokenAnalysisResponse {
    pub token: Token,
    pub ai_analysis: Option<AiAnalysisResponse>,
}

/// 代币 API
pub struct TokenApi;

impl TokenApi {
    /// 获取代币列表
    pub async fn list(params: TokenListParams) -> Result<Vec<Token>, ApiError> {
        ApiClient::get_with_params("/tokens", &params).await
    }

    /// 获取单个代币详情
    pub async fn get(address: &str, chain: Chain) -> Result<Token, ApiError> {
        #[derive(Serialize)]
        struct Params {
            chain: String,
        }

        let params = Params {
            chain: chain.to_string(),
        };

        ApiClient::get_with_params(&format!("/tokens/{}", address), &params).await
    }

    /// 分析代币
    pub async fn analyze(address: &str, chain: Chain) -> Result<TokenAnalysisResponse, ApiError> {
        #[derive(Serialize)]
        struct Params {
            chain: String,
        }

        let params = Params {
            chain: chain.to_string(),
        };

        ApiClient::get_with_params(&format!("/tokens/{}/analyze", address), &params).await
    }

    /// 快速风险检查
    pub async fn risk_check(address: &str, chain: Chain) -> Result<Token, ApiError> {
        #[derive(Serialize)]
        struct Params {
            chain: String,
        }

        let params = Params {
            chain: chain.to_string(),
        };

        ApiClient::get_with_params(&format!("/tokens/{}/risk", address), &params).await
    }
}
