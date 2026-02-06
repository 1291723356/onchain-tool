//! 地址筛选器

use crate::algorithms::AddressScoringAlgorithm;
use crate::services::DataAggregator;
use common::{AddressFilter, AddressGrade, Chain, WalletAddress};
use db::Repository;
use std::sync::Arc;
use tracing::{info, warn};

/// 地址筛选器
pub struct AddressScreener {
    data_aggregator: Arc<DataAggregator>,
    repo: Arc<Repository>,
    scoring_algo: AddressScoringAlgorithm,
}

impl AddressScreener {
    pub fn new(data_aggregator: Arc<DataAggregator>, repo: Arc<Repository>) -> Self {
        Self {
            data_aggregator,
            repo,
            scoring_algo: AddressScoringAlgorithm::new(),
        }
    }

    /// 筛选地址
    pub async fn screen_addresses(
        &self,
        filter: AddressFilter,
    ) -> anyhow::Result<Vec<WalletAddress>> {
        let addresses = self.repo.get_addresses(filter).await?;
        Ok(addresses)
    }

    /// 获取顶级地址
    pub async fn get_top_addresses(
        &self,
        chain: Option<Chain>,
        limit: u32,
    ) -> anyhow::Result<Vec<WalletAddress>> {
        let addresses = self.repo.get_top_addresses(chain, limit).await?;
        Ok(addresses)
    }

    /// 分析单个地址
    pub async fn analyze_address(
        &self,
        address: &str,
        chain: Chain,
    ) -> anyhow::Result<WalletAddress> {
        // 先从缓存/数据库获取
        if let Ok(Some(cached)) = self.repo.get_address_by_addr(address).await {
            // 检查是否需要更新 (超过 5 分钟)
            let age = chrono::Utc::now()
                .signed_duration_since(cached.updated_at)
                .num_minutes();
            if age < 5 {
                return Ok(cached);
            }
        }

        // 从 DataAggregator 获取最新数据 (自动降级)
        let (mut wallet, source) = self.data_aggregator.get_wallet_info(address, chain).await?;

        info!(
            "Wallet info fetched from {:?} for {} on {}",
            source, address, chain
        );

        // 计算评分
        self.scoring_algo.score_address(&mut wallet);

        // 保存到数据库
        self.repo.save_address(&wallet).await?;

        info!(
            "Analyzed address {} on {}: score={:.1}, grade={}",
            address, chain, wallet.score, wallet.grade
        );

        Ok(wallet)
    }

    /// 批量分析地址
    pub async fn analyze_addresses(
        &self,
        addresses: Vec<(String, Chain)>,
    ) -> Vec<anyhow::Result<WalletAddress>> {
        let mut results = Vec::new();

        for (address, chain) in addresses {
            let result = self.analyze_address(&address, chain).await;
            results.push(result);
        }

        results
    }

    /// 刷新所有地址评分
    pub async fn refresh_all_scores(&self) -> anyhow::Result<u32> {
        let filter = AddressFilter::default();
        let mut addresses = self.repo.get_addresses(filter).await?;

        let mut updated = 0;
        for addr in addresses.iter_mut() {
            self.scoring_algo.score_address(addr);
            if self.repo.save_address(addr).await.is_ok() {
                updated += 1;
            }
        }

        info!("Refreshed {} address scores", updated);
        Ok(updated)
    }

    /// 导入地址列表
    pub async fn import_addresses(
        &self,
        addresses: Vec<String>,
        chain: Chain,
    ) -> anyhow::Result<ImportResult> {
        let mut result = ImportResult::default();

        for address in addresses {
            match self.analyze_address(&address, chain).await {
                Ok(wallet) => {
                    result.success += 1;
                    if wallet.grade >= AddressGrade::A {
                        result.high_quality += 1;
                    }
                }
                Err(e) => {
                    warn!("Failed to import address {}: {}", address, e);
                    result.failed += 1;
                }
            }
        }

        info!(
            "Import complete: {} success, {} failed, {} high quality",
            result.success, result.failed, result.high_quality
        );

        Ok(result)
    }

    /// 按等级统计地址
    pub async fn get_grade_distribution(
        &self,
        chain: Option<Chain>,
    ) -> anyhow::Result<GradeDistribution> {
        let filter = AddressFilter {
            chain,
            ..Default::default()
        };
        let addresses = self.repo.get_addresses(filter).await?;

        let mut dist = GradeDistribution::default();
        for addr in addresses {
            match addr.grade {
                AddressGrade::S => dist.s += 1,
                AddressGrade::A => dist.a += 1,
                AddressGrade::B => dist.b += 1,
                AddressGrade::C => dist.c += 1,
                AddressGrade::D => dist.d += 1,
            }
        }

        Ok(dist)
    }

    /// 获取钱包持仓
    pub async fn get_wallet_holdings(
        &self,
        address: &str,
        chain: Chain,
    ) -> anyhow::Result<Vec<common::TokenHolding>> {
        self.data_aggregator
            .get_wallet_holdings(address, chain)
            .await
    }
}

/// 导入结果
#[derive(Debug, Default)]
pub struct ImportResult {
    pub success: u32,
    pub failed: u32,
    pub high_quality: u32,
}

/// 等级分布
#[derive(Debug, Default, serde::Serialize)]
pub struct GradeDistribution {
    pub s: u32,
    pub a: u32,
    pub b: u32,
    pub c: u32,
    pub d: u32,
}
