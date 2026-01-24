//! 数据访问层

use crate::models::{AddressRow, SignalRow, TokenRow, WatchlistItem, WatchlistRow};
use chrono::Utc;
use common::{
    AddressFilter, AddressGrade, Chain, Signal, SignalFilter, SignalType, Token, TokenFilter,
    WalletAddress,
};
use sqlx::{Pool, Sqlite};
use uuid::Uuid;

/// 数据仓库
pub struct Repository {
    pool: Pool<Sqlite>,
}

impl Repository {
    pub fn new(pool: Pool<Sqlite>) -> Self {
        Self { pool }
    }

    // ==================== 地址相关 ====================

    /// 获取所有地址
    pub async fn get_addresses(&self, filter: AddressFilter) -> Result<Vec<WalletAddress>, sqlx::Error> {
        let mut query = String::from(
            "SELECT * FROM addresses WHERE 1=1"
        );

        if let Some(chain) = &filter.chain {
            query.push_str(&format!(" AND chain = '{}'", chain.display_name().to_lowercase()));
        }
        if let Some(min_score) = filter.min_score {
            query.push_str(&format!(" AND score >= {}", min_score));
        }
        if let Some(max_score) = filter.max_score {
            query.push_str(&format!(" AND score <= {}", max_score));
        }
        if let Some(min_win_rate) = filter.min_win_rate {
            query.push_str(&format!(" AND win_rate >= {}", min_win_rate));
        }
        if let Some(min_pnl) = filter.min_pnl {
            query.push_str(&format!(" AND total_pnl >= {}", min_pnl));
        }

        query.push_str(" ORDER BY score DESC");

        if let Some(limit) = filter.limit {
            query.push_str(&format!(" LIMIT {}", limit));
        }
        if let Some(offset) = filter.offset {
            query.push_str(&format!(" OFFSET {}", offset));
        }

        let rows: Vec<AddressRow> = sqlx::query_as(&query)
            .fetch_all(&self.pool)
            .await?;

        Ok(rows.into_iter().map(WalletAddress::from).collect())
    }

    /// 获取顶级地址
    pub async fn get_top_addresses(&self, chain: Option<Chain>, limit: u32) -> Result<Vec<WalletAddress>, sqlx::Error> {
        let filter = AddressFilter {
            chain,
            min_grade: Some(AddressGrade::A),
            limit: Some(limit),
            ..Default::default()
        };
        self.get_addresses(filter).await
    }

    /// 根据地址获取
    pub async fn get_address_by_addr(&self, address: &str) -> Result<Option<WalletAddress>, sqlx::Error> {
        let row: Option<AddressRow> = sqlx::query_as(
            "SELECT * FROM addresses WHERE address = ?"
        )
        .bind(address)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(WalletAddress::from))
    }

    /// 保存地址
    pub async fn save_address(&self, addr: &WalletAddress) -> Result<(), sqlx::Error> {
        let tags_json = serde_json::to_string(&addr.tags).unwrap_or_else(|_| "[]".to_string());
        let chain = addr.chain.display_name().to_lowercase();
        let grade = addr.grade.to_string();

        sqlx::query(
            r#"
            INSERT INTO addresses (
                id, address, chain, label, tags, score, grade,
                total_trades, winning_trades, win_rate, total_pnl,
                realized_pnl, unrealized_pnl, avg_holding_time,
                max_profit, max_loss, pnl_7d, pnl_30d, active_tokens,
                created_at, updated_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(address) DO UPDATE SET
                label = excluded.label,
                tags = excluded.tags,
                score = excluded.score,
                grade = excluded.grade,
                total_trades = excluded.total_trades,
                winning_trades = excluded.winning_trades,
                win_rate = excluded.win_rate,
                total_pnl = excluded.total_pnl,
                realized_pnl = excluded.realized_pnl,
                unrealized_pnl = excluded.unrealized_pnl,
                avg_holding_time = excluded.avg_holding_time,
                max_profit = excluded.max_profit,
                max_loss = excluded.max_loss,
                pnl_7d = excluded.pnl_7d,
                pnl_30d = excluded.pnl_30d,
                active_tokens = excluded.active_tokens,
                updated_at = excluded.updated_at
            "#
        )
        .bind(addr.id.to_string())
        .bind(&addr.address)
        .bind(&chain)
        .bind(&addr.label)
        .bind(&tags_json)
        .bind(addr.score)
        .bind(&grade)
        .bind(addr.stats.total_trades as i64)
        .bind(addr.stats.winning_trades as i64)
        .bind(addr.stats.win_rate)
        .bind(addr.stats.total_pnl)
        .bind(addr.stats.realized_pnl)
        .bind(addr.stats.unrealized_pnl)
        .bind(addr.stats.avg_holding_time)
        .bind(addr.stats.max_profit)
        .bind(addr.stats.max_loss)
        .bind(addr.stats.pnl_7d)
        .bind(addr.stats.pnl_30d)
        .bind(addr.stats.active_tokens as i32)
        .bind(addr.created_at.to_rfc3339())
        .bind(addr.updated_at.to_rfc3339())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// 删除地址
    pub async fn delete_address(&self, address: &str) -> Result<bool, sqlx::Error> {
        let result = sqlx::query("DELETE FROM addresses WHERE address = ?")
            .bind(address)
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    // ==================== 代币相关 ====================

    /// 获取代币列表
    pub async fn get_tokens(&self, filter: TokenFilter) -> Result<Vec<Token>, sqlx::Error> {
        let mut query = String::from("SELECT * FROM tokens WHERE 1=1");

        if let Some(chain) = &filter.chain {
            query.push_str(&format!(" AND chain = '{}'", chain.display_name().to_lowercase()));
        }
        if let Some(min_mc) = filter.min_market_cap {
            query.push_str(&format!(" AND market_cap >= {}", min_mc));
        }
        if let Some(max_mc) = filter.max_market_cap {
            query.push_str(&format!(" AND market_cap <= {}", max_mc));
        }
        if let Some(min_vol) = filter.min_volume_24h {
            query.push_str(&format!(" AND volume_24h >= {}", min_vol));
        }
        if let Some(max_risk) = filter.max_risk_score {
            query.push_str(&format!(" AND risk_score <= {}", max_risk));
        }
        if let Some(min_holders) = filter.min_holders {
            query.push_str(&format!(" AND holders >= {}", min_holders));
        }

        query.push_str(" ORDER BY market_cap DESC");

        if let Some(limit) = filter.limit {
            query.push_str(&format!(" LIMIT {}", limit));
        }
        if let Some(offset) = filter.offset {
            query.push_str(&format!(" OFFSET {}", offset));
        }

        let rows: Vec<TokenRow> = sqlx::query_as(&query)
            .fetch_all(&self.pool)
            .await?;

        Ok(rows.into_iter().map(Token::from).collect())
    }

    /// 根据地址获取代币
    pub async fn get_token(&self, address: &str, chain: Chain) -> Result<Option<Token>, sqlx::Error> {
        let chain_str = chain.display_name().to_lowercase();
        let row: Option<TokenRow> = sqlx::query_as(
            "SELECT * FROM tokens WHERE address = ? AND chain = ?"
        )
        .bind(address)
        .bind(&chain_str)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(Token::from))
    }

    /// 保存代币
    pub async fn save_token(&self, token: &Token) -> Result<(), sqlx::Error> {
        let chain = token.chain.display_name().to_lowercase();
        let risk_level = format!("{:?}", token.risk_level);
        let risk_factors = serde_json::to_string(&token.risk_factors).unwrap_or_else(|_| "[]".to_string());

        sqlx::query(
            r#"
            INSERT INTO tokens (
                address, chain, symbol, name, decimals, total_supply,
                price_usd, market_cap, volume_24h, price_change_24h,
                holders, risk_score, risk_level, risk_factors,
                created_at, updated_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(address, chain) DO UPDATE SET
                symbol = excluded.symbol,
                name = excluded.name,
                price_usd = excluded.price_usd,
                market_cap = excluded.market_cap,
                volume_24h = excluded.volume_24h,
                price_change_24h = excluded.price_change_24h,
                holders = excluded.holders,
                risk_score = excluded.risk_score,
                risk_level = excluded.risk_level,
                risk_factors = excluded.risk_factors,
                updated_at = excluded.updated_at
            "#
        )
        .bind(&token.address)
        .bind(&chain)
        .bind(&token.symbol)
        .bind(&token.name)
        .bind(token.decimals as i32)
        .bind(token.total_supply)
        .bind(token.price_usd)
        .bind(token.market_cap)
        .bind(token.volume_24h)
        .bind(token.price_change_24h)
        .bind(token.holders as i64)
        .bind(token.risk_score)
        .bind(&risk_level)
        .bind(&risk_factors)
        .bind(token.created_at.to_rfc3339())
        .bind(token.updated_at.to_rfc3339())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    // ==================== 信号相关 ====================

    /// 获取信号列表
    pub async fn get_signals(&self, filter: SignalFilter) -> Result<Vec<Signal>, sqlx::Error> {
        let mut query = String::from("SELECT * FROM signals WHERE 1=1");

        if let Some(chain) = &filter.chain {
            query.push_str(&format!(" AND chain = '{}'", chain.display_name().to_lowercase()));
        }
        if let Some(min_amount) = filter.min_amount_usd {
            query.push_str(&format!(" AND amount_usd >= {}", min_amount));
        }
        if let Some(true) = filter.unread_only {
            query.push_str(" AND is_read = 0");
        }

        query.push_str(" ORDER BY created_at DESC");

        if let Some(limit) = filter.limit {
            query.push_str(&format!(" LIMIT {}", limit));
        }
        if let Some(offset) = filter.offset {
            query.push_str(&format!(" OFFSET {}", offset));
        }

        let rows: Vec<SignalRow> = sqlx::query_as(&query)
            .fetch_all(&self.pool)
            .await?;

        Ok(rows.into_iter().map(Signal::from).collect())
    }

    /// 保存信号
    pub async fn save_signal(&self, signal: &Signal) -> Result<(), sqlx::Error> {
        let signal_type = serde_json::to_string(&signal.signal_type)
            .unwrap_or_else(|_| "\"smart_money_buy\"".to_string())
            .trim_matches('"')
            .to_string();
        let strength = format!("{:?}", signal.strength);
        let chain = signal.chain.display_name().to_lowercase();

        sqlx::query(
            r#"
            INSERT INTO signals (
                id, signal_type, strength, chain, token_address, token_symbol,
                wallet_address, wallet_grade, tx_hash, amount_usd, price_at_signal,
                description, ai_analysis, confidence, created_at, is_read
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#
        )
        .bind(signal.id.to_string())
        .bind(&signal_type)
        .bind(&strength)
        .bind(&chain)
        .bind(&signal.token_address)
        .bind(&signal.token_symbol)
        .bind(&signal.wallet_address)
        .bind(&signal.wallet_grade)
        .bind(&signal.tx_hash)
        .bind(signal.amount_usd)
        .bind(signal.price_at_signal)
        .bind(&signal.description)
        .bind(&signal.ai_analysis)
        .bind(signal.confidence)
        .bind(signal.created_at.to_rfc3339())
        .bind(if signal.is_read { 1 } else { 0 })
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// 标记信号为已读
    pub async fn mark_signal_read(&self, id: &Uuid) -> Result<bool, sqlx::Error> {
        let result = sqlx::query("UPDATE signals SET is_read = 1 WHERE id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    // ==================== 监控列表相关 ====================

    /// 获取监控列表
    pub async fn get_watchlist(&self, chain: Option<Chain>) -> Result<Vec<WatchlistItem>, sqlx::Error> {
        let query = if let Some(c) = chain {
            format!(
                "SELECT * FROM watchlist WHERE chain = '{}' ORDER BY created_at DESC",
                c.display_name().to_lowercase()
            )
        } else {
            "SELECT * FROM watchlist ORDER BY created_at DESC".to_string()
        };

        let rows: Vec<WatchlistRow> = sqlx::query_as(&query)
            .fetch_all(&self.pool)
            .await?;

        Ok(rows.into_iter().map(WatchlistItem::from).collect())
    }

    /// 添加到监控列表
    pub async fn add_to_watchlist(&self, item: &WatchlistItem) -> Result<(), sqlx::Error> {
        let item_type = match item.item_type {
            crate::models::WatchlistItemType::Address => "address",
            crate::models::WatchlistItemType::Token => "token",
        };
        let chain = item.chain.display_name().to_lowercase();

        sqlx::query(
            r#"
            INSERT INTO watchlist (
                id, item_type, item_address, chain, label,
                notify_on_trade, notify_on_large_tx, min_amount_usd, created_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(item_type, item_address, chain) DO UPDATE SET
                label = excluded.label,
                notify_on_trade = excluded.notify_on_trade,
                notify_on_large_tx = excluded.notify_on_large_tx,
                min_amount_usd = excluded.min_amount_usd
            "#
        )
        .bind(item.id.to_string())
        .bind(item_type)
        .bind(&item.item_address)
        .bind(&chain)
        .bind(&item.label)
        .bind(if item.notify_on_trade { 1 } else { 0 })
        .bind(if item.notify_on_large_tx { 1 } else { 0 })
        .bind(item.min_amount_usd)
        .bind(item.created_at.to_rfc3339())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// 从监控列表移除
    pub async fn remove_from_watchlist(&self, id: &Uuid) -> Result<bool, sqlx::Error> {
        let result = sqlx::query("DELETE FROM watchlist WHERE id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    /// 获取地址数量
    pub async fn count_addresses(&self) -> Result<i64, sqlx::Error> {
        let row: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM addresses")
            .fetch_one(&self.pool)
            .await?;
        Ok(row.0)
    }

    /// 获取代币数量
    pub async fn count_tokens(&self) -> Result<i64, sqlx::Error> {
        let row: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM tokens")
            .fetch_one(&self.pool)
            .await?;
        Ok(row.0)
    }

    /// 获取信号数量
    pub async fn count_signals(&self) -> Result<i64, sqlx::Error> {
        let row: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM signals")
            .fetch_one(&self.pool)
            .await?;
        Ok(row.0)
    }
}

// ==================== 单元测试 ====================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::init_database;
    use common::{AddressGrade, Chain, RiskLevel, SignalStrength, SignalType, WalletStats};

    async fn setup_test_db() -> Repository {
        let pool = sqlx::sqlite::SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("Failed to create test database");

        init_database(&pool).await.expect("Failed to init schema");

        Repository::new(pool)
    }

    fn create_test_address(address: &str, chain: Chain) -> WalletAddress {
        let mut wallet = WalletAddress::new(address.to_string(), chain);
        wallet.label = Some("Test Wallet".to_string());
        wallet.tags = vec!["smart_money".to_string(), "whale".to_string()];
        wallet.score = 85.0;
        wallet.grade = AddressGrade::A;
        wallet.stats = WalletStats {
            total_trades: 100,
            winning_trades: 65,
            win_rate: 65.0,
            total_pnl: 50000.0,
            realized_pnl: 45000.0,
            unrealized_pnl: 5000.0,
            avg_holding_time: 24.0,
            max_profit: 10000.0,
            max_loss: -2000.0,
            pnl_7d: 5000.0,
            pnl_30d: 20000.0,
            active_tokens: 5,
        };
        wallet
    }

    fn create_test_token(address: &str, chain: Chain) -> Token {
        let mut token = Token::new(
            address.to_string(),
            chain,
            "TEST".to_string(),
            "Test Token".to_string(),
        );
        token.decimals = 18;
        token.total_supply = 1_000_000_000.0;
        token.price_usd = 0.001;
        token.market_cap = 1_000_000.0;
        token.volume_24h = 50000.0;
        token.price_change_24h = 5.5;
        token.holders = 1000;
        token.risk_score = 35.0;
        token.risk_level = RiskLevel::Low;
        token
    }

    fn create_test_signal(chain: Chain) -> Signal {
        Signal {
            id: Uuid::new_v4(),
            signal_type: SignalType::SmartMoneyBuy,
            strength: SignalStrength::Strong,
            chain,
            token_address: "0xtoken123".to_string(),
            token_symbol: "TEST".to_string(),
            wallet_address: "0xwallet123".to_string(),
            wallet_grade: "A".to_string(),
            tx_hash: "0xtx123".to_string(),
            amount_usd: 10000.0,
            price_at_signal: 0.001,
            description: "Smart money buy detected".to_string(),
            ai_analysis: None,
            confidence: 0.85,
            created_at: Utc::now(),
            is_read: false,
        }
    }

    // ==================== 地址测试 ====================

    #[tokio::test]
    async fn test_save_and_get_address() {
        let repo = setup_test_db().await;
        let address = create_test_address("0xtest123", Chain::Ethereum);

        // 保存
        repo.save_address(&address).await.expect("Failed to save address");

        // 获取
        let retrieved = repo
            .get_address_by_addr("0xtest123")
            .await
            .expect("Failed to get address")
            .expect("Address not found");

        assert_eq!(retrieved.address, "0xtest123");
        assert_eq!(retrieved.chain, Chain::Ethereum);
        assert_eq!(retrieved.score, 85.0);
        assert_eq!(retrieved.grade, AddressGrade::A);
        assert_eq!(retrieved.stats.win_rate, 65.0);
    }

    #[tokio::test]
    async fn test_update_address() {
        let repo = setup_test_db().await;
        let mut address = create_test_address("0xupdate123", Chain::Bsc);

        // 保存初始版本
        repo.save_address(&address).await.expect("Failed to save address");

        // 更新
        address.score = 95.0;
        address.grade = AddressGrade::S;
        address.stats.total_pnl = 100000.0;
        repo.save_address(&address).await.expect("Failed to update address");

        // 验证更新
        let retrieved = repo
            .get_address_by_addr("0xupdate123")
            .await
            .expect("Failed to get address")
            .expect("Address not found");

        assert_eq!(retrieved.score, 95.0);
        assert_eq!(retrieved.grade, AddressGrade::S);
        assert_eq!(retrieved.stats.total_pnl, 100000.0);
    }

    #[tokio::test]
    async fn test_delete_address() {
        let repo = setup_test_db().await;
        let address = create_test_address("0xdelete123", Chain::Solana);

        repo.save_address(&address).await.expect("Failed to save address");

        // 删除
        let deleted = repo
            .delete_address("0xdelete123")
            .await
            .expect("Failed to delete address");
        assert!(deleted);

        // 验证删除
        let retrieved = repo
            .get_address_by_addr("0xdelete123")
            .await
            .expect("Failed to get address");
        assert!(retrieved.is_none());
    }

    #[tokio::test]
    async fn test_get_addresses_with_filter() {
        let repo = setup_test_db().await;

        // 创建多个地址
        let mut addr1 = create_test_address("0xaddr1", Chain::Ethereum);
        addr1.score = 90.0;
        addr1.stats.win_rate = 70.0;

        let mut addr2 = create_test_address("0xaddr2", Chain::Ethereum);
        addr2.score = 60.0;
        addr2.stats.win_rate = 50.0;

        let mut addr3 = create_test_address("0xaddr3", Chain::Bsc);
        addr3.score = 80.0;
        addr3.stats.win_rate = 65.0;

        repo.save_address(&addr1).await.unwrap();
        repo.save_address(&addr2).await.unwrap();
        repo.save_address(&addr3).await.unwrap();

        // 按链筛选
        let eth_addresses = repo
            .get_addresses(AddressFilter {
                chain: Some(Chain::Ethereum),
                ..Default::default()
            })
            .await
            .unwrap();
        assert_eq!(eth_addresses.len(), 2);

        // 按最低分数筛选
        let high_score = repo
            .get_addresses(AddressFilter {
                min_score: Some(75.0),
                ..Default::default()
            })
            .await
            .unwrap();
        assert_eq!(high_score.len(), 2);

        // 按最低胜率筛选
        let high_win_rate = repo
            .get_addresses(AddressFilter {
                min_win_rate: Some(65.0),
                ..Default::default()
            })
            .await
            .unwrap();
        assert_eq!(high_win_rate.len(), 2);
    }

    // ==================== 代币测试 ====================

    #[tokio::test]
    async fn test_save_and_get_token() {
        let repo = setup_test_db().await;
        let token = create_test_token("0xtoken123", Chain::Ethereum);

        // 保存
        repo.save_token(&token).await.expect("Failed to save token");

        // 获取
        let retrieved = repo
            .get_token("0xtoken123", Chain::Ethereum)
            .await
            .expect("Failed to get token")
            .expect("Token not found");

        assert_eq!(retrieved.address, "0xtoken123");
        assert_eq!(retrieved.symbol, "TEST");
        assert_eq!(retrieved.price_usd, 0.001);
        assert_eq!(retrieved.market_cap, 1_000_000.0);
    }

    #[tokio::test]
    async fn test_get_tokens_with_filter() {
        let repo = setup_test_db().await;

        let mut token1 = create_test_token("0xt1", Chain::Ethereum);
        token1.market_cap = 1_000_000.0;
        token1.volume_24h = 50000.0;

        let mut token2 = create_test_token("0xt2", Chain::Ethereum);
        token2.market_cap = 100_000.0;
        token2.volume_24h = 10000.0;

        repo.save_token(&token1).await.unwrap();
        repo.save_token(&token2).await.unwrap();

        // 按市值筛选
        let high_mc = repo
            .get_tokens(TokenFilter {
                min_market_cap: Some(500_000.0),
                ..Default::default()
            })
            .await
            .unwrap();
        assert_eq!(high_mc.len(), 1);

        // 按交易量筛选
        let high_vol = repo
            .get_tokens(TokenFilter {
                min_volume_24h: Some(20000.0),
                ..Default::default()
            })
            .await
            .unwrap();
        assert_eq!(high_vol.len(), 1);
    }

    // ==================== 信号测试 ====================

    #[tokio::test]
    async fn test_save_and_get_signal() {
        let repo = setup_test_db().await;
        let signal = create_test_signal(Chain::Ethereum);

        // 保存
        repo.save_signal(&signal).await.expect("Failed to save signal");

        // 获取
        let signals = repo
            .get_signals(SignalFilter {
                chain: Some(Chain::Ethereum),
                ..Default::default()
            })
            .await
            .expect("Failed to get signals");

        assert_eq!(signals.len(), 1);
        assert_eq!(signals[0].token_symbol, "TEST");
        assert_eq!(signals[0].amount_usd, 10000.0);
    }

    #[tokio::test]
    async fn test_mark_signal_read() {
        let repo = setup_test_db().await;
        let signal = create_test_signal(Chain::Bsc);
        let signal_id = signal.id;

        repo.save_signal(&signal).await.unwrap();

        // 标记为已读
        let marked = repo.mark_signal_read(&signal_id).await.unwrap();
        assert!(marked);

        // 验证未读筛选
        let unread = repo
            .get_signals(SignalFilter {
                unread_only: Some(true),
                ..Default::default()
            })
            .await
            .unwrap();
        assert_eq!(unread.len(), 0);
    }

    // ==================== 计数测试 ====================

    #[tokio::test]
    async fn test_count_functions() {
        let repo = setup_test_db().await;

        // 初始计数
        assert_eq!(repo.count_addresses().await.unwrap(), 0);
        assert_eq!(repo.count_tokens().await.unwrap(), 0);
        assert_eq!(repo.count_signals().await.unwrap(), 0);

        // 添加数据
        repo.save_address(&create_test_address("0xa1", Chain::Ethereum))
            .await
            .unwrap();
        repo.save_address(&create_test_address("0xa2", Chain::Bsc))
            .await
            .unwrap();
        repo.save_token(&create_test_token("0xt1", Chain::Ethereum))
            .await
            .unwrap();
        repo.save_signal(&create_test_signal(Chain::Solana))
            .await
            .unwrap();

        // 验证计数
        assert_eq!(repo.count_addresses().await.unwrap(), 2);
        assert_eq!(repo.count_tokens().await.unwrap(), 1);
        assert_eq!(repo.count_signals().await.unwrap(), 1);
    }
}
