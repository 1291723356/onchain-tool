//! 流动性分析 API 路由

use actix_web::{get, post, web, HttpResponse, Responder};
use common::Chain;
use core::{LiquidityAnalyzer, PoolData};
use serde::{Deserialize, Serialize};

use crate::AppState;

/// 流动性分析响应
#[derive(Debug, Serialize)]
pub struct LiquidityAnalysisResponse {
    pub pool_address: String,
    pub token_address: String,
    pub chain: String,
    pub dex: String,
    pub total_liquidity_usd: f64,
    pub base_reserve: f64,
    pub quote_reserve: f64,
    pub price_usd: f64,
    pub depth_score: f64,
    pub balance_score: f64,
    pub health_score: f64,
    pub slippage_estimates: SlippageEstimatesResponse,
    pub maker_cost_estimate: Option<MakerCostResponse>,
    pub risk_level: String,
    pub warnings: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct SlippageEstimatesResponse {
    pub amount_1k: f64,
    pub amount_5k: f64,
    pub amount_10k: f64,
}

#[derive(Debug, Serialize)]
pub struct MakerCostResponse {
    pub estimated_cost_price: f64,
    pub estimated_liquidity_usd: f64,
    pub break_even_price: f64,
    pub confidence: f64,
}

/// 获取代币流动性分析
#[get("/api/liquidity/{chain}/{token}")]
pub async fn get_liquidity_analysis(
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

    let pool = match state.repo.get_liquidity_pool(&token_address, chain).await {
        Ok(Some(pool)) => pool,
        Ok(None) => {
            return HttpResponse::NotFound().json(serde_json::json!({
                "error": "Not found",
                "message": "No liquidity pool data found for this token"
            }));
        }
        Err(e) => {
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Database error",
                "message": e.to_string()
            }));
        }
    };

    let analyzer = LiquidityAnalyzer::new();
    let analysis = analyzer.analyze(&PoolData {
        pair_address: pool.pair_address.clone(),
        token_address: pool.token_address.clone(),
        dex: pool.dex.clone(),
        base_reserve: pool.base_reserve,
        quote_reserve: pool.quote_reserve,
        total_liquidity_usd: pool.total_liquidity_usd,
        price_usd: pool.price_usd,
        volume_24h: 0.0,
    });

    HttpResponse::Ok().json(LiquidityAnalysisResponse {
        pool_address: analysis.pool_address,
        token_address: analysis.token_address,
        chain: chain_str,
        dex: analysis.dex,
        total_liquidity_usd: analysis.total_liquidity_usd,
        base_reserve: analysis.base_reserve,
        quote_reserve: analysis.quote_reserve,
        price_usd: analysis.price_usd,
        depth_score: analysis.depth_score,
        balance_score: analysis.balance_score,
        health_score: analysis.health_score,
        slippage_estimates: SlippageEstimatesResponse {
            amount_1k: analysis.slippage_estimates.amount_1k,
            amount_5k: analysis.slippage_estimates.amount_5k,
            amount_10k: analysis.slippage_estimates.amount_10k,
        },
        maker_cost_estimate: analysis.maker_cost_estimate.map(|m| MakerCostResponse {
            estimated_cost_price: m.estimated_cost_price,
            estimated_liquidity_usd: m.estimated_liquidity_usd,
            break_even_price: m.break_even_price,
            confidence: m.confidence,
        }),
        risk_level: analysis.risk_level.as_str().to_string(),
        warnings: analysis.warnings,
    })
}

/// 流动性历史查询参数
#[derive(Debug, Deserialize)]
pub struct LiquidityHistoryQuery {
    pub limit: Option<u32>,
    pub event_type: Option<String>,
}

/// 流动性历史响应
#[derive(Debug, Serialize)]
pub struct LiquidityHistoryResponse {
    pub events: Vec<LiquidityEventResponse>,
    pub total: usize,
}

#[derive(Debug, Serialize)]
pub struct LiquidityEventResponse {
    pub event_type: String,
    pub change_percent: f64,
    pub change_usd: f64,
    pub liquidity_before: f64,
    pub liquidity_after: f64,
    pub tx_hash: Option<String>,
    pub wallet_address: Option<String>,
    pub timestamp: String,
}

/// 获取流动性历史
#[get("/api/liquidity/{chain}/{token}/history")]
pub async fn get_liquidity_history(
    path: web::Path<(String, String)>,
    query: web::Query<LiquidityHistoryQuery>,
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

    let pool = match state.repo.get_liquidity_pool(&token_address, chain).await {
        Ok(Some(pool)) => pool,
        Ok(None) => {
            return HttpResponse::NotFound().json(serde_json::json!({
                "error": "Not found",
                "message": "No liquidity pool found"
            }));
        }
        Err(e) => {
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Database error",
                "message": e.to_string()
            }));
        }
    };

    let limit = query.limit.unwrap_or(100);
    let mut history = match state
        .repo
        .get_liquidity_history(&pool.id, Some(limit))
        .await
    {
        Ok(history) => history,
        Err(e) => {
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Database error",
                "message": e.to_string()
            }));
        }
    };

    if let Some(ref event_type) = query.event_type {
        history.retain(|h| h.event_type.as_str() == event_type);
    }

    let events: Vec<LiquidityEventResponse> = history
        .into_iter()
        .map(|h| {
            let change_usd = h.liquidity_after - h.liquidity_before;
            let change_percent = if h.liquidity_before > 0.0 {
                (change_usd / h.liquidity_before) * 100.0
            } else {
                0.0
            };

            LiquidityEventResponse {
                event_type: h.event_type.as_str().to_string(),
                change_percent,
                change_usd,
                liquidity_before: h.liquidity_before,
                liquidity_after: h.liquidity_after,
                tx_hash: h.tx_hash,
                wallet_address: h.wallet_address,
                timestamp: h.timestamp.to_rfc3339(),
            }
        })
        .collect();

    HttpResponse::Ok().json(LiquidityHistoryResponse {
        total: events.len(),
        events,
    })
}

/// 流动性预警查询参数
#[derive(Debug, Deserialize)]
pub struct LiquidityAlertsQuery {
    pub chain: Option<String>,
    pub min_change_percent: Option<f64>,
    pub limit: Option<u32>,
}

/// 获取流动性预警
#[get("/api/liquidity/alerts")]
pub async fn get_liquidity_alerts(
    query: web::Query<LiquidityAlertsQuery>,
    state: web::Data<AppState>,
) -> impl Responder {
    let chain_filter = query.chain.as_ref().and_then(|c| Chain::from_str(c));
    let min_change = query.min_change_percent.unwrap_or(10.0);
    let limit = query.limit.unwrap_or(50) as usize;

    let pools = match state
        .repo
        .get_liquidity_pools(chain_filter, None, Some(200))
        .await
    {
        Ok(pools) => pools,
        Err(e) => {
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Database error",
                "message": e.to_string()
            }));
        }
    };

    let mut alerts = Vec::new();
    for pool in pools {
        if let Ok(history) = state.repo.get_liquidity_history(&pool.id, Some(20)).await {
            for h in history {
                let change_usd = h.liquidity_after - h.liquidity_before;
                let change_percent = if h.liquidity_before > 0.0 {
                    (change_usd / h.liquidity_before) * 100.0
                } else {
                    0.0
                };

                if change_percent.abs() >= min_change {
                    alerts.push(LiquidityEventResponse {
                        event_type: h.event_type.as_str().to_string(),
                        change_percent,
                        change_usd,
                        liquidity_before: h.liquidity_before,
                        liquidity_after: h.liquidity_after,
                        tx_hash: h.tx_hash,
                        wallet_address: h.wallet_address,
                        timestamp: h.timestamp.to_rfc3339(),
                    });
                }
            }
        }
    }

    alerts.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
    alerts.truncate(limit);

    HttpResponse::Ok().json(serde_json::json!({
        "alerts": alerts,
        "total": alerts.len()
    }))
}

/// 价格影响计算请求
#[derive(Debug, Deserialize)]
pub struct CalculateImpactRequest {
    pub chain: String,
    pub token_address: String,
    pub amount_usd: f64,
}

/// 价格影响响应
#[derive(Debug, Serialize)]
pub struct PriceImpactResponse {
    pub amount_usd: f64,
    pub slippage_percent: f64,
    pub impact_level: String,
    pub effective_price: f64,
    pub price_before: f64,
    pub price_after: f64,
    pub recommendation: String,
}

/// 计算价格影响
#[post("/api/liquidity/calculate-impact")]
pub async fn calculate_price_impact(
    body: web::Json<CalculateImpactRequest>,
    state: web::Data<AppState>,
) -> impl Responder {
    let chain = match Chain::from_str(&body.chain) {
        Some(c) => c,
        None => {
            return HttpResponse::BadRequest().json(serde_json::json!({
                "error": "Invalid chain",
                "message": format!("Unsupported chain: {}", body.chain)
            }));
        }
    };

    let pool = match state
        .repo
        .get_liquidity_pool(&body.token_address, chain)
        .await
    {
        Ok(Some(pool)) => pool,
        Ok(None) => {
            return HttpResponse::NotFound().json(serde_json::json!({
                "error": "Not found",
                "message": "No liquidity pool found for token"
            }));
        }
        Err(e) => {
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Database error",
                "message": e.to_string()
            }));
        }
    };

    let analyzer = LiquidityAnalyzer::new();
    let pool_data = PoolData {
        pair_address: pool.pair_address,
        token_address: pool.token_address,
        dex: pool.dex,
        base_reserve: pool.base_reserve,
        quote_reserve: pool.quote_reserve,
        total_liquidity_usd: pool.total_liquidity_usd,
        price_usd: pool.price_usd,
        volume_24h: 0.0,
    };

    let slippage = analyzer.estimate_slippage(body.amount_usd, &pool_data);
    let impact_level = if slippage >= 10.0 {
        "critical"
    } else if slippage >= 5.0 {
        "high"
    } else if slippage >= 2.0 {
        "medium"
    } else {
        "low"
    };

    let effective_price = pool_data.price_usd * (1.0 + slippage / 100.0);

    HttpResponse::Ok().json(PriceImpactResponse {
        amount_usd: body.amount_usd,
        slippage_percent: slippage,
        impact_level: impact_level.to_string(),
        effective_price,
        price_before: pool_data.price_usd,
        price_after: effective_price,
        recommendation: if slippage >= 10.0 {
            "滑点过高，建议放弃或等待更深流动性".to_string()
        } else if slippage >= 5.0 {
            "滑点较高，建议分批交易".to_string()
        } else {
            "交易条件良好".to_string()
        },
    })
}
