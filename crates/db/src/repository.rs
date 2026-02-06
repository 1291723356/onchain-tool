//! 数据访问层

use crate::models::{
    AddressRow,
    BacktestResult,
    BacktestResultRow,
    BacktestTrade,
    BacktestTradeRow,
    ChipsDistribution,
    ChipsDistributionRow,
    DeployerReputation,
    DeployerReputationRow,
    DeployerToken,
    DeployerTokenRow,
    HiddenSmartMoney,
    HiddenSmartMoneyRow,
    LiquidityHistory,
    LiquidityHistoryRow,
    // v5.0 新增
    LiquidityPool,
    LiquidityPoolRow,
    MarketMakerDetectionRecord,
    MarketMakerDetectionRow,
    PriceHistory,
    PriceHistoryRow,
    SignalRow,
    SmartMoneyCandidateRecord,
    SmartMoneyCandidateRow,
    TechnicalSignal,
    TechnicalSignalRow,
    TokenRow,
    WalletCluster,
    WalletClusterRow,
    WalletTrade,
    WalletTradeRow,
    WatchlistItem,
    WatchlistRow,
};
use common::{
    AddressFilter, AddressGrade, Chain, Signal, SignalFilter, Token, TokenFilter, WalletAddress,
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
    pub async fn get_addresses(
        &self,
        filter: AddressFilter,
    ) -> Result<Vec<WalletAddress>, sqlx::Error> {
        let mut query = String::from("SELECT * FROM addresses WHERE 1=1");

        if let Some(chain) = &filter.chain {
            query.push_str(&format!(
                " AND chain = '{}'",
                chain.display_name().to_lowercase()
            ));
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

        let rows: Vec<AddressRow> = sqlx::query_as(&query).fetch_all(&self.pool).await?;

        Ok(rows.into_iter().map(WalletAddress::from).collect())
    }

    /// 获取顶级地址
    pub async fn get_top_addresses(
        &self,
        chain: Option<Chain>,
        limit: u32,
    ) -> Result<Vec<WalletAddress>, sqlx::Error> {
        let filter = AddressFilter {
            chain,
            min_grade: Some(AddressGrade::A),
            limit: Some(limit),
            ..Default::default()
        };
        self.get_addresses(filter).await
    }

    /// 根据地址获取
    pub async fn get_address_by_addr(
        &self,
        address: &str,
    ) -> Result<Option<WalletAddress>, sqlx::Error> {
        let row: Option<AddressRow> = sqlx::query_as("SELECT * FROM addresses WHERE address = ?")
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
            "#,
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
            query.push_str(&format!(
                " AND chain = '{}'",
                chain.display_name().to_lowercase()
            ));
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

        let rows: Vec<TokenRow> = sqlx::query_as(&query).fetch_all(&self.pool).await?;

        Ok(rows.into_iter().map(Token::from).collect())
    }

    /// 根据地址获取代币
    pub async fn get_token(
        &self,
        address: &str,
        chain: Chain,
    ) -> Result<Option<Token>, sqlx::Error> {
        let chain_str = chain.display_name().to_lowercase();
        let row: Option<TokenRow> =
            sqlx::query_as("SELECT * FROM tokens WHERE address = ? AND chain = ?")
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
        let risk_factors =
            serde_json::to_string(&token.risk_factors).unwrap_or_else(|_| "[]".to_string());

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
            "#,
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
            query.push_str(&format!(
                " AND chain = '{}'",
                chain.display_name().to_lowercase()
            ));
        }
        if let Some(signal_types) = &filter.signal_types {
            if !signal_types.is_empty() {
                let signal_type_values: Vec<String> = signal_types
                    .iter()
                    .map(|t| {
                        serde_json::to_string(t)
                            .unwrap_or_else(|_| "\"smart_money_buy\"".to_string())
                            .trim_matches('"')
                            .to_string()
                    })
                    .collect();
                let type_list = signal_type_values
                    .iter()
                    .map(|s| format!("'{}'", s))
                    .collect::<Vec<_>>()
                    .join(", ");
                query.push_str(&format!(" AND signal_type IN ({})", type_list));
            }
        }
        if let Some(min_strength) = filter.min_strength {
            let min_strength_value = match min_strength {
                common::SignalStrength::Weak => 1,
                common::SignalStrength::Moderate => 2,
                common::SignalStrength::Strong => 3,
                common::SignalStrength::VeryStrong => 4,
            };
            query.push_str(&format!(
                " AND CASE strength \
                    WHEN 'Weak' THEN 1 \
                    WHEN 'Moderate' THEN 2 \
                    WHEN 'Strong' THEN 3 \
                    WHEN 'VeryStrong' THEN 4 \
                    ELSE 0 END >= {}",
                min_strength_value
            ));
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

        let rows: Vec<SignalRow> = sqlx::query_as(&query).fetch_all(&self.pool).await?;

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
            "#,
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
    pub async fn get_watchlist(
        &self,
        chain: Option<Chain>,
    ) -> Result<Vec<WatchlistItem>, sqlx::Error> {
        let query = if let Some(c) = chain {
            format!(
                "SELECT * FROM watchlist WHERE chain = '{}' ORDER BY created_at DESC",
                c.display_name().to_lowercase()
            )
        } else {
            "SELECT * FROM watchlist ORDER BY created_at DESC".to_string()
        };

        let rows: Vec<WatchlistRow> = sqlx::query_as(&query).fetch_all(&self.pool).await?;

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
            "#,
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

    // ==================== 钱包交易记录相关 ====================

    /// 保存钱包交易记录
    pub async fn save_wallet_trade(&self, trade: &WalletTrade) -> Result<(), sqlx::Error> {
        let chain = trade.chain.display_name().to_lowercase();

        sqlx::query(
            r#"
            INSERT INTO wallet_trades (
                id, wallet_address, token_address, chain, is_buy,
                amount, price_usd, value_usd, tx_hash, block_number, timestamp
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(tx_hash, wallet_address) DO UPDATE SET
                amount = excluded.amount,
                price_usd = excluded.price_usd,
                value_usd = excluded.value_usd
            "#,
        )
        .bind(&trade.id)
        .bind(&trade.wallet_address)
        .bind(&trade.token_address)
        .bind(&chain)
        .bind(if trade.is_buy { 1 } else { 0 })
        .bind(trade.amount)
        .bind(trade.price_usd)
        .bind(trade.value_usd)
        .bind(&trade.tx_hash)
        .bind(trade.block_number as i64)
        .bind(trade.timestamp.to_rfc3339())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// 批量保存钱包交易记录
    pub async fn save_wallet_trades(&self, trades: &[WalletTrade]) -> Result<u32, sqlx::Error> {
        let mut saved = 0;
        for trade in trades {
            if self.save_wallet_trade(trade).await.is_ok() {
                saved += 1;
            }
        }
        Ok(saved)
    }

    /// 获取钱包的交易记录
    pub async fn get_wallet_trades(
        &self,
        wallet_address: &str,
        chain: Option<Chain>,
        limit: Option<u32>,
    ) -> Result<Vec<WalletTrade>, sqlx::Error> {
        let mut query = String::from("SELECT * FROM wallet_trades WHERE wallet_address = ?");

        if let Some(c) = &chain {
            query.push_str(&format!(
                " AND chain = '{}'",
                c.display_name().to_lowercase()
            ));
        }

        query.push_str(" ORDER BY timestamp DESC");

        if let Some(l) = limit {
            query.push_str(&format!(" LIMIT {}", l));
        }

        let rows: Vec<WalletTradeRow> = sqlx::query_as(&query)
            .bind(wallet_address)
            .fetch_all(&self.pool)
            .await?;

        Ok(rows.into_iter().map(WalletTrade::from).collect())
    }

    /// 获取代币的交易记录
    pub async fn get_token_trades(
        &self,
        token_address: &str,
        chain: Chain,
        limit: Option<u32>,
    ) -> Result<Vec<WalletTrade>, sqlx::Error> {
        let chain_str = chain.display_name().to_lowercase();
        let mut query =
            String::from("SELECT * FROM wallet_trades WHERE token_address = ? AND chain = ?");

        query.push_str(" ORDER BY timestamp DESC");

        if let Some(l) = limit {
            query.push_str(&format!(" LIMIT {}", l));
        }

        let rows: Vec<WalletTradeRow> = sqlx::query_as(&query)
            .bind(token_address)
            .bind(&chain_str)
            .fetch_all(&self.pool)
            .await?;

        Ok(rows.into_iter().map(WalletTrade::from).collect())
    }

    /// 获取钱包在特定代币上的交易记录
    pub async fn get_wallet_token_trades(
        &self,
        wallet_address: &str,
        token_address: &str,
        chain: Chain,
    ) -> Result<Vec<WalletTrade>, sqlx::Error> {
        let chain_str = chain.display_name().to_lowercase();

        let rows: Vec<WalletTradeRow> = sqlx::query_as(
            "SELECT * FROM wallet_trades WHERE wallet_address = ? AND token_address = ? AND chain = ? ORDER BY timestamp ASC"
        )
        .bind(wallet_address)
        .bind(token_address)
        .bind(&chain_str)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(WalletTrade::from).collect())
    }

    /// 获取钱包交易数量
    pub async fn count_wallet_trades(&self, wallet_address: &str) -> Result<i64, sqlx::Error> {
        let row: (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM wallet_trades WHERE wallet_address = ?")
                .bind(wallet_address)
                .fetch_one(&self.pool)
                .await?;
        Ok(row.0)
    }

    /// 删除旧的钱包交易记录
    pub async fn cleanup_old_wallet_trades(&self, days: i64) -> Result<u64, sqlx::Error> {
        let cutoff = chrono::Utc::now() - chrono::Duration::days(days);

        let result = sqlx::query("DELETE FROM wallet_trades WHERE timestamp < ?")
            .bind(cutoff.to_rfc3339())
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected())
    }

    // ==================== 技术信号相关 (v4.0 新增) ====================

    /// 保存技术信号
    pub async fn save_technical_signal(&self, signal: &TechnicalSignal) -> Result<(), sqlx::Error> {
        let chain = signal.chain.display_name().to_lowercase();

        sqlx::query(
            r#"
            INSERT INTO technical_signals (
                id, chain, token_address, signal_type, rsi_value,
                volume_change, price_change, strength, confidence, created_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(token_address, chain, signal_type, created_at) DO UPDATE SET
                rsi_value = excluded.rsi_value,
                volume_change = excluded.volume_change,
                price_change = excluded.price_change,
                strength = excluded.strength,
                confidence = excluded.confidence
            "#,
        )
        .bind(&signal.id)
        .bind(&chain)
        .bind(&signal.token_address)
        .bind(&signal.signal_type)
        .bind(signal.rsi_value)
        .bind(signal.volume_change)
        .bind(signal.price_change)
        .bind(&signal.strength)
        .bind(signal.confidence)
        .bind(signal.created_at.to_rfc3339())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// 获取技术信号
    pub async fn get_technical_signals(
        &self,
        token_address: Option<&str>,
        chain: Option<Chain>,
        limit: Option<u32>,
    ) -> Result<Vec<TechnicalSignal>, sqlx::Error> {
        let mut query = String::from("SELECT * FROM technical_signals WHERE 1=1");

        if let Some(addr) = token_address {
            query.push_str(&format!(" AND token_address = '{}'", addr));
        }
        if let Some(c) = chain {
            query.push_str(&format!(
                " AND chain = '{}'",
                c.display_name().to_lowercase()
            ));
        }

        query.push_str(" ORDER BY created_at DESC");

        if let Some(l) = limit {
            query.push_str(&format!(" LIMIT {}", l));
        }

        let rows: Vec<TechnicalSignalRow> = sqlx::query_as(&query).fetch_all(&self.pool).await?;

        Ok(rows.into_iter().map(TechnicalSignal::from).collect())
    }

    // ==================== 庄家检测相关 (v4.0 新增) ====================

    /// 保存庄家检测记录
    pub async fn save_market_maker_detection(
        &self,
        detection: &MarketMakerDetectionRecord,
    ) -> Result<(), sqlx::Error> {
        let chain = detection.chain.display_name().to_lowercase();
        let wallets_json =
            serde_json::to_string(&detection.involved_wallets).unwrap_or_else(|_| "[]".to_string());
        let evidence_json = detection.evidence.to_string();

        sqlx::query(
            r#"
            INSERT INTO market_maker_detections (
                id, chain, token_address, pattern_type, severity,
                involved_wallets, evidence, confidence, detected_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(token_address, chain, pattern_type, detected_at) DO UPDATE SET
                severity = excluded.severity,
                involved_wallets = excluded.involved_wallets,
                evidence = excluded.evidence,
                confidence = excluded.confidence
            "#,
        )
        .bind(&detection.id)
        .bind(&chain)
        .bind(&detection.token_address)
        .bind(&detection.pattern_type)
        .bind(&detection.severity)
        .bind(&wallets_json)
        .bind(&evidence_json)
        .bind(detection.confidence)
        .bind(detection.detected_at.to_rfc3339())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// 获取庄家检测记录
    pub async fn get_market_maker_detections(
        &self,
        token_address: &str,
        chain: Chain,
        limit: Option<u32>,
    ) -> Result<Vec<MarketMakerDetectionRecord>, sqlx::Error> {
        let chain_str = chain.display_name().to_lowercase();
        let mut query = String::from(
            "SELECT * FROM market_maker_detections WHERE token_address = ? AND chain = ?",
        );

        query.push_str(" ORDER BY detected_at DESC");

        if let Some(l) = limit {
            query.push_str(&format!(" LIMIT {}", l));
        }

        let rows: Vec<MarketMakerDetectionRow> = sqlx::query_as(&query)
            .bind(token_address)
            .bind(&chain_str)
            .fetch_all(&self.pool)
            .await?;

        Ok(rows
            .into_iter()
            .map(MarketMakerDetectionRecord::from)
            .collect())
    }

    // ==================== 聪明钱候选相关 (v4.0 新增) ====================

    /// 保存聪明钱候选
    pub async fn save_smart_money_candidate(
        &self,
        candidate: &SmartMoneyCandidateRecord,
    ) -> Result<(), sqlx::Error> {
        let chain = candidate.chain.display_name().to_lowercase();

        sqlx::query(
            r#"
            INSERT INTO smart_money_candidates (
                id, address, chain, early_buy_count, success_rate,
                avg_profit, confidence, status, discovered_at, verified_at, promoted_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(address) DO UPDATE SET
                early_buy_count = excluded.early_buy_count,
                success_rate = excluded.success_rate,
                avg_profit = excluded.avg_profit,
                confidence = excluded.confidence,
                status = excluded.status,
                verified_at = excluded.verified_at,
                promoted_at = excluded.promoted_at
            "#,
        )
        .bind(&candidate.id)
        .bind(&candidate.address)
        .bind(&chain)
        .bind(candidate.early_buy_count as i32)
        .bind(candidate.success_rate)
        .bind(candidate.avg_profit)
        .bind(candidate.confidence)
        .bind(&candidate.status)
        .bind(candidate.discovered_at.to_rfc3339())
        .bind(candidate.verified_at.map(|dt| dt.to_rfc3339()))
        .bind(candidate.promoted_at.map(|dt| dt.to_rfc3339()))
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// 获取聪明钱候选列表
    pub async fn get_smart_money_candidates(
        &self,
        status: Option<&str>,
        min_confidence: Option<f64>,
        limit: Option<u32>,
    ) -> Result<Vec<SmartMoneyCandidateRecord>, sqlx::Error> {
        let mut query = String::from("SELECT * FROM smart_money_candidates WHERE 1=1");

        if let Some(s) = status {
            query.push_str(&format!(" AND status = '{}'", s));
        }
        if let Some(conf) = min_confidence {
            query.push_str(&format!(" AND confidence >= {}", conf));
        }

        query.push_str(" ORDER BY confidence DESC");

        if let Some(l) = limit {
            query.push_str(&format!(" LIMIT {}", l));
        }

        let rows: Vec<SmartMoneyCandidateRow> =
            sqlx::query_as(&query).fetch_all(&self.pool).await?;

        Ok(rows
            .into_iter()
            .map(SmartMoneyCandidateRecord::from)
            .collect())
    }

    /// 更新聪明钱候选状态
    pub async fn update_candidate_status(
        &self,
        address: &str,
        status: &str,
    ) -> Result<bool, sqlx::Error> {
        let now = chrono::Utc::now().to_rfc3339();
        let (verified_at, promoted_at) = match status {
            "verified" => (Some(now.clone()), None),
            "promoted" => (None, Some(now)),
            _ => (None, None),
        };

        let result = sqlx::query(
            "UPDATE smart_money_candidates SET status = ?, verified_at = COALESCE(?, verified_at), promoted_at = COALESCE(?, promoted_at) WHERE address = ?"
        )
        .bind(status)
        .bind(verified_at)
        .bind(promoted_at)
        .bind(address)
        .execute(&self.pool)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    // ==================== 价格历史相关 (v4.0 新增) ====================

    /// 保存价格历史
    pub async fn save_price_history(&self, price: &PriceHistory) -> Result<(), sqlx::Error> {
        let chain = price.chain.display_name().to_lowercase();

        sqlx::query(
            r#"
            INSERT INTO price_history (
                id, chain, token_address, price_usd, volume_24h, market_cap,
                open_price, close_price, high_price, low_price, timestamp
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(token_address, chain, timestamp) DO UPDATE SET
                price_usd = excluded.price_usd,
                volume_24h = excluded.volume_24h,
                market_cap = excluded.market_cap,
                open_price = excluded.open_price,
                close_price = excluded.close_price,
                high_price = excluded.high_price,
                low_price = excluded.low_price
            "#,
        )
        .bind(&price.id)
        .bind(&chain)
        .bind(&price.token_address)
        .bind(price.price_usd)
        .bind(price.volume_24h)
        .bind(price.market_cap)
        .bind(price.open_price)
        .bind(price.close_price)
        .bind(price.high_price)
        .bind(price.low_price)
        .bind(price.timestamp.to_rfc3339())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// 获取价格历史
    pub async fn get_price_history(
        &self,
        token_address: &str,
        chain: Chain,
        limit: Option<u32>,
    ) -> Result<Vec<PriceHistory>, sqlx::Error> {
        let chain_str = chain.display_name().to_lowercase();
        let mut query =
            String::from("SELECT * FROM price_history WHERE token_address = ? AND chain = ?");

        query.push_str(" ORDER BY timestamp DESC");

        if let Some(l) = limit {
            query.push_str(&format!(" LIMIT {}", l));
        }

        let rows: Vec<PriceHistoryRow> = sqlx::query_as(&query)
            .bind(token_address)
            .bind(&chain_str)
            .fetch_all(&self.pool)
            .await?;

        Ok(rows.into_iter().map(PriceHistory::from).collect())
    }

    /// 清理旧的价格历史
    pub async fn cleanup_old_price_history(&self, days: i64) -> Result<u64, sqlx::Error> {
        let cutoff = chrono::Utc::now() - chrono::Duration::days(days);

        let result = sqlx::query("DELETE FROM price_history WHERE timestamp < ?")
            .bind(cutoff.to_rfc3339())
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected())
    }

    // ==================== 流动性池相关 (v5.0 新增) ====================

    /// 保存流动性池
    pub async fn save_liquidity_pool(&self, pool_data: &LiquidityPool) -> Result<(), sqlx::Error> {
        let chain = pool_data.chain.display_name().to_lowercase();

        sqlx::query(
            r#"
            INSERT INTO liquidity_pools (
                id, chain, token_address, pair_address, dex, base_token, quote_token,
                base_reserve, quote_reserve, total_liquidity_usd, price_usd, health_score,
                maker_cost_estimate, created_at, updated_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(pair_address, chain) DO UPDATE SET
                base_reserve = excluded.base_reserve,
                quote_reserve = excluded.quote_reserve,
                total_liquidity_usd = excluded.total_liquidity_usd,
                price_usd = excluded.price_usd,
                health_score = excluded.health_score,
                maker_cost_estimate = excluded.maker_cost_estimate,
                updated_at = excluded.updated_at
            "#,
        )
        .bind(&pool_data.id)
        .bind(&chain)
        .bind(&pool_data.token_address)
        .bind(&pool_data.pair_address)
        .bind(&pool_data.dex)
        .bind(&pool_data.base_token)
        .bind(&pool_data.quote_token)
        .bind(pool_data.base_reserve)
        .bind(pool_data.quote_reserve)
        .bind(pool_data.total_liquidity_usd)
        .bind(pool_data.price_usd)
        .bind(pool_data.health_score)
        .bind(pool_data.maker_cost_estimate)
        .bind(pool_data.created_at.to_rfc3339())
        .bind(pool_data.updated_at.to_rfc3339())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// 获取流动性池
    pub async fn get_liquidity_pool(
        &self,
        token_address: &str,
        chain: Chain,
    ) -> Result<Option<LiquidityPool>, sqlx::Error> {
        let chain_str = chain.display_name().to_lowercase();
        let row: Option<LiquidityPoolRow> =
            sqlx::query_as("SELECT * FROM liquidity_pools WHERE token_address = ? AND chain = ?")
                .bind(token_address)
                .bind(&chain_str)
                .fetch_optional(&self.pool)
                .await?;

        Ok(row.map(LiquidityPool::from))
    }

    /// 获取流动性池列表
    pub async fn get_liquidity_pools(
        &self,
        chain: Option<Chain>,
        min_liquidity: Option<f64>,
        limit: Option<u32>,
    ) -> Result<Vec<LiquidityPool>, sqlx::Error> {
        let mut query = String::from("SELECT * FROM liquidity_pools WHERE 1=1");

        if let Some(c) = chain {
            query.push_str(&format!(
                " AND chain = '{}'",
                c.display_name().to_lowercase()
            ));
        }
        if let Some(min_liq) = min_liquidity {
            query.push_str(&format!(" AND total_liquidity_usd >= {}", min_liq));
        }

        query.push_str(" ORDER BY total_liquidity_usd DESC");

        if let Some(l) = limit {
            query.push_str(&format!(" LIMIT {}", l));
        }

        let rows: Vec<LiquidityPoolRow> = sqlx::query_as(&query).fetch_all(&self.pool).await?;

        Ok(rows.into_iter().map(LiquidityPool::from).collect())
    }

    /// 保存流动性历史
    pub async fn save_liquidity_history(
        &self,
        history: &LiquidityHistory,
    ) -> Result<(), sqlx::Error> {
        let chain = history.chain.display_name().to_lowercase();

        sqlx::query(
            r#"
            INSERT INTO liquidity_history (
                id, pool_id, chain, event_type, amount_usd, base_amount, quote_amount,
                liquidity_before, liquidity_after, tx_hash, wallet_address, timestamp
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(&history.id)
        .bind(&history.pool_id)
        .bind(&chain)
        .bind(history.event_type.as_str())
        .bind(history.amount_usd)
        .bind(history.base_amount)
        .bind(history.quote_amount)
        .bind(history.liquidity_before)
        .bind(history.liquidity_after)
        .bind(&history.tx_hash)
        .bind(&history.wallet_address)
        .bind(history.timestamp.to_rfc3339())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// 获取流动性历史
    pub async fn get_liquidity_history(
        &self,
        pool_id: &str,
        limit: Option<u32>,
    ) -> Result<Vec<LiquidityHistory>, sqlx::Error> {
        let mut query = String::from(
            "SELECT * FROM liquidity_history WHERE pool_id = ? ORDER BY timestamp DESC",
        );

        if let Some(l) = limit {
            query.push_str(&format!(" LIMIT {}", l));
        }

        let rows: Vec<LiquidityHistoryRow> = sqlx::query_as(&query)
            .bind(pool_id)
            .fetch_all(&self.pool)
            .await?;

        Ok(rows.into_iter().map(LiquidityHistory::from).collect())
    }

    // ==================== 隐世聪明钱相关 (v5.0 新增) ====================

    /// 保存隐世聪明钱
    pub async fn save_hidden_smart_money(&self, hsm: &HiddenSmartMoney) -> Result<(), sqlx::Error> {
        let chain = hsm.chain.display_name().to_lowercase();

        sqlx::query(
            r#"
            INSERT INTO hidden_smart_money (
                id, address, chain, source_address, correlation_count, correlation_rate,
                avg_profit, win_rate, confidence, status, discovered_at, verified_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(address, chain, source_address) DO UPDATE SET
                correlation_count = excluded.correlation_count,
                correlation_rate = excluded.correlation_rate,
                avg_profit = excluded.avg_profit,
                win_rate = excluded.win_rate,
                confidence = excluded.confidence,
                status = excluded.status,
                verified_at = excluded.verified_at
            "#,
        )
        .bind(&hsm.id)
        .bind(&hsm.address)
        .bind(&chain)
        .bind(&hsm.source_address)
        .bind(hsm.correlation_count as i32)
        .bind(hsm.correlation_rate)
        .bind(hsm.avg_profit)
        .bind(hsm.win_rate)
        .bind(hsm.confidence)
        .bind(&hsm.status)
        .bind(hsm.discovered_at.to_rfc3339())
        .bind(hsm.verified_at.map(|dt| dt.to_rfc3339()))
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// 获取隐世聪明钱候选
    pub async fn get_hidden_smart_money(
        &self,
        source_address: Option<&str>,
        min_confidence: Option<f64>,
        limit: Option<u32>,
    ) -> Result<Vec<HiddenSmartMoney>, sqlx::Error> {
        let mut query = String::from("SELECT * FROM hidden_smart_money WHERE 1=1");

        if let Some(src) = source_address {
            query.push_str(&format!(" AND source_address = '{}'", src));
        }
        if let Some(conf) = min_confidence {
            query.push_str(&format!(" AND confidence >= {}", conf));
        }

        query.push_str(" ORDER BY confidence DESC");

        if let Some(l) = limit {
            query.push_str(&format!(" LIMIT {}", l));
        }

        let rows: Vec<HiddenSmartMoneyRow> = sqlx::query_as(&query).fetch_all(&self.pool).await?;

        Ok(rows.into_iter().map(HiddenSmartMoney::from).collect())
    }

    // ==================== DEV信誉相关 (v5.0 新增) ====================

    /// 保存DEV信誉
    pub async fn save_deployer_reputation(
        &self,
        rep: &DeployerReputation,
    ) -> Result<(), sqlx::Error> {
        let chain = rep.chain.display_name().to_lowercase();

        sqlx::query(
            r#"
            INSERT INTO deployer_reputation (
                id, address, chain, total_deployments, successful_tokens, rugged_tokens,
                success_rate, rug_rate, reputation_score, dev_type, is_blacklisted,
                is_whitelisted, first_deployment_at, last_deployment_at, created_at, updated_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(address, chain) DO UPDATE SET
                total_deployments = excluded.total_deployments,
                successful_tokens = excluded.successful_tokens,
                rugged_tokens = excluded.rugged_tokens,
                success_rate = excluded.success_rate,
                rug_rate = excluded.rug_rate,
                reputation_score = excluded.reputation_score,
                dev_type = excluded.dev_type,
                is_blacklisted = excluded.is_blacklisted,
                is_whitelisted = excluded.is_whitelisted,
                last_deployment_at = excluded.last_deployment_at,
                updated_at = excluded.updated_at
            "#,
        )
        .bind(&rep.id)
        .bind(&rep.address)
        .bind(&chain)
        .bind(rep.total_deployments as i32)
        .bind(rep.successful_tokens as i32)
        .bind(rep.rugged_tokens as i32)
        .bind(rep.success_rate)
        .bind(rep.rug_rate)
        .bind(rep.reputation_score)
        .bind(rep.dev_type.as_str())
        .bind(if rep.is_blacklisted { 1 } else { 0 })
        .bind(if rep.is_whitelisted { 1 } else { 0 })
        .bind(rep.first_deployment_at.map(|dt| dt.to_rfc3339()))
        .bind(rep.last_deployment_at.map(|dt| dt.to_rfc3339()))
        .bind(rep.created_at.to_rfc3339())
        .bind(rep.updated_at.to_rfc3339())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// 获取DEV信誉
    pub async fn get_deployer_reputation(
        &self,
        address: &str,
        chain: Chain,
    ) -> Result<Option<DeployerReputation>, sqlx::Error> {
        let chain_str = chain.display_name().to_lowercase();
        let row: Option<DeployerReputationRow> =
            sqlx::query_as("SELECT * FROM deployer_reputation WHERE address = ? AND chain = ?")
                .bind(address)
                .bind(&chain_str)
                .fetch_optional(&self.pool)
                .await?;

        Ok(row.map(DeployerReputation::from))
    }

    /// 获取黑名单DEV
    pub async fn get_blacklisted_deployers(
        &self,
        chain: Option<Chain>,
        limit: Option<u32>,
    ) -> Result<Vec<DeployerReputation>, sqlx::Error> {
        let mut query = String::from("SELECT * FROM deployer_reputation WHERE is_blacklisted = 1");

        if let Some(c) = chain {
            query.push_str(&format!(
                " AND chain = '{}'",
                c.display_name().to_lowercase()
            ));
        }

        query.push_str(" ORDER BY rug_rate DESC");

        if let Some(l) = limit {
            query.push_str(&format!(" LIMIT {}", l));
        }

        let rows: Vec<DeployerReputationRow> = sqlx::query_as(&query).fetch_all(&self.pool).await?;

        Ok(rows.into_iter().map(DeployerReputation::from).collect())
    }

    /// 获取白名单DEV
    pub async fn get_whitelisted_deployers(
        &self,
        chain: Option<Chain>,
        limit: Option<u32>,
    ) -> Result<Vec<DeployerReputation>, sqlx::Error> {
        let mut query = String::from("SELECT * FROM deployer_reputation WHERE is_whitelisted = 1");

        if let Some(c) = chain {
            query.push_str(&format!(
                " AND chain = '{}'",
                c.display_name().to_lowercase()
            ));
        }

        query.push_str(" ORDER BY reputation_score DESC");

        if let Some(l) = limit {
            query.push_str(&format!(" LIMIT {}", l));
        }

        let rows: Vec<DeployerReputationRow> = sqlx::query_as(&query).fetch_all(&self.pool).await?;

        Ok(rows.into_iter().map(DeployerReputation::from).collect())
    }

    /// 保存DEV部署的代币
    pub async fn save_deployer_token(&self, token: &DeployerToken) -> Result<(), sqlx::Error> {
        let chain = token.chain.display_name().to_lowercase();

        sqlx::query(
            r#"
            INSERT INTO deployer_tokens (
                id, deployer_address, token_address, chain, token_symbol, token_name,
                max_market_cap, current_market_cap, is_rugged, rug_type, deployed_at, rugged_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(token_address, chain) DO UPDATE SET
                max_market_cap = MAX(deployer_tokens.max_market_cap, excluded.max_market_cap),
                current_market_cap = excluded.current_market_cap,
                is_rugged = excluded.is_rugged,
                rug_type = excluded.rug_type,
                rugged_at = excluded.rugged_at
            "#,
        )
        .bind(&token.id)
        .bind(&token.deployer_address)
        .bind(&token.token_address)
        .bind(&chain)
        .bind(&token.token_symbol)
        .bind(&token.token_name)
        .bind(token.max_market_cap)
        .bind(token.current_market_cap)
        .bind(if token.is_rugged { 1 } else { 0 })
        .bind(&token.rug_type)
        .bind(token.deployed_at.to_rfc3339())
        .bind(token.rugged_at.map(|dt| dt.to_rfc3339()))
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// 获取DEV部署的代币列表
    pub async fn get_deployer_tokens(
        &self,
        deployer_address: &str,
        chain: Option<Chain>,
        limit: Option<u32>,
    ) -> Result<Vec<DeployerToken>, sqlx::Error> {
        let mut query = String::from("SELECT * FROM deployer_tokens WHERE deployer_address = ?");

        if let Some(c) = chain {
            query.push_str(&format!(
                " AND chain = '{}'",
                c.display_name().to_lowercase()
            ));
        }

        query.push_str(" ORDER BY deployed_at DESC");

        if let Some(l) = limit {
            query.push_str(&format!(" LIMIT {}", l));
        }

        let rows: Vec<DeployerTokenRow> = sqlx::query_as(&query)
            .bind(deployer_address)
            .fetch_all(&self.pool)
            .await?;

        Ok(rows.into_iter().map(DeployerToken::from).collect())
    }

    // ==================== 筹码分布相关 (v5.0 新增) ====================

    /// 保存筹码分布
    pub async fn save_chips_distribution(
        &self,
        chips: &ChipsDistribution,
    ) -> Result<(), sqlx::Error> {
        let chain = chips.chain.display_name().to_lowercase();

        sqlx::query(
            r#"
            INSERT INTO chips_distribution (
                id, chain, token_address, total_holders, top1_percent, top5_percent,
                top10_percent, top20_percent, top50_percent, dev_holding_percent,
                sniper_holding_percent, smart_money_holding_percent, concentration_score, updated_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(token_address, chain) DO UPDATE SET
                total_holders = excluded.total_holders,
                top1_percent = excluded.top1_percent,
                top5_percent = excluded.top5_percent,
                top10_percent = excluded.top10_percent,
                top20_percent = excluded.top20_percent,
                top50_percent = excluded.top50_percent,
                dev_holding_percent = excluded.dev_holding_percent,
                sniper_holding_percent = excluded.sniper_holding_percent,
                smart_money_holding_percent = excluded.smart_money_holding_percent,
                concentration_score = excluded.concentration_score,
                updated_at = excluded.updated_at
            "#,
        )
        .bind(&chips.id)
        .bind(&chain)
        .bind(&chips.token_address)
        .bind(chips.total_holders as i32)
        .bind(chips.top1_percent)
        .bind(chips.top5_percent)
        .bind(chips.top10_percent)
        .bind(chips.top20_percent)
        .bind(chips.top50_percent)
        .bind(chips.dev_holding_percent)
        .bind(chips.sniper_holding_percent)
        .bind(chips.smart_money_holding_percent)
        .bind(chips.concentration_score)
        .bind(chips.updated_at.to_rfc3339())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// 获取筹码分布
    pub async fn get_chips_distribution(
        &self,
        token_address: &str,
        chain: Chain,
    ) -> Result<Option<ChipsDistribution>, sqlx::Error> {
        let chain_str = chain.display_name().to_lowercase();
        let row: Option<ChipsDistributionRow> = sqlx::query_as(
            "SELECT * FROM chips_distribution WHERE token_address = ? AND chain = ?",
        )
        .bind(token_address)
        .bind(&chain_str)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(ChipsDistribution::from))
    }

    /// 保存钱包集群
    pub async fn save_wallet_cluster(&self, cluster: &WalletCluster) -> Result<(), sqlx::Error> {
        let chain = cluster.chain.display_name().to_lowercase();
        let wallets_json =
            serde_json::to_string(&cluster.wallet_addresses).unwrap_or_else(|_| "[]".to_string());

        sqlx::query(
            r#"
            INSERT INTO wallet_clusters (
                id, chain, token_address, cluster_id, wallet_addresses,
                total_holding_percent, cluster_type, confidence, detected_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(token_address, chain, cluster_id) DO UPDATE SET
                wallet_addresses = excluded.wallet_addresses,
                total_holding_percent = excluded.total_holding_percent,
                cluster_type = excluded.cluster_type,
                confidence = excluded.confidence
            "#,
        )
        .bind(&cluster.id)
        .bind(&chain)
        .bind(&cluster.token_address)
        .bind(&cluster.cluster_id)
        .bind(&wallets_json)
        .bind(cluster.total_holding_percent)
        .bind(cluster.cluster_type.as_str())
        .bind(cluster.confidence)
        .bind(cluster.detected_at.to_rfc3339())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// 获取钱包集群
    pub async fn get_wallet_clusters(
        &self,
        token_address: &str,
        chain: Chain,
    ) -> Result<Vec<WalletCluster>, sqlx::Error> {
        let chain_str = chain.display_name().to_lowercase();

        let rows: Vec<WalletClusterRow> = sqlx::query_as(
            "SELECT * FROM wallet_clusters WHERE token_address = ? AND chain = ? ORDER BY total_holding_percent DESC"
        )
        .bind(token_address)
        .bind(&chain_str)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(WalletCluster::from).collect())
    }

    // ==================== 回测相关 (v5.0 新增) ====================

    /// 保存回测结果
    pub async fn save_backtest_result(&self, result: &BacktestResult) -> Result<(), sqlx::Error> {
        let chain = result.chain.map(|c| c.display_name().to_lowercase());
        let params_json = result.strategy_params.to_string();

        sqlx::query(
            r#"
            INSERT INTO backtest_results (
                id, strategy_name, strategy_params, chain, start_date, end_date,
                initial_capital, final_capital, total_return, total_trades,
                winning_trades, losing_trades, win_rate, profit_factor, max_drawdown,
                sharpe_ratio, sortino_ratio, avg_trade_return, avg_win, avg_loss, created_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(&result.id)
        .bind(&result.strategy_name)
        .bind(&params_json)
        .bind(&chain)
        .bind(result.start_date.to_rfc3339())
        .bind(result.end_date.to_rfc3339())
        .bind(result.initial_capital)
        .bind(result.final_capital)
        .bind(result.total_return)
        .bind(result.total_trades as i32)
        .bind(result.winning_trades as i32)
        .bind(result.losing_trades as i32)
        .bind(result.win_rate)
        .bind(result.profit_factor)
        .bind(result.max_drawdown)
        .bind(result.sharpe_ratio)
        .bind(result.sortino_ratio)
        .bind(result.avg_trade_return)
        .bind(result.avg_win)
        .bind(result.avg_loss)
        .bind(result.created_at.to_rfc3339())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// 获取回测结果列表
    pub async fn get_backtest_results(
        &self,
        strategy_name: Option<&str>,
        limit: Option<u32>,
    ) -> Result<Vec<BacktestResult>, sqlx::Error> {
        let mut query = String::from("SELECT * FROM backtest_results WHERE 1=1");

        if let Some(name) = strategy_name {
            query.push_str(&format!(" AND strategy_name = '{}'", name));
        }

        query.push_str(" ORDER BY created_at DESC");

        if let Some(l) = limit {
            query.push_str(&format!(" LIMIT {}", l));
        }

        let rows: Vec<BacktestResultRow> = sqlx::query_as(&query).fetch_all(&self.pool).await?;

        Ok(rows.into_iter().map(BacktestResult::from).collect())
    }

    /// 保存回测交易
    pub async fn save_backtest_trade(&self, trade: &BacktestTrade) -> Result<(), sqlx::Error> {
        let chain = trade.chain.display_name().to_lowercase();

        sqlx::query(
            r#"
            INSERT INTO backtest_trades (
                id, backtest_id, token_address, chain, entry_price, exit_price,
                position_size, pnl, pnl_percent, entry_time, exit_time,
                entry_reason, exit_reason
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(&trade.id)
        .bind(&trade.backtest_id)
        .bind(&trade.token_address)
        .bind(&chain)
        .bind(trade.entry_price)
        .bind(trade.exit_price)
        .bind(trade.position_size)
        .bind(trade.pnl)
        .bind(trade.pnl_percent)
        .bind(trade.entry_time.to_rfc3339())
        .bind(trade.exit_time.to_rfc3339())
        .bind(&trade.entry_reason)
        .bind(&trade.exit_reason)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// 获取回测交易列表
    pub async fn get_backtest_trades(
        &self,
        backtest_id: &str,
    ) -> Result<Vec<BacktestTrade>, sqlx::Error> {
        let rows: Vec<BacktestTradeRow> = sqlx::query_as(
            "SELECT * FROM backtest_trades WHERE backtest_id = ? ORDER BY entry_time ASC",
        )
        .bind(backtest_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(BacktestTrade::from).collect())
    }
}

// ==================== 单元测试 ====================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::init_schema;
    use chrono::Utc;
    use common::{AddressGrade, Chain, RiskLevel, SignalStrength, SignalType, WalletStats};

    async fn setup_test_db() -> Repository {
        let pool = sqlx::sqlite::SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("Failed to create test database");

        init_schema(&pool).await.expect("Failed to init schema");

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
            wallet_address: Some("0xwallet123".to_string()),
            wallet_grade: Some("A".to_string()),
            tx_hash: Some("0xtx123".to_string()),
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
        repo.save_address(&address)
            .await
            .expect("Failed to save address");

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
        repo.save_address(&address)
            .await
            .expect("Failed to save address");

        // 更新
        address.score = 95.0;
        address.grade = AddressGrade::S;
        address.stats.total_pnl = 100000.0;
        repo.save_address(&address)
            .await
            .expect("Failed to update address");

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

        repo.save_address(&address)
            .await
            .expect("Failed to save address");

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
        repo.save_signal(&signal)
            .await
            .expect("Failed to save signal");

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
