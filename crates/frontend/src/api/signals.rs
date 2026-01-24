//! 信号 API

use common::types::{Chain, Signal};
use serde::{Deserialize, Serialize};

use super::client::{ApiClient, ApiError};
use super::tokens::AiAnalysisResponse;

/// 信号列表查询参数
#[derive(Debug, Clone, Serialize, Default)]
pub struct SignalListParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_amount_usd: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unread_only: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u32>,
}

/// AI 分析请求
#[derive(Debug, Clone, Serialize)]
pub struct AiAnalyzeRequest {
    pub token_address: String,
    pub chain: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context: Option<String>,
}

/// 未读信号数量响应
#[derive(Debug, Clone, Deserialize)]
pub struct UnreadCountResponse {
    pub unread_count: u32,
}

/// 信号 API
pub struct SignalApi;

impl SignalApi {
    /// 获取信号列表
    pub async fn list(params: SignalListParams) -> Result<Vec<Signal>, ApiError> {
        ApiClient::get_with_params("/ai/signals", &params).await
    }

    /// 获取未读信号数量
    pub async fn unread_count() -> Result<UnreadCountResponse, ApiError> {
        ApiClient::get("/ai/signals/unread").await
    }

    /// 标记信号为已读
    pub async fn mark_read(signal_id: &str) -> Result<(), ApiError> {
        #[derive(Deserialize)]
        struct Response {
            success: bool,
        }

        let _: Response = ApiClient::post(&format!("/ai/signals/{}/read", signal_id), &()).await?;
        Ok(())
    }

    /// AI 分析代币
    pub async fn ai_analyze(
        token_address: &str,
        chain: Chain,
        context: Option<String>,
    ) -> Result<AiAnalysisResponse, ApiError> {
        let request = AiAnalyzeRequest {
            token_address: token_address.to_string(),
            chain: chain.to_string(),
            context,
        };

        ApiClient::post("/ai/analyze", &request).await
    }
}
