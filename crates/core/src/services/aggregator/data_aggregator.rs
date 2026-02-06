//! Data aggregator with fallback logic
//!
//! Unified interface for token and wallet data with automatic fallback:
//! 1. On-chain direct queries (primary)
//! 2. The Graph subgraphs (secondary)
//! 3. DexScreener API (fallback)
//! 4. GMGN API (last resort)

use crate::services::{
    dexscreener::DexScreenerService,
    gmgn::GmgnService,
    graph::SubgraphClient,
    onchain::{OnchainTokenService, OnchainWalletService, PriceService, ProviderManager},
    security::{ContractAnalyzer, HoneypotDetector},
};
use anyhow::{anyhow, Result};
use common::{Chain, NewPair, Token, TokenHolding, TrendingToken, WalletAddress};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;
use tracing::{debug, info, warn};

/// Data source used for a query
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataSource {
    /// Direct on-chain query
    Onchain,
    /// The Graph subgraph
    TheGraph,
    /// DexScreener API
    DexScreener,
    /// GMGN API
    Gmgn,
    /// Local cache
    Cache,
}

/// Data aggregator configuration
#[derive(Debug, Clone)]
pub struct DataAggregatorConfig {
    /// Enable on-chain queries
    pub enable_onchain: bool,
    /// Enable The Graph queries
    pub enable_graph: bool,
    /// Enable DexScreener fallback
    pub enable_dexscreener: bool,
    /// Enable GMGN fallback
    pub enable_gmgn: bool,
    /// Cache TTL for token info (seconds)
    pub token_cache_ttl_secs: u64,
    /// Cache TTL for wallet info (seconds)
    pub wallet_cache_ttl_secs: u64,
    /// Timeout for on-chain queries (seconds)
    pub onchain_timeout_secs: u64,
    /// Timeout for API queries (seconds)
    pub api_timeout_secs: u64,
}

impl Default for DataAggregatorConfig {
    fn default() -> Self {
        Self {
            enable_onchain: true,
            enable_graph: true,
            enable_dexscreener: true,
            enable_gmgn: true,
            token_cache_ttl_secs: 60,
            wallet_cache_ttl_secs: 300,
            onchain_timeout_secs: 10,
            api_timeout_secs: 30,
        }
    }
}

/// Cached data entry
struct CacheEntry<T> {
    data: T,
    source: DataSource,
    cached_at: Instant,
}

/// Data aggregator service
pub struct DataAggregator {
    config: DataAggregatorConfig,

    // On-chain services
    provider_manager: Arc<ProviderManager>,
    token_service: Option<Arc<OnchainTokenService>>,
    wallet_service: Option<Arc<OnchainWalletService>>,
    price_service: Option<Arc<PriceService>>,

    // Security services
    honeypot_detector: Option<Arc<HoneypotDetector>>,
    contract_analyzer: Option<Arc<ContractAnalyzer>>,

    // Graph service
    subgraph_client: Option<Arc<SubgraphClient>>,

    // Fallback services
    dexscreener: Option<Arc<DexScreenerService>>,
    gmgn: Option<Arc<GmgnService>>,

    // Caches
    token_cache: RwLock<std::collections::HashMap<(Chain, String), CacheEntry<Token>>>,
    wallet_cache: RwLock<std::collections::HashMap<(Chain, String), CacheEntry<WalletAddress>>>,
}

impl DataAggregator {
    pub fn new(config: DataAggregatorConfig) -> Self {
        Self {
            config,
            provider_manager: Arc::new(ProviderManager::new()),
            token_service: None,
            wallet_service: None,
            price_service: None,
            honeypot_detector: None,
            contract_analyzer: None,
            subgraph_client: None,
            dexscreener: None,
            gmgn: None,
            token_cache: RwLock::new(std::collections::HashMap::new()),
            wallet_cache: RwLock::new(std::collections::HashMap::new()),
        }
    }

    /// Set provider manager
    pub fn with_provider_manager(mut self, provider_manager: Arc<ProviderManager>) -> Self {
        self.provider_manager = provider_manager;
        self
    }

    /// Set on-chain token service
    pub fn with_token_service(mut self, service: Arc<OnchainTokenService>) -> Self {
        self.token_service = Some(service);
        self
    }

    /// Set on-chain wallet service
    pub fn with_wallet_service(mut self, service: Arc<OnchainWalletService>) -> Self {
        self.wallet_service = Some(service);
        self
    }

    /// Set price service
    pub fn with_price_service(mut self, service: Arc<PriceService>) -> Self {
        self.price_service = Some(service);
        self
    }

    /// Set honeypot detector
    pub fn with_honeypot_detector(mut self, detector: Arc<HoneypotDetector>) -> Self {
        self.honeypot_detector = Some(detector);
        self
    }

    /// Set contract analyzer
    pub fn with_contract_analyzer(mut self, analyzer: Arc<ContractAnalyzer>) -> Self {
        self.contract_analyzer = Some(analyzer);
        self
    }

    /// Set subgraph client
    pub fn with_subgraph_client(mut self, client: Arc<SubgraphClient>) -> Self {
        self.subgraph_client = Some(client);
        self
    }

    /// Set DexScreener service
    pub fn with_dexscreener(mut self, service: Arc<DexScreenerService>) -> Self {
        self.dexscreener = Some(service);
        self
    }

    /// Set GMGN service
    pub fn with_gmgn(mut self, service: Arc<GmgnService>) -> Self {
        self.gmgn = Some(service);
        self
    }

    /// Get token information with fallback
    pub async fn get_token_info(&self, address: &str, chain: Chain) -> Result<(Token, DataSource)> {
        let cache_key = (chain, address.to_lowercase());

        // Check cache first
        {
            let cache = self.token_cache.read().await;
            if let Some(entry) = cache.get(&cache_key) {
                if entry.cached_at.elapsed() < Duration::from_secs(self.config.token_cache_ttl_secs)
                {
                    debug!("Token cache hit for {} on {}", address, chain);
                    return Ok((entry.data.clone(), DataSource::Cache));
                }
            }
        }

        // Try on-chain first
        if self.config.enable_onchain {
            if let Some(ref service) = self.token_service {
                match tokio::time::timeout(
                    Duration::from_secs(self.config.onchain_timeout_secs),
                    service.get_token_info(address, chain),
                )
                .await
                {
                    Ok(Ok(token)) => {
                        self.cache_token(&cache_key, token.clone(), DataSource::Onchain)
                            .await;
                        return Ok((token, DataSource::Onchain));
                    }
                    Ok(Err(e)) => {
                        debug!("On-chain token query failed for {}: {}", address, e);
                    }
                    Err(_) => {
                        warn!("On-chain token query timed out for {}", address);
                    }
                }
            }
        }

        // Try The Graph
        if self.config.enable_graph {
            if let Some(ref client) = self.subgraph_client {
                match client.get_token_info(address, chain).await {
                    Ok(subgraph_token) => {
                        let token = Token::new(
                            subgraph_token.id,
                            chain,
                            subgraph_token.symbol,
                            subgraph_token.name,
                        );
                        self.cache_token(&cache_key, token.clone(), DataSource::TheGraph)
                            .await;
                        return Ok((token, DataSource::TheGraph));
                    }
                    Err(e) => {
                        debug!("Graph token query failed for {}: {}", address, e);
                    }
                }
            }
        }

        // Try DexScreener
        if self.config.enable_dexscreener {
            if let Some(ref service) = self.dexscreener {
                match service.get_token_info(address, chain).await {
                    Ok(Some(dex_token)) => {
                        let token = dex_token.into_token();
                        self.cache_token(&cache_key, token.clone(), DataSource::DexScreener)
                            .await;
                        return Ok((token, DataSource::DexScreener));
                    }
                    Ok(None) => {
                        debug!("DexScreener returned no data for {}", address);
                    }
                    Err(e) => {
                        debug!("DexScreener query failed for {}: {}", address, e);
                    }
                }
            }
        }

        // Try GMGN as last resort
        if self.config.enable_gmgn {
            if let Some(ref service) = self.gmgn {
                match service.get_token_info(address, chain).await {
                    Ok(token) => {
                        self.cache_token(&cache_key, token.clone(), DataSource::Gmgn)
                            .await;
                        return Ok((token, DataSource::Gmgn));
                    }
                    Err(e) => {
                        debug!("GMGN query failed for {}: {}", address, e);
                    }
                }
            }
        }

        Err(anyhow!("Failed to get token info from all sources"))
    }

    /// Get wallet information with fallback
    pub async fn get_wallet_info(
        &self,
        address: &str,
        chain: Chain,
    ) -> Result<(WalletAddress, DataSource)> {
        let cache_key = (chain, address.to_lowercase());

        // Check cache first
        {
            let cache = self.wallet_cache.read().await;
            if let Some(entry) = cache.get(&cache_key) {
                if entry.cached_at.elapsed()
                    < Duration::from_secs(self.config.wallet_cache_ttl_secs)
                {
                    debug!("Wallet cache hit for {} on {}", address, chain);
                    return Ok((entry.data.clone(), DataSource::Cache));
                }
            }
        }

        // Try on-chain first
        if self.config.enable_onchain {
            if let Some(ref service) = self.wallet_service {
                match tokio::time::timeout(
                    Duration::from_secs(self.config.onchain_timeout_secs),
                    service.get_wallet_info(address, chain),
                )
                .await
                {
                    Ok(Ok(wallet)) => {
                        self.cache_wallet(&cache_key, wallet.clone(), DataSource::Onchain)
                            .await;
                        return Ok((wallet, DataSource::Onchain));
                    }
                    Ok(Err(e)) => {
                        debug!("On-chain wallet query failed for {}: {}", address, e);
                    }
                    Err(_) => {
                        warn!("On-chain wallet query timed out for {}", address);
                    }
                }
            }
        }

        // Try GMGN (best source for wallet stats)
        if self.config.enable_gmgn {
            if let Some(ref service) = self.gmgn {
                match service.get_wallet_info(address, chain).await {
                    Ok(wallet) => {
                        self.cache_wallet(&cache_key, wallet.clone(), DataSource::Gmgn)
                            .await;
                        return Ok((wallet, DataSource::Gmgn));
                    }
                    Err(e) => {
                        debug!("GMGN wallet query failed for {}: {}", address, e);
                    }
                }
            }
        }

        // Return basic wallet info if all sources fail
        let wallet = WalletAddress::new(address.to_string(), chain);
        Ok((wallet, DataSource::Cache))
    }

    /// Get wallet holdings
    pub async fn get_wallet_holdings(
        &self,
        address: &str,
        chain: Chain,
    ) -> Result<Vec<TokenHolding>> {
        // Try on-chain first
        if self.config.enable_onchain {
            if let Some(ref service) = self.wallet_service {
                match service.get_wallet_holdings(address, chain).await {
                    Ok(holdings) => return Ok(holdings),
                    Err(e) => {
                        debug!("On-chain holdings query failed: {}", e);
                    }
                }
            }
        }

        // Try GMGN
        if self.config.enable_gmgn {
            if let Some(ref service) = self.gmgn {
                match service.get_wallet_holdings(address, chain).await {
                    Ok(holdings) => return Ok(holdings),
                    Err(e) => {
                        debug!("GMGN holdings query failed: {}", e);
                    }
                }
            }
        }

        Ok(Vec::new())
    }

    /// Get trending tokens
    pub async fn get_trending_tokens(
        &self,
        chain: Chain,
        limit: u32,
    ) -> Result<Vec<TrendingToken>> {
        // Try The Graph first for volume-based trending
        if self.config.enable_graph {
            if let Some(ref client) = self.subgraph_client {
                match client.get_top_tokens(chain, limit, "24h").await {
                    Ok(tokens) => {
                        let trending: Vec<TrendingToken> = tokens
                            .into_iter()
                            .enumerate()
                            .map(|(i, t)| {
                                let volume = t.volume_usd_f64();
                                let token = Token::new(t.id, chain, t.symbol, t.name);
                                TrendingToken {
                                    token,
                                    trending_score: volume,
                                    smart_money_flow: 0.0,
                                    buy_pressure: 0.5,
                                    unique_buyers_24h: 0,
                                    unique_sellers_24h: 0,
                                    large_txs_24h: 0,
                                    rank: (i + 1) as u32,
                                    rank_change: 0,
                                }
                            })
                            .collect();

                        if !trending.is_empty() {
                            return Ok(trending);
                        }
                    }
                    Err(e) => {
                        debug!("Graph trending query failed: {}", e);
                    }
                }
            }
        }

        // Try DexScreener
        if self.config.enable_dexscreener {
            if let Some(ref service) = self.dexscreener {
                match service.get_trending_tokens(chain, limit).await {
                    Ok(tokens) => return Ok(tokens),
                    Err(e) => {
                        debug!("DexScreener trending query failed: {}", e);
                    }
                }
            }
        }

        // Try GMGN
        if self.config.enable_gmgn {
            if let Some(ref service) = self.gmgn {
                match service.get_trending_tokens(chain, limit).await {
                    Ok(tokens) => return Ok(tokens),
                    Err(e) => {
                        debug!("GMGN trending query failed: {}", e);
                    }
                }
            }
        }

        Ok(Vec::new())
    }

    /// Get new pairs
    pub async fn get_new_pairs(&self, chain: Chain, limit: u32) -> Result<Vec<NewPair>> {
        // Try The Graph first
        if self.config.enable_graph {
            if let Some(ref client) = self.subgraph_client {
                let since = chrono::Utc::now().timestamp() - 86400; // Last 24 hours
                match client.get_new_pairs(chain, since, limit).await {
                    Ok(pairs) => {
                        let new_pairs: Vec<NewPair> = pairs
                            .into_iter()
                            .map(|p| {
                                let reserve_usd = p.reserve_usd_f64();
                                let created_at = p.created_at().unwrap_or_else(chrono::Utc::now);
                                let token = Token::new(
                                    p.token0.id.clone(),
                                    chain,
                                    p.token0.symbol.clone(),
                                    p.token0.name.clone(),
                                );
                                NewPair {
                                    token,
                                    pair_address: p.id,
                                    dex: "Uniswap".to_string(),
                                    initial_liquidity: reserve_usd,
                                    current_liquidity: reserve_usd,
                                    created_at,
                                    smart_money_bought: false,
                                    early_buyers: 0,
                                    rug_risk: 0.0,
                                }
                            })
                            .collect();

                        if !new_pairs.is_empty() {
                            return Ok(new_pairs);
                        }
                    }
                    Err(e) => {
                        debug!("Graph new pairs query failed: {}", e);
                    }
                }
            }
        }

        // Try GMGN
        if self.config.enable_gmgn {
            if let Some(ref service) = self.gmgn {
                match service.get_new_pairs(chain, limit).await {
                    Ok(pairs) => return Ok(pairs),
                    Err(e) => {
                        debug!("GMGN new pairs query failed: {}", e);
                    }
                }
            }
        }

        Ok(Vec::new())
    }

    /// Check if token is honeypot
    pub async fn check_honeypot(
        &self,
        address: &str,
        chain: Chain,
    ) -> Result<crate::services::security::HoneypotResult> {
        if let Some(ref detector) = self.honeypot_detector {
            detector.detect(address, chain).await
        } else {
            Err(anyhow!("Honeypot detector not configured"))
        }
    }

    /// Analyze contract risks
    pub async fn analyze_contract(
        &self,
        address: &str,
        chain: Chain,
    ) -> Result<crate::services::security::ContractRiskResult> {
        if let Some(ref analyzer) = self.contract_analyzer {
            analyzer.analyze(address, chain).await
        } else {
            Err(anyhow!("Contract analyzer not configured"))
        }
    }

    /// Cache token data
    async fn cache_token(&self, key: &(Chain, String), token: Token, source: DataSource) {
        let mut cache = self.token_cache.write().await;
        cache.insert(
            key.clone(),
            CacheEntry {
                data: token,
                source,
                cached_at: Instant::now(),
            },
        );
    }

    /// Cache wallet data
    async fn cache_wallet(&self, key: &(Chain, String), wallet: WalletAddress, source: DataSource) {
        let mut cache = self.wallet_cache.write().await;
        cache.insert(
            key.clone(),
            CacheEntry {
                data: wallet,
                source,
                cached_at: Instant::now(),
            },
        );
    }

    /// Clear all caches
    pub async fn clear_cache(&self) {
        let mut token_cache = self.token_cache.write().await;
        token_cache.clear();

        let mut wallet_cache = self.wallet_cache.write().await;
        wallet_cache.clear();

        info!("Data aggregator caches cleared");
    }

    /// Clean up stale cache entries
    pub async fn cleanup_cache(&self) {
        let token_ttl = Duration::from_secs(self.config.token_cache_ttl_secs * 2);
        let wallet_ttl = Duration::from_secs(self.config.wallet_cache_ttl_secs * 2);

        {
            let mut cache = self.token_cache.write().await;
            cache.retain(|_, v| v.cached_at.elapsed() < token_ttl);
        }

        {
            let mut cache = self.wallet_cache.write().await;
            cache.retain(|_, v| v.cached_at.elapsed() < wallet_ttl);
        }
    }
}

impl Default for DataAggregator {
    fn default() -> Self {
        Self::new(DataAggregatorConfig::default())
    }
}

/// Builder for DataAggregator
pub struct DataAggregatorBuilder {
    aggregator: DataAggregator,
}

impl DataAggregatorBuilder {
    pub fn new() -> Self {
        Self {
            aggregator: DataAggregator::default(),
        }
    }

    pub fn with_config(mut self, config: DataAggregatorConfig) -> Self {
        self.aggregator.config = config;
        self
    }

    pub fn with_provider_manager(mut self, manager: Arc<ProviderManager>) -> Self {
        self.aggregator.provider_manager = manager;
        self
    }

    pub fn with_gmgn(mut self, service: Arc<GmgnService>) -> Self {
        self.aggregator.gmgn = Some(service);
        self
    }

    pub fn with_dexscreener(mut self, service: Arc<DexScreenerService>) -> Self {
        self.aggregator.dexscreener = Some(service);
        self
    }

    pub fn build(self) -> DataAggregator {
        self.aggregator
    }
}

impl Default for DataAggregatorBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_data_aggregator_config_default() {
        let config = DataAggregatorConfig::default();
        assert!(config.enable_onchain);
        assert!(config.enable_graph);
        assert!(config.enable_dexscreener);
        assert!(config.enable_gmgn);
    }

    #[test]
    fn test_data_aggregator_builder() {
        let aggregator = DataAggregatorBuilder::new()
            .with_config(DataAggregatorConfig {
                enable_onchain: false,
                ..Default::default()
            })
            .build();

        assert!(!aggregator.config.enable_onchain);
    }

    #[tokio::test]
    async fn test_cache_operations() {
        let aggregator = DataAggregator::default();

        // Cache should be empty initially
        let token_cache = aggregator.token_cache.read().await;
        assert!(token_cache.is_empty());
    }
}
