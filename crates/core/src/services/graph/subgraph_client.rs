//! Subgraph client for The Graph protocol
//!
//! Queries Uniswap, PancakeSwap, and other DEX subgraphs for:
//! - Token holder counts
//! - Trading volume history
//! - Liquidity pool data
//! - Price history

use anyhow::{anyhow, Result};
use common::Chain;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::Duration;
use tracing::{debug, warn};

/// Subgraph configuration
#[derive(Debug, Clone)]
pub struct SubgraphConfig {
    /// Uniswap V2 subgraph URLs by chain
    pub uniswap_v2_urls: HashMap<Chain, String>,
    /// Uniswap V3 subgraph URLs by chain
    pub uniswap_v3_urls: HashMap<Chain, String>,
    /// Request timeout
    pub timeout_secs: u64,
    /// API key for The Graph hosted service
    pub api_key: Option<String>,
}

impl Default for SubgraphConfig {
    fn default() -> Self {
        let mut uniswap_v2_urls = HashMap::new();
        let mut uniswap_v3_urls = HashMap::new();

        // The Graph hosted service URLs (these are examples - use your own API key)
        uniswap_v2_urls.insert(
            Chain::Ethereum,
            "https://api.thegraph.com/subgraphs/name/uniswap/uniswap-v2".to_string(),
        );
        uniswap_v2_urls.insert(
            Chain::Bsc,
            "https://api.thegraph.com/subgraphs/name/pancakeswap/exchange-v2".to_string(),
        );

        uniswap_v3_urls.insert(
            Chain::Ethereum,
            "https://api.thegraph.com/subgraphs/name/uniswap/uniswap-v3".to_string(),
        );
        uniswap_v3_urls.insert(
            Chain::Base,
            "https://api.thegraph.com/subgraphs/name/uniswap/uniswap-v3-base".to_string(),
        );

        Self {
            uniswap_v2_urls,
            uniswap_v3_urls,
            timeout_secs: 30,
            api_key: None,
        }
    }
}

/// Subgraph client
pub struct SubgraphClient {
    http_client: Client,
    config: SubgraphConfig,
}

impl SubgraphClient {
    pub fn new(config: SubgraphConfig) -> Self {
        let http_client = Client::builder()
            .timeout(Duration::from_secs(config.timeout_secs))
            .build()
            .expect("Failed to create HTTP client");

        Self {
            http_client,
            config,
        }
    }

    /// Execute a GraphQL query
    async fn query<T: for<'de> Deserialize<'de>>(
        &self,
        url: &str,
        query: &str,
        variables: Option<serde_json::Value>,
    ) -> Result<T> {
        let body = serde_json::json!({
            "query": query,
            "variables": variables.unwrap_or(serde_json::json!({}))
        });

        let mut request = self.http_client.post(url).json(&body);

        if let Some(ref api_key) = self.config.api_key {
            request = request.header("Authorization", format!("Bearer {}", api_key));
        }

        let response = request.send().await?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            return Err(anyhow!("Subgraph query failed: {} - {}", status, text));
        }

        let result: GraphQLResponse<T> = response.json().await?;

        if let Some(errors) = result.errors {
            if !errors.is_empty() {
                return Err(anyhow!("GraphQL errors: {:?}", errors));
            }
        }

        result.data.ok_or_else(|| anyhow!("No data in response"))
    }

    /// Get token information from subgraph
    pub async fn get_token_info(&self, address: &str, chain: Chain) -> Result<SubgraphToken> {
        let url = self.get_v2_url(chain)?;

        let query = r#"
            query GetToken($id: ID!) {
                token(id: $id) {
                    id
                    symbol
                    name
                    decimals
                    totalSupply
                    tradeVolume
                    tradeVolumeUSD
                    txCount
                    totalLiquidity
                    derivedETH
                }
            }
        "#;

        let variables = serde_json::json!({
            "id": address.to_lowercase()
        });

        let result: TokenQueryResult = self.query(&url, query, Some(variables)).await?;

        result.token.ok_or_else(|| anyhow!("Token not found"))
    }

    /// Get token pairs from subgraph
    pub async fn get_token_pairs(
        &self,
        token_address: &str,
        chain: Chain,
        limit: u32,
    ) -> Result<Vec<SubgraphPair>> {
        let url = self.get_v2_url(chain)?;

        let query = r#"
            query GetPairs($token: String!, $first: Int!) {
                pairs(
                    first: $first,
                    where: { or: [{ token0: $token }, { token1: $token }] },
                    orderBy: reserveUSD,
                    orderDirection: desc
                ) {
                    id
                    token0 {
                        id
                        symbol
                        name
                    }
                    token1 {
                        id
                        symbol
                        name
                    }
                    reserve0
                    reserve1
                    reserveUSD
                    volumeUSD
                    txCount
                    createdAtTimestamp
                }
            }
        "#;

        let variables = serde_json::json!({
            "token": token_address.to_lowercase(),
            "first": limit
        });

        let result: PairsQueryResult = self.query(&url, query, Some(variables)).await?;

        Ok(result.pairs)
    }

    /// Get recent swaps for a token
    pub async fn get_recent_swaps(
        &self,
        token_address: &str,
        chain: Chain,
        limit: u32,
    ) -> Result<Vec<SubgraphSwap>> {
        let url = self.get_v2_url(chain)?;

        let query = r#"
            query GetSwaps($token: String!, $first: Int!) {
                swaps(
                    first: $first,
                    where: { or: [
                        { pair_: { token0: $token } },
                        { pair_: { token1: $token } }
                    ]},
                    orderBy: timestamp,
                    orderDirection: desc
                ) {
                    id
                    timestamp
                    pair {
                        token0 {
                            id
                            symbol
                        }
                        token1 {
                            id
                            symbol
                        }
                    }
                    amount0In
                    amount1In
                    amount0Out
                    amount1Out
                    amountUSD
                    to
                }
            }
        "#;

        let variables = serde_json::json!({
            "token": token_address.to_lowercase(),
            "first": limit
        });

        let result: SwapsQueryResult = self.query(&url, query, Some(variables)).await?;

        Ok(result.swaps)
    }

    /// Get top tokens by volume
    pub async fn get_top_tokens(
        &self,
        chain: Chain,
        limit: u32,
        timeframe: &str,
    ) -> Result<Vec<SubgraphToken>> {
        let url = self.get_v2_url(chain)?;

        let query = r#"
            query GetTopTokens($first: Int!) {
                tokens(
                    first: $first,
                    orderBy: tradeVolumeUSD,
                    orderDirection: desc
                ) {
                    id
                    symbol
                    name
                    decimals
                    totalSupply
                    tradeVolume
                    tradeVolumeUSD
                    txCount
                    totalLiquidity
                    derivedETH
                }
            }
        "#;

        let variables = serde_json::json!({
            "first": limit
        });

        let result: TokensQueryResult = self.query(&url, query, Some(variables)).await?;

        Ok(result.tokens)
    }

    /// Get new pairs created recently
    pub async fn get_new_pairs(
        &self,
        chain: Chain,
        since_timestamp: i64,
        limit: u32,
    ) -> Result<Vec<SubgraphPair>> {
        let url = self.get_v2_url(chain)?;

        let query = r#"
            query GetNewPairs($since: BigInt!, $first: Int!) {
                pairs(
                    first: $first,
                    where: { createdAtTimestamp_gte: $since },
                    orderBy: createdAtTimestamp,
                    orderDirection: desc
                ) {
                    id
                    token0 {
                        id
                        symbol
                        name
                    }
                    token1 {
                        id
                        symbol
                        name
                    }
                    reserve0
                    reserve1
                    reserveUSD
                    volumeUSD
                    txCount
                    createdAtTimestamp
                }
            }
        "#;

        let variables = serde_json::json!({
            "since": since_timestamp.to_string(),
            "first": limit
        });

        let result: PairsQueryResult = self.query(&url, query, Some(variables)).await?;

        Ok(result.pairs)
    }

    /// Get holder count for a token (requires specific subgraph with holder tracking)
    pub async fn get_holder_count(&self, token_address: &str, chain: Chain) -> Result<u64> {
        // Note: Standard Uniswap subgraphs don't track holder counts
        // This would require a custom subgraph or alternative data source
        // For now, return an error indicating this limitation

        warn!(
            "Holder count not available from standard subgraphs for {} on {}",
            token_address, chain
        );

        Err(anyhow!(
            "Holder count requires custom subgraph - use on-chain query instead"
        ))
    }

    /// Get V2 subgraph URL for chain
    fn get_v2_url(&self, chain: Chain) -> Result<String> {
        self.config
            .uniswap_v2_urls
            .get(&chain)
            .cloned()
            .ok_or_else(|| anyhow!("No V2 subgraph URL configured for {}", chain))
    }

    /// Get V3 subgraph URL for chain
    fn get_v3_url(&self, chain: Chain) -> Result<String> {
        self.config
            .uniswap_v3_urls
            .get(&chain)
            .cloned()
            .ok_or_else(|| anyhow!("No V3 subgraph URL configured for {}", chain))
    }
}

impl Default for SubgraphClient {
    fn default() -> Self {
        Self::new(SubgraphConfig::default())
    }
}

// GraphQL response types

#[derive(Debug, Deserialize)]
struct GraphQLResponse<T> {
    data: Option<T>,
    errors: Option<Vec<GraphQLError>>,
}

#[derive(Debug, Deserialize)]
struct GraphQLError {
    message: String,
}

#[derive(Debug, Deserialize)]
struct TokenQueryResult {
    token: Option<SubgraphToken>,
}

#[derive(Debug, Deserialize)]
struct TokensQueryResult {
    tokens: Vec<SubgraphToken>,
}

#[derive(Debug, Deserialize)]
struct PairsQueryResult {
    pairs: Vec<SubgraphPair>,
}

#[derive(Debug, Deserialize)]
struct SwapsQueryResult {
    swaps: Vec<SubgraphSwap>,
}

/// Token data from subgraph
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubgraphToken {
    pub id: String,
    pub symbol: String,
    pub name: String,
    #[serde(default)]
    pub decimals: String,
    #[serde(default)]
    pub total_supply: String,
    #[serde(default)]
    pub trade_volume: String,
    #[serde(default)]
    pub trade_volume_usd: String,
    #[serde(default)]
    pub tx_count: String,
    #[serde(default)]
    pub total_liquidity: String,
    #[serde(default)]
    pub derived_eth: String,
}

impl SubgraphToken {
    pub fn decimals_u8(&self) -> u8 {
        self.decimals.parse().unwrap_or(18)
    }

    pub fn total_supply_f64(&self) -> f64 {
        self.total_supply.parse().unwrap_or(0.0)
    }

    pub fn volume_usd_f64(&self) -> f64 {
        self.trade_volume_usd.parse().unwrap_or(0.0)
    }

    pub fn tx_count_u64(&self) -> u64 {
        self.tx_count.parse().unwrap_or(0)
    }

    pub fn liquidity_f64(&self) -> f64 {
        self.total_liquidity.parse().unwrap_or(0.0)
    }
}

/// Pair data from subgraph
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubgraphPair {
    pub id: String,
    pub token0: SubgraphPairToken,
    pub token1: SubgraphPairToken,
    #[serde(default)]
    pub reserve0: String,
    #[serde(default)]
    pub reserve1: String,
    #[serde(default)]
    pub reserve_usd: String,
    #[serde(default)]
    pub volume_usd: String,
    #[serde(default)]
    pub tx_count: String,
    #[serde(default)]
    pub created_at_timestamp: String,
}

impl SubgraphPair {
    pub fn reserve_usd_f64(&self) -> f64 {
        self.reserve_usd.parse().unwrap_or(0.0)
    }

    pub fn volume_usd_f64(&self) -> f64 {
        self.volume_usd.parse().unwrap_or(0.0)
    }

    pub fn created_at(&self) -> Option<chrono::DateTime<chrono::Utc>> {
        let timestamp: i64 = self.created_at_timestamp.parse().ok()?;
        chrono::DateTime::from_timestamp(timestamp, 0)
    }
}

/// Token reference in pair
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubgraphPairToken {
    pub id: String,
    pub symbol: String,
    #[serde(default)]
    pub name: String,
}

/// Swap data from subgraph
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubgraphSwap {
    pub id: String,
    pub timestamp: String,
    pub pair: SubgraphSwapPair,
    #[serde(default)]
    pub amount0_in: String,
    #[serde(default)]
    pub amount1_in: String,
    #[serde(default)]
    pub amount0_out: String,
    #[serde(default)]
    pub amount1_out: String,
    #[serde(default)]
    pub amount_usd: String,
    #[serde(default)]
    pub to: String,
}

impl SubgraphSwap {
    pub fn timestamp_dt(&self) -> Option<chrono::DateTime<chrono::Utc>> {
        let timestamp: i64 = self.timestamp.parse().ok()?;
        chrono::DateTime::from_timestamp(timestamp, 0)
    }

    pub fn amount_usd_f64(&self) -> f64 {
        self.amount_usd.parse().unwrap_or(0.0)
    }

    /// Determine if this is a buy or sell for the given token
    pub fn is_buy(&self, token_address: &str) -> bool {
        let token_lower = token_address.to_lowercase();

        if self.pair.token0.id.to_lowercase() == token_lower {
            // Token is token0, buy if amount0_out > 0
            self.amount0_out.parse::<f64>().unwrap_or(0.0) > 0.0
        } else {
            // Token is token1, buy if amount1_out > 0
            self.amount1_out.parse::<f64>().unwrap_or(0.0) > 0.0
        }
    }
}

/// Pair reference in swap
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubgraphSwapPair {
    pub token0: SubgraphPairToken,
    pub token1: SubgraphPairToken,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_subgraph_config_default() {
        let config = SubgraphConfig::default();
        assert!(config.uniswap_v2_urls.contains_key(&Chain::Ethereum));
        assert!(config.uniswap_v2_urls.contains_key(&Chain::Bsc));
    }

    #[test]
    fn test_subgraph_token_parsing() {
        let token = SubgraphToken {
            id: "0x123".to_string(),
            symbol: "TEST".to_string(),
            name: "Test Token".to_string(),
            decimals: "18".to_string(),
            total_supply: "1000000".to_string(),
            trade_volume: "500000".to_string(),
            trade_volume_usd: "100000".to_string(),
            tx_count: "1000".to_string(),
            total_liquidity: "50000".to_string(),
            derived_eth: "0.001".to_string(),
        };

        assert_eq!(token.decimals_u8(), 18);
        assert_eq!(token.total_supply_f64(), 1000000.0);
        assert_eq!(token.volume_usd_f64(), 100000.0);
        assert_eq!(token.tx_count_u64(), 1000);
    }
}
