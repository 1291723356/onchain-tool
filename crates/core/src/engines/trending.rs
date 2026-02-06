//! 趋势分析器

use crate::algorithms::TrendingAggregator;
use crate::services::{DexScreenerService, PythonGmgnClient};
use common::{Chain, TrendingToken};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{debug, info, warn};

/// 支持的时间框架
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Timeframe {
    /// 1 分钟
    M1,
    /// 5 分钟
    M5,
    /// 1 小时
    H1,
    /// 6 小时
    H6,
    /// 24 小时
    H24,
}

impl Timeframe {
    /// 获取 API 路径标识
    pub fn api_path(&self) -> &'static str {
        match self {
            Timeframe::M1 => "1m",
            Timeframe::M5 => "5m",
            Timeframe::H1 => "1h",
            Timeframe::H6 => "6h",
            Timeframe::H24 => "24h",
        }
    }

    /// 获取显示名称
    pub fn display_name(&self) -> &'static str {
        match self {
            Timeframe::M1 => "1 分钟",
            Timeframe::M5 => "5 分钟",
            Timeframe::H1 => "1 小时",
            Timeframe::H6 => "6 小时",
            Timeframe::H24 => "24 小时",
        }
    }

    /// 获取所有时间框架
    pub fn all() -> Vec<Timeframe> {
        vec![
            Timeframe::M1,
            Timeframe::M5,
            Timeframe::H1,
            Timeframe::H6,
            Timeframe::H24,
        ]
    }
}

/// 趋势分析器
/// 数据源优先级: DexScreener (100%稳定) > Python GMGN (40%成功率)
pub struct TrendingAnalyzer {
    dexscreener: Arc<DexScreenerService>,
    python_gmgn: PythonGmgnClient,
    aggregator: TrendingAggregator,
    /// 上一次的排名 (用于计算排名变化)
    previous_ranks: Arc<RwLock<HashMap<String, u32>>>,
    /// 多时间框架数据缓存
    timeframe_cache: Arc<RwLock<HashMap<(Chain, Timeframe), Vec<TrendingToken>>>>,
}

impl TrendingAnalyzer {
    pub fn new() -> Self {
        Self {
            dexscreener: Arc::new(DexScreenerService::new()),
            python_gmgn: PythonGmgnClient::new(),
            aggregator: TrendingAggregator::new(),
            previous_ranks: Arc::new(RwLock::new(HashMap::new())),
            timeframe_cache: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}

impl Default for TrendingAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

impl TrendingAnalyzer {
    /// 兼容旧接口
    pub fn with_gmgn(_gmgn: Arc<crate::services::GmgnService>) -> Self {
        Self::new()
    }

    /// 尝试使用 Python GMGN 客户端获取数据
    async fn try_python_gmgn(
        &self,
        chain: Chain,
        timeframe: Timeframe,
        limit: u32,
    ) -> Vec<TrendingToken> {
        match self
            .python_gmgn
            .get_trending_tokens(chain, timeframe.api_path(), limit)
            .await
        {
            Ok(tokens) => {
                info!(
                    "Python GMGN client succeeded, fetched {} tokens",
                    tokens.len()
                );
                tokens
            }
            Err(e) => {
                warn!("Python GMGN client failed: {}", e);
                Vec::new()
            }
        }
    }

    /// 获取趋势代币
    pub async fn get_trending_tokens(
        &self,
        chain: Chain,
        limit: u32,
    ) -> anyhow::Result<Vec<TrendingToken>> {
        self.get_trending_tokens_timeframe(chain, Timeframe::H1, limit)
            .await
    }

    /// 获取指定时间框架的趋势代币
    /// 数据源优先级: DexScreener > Python GMGN
    pub async fn get_trending_tokens_timeframe(
        &self,
        chain: Chain,
        timeframe: Timeframe,
        limit: u32,
    ) -> anyhow::Result<Vec<TrendingToken>> {
        // 首先尝试 DexScreener (100% 稳定)
        let mut trending = match self.dexscreener.get_trending_tokens(chain, limit).await {
            Ok(tokens) if !tokens.is_empty() => {
                info!(
                    "Fetched {} tokens from DexScreener for {}",
                    tokens.len(),
                    chain
                );
                tokens
            }
            Ok(_) => {
                // DexScreener 返回空数据，尝试 Python GMGN
                debug!("DexScreener returned empty, trying Python GMGN client");
                self.try_python_gmgn(chain, timeframe, limit).await
            }
            Err(e) => {
                // DexScreener 失败，尝试 Python GMGN
                warn!("DexScreener failed: {}, trying Python GMGN client", e);
                self.try_python_gmgn(chain, timeframe, limit).await
            }
        };

        // 获取上一次排名
        let previous_ranks = self.previous_ranks.read().await;

        // 计算排名变化
        for (i, token) in trending.iter_mut().enumerate() {
            let new_rank = (i + 1) as u32;
            let old_rank = previous_ranks
                .get(&token.token.address)
                .copied()
                .unwrap_or(new_rank);
            token.rank = new_rank;
            token.rank_change = old_rank as i32 - new_rank as i32;
        }

        // 更新排名记录
        drop(previous_ranks);
        let mut ranks = self.previous_ranks.write().await;
        ranks.clear();
        for token in &trending {
            ranks.insert(token.token.address.clone(), token.rank);
        }

        // 更新缓存
        drop(ranks);
        let mut cache = self.timeframe_cache.write().await;
        cache.insert((chain, timeframe), trending.clone());

        info!(
            "Fetched {} trending tokens for {} ({})",
            trending.len(),
            chain,
            timeframe.display_name()
        );

        Ok(trending)
    }

    /// 获取多时间框架聚合数据
    pub async fn get_multi_timeframe_trending(
        &self,
        chain: Chain,
        limit: u32,
    ) -> anyhow::Result<MultiTimeframeTrending> {
        let mut result = MultiTimeframeTrending {
            chain,
            timeframes: HashMap::new(),
            aggregated: Vec::new(),
        };

        // 获取所有时间框架的数据
        for tf in Timeframe::all() {
            match self.get_trending_tokens_timeframe(chain, tf, limit).await {
                Ok(tokens) => {
                    result.timeframes.insert(tf, tokens);
                }
                Err(e) => {
                    debug!(
                        "Failed to get trending for {} ({}): {}",
                        chain,
                        tf.display_name(),
                        e
                    );
                }
            }
        }

        // 聚合计算
        result.aggregated = self.aggregate_timeframes(&result.timeframes, limit);

        Ok(result)
    }

    /// 聚合多时间框架数据
    fn aggregate_timeframes(
        &self,
        timeframes: &HashMap<Timeframe, Vec<TrendingToken>>,
        limit: u32,
    ) -> Vec<AggregatedTrending> {
        // 收集所有代币地址
        let mut token_data: HashMap<String, AggregatedTrending> = HashMap::new();

        for (tf, tokens) in timeframes {
            for token in tokens {
                let entry = token_data
                    .entry(token.token.address.clone())
                    .or_insert_with(|| AggregatedTrending {
                        token: token.token.clone(),
                        timeframe_ranks: HashMap::new(),
                        avg_rank: 0.0,
                        consistency_count: 0,
                        total_volume: 0.0,
                        avg_buy_pressure: 0.0,
                        total_smart_money_flow: 0.0,
                        aggregated_score: 0.0,
                    });

                entry.timeframe_ranks.insert(*tf, token.rank);
                entry.total_volume += token.token.volume_24h;
                entry.avg_buy_pressure += token.buy_pressure;
                entry.total_smart_money_flow += token.smart_money_flow;
                entry.consistency_count += 1;
            }
        }

        // 计算聚合指标
        let timeframe_count = timeframes.len() as f64;
        for data in token_data.values_mut() {
            // 平均排名
            let rank_sum: u32 = data.timeframe_ranks.values().sum();
            data.avg_rank = rank_sum as f64 / data.timeframe_ranks.len() as f64;

            // 平均买入压力
            data.avg_buy_pressure /= data.consistency_count as f64;

            // 聚合得分 = 一致性 * (100 - 平均排名) + 聪明钱流入
            data.aggregated_score = (data.consistency_count as f64 / timeframe_count)
                * (100.0 - data.avg_rank.min(100.0))
                + data.total_smart_money_flow.max(0.0) / 1000.0;
        }

        // 按聚合得分排序
        let mut result: Vec<AggregatedTrending> = token_data.into_values().collect();
        result.sort_by(|a, b| {
            b.aggregated_score
                .partial_cmp(&a.aggregated_score)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        result.into_iter().take(limit as usize).collect()
    }

    /// 获取一致性高的趋势代币 (在多个时间框架都出现)
    pub async fn get_consistent_trending(
        &self,
        chain: Chain,
        min_consistency: u32,
        limit: u32,
    ) -> anyhow::Result<Vec<AggregatedTrending>> {
        let multi = self.get_multi_timeframe_trending(chain, 100).await?;

        Ok(multi
            .aggregated
            .into_iter()
            .filter(|t| t.consistency_count >= min_consistency)
            .take(limit as usize)
            .collect())
    }

    /// 获取所有链的趋势代币
    pub async fn get_all_trending(&self, limit_per_chain: u32) -> anyhow::Result<AllTrending> {
        let mut result = AllTrending::default();

        for chain in Chain::all() {
            match self.get_trending_tokens(chain, limit_per_chain).await {
                Ok(tokens) => match chain {
                    Chain::Solana => result.solana = tokens,
                    Chain::Ethereum => result.ethereum = tokens,
                    Chain::Bsc => result.bsc = tokens,
                    Chain::Base => result.base = tokens,
                    Chain::Tron => result.tron = tokens,
                },
                Err(e) => {
                    debug!("Failed to get trending for {}: {}", chain, e);
                }
            }
        }

        Ok(result)
    }

    /// 获取热门代币 (跨链聚合)
    pub async fn get_hot_tokens(&self, limit: u32) -> anyhow::Result<Vec<TrendingToken>> {
        let all = self.get_all_trending(50).await?;

        let mut all_tokens: Vec<TrendingToken> = Vec::new();
        all_tokens.extend(all.solana);
        all_tokens.extend(all.ethereum);
        all_tokens.extend(all.bsc);
        all_tokens.extend(all.base);
        all_tokens.extend(all.tron);

        // 按趋势得分排序
        all_tokens.sort_by(|a, b| {
            b.trending_score
                .partial_cmp(&a.trending_score)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        // 重新分配排名
        for (i, token) in all_tokens.iter_mut().enumerate() {
            token.rank = (i + 1) as u32;
        }

        Ok(all_tokens.into_iter().take(limit as usize).collect())
    }

    /// 获取聪明钱流入最多的代币
    pub async fn get_smart_money_inflow(
        &self,
        chain: Chain,
        limit: u32,
    ) -> anyhow::Result<Vec<TrendingToken>> {
        let mut trending = self.get_trending_tokens(chain, 100).await?;

        // 按聪明钱流入排序
        trending.sort_by(|a, b| {
            b.smart_money_flow
                .partial_cmp(&a.smart_money_flow)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        // 只保留正流入的
        let positive_inflow: Vec<TrendingToken> = trending
            .into_iter()
            .filter(|t| t.smart_money_flow > 0.0)
            .take(limit as usize)
            .collect();

        Ok(positive_inflow)
    }

    /// 获取买入压力最大的代币
    pub async fn get_high_buy_pressure(
        &self,
        chain: Chain,
        limit: u32,
    ) -> anyhow::Result<Vec<TrendingToken>> {
        let mut trending = self.get_trending_tokens(chain, 100).await?;

        // 按买入压力排序
        trending.sort_by(|a, b| {
            b.buy_pressure
                .partial_cmp(&a.buy_pressure)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        Ok(trending.into_iter().take(limit as usize).collect())
    }

    /// 获取趋势统计
    pub async fn get_trending_stats(&self, chain: Chain) -> anyhow::Result<TrendingStats> {
        let trending = self.get_trending_tokens(chain, 100).await?;

        let total_volume: f64 = trending.iter().map(|t| t.token.volume_24h).sum();
        let total_smart_money: f64 = trending.iter().map(|t| t.smart_money_flow).sum();
        let avg_buy_pressure: f64 = if trending.is_empty() {
            0.0
        } else {
            trending.iter().map(|t| t.buy_pressure).sum::<f64>() / trending.len() as f64
        };

        let gainers = trending
            .iter()
            .filter(|t| t.token.price_change_24h > 0.0)
            .count();
        let losers = trending
            .iter()
            .filter(|t| t.token.price_change_24h < 0.0)
            .count();

        Ok(TrendingStats {
            chain,
            total_tokens: trending.len() as u32,
            total_volume_24h: total_volume,
            total_smart_money_flow: total_smart_money,
            avg_buy_pressure,
            gainers: gainers as u32,
            losers: losers as u32,
        })
    }
}

/// 所有链的趋势数据
#[derive(Debug, Default, serde::Serialize)]
pub struct AllTrending {
    pub solana: Vec<TrendingToken>,
    pub ethereum: Vec<TrendingToken>,
    pub bsc: Vec<TrendingToken>,
    pub base: Vec<TrendingToken>,
    pub tron: Vec<TrendingToken>,
}

/// 趋势统计
#[derive(Debug, serde::Serialize)]
pub struct TrendingStats {
    pub chain: Chain,
    pub total_tokens: u32,
    pub total_volume_24h: f64,
    pub total_smart_money_flow: f64,
    pub avg_buy_pressure: f64,
    pub gainers: u32,
    pub losers: u32,
}

/// 多时间框架趋势数据
#[derive(Debug, serde::Serialize)]
pub struct MultiTimeframeTrending {
    pub chain: Chain,
    pub timeframes: HashMap<Timeframe, Vec<TrendingToken>>,
    pub aggregated: Vec<AggregatedTrending>,
}

/// 聚合趋势数据
#[derive(Debug, Clone, serde::Serialize)]
pub struct AggregatedTrending {
    pub token: common::Token,
    /// 各时间框架的排名
    pub timeframe_ranks: HashMap<Timeframe, u32>,
    /// 平均排名
    pub avg_rank: f64,
    /// 一致性计数 (出现在多少个时间框架)
    pub consistency_count: u32,
    /// 总交易量
    pub total_volume: f64,
    /// 平均买入压力
    pub avg_buy_pressure: f64,
    /// 总聪明钱流入
    pub total_smart_money_flow: f64,
    /// 聚合得分
    pub aggregated_score: f64,
}
