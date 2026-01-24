//! 定时任务调度

use core::{AddressScreener, CacheManager, DiscoveryEngine, MonitorEngine, TrendingAnalyzer};
use std::sync::Arc;
use tokio::time::{interval, Duration};
use tracing::{error, info};

/// 定时任务调度器
pub struct Scheduler {
    address_screener: Arc<AddressScreener>,
    trending_analyzer: Arc<TrendingAnalyzer>,
    discovery_engine: Arc<DiscoveryEngine>,
    cache_manager: Arc<CacheManager>,
}

impl Scheduler {
    pub fn new(
        address_screener: Arc<AddressScreener>,
        trending_analyzer: Arc<TrendingAnalyzer>,
        discovery_engine: Arc<DiscoveryEngine>,
        cache_manager: Arc<CacheManager>,
    ) -> Self {
        Self {
            address_screener,
            trending_analyzer,
            discovery_engine,
            cache_manager,
        }
    }

    /// 启动所有定时任务
    pub fn start(self: Arc<Self>) {
        info!("Starting scheduler...");

        // 缓存清理任务 (每 5 分钟)
        let scheduler = self.clone();
        tokio::spawn(async move {
            let mut interval = interval(Duration::from_secs(300));
            loop {
                interval.tick().await;
                scheduler.cache_manager.cleanup_all();
                info!("Cache cleanup completed");
            }
        });

        // 地址评分刷新任务 (每 30 分钟)
        let scheduler = self.clone();
        tokio::spawn(async move {
            let mut interval = interval(Duration::from_secs(1800));
            loop {
                interval.tick().await;
                match scheduler.address_screener.refresh_all_scores().await {
                    Ok(count) => info!("Refreshed {} address scores", count),
                    Err(e) => error!("Failed to refresh address scores: {}", e),
                }
            }
        });

        // 趋势数据预热任务 (每 1 分钟)
        let scheduler = self.clone();
        tokio::spawn(async move {
            let mut interval = interval(Duration::from_secs(60));
            loop {
                interval.tick().await;
                // 预热 Solana 趋势数据
                if let Err(e) = scheduler
                    .trending_analyzer
                    .get_trending_tokens(common::Chain::Solana, 50)
                    .await
                {
                    error!("Failed to warm up Solana trending: {}", e);
                }
            }
        });

        // 新代币发现任务 (每 2 分钟)
        let scheduler = self.clone();
        tokio::spawn(async move {
            let mut interval = interval(Duration::from_secs(120));
            loop {
                interval.tick().await;
                if let Err(e) = scheduler
                    .discovery_engine
                    .get_new_pairs(common::Chain::Solana, 50)
                    .await
                {
                    error!("Failed to discover new pairs: {}", e);
                }
            }
        });

        info!("Scheduler started with all tasks");
    }
}

/// 简单的定时任务 (不依赖外部 crate)
pub async fn run_periodic_task<F, Fut>(name: &str, interval_secs: u64, task: F)
where
    F: Fn() -> Fut + Send + 'static,
    Fut: std::future::Future<Output = ()> + Send,
{
    let name = name.to_string();
    tokio::spawn(async move {
        let mut interval = interval(Duration::from_secs(interval_secs));
        loop {
            interval.tick().await;
            info!("Running periodic task: {}", name);
            task().await;
        }
    });
}
