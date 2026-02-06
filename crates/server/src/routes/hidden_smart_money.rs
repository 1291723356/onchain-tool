//! 隐世聪明钱发现 API 路由

use std::collections::HashSet;

use actix_web::{get, post, web, HttpResponse, Responder};
use chrono::Utc;
use common::Chain;
use core::algorithms::CorrelationTradeRecord;
use core::{CorrelationAnalysisResult, CorrelationAnalyzer};
use serde::{Deserialize, Serialize};

use crate::AppState;

/// 隐世聪明钱候选响应
#[derive(Debug, Serialize)]
pub struct HiddenSmartMoneyCandidateResponse {
    pub address: String,
    pub chain: String,
    pub correlation_count: u32,
    pub correlation_rate: f64,
    pub avg_profit: f64,
    pub win_rate: f64,
    pub confidence: f64,
    pub correlated_tokens: Vec<String>,
    pub status: String,
    pub discovered_at: String,
}

/// 发现隐世聪明钱
#[get("/api/hidden-smart-money/discover/{address}")]
pub async fn discover_hidden_smart_money(
    path: web::Path<String>,
    query: web::Query<DiscoverQuery>,
    state: web::Data<AppState>,
) -> impl Responder {
    let target_address = path.into_inner();
    let chain_filter = query.chain.as_ref().and_then(|c| Chain::from_str(c));

    let target_trades = match state
        .repo
        .get_wallet_trades(&target_address, chain_filter, Some(2000))
        .await
    {
        Ok(trades) => trades,
        Err(e) => {
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Database error",
                "message": e.to_string()
            }));
        }
    };

    if target_trades.is_empty() {
        return HttpResponse::NotFound().json(serde_json::json!({
            "error": "Not found",
            "message": "No trades found for target address"
        }));
    }
    let detected_chain = chain_filter.or_else(|| target_trades.first().map(|t| t.chain));

    let mut token_keys = HashSet::new();
    for t in &target_trades {
        token_keys.insert((t.token_address.clone(), t.chain));
    }

    let mut all_trades_db = Vec::new();
    let mut dedup = HashSet::new();
    for (token_address, chain) in &token_keys {
        if let Ok(trades) = state
            .repo
            .get_token_trades(token_address, *chain, Some(2000))
            .await
        {
            for t in trades {
                let key = format!("{}:{}:{}", t.tx_hash, t.wallet_address, t.token_address);
                if dedup.insert(key) {
                    all_trades_db.push(t);
                }
            }
        }
    }

    let all_trades: Vec<CorrelationTradeRecord> = all_trades_db
        .iter()
        .map(|t| CorrelationTradeRecord {
            wallet_address: t.wallet_address.clone(),
            token_address: t.token_address.clone(),
            is_buy: t.is_buy,
            value_usd: t.value_usd,
            timestamp: t.timestamp,
        })
        .collect();

    let target_records: Vec<CorrelationTradeRecord> = target_trades
        .iter()
        .map(|t| CorrelationTradeRecord {
            wallet_address: t.wallet_address.clone(),
            token_address: t.token_address.clone(),
            is_buy: t.is_buy,
            value_usd: t.value_usd,
            timestamp: t.timestamp,
        })
        .collect();

    let mut analyzer = CorrelationAnalyzer::new();
    if let Some(min_count) = query.min_correlation_count {
        analyzer.min_correlation_count = min_count;
    }
    if let Some(min_confidence) = query.min_confidence {
        analyzer.min_confidence = min_confidence;
    }

    let result = analyzer.analyze_correlations(&target_address, &target_records, &all_trades);

    save_hidden_candidates(&state, detected_chain, &target_address, &result).await;

    let candidates = result
        .candidates
        .iter()
        .map(|c| HiddenSmartMoneyCandidateResponse {
            address: c.address.clone(),
            chain: detected_chain
                .map(|c| c.display_name().to_lowercase())
                .unwrap_or_else(|| "unknown".to_string()),
            correlation_count: c.correlation_count,
            correlation_rate: c.correlation_rate,
            avg_profit: c.avg_profit,
            win_rate: c.win_rate,
            confidence: c.confidence,
            correlated_tokens: c.correlated_tokens.clone(),
            status: "candidate".to_string(),
            discovered_at: Utc::now().to_rfc3339(),
        })
        .collect();

    HttpResponse::Ok().json(DiscoveryResultResponse {
        target_address: result.target_address,
        analyzed_tokens: result.analyzed_tokens,
        profitable_tokens: result.profitable_tokens,
        candidates,
        analysis_time: result.analysis_time.to_rfc3339(),
    })
}

/// 发现查询参数
#[derive(Debug, Deserialize)]
pub struct DiscoverQuery {
    pub chain: Option<String>,
    pub min_correlation_count: Option<u32>,
    pub min_confidence: Option<f64>,
}

/// 发现结果响应
#[derive(Debug, Serialize)]
pub struct DiscoveryResultResponse {
    pub target_address: String,
    pub analyzed_tokens: usize,
    pub profitable_tokens: usize,
    pub candidates: Vec<HiddenSmartMoneyCandidateResponse>,
    pub analysis_time: String,
}

/// 获取候选列表查询参数
#[derive(Debug, Deserialize)]
pub struct CandidatesQuery {
    pub chain: Option<String>,
    pub status: Option<String>,
    pub min_confidence: Option<f64>,
    pub limit: Option<u32>,
}

/// 获取隐世聪明钱候选列表
#[get("/api/hidden-smart-money/candidates")]
pub async fn get_hidden_smart_money_candidates(
    query: web::Query<CandidatesQuery>,
    state: web::Data<AppState>,
) -> impl Responder {
    let min_confidence = query.min_confidence;
    let limit = query.limit.unwrap_or(50);
    let chain_filter = query.chain.as_ref().and_then(|c| Chain::from_str(c));

    let mut candidates = match state
        .repo
        .get_hidden_smart_money(None, min_confidence, Some(limit))
        .await
    {
        Ok(candidates) => candidates,
        Err(e) => {
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Database error",
                "message": e.to_string()
            }))
        }
    };

    if let Some(chain) = chain_filter {
        candidates.retain(|c| c.chain == chain);
    }
    if let Some(ref status) = query.status {
        candidates.retain(|c| &c.status == status);
    }

    let response: Vec<HiddenSmartMoneyCandidateResponse> = candidates
        .into_iter()
        .map(|c| HiddenSmartMoneyCandidateResponse {
            address: c.address,
            chain: c.chain.display_name().to_lowercase(),
            correlation_count: c.correlation_count,
            correlation_rate: c.correlation_rate,
            avg_profit: c.avg_profit,
            win_rate: c.win_rate,
            confidence: c.confidence,
            correlated_tokens: vec![],
            status: c.status,
            discovered_at: c.discovered_at.to_rfc3339(),
        })
        .collect();

    HttpResponse::Ok().json(serde_json::json!({
        "candidates": response,
        "total": response.len()
    }))
}

/// 获取特定地址的关联分析
#[get("/api/hidden-smart-money/correlations/{address}")]
pub async fn get_correlations(
    path: web::Path<String>,
    query: web::Query<CorrelationsQuery>,
    state: web::Data<AppState>,
) -> impl Responder {
    let source_address = path.into_inner();
    let limit = query.limit.unwrap_or(50);

    match state
        .repo
        .get_hidden_smart_money(Some(&source_address), None, Some(limit))
        .await
    {
        Ok(correlations) => {
            let response: Vec<CorrelationResponse> = correlations
                .into_iter()
                .map(|c| CorrelationResponse {
                    address: c.address,
                    chain: c.chain.display_name().to_lowercase(),
                    correlation_count: c.correlation_count,
                    correlation_rate: c.correlation_rate,
                    avg_profit: c.avg_profit,
                    win_rate: c.win_rate,
                    confidence: c.confidence,
                })
                .collect();

            HttpResponse::Ok().json(serde_json::json!({
                "source_address": source_address,
                "correlations": response,
                "total": response.len()
            }))
        }
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": "Database error",
            "message": e.to_string()
        })),
    }
}

/// 关联查询参数
#[derive(Debug, Deserialize)]
pub struct CorrelationsQuery {
    pub limit: Option<u32>,
}

/// 关联响应
#[derive(Debug, Serialize)]
pub struct CorrelationResponse {
    pub address: String,
    pub chain: String,
    pub correlation_count: u32,
    pub correlation_rate: f64,
    pub avg_profit: f64,
    pub win_rate: f64,
    pub confidence: f64,
}

/// 批量分析请求
#[derive(Debug, Deserialize)]
pub struct BatchAnalyzeRequest {
    pub addresses: Vec<String>,
    pub chain: Option<String>,
}

/// 批量分析隐世聪明钱
#[post("/api/hidden-smart-money/analyze-batch")]
pub async fn analyze_batch(
    body: web::Json<BatchAnalyzeRequest>,
    state: web::Data<AppState>,
) -> impl Responder {
    if body.addresses.is_empty() {
        return HttpResponse::BadRequest().json(serde_json::json!({
            "error": "Invalid request",
            "message": "At least one address is required"
        }));
    }

    if body.addresses.len() > 10 {
        return HttpResponse::BadRequest().json(serde_json::json!({
            "error": "Too many addresses",
            "message": "Maximum 10 addresses per batch"
        }));
    }

    let chain_filter = body.chain.as_ref().and_then(|c| Chain::from_str(c));

    let mut token_keys = HashSet::new();
    for address in &body.addresses {
        if let Ok(trades) = state
            .repo
            .get_wallet_trades(address, chain_filter, Some(1000))
            .await
        {
            for t in trades {
                token_keys.insert((t.token_address, t.chain));
            }
        }
    }

    let mut all_trades_db = Vec::new();
    let mut dedup = HashSet::new();
    for (token_address, chain) in &token_keys {
        if let Ok(trades) = state
            .repo
            .get_token_trades(token_address, *chain, Some(2000))
            .await
        {
            for t in trades {
                let key = format!("{}:{}:{}", t.tx_hash, t.wallet_address, t.token_address);
                if dedup.insert(key) {
                    all_trades_db.push(t);
                }
            }
        }
    }

    let all_trades: Vec<CorrelationTradeRecord> = all_trades_db
        .into_iter()
        .map(|t| CorrelationTradeRecord {
            wallet_address: t.wallet_address,
            token_address: t.token_address,
            is_buy: t.is_buy,
            value_usd: t.value_usd,
            timestamp: t.timestamp,
        })
        .collect();

    let analyzer = CorrelationAnalyzer::new();
    let result = analyzer.analyze_batch(&body.addresses, &all_trades);

    let candidates = result
        .candidates
        .into_iter()
        .map(|c| AggregatedCandidateResponse {
            address: c.address,
            total_correlations: c.total_correlations,
            source_addresses: c.source_addresses,
            avg_confidence: c.avg_confidence,
            avg_profit: c.avg_profit,
            avg_win_rate: c.avg_win_rate,
        })
        .collect();

    HttpResponse::Ok().json(BatchAnalysisResponse {
        analyzed_targets: result.analyzed_targets,
        candidates,
        analysis_time: result.analysis_time.to_rfc3339(),
    })
}

/// 批量分析响应
#[derive(Debug, Serialize)]
pub struct BatchAnalysisResponse {
    pub analyzed_targets: usize,
    pub candidates: Vec<AggregatedCandidateResponse>,
    pub analysis_time: String,
}

/// 聚合候选响应
#[derive(Debug, Serialize)]
pub struct AggregatedCandidateResponse {
    pub address: String,
    pub total_correlations: u32,
    pub source_addresses: Vec<String>,
    pub avg_confidence: f64,
    pub avg_profit: f64,
    pub avg_win_rate: f64,
}

async fn save_hidden_candidates(
    state: &web::Data<AppState>,
    chain_filter: Option<Chain>,
    source_address: &str,
    result: &CorrelationAnalysisResult,
) {
    let chain = chain_filter.unwrap_or(Chain::Solana);
    for c in &result.candidates {
        let record = db::HiddenSmartMoney {
            id: uuid::Uuid::new_v4().to_string(),
            address: c.address.clone(),
            chain,
            source_address: source_address.to_string(),
            correlation_count: c.correlation_count,
            correlation_rate: c.correlation_rate,
            avg_profit: c.avg_profit,
            win_rate: c.win_rate,
            confidence: c.confidence,
            status: "candidate".to_string(),
            discovered_at: Utc::now(),
            verified_at: None,
        };
        let _ = state.repo.save_hidden_smart_money(&record).await;
    }
}
