//! 聪明钱追踪器 - 追踪多个聪明钱同时买入的情况

use super::ScanEvent;
use common::Chain;
use std::collections::HashMap;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;

/// 买入记录
#[derive(Debug, Clone)]
struct BuyRecord {
    wallet_address: String,
    amount_usd: f64,
    timestamp: Instant,
}

/// 代币买入追踪
#[derive(Debug, Clone)]
struct TokenBuys {
    token_symbol: String,
    buys: Vec<BuyRecord>,
}

/// 聪明钱追踪器
pub struct SmartMoneyTracker {
    /// 代币买入记录 (token_address -> TokenBuys)
    token_buys: RwLock<HashMap<String, TokenBuys>>,
    /// 时间窗口 (秒)
    window_seconds: u64,
    /// 触发多聪明钱事件的最小数量
    min_count: u32,
    /// 已触发的事件 (避免重复)
    triggered: RwLock<HashMap<String, Instant>>,
}

impl SmartMoneyTracker {
    pub fn new(window_seconds: u64, min_count: u32) -> Self {
        Self {
            token_buys: RwLock::new(HashMap::new()),
            window_seconds,
            min_count,
            triggered: RwLock::new(HashMap::new()),
        }
    }

    /// 记录买入
    pub async fn record_buy(
        &self,
        token_address: &str,
        token_symbol: &str,
        wallet_address: &str,
        amount_usd: f64,
    ) {
        let mut token_buys = self.token_buys.write().await;

        let entry = token_buys
            .entry(token_address.to_lowercase())
            .or_insert_with(|| TokenBuys {
                token_symbol: token_symbol.to_string(),
                buys: Vec::new(),
            });

        entry.buys.push(BuyRecord {
            wallet_address: wallet_address.to_string(),
            amount_usd,
            timestamp: Instant::now(),
        });

        // 清理过期记录
        let cutoff = Instant::now() - Duration::from_secs(self.window_seconds);
        entry.buys.retain(|b| b.timestamp > cutoff);
    }

    /// 检查是否有多聪明钱同时买入
    pub async fn check_multi_buys(&self) -> Vec<ScanEvent> {
        let mut events = Vec::new();
        let token_buys = self.token_buys.read().await;
        let mut triggered = self.triggered.write().await;

        let cutoff = Instant::now() - Duration::from_secs(self.window_seconds);
        let trigger_cooldown = Duration::from_secs(self.window_seconds * 2);

        for (token_address, token_data) in token_buys.iter() {
            // 过滤时间窗口内的买入
            let recent_buys: Vec<&BuyRecord> = token_data
                .buys
                .iter()
                .filter(|b| b.timestamp > cutoff)
                .collect();

            // 统计不同钱包数量
            let unique_wallets: Vec<String> = recent_buys
                .iter()
                .map(|b| b.wallet_address.clone())
                .collect::<std::collections::HashSet<_>>()
                .into_iter()
                .collect();

            if unique_wallets.len() >= self.min_count as usize {
                // 检查是否已触发过
                let last_trigger = triggered.get(token_address);
                if let Some(last) = last_trigger {
                    if last.elapsed() < trigger_cooldown {
                        continue;
                    }
                }

                // 计算总金额
                let total_amount: f64 = recent_buys.iter().map(|b| b.amount_usd).sum();

                events.push(ScanEvent::MultipleSmartMoneyBuy {
                    chain: Chain::Bsc, // TODO: 支持多链
                    token_address: token_address.clone(),
                    token_symbol: token_data.token_symbol.clone(),
                    smart_money_count: unique_wallets.len() as u32,
                    total_amount_usd: total_amount,
                    wallets: unique_wallets,
                });

                // 记录触发时间
                triggered.insert(token_address.clone(), Instant::now());
            }
        }

        events
    }

    /// 清理过期数据
    pub async fn cleanup(&self) {
        let mut token_buys = self.token_buys.write().await;
        let cutoff = Instant::now() - Duration::from_secs(self.window_seconds * 2);

        // 清理过期的买入记录
        for (_, token_data) in token_buys.iter_mut() {
            token_data.buys.retain(|b| b.timestamp > cutoff);
        }

        // 移除空的代币记录
        token_buys.retain(|_, v| !v.buys.is_empty());

        // 清理过期的触发记录
        let mut triggered = self.triggered.write().await;
        let trigger_cutoff = Instant::now() - Duration::from_secs(self.window_seconds * 4);
        triggered.retain(|_, v| *v > trigger_cutoff);
    }

    /// 获取统计信息
    pub async fn get_stats(&self) -> TrackerStats {
        let token_buys = self.token_buys.read().await;
        let triggered = self.triggered.read().await;

        let total_buys: usize = token_buys.values().map(|v| v.buys.len()).sum();

        TrackerStats {
            tracked_tokens: token_buys.len(),
            total_buys,
            triggered_events: triggered.len(),
        }
    }
}

/// 追踪器统计
#[derive(Debug, Clone)]
pub struct TrackerStats {
    pub tracked_tokens: usize,
    pub total_buys: usize,
    pub triggered_events: usize,
}
