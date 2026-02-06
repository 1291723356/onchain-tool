//! 筹码分布分析 API 路由

use actix_web::{get, post, web, HttpResponse, Responder};
use common::Chain;
use serde::{Deserialize, Serialize};

use crate::AppState;

/// 筹码分布响应
#[derive(Debug, Serialize)]
pub struct ChipsDistributionResponse {
    pub token_address: String,
    pub chain: String,
    pub total_holders: u32,
    pub top1_percent: f64,
    pub top5_percent: f64,
    pub top10_percent: f64,
    pub top20_percent: f64,
    pub top50_percent: f64,
    pub dev_holding_percent: f64,
    pub sniper_holding_percent: f64,
    pub smart_money_holding_percent: f64,
    pub concentration_score: f64,
    pub risk_level: String,
    pub distribution: HoldingDistributionResponse,
    pub whales: Vec<WhaleResponse>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct HoldingDistributionResponse {
    pub tiny_holders: u32,
    pub small_holders: u32,
    pub medium_holders: u32,
    pub large_holders: u32,
    pub whale_holders: u32,
}

#[derive(Debug, Serialize)]
pub struct WhaleResponse {
    pub address: String,
    pub balance: f64,
    pub percent: f64,
    pub is_dev: bool,
    pub is_sniper: bool,
    pub is_smart_money: bool,
    pub tags: Vec<String>,
}

/// 获取筹码分布
#[get("/api/chips/{chain}/{token}")]
pub async fn get_chips_distribution(
    path: web::Path<(String, String)>,
    state: web::Data<AppState>,
) -> impl Responder {
    let (chain_str, token_address) = path.into_inner();

    let chain = match Chain::from_str(&chain_str) {
        Some(c) => c,
        None => {
            return HttpResponse::BadRequest().json(serde_json::json!({
                "error": "Invalid chain",
                "message": format!("Unsupported chain: {}", chain_str)
            }));
        }
    };

    match state
        .repo
        .get_chips_distribution(&token_address, chain)
        .await
    {
        Ok(Some(chips)) => {
            let risk_level = if chips.concentration_score >= 80.0 {
                "critical"
            } else if chips.concentration_score >= 60.0 {
                "high"
            } else if chips.concentration_score >= 40.0 {
                "medium"
            } else {
                "low"
            };

            let mut warnings = Vec::new();
            if chips.top1_percent >= 50.0 {
                warnings.push(format!(
                    "单一地址持仓过高 ({:.1}%)，极高砸盘风险",
                    chips.top1_percent
                ));
            } else if chips.top1_percent >= 30.0 {
                warnings.push(format!(
                    "最大持仓地址占比 {:.1}%，存在砸盘风险",
                    chips.top1_percent
                ));
            }
            if chips.top10_percent >= 80.0 {
                warnings.push(format!(
                    "Top10持仓占比 {:.1}%，筹码高度集中",
                    chips.top10_percent
                ));
            }

            let response = ChipsDistributionResponse {
                token_address: chips.token_address,
                chain: chain_str,
                total_holders: chips.total_holders,
                top1_percent: chips.top1_percent,
                top5_percent: chips.top5_percent,
                top10_percent: chips.top10_percent,
                top20_percent: chips.top20_percent,
                top50_percent: chips.top50_percent,
                dev_holding_percent: chips.dev_holding_percent,
                sniper_holding_percent: chips.sniper_holding_percent,
                smart_money_holding_percent: chips.smart_money_holding_percent,
                concentration_score: chips.concentration_score,
                risk_level: risk_level.to_string(),
                distribution: HoldingDistributionResponse {
                    tiny_holders: 0,
                    small_holders: 0,
                    medium_holders: 0,
                    large_holders: 0,
                    whale_holders: 0,
                },
                whales: vec![],
                warnings,
            };
            HttpResponse::Ok().json(response)
        }
        Ok(None) => HttpResponse::NotFound().json(serde_json::json!({
            "error": "Not found",
            "message": "No chips distribution data found for this token"
        })),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": "Database error",
            "message": e.to_string()
        })),
    }
}

/// 钱包集群响应
#[derive(Debug, Serialize)]
pub struct WalletClusterResponse {
    pub cluster_id: String,
    pub wallets: Vec<String>,
    pub cluster_type: String,
    pub total_holding_percent: f64,
    pub confidence: f64,
    pub detected_at: String,
}

/// 获取钱包集群
#[get("/api/chips/{chain}/{token}/clusters")]
pub async fn get_wallet_clusters(
    path: web::Path<(String, String)>,
    state: web::Data<AppState>,
) -> impl Responder {
    let (chain_str, token_address) = path.into_inner();

    let chain = match Chain::from_str(&chain_str) {
        Some(c) => c,
        None => {
            return HttpResponse::BadRequest().json(serde_json::json!({
                "error": "Invalid chain",
                "message": format!("Unsupported chain: {}", chain_str)
            }));
        }
    };

    match state.repo.get_wallet_clusters(&token_address, chain).await {
        Ok(clusters) => {
            let response: Vec<WalletClusterResponse> = clusters
                .into_iter()
                .map(|c| WalletClusterResponse {
                    cluster_id: c.cluster_id,
                    wallets: c.wallet_addresses,
                    cluster_type: c.cluster_type.as_str().to_string(),
                    total_holding_percent: c.total_holding_percent,
                    confidence: c.confidence,
                    detected_at: c.detected_at.to_rfc3339(),
                })
                .collect();

            HttpResponse::Ok().json(serde_json::json!({
                "token_address": token_address,
                "chain": chain_str,
                "clusters": response,
                "total": response.len()
            }))
        }
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": "Database error",
            "message": e.to_string()
        })),
    }
}

/// 巨鲸动向查询参数
#[derive(Debug, Deserialize)]
pub struct WhaleMovesQuery {
    pub limit: Option<u32>,
    pub min_value_usd: Option<f64>,
}

/// 巨鲸动向响应
#[derive(Debug, Serialize)]
pub struct WhaleMoveResponse {
    pub wallet_address: String,
    pub is_buy: bool,
    pub value_usd: f64,
    pub price_usd: f64,
    pub holding_percent_before: f64,
    pub holding_percent_after: f64,
    pub timestamp: String,
    pub tx_hash: Option<String>,
}

/// 获取巨鲸动向
#[get("/api/chips/{chain}/{token}/whale-moves")]
pub async fn get_whale_moves(
    path: web::Path<(String, String)>,
    _query: web::Query<WhaleMovesQuery>,
    _state: web::Data<AppState>,
) -> impl Responder {
    let (chain_str, token_address) = path.into_inner();

    if Chain::from_str(&chain_str).is_none() {
        return HttpResponse::BadRequest().json(serde_json::json!({
            "error": "Invalid chain",
            "message": format!("Unsupported chain: {}", chain_str)
        }));
    }

    HttpResponse::NotImplemented().json(serde_json::json!({
        "error": "Not implemented",
        "message": format!(
            "Whale move tracking is not implemented yet for token {} on {}",
            token_address, chain_str
        )
    }))
}

/// 洗盘检测请求
#[derive(Debug, Deserialize)]
pub struct DetectWashTradingRequest {
    pub chain: String,
    pub token_address: String,
    pub wallet_address: String,
}

/// 洗盘检测响应
#[derive(Debug, Serialize)]
pub struct WashTradingDetectionResponse {
    pub wallet_address: String,
    pub pattern: String,
    pub confidence: f64,
    pub details: String,
    pub sell_count: u32,
    pub rebuy_count: u32,
    pub rebuy_rate: f64,
}

/// 检测洗盘行为
#[post("/api/chips/detect-wash-trading")]
pub async fn detect_wash_trading(
    body: web::Json<DetectWashTradingRequest>,
    _state: web::Data<AppState>,
) -> impl Responder {
    match Chain::from_str(&body.chain) {
        Some(_) => {}
        None => {
            return HttpResponse::BadRequest().json(serde_json::json!({
                "error": "Invalid chain",
                "message": format!("Unsupported chain: {}", body.chain)
            }));
        }
    }

    HttpResponse::NotImplemented().json(serde_json::json!({
        "error": "Not implemented",
        "wallet_address": body.wallet_address,
        "message": "Wash trading detection endpoint is reserved but not implemented yet"
    }))
}

/// 筹码流向响应
#[derive(Debug, Serialize)]
pub struct ChipsFlowResponse {
    pub token_address: String,
    pub chain: String,
    pub total_inflow_usd: f64,
    pub total_outflow_usd: f64,
    pub net_flow_usd: f64,
    pub flow_direction: String,
    pub top_accumulators: Vec<FlowEntryResponse>,
    pub top_distributors: Vec<FlowEntryResponse>,
}

#[derive(Debug, Serialize)]
pub struct FlowEntryResponse {
    pub address: String,
    pub value_usd: f64,
}

/// 获取筹码流向
#[get("/api/chips/{chain}/{token}/flow")]
pub async fn get_chips_flow(
    path: web::Path<(String, String)>,
    _query: web::Query<ChipsFlowQuery>,
    _state: web::Data<AppState>,
) -> impl Responder {
    let (chain_str, token_address) = path.into_inner();

    if Chain::from_str(&chain_str).is_none() {
        return HttpResponse::BadRequest().json(serde_json::json!({
            "error": "Invalid chain",
            "message": format!("Unsupported chain: {}", chain_str)
        }));
    }

    HttpResponse::NotImplemented().json(serde_json::json!({
        "error": "Not implemented",
        "token_address": token_address,
        "chain": chain_str,
        "message": "Chips flow calculation is not implemented yet"
    }))
}

/// 筹码流向查询参数
#[derive(Debug, Deserialize)]
pub struct ChipsFlowQuery {
    pub hours: Option<u32>,
}
