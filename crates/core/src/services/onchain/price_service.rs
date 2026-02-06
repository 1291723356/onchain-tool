//! Price aggregation service
//!
//! Aggregates prices from multiple sources:
//! - On-chain DEX reserves
//! - Jupiter API (Solana)
//! - Chainlink price feeds
//! - Fallback to external APIs

use super::provider::ProviderManager;
use anyhow::{anyhow, Result};
use common::Chain;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;
use tracing::{debug, warn};

/// Price data with metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceData {
    pub price_usd: f64,
    pub source: PriceSource,
    pub confidence: f64,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

/// Price data source
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PriceSource {
    /// Direct from DEX reserves
    OnchainDex,
    /// Jupiter API
    Jupiter,
    /// Chainlink oracle
    Chainlink,
    /// DexScreener API
    DexScreener,
    /// CoinGecko API
    CoinGecko,
    /// Cached value
    Cache,
}

/// Cached price entry
struct CachedPrice {
    data: PriceData,
    cached_at: Instant,
}

/// Price service configuration
#[derive(Debug, Clone)]
pub struct PriceServiceConfig {
    /// Cache TTL in seconds
    pub cache_ttl_secs: u64,
    /// Maximum price age before considered stale
    pub max_price_age_secs: u64,
    /// Minimum confidence threshold
    pub min_confidence: f64,
    /// Enable fallback to external APIs
    pub enable_fallback: bool,
}

impl Default for PriceServiceConfig {
    fn default() -> Self {
        Self {
            cache_ttl_secs: 30,
            max_price_age_secs: 300,
            min_confidence: 0.5,
            enable_fallback: true,
        }
    }
}

/// Price aggregation service
pub struct PriceService {
    provider_manager: Arc<ProviderManager>,
    http_client: Client,
    config: PriceServiceConfig,
    /// Price cache: (chain, address) -> CachedPrice
    cache: RwLock<HashMap<(Chain, String), CachedPrice>>,
    /// Jupiter API base URL
    jupiter_api: String,
    /// DexScreener API base URL
    dexscreener_api: String,
}

impl PriceService {
    pub fn new(provider_manager: Arc<ProviderManager>, config: PriceServiceConfig) -> Self {
        Self {
            provider_manager,
            http_client: Client::builder()
                .timeout(Duration::from_secs(10))
                .build()
                .expect("Failed to create HTTP client"),
            config,
            cache: RwLock::new(HashMap::new()),
            jupiter_api: "https://price.jup.ag/v6".to_string(),
            dexscreener_api: "https://api.dexscreener.com".to_string(),
        }
    }

    /// Get token price with fallback logic
    pub async fn get_price(&self, address: &str, chain: Chain) -> Result<PriceData> {
        let cache_key = (chain, address.to_lowercase());

        // Check cache first
        {
            let cache = self.cache.read().await;
            if let Some(cached) = cache.get(&cache_key) {
                if cached.cached_at.elapsed() < Duration::from_secs(self.config.cache_ttl_secs) {
                    return Ok(PriceData {
                        source: PriceSource::Cache,
                        ..cached.data.clone()
                    });
                }
            }
        }

        // Try different sources in order of preference
        let price_data = match chain {
            Chain::Solana => self.get_solana_price(address).await,
            Chain::Ethereum | Chain::Bsc | Chain::Base => self.get_evm_price(address, chain).await,
            Chain::Tron => {
                if self.config.enable_fallback {
                    self.get_dexscreener_price(address, chain).await
                } else {
                    Err(anyhow!("Tron not supported without fallback"))
                }
            }
        };

        // Cache successful result
        if let Ok(ref data) = price_data {
            let mut cache = self.cache.write().await;
            cache.insert(
                cache_key,
                CachedPrice {
                    data: data.clone(),
                    cached_at: Instant::now(),
                },
            );
        }

        price_data
    }

    /// Get Solana token price
    async fn get_solana_price(&self, address: &str) -> Result<PriceData> {
        // Try Jupiter first
        match self.get_jupiter_price(address).await {
            Ok(price) => return Ok(price),
            Err(e) => {
                debug!("Jupiter price failed for {}: {}", address, e);
            }
        }

        // Fallback to DexScreener
        if self.config.enable_fallback {
            self.get_dexscreener_price(address, Chain::Solana).await
        } else {
            Err(anyhow!("No price source available"))
        }
    }

    /// Get EVM token price
    async fn get_evm_price(&self, address: &str, chain: Chain) -> Result<PriceData> {
        // Try on-chain DEX price first
        // This would use the token_service to get price from reserves
        // For now, fall back to DexScreener

        if self.config.enable_fallback {
            self.get_dexscreener_price(address, chain).await
        } else {
            Err(anyhow!("No price source available"))
        }
    }

    /// Get price from Jupiter API
    async fn get_jupiter_price(&self, address: &str) -> Result<PriceData> {
        let url = format!("{}/price?ids={}", self.jupiter_api, address);

        let response: JupiterPriceResponse =
            self.http_client.get(&url).send().await?.json().await?;

        let price_info = response
            .data
            .get(address)
            .ok_or_else(|| anyhow!("Price not found in Jupiter response"))?;

        Ok(PriceData {
            price_usd: price_info.price,
            source: PriceSource::Jupiter,
            confidence: price_info.confidence.unwrap_or(0.9),
            timestamp: chrono::Utc::now(),
        })
    }

    /// Get price from DexScreener API
    async fn get_dexscreener_price(&self, address: &str, chain: Chain) -> Result<PriceData> {
        let chain_id = match chain {
            Chain::Solana => "solana",
            Chain::Ethereum => "ethereum",
            Chain::Bsc => "bsc",
            Chain::Base => "base",
            Chain::Tron => "tron",
        };

        let url = format!("{}/latest/dex/tokens/{}", self.dexscreener_api, address);

        let response: DexScreenerResponse = self.http_client.get(&url).send().await?.json().await?;

        // Find the pair for the correct chain
        let pair = response
            .pairs
            .into_iter()
            .find(|p| p.chain_id == chain_id)
            .ok_or_else(|| anyhow!("No pair found for chain {}", chain))?;

        let price = pair
            .price_usd
            .and_then(|p| p.parse::<f64>().ok())
            .ok_or_else(|| anyhow!("Invalid price in DexScreener response"))?;

        // Calculate confidence based on liquidity
        let confidence = if let Some(liq) = pair.liquidity {
            match liq.usd {
                l if l >= 100_000.0 => 0.95,
                l if l >= 50_000.0 => 0.85,
                l if l >= 10_000.0 => 0.7,
                l if l >= 1_000.0 => 0.5,
                _ => 0.3,
            }
        } else {
            0.5
        };

        Ok(PriceData {
            price_usd: price,
            source: PriceSource::DexScreener,
            confidence,
            timestamp: chrono::Utc::now(),
        })
    }

    /// Get multiple prices in batch
    pub async fn get_prices_batch(
        &self,
        tokens: &[(String, Chain)],
    ) -> HashMap<(String, Chain), Result<PriceData>> {
        let mut results = HashMap::new();

        // Group Solana tokens for batch Jupiter query
        let solana_tokens: Vec<_> = tokens
            .iter()
            .filter(|(_, chain)| *chain == Chain::Solana)
            .map(|(addr, _)| addr.clone())
            .collect();

        if !solana_tokens.is_empty() {
            match self.get_jupiter_prices_batch(&solana_tokens).await {
                Ok(prices) => {
                    for (addr, price) in prices {
                        results.insert((addr, Chain::Solana), Ok(price));
                    }
                }
                Err(e) => {
                    warn!("Batch Jupiter price fetch failed: {}", e);
                    // Fall back to individual queries
                    for addr in solana_tokens {
                        let result = self.get_price(&addr, Chain::Solana).await;
                        results.insert((addr, Chain::Solana), result);
                    }
                }
            }
        }

        // Query other chains individually
        for (addr, chain) in tokens {
            if *chain != Chain::Solana {
                let result = self.get_price(addr, *chain).await;
                results.insert((addr.clone(), *chain), result);
            }
        }

        results
    }

    /// Get multiple Solana prices from Jupiter
    async fn get_jupiter_prices_batch(
        &self,
        addresses: &[String],
    ) -> Result<HashMap<String, PriceData>> {
        let ids = addresses.join(",");
        let url = format!("{}/price?ids={}", self.jupiter_api, ids);

        let response: JupiterPriceResponse =
            self.http_client.get(&url).send().await?.json().await?;

        let mut prices = HashMap::new();

        for (addr, info) in response.data {
            prices.insert(
                addr,
                PriceData {
                    price_usd: info.price,
                    source: PriceSource::Jupiter,
                    confidence: info.confidence.unwrap_or(0.9),
                    timestamp: chrono::Utc::now(),
                },
            );
        }

        Ok(prices)
    }

    /// Clear price cache
    pub async fn clear_cache(&self) {
        let mut cache = self.cache.write().await;
        cache.clear();
    }

    /// Clean up stale cache entries
    pub async fn cleanup_cache(&self) {
        let mut cache = self.cache.write().await;
        let cutoff = Instant::now() - Duration::from_secs(self.config.max_price_age_secs);
        cache.retain(|_, v| v.cached_at > cutoff);
    }

    /// Get native token price for a chain
    pub async fn get_native_price(&self, chain: Chain) -> Result<f64> {
        let native_address = match chain {
            Chain::Solana => "So11111111111111111111111111111111111111112", // WSOL
            Chain::Ethereum => "0xC02aaA39b223FE8D0A0e5C4F27eAD9083C756Cc2", // WETH
            Chain::Bsc => "0xbb4CdB9CBd36B01bD1cBaEBF2De08d9173bc095c",     // WBNB
            Chain::Base => "0x4200000000000000000000000000000000000006",    // WETH on Base
            Chain::Tron => return Err(anyhow!("Tron native price not supported")),
        };

        let price_data = self.get_price(native_address, chain).await?;
        Ok(price_data.price_usd)
    }
}

// API response types

#[derive(Debug, Deserialize)]
struct JupiterPriceResponse {
    data: HashMap<String, JupiterPriceInfo>,
}

#[derive(Debug, Deserialize)]
struct JupiterPriceInfo {
    price: f64,
    #[serde(rename = "extraInfo")]
    extra_info: Option<JupiterExtraInfo>,
    #[serde(skip)]
    confidence: Option<f64>,
}

#[derive(Debug, Deserialize)]
struct JupiterExtraInfo {
    #[serde(rename = "confidenceLevel")]
    confidence_level: Option<String>,
}

#[derive(Debug, Deserialize)]
struct DexScreenerResponse {
    #[serde(default)]
    pairs: Vec<DexScreenerPair>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct DexScreenerPair {
    chain_id: String,
    price_usd: Option<String>,
    liquidity: Option<DexScreenerLiquidity>,
}

#[derive(Debug, Deserialize)]
struct DexScreenerLiquidity {
    usd: f64,
}

impl Default for PriceService {
    fn default() -> Self {
        Self::new(
            Arc::new(ProviderManager::new()),
            PriceServiceConfig::default(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_price_service_config() {
        let config = PriceServiceConfig::default();
        assert_eq!(config.cache_ttl_secs, 30);
        assert!(config.enable_fallback);
    }

    #[tokio::test]
    async fn test_cache_operations() {
        let service = PriceService::default();

        // Cache should be empty initially
        let cache = service.cache.read().await;
        assert!(cache.is_empty());
    }
}
