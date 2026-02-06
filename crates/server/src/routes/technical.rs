//! 技术分析 API 路由

use actix_web::{get, post, web, HttpResponse, Responder};
use common::Chain;
use core::{algorithms::TechnicalPricePoint as PricePoint, CombinedSignal, RsiSignal};
use serde::{Deserialize, Serialize};

use crate::AppState;

/// 技术分析请求
#[derive(Debug, Deserialize)]
pub struct TechnicalAnalysisRequest {
    pub chain: String,
    pub address: String,
}

/// 技术分析响应
#[derive(Debug, Serialize)]
pub struct TechnicalAnalysisResponse {
    pub token_address: String,
    pub chain: String,
    pub rsi: RsiData,
    pub volume_change: f64,
    pub price_change: f64,
    pub is_bullish: bool,
    pub combined_signal: Option<String>,
    pub strength: f64,
    pub signals: Vec<TechnicalSignalData>,
}

/// RSI 数据
#[derive(Debug, Serialize)]
pub struct RsiData {
    pub value: f64,
    pub signal: String,
    pub period: usize,
}

/// 技术信号数据
#[derive(Debug, Serialize)]
pub struct TechnicalSignalData {
    pub signal_type: String,
    pub description: String,
    pub strength: f64,
    pub created_at: String,
}

/// 获取代币技术分析
#[get("/api/technical/{chain}/{address}")]
pub async fn get_technical_analysis(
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

    let price_history = match state
        .repo
        .get_price_history(&address, chain, Some(200))
        .await
    {
        Ok(data) => data,
        Err(e) => {
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Database error",
                "message": e.to_string()
            }));
        }
    };

    if price_history.is_empty() {
        return HttpResponse::NotFound().json(serde_json::json!({
            "error": "No price data",
            "message": "No price history found for this token"
        }));
    }

    for item in price_history.iter().rev() {
        let price = item.price_usd;
        state
            .technical_engine
            .add_price_data(
                &address,
                PricePoint {
                    price,
                    volume: item.volume_24h,
                    open: item.open_price.unwrap_or(price),
                    close: item.close_price.unwrap_or(price),
                    high: item.high_price.unwrap_or(price),
                    low: item.low_price.unwrap_or(price),
                },
            )
            .await;
    }

    let analysis = match state
        .technical_engine
        .analyze_technical(&address, chain)
        .await
    {
        Some(a) => a,
        None => {
            return HttpResponse::BadRequest().json(serde_json::json!({
                "error": "Insufficient data",
                "message": "Need more price points to generate technical analysis"
            }));
        }
    };

    let signal_records = state
        .repo
        .get_technical_signals(Some(&address), Some(chain), Some(20))
        .await
        .unwrap_or_default();

    let signals = signal_records
        .into_iter()
        .map(|s| TechnicalSignalData {
            signal_type: s.signal_type,
            description: format!("RSI {:.1}", s.rsi_value),
            strength: s.confidence,
            created_at: s.created_at.to_rfc3339(),
        })
        .collect();

    let rsi_signal = match analysis.rsi_signal {
        RsiSignal::Overbought => "overbought",
        RsiSignal::Oversold => "oversold",
        RsiSignal::Neutral => "neutral",
    };

    let combined_signal = analysis.combined_signal.map(|c| match c {
        CombinedSignal::RsiVolumeBuy => "rsi_volume_buy".to_string(),
        CombinedSignal::RsiVolumeSell => "rsi_volume_sell".to_string(),
    });

    HttpResponse::Ok().json(TechnicalAnalysisResponse {
        token_address: analysis.token_address,
        chain: chain_str,
        rsi: RsiData {
            value: analysis.rsi_value,
            signal: rsi_signal.to_string(),
            period: 14,
        },
        volume_change: analysis.volume_change,
        price_change: analysis.price_change,
        is_bullish: analysis.is_bullish,
        combined_signal,
        strength: analysis.strength,
        signals,
    })
}

/// 获取技术信号列表
#[get("/api/technical/signals")]
pub async fn get_technical_signals(
    query: web::Query<TechnicalSignalsQuery>,
    state: web::Data<AppState>,
) -> impl Responder {
    let chain = query.chain.as_ref().and_then(|c| Chain::from_str(c));
    let limit = query.limit.unwrap_or(50);
    let offset = query.offset.unwrap_or(0);

    // 从数据库获取技术信号
    let filter = common::SignalFilter {
        chain,
        signal_types: Some(vec![
            common::SignalType::RsiOversoldBuy,
            common::SignalType::RsiOverboughtSell,
            common::SignalType::RsiVolumeBuy,
            common::SignalType::RsiVolumeSell,
        ]),
        limit: Some(limit),
        offset: Some(offset),
        ..Default::default()
    };

    match state.repo.get_signals(filter).await {
        Ok(signals) => HttpResponse::Ok().json(signals),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": "Database error",
            "message": e.to_string()
        })),
    }
}

/// 技术信号查询参数
#[derive(Debug, Deserialize)]
pub struct TechnicalSignalsQuery {
    pub chain: Option<String>,
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

/// 计算技术指标请求
#[derive(Debug, Deserialize)]
pub struct CalculateTechnicalRequest {
    pub chain: String,
    pub token_address: String,
    pub prices: Vec<f64>,
}

/// 计算技术指标
#[post("/api/technical/calculate")]
pub async fn calculate_technical(
    body: web::Json<CalculateTechnicalRequest>,
    _state: web::Data<AppState>,
) -> impl Responder {
    use core::algorithms::RsiCalculator;

    let calculator = RsiCalculator::default();

    match calculator.calculate(&body.prices) {
        Some(result) => HttpResponse::Ok().json(serde_json::json!({
            "token_address": body.token_address,
            "chain": body.chain,
            "rsi": {
                "value": result.value,
                "signal": format!("{:?}", result.signal),
                "period": result.period
            }
        })),
        None => HttpResponse::BadRequest().json(serde_json::json!({
            "error": "Insufficient data",
            "message": "Need at least 15 price points for RSI calculation"
        })),
    }
}
