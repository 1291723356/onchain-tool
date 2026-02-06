//! 庄家检测 API 路由

use actix_web::{get, web, HttpResponse, Responder};
use common::Chain;
use core::{MarketMakerDetector, PriceRecord, TradeRecord};
use serde::{Deserialize, Serialize};

use crate::AppState;

/// 庄家检测响应
#[derive(Debug, Serialize)]
pub struct MarketMakerDetectionResponse {
    pub token_address: String,
    pub chain: String,
    pub has_market_maker_activity: bool,
    pub overall_severity: String,
    pub risk_score: f64,
    pub detections: Vec<DetectionData>,
    pub analyzed_at: String,
}

/// 检测数据
#[derive(Debug, Serialize)]
pub struct DetectionData {
    pub pattern: String,
    pub pattern_name: String,
    pub severity: String,
    pub involved_wallets: Vec<String>,
    pub description: String,
    pub confidence: f64,
    pub detected_at: String,
}

/// 检测代币庄家行为
#[get("/api/market-maker/detect/{chain}/{address}")]
pub async fn detect_market_maker(
    path: web::Path<(String, String)>,
    state: web::Data<AppState>,
) -> impl Responder {
    let (chain_str, address) = path.into_inner();

    let chain = match Chain::from_str(&chain_str) {
        Some(c) => c,
        None => {
            return HttpResponse::BadRequest().json(serde_json::json!({
                "error": "Invalid chain",
                "message": format!("Unsupported chain: {}", chain_str)
            }));
        }
    };

    let token_trades = match state
        .repo
        .get_token_trades(&address, chain, Some(1000))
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

    if token_trades.is_empty() {
        return HttpResponse::NotFound().json(serde_json::json!({
            "error": "No trades found",
            "message": "No token trades found for analysis"
        }));
    }

    let trades: Vec<TradeRecord> = token_trades
        .into_iter()
        .map(|t| TradeRecord {
            tx_hash: t.tx_hash,
            wallet_address: t.wallet_address,
            is_buy: t.is_buy,
            amount: t.amount,
            value_usd: t.value_usd,
            price: t.price_usd,
            timestamp: t.timestamp,
        })
        .collect();

    let price_rows = state
        .repo
        .get_price_history(&address, chain, Some(500))
        .await
        .unwrap_or_default();
    let prices: Vec<PriceRecord> = price_rows
        .into_iter()
        .map(|p| PriceRecord {
            price: p.close_price.unwrap_or(p.price_usd),
            timestamp: p.timestamp,
        })
        .collect();

    let detector = MarketMakerDetector::default();
    let analysis = detector.analyze(&address, chain, &trades, &prices);

    for detection in &analysis.detections {
        let record = db::MarketMakerDetectionRecord {
            id: uuid::Uuid::new_v4().to_string(),
            chain: detection.chain,
            token_address: detection.token_address.clone(),
            pattern_type: match detection.pattern {
                core::MarketMakerPattern::CoordinatedBuying => "coordinated_buying".to_string(),
                core::MarketMakerPattern::WashTrading => "wash_trading".to_string(),
                core::MarketMakerPattern::PumpAndDump => "pump_and_dump".to_string(),
            },
            severity: match detection.severity {
                core::MarketMakerSeverity::Low => "low".to_string(),
                core::MarketMakerSeverity::Medium => "medium".to_string(),
                core::MarketMakerSeverity::High => "high".to_string(),
                core::MarketMakerSeverity::Critical => "critical".to_string(),
            },
            involved_wallets: detection.involved_wallets.clone(),
            evidence: serde_json::to_value(&detection.evidence).unwrap_or(serde_json::json!({})),
            confidence: detection.confidence,
            detected_at: detection.detected_at,
        };
        let _ = state.repo.save_market_maker_detection(&record).await;
    }

    let detections = analysis
        .detections
        .into_iter()
        .map(|d| DetectionData {
            pattern: match d.pattern {
                core::MarketMakerPattern::CoordinatedBuying => "coordinated_buying".to_string(),
                core::MarketMakerPattern::WashTrading => "wash_trading".to_string(),
                core::MarketMakerPattern::PumpAndDump => "pump_and_dump".to_string(),
            },
            pattern_name: d.pattern.display_name().to_string(),
            severity: match d.severity {
                core::MarketMakerSeverity::Low => "low".to_string(),
                core::MarketMakerSeverity::Medium => "medium".to_string(),
                core::MarketMakerSeverity::High => "high".to_string(),
                core::MarketMakerSeverity::Critical => "critical".to_string(),
            },
            involved_wallets: d.involved_wallets,
            description: d.evidence.description,
            confidence: d.confidence,
            detected_at: d.detected_at.to_rfc3339(),
        })
        .collect();

    HttpResponse::Ok().json(MarketMakerDetectionResponse {
        token_address: analysis.token_address,
        chain: chain_str,
        has_market_maker_activity: analysis.has_market_maker_activity,
        overall_severity: match analysis.overall_severity {
            core::MarketMakerSeverity::Low => "low".to_string(),
            core::MarketMakerSeverity::Medium => "medium".to_string(),
            core::MarketMakerSeverity::High => "high".to_string(),
            core::MarketMakerSeverity::Critical => "critical".to_string(),
        },
        risk_score: analysis.risk_score,
        detections,
        analyzed_at: analysis.analyzed_at.to_rfc3339(),
    })
}

/// 获取庄家模式列表
#[get("/api/market-maker/patterns")]
pub async fn get_patterns() -> impl Responder {
    let patterns = vec![
        serde_json::json!({
            "code": "coordinated_buying",
            "name": "协调买入",
            "description": "多个钱包在短时间窗口内以相似金额买入",
            "severity_range": "medium-high"
        }),
        serde_json::json!({
            "code": "wash_trading",
            "name": "对倒洗盘",
            "description": "卖出后短时间内买回，制造虚假交易量",
            "severity_range": "medium"
        }),
        serde_json::json!({
            "code": "pump_and_dump",
            "name": "拉盘砸盘",
            "description": "价格短时间内异常上涨后暴跌",
            "severity_range": "critical"
        }),
    ];

    HttpResponse::Ok().json(serde_json::json!({
        "patterns": patterns
    }))
}

/// 历史检测查询参数
#[derive(Debug, Deserialize)]
pub struct HistoryQuery {
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

/// 获取历史检测记录
#[get("/api/market-maker/history/{chain}/{address}")]
pub async fn get_history(
    path: web::Path<(String, String)>,
    query: web::Query<HistoryQuery>,
    state: web::Data<AppState>,
) -> impl Responder {
    let (chain_str, address) = path.into_inner();

    let chain = match Chain::from_str(&chain_str) {
        Some(c) => c,
        None => {
            return HttpResponse::BadRequest().json(serde_json::json!({
                "error": "Invalid chain",
                "message": format!("Unsupported chain: {}", chain_str)
            }));
        }
    };

    let limit = query.limit.unwrap_or(50);
    let offset = query.offset.unwrap_or(0) as usize;

    let records = match state
        .repo
        .get_market_maker_detections(
            &address,
            chain,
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

    let detections: Vec<DetectionData> = records
        .into_iter()
        .skip(offset)
        .take(limit as usize)
        .map(|r| DetectionData {
            pattern: r.pattern_type.clone(),
            pattern_name: pattern_name(&r.pattern_type).to_string(),
            severity: r.severity,
            involved_wallets: r.involved_wallets,
            description: r
                .evidence
                .get("description")
                .and_then(|v| v.as_str())
                .unwrap_or("n/a")
                .to_string(),
            confidence: r.confidence,
            detected_at: r.detected_at.to_rfc3339(),
        })
        .collect();

    HttpResponse::Ok().json(serde_json::json!({
        "token_address": address,
        "chain": chain_str,
        "detections": detections,
        "total": detections.len(),
        "limit": limit,
        "offset": offset
    }))
}

fn pattern_name(pattern: &str) -> &'static str {
    match pattern {
        "coordinated_buying" => "协调买入",
        "wash_trading" => "对倒洗盘",
        "pump_and_dump" => "拉盘砸盘",
        _ => "未知模式",
    }
}
