//! 多链相关 API 路由

use crate::error::ApiResult;
use crate::AppState;
use actix_web::{get, web, HttpResponse};
use common::Chain;
use serde::Serialize;

/// 获取支持的链列表
#[get("/api/chains")]
pub async fn get_chains() -> ApiResult<HttpResponse> {
    let chains: Vec<ChainInfo> = Chain::all()
        .into_iter()
        .map(|c| ChainInfo {
            id: format!("{:?}", c).to_lowercase(),
            name: c.display_name().to_string(),
            native_token: c.native_token().to_string(),
            explorer_url: c.explorer_url().to_string(),
        })
        .collect();

    Ok(HttpResponse::Ok().json(ChainsResponse {
        success: true,
        data: chains,
    }))
}

/// 获取链统计信息
#[get("/api/chains/stats")]
pub async fn get_chain_stats(state: web::Data<AppState>) -> ApiResult<HttpResponse> {
    let mut stats = Vec::new();

    for chain in Chain::all() {
        // 获取该链的地址数量
        let filter = common::AddressFilter {
            chain: Some(chain),
            ..Default::default()
        };
        let addresses = state.address_screener.screen_addresses(filter).await?;

        // 获取该链的趋势统计
        let trending_stats = state.trending_analyzer.get_trending_stats(chain).await.ok();

        stats.push(ChainStats {
            chain: format!("{:?}", chain).to_lowercase(),
            name: chain.display_name().to_string(),
            tracked_addresses: addresses.len() as u32,
            trending_tokens: trending_stats.as_ref().map(|s| s.total_tokens).unwrap_or(0),
            total_volume_24h: trending_stats
                .as_ref()
                .map(|s| s.total_volume_24h)
                .unwrap_or(0.0),
        });
    }

    Ok(HttpResponse::Ok().json(ChainStatsResponse {
        success: true,
        data: stats,
    }))
}

// ==================== 响应类型 ====================

#[derive(Debug, Serialize)]
pub struct ChainInfo {
    pub id: String,
    pub name: String,
    pub native_token: String,
    pub explorer_url: String,
}

#[derive(Debug, Serialize)]
pub struct ChainsResponse {
    pub success: bool,
    pub data: Vec<ChainInfo>,
}

#[derive(Debug, Serialize)]
pub struct ChainStats {
    pub chain: String,
    pub name: String,
    pub tracked_addresses: u32,
    pub trending_tokens: u32,
    pub total_volume_24h: f64,
}

#[derive(Debug, Serialize)]
pub struct ChainStatsResponse {
    pub success: bool,
    pub data: Vec<ChainStats>,
}
