//! 代币相关 API 路由

use crate::error::{ApiError, ApiResult};
use crate::AppState;
use actix_web::{get, post, web, HttpResponse};
use common::{Chain, TokenFilter};
use serde::{Deserialize, Serialize};

/// 获取代币列表
#[get("/api/tokens")]
pub async fn get_tokens(
    state: web::Data<AppState>,
    query: web::Query<TokenQuery>,
) -> ApiResult<HttpResponse> {
    let filter = TokenFilter {
        chain: query.chain.as_ref().and_then(|c| Chain::from_str(c)),
        min_market_cap: query.min_market_cap,
        max_market_cap: query.max_market_cap,
        min_volume_24h: query.min_volume_24h,
        max_risk_score: query.max_risk_score,
        min_holders: query.min_holders,
        limit: query.limit,
        offset: query.offset,
    };

    let tokens = state.token_analyzer.get_tokens(filter).await?;

    Ok(HttpResponse::Ok().json(TokenListResponse {
        success: true,
        data: tokens,
    }))
}

/// 获取代币详情
#[get("/api/tokens/{address}")]
pub async fn get_token(
    state: web::Data<AppState>,
    path: web::Path<String>,
    query: web::Query<ChainQuery>,
) -> ApiResult<HttpResponse> {
    let address = path.into_inner();
    let chain = query
        .chain
        .as_ref()
        .and_then(|c| Chain::from_str(c))
        .unwrap_or(Chain::Solana);

    let token = state
        .token_analyzer
        .get_token(&address, chain)
        .await?
        .ok_or_else(|| ApiError::NotFound("Token not found".to_string()))?;

    Ok(HttpResponse::Ok().json(TokenResponse {
        success: true,
        data: token,
    }))
}

/// 分析代币
#[get("/api/tokens/{address}/analyze")]
pub async fn analyze_token(
    state: web::Data<AppState>,
    path: web::Path<String>,
    query: web::Query<ChainQuery>,
) -> ApiResult<HttpResponse> {
    let address = path.into_inner();
    let chain = query
        .chain
        .as_ref()
        .and_then(|c| Chain::from_str(c))
        .unwrap_or(Chain::Solana);

    let result = state.token_analyzer.analyze_token(&address, chain).await?;

    Ok(HttpResponse::Ok().json(TokenAnalysisResponse {
        success: true,
        token: result.token,
        ai_analysis: result.ai_analysis,
    }))
}

/// 快速风险检查
#[get("/api/tokens/{address}/risk")]
pub async fn quick_risk_check(
    state: web::Data<AppState>,
    path: web::Path<String>,
    query: web::Query<ChainQuery>,
) -> ApiResult<HttpResponse> {
    let address = path.into_inner();
    let chain = query
        .chain
        .as_ref()
        .and_then(|c| Chain::from_str(c))
        .unwrap_or(Chain::Solana);

    let result = state.token_analyzer.quick_risk_check(&address, chain).await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "success": true,
        "data": result
    })))
}

/// 批量分析代币
#[post("/api/tokens/analyze")]
pub async fn batch_analyze_tokens(
    state: web::Data<AppState>,
    body: web::Json<BatchAnalyzeRequest>,
) -> ApiResult<HttpResponse> {
    let chain = Chain::from_str(&body.chain).unwrap_or(Chain::Solana);
    let addresses: Vec<(String, Chain)> = body
        .addresses
        .iter()
        .map(|a| (a.clone(), chain))
        .collect();

    let results = state.token_analyzer.analyze_tokens(addresses).await;

    let mut success_count = 0;
    let mut tokens = Vec::new();

    for result in results {
        if let Ok(r) = result {
            success_count += 1;
            tokens.push(r.token);
        }
    }

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "success": true,
        "data": {
            "analyzed": success_count,
            "tokens": tokens
        }
    })))
}

// ==================== 请求/响应类型 ====================

#[derive(Debug, Deserialize)]
pub struct TokenQuery {
    pub chain: Option<String>,
    pub min_market_cap: Option<f64>,
    pub max_market_cap: Option<f64>,
    pub min_volume_24h: Option<f64>,
    pub max_risk_score: Option<f64>,
    pub min_holders: Option<u64>,
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

#[derive(Debug, Deserialize)]
pub struct ChainQuery {
    pub chain: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct BatchAnalyzeRequest {
    pub addresses: Vec<String>,
    pub chain: String,
}

#[derive(Debug, Serialize)]
pub struct TokenListResponse {
    pub success: bool,
    pub data: Vec<common::Token>,
}

#[derive(Debug, Serialize)]
pub struct TokenResponse {
    pub success: bool,
    pub data: common::Token,
}

#[derive(Debug, Serialize)]
pub struct TokenAnalysisResponse {
    pub success: bool,
    pub token: common::Token,
    pub ai_analysis: Option<common::AiAnalysisResponse>,
}
