//! DEX 聚合 API 路由

use actix_web::{get, post, web, HttpResponse, Responder};
use common::Chain;
use core::SwapQuoteParams;
use serde::{Deserialize, Serialize};

use crate::AppState;

/// 报价请求
#[derive(Debug, Deserialize)]
pub struct QuoteRequest {
    pub chain: String,
    pub from_token: String,
    pub to_token: String,
    pub amount: String,
    pub slippage: Option<f64>,
    pub user_address: Option<String>,
}

/// 报价响应
#[derive(Debug, Serialize)]
pub struct QuoteResponse {
    pub best_quote: QuoteData,
    pub all_quotes: Vec<QuoteData>,
    pub savings_usd: f64,
    pub savings_percent: f64,
}

/// 报价数据
#[derive(Debug, Serialize)]
pub struct QuoteData {
    pub source: String,
    pub chain: String,
    pub from_token: String,
    pub to_token: String,
    pub from_amount: String,
    pub to_amount: String,
    pub price: f64,
    pub price_impact: f64,
    pub gas_estimate_usd: f64,
    pub valid_for_seconds: u64,
}

/// 获取最优报价
#[post("/api/dex/quote")]
pub async fn get_quote(
    body: web::Json<QuoteRequest>,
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

    // 检查链是否支持 DEX 聚合
    if !matches!(chain, Chain::Ethereum | Chain::Bsc | Chain::Base) {
        return HttpResponse::BadRequest().json(serde_json::json!({
            "error": "Unsupported chain",
            "message": format!("DEX aggregation not available for {}", body.chain)
        }));
    }

    let params = SwapQuoteParams {
        chain,
        from_token: body.from_token.clone(),
        to_token: body.to_token.clone(),
        amount: body.amount.clone(),
        slippage: body.slippage.unwrap_or(0.5),
        user_address: body.user_address.clone(),
    };

    match state.dex_aggregator.get_best_quote(&params).await {
        Ok(best) => {
            let convert = |q: &core::DexQuote| QuoteData {
                source: q.source.display_name().to_string(),
                chain: q.chain.display_name().to_lowercase(),
                from_token: q.from_token.clone(),
                to_token: q.to_token.clone(),
                from_amount: q.from_amount.clone(),
                to_amount: q.to_amount.clone(),
                price: q.price,
                price_impact: q.price_impact,
                gas_estimate_usd: q.gas_estimate_usd,
                valid_for_seconds: q.valid_for_seconds,
            };

            let response = QuoteResponse {
                best_quote: convert(&best.quote),
                all_quotes: best.all_quotes.iter().map(convert).collect(),
                savings_usd: best.savings_usd,
                savings_percent: best.savings_percent,
            };
            HttpResponse::Ok().json(response)
        }
        Err(e) => HttpResponse::BadGateway().json(serde_json::json!({
            "error": "Quote failed",
            "code": e.code,
            "source": e.source.display_name(),
            "message": e.message
        })),
    }
}

/// 获取可用交易路由
#[get("/api/dex/routes/{chain}")]
pub async fn get_routes(path: web::Path<String>, _state: web::Data<AppState>) -> impl Responder {
    let chain_str = path.into_inner();

    let chain = match Chain::from_str(&chain_str) {
        Some(c) => c,
        None => {
            return HttpResponse::BadRequest().json(serde_json::json!({
                "error": "Invalid chain",
                "message": format!("Unsupported chain: {}", chain_str)
            }));
        }
    };

    // 返回可用的 DEX 列表
    let dexes = match chain {
        Chain::Ethereum | Chain::Bsc | Chain::Base => vec![
            serde_json::json!({
                "name": "OKX DEX",
                "code": "okx_dex",
                "supported": true
            }),
            serde_json::json!({
                "name": "1inch",
                "code": "oneinch",
                "supported": true
            }),
        ],
        _ => vec![],
    };

    HttpResponse::Ok().json(serde_json::json!({
        "chain": chain_str,
        "dexes": dexes
    }))
}

/// 获取支持的代币列表
#[get("/api/dex/tokens/{chain}")]
pub async fn get_tokens(path: web::Path<String>, state: web::Data<AppState>) -> impl Responder {
    let chain_str = path.into_inner();

    let chain = match Chain::from_str(&chain_str) {
        Some(c) => c,
        None => {
            return HttpResponse::BadRequest().json(serde_json::json!({
                "error": "Invalid chain",
                "message": format!("Unsupported chain: {}", chain_str)
            }));
        }
    };

    match state.dex_aggregator.get_supported_tokens(chain).await {
        Ok(tokens) => HttpResponse::Ok().json(serde_json::json!({
            "chain": chain_str,
            "tokens": tokens
        })),
        Err(e) => HttpResponse::BadGateway().json(serde_json::json!({
            "error": "Get tokens failed",
            "code": e.code,
            "source": e.source.display_name(),
            "message": e.message
        })),
    }
}
