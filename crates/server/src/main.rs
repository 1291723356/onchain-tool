//! 链上神器 - API 服务器

mod config;
mod error;
mod routes;
mod websocket;

use actix_web::{middleware, web, App, HttpServer};
use config::Config;
use core::{
    AddressScreener, AiSignalEngine, BscScanner, CacheManager, ChainScanner, DiscoveryEngine,
    EthScanner, GmgnService, GrokService, MonitorEngine, ScanEvent, ScannerConfig,
    SignalProcessor, SignalProcessorConfig, SolanaScanner, TokenAnalyzer, TrendingAnalyzer,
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
    pub cache: Arc<CacheManager>,
    pub signal_processor: Arc<SignalProcessor>,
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

    // 初始化引擎
    let address_screener = Arc::new(AddressScreener::new(gmgn.clone(), repo.clone()));
    let token_analyzer = Arc::new(TokenAnalyzer::new(gmgn.clone(), grok.clone(), repo.clone()));
    let trending_analyzer = Arc::new(TrendingAnalyzer::new(gmgn.clone()));
    let discovery_engine = Arc::new(DiscoveryEngine::new(gmgn.clone()));

    // 初始化 AI 信号引擎
    let signal_engine = Arc::new(AiSignalEngine::new(gmgn.clone(), grok.clone()));

    // 初始化监控引擎
    let (monitor, _signal_rx) = MonitorEngine::new(signal_engine, repo.clone());
    let monitor = Arc::new(monitor);

    // 初始化信号处理器
    let (signal_processor, mut signal_rx) =
        SignalProcessor::new(gmgn.clone(), repo.clone(), SignalProcessorConfig::default());
    let signal_processor = Arc::new(signal_processor);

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
    info!("Loaded {} smart money addresses", smart_money_addresses.len());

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

    // 启动 Solana 扫描器 (如果配置了)
    if let Some(ref sol_ws_url) = config.solana_ws_url {
        let sol_config = ScannerConfig {
            ws_url: sol_ws_url.clone(),
            http_url: config.solana_http_url.clone().unwrap_or_default(),
            api_key: None,
            smart_money_addresses: smart_money_addresses.clone(),
            ..Default::default()
        };

        let sol_scanner = Arc::new(SolanaScanner::new(sol_config));
        let scanner_clone = sol_scanner.clone();
        let event_tx = scan_event_tx.clone();

        tokio::spawn(async move {
            info!("Starting Solana scanner...");
            if let Err(e) = scanner_clone.start(event_tx).await {
                error!("Solana scanner error: {}", e);
            }
        });
    }

    // 创建应用状态
    let app_state = web::Data::new(AppState {
        repo: repo.clone(),
        address_screener: address_screener.clone(),
        token_analyzer: token_analyzer.clone(),
        trending_analyzer: trending_analyzer.clone(),
        discovery_engine: discovery_engine.clone(),
        monitor: monitor.clone(),
        cache: cache.clone(),
        signal_processor: signal_processor.clone(),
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
                    .add(("Access-Control-Allow-Headers", "Content-Type, Authorization")),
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
