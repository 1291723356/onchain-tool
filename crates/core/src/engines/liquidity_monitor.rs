//! 流动性监控引擎

use crate::algorithms::{LiquidityAnalysis, LiquidityAnalyzer, PoolData};
use chrono::{DateTime, Utc};
use common::Chain;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{debug, info, warn};

/// 流动性监控引擎
pub struct LiquidityMonitor {
    analyzer: LiquidityAnalyzer,
    /// 缓存的池子数据
    pool_cache: Arc<RwLock<HashMap<String, CachedPool>>>,
    /// 流动性变化历史
    change_history: Arc<RwLock<Vec<LiquidityChangeRecord>>>,
    /// 配置
    config: LiquidityMonitorConfig,
}

/// 监控配置
#[derive(Debug, Clone)]
pub struct LiquidityMonitorConfig {
    /// 缓存过期时间 (秒)
    pub cache_ttl_seconds: u64,
    /// 最大历史记录数
    pub max_history_records: usize,
    /// 变化通知阈值 (%)
    pub change_notification_threshold: f64,
}

impl Default for LiquidityMonitorConfig {
    fn default() -> Self {
        Self {
            cache_ttl_seconds: 60,
            max_history_records: 1000,
            change_notification_threshold: 10.0,
        }
    }
}

/// 缓存的池子数据
#[derive(Debug, Clone)]
struct CachedPool {
    pool: PoolData,
    analysis: LiquidityAnalysis,
    cached_at: DateTime<Utc>,
}

/// 流动性变化记录
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiquidityChangeRecord {
    pub pool_address: String,
    pub token_address: String,
    pub chain: Chain,
    pub event_type: LiquidityEventType,
    pub change_percent: f64,
    pub change_usd: f64,
    pub liquidity_before: f64,
    pub liquidity_after: f64,
    pub tx_hash: Option<String>,
    pub wallet_address: Option<String>,
    pub timestamp: DateTime<Utc>,
}

/// 流动性事件类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LiquidityEventType {
    Add,
    Remove,
    LargeAdd,
    LargeRemove,
    RugPull,
}

impl LiquidityMonitor {
    pub fn new(config: LiquidityMonitorConfig) -> Self {
        Self {
            analyzer: LiquidityAnalyzer::new(),
            pool_cache: Arc::new(RwLock::new(HashMap::new())),
            change_history: Arc::new(RwLock::new(Vec::new())),
            config,
        }
    }

    /// 分析流动性池
    pub async fn analyze_pool(&self, pool: &PoolData) -> LiquidityAnalysis {
        let cache_key = format!("{}:{}", pool.pair_address, pool.token_address);

        // 检查缓存
        {
            let cache = self.pool_cache.read().await;
            if let Some(cached) = cache.get(&cache_key) {
                let age = (Utc::now() - cached.cached_at).num_seconds() as u64;
                if age < self.config.cache_ttl_seconds {
                    debug!("Using cached analysis for pool {}", pool.pair_address);
                    return cached.analysis.clone();
                }
            }
        }

        // 执行分析
        let analysis = self.analyzer.analyze(pool);

        // 更新缓存
        {
            let mut cache = self.pool_cache.write().await;
            cache.insert(
                cache_key,
                CachedPool {
                    pool: pool.clone(),
                    analysis: analysis.clone(),
                    cached_at: Utc::now(),
                },
            );
        }

        analysis
    }

    /// 更新池子数据并检测变化
    pub async fn update_pool(
        &self,
        pool: &PoolData,
        chain: Chain,
        tx_hash: Option<String>,
        wallet_address: Option<String>,
    ) -> Option<LiquidityChangeRecord> {
        let cache_key = format!("{}:{}", pool.pair_address, pool.token_address);

        // 获取之前的数据
        let previous_liquidity = {
            let cache = self.pool_cache.read().await;
            cache.get(&cache_key).map(|c| c.pool.total_liquidity_usd)
        };

        // 检测变化
        let change_record = if let Some(prev_liq) = previous_liquidity {
            if let Some(event) = self
                .analyzer
                .detect_liquidity_change(prev_liq, pool.total_liquidity_usd)
            {
                let event_type = self.classify_event(&event, prev_liq, pool.total_liquidity_usd);

                let record = LiquidityChangeRecord {
                    pool_address: pool.pair_address.clone(),
                    token_address: pool.token_address.clone(),
                    chain,
                    event_type,
                    change_percent: event.change_percent,
                    change_usd: event.change_usd,
                    liquidity_before: prev_liq,
                    liquidity_after: pool.total_liquidity_usd,
                    tx_hash,
                    wallet_address,
                    timestamp: Utc::now(),
                };

                // 记录历史
                self.record_change(&record).await;

                // 如果变化超过阈值，返回记录
                if event.change_percent.abs() >= self.config.change_notification_threshold {
                    Some(record)
                } else {
                    None
                }
            } else {
                None
            }
        } else {
            None
        };

        // 更新缓存
        let analysis = self.analyzer.analyze(pool);
        {
            let mut cache = self.pool_cache.write().await;
            cache.insert(
                cache_key,
                CachedPool {
                    pool: pool.clone(),
                    analysis,
                    cached_at: Utc::now(),
                },
            );
        }

        change_record
    }

    /// 分类事件类型
    fn classify_event(
        &self,
        event: &crate::algorithms::LiquidityChangeEvent,
        before: f64,
        after: f64,
    ) -> LiquidityEventType {
        let is_add = after > before;
        let change_percent = event.change_percent.abs();

        // 检测 rug pull (撤出超过80%流动性)
        if !is_add && change_percent >= 80.0 {
            return LiquidityEventType::RugPull;
        }

        // 大额变化 (超过30%)
        if change_percent >= 30.0 {
            if is_add {
                LiquidityEventType::LargeAdd
            } else {
                LiquidityEventType::LargeRemove
            }
        } else if is_add {
            LiquidityEventType::Add
        } else {
            LiquidityEventType::Remove
        }
    }

    /// 记录变化
    async fn record_change(&self, record: &LiquidityChangeRecord) {
        let mut history = self.change_history.write().await;
        history.push(record.clone());

        // 限制历史记录数量
        if history.len() > self.config.max_history_records {
            history.remove(0);
        }

        // 记录日志
        match record.event_type {
            LiquidityEventType::RugPull => {
                warn!(
                    "RUG PULL detected! Pool: {}, Change: {:.1}%",
                    record.pool_address, record.change_percent
                );
            }
            LiquidityEventType::LargeRemove => {
                warn!(
                    "Large liquidity removal: Pool: {}, Change: {:.1}%",
                    record.pool_address, record.change_percent
                );
            }
            LiquidityEventType::LargeAdd => {
                info!(
                    "Large liquidity add: Pool: {}, Change: {:.1}%",
                    record.pool_address, record.change_percent
                );
            }
            _ => {
                debug!(
                    "Liquidity change: Pool: {}, Change: {:.1}%",
                    record.pool_address, record.change_percent
                );
            }
        }
    }

    /// 获取流动性变化历史
    pub async fn get_change_history(
        &self,
        token_address: Option<&str>,
        chain: Option<Chain>,
        limit: Option<usize>,
    ) -> Vec<LiquidityChangeRecord> {
        let history = self.change_history.read().await;

        let filtered: Vec<LiquidityChangeRecord> = history
            .iter()
            .filter(|r| {
                let token_match = token_address.map_or(true, |t| r.token_address == t);
                let chain_match = chain.map_or(true, |c| r.chain == c);
                token_match && chain_match
            })
            .rev()
            .take(limit.unwrap_or(100))
            .cloned()
            .collect();

        filtered
    }

    /// 获取流动性预警
    pub async fn get_alerts(&self, min_change_percent: f64) -> Vec<LiquidityChangeRecord> {
        let history = self.change_history.read().await;

        history
            .iter()
            .filter(|r| r.change_percent.abs() >= min_change_percent)
            .rev()
            .take(50)
            .cloned()
            .collect()
    }

    /// 计算滑点影响
    pub fn calculate_price_impact(&self, amount_usd: f64, pool: &PoolData) -> PriceImpactResult {
        let slippage = self.analyzer.estimate_slippage(amount_usd, pool);

        let impact_level = if slippage >= 10.0 {
            PriceImpactLevel::Critical
        } else if slippage >= 5.0 {
            PriceImpactLevel::High
        } else if slippage >= 2.0 {
            PriceImpactLevel::Medium
        } else {
            PriceImpactLevel::Low
        };

        let effective_price = pool.price_usd * (1.0 + slippage / 100.0);
        let price_after = pool.price_usd * (1.0 + slippage / 100.0);

        PriceImpactResult {
            amount_usd,
            slippage_percent: slippage,
            impact_level,
            effective_price,
            price_before: pool.price_usd,
            price_after,
            recommendation: self.get_recommendation(slippage, amount_usd, pool),
        }
    }

    /// 获取交易建议
    fn get_recommendation(&self, slippage: f64, amount: f64, pool: &PoolData) -> String {
        if slippage >= 10.0 {
            format!("滑点过高 ({:.1}%)，建议分批交易或等待流动性改善", slippage)
        } else if slippage >= 5.0 {
            let suggested_amount = amount * 0.5;
            format!(
                "滑点较高 ({:.1}%)，建议减少交易金额至 ${:.0}",
                slippage, suggested_amount
            )
        } else if pool.total_liquidity_usd < 50_000.0 {
            "流动性较低，建议小额交易并设置滑点保护".to_string()
        } else {
            "交易条件良好".to_string()
        }
    }

    /// 清理过期缓存
    pub async fn cleanup_cache(&self) {
        let mut cache = self.pool_cache.write().await;
        let now = Utc::now();

        cache.retain(|_, v| {
            let age = (now - v.cached_at).num_seconds() as u64;
            age < self.config.cache_ttl_seconds * 10 // 保留10倍TTL的数据
        });
    }

    /// 获取缓存统计
    pub async fn get_cache_stats(&self) -> CacheStats {
        let cache = self.pool_cache.read().await;
        let history = self.change_history.read().await;

        CacheStats {
            cached_pools: cache.len(),
            history_records: history.len(),
        }
    }
}

/// 价格影响结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceImpactResult {
    pub amount_usd: f64,
    pub slippage_percent: f64,
    pub impact_level: PriceImpactLevel,
    pub effective_price: f64,
    pub price_before: f64,
    pub price_after: f64,
    pub recommendation: String,
}

/// 价格影响等级
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PriceImpactLevel {
    Low,
    Medium,
    High,
    Critical,
}

/// 缓存统计
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheStats {
    pub cached_pools: usize,
    pub history_records: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_pool() -> PoolData {
        PoolData {
            pair_address: "0xpair123".to_string(),
            token_address: "0xtoken123".to_string(),
            dex: "uniswap".to_string(),
            base_reserve: 1_000_000.0,
            quote_reserve: 100_000.0,
            total_liquidity_usd: 200_000.0,
            price_usd: 0.1,
            volume_24h: 50_000.0,
        }
    }

    #[tokio::test]
    async fn test_analyze_pool() {
        let monitor = LiquidityMonitor::new(LiquidityMonitorConfig::default());
        let pool = create_test_pool();

        let analysis = monitor.analyze_pool(&pool).await;

        assert!(analysis.health_score > 0.0);
        assert_eq!(analysis.pool_address, "0xpair123");
    }

    #[tokio::test]
    async fn test_detect_rug_pull() {
        let monitor = LiquidityMonitor::new(LiquidityMonitorConfig::default());
        let mut pool = create_test_pool();

        // 初始化缓存
        monitor.analyze_pool(&pool).await;

        // 模拟 rug pull
        pool.total_liquidity_usd = 10_000.0; // 95% 撤出

        let change = monitor
            .update_pool(&pool, Chain::Ethereum, None, None)
            .await;

        assert!(change.is_some());
        let change = change.unwrap();
        assert_eq!(change.event_type, LiquidityEventType::RugPull);
    }

    #[tokio::test]
    async fn test_price_impact() {
        let monitor = LiquidityMonitor::new(LiquidityMonitorConfig::default());
        let pool = create_test_pool();

        let impact = monitor.calculate_price_impact(10_000.0, &pool);

        assert!(impact.slippage_percent > 0.0);
        assert!(impact.effective_price >= pool.price_usd);
    }
}
