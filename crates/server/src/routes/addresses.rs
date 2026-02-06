//! 地址相关 API 路由

use crate::error::ApiResult;
use crate::AppState;
use actix_web::{get, post, web, HttpResponse};
use common::{AddressFilter, Chain};
use serde::{Deserialize, Serialize};

/// 获取地址列表
#[get("/api/addresses")]
pub async fn get_addresses(
    state: web::Data<AppState>,
    query: web::Query<AddressQuery>,
) -> ApiResult<HttpResponse> {
    let filter = AddressFilter {
        chain: query.chain.as_ref().and_then(|c| Chain::from_str(c)),
        min_score: query.min_score,
        max_score: query.max_score,
        min_win_rate: query.min_win_rate,
        min_pnl: query.min_pnl,
        limit: query.limit,
        offset: query.offset,
        ..Default::default()
    };

    let addresses = state.address_screener.screen_addresses(filter).await?;
    let total = addresses.len() as u32;

    Ok(HttpResponse::Ok().json(AddressListResponse {
        success: true,
        data: addresses,
        total,
    }))
}

/// 获取顶级地址
#[get("/api/addresses/top")]
pub async fn get_top_addresses(
    state: web::Data<AppState>,
    query: web::Query<TopAddressQuery>,
) -> ApiResult<HttpResponse> {
    let chain = query.chain.as_ref().and_then(|c| Chain::from_str(c));
    let limit = query.limit.unwrap_or(20);

    let addresses = state
        .address_screener
        .get_top_addresses(chain, limit)
        .await?;
    let total = addresses.len() as u32;

    Ok(HttpResponse::Ok().json(AddressListResponse {
        success: true,
        data: addresses,
        total,
    }))
}

/// 获取单个地址详情
#[get("/api/addresses/{address}")]
pub async fn get_address(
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

    let wallet = state
        .address_screener
        .analyze_address(&address, chain)
        .await?;

    Ok(HttpResponse::Ok().json(AddressResponse {
        success: true,
        data: wallet,
    }))
}

/// 获取地址等级分布
#[get("/api/addresses/distribution")]
pub async fn get_grade_distribution(
    state: web::Data<AppState>,
    query: web::Query<ChainQuery>,
) -> ApiResult<HttpResponse> {
    let chain = query.chain.as_ref().and_then(|c| Chain::from_str(c));
    let distribution = state.address_screener.get_grade_distribution(chain).await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "success": true,
        "data": distribution
    })))
}

/// 获取地址统计
#[get("/api/addresses/stats")]
pub async fn get_address_stats(
    state: web::Data<AppState>,
    query: web::Query<ChainQuery>,
) -> ApiResult<HttpResponse> {
    let chain = query.chain.as_ref().and_then(|c| Chain::from_str(c));

    // 获取总数
    let total = state.repo.count_addresses().await.unwrap_or(0) as u32;

    // 获取等级分布
    let distribution = state.address_screener.get_grade_distribution(chain).await?;

    // 计算聪明钱数量 (A级及以上)
    let smart_money_count = distribution.s + distribution.a;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "success": true,
        "data": {
            "total": total,
            "smart_money_count": smart_money_count,
            "distribution": distribution
        }
    })))
}

/// 导入地址
#[post("/api/addresses/import")]
pub async fn import_addresses(
    state: web::Data<AppState>,
    body: web::Json<ImportAddressesRequest>,
) -> ApiResult<HttpResponse> {
    let chain = Chain::from_str(&body.chain).unwrap_or(Chain::Solana);
    let result = state
        .address_screener
        .import_addresses(body.addresses.clone(), chain)
        .await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "success": true,
        "data": {
            "imported": result.success,
            "failed": result.failed,
            "high_quality": result.high_quality
        }
    })))
}

// ==================== 请求/响应类型 ====================

#[derive(Debug, Deserialize)]
pub struct AddressQuery {
    pub chain: Option<String>,
    pub min_score: Option<f64>,
    pub max_score: Option<f64>,
    pub min_win_rate: Option<f64>,
    pub min_pnl: Option<f64>,
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

#[derive(Debug, Deserialize)]
pub struct TopAddressQuery {
    pub chain: Option<String>,
    pub limit: Option<u32>,
}

#[derive(Debug, Deserialize)]
pub struct ChainQuery {
    pub chain: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ImportAddressesRequest {
    pub addresses: Vec<String>,
    pub chain: String,
}

#[derive(Debug, Serialize)]
pub struct AddressListResponse {
    pub success: bool,
    pub data: Vec<common::WalletAddress>,
    pub total: u32,
}

#[derive(Debug, Serialize)]
pub struct AddressResponse {
    pub success: bool,
    pub data: common::WalletAddress,
}
