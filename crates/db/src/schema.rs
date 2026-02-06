//! 数据库 Schema 定义和初始化

use sqlx::{sqlite::SqlitePoolOptions, Pool, Sqlite};
use std::path::Path;
use tracing::info;

/// 创建数据库连接池
pub async fn create_pool(database_url: &str) -> Result<Pool<Sqlite>, sqlx::Error> {
    // 确保数据目录存在
    if let Some(path) = database_url.strip_prefix("sqlite:") {
        if let Some(parent) = Path::new(path).parent() {
            std::fs::create_dir_all(parent).ok();
        }
    }

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(database_url)
        .await?;

    info!("数据库连接池创建成功");
    Ok(pool)
}

/// 初始化数据库表结构
pub async fn init_schema(pool: &Pool<Sqlite>) -> Result<(), sqlx::Error> {
    // 创建地址表
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS addresses (
            id TEXT PRIMARY KEY,
            address TEXT NOT NULL UNIQUE,
            chain TEXT NOT NULL,
            label TEXT,
            tags TEXT NOT NULL DEFAULT '[]',
            score REAL NOT NULL DEFAULT 0,
            grade TEXT NOT NULL DEFAULT 'D',
            total_trades INTEGER NOT NULL DEFAULT 0,
            winning_trades INTEGER NOT NULL DEFAULT 0,
            win_rate REAL NOT NULL DEFAULT 0,
            total_pnl REAL NOT NULL DEFAULT 0,
            realized_pnl REAL NOT NULL DEFAULT 0,
            unrealized_pnl REAL NOT NULL DEFAULT 0,
            avg_holding_time REAL NOT NULL DEFAULT 0,
            max_profit REAL NOT NULL DEFAULT 0,
            max_loss REAL NOT NULL DEFAULT 0,
            pnl_7d REAL NOT NULL DEFAULT 0,
            pnl_30d REAL NOT NULL DEFAULT 0,
            active_tokens INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        )
        "#,
    )
    .execute(pool)
    .await?;

    // 创建代币表
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS tokens (
            address TEXT NOT NULL,
            chain TEXT NOT NULL,
            symbol TEXT NOT NULL,
            name TEXT NOT NULL,
            decimals INTEGER NOT NULL DEFAULT 18,
            total_supply REAL NOT NULL DEFAULT 0,
            price_usd REAL NOT NULL DEFAULT 0,
            market_cap REAL NOT NULL DEFAULT 0,
            volume_24h REAL NOT NULL DEFAULT 0,
            price_change_24h REAL NOT NULL DEFAULT 0,
            holders INTEGER NOT NULL DEFAULT 0,
            risk_score REAL NOT NULL DEFAULT 0,
            risk_level TEXT NOT NULL DEFAULT 'Safe',
            risk_factors TEXT NOT NULL DEFAULT '[]',
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            PRIMARY KEY (address, chain)
        )
        "#,
    )
    .execute(pool)
    .await?;

    // 创建信号表
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS signals (
            id TEXT PRIMARY KEY,
            signal_type TEXT NOT NULL,
            strength TEXT NOT NULL,
            chain TEXT NOT NULL,
            token_address TEXT NOT NULL,
            token_symbol TEXT NOT NULL,
            wallet_address TEXT,
            wallet_grade TEXT,
            tx_hash TEXT,
            amount_usd REAL NOT NULL DEFAULT 0,
            price_at_signal REAL NOT NULL DEFAULT 0,
            description TEXT NOT NULL,
            ai_analysis TEXT,
            confidence REAL NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL,
            is_read INTEGER NOT NULL DEFAULT 0
        )
        "#,
    )
    .execute(pool)
    .await?;

    // 创建监控列表表
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS watchlist (
            id TEXT PRIMARY KEY,
            item_type TEXT NOT NULL,
            item_address TEXT NOT NULL,
            chain TEXT NOT NULL,
            label TEXT,
            notify_on_trade INTEGER NOT NULL DEFAULT 1,
            notify_on_large_tx INTEGER NOT NULL DEFAULT 1,
            min_amount_usd REAL NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL,
            UNIQUE(item_type, item_address, chain)
        )
        "#,
    )
    .execute(pool)
    .await?;

    // 创建交易记录表
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS trades (
            id TEXT PRIMARY KEY,
            tx_hash TEXT NOT NULL,
            token_address TEXT NOT NULL,
            chain TEXT NOT NULL,
            trade_type TEXT NOT NULL,
            amount REAL NOT NULL,
            price_usd REAL NOT NULL,
            value_usd REAL NOT NULL,
            wallet_address TEXT NOT NULL,
            timestamp TEXT NOT NULL,
            UNIQUE(tx_hash, token_address, wallet_address)
        )
        "#,
    )
    .execute(pool)
    .await?;

    // 创建索引
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_addresses_chain ON addresses(chain)")
        .execute(pool)
        .await?;
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_addresses_score ON addresses(score DESC)")
        .execute(pool)
        .await?;
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_addresses_grade ON addresses(grade)")
        .execute(pool)
        .await?;
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_tokens_chain ON tokens(chain)")
        .execute(pool)
        .await?;
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_signals_created_at ON signals(created_at DESC)")
        .execute(pool)
        .await?;
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_signals_chain ON signals(chain)")
        .execute(pool)
        .await?;
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_trades_wallet ON trades(wallet_address)")
        .execute(pool)
        .await?;
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_trades_token ON trades(token_address)")
        .execute(pool)
        .await?;

    // 创建钱包交易记录表 (用于PnL计算)
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS wallet_trades (
            id TEXT PRIMARY KEY,
            wallet_address TEXT NOT NULL,
            token_address TEXT NOT NULL,
            chain TEXT NOT NULL,
            is_buy INTEGER NOT NULL,
            amount REAL NOT NULL,
            price_usd REAL NOT NULL,
            value_usd REAL NOT NULL,
            tx_hash TEXT NOT NULL,
            block_number INTEGER NOT NULL,
            timestamp TEXT NOT NULL,
            UNIQUE(tx_hash, wallet_address)
        )
        "#,
    )
    .execute(pool)
    .await?;

    // 创建钱包交易索引
    sqlx::query(
        "CREATE INDEX IF NOT EXISTS idx_wallet_trades_wallet ON wallet_trades(wallet_address)",
    )
    .execute(pool)
    .await?;
    sqlx::query(
        "CREATE INDEX IF NOT EXISTS idx_wallet_trades_token ON wallet_trades(token_address)",
    )
    .execute(pool)
    .await?;
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_wallet_trades_chain ON wallet_trades(chain)")
        .execute(pool)
        .await?;
    sqlx::query(
        "CREATE INDEX IF NOT EXISTS idx_wallet_trades_timestamp ON wallet_trades(timestamp DESC)",
    )
    .execute(pool)
    .await?;

    // 创建技术信号表 (v4.0 新增)
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS technical_signals (
            id TEXT PRIMARY KEY,
            chain TEXT NOT NULL,
            token_address TEXT NOT NULL,
            signal_type TEXT NOT NULL,
            rsi_value REAL NOT NULL,
            volume_change REAL,
            price_change REAL,
            strength TEXT NOT NULL,
            confidence REAL NOT NULL,
            created_at TEXT NOT NULL,
            UNIQUE(token_address, chain, signal_type, created_at)
        )
        "#,
    )
    .execute(pool)
    .await?;

    // 创建庄家检测记录表 (v4.0 新增)
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS market_maker_detections (
            id TEXT PRIMARY KEY,
            chain TEXT NOT NULL,
            token_address TEXT NOT NULL,
            pattern_type TEXT NOT NULL,
            severity TEXT NOT NULL,
            involved_wallets TEXT NOT NULL,
            evidence TEXT NOT NULL,
            confidence REAL NOT NULL,
            detected_at TEXT NOT NULL,
            UNIQUE(token_address, chain, pattern_type, detected_at)
        )
        "#,
    )
    .execute(pool)
    .await?;

    // 创建聪明钱候选表 (v4.0 新增)
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS smart_money_candidates (
            id TEXT PRIMARY KEY,
            address TEXT NOT NULL UNIQUE,
            chain TEXT NOT NULL,
            early_buy_count INTEGER NOT NULL DEFAULT 0,
            success_rate REAL NOT NULL DEFAULT 0,
            avg_profit REAL NOT NULL DEFAULT 0,
            confidence REAL NOT NULL DEFAULT 0,
            status TEXT NOT NULL DEFAULT 'candidate',
            discovered_at TEXT NOT NULL,
            verified_at TEXT,
            promoted_at TEXT
        )
        "#,
    )
    .execute(pool)
    .await?;

    // 创建价格历史表 (v4.0 新增)
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS price_history (
            id TEXT PRIMARY KEY,
            chain TEXT NOT NULL,
            token_address TEXT NOT NULL,
            price_usd REAL NOT NULL,
            volume_24h REAL NOT NULL,
            market_cap REAL,
            open_price REAL,
            close_price REAL,
            high_price REAL,
            low_price REAL,
            timestamp TEXT NOT NULL,
            UNIQUE(token_address, chain, timestamp)
        )
        "#,
    )
    .execute(pool)
    .await?;

    // 创建新表的索引 (v4.0 新增)
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_technical_signals_token ON technical_signals(token_address, chain)")
        .execute(pool)
        .await?;
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_technical_signals_created ON technical_signals(created_at DESC)")
        .execute(pool)
        .await?;
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_market_maker_token ON market_maker_detections(token_address, chain)")
        .execute(pool)
        .await?;
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_market_maker_detected ON market_maker_detections(detected_at DESC)")
        .execute(pool)
        .await?;
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_smart_money_candidates_status ON smart_money_candidates(status)")
        .execute(pool)
        .await?;
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_smart_money_candidates_confidence ON smart_money_candidates(confidence DESC)")
        .execute(pool)
        .await?;
    sqlx::query(
        "CREATE INDEX IF NOT EXISTS idx_price_history_token ON price_history(token_address, chain)",
    )
    .execute(pool)
    .await?;
    sqlx::query(
        "CREATE INDEX IF NOT EXISTS idx_price_history_timestamp ON price_history(timestamp DESC)",
    )
    .execute(pool)
    .await?;

    // ==================== v5.0 新增表 ====================

    // 流动性池表
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS liquidity_pools (
            id TEXT PRIMARY KEY,
            chain TEXT NOT NULL,
            token_address TEXT NOT NULL,
            pair_address TEXT NOT NULL,
            dex TEXT NOT NULL,
            base_token TEXT NOT NULL,
            quote_token TEXT NOT NULL,
            base_reserve REAL NOT NULL DEFAULT 0,
            quote_reserve REAL NOT NULL DEFAULT 0,
            total_liquidity_usd REAL NOT NULL DEFAULT 0,
            price_usd REAL NOT NULL DEFAULT 0,
            health_score REAL NOT NULL DEFAULT 0,
            maker_cost_estimate REAL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            UNIQUE(pair_address, chain)
        )
        "#,
    )
    .execute(pool)
    .await?;

    // 流动性历史表
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS liquidity_history (
            id TEXT PRIMARY KEY,
            pool_id TEXT NOT NULL,
            chain TEXT NOT NULL,
            event_type TEXT NOT NULL,
            amount_usd REAL NOT NULL,
            base_amount REAL NOT NULL,
            quote_amount REAL NOT NULL,
            liquidity_before REAL NOT NULL,
            liquidity_after REAL NOT NULL,
            tx_hash TEXT,
            wallet_address TEXT,
            timestamp TEXT NOT NULL,
            FOREIGN KEY (pool_id) REFERENCES liquidity_pools(id)
        )
        "#,
    )
    .execute(pool)
    .await?;

    // 隐世聪明钱表
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS hidden_smart_money (
            id TEXT PRIMARY KEY,
            address TEXT NOT NULL,
            chain TEXT NOT NULL,
            source_address TEXT NOT NULL,
            correlation_count INTEGER NOT NULL DEFAULT 0,
            correlation_rate REAL NOT NULL DEFAULT 0,
            avg_profit REAL NOT NULL DEFAULT 0,
            win_rate REAL NOT NULL DEFAULT 0,
            confidence REAL NOT NULL DEFAULT 0,
            status TEXT NOT NULL DEFAULT 'candidate',
            discovered_at TEXT NOT NULL,
            verified_at TEXT,
            UNIQUE(address, chain, source_address)
        )
        "#,
    )
    .execute(pool)
    .await?;

    // DEV信誉表
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS deployer_reputation (
            id TEXT PRIMARY KEY,
            address TEXT NOT NULL,
            chain TEXT NOT NULL,
            total_deployments INTEGER NOT NULL DEFAULT 0,
            successful_tokens INTEGER NOT NULL DEFAULT 0,
            rugged_tokens INTEGER NOT NULL DEFAULT 0,
            success_rate REAL NOT NULL DEFAULT 0,
            rug_rate REAL NOT NULL DEFAULT 0,
            reputation_score REAL NOT NULL DEFAULT 0,
            dev_type TEXT NOT NULL DEFAULT 'new',
            is_blacklisted INTEGER NOT NULL DEFAULT 0,
            is_whitelisted INTEGER NOT NULL DEFAULT 0,
            first_deployment_at TEXT,
            last_deployment_at TEXT,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            UNIQUE(address, chain)
        )
        "#,
    )
    .execute(pool)
    .await?;

    // DEV部署的代币表
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS deployer_tokens (
            id TEXT PRIMARY KEY,
            deployer_address TEXT NOT NULL,
            token_address TEXT NOT NULL,
            chain TEXT NOT NULL,
            token_symbol TEXT,
            token_name TEXT,
            max_market_cap REAL NOT NULL DEFAULT 0,
            current_market_cap REAL NOT NULL DEFAULT 0,
            is_rugged INTEGER NOT NULL DEFAULT 0,
            rug_type TEXT,
            deployed_at TEXT NOT NULL,
            rugged_at TEXT,
            UNIQUE(token_address, chain)
        )
        "#,
    )
    .execute(pool)
    .await?;

    // 筹码分布表
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS chips_distribution (
            id TEXT PRIMARY KEY,
            chain TEXT NOT NULL,
            token_address TEXT NOT NULL,
            total_holders INTEGER NOT NULL DEFAULT 0,
            top1_percent REAL NOT NULL DEFAULT 0,
            top5_percent REAL NOT NULL DEFAULT 0,
            top10_percent REAL NOT NULL DEFAULT 0,
            top20_percent REAL NOT NULL DEFAULT 0,
            top50_percent REAL NOT NULL DEFAULT 0,
            dev_holding_percent REAL NOT NULL DEFAULT 0,
            sniper_holding_percent REAL NOT NULL DEFAULT 0,
            smart_money_holding_percent REAL NOT NULL DEFAULT 0,
            concentration_score REAL NOT NULL DEFAULT 0,
            updated_at TEXT NOT NULL,
            UNIQUE(token_address, chain)
        )
        "#,
    )
    .execute(pool)
    .await?;

    // 钱包集群表
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS wallet_clusters (
            id TEXT PRIMARY KEY,
            chain TEXT NOT NULL,
            token_address TEXT NOT NULL,
            cluster_id TEXT NOT NULL,
            wallet_addresses TEXT NOT NULL,
            total_holding_percent REAL NOT NULL DEFAULT 0,
            cluster_type TEXT NOT NULL,
            confidence REAL NOT NULL DEFAULT 0,
            detected_at TEXT NOT NULL,
            UNIQUE(token_address, chain, cluster_id)
        )
        "#,
    )
    .execute(pool)
    .await?;

    // 回测结果表
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS backtest_results (
            id TEXT PRIMARY KEY,
            strategy_name TEXT NOT NULL,
            strategy_params TEXT NOT NULL,
            chain TEXT,
            start_date TEXT NOT NULL,
            end_date TEXT NOT NULL,
            initial_capital REAL NOT NULL,
            final_capital REAL NOT NULL,
            total_return REAL NOT NULL,
            total_trades INTEGER NOT NULL DEFAULT 0,
            winning_trades INTEGER NOT NULL DEFAULT 0,
            losing_trades INTEGER NOT NULL DEFAULT 0,
            win_rate REAL NOT NULL DEFAULT 0,
            profit_factor REAL NOT NULL DEFAULT 0,
            max_drawdown REAL NOT NULL DEFAULT 0,
            sharpe_ratio REAL,
            sortino_ratio REAL,
            avg_trade_return REAL NOT NULL DEFAULT 0,
            avg_win REAL NOT NULL DEFAULT 0,
            avg_loss REAL NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL
        )
        "#,
    )
    .execute(pool)
    .await?;

    // 回测交易记录表
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS backtest_trades (
            id TEXT PRIMARY KEY,
            backtest_id TEXT NOT NULL,
            token_address TEXT NOT NULL,
            chain TEXT NOT NULL,
            entry_price REAL NOT NULL,
            exit_price REAL NOT NULL,
            position_size REAL NOT NULL,
            pnl REAL NOT NULL,
            pnl_percent REAL NOT NULL,
            entry_time TEXT NOT NULL,
            exit_time TEXT NOT NULL,
            entry_reason TEXT,
            exit_reason TEXT,
            FOREIGN KEY (backtest_id) REFERENCES backtest_results(id)
        )
        "#,
    )
    .execute(pool)
    .await?;

    // ==================== v6.0 新增表 (Phase 19-20) ====================

    // 安全边际评分表 (Phase 20)
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS safety_margin_scores (
            id TEXT PRIMARY KEY,
            chain TEXT NOT NULL,
            token_address TEXT NOT NULL,
            current_price REAL NOT NULL,
            maker_cost_price REAL,
            chips_concentration_score REAL NOT NULL DEFAULT 0,
            liquidity_depth_score REAL NOT NULL DEFAULT 0,
            dev_reputation_score REAL NOT NULL DEFAULT 0,
            safety_margin_score REAL NOT NULL DEFAULT 0,
            safety_level TEXT NOT NULL DEFAULT 'Medium',
            buy_advice TEXT NOT NULL DEFAULT 'Risky',
            price_to_cost_ratio REAL,
            advice_reason TEXT,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            UNIQUE(token_address, chain)
        )
        "#,
    )
    .execute(pool)
    .await?;

    // 注意力指标表 (Phase 19)
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS attention_metrics (
            id TEXT PRIMARY KEY,
            chain TEXT NOT NULL,
            token_address TEXT NOT NULL,
            internal_query_count INTEGER NOT NULL DEFAULT 0,
            internal_query_score REAL NOT NULL DEFAULT 0,
            social_mentions INTEGER NOT NULL DEFAULT 0,
            social_sentiment REAL NOT NULL DEFAULT 0,
            social_score REAL NOT NULL DEFAULT 0,
            narrative_type TEXT,
            narrative_score REAL NOT NULL DEFAULT 0,
            narrative_analysis TEXT,
            total_attention_score REAL NOT NULL DEFAULT 0,
            attention_trend TEXT NOT NULL DEFAULT 'Stable',
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            UNIQUE(token_address, chain)
        )
        "#,
    )
    .execute(pool)
    .await?;

    // 注意力历史表 (Phase 19)
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS attention_history (
            id TEXT PRIMARY KEY,
            chain TEXT NOT NULL,
            token_address TEXT NOT NULL,
            attention_score REAL NOT NULL,
            internal_score REAL NOT NULL,
            social_score REAL NOT NULL,
            narrative_score REAL NOT NULL,
            timestamp TEXT NOT NULL
        )
        "#,
    )
    .execute(pool)
    .await?;

    // v6.0 新增索引
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_safety_margin_token ON safety_margin_scores(token_address, chain)")
        .execute(pool)
        .await?;
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_safety_margin_score ON safety_margin_scores(safety_margin_score DESC)")
        .execute(pool)
        .await?;
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_attention_metrics_token ON attention_metrics(token_address, chain)")
        .execute(pool)
        .await?;
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_attention_metrics_score ON attention_metrics(total_attention_score DESC)")
        .execute(pool)
        .await?;
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_attention_history_token ON attention_history(token_address, chain)")
        .execute(pool)
        .await?;
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_attention_history_timestamp ON attention_history(timestamp DESC)")
        .execute(pool)
        .await?;

    // v5.0 新增索引
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_liquidity_pools_token ON liquidity_pools(token_address, chain)")
        .execute(pool)
        .await?;
    sqlx::query(
        "CREATE INDEX IF NOT EXISTS idx_liquidity_pools_pair ON liquidity_pools(pair_address)",
    )
    .execute(pool)
    .await?;
    sqlx::query(
        "CREATE INDEX IF NOT EXISTS idx_liquidity_history_pool ON liquidity_history(pool_id)",
    )
    .execute(pool)
    .await?;
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_liquidity_history_timestamp ON liquidity_history(timestamp DESC)")
        .execute(pool)
        .await?;
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_hidden_smart_money_address ON hidden_smart_money(address, chain)")
        .execute(pool)
        .await?;
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_hidden_smart_money_source ON hidden_smart_money(source_address)")
        .execute(pool)
        .await?;
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_deployer_reputation_address ON deployer_reputation(address, chain)")
        .execute(pool)
        .await?;
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_deployer_tokens_deployer ON deployer_tokens(deployer_address)")
        .execute(pool)
        .await?;
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_chips_distribution_token ON chips_distribution(token_address, chain)")
        .execute(pool)
        .await?;
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_wallet_clusters_token ON wallet_clusters(token_address, chain)")
        .execute(pool)
        .await?;
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_backtest_results_strategy ON backtest_results(strategy_name)")
        .execute(pool)
        .await?;
    sqlx::query(
        "CREATE INDEX IF NOT EXISTS idx_backtest_trades_backtest ON backtest_trades(backtest_id)",
    )
    .execute(pool)
    .await?;

    info!("数据库表结构初始化完成");
    Ok(())
}
