//! 趋势相关 API 路由

use crate::error::ApiResult;
use crate::AppState;
use actix_web::{get, web, HttpResponse};
use common::Chain;
use serde::{Deserialize, Serialize};

/// 获取趋势代币
#[get("/api/trending/tokens")]
pub async fn get_trending_tokens(
    state: web::Data<AppState>,
    query: web::Query<TrendingQuery>,
) -> ApiResult<HttpResponse> {
    let chain = query
        .chain
        .as_ref()
        .and_then(|c| Chain::from_str(c))
        .unwrap_or(Chain::Solana);
    let limit = query.limit.unwrap_or(20);

    let tokens = state
        .trending_analyzer
        .get_trending_tokens(chain, limit)
        .await?;

    Ok(HttpResponse::Ok().json(TrendingResponse {
        success: true,
        data: tokens,
    }))
}

/// 获取所有链的趋势代币
#[get("/api/trending/all")]
pub async fn get_all_trending(
    state: web::Data<AppState>,
    query: web::Query<LimitQuery>,
) -> ApiResult<HttpResponse> {
    let limit = query.limit.unwrap_or(10);
    let all = state.trending_analyzer.get_all_trending(limit).await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "success": true,
        "data": all
    })))
}

/// 获取热门代币 (跨链)
#[get("/api/trending/hot")]
pub async fn get_hot_tokens(
    state: web::Data<AppState>,
    query: web::Query<LimitQuery>,
) -> ApiResult<HttpResponse> {
    let limit = query.limit.unwrap_or(20);
    let tokens = state.trending_analyzer.get_hot_tokens(limit).await?;

    Ok(HttpResponse::Ok().json(TrendingResponse {
        success: true,
        data: tokens,
    }))
}

/// 获取聪明钱流入代币
#[get("/api/trending/smart-money")]
pub async fn get_smart_money_inflow(
    state: web::Data<AppState>,
    query: web::Query<TrendingQuery>,
) -> ApiResult<HttpResponse> {
    let chain = query
        .chain
        .as_ref()
        .and_then(|c| Chain::from_str(c))
        .unwrap_or(Chain::Solana);
    let limit = query.limit.unwrap_or(20);

    let tokens = state
        .trending_analyzer
        .get_smart_money_inflow(chain, limit)
        .await?;

    Ok(HttpResponse::Ok().json(TrendingResponse {
        success: true,
        data: tokens,
    }))
}

/// 获取高买入压力代币
#[get("/api/trending/buy-pressure")]
pub async fn get_high_buy_pressure(
    state: web::Data<AppState>,
    query: web::Query<TrendingQuery>,
) -> ApiResult<HttpResponse> {
    let chain = query
        .chain
        .as_ref()
        .and_then(|c| Chain::from_str(c))
        .unwrap_or(Chain::Solana);
    let limit = query.limit.unwrap_or(20);

    let tokens = state
        .trending_analyzer
        .get_high_buy_pressure(chain, limit)
        .await?;

    Ok(HttpResponse::Ok().json(TrendingResponse {
        success: true,
        data: tokens,
    }))
}

/// 获取趋势统计
#[get("/api/trending/stats")]
pub async fn get_trending_stats(
    state: web::Data<AppState>,
    query: web::Query<ChainQuery>,
) -> ApiResult<HttpResponse> {
    let chain = query
        .chain
        .as_ref()
        .and_then(|c| Chain::from_str(c))
        .unwrap_or(Chain::Solana);

    let stats = state.trending_analyzer.get_trending_stats(chain).await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "success": true,
        "data": stats
    })))
}

// ==================== 请求/响应类型 ====================

#[derive(Debug, Deserialize)]
pub struct TrendingQuery {
    pub chain: Option<String>,
    pub limit: Option<u32>,
}

#[derive(Debug, Deserialize)]
pub struct LimitQuery {
    pub limit: Option<u32>,
}

#[derive(Debug, Deserialize)]
pub struct ChainQuery {
    pub chain: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct TrendingResponse {
    pub success: bool,
    pub data: Vec<common::TrendingToken>,
}
