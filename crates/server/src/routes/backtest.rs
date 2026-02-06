//! 策略回测 API 路由

use std::collections::HashMap;

use actix_web::{get, post, web, HttpResponse, Responder};
use common::{Chain, SignalFilter, SignalType};
use core::{
    BacktestConfig, BacktestEngine, BacktestSignal, NewTokenSnipeStrategy, PriceCandle,
    RsiBottomStrategy, SmartMoneyFollowStrategy, TradingStrategy,
};
use serde::{Deserialize, Serialize};

use crate::AppState;

/// 回测请求
#[derive(Debug, Deserialize)]
pub struct BacktestRequest {
    pub strategy: String,
    pub strategy_params: serde_json::Value,
    pub chain: Option<String>,
    pub start_date: String,
    pub end_date: String,
    pub initial_capital: Option<f64>,
}

/// 回测结果响应
#[derive(Debug, Serialize)]
pub struct BacktestResultResponse {
    pub id: String,
    pub strategy_name: String,
    pub strategy_params: serde_json::Value,
    pub chain: Option<String>,
    pub start_date: String,
    pub end_date: String,
    pub initial_capital: f64,
    pub final_capital: f64,
    pub total_return: f64,
    pub total_trades: u32,
    pub winning_trades: u32,
    pub losing_trades: u32,
    pub win_rate: f64,
    pub profit_factor: f64,
    pub max_drawdown: f64,
    pub sharpe_ratio: Option<f64>,
    pub sortino_ratio: Option<f64>,
    pub avg_trade_return: f64,
    pub avg_win: f64,
    pub avg_loss: f64,
    pub created_at: String,
}

/// 运行回测
#[post("/api/backtest/run")]
pub async fn run_backtest(
    body: web::Json<BacktestRequest>,
    state: web::Data<AppState>,
) -> impl Responder {
    let valid_strategies = ["rsi_bottom", "smart_money_follow", "new_token_snipe"];
    if !valid_strategies.contains(&body.strategy.as_str()) {
        return HttpResponse::BadRequest().json(serde_json::json!({
            "error": "Invalid strategy",
            "message": format!("Supported strategies: {:?}", valid_strategies)
        }));
    }

    let chain = match body.chain.as_ref() {
        Some(chain_str) => match Chain::from_str(chain_str) {
            Some(chain) => Some(chain),
            None => {
                return HttpResponse::BadRequest().json(serde_json::json!({
                    "error": "Invalid chain",
                    "message": format!("Unsupported chain: {}", chain_str)
                }));
            }
        },
        None => None,
    };

    let start_date = match chrono::DateTime::parse_from_rfc3339(&body.start_date) {
        Ok(dt) => dt.with_timezone(&chrono::Utc),
        Err(_) => {
            return HttpResponse::BadRequest().json(serde_json::json!({
                "error": "Invalid start_date",
                "message": "Date must be in RFC3339 format"
            }));
        }
    };

    let end_date = match chrono::DateTime::parse_from_rfc3339(&body.end_date) {
        Ok(dt) => dt.with_timezone(&chrono::Utc),
        Err(_) => {
            return HttpResponse::BadRequest().json(serde_json::json!({
                "error": "Invalid end_date",
                "message": "Date must be in RFC3339 format"
            }));
        }
    };

    if start_date >= end_date {
        return HttpResponse::BadRequest().json(serde_json::json!({
            "error": "Invalid date range",
            "message": "start_date must be before end_date"
        }));
    }

    let initial_capital = body.initial_capital.unwrap_or(10_000.0);
    let strategy_params = body.strategy_params.clone();

    let backtest_signals =
        match build_backtest_signals(&state, &body.strategy, chain, start_date, end_date).await {
            Ok(signals) => signals,
            Err(resp) => return resp,
        };

    if backtest_signals.is_empty() {
        return HttpResponse::BadRequest().json(serde_json::json!({
            "error": "No data",
            "message": "No matching signals found in selected period"
        }));
    }

    let price_data = match load_price_data(&state, &backtest_signals, start_date, end_date).await {
        Ok(data) => data,
        Err(resp) => return resp,
    };

    if price_data.len() < 2 {
        return HttpResponse::BadRequest().json(serde_json::json!({
            "error": "No price data",
            "message": "Insufficient price history for backtest"
        }));
    }

    let config = BacktestConfig {
        initial_capital,
        max_position_percent: get_param_f64(&strategy_params, "max_position_percent", 10.0),
        fee_rate: get_param_f64(&strategy_params, "fee_rate", 0.3),
        slippage_percent: get_param_f64(&strategy_params, "slippage_percent", 1.0),
        stop_loss_percent: get_param_f64(&strategy_params, "stop_loss_percent", 20.0),
        take_profit_percent: get_param_f64(&strategy_params, "take_profit_percent", 100.0),
    };
    let engine = BacktestEngine::new(config);

    let strategy: Box<dyn TradingStrategy> = match body.strategy.as_str() {
        "rsi_bottom" => Box::new(RsiBottomStrategy {
            oversold_threshold: get_param_f64(&strategy_params, "oversold_threshold", 30.0),
            overbought_threshold: get_param_f64(&strategy_params, "overbought_threshold", 70.0),
            position_size_percent: get_param_f64(&strategy_params, "position_size_percent", 5.0),
        }),
        "smart_money_follow" => Box::new(SmartMoneyFollowStrategy {
            min_confidence: get_param_f64(&strategy_params, "min_confidence", 0.7),
            position_size_percent: get_param_f64(&strategy_params, "position_size_percent", 5.0),
        }),
        "new_token_snipe" => Box::new(NewTokenSnipeStrategy {
            max_market_cap: get_param_f64(&strategy_params, "max_market_cap", 100_000.0),
            min_liquidity: get_param_f64(&strategy_params, "min_liquidity", 10_000.0),
            position_size_percent: get_param_f64(&strategy_params, "position_size_percent", 3.0),
            hold_duration_hours: get_param_f64(&strategy_params, "hold_duration_hours", 24.0),
        }),
        _ => unreachable!(),
    };

    let result = engine.run_backtest(strategy.as_ref(), &price_data, &backtest_signals);

    let id = uuid::Uuid::new_v4().to_string();
    let created_at = chrono::Utc::now();
    let db_result = db::BacktestResult {
        id: id.clone(),
        strategy_name: body.strategy.clone(),
        strategy_params: strategy_params.clone(),
        chain,
        start_date,
        end_date,
        initial_capital: result.initial_capital,
        final_capital: result.final_capital,
        total_return: result.total_return,
        total_trades: result.total_trades,
        winning_trades: result.winning_trades,
        losing_trades: result.losing_trades,
        win_rate: result.win_rate,
        profit_factor: result.profit_factor,
        max_drawdown: result.max_drawdown,
        sharpe_ratio: result.sharpe_ratio,
        sortino_ratio: result.sortino_ratio,
        avg_trade_return: result.avg_trade_return,
        avg_win: result.avg_win,
        avg_loss: result.avg_loss,
        created_at,
    };

    if let Err(e) = state.repo.save_backtest_result(&db_result).await {
        return HttpResponse::InternalServerError().json(serde_json::json!({
            "error": "Database error",
            "message": e.to_string()
        }));
    }

    let chain_by_token: HashMap<String, Chain> = backtest_signals
        .iter()
        .map(|s| (s.token_address.clone(), s.chain))
        .collect();

    for trade in result.trades {
        let trade_chain = chain_by_token
            .get(&trade.token_address)
            .copied()
            .or(chain)
            .unwrap_or(Chain::Bsc);

        let db_trade = db::BacktestTrade {
            id: uuid::Uuid::new_v4().to_string(),
            backtest_id: id.clone(),
            token_address: trade.token_address,
            chain: trade_chain,
            entry_price: trade.entry_price,
            exit_price: trade.exit_price,
            position_size: trade.position_size,
            pnl: trade.pnl,
            pnl_percent: trade.pnl_percent,
            entry_time: trade.entry_time,
            exit_time: trade.exit_time,
            entry_reason: Some(trade.entry_reason),
            exit_reason: Some(trade.exit_reason),
        };

        let _ = state.repo.save_backtest_trade(&db_trade).await;
    }

    HttpResponse::Ok().json(BacktestResultResponse {
        id,
        strategy_name: body.strategy.clone(),
        strategy_params,
        chain: chain.map(|c| c.display_name().to_lowercase()),
        start_date: body.start_date.clone(),
        end_date: body.end_date.clone(),
        initial_capital: result.initial_capital,
        final_capital: result.final_capital,
        total_return: result.total_return,
        total_trades: result.total_trades,
        winning_trades: result.winning_trades,
        losing_trades: result.losing_trades,
        win_rate: result.win_rate,
        profit_factor: result.profit_factor,
        max_drawdown: result.max_drawdown,
        sharpe_ratio: result.sharpe_ratio,
        sortino_ratio: result.sortino_ratio,
        avg_trade_return: result.avg_trade_return,
        avg_win: result.avg_win,
        avg_loss: result.avg_loss,
        created_at: created_at.to_rfc3339(),
    })
}

/// 回测结果查询参数
#[derive(Debug, Deserialize)]
pub struct BacktestResultsQuery {
    pub strategy: Option<String>,
    pub limit: Option<u32>,
}

/// 获取回测结果列表
#[get("/api/backtest/results")]
pub async fn get_backtest_results(
    query: web::Query<BacktestResultsQuery>,
    state: web::Data<AppState>,
) -> impl Responder {
    let strategy = query.strategy.as_deref();
    let limit = query.limit.unwrap_or(20);

    match state.repo.get_backtest_results(strategy, Some(limit)).await {
        Ok(results) => {
            let response: Vec<BacktestResultResponse> = results
                .into_iter()
                .map(|r| BacktestResultResponse {
                    id: r.id,
                    strategy_name: r.strategy_name,
                    strategy_params: r.strategy_params,
                    chain: r.chain.map(|c| c.display_name().to_lowercase()),
                    start_date: r.start_date.to_rfc3339(),
                    end_date: r.end_date.to_rfc3339(),
                    initial_capital: r.initial_capital,
                    final_capital: r.final_capital,
                    total_return: r.total_return,
                    total_trades: r.total_trades,
                    winning_trades: r.winning_trades,
                    losing_trades: r.losing_trades,
                    win_rate: r.win_rate,
                    profit_factor: r.profit_factor,
                    max_drawdown: r.max_drawdown,
                    sharpe_ratio: r.sharpe_ratio,
                    sortino_ratio: r.sortino_ratio,
                    avg_trade_return: r.avg_trade_return,
                    avg_win: r.avg_win,
                    avg_loss: r.avg_loss,
                    created_at: r.created_at.to_rfc3339(),
                })
                .collect();

            HttpResponse::Ok().json(serde_json::json!({
                "results": response,
                "total": response.len()
            }))
        }
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": "Database error",
            "message": e.to_string()
        })),
    }
}

/// 获取单个回测结果详情
#[get("/api/backtest/results/{id}")]
pub async fn get_backtest_result(
    path: web::Path<String>,
    state: web::Data<AppState>,
) -> impl Responder {
    let backtest_id = path.into_inner();

    match state.repo.get_backtest_results(None, Some(100)).await {
        Ok(results) => {
            if let Some(result) = results.into_iter().find(|r| r.id == backtest_id) {
                match state.repo.get_backtest_trades(&backtest_id).await {
                    Ok(trades) => {
                        let trades_response: Vec<BacktestTradeResponse> = trades
                            .into_iter()
                            .map(|t| BacktestTradeResponse {
                                token_address: t.token_address,
                                chain: t.chain.display_name().to_lowercase(),
                                entry_price: t.entry_price,
                                exit_price: t.exit_price,
                                position_size: t.position_size,
                                pnl: t.pnl,
                                pnl_percent: t.pnl_percent,
                                entry_time: t.entry_time.to_rfc3339(),
                                exit_time: t.exit_time.to_rfc3339(),
                                entry_reason: t.entry_reason,
                                exit_reason: t.exit_reason,
                            })
                            .collect();

                        HttpResponse::Ok().json(serde_json::json!({
                            "result": BacktestResultResponse {
                                id: result.id,
                                strategy_name: result.strategy_name,
                                strategy_params: result.strategy_params,
                                chain: result.chain.map(|c| c.display_name().to_lowercase()),
                                start_date: result.start_date.to_rfc3339(),
                                end_date: result.end_date.to_rfc3339(),
                                initial_capital: result.initial_capital,
                                final_capital: result.final_capital,
                                total_return: result.total_return,
                                total_trades: result.total_trades,
                                winning_trades: result.winning_trades,
                                losing_trades: result.losing_trades,
                                win_rate: result.win_rate,
                                profit_factor: result.profit_factor,
                                max_drawdown: result.max_drawdown,
                                sharpe_ratio: result.sharpe_ratio,
                                sortino_ratio: result.sortino_ratio,
                                avg_trade_return: result.avg_trade_return,
                                avg_win: result.avg_win,
                                avg_loss: result.avg_loss,
                                created_at: result.created_at.to_rfc3339(),
                            },
                            "trades": trades_response
                        }))
                    }
                    Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
                        "error": "Database error",
                        "message": e.to_string()
                    })),
                }
            } else {
                HttpResponse::NotFound().json(serde_json::json!({
                    "error": "Not found",
                    "message": "Backtest result not found"
                }))
            }
        }
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": "Database error",
            "message": e.to_string()
        })),
    }
}

/// 回测交易响应
#[derive(Debug, Serialize)]
pub struct BacktestTradeResponse {
    pub token_address: String,
    pub chain: String,
    pub entry_price: f64,
    pub exit_price: f64,
    pub position_size: f64,
    pub pnl: f64,
    pub pnl_percent: f64,
    pub entry_time: String,
    pub exit_time: String,
    pub entry_reason: Option<String>,
    pub exit_reason: Option<String>,
}

/// 获取支持的策略列表
#[get("/api/backtest/strategies")]
pub async fn get_strategies() -> impl Responder {
    let strategies = vec![
        StrategyInfoResponse {
            name: "rsi_bottom".to_string(),
            display_name: "RSI抄底策略".to_string(),
            description: "当RSI低于超卖阈值时买入，高于超买阈值时卖出".to_string(),
            params: vec![
                StrategyParamResponse {
                    name: "oversold_threshold".to_string(),
                    param_type: "number".to_string(),
                    default_value: serde_json::json!(30),
                    description: "超卖阈值".to_string(),
                },
                StrategyParamResponse {
                    name: "overbought_threshold".to_string(),
                    param_type: "number".to_string(),
                    default_value: serde_json::json!(70),
                    description: "超买阈值".to_string(),
                },
                StrategyParamResponse {
                    name: "position_size_percent".to_string(),
                    param_type: "number".to_string(),
                    default_value: serde_json::json!(5),
                    description: "仓位比例 (%)".to_string(),
                },
            ],
        },
        StrategyInfoResponse {
            name: "smart_money_follow".to_string(),
            display_name: "聪明钱跟单策略".to_string(),
            description: "跟随聪明钱的买卖信号进行交易".to_string(),
            params: vec![
                StrategyParamResponse {
                    name: "min_confidence".to_string(),
                    param_type: "number".to_string(),
                    default_value: serde_json::json!(0.7),
                    description: "最小置信度".to_string(),
                },
                StrategyParamResponse {
                    name: "position_size_percent".to_string(),
                    param_type: "number".to_string(),
                    default_value: serde_json::json!(5),
                    description: "仓位比例 (%)".to_string(),
                },
            ],
        },
        StrategyInfoResponse {
            name: "new_token_snipe".to_string(),
            display_name: "新币狙击策略".to_string(),
            description: "在新代币发射时快速买入，持有一定时间后卖出".to_string(),
            params: vec![
                StrategyParamResponse {
                    name: "max_market_cap".to_string(),
                    param_type: "number".to_string(),
                    default_value: serde_json::json!(100000),
                    description: "最大市值 (USD)".to_string(),
                },
                StrategyParamResponse {
                    name: "min_liquidity".to_string(),
                    param_type: "number".to_string(),
                    default_value: serde_json::json!(10000),
                    description: "最小流动性 (USD)".to_string(),
                },
                StrategyParamResponse {
                    name: "hold_duration_hours".to_string(),
                    param_type: "number".to_string(),
                    default_value: serde_json::json!(24),
                    description: "持仓时间 (小时)".to_string(),
                },
            ],
        },
    ];

    HttpResponse::Ok().json(serde_json::json!({
        "strategies": strategies
    }))
}

/// 策略信息响应
#[derive(Debug, Serialize)]
pub struct StrategyInfoResponse {
    pub name: String,
    pub display_name: String,
    pub description: String,
    pub params: Vec<StrategyParamResponse>,
}

/// 策略参数响应
#[derive(Debug, Serialize)]
pub struct StrategyParamResponse {
    pub name: String,
    pub param_type: String,
    pub default_value: serde_json::Value,
    pub description: String,
}

async fn build_backtest_signals(
    state: &web::Data<AppState>,
    strategy: &str,
    chain: Option<Chain>,
    start_date: chrono::DateTime<chrono::Utc>,
    end_date: chrono::DateTime<chrono::Utc>,
) -> Result<Vec<BacktestSignal>, HttpResponse> {
    match strategy {
        "rsi_bottom" => {
            let technical_signals = state
                .repo
                .get_technical_signals(None, chain, Some(5000))
                .await
                .map_err(|e| {
                    HttpResponse::InternalServerError().json(serde_json::json!({
                        "error": "Database error",
                        "message": e.to_string()
                    }))
                })?;

            Ok(technical_signals
                .into_iter()
                .filter(|s| s.created_at >= start_date && s.created_at <= end_date)
                .filter_map(|s| {
                    let signal_type = match s.signal_type.as_str() {
                        "rsi_oversold_buy" => "rsi_oversold",
                        "rsi_overbought_sell" => "rsi_overbought",
                        _ => return None,
                    };

                    Some(BacktestSignal {
                        token_address: s.token_address,
                        chain: s.chain,
                        signal_type: signal_type.to_string(),
                        timestamp: s.created_at,
                        confidence: (s.confidence / 100.0).clamp(0.0, 1.0),
                        rsi_value: Some(s.rsi_value),
                        market_cap: None,
                        liquidity: None,
                    })
                })
                .collect())
        }
        "smart_money_follow" | "new_token_snipe" => {
            let target_types = if strategy == "smart_money_follow" {
                vec![SignalType::SmartMoneyBuy, SignalType::SmartMoneySell]
            } else {
                vec![SignalType::NewTokenEarlyBuy]
            };

            let signals = state
                .repo
                .get_signals(SignalFilter {
                    chain,
                    signal_types: Some(target_types),
                    limit: Some(5000),
                    ..Default::default()
                })
                .await
                .map_err(|e| {
                    HttpResponse::InternalServerError().json(serde_json::json!({
                        "error": "Database error",
                        "message": e.to_string()
                    }))
                })?;

            let mut token_cache: HashMap<(String, Chain), common::Token> = HashMap::new();
            let mut backtest_signals = Vec::new();

            for s in signals {
                if s.created_at < start_date || s.created_at > end_date {
                    continue;
                }

                let signal_type = match s.signal_type {
                    SignalType::SmartMoneyBuy => "smart_money_buy",
                    SignalType::SmartMoneySell => "smart_money_sell",
                    SignalType::NewTokenEarlyBuy => "new_token",
                    _ => continue,
                };

                let token_key = (s.token_address.clone(), s.chain);
                if !token_cache.contains_key(&token_key) {
                    if let Ok(Some(token)) = state.repo.get_token(&s.token_address, s.chain).await {
                        token_cache.insert(token_key.clone(), token);
                    }
                }

                let (market_cap, liquidity) = token_cache
                    .get(&token_key)
                    .map(|t| (Some(t.market_cap), Some(t.volume_24h)))
                    .unwrap_or((None, None));

                backtest_signals.push(BacktestSignal {
                    token_address: s.token_address,
                    chain: s.chain,
                    signal_type: signal_type.to_string(),
                    timestamp: s.created_at,
                    confidence: (s.confidence / 100.0).clamp(0.0, 1.0),
                    rsi_value: None,
                    market_cap,
                    liquidity,
                });
            }

            Ok(backtest_signals)
        }
        _ => Ok(vec![]),
    }
}

async fn load_price_data(
    state: &web::Data<AppState>,
    signals: &[BacktestSignal],
    start_date: chrono::DateTime<chrono::Utc>,
    end_date: chrono::DateTime<chrono::Utc>,
) -> Result<Vec<PriceCandle>, HttpResponse> {
    let mut token_chains = HashMap::new();
    for s in signals {
        token_chains
            .entry(s.token_address.clone())
            .or_insert(s.chain);
    }

    let mut price_data = Vec::new();

    for (token_address, chain) in token_chains {
        let history = state
            .repo
            .get_price_history(&token_address, chain, Some(5000))
            .await
            .map_err(|e| {
                HttpResponse::InternalServerError().json(serde_json::json!({
                    "error": "Database error",
                    "message": e.to_string()
                }))
            })?;

        for p in history {
            if p.timestamp < start_date || p.timestamp > end_date {
                continue;
            }

            let close = p.close_price.unwrap_or(p.price_usd);
            price_data.push(PriceCandle {
                token_address: token_address.clone(),
                chain,
                open: p.open_price.unwrap_or(close),
                high: p.high_price.unwrap_or(close),
                low: p.low_price.unwrap_or(close),
                close,
                volume: p.volume_24h,
                timestamp: p.timestamp,
            });
        }
    }

    price_data.sort_by_key(|c| c.timestamp);
    Ok(price_data)
}

fn get_param_f64(params: &serde_json::Value, key: &str, default: f64) -> f64 {
    params.get(key).and_then(|v| v.as_f64()).unwrap_or(default)
}
