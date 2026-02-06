//! 聪明钱发现 API 路由

use std::collections::{HashMap, HashSet};

use actix_web::{get, post, web, HttpResponse, Responder};
use chrono::Utc;
use common::{AddressFilter, Chain};
use serde::{Deserialize, Serialize};

use crate::AppState;

/// 聪明钱候选响应
#[derive(Debug, Serialize)]
pub struct SmartMoneyCandidateResponse {
    pub address: String,
    pub chain: String,
    pub early_buy_count: u32,
    pub success_rate: f64,
    pub avg_profit: f64,
    pub confidence: f64,
    pub confidence_level: String,
    pub status: String,
    pub discovered_at: String,
    pub verified_at: Option<String>,
    pub promoted_at: Option<String>,
}

/// 发现结果响应
#[derive(Debug, Serialize)]
pub struct DiscoveryResultResponse {
    pub candidates: Vec<SmartMoneyCandidateResponse>,
    pub tokens_analyzed: u32,
    pub trades_analyzed: u32,
    pub discovered_at: String,
}

/// 发现查询参数
#[derive(Debug, Deserialize)]
pub struct DiscoverQuery {
    pub chain: Option<String>,
    pub min_confidence: Option<f64>,
    pub limit: Option<u32>,
}

/// 发现新的聪明钱候选
#[get("/api/smart-money/discover")]
pub async fn discover_smart_money(
    query: web::Query<DiscoverQuery>,
    state: web::Data<AppState>,
) -> impl Responder {
    let chain_filter = query.chain.as_ref().and_then(|c| Chain::from_str(c));
    let min_confidence = query.min_confidence.unwrap_or(60.0);
    let limit = query.limit.unwrap_or(50).min(200);

    let smart_money_addresses = match state
        .repo
        .get_addresses(AddressFilter {
            chain: chain_filter,
            min_score: Some(70.0),
            limit: Some(100),
            ..Default::default()
        })
        .await
    {
        Ok(addresses) => addresses,
        Err(e) => {
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Database error",
                "message": e.to_string()
            }));
        }
    };

    if smart_money_addresses.is_empty() {
        return HttpResponse::Ok().json(DiscoveryResultResponse {
            candidates: vec![],
            tokens_analyzed: 0,
            trades_analyzed: 0,
            discovered_at: Utc::now().to_rfc3339(),
        });
    }

    let smart_money_list: Vec<String> = smart_money_addresses
        .iter()
        .map(|a| a.address.to_lowercase())
        .collect();

    let mut token_keys = HashSet::new();
    for addr in &smart_money_addresses {
        if let Ok(trades) = state
            .repo
            .get_wallet_trades(&addr.address, chain_filter, Some(200))
            .await
        {
            for t in trades {
                token_keys.insert((t.token_address, t.chain));
            }
        }
    }

    let mut all_wallet_trades = Vec::new();
    let mut dedup = HashSet::new();
    for (token_address, chain) in &token_keys {
        if let Ok(trades) = state
            .repo
            .get_token_trades(token_address, *chain, Some(1000))
            .await
        {
            for t in trades {
                let key = format!("{}:{}:{}", t.tx_hash, t.wallet_address, t.token_address);
                if dedup.insert(key) {
                    all_wallet_trades.push(core::SmartMoneyWalletTrade {
                        wallet_address: t.wallet_address,
                        token_address: t.token_address,
                        chain: t.chain,
                        is_buy: t.is_buy,
                        amount: t.amount,
                        price: t.price_usd,
                        value_usd: t.value_usd,
                        timestamp: t.timestamp,
                    });
                }
            }
        }
    }

    let mut token_peak_prices: HashMap<String, f64> = HashMap::new();
    for (token_address, chain) in &token_keys {
        let mut peak_price = 0.0;

        if let Ok(history) = state
            .repo
            .get_price_history(token_address, *chain, Some(500))
            .await
        {
            for p in history {
                let price = p
                    .high_price
                    .or(p.close_price)
                    .or(p.open_price)
                    .unwrap_or(p.price_usd);
                if price > peak_price {
                    peak_price = price;
                }
            }
        }

        if peak_price <= 0.0 {
            if let Ok(Some(token)) = state.repo.get_token(token_address, *chain).await {
                peak_price = token.price_usd;
            }
        }

        if peak_price > 0.0 {
            token_peak_prices.insert(token_address.clone(), peak_price);
        }
    }

    let mut candidates = state.technical_engine.discover_smart_money(
        &all_wallet_trades,
        &smart_money_list,
        &token_peak_prices,
    );

    candidates.retain(|c| c.confidence >= min_confidence);
    if let Some(chain) = chain_filter {
        candidates.retain(|c| c.chain == chain);
    }
    candidates.sort_by(|a, b| {
        b.confidence
            .partial_cmp(&a.confidence)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    candidates.truncate(limit as usize);

    for c in &candidates {
        let record = db::SmartMoneyCandidateRecord {
            id: uuid::Uuid::new_v4().to_string(),
            address: c.address.clone(),
            chain: c.chain,
            early_buy_count: c.early_buy_count,
            success_rate: c.success_rate,
            avg_profit: c.avg_profit,
            confidence: c.confidence,
            status: "candidate".to_string(),
            discovered_at: Utc::now(),
            verified_at: None,
            promoted_at: None,
        };
        let _ = state.repo.save_smart_money_candidate(&record).await;
    }

    HttpResponse::Ok().json(DiscoveryResultResponse {
        candidates: candidates.iter().map(map_algo_candidate).collect(),
        tokens_analyzed: token_keys.len() as u32,
        trades_analyzed: all_wallet_trades.len() as u32,
        discovered_at: Utc::now().to_rfc3339(),
    })
}

/// 候选列表查询参数
#[derive(Debug, Deserialize)]
pub struct CandidatesQuery {
    pub chain: Option<String>,
    pub status: Option<String>,
    pub min_confidence: Option<f64>,
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

/// 获取候选地址列表
#[get("/api/smart-money/candidates")]
pub async fn get_candidates(
    query: web::Query<CandidatesQuery>,
    state: web::Data<AppState>,
) -> impl Responder {
    let chain_filter = query.chain.as_ref().and_then(|c| Chain::from_str(c));
    let limit = query.limit.unwrap_or(50);
    let offset = query.offset.unwrap_or(0) as usize;

    let mut records = match state
        .repo
        .get_smart_money_candidates(
            query.status.as_deref(),
            query.min_confidence,
            Some(limit.saturating_add(query.offset.unwrap_or(0))),
        )
        .await
    {
        Ok(records) => records,
        Err(e) => {
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Database error",
                "message": e.to_string()
            }));
        }
    };

    if let Some(chain) = chain_filter {
        records.retain(|r| r.chain == chain);
    }

    let total = records.len();
    let candidates: Vec<SmartMoneyCandidateResponse> = records
        .into_iter()
        .skip(offset)
        .take(limit as usize)
        .map(map_db_candidate)
        .collect();

    HttpResponse::Ok().json(serde_json::json!({
        "candidates": candidates,
        "total": total,
        "limit": limit,
        "offset": offset
    }))
}

/// 验证候选地址
#[post("/api/smart-money/verify/{address}")]
pub async fn verify_candidate(
    path: web::Path<String>,
    state: web::Data<AppState>,
) -> impl Responder {
    let address = path.into_inner();

    match state
        .repo
        .update_candidate_status(&address, "verified")
        .await
    {
        Ok(true) => HttpResponse::Ok().json(serde_json::json!({
            "address": address,
            "verified": true,
            "message": "Candidate verified"
        })),
        Ok(false) => HttpResponse::NotFound().json(serde_json::json!({
            "error": "Not found",
            "message": "Candidate address not found"
        })),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": "Database error",
            "message": e.to_string()
        })),
    }
}

/// 提升候选为聪明钱
#[post("/api/smart-money/promote/{address}")]
pub async fn promote_candidate(
    path: web::Path<String>,
    state: web::Data<AppState>,
) -> impl Responder {
    let address = path.into_inner();

    match state
        .repo
        .update_candidate_status(&address, "promoted")
        .await
    {
        Ok(true) => HttpResponse::Ok().json(serde_json::json!({
            "address": address,
            "promoted": true,
            "message": "Candidate promoted"
        })),
        Ok(false) => HttpResponse::NotFound().json(serde_json::json!({
            "error": "Not found",
            "message": "Candidate address not found"
        })),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": "Database error",
            "message": e.to_string()
        })),
    }
}

/// 获取聪明钱发现统计
#[get("/api/smart-money/stats")]
pub async fn get_discovery_stats(state: web::Data<AppState>) -> impl Responder {
    let records = match state
        .repo
        .get_smart_money_candidates(None, None, Some(2000))
        .await
    {
        Ok(records) => records,
        Err(e) => {
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Database error",
                "message": e.to_string()
            }));
        }
    };

    let total = records.len();
    let verified_count = records.iter().filter(|r| r.status == "verified").count();
    let promoted_count = records.iter().filter(|r| r.status == "promoted").count();
    let rejected_count = records.iter().filter(|r| r.status == "rejected").count();

    let avg_confidence = if total > 0 {
        records.iter().map(|r| r.confidence).sum::<f64>() / total as f64
    } else {
        0.0
    };

    let avg_success_rate = if total > 0 {
        records.iter().map(|r| r.success_rate).sum::<f64>() / total as f64
    } else {
        0.0
    };

    let last_discovery_at = records
        .iter()
        .max_by_key(|r| r.discovered_at)
        .map(|r| r.discovered_at.to_rfc3339());

    HttpResponse::Ok().json(serde_json::json!({
        "total_candidates": total,
        "verified_count": verified_count,
        "promoted_count": promoted_count,
        "rejected_count": rejected_count,
        "avg_confidence": avg_confidence,
        "avg_success_rate": avg_success_rate,
        "last_discovery_at": last_discovery_at
    }))
}

fn map_algo_candidate(candidate: &core::SmartMoneyCandidate) -> SmartMoneyCandidateResponse {
    SmartMoneyCandidateResponse {
        address: candidate.address.clone(),
        chain: candidate.chain.display_name().to_lowercase(),
        early_buy_count: candidate.early_buy_count,
        success_rate: candidate.success_rate,
        avg_profit: candidate.avg_profit,
        confidence: candidate.confidence,
        confidence_level: format!("{:?}", candidate.confidence_level).to_lowercase(),
        status: format!("{:?}", candidate.status).to_lowercase(),
        discovered_at: candidate.discovered_at.to_rfc3339(),
        verified_at: candidate.verified_at.map(|v| v.to_rfc3339()),
        promoted_at: candidate.promoted_at.map(|v| v.to_rfc3339()),
    }
}

fn map_db_candidate(candidate: db::SmartMoneyCandidateRecord) -> SmartMoneyCandidateResponse {
    SmartMoneyCandidateResponse {
        address: candidate.address,
        chain: candidate.chain.display_name().to_lowercase(),
        early_buy_count: candidate.early_buy_count,
        success_rate: candidate.success_rate,
        avg_profit: candidate.avg_profit,
        confidence: candidate.confidence,
        confidence_level: confidence_level(candidate.confidence).to_string(),
        status: candidate.status,
        discovered_at: candidate.discovered_at.to_rfc3339(),
        verified_at: candidate.verified_at.map(|v| v.to_rfc3339()),
        promoted_at: candidate.promoted_at.map(|v| v.to_rfc3339()),
    }
}

fn confidence_level(confidence: f64) -> &'static str {
    if confidence >= 80.0 {
        "high"
    } else if confidence >= 60.0 {
        "medium"
    } else {
        "low"
    }
}
