//! 新代币发现 API 路由

use crate::error::ApiResult;
use crate::AppState;
use actix_web::{get, web, HttpResponse};
use common::Chain;
use core::NewPairFilter;
use serde::{Deserialize, Serialize};

/// 获取新交易对
#[get("/api/discovery/new-pairs")]
pub async fn get_new_pairs(
    state: web::Data<AppState>,
    query: web::Query<NewPairsQuery>,
) -> ApiResult<HttpResponse> {
    let chain = query
        .chain
        .as_ref()
        .and_then(|c| Chain::from_str(c))
        .unwrap_or(Chain::Solana);
    let limit = query.limit.unwrap_or(20);

    let pairs = state.discovery_engine.get_new_pairs(chain, limit).await?;

    Ok(HttpResponse::Ok().json(NewPairsResponse {
        success: true,
        data: pairs,
    }))
}

/// 获取筛选后的新交易对
#[get("/api/discovery/filtered")]
pub async fn get_filtered_pairs(
    state: web::Data<AppState>,
    query: web::Query<FilteredPairsQuery>,
) -> ApiResult<HttpResponse> {
    let chain = query
        .chain
        .as_ref()
        .and_then(|c| Chain::from_str(c))
        .unwrap_or(Chain::Solana);

    let filter = NewPairFilter {
        min_liquidity: query.min_liquidity,
        max_liquidity: query.max_liquidity,
        max_rug_risk: query.max_rug_risk,
        smart_money_only: query.smart_money_only.unwrap_or(false),
        dexes: query.dex.as_ref().map(|d| vec![d.clone()]),
        limit: query.limit,
    };

    let pairs = state
        .discovery_engine
        .get_filtered_pairs(chain, filter)
        .await?;

    Ok(HttpResponse::Ok().json(NewPairsResponse {
        success: true,
        data: pairs,
    }))
}

/// 获取聪明钱关注的新币
#[get("/api/discovery/smart-money-picks")]
pub async fn get_smart_money_picks(
    state: web::Data<AppState>,
    query: web::Query<NewPairsQuery>,
) -> ApiResult<HttpResponse> {
    let chain = query
        .chain
        .as_ref()
        .and_then(|c| Chain::from_str(c))
        .unwrap_or(Chain::Solana);
    let limit = query.limit.unwrap_or(20);

    let pairs = state
        .discovery_engine
        .get_smart_money_picks(chain, limit)
        .await?;

    Ok(HttpResponse::Ok().json(NewPairsResponse {
        success: true,
        data: pairs,
    }))
}

/// 获取低风险新币
#[get("/api/discovery/safe")]
pub async fn get_safe_new_pairs(
    state: web::Data<AppState>,
    query: web::Query<NewPairsQuery>,
) -> ApiResult<HttpResponse> {
    let chain = query
        .chain
        .as_ref()
        .and_then(|c| Chain::from_str(c))
        .unwrap_or(Chain::Solana);
    let limit = query.limit.unwrap_or(20);

    let pairs = state
        .discovery_engine
        .get_safe_new_pairs(chain, limit)
        .await?;

    Ok(HttpResponse::Ok().json(NewPairsResponse {
        success: true,
        data: pairs,
    }))
}

/// 获取发现统计
#[get("/api/discovery/stats")]
pub async fn get_discovery_stats(
    state: web::Data<AppState>,
    query: web::Query<ChainQuery>,
) -> ApiResult<HttpResponse> {
    let chain = query
        .chain
        .as_ref()
        .and_then(|c| Chain::from_str(c))
        .unwrap_or(Chain::Solana);

    let stats = state.discovery_engine.get_discovery_stats(chain).await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "success": true,
        "data": stats
    })))
}

// ==================== 请求/响应类型 ====================

#[derive(Debug, Deserialize)]
pub struct NewPairsQuery {
    pub chain: Option<String>,
    pub limit: Option<u32>,
}

#[derive(Debug, Deserialize)]
pub struct FilteredPairsQuery {
    pub chain: Option<String>,
    pub min_liquidity: Option<f64>,
    pub max_liquidity: Option<f64>,
    pub max_rug_risk: Option<f64>,
    pub smart_money_only: Option<bool>,
    pub dex: Option<String>,
    pub limit: Option<u32>,
}

#[derive(Debug, Deserialize)]
pub struct ChainQuery {
    pub chain: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct NewPairsResponse {
    pub success: bool,
    pub data: Vec<common::NewPair>,
}
