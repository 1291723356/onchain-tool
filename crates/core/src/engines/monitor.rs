//! 实时监控引擎

use crate::engines::AiSignalEngine;
use common::{Chain, Signal, WsMessage};
use db::Repository;
use std::collections::HashSet;
use std::sync::Arc;
use tokio::sync::broadcast;
use tracing::{debug, error, info, warn};

/// 监控引擎
pub struct MonitorEngine {
    signal_engine: Arc<AiSignalEngine>,
    repo: Arc<Repository>,
    /// 监控的地址集合
    watched_addresses: HashSet<String>,
    /// 监控的代币集合
    watched_tokens: HashSet<String>,
    /// 信号广播通道
    signal_tx: broadcast::Sender<WsMessage>,
    /// 是否正在运行
    running: bool,
}

impl MonitorEngine {
    pub fn new(
        signal_engine: Arc<AiSignalEngine>,
        repo: Arc<Repository>,
    ) -> (Self, broadcast::Receiver<WsMessage>) {
        let (signal_tx, signal_rx) = broadcast::channel(1000);

        let engine = Self {
            signal_engine,
            repo,
            watched_addresses: HashSet::new(),
            watched_tokens: HashSet::new(),
            signal_tx,
            running: false,
        };

        (engine, signal_rx)
    }

    /// 获取信号接收器
    pub fn subscribe(&self) -> broadcast::Receiver<WsMessage> {
        self.signal_tx.subscribe()
    }

    /// 添加监控地址
    pub fn watch_address(&mut self, address: String) {
        self.watched_addresses.insert(address.clone());
        info!("Added address to watchlist: {}", address);
    }

    /// 移除监控地址
    pub fn unwatch_address(&mut self, address: &str) {
        self.watched_addresses.remove(address);
        info!("Removed address from watchlist: {}", address);
    }

    /// 添加监控代币
    pub fn watch_token(&mut self, address: String) {
        self.watched_tokens.insert(address.clone());
        info!("Added token to watchlist: {}", address);
    }

    /// 移除监控代币
    pub fn unwatch_token(&mut self, address: &str) {
        self.watched_tokens.remove(address);
        info!("Removed token from watchlist: {}", address);
    }

    /// 获取监控的地址列表
    pub fn get_watched_addresses(&self) -> Vec<String> {
        self.watched_addresses.iter().cloned().collect()
    }

    /// 获取监控的代币列表
    pub fn get_watched_tokens(&self) -> Vec<String> {
        self.watched_tokens.iter().cloned().collect()
    }

    /// 处理新交易
    pub async fn process_transaction(
        &self,
        wallet_address: &str,
        token_address: &str,
        token_symbol: &str,
        chain: Chain,
        amount_usd: f64,
        is_buy: bool,
    ) {
        // 检查是否在监控列表中
        let is_watched_address = self.watched_addresses.contains(wallet_address);
        let is_watched_token = self.watched_tokens.contains(token_address);

        if !is_watched_address && !is_watched_token {
            return;
        }

        debug!(
            "Processing transaction: {} {} {} on {}",
            if is_buy { "buy" } else { "sell" },
            token_symbol,
            amount_usd,
            chain
        );

        // 生成信号
        if let Some(signal) = self
            .signal_engine
            .analyze_transaction(
                wallet_address,
                token_address,
                token_symbol,
                chain,
                amount_usd,
                is_buy,
            )
            .await
        {
            // 保存信号
            if let Err(e) = self.repo.save_signal(&signal).await {
                error!("Failed to save signal: {}", e);
            }

            // 广播信号
            self.broadcast_signal(signal);
        }
    }

    /// 广播信号
    fn broadcast_signal(&self, signal: Signal) {
        let msg = WsMessage::NewSignal(signal);
        if let Err(e) = self.signal_tx.send(msg) {
            warn!("Failed to broadcast signal: {}", e);
        }
    }

    /// 广播价格更新
    pub fn broadcast_price_update(
        &self,
        token_address: &str,
        chain: Chain,
        price: f64,
        change_24h: f64,
    ) {
        let msg = WsMessage::PriceUpdate {
            token_address: token_address.to_string(),
            chain,
            price,
            change_24h,
        };
        if let Err(e) = self.signal_tx.send(msg) {
            debug!("No subscribers for price update: {}", e);
        }
    }

    /// 加载监控列表
    pub async fn load_watchlist(&mut self) -> anyhow::Result<()> {
        let items = self.repo.get_watchlist(None).await?;

        for item in items {
            match item.item_type {
                db::WatchlistItemType::Address => {
                    self.watched_addresses.insert(item.item_address);
                }
                db::WatchlistItemType::Token => {
                    self.watched_tokens.insert(item.item_address);
                }
            }
        }

        info!(
            "Loaded watchlist: {} addresses, {} tokens",
            self.watched_addresses.len(),
            self.watched_tokens.len()
        );

        Ok(())
    }

    /// 获取最近信号
    pub async fn get_recent_signals(&self, limit: u32) -> anyhow::Result<Vec<Signal>> {
        let filter = common::SignalFilter {
            limit: Some(limit),
            ..Default::default()
        };
        let signals = self.repo.get_signals(filter).await?;
        Ok(signals)
    }

    /// 获取未读信号数量
    pub async fn get_unread_count(&self) -> anyhow::Result<i64> {
        let filter = common::SignalFilter {
            unread_only: Some(true),
            ..Default::default()
        };
        let signals = self.repo.get_signals(filter).await?;
        Ok(signals.len() as i64)
    }
}

/// 监控配置
#[derive(Debug, Clone)]
pub struct MonitorConfig {
    /// 最小交易金额
    pub min_amount_usd: f64,
    /// 是否监控所有聪明钱
    pub watch_all_smart_money: bool,
    /// 聪明钱最低评分
    pub smart_money_min_score: f64,
    /// 是否启用 AI 分析
    pub enable_ai_analysis: bool,
}

impl Default for MonitorConfig {
    fn default() -> Self {
        Self {
            min_amount_usd: 1000.0,
            watch_all_smart_money: true,
            smart_money_min_score: 70.0,
            enable_ai_analysis: true,
        }
    }
}
