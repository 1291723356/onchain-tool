//! 监控相关 API 路由

use crate::error::{ApiError, ApiResult};
use crate::AppState;
use actix_web::{delete, get, post, web, HttpResponse};
use common::Chain;
use db::{WatchlistItem, WatchlistItemType};
use serde::{Deserialize, Serialize};

/// 获取监控列表
#[get("/api/monitor/watchlist")]
pub async fn get_watchlist(
    state: web::Data<AppState>,
    query: web::Query<ChainQuery>,
) -> ApiResult<HttpResponse> {
    let chain = query.chain.as_ref().and_then(|c| Chain::from_str(c));
    let items = state.repo.get_watchlist(chain).await?;

    Ok(HttpResponse::Ok().json(WatchlistResponse {
        success: true,
        data: items,
    }))
}

/// 添加到监控列表
#[post("/api/monitor/watchlist")]
pub async fn add_to_watchlist(
    state: web::Data<AppState>,
    body: web::Json<AddWatchlistRequest>,
) -> ApiResult<HttpResponse> {
    let chain = Chain::from_str(&body.chain).unwrap_or(Chain::Solana);
    let item_type = match body.item_type.as_str() {
        "token" => WatchlistItemType::Token,
        _ => WatchlistItemType::Address,
    };

    let item = WatchlistItem {
        id: uuid::Uuid::new_v4(),
        item_type,
        item_address: body.address.clone(),
        chain,
        label: body.label.clone(),
        notify_on_trade: body.notify_on_trade.unwrap_or(true),
        notify_on_large_tx: body.notify_on_large_tx.unwrap_or(true),
        min_amount_usd: body.min_amount_usd.unwrap_or(0.0),
        created_at: chrono::Utc::now(),
    };

    state.repo.add_to_watchlist(&item).await?;

    // 更新监控引擎
    match item_type {
        WatchlistItemType::Address => {
            // 注意：这里需要可变引用，实际实现可能需要使用 RwLock
        }
        WatchlistItemType::Token => {}
    }

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "success": true,
        "data": item
    })))
}

/// 从监控列表移除
#[delete("/api/monitor/watchlist/{id}")]
pub async fn remove_from_watchlist(
    state: web::Data<AppState>,
    path: web::Path<String>,
) -> ApiResult<HttpResponse> {
    let id = path.into_inner();
    let uuid = uuid::Uuid::parse_str(&id)
        .map_err(|_| ApiError::BadRequest("Invalid ID".to_string()))?;

    let success = state.repo.remove_from_watchlist(&uuid).await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "success": success
    })))
}

/// 获取监控统计
#[get("/api/monitor/stats")]
pub async fn get_monitor_stats(state: web::Data<AppState>) -> ApiResult<HttpResponse> {
    let addresses = state.monitor.get_watched_addresses();
    let tokens = state.monitor.get_watched_tokens();
    let unread = state.monitor.get_unread_count().await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "success": true,
        "data": {
            "watched_addresses": addresses.len(),
            "watched_tokens": tokens.len(),
            "unread_signals": unread
        }
    })))
}

// ==================== 请求/响应类型 ====================

#[derive(Debug, Deserialize)]
pub struct ChainQuery {
    pub chain: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct AddWatchlistRequest {
    pub address: String,
    pub chain: String,
    pub item_type: String,
    pub label: Option<String>,
    pub notify_on_trade: Option<bool>,
    pub notify_on_large_tx: Option<bool>,
    pub min_amount_usd: Option<f64>,
}

#[derive(Debug, Serialize)]
pub struct WatchlistResponse {
    pub success: bool,
    pub data: Vec<WatchlistItem>,
}
