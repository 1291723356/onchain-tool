//! 链上神器 - API 服务器

mod config;
mod error;
mod routes;
mod websocket;

use actix_web::{middleware, web, App, HttpServer};
use config::Config;
use core::{
    algorithms::TechnicalPricePoint as PricePoint, AddressScreener, AiSignalEngine, BscScanner,
    CacheManager, ChainScanner, DataAggregator, DataAggregatorConfig, DexAggregator,
    DiscoveryEngine, EthScanner, GmgnService, GrokService, MonitorEngine, ScanEvent, ScannerConfig,
    SignalProcessor, SignalProcessorConfig, TechnicalSignalConfig, TechnicalSignalEngine,
    TokenAnalyzer, TrendingAnalyzer,
};
use db::Repository;
use std::collections::HashSet;
use std::sync::Arc;
use tokio::sync::broadcast;
use tracing::{error, info, Level};
use tracing_subscriber::FmtSubscriber;

/// 应用状态
pub struct AppState {
    pub repo: Arc<Repository>,
    pub address_screener: Arc<AddressScreener>,
    pub token_analyzer: Arc<TokenAnalyzer>,
    pub trending_analyzer: Arc<TrendingAnalyzer>,
    pub discovery_engine: Arc<DiscoveryEngine>,
    pub monitor: Arc<MonitorEngine>,
    pub dex_aggregator: Arc<DexAggregator>,
    pub cache: Arc<CacheManager>,
    pub signal_processor: Arc<SignalProcessor>,
    pub technical_engine: Arc<TechnicalSignalEngine>,
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // 加载环境变量
    dotenvy::dotenv().ok();

    // 初始化日志
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .with_target(true)
        .with_thread_ids(false)
        .with_file(false)
        .with_line_number(false)
        .finish();
    tracing::subscriber::set_global_default(subscriber).expect("Failed to set subscriber");

    // 加载配置
    let config = Config::from_env();
    info!("Starting 链上神器 server on {}", config.server_addr());

    // 创建数据目录
    std::fs::create_dir_all("data").ok();

    // 初始化数据库
    let pool = db::create_pool(&config.database_url)
        .await
        .expect("Failed to create database pool");
    db::init_schema(&pool)
        .await
        .expect("Failed to initialize database schema");

    let repo = Arc::new(Repository::new(pool));

    // 初始化服务
    let gmgn = Arc::new(GmgnService::new(
        config.gmgn_api_base_url.clone(),
        config.gmgn_api_key.clone(),
    ));

    let grok = config.grok_api_key.as_ref().map(|key| {
        Arc::new(GrokService::new(
            config.grok_api_base_url.clone(),
            key.clone(),
        ))
    });

    // 初始化缓存
    let cache = Arc::new(CacheManager::new(
        config.cache_ttl_addresses,
        config.cache_ttl_tokens,
        config.cache_ttl_trending,
    ));

    // 初始化 DEX 聚合器
    let dex_aggregator = Arc::new(DexAggregator::new(
        std::env::var("OKX_API_KEY").ok().filter(|s| !s.is_empty()),
        std::env::var("OKX_SECRET_KEY")
            .ok()
            .filter(|s| !s.is_empty()),
        std::env::var("OKX_PASSPHRASE")
            .ok()
            .filter(|s| !s.is_empty()),
        std::env::var("ONEINCH_API_KEY")
            .ok()
            .filter(|s| !s.is_empty()),
    ));

    // 初始化数据聚合器
    let data_aggregator =
        Arc::new(DataAggregator::new(DataAggregatorConfig::default()).with_gmgn(gmgn.clone()));

    // 初始化引擎
    let address_screener = Arc::new(AddressScreener::new(data_aggregator.clone(), repo.clone()));
    let token_analyzer = Arc::new(TokenAnalyzer::new(
        data_aggregator.clone(),
        grok.clone(),
        repo.clone(),
    ));
    let trending_analyzer = Arc::new(TrendingAnalyzer::new());
    let discovery_engine = Arc::new(DiscoveryEngine::new());

    // 初始化 AI 信号引擎
    let signal_engine = Arc::new(AiSignalEngine::new(data_aggregator.clone(), grok.clone()));

    // 初始化监控引擎
    let (monitor, _signal_rx) = MonitorEngine::new(signal_engine, repo.clone());
    let monitor = Arc::new(monitor);

    // 初始化信号处理器
    let (signal_processor, _signal_rx) = SignalProcessor::new(
        data_aggregator.clone(),
        repo.clone(),
        SignalProcessorConfig::default(),
    );
    let signal_processor = Arc::new(signal_processor);

    // 初始化技术信号引擎 (RSI + 庄家检测 + 聪明钱发现)
    let technical_config = TechnicalSignalConfig {
        rsi_period: config.rsi_period.unwrap_or(14) as usize,
        rsi_overbought: config.rsi_overbought.unwrap_or(70.0),
        rsi_oversold: config.rsi_oversold.unwrap_or(30.0),
        mm_time_window_seconds: config.mm_time_window_seconds.unwrap_or(300),
        mm_min_coordinated_wallets: config.mm_min_coordinated_wallets.unwrap_or(3),
        sm_lookback_hours: config.sm_lookback_hours.unwrap_or(168),
        sm_min_early_buys: config.sm_min_early_buys.unwrap_or(3),
    };
    let technical_engine = Arc::new(TechnicalSignalEngine::new(technical_config));
    info!("Technical signal engine initialized (RSI + Market Maker + Smart Money Discovery)");

    // 创建扫描事件通道
    let (scan_event_tx, mut scan_event_rx) = broadcast::channel::<ScanEvent>(10000);

    // 创建 WebSocket 信号广播通道
    let (ws_signal_tx, _) = broadcast::channel::<common::WsMessage>(1000);
    let ws_signal_tx = Arc::new(ws_signal_tx);

    // 启动信号处理任务
    let processor_clone = signal_processor.clone();
    let ws_tx_clone = ws_signal_tx.clone();
    tokio::spawn(async move {
        info!("Signal processor started");
        loop {
            match scan_event_rx.recv().await {
                Ok(event) => {
                    if let Some(signal) = processor_clone.process_event(event).await {
                        // 广播到 WebSocket
                        let _ = ws_tx_clone.send(common::WsMessage::NewSignal(signal));
                    }
                }
                Err(broadcast::error::RecvError::Lagged(n)) => {
                    error!("Signal processor lagged {} events", n);
                }
                Err(broadcast::error::RecvError::Closed) => {
                    break;
                }
            }
        }
    });

    // 加载聪明钱地址
    let smart_money_addresses = load_smart_money_addresses(&repo).await;
    info!(
        "Loaded {} smart money addresses",
        smart_money_addresses.len()
    );

    // 启动 BSC 扫描器
    if let Some(ref bsc_ws_url) = config.bsc_ws_url {
        let bsc_config = ScannerConfig {
            ws_url: bsc_ws_url.clone(),
            http_url: config.bsc_http_url.clone().unwrap_or_default(),
            api_key: config.bsc_api_key.clone(),
            smart_money_addresses: smart_money_addresses.clone(),
            min_large_tx_usd: config.min_large_tx_usd,
            min_smart_money_tx_usd: config.min_smart_money_tx_usd,
            early_buy_window_minutes: 30,
            multi_buy_window_seconds: 300,
            multi_buy_min_count: 3,
            watch_new_pairs: true,
            watch_liquidity: true,
            reconnect_delay_secs: 5,
        };

        let bsc_scanner = Arc::new(BscScanner::new(bsc_config));
        let scanner_clone = bsc_scanner.clone();
        let event_tx = scan_event_tx.clone();

        tokio::spawn(async move {
            info!("Starting BSC scanner...");
            if let Err(e) = scanner_clone.start(event_tx).await {
                error!("BSC scanner error: {}", e);
            }
        });
    } else {
        info!("BSC scanner not configured (BSC_WS_URL not set)");
    }

    // 启动 Ethereum 扫描器 (如果配置了)
    if let Some(ref eth_ws_url) = config.eth_ws_url {
        let eth_config = ScannerConfig {
            ws_url: eth_ws_url.clone(),
            http_url: config.eth_http_url.clone().unwrap_or_default(),
            api_key: config.eth_api_key.clone(),
            smart_money_addresses: smart_money_addresses.clone(),
            ..Default::default()
        };

        let eth_scanner = Arc::new(EthScanner::new(eth_config));
        let scanner_clone = eth_scanner.clone();
        let event_tx = scan_event_tx.clone();

        tokio::spawn(async move {
            info!("Starting Ethereum scanner...");
            if let Err(e) = scanner_clone.start(event_tx).await {
                error!("Ethereum scanner error: {}", e);
            }
        });
    }

    // 启动 Solana 扫描器 (如果配置了) - 暂时禁用，需要 OpenSSL
    if config.solana_ws_url.is_some() {
        info!("Solana scanner configured but disabled (requires OpenSSL)");
    }

    // 创建应用状态
    let app_state = web::Data::new(AppState {
        repo: repo.clone(),
        address_screener: address_screener.clone(),
        token_analyzer: token_analyzer.clone(),
        trending_analyzer: trending_analyzer.clone(),
        discovery_engine: discovery_engine.clone(),
        monitor: monitor.clone(),
        dex_aggregator: dex_aggregator.clone(),
        cache: cache.clone(),
        signal_processor: signal_processor.clone(),
        technical_engine: technical_engine.clone(),
    });

    // 启动技术信号处理任务 (定时获取热门代币价格并生成信号)
    let tech_engine_clone = technical_engine.clone();
    let trending_clone = trending_analyzer.clone();
    let ws_tx_tech = ws_signal_tx.clone();
    let repo_tech = repo.clone();
    tokio::spawn(async move {
        info!("Technical signal processor started");
        let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(60)); // 每分钟检查

        loop {
            interval.tick().await;

            // 获取热门代币并分析
            for chain in [common::Chain::Solana, common::Chain::Bsc] {
                if let Ok(trending) = trending_clone.get_trending_tokens(chain, 20).await {
                    for token in trending {
                        let addr = &token.token.address;
                        let symbol = &token.token.symbol;

                        // 添加价格数据
                        let price_point = PricePoint {
                            price: token.token.price_usd,
                            volume: token.token.volume_24h,
                            open: token.token.price_usd * 0.99,
                            close: token.token.price_usd,
                            high: token.token.price_usd * 1.02,
                            low: token.token.price_usd * 0.98,
                        };
                        tech_engine_clone.add_price_data(addr, price_point).await;

                        // 生成 RSI 信号
                        let rsi_signals = tech_engine_clone
                            .generate_technical_signals(addr, symbol, chain)
                            .await;

                        for signal in rsi_signals {
                            info!(
                                "RSI Signal: {} - {} (strength: {:?})",
                                signal.token_symbol, signal.description, signal.strength
                            );

                            // 保存到数据库
                            let _ = repo_tech.save_signal(&signal).await;

                            // 推送到 WebSocket
                            let _ = ws_tx_tech.send(common::WsMessage::NewSignal(signal));
                        }

                        // 生成庄家检测信号
                        let mm_signals = tech_engine_clone
                            .generate_market_maker_signals(addr, symbol, chain)
                            .await;

                        for signal in mm_signals {
                            info!(
                                "Market Maker Signal: {} - {} (strength: {:?})",
                                signal.token_symbol, signal.description, signal.strength
                            );
                            let _ = repo_tech.save_signal(&signal).await;
                            let _ = ws_tx_tech.send(common::WsMessage::NewSignal(signal));
                        }
                    }
                }
            }
        }
    });

    // 启动聪明钱发现任务 (每小时运行一次)
    let tech_engine_sm = technical_engine.clone();
    let repo_sm = repo.clone();
    let ws_tx_sm = ws_signal_tx.clone();
    let smart_money_list = smart_money_addresses.clone();
    tokio::spawn(async move {
        info!("Smart money discovery task started");
        let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(3600)); // 每小时

        loop {
            interval.tick().await;

            // 从数据库获取最近的交易记录 (使用已知的聪明钱地址)
            let mut all_trades: Vec<db::WalletTrade> = Vec::new();
            for addr in smart_money_list.iter().take(10) {
                if let Ok(trades) = repo_sm.get_wallet_trades(addr, None, Some(100)).await {
                    all_trades.extend(trades);
                }
            }

            if !all_trades.is_empty() {
                // 转换为聪明钱发现所需的格式
                let wallet_trades: Vec<core::SmartMoneyWalletTrade> = all_trades
                    .iter()
                    .map(|t| core::SmartMoneyWalletTrade {
                        wallet_address: t.wallet_address.clone(),
                        token_address: t.token_address.clone(),
                        chain: t.chain,
                        is_buy: t.is_buy,
                        amount: t.amount,
                        price: t.price_usd,
                        value_usd: t.value_usd,
                        timestamp: t.timestamp,
                    })
                    .collect();

                // 获取代币峰值价格 (简化处理)
                let peak_prices = std::collections::HashMap::new();

                // 发现新的聪明钱候选
                let smart_money_vec: Vec<String> = smart_money_list.iter().cloned().collect();
                let candidates = tech_engine_sm.discover_smart_money(
                    &wallet_trades,
                    &smart_money_vec,
                    &peak_prices,
                );

                // 生成信号并保存
                let signals = tech_engine_sm.generate_smart_money_discovery_signals(&candidates);
                for signal in signals {
                    info!(
                        "Smart Money Discovery: {} - {}",
                        signal.token_address, signal.description
                    );
                    let _ = repo_sm.save_signal(&signal).await;
                    let _ = ws_tx_sm.send(common::WsMessage::NewSignal(signal));
                }

                // 保存候选到数据库
                for candidate in candidates {
                    if candidate.confidence >= 60.0 {
                        let record = db::SmartMoneyCandidateRecord {
                            id: uuid::Uuid::new_v4().to_string(),
                            address: candidate.address,
                            chain: candidate.chain,
                            early_buy_count: candidate.early_buy_count,
                            success_rate: candidate.success_rate,
                            avg_profit: candidate.avg_profit,
                            confidence: candidate.confidence,
                            status: "candidate".to_string(),
                            discovered_at: chrono::Utc::now(),
                            verified_at: None,
                            promoted_at: None,
                        };
                        let _ = repo_sm.save_smart_money_candidate(&record).await;
                    }
                }

                info!("Smart money discovery completed");
            }
        }
    });

    let server_addr = config.server_addr();

    // 启动 HTTP 服务器
    HttpServer::new(move || {
        App::new()
            .app_data(app_state.clone())
            .app_data(web::Data::new(ws_signal_tx.clone()))
            // 中间件
            .wrap(middleware::Logger::default())
            .wrap(middleware::Compress::default())
            .wrap(
                middleware::DefaultHeaders::new()
                    .add(("Access-Control-Allow-Origin", "*"))
                    .add((
                        "Access-Control-Allow-Methods",
                        "GET, POST, PUT, DELETE, OPTIONS",
                    ))
                    .add((
                        "Access-Control-Allow-Headers",
                        "Content-Type, Authorization",
                    )),
            )
            // API 路由
            .configure(routes::configure_routes)
            // WebSocket 路由
            .route("/ws/signals", web::get().to(websocket::ws_handler))
            // 健康检查
            .route("/health", web::get().to(health_check))
            // 静态文件 (前端)
            .service(
                actix_files::Files::new("/", "./static")
                    .index_file("index.html")
                    .prefer_utf8(true),
            )
    })
    .bind(&server_addr)?
    .run()
    .await
}

/// 健康检查端点
async fn health_check(state: web::Data<AppState>) -> actix_web::HttpResponse {
    let addresses = state.repo.count_addresses().await.unwrap_or(0);
    let tokens = state.repo.count_tokens().await.unwrap_or(0);
    let signals = state.repo.count_signals().await.unwrap_or(0);

    actix_web::HttpResponse::Ok().json(serde_json::json!({
        "status": "healthy",
        "version": env!("CARGO_PKG_VERSION"),
        "stats": {
            "addresses": addresses,
            "tokens": tokens,
            "signals": signals
        }
    }))
}

/// 从数据库加载聪明钱地址
async fn load_smart_money_addresses(repo: &Repository) -> HashSet<String> {
    let filter = common::AddressFilter {
        min_score: Some(70.0), // A 级以上
        ..Default::default()
    };

    match repo.get_addresses(filter).await {
        Ok(addresses) => addresses
            .into_iter()
            .map(|a| a.address.to_lowercase())
            .collect(),
        Err(e) => {
            error!("Failed to load smart money addresses: {}", e);
            HashSet::new()
        }
    }
}
