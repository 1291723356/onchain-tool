//! AI 信号相关 API 路由

use crate::error::{ApiError, ApiResult};
use crate::AppState;
use actix_web::{get, post, web, HttpResponse};
use common::{Chain, SignalFilter};
use serde::{Deserialize, Serialize};

/// 获取信号列表
#[get("/api/ai/signals")]
pub async fn get_signals(
    state: web::Data<AppState>,
    query: web::Query<SignalQuery>,
) -> ApiResult<HttpResponse> {
    let filter = SignalFilter {
        chain: query.chain.as_ref().and_then(|c| Chain::from_str(c)),
        min_amount_usd: query.min_amount_usd,
        unread_only: query.unread_only,
        limit: query.limit,
        offset: query.offset,
        ..Default::default()
    };

    let signals = state
        .monitor
        .get_recent_signals(filter.limit.unwrap_or(50))
        .await?;

    Ok(HttpResponse::Ok().json(SignalListResponse {
        success: true,
        data: signals,
    }))
}

/// AI 分析代币
#[post("/api/ai/analyze")]
pub async fn ai_analyze(
    state: web::Data<AppState>,
    body: web::Json<AiAnalyzeRequest>,
) -> ApiResult<HttpResponse> {
    let chain = Chain::from_str(&body.chain).unwrap_or(Chain::Solana);

    let analysis = state
        .token_analyzer
        .ai_deep_analysis(&body.token_address, chain, body.context.as_deref())
        .await
        .map_err(|e| ApiError::ExternalService(e.to_string()))?;

    Ok(HttpResponse::Ok().json(AiAnalyzeResponse {
        success: true,
        data: analysis,
    }))
}

/// 获取未读信号数量
#[get("/api/ai/signals/unread")]
pub async fn get_unread_count(state: web::Data<AppState>) -> ApiResult<HttpResponse> {
    let count = state.monitor.get_unread_count().await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "success": true,
        "data": {
            "unread_count": count
        }
    })))
}

/// 标记信号为已读
#[post("/api/ai/signals/{id}/read")]
pub async fn mark_signal_read(
    state: web::Data<AppState>,
    path: web::Path<String>,
) -> ApiResult<HttpResponse> {
    let id = path.into_inner();
    let uuid = uuid::Uuid::parse_str(&id)
        .map_err(|_| ApiError::BadRequest("Invalid signal ID".to_string()))?;

    let success = state.repo.mark_signal_read(&uuid).await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "success": success
    })))
}

// ==================== 请求/响应类型 ====================

#[derive(Debug, Deserialize)]
pub struct SignalQuery {
    pub chain: Option<String>,
    pub min_amount_usd: Option<f64>,
    pub unread_only: Option<bool>,
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

#[derive(Debug, Deserialize)]
pub struct AiAnalyzeRequest {
    pub token_address: String,
    pub chain: String,
    pub context: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct SignalListResponse {
    pub success: bool,
    pub data: Vec<common::Signal>,
}

#[derive(Debug, Serialize)]
pub struct AiAnalyzeResponse {
    pub success: bool,
    pub data: common::AiAnalysisResponse,
}
