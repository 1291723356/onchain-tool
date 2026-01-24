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

    info!("数据库表结构初始化完成");
    Ok(())
}
