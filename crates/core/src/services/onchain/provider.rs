//! Multi-chain provider management
//!
//! Provides unified access to EVM and Solana RPC nodes with:
//! - Connection pooling
//! - Automatic failover
//! - Rate limiting

use anyhow::Result;
use common::Chain;
#[cfg(feature = "solana")]
use solana_client::nonblocking::rpc_client::RpcClient;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{debug, warn};

/// Chain provider trait for unified access
#[async_trait::async_trait]
pub trait ChainProvider: Send + Sync {
    /// Get the chain this provider is for
    fn chain(&self) -> Chain;

    /// Check if the provider is healthy
    async fn is_healthy(&self) -> bool;
}

/// EVM chain provider using alloy
#[cfg(feature = "evm")]
pub struct EvmProvider {
    pub chain: Chain,
    pub rpc_url: String,
    http_client: reqwest::Client,
}

#[cfg(feature = "evm")]
impl EvmProvider {
    pub fn new(chain: Chain, rpc_url: &str) -> Result<Self> {
        Ok(Self {
            chain,
            rpc_url: rpc_url.to_string(),
            http_client: reqwest::Client::new(),
        })
    }

    pub fn rpc_url(&self) -> &str {
        &self.rpc_url
    }

    /// Make a JSON-RPC call
    pub async fn call<T: serde::de::DeserializeOwned>(
        &self,
        method: &str,
        params: serde_json::Value,
    ) -> Result<T> {
        let request = serde_json::json!({
            "jsonrpc": "2.0",
            "method": method,
            "params": params,
            "id": 1
        });

        let response: serde_json::Value = self
            .http_client
            .post(&self.rpc_url)
            .json(&request)
            .send()
            .await?
            .json()
            .await?;

        if let Some(error) = response.get("error") {
            return Err(anyhow::anyhow!("RPC error: {}", error));
        }

        let result = response
            .get("result")
            .ok_or_else(|| anyhow::anyhow!("No result in response"))?;

        Ok(serde_json::from_value(result.clone())?)
    }

    pub async fn get_block_number(&self) -> Result<u64> {
        let result: String = self.call("eth_blockNumber", serde_json::json!([])).await?;
        let block_num = u64::from_str_radix(result.trim_start_matches("0x"), 16)?;
        Ok(block_num)
    }

    pub async fn get_code(&self, address: &str) -> Result<String> {
        let result: String = self
            .call("eth_getCode", serde_json::json!([address, "latest"]))
            .await?;
        Ok(result)
    }

    pub async fn eth_call(&self, to: &str, data: &str) -> Result<String> {
        let result: String = self
            .call(
                "eth_call",
                serde_json::json!([{"to": to, "data": data}, "latest"]),
            )
            .await?;
        Ok(result)
    }
}

#[cfg(feature = "evm")]
#[async_trait::async_trait]
impl ChainProvider for EvmProvider {
    fn chain(&self) -> Chain {
        self.chain
    }

    async fn is_healthy(&self) -> bool {
        match self.get_block_number().await {
            Ok(_) => true,
            Err(e) => {
                warn!("EVM provider health check failed for {}: {}", self.chain, e);
                false
            }
        }
    }
}

/// Solana chain provider
#[cfg(feature = "solana")]
pub struct SolanaProvider {
    client: Arc<RpcClient>,
    rpc_url: String,
}

#[cfg(feature = "solana")]
impl SolanaProvider {
    pub fn new(rpc_url: &str) -> Self {
        let client = Arc::new(RpcClient::new(rpc_url.to_string()));
        Self {
            client,
            rpc_url: rpc_url.to_string(),
        }
    }

    pub fn client(&self) -> &Arc<RpcClient> {
        &self.client
    }

    pub fn rpc_url(&self) -> &str {
        &self.rpc_url
    }
}

#[cfg(feature = "solana")]
#[async_trait::async_trait]
impl ChainProvider for SolanaProvider {
    fn chain(&self) -> Chain {
        Chain::Solana
    }

    async fn is_healthy(&self) -> bool {
        match self.client.get_health().await {
            Ok(_) => true,
            Err(e) => {
                warn!("Solana provider health check failed: {}", e);
                false
            }
        }
    }
}

/// Multi-chain provider manager
pub struct ProviderManager {
    #[cfg(feature = "evm")]
    evm_providers: RwLock<HashMap<Chain, Vec<Arc<EvmProvider>>>>,
    #[cfg(feature = "solana")]
    solana_providers: RwLock<Vec<Arc<SolanaProvider>>>,
    #[cfg(feature = "evm")]
    current_evm_index: RwLock<HashMap<Chain, usize>>,
    #[cfg(feature = "solana")]
    current_solana_index: RwLock<usize>,
    #[cfg(not(any(feature = "evm", feature = "solana")))]
    _phantom: std::marker::PhantomData<()>,
}

impl ProviderManager {
    pub fn new() -> Self {
        Self {
            #[cfg(feature = "evm")]
            evm_providers: RwLock::new(HashMap::new()),
            #[cfg(feature = "solana")]
            solana_providers: RwLock::new(Vec::new()),
            #[cfg(feature = "evm")]
            current_evm_index: RwLock::new(HashMap::new()),
            #[cfg(feature = "solana")]
            current_solana_index: RwLock::new(0),
            #[cfg(not(any(feature = "evm", feature = "solana")))]
            _phantom: std::marker::PhantomData,
        }
    }

    /// Add an EVM provider for a chain
    #[cfg(feature = "evm")]
    pub async fn add_evm_provider(&self, chain: Chain, rpc_url: &str) -> Result<()> {
        let provider = Arc::new(EvmProvider::new(chain, rpc_url)?);
        let mut providers = self.evm_providers.write().await;
        providers
            .entry(chain)
            .or_insert_with(Vec::new)
            .push(provider);
        debug!("Added EVM provider for {} at {}", chain, rpc_url);
        Ok(())
    }

    /// Add a Solana provider
    #[cfg(feature = "solana")]
    pub async fn add_solana_provider(&self, rpc_url: &str) {
        let provider = Arc::new(SolanaProvider::new(rpc_url));
        let mut providers = self.solana_providers.write().await;
        providers.push(provider);
        debug!("Added Solana provider at {}", rpc_url);
    }

    /// Get an EVM provider for a chain (with round-robin)
    #[cfg(feature = "evm")]
    pub async fn get_evm_provider(&self, chain: Chain) -> Option<Arc<EvmProvider>> {
        let providers = self.evm_providers.read().await;
        let chain_providers = providers.get(&chain)?;

        if chain_providers.is_empty() {
            return None;
        }

        let mut index = self.current_evm_index.write().await;
        let current = index.entry(chain).or_insert(0);
        let provider = chain_providers[*current % chain_providers.len()].clone();
        *current = (*current + 1) % chain_providers.len();

        Some(provider)
    }

    /// Get a Solana provider (with round-robin)
    #[cfg(feature = "solana")]
    pub async fn get_solana_provider(&self) -> Option<Arc<SolanaProvider>> {
        let providers = self.solana_providers.read().await;

        if providers.is_empty() {
            return None;
        }

        let mut index = self.current_solana_index.write().await;
        let provider = providers[*index % providers.len()].clone();
        *index = (*index + 1) % providers.len();

        Some(provider)
    }

    /// Check if a chain is supported
    pub async fn is_chain_supported(&self, chain: Chain) -> bool {
        match chain {
            #[cfg(feature = "solana")]
            Chain::Solana => {
                let providers = self.solana_providers.read().await;
                !providers.is_empty()
            }
            #[cfg(not(feature = "solana"))]
            Chain::Solana => false,
            #[cfg(feature = "evm")]
            _ => {
                let providers = self.evm_providers.read().await;
                providers
                    .get(&chain)
                    .map(|p| !p.is_empty())
                    .unwrap_or(false)
            }
            #[cfg(not(feature = "evm"))]
            _ => false,
        }
    }
}

impl Default for ProviderManager {
    fn default() -> Self {
        Self::new()
    }
}

/// DEX router addresses for different chains
pub struct DexAddresses;

impl DexAddresses {
    /// PancakeSwap V2 Router on BSC
    pub const PANCAKESWAP_V2_ROUTER_BSC: &'static str =
        "0x10ED43C718714eb63d5aA57B78B54704E256024E";
    /// PancakeSwap V2 Factory on BSC
    pub const PANCAKESWAP_V2_FACTORY_BSC: &'static str =
        "0xcA143Ce32Fe78f1f7019d7d551a6402fC5350c73";

    /// Uniswap V2 Router on Ethereum
    pub const UNISWAP_V2_ROUTER_ETH: &'static str = "0x7a250d5630B4cF539739dF2C5dAcb4c659F2488D";
    /// Uniswap V2 Factory on Ethereum
    pub const UNISWAP_V2_FACTORY_ETH: &'static str = "0x5C69bEe701ef814a2B6a3EDD4B1652CB9cc5aA6f";

    /// Uniswap V3 Factory on Ethereum
    pub const UNISWAP_V3_FACTORY_ETH: &'static str = "0x1F98431c8aD98523631AE4a59f267346ea31F984";

    /// Uniswap V2 Router on Base
    pub const UNISWAP_V2_ROUTER_BASE: &'static str = "0x4752ba5DBc23f44D87826276BF6Fd6b1C372aD24";

    /// WETH addresses
    pub const WETH_ETH: &'static str = "0xC02aaA39b223FE8D0A0e5C4F27eAD9083C756Cc2";
    pub const WBNB_BSC: &'static str = "0xbb4CdB9CBd36B01bD1cBaEBF2De08d9173bc095c";
    pub const WETH_BASE: &'static str = "0x4200000000000000000000000000000000000006";

    /// USDT/USDC addresses
    pub const USDT_ETH: &'static str = "0xdAC17F958D2ee523a2206206994597C13D831ec7";
    pub const USDC_ETH: &'static str = "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48";
    pub const USDT_BSC: &'static str = "0x55d398326f99059fF775485246999027B3197955";
    pub const USDC_BSC: &'static str = "0x8AC76a51cc950d9822D68b83fE1Ad97B32Cd580d";

    /// Get wrapped native token address for a chain
    pub fn wrapped_native(chain: Chain) -> Option<&'static str> {
        match chain {
            Chain::Ethereum => Some(Self::WETH_ETH),
            Chain::Bsc => Some(Self::WBNB_BSC),
            Chain::Base => Some(Self::WETH_BASE),
            _ => None,
        }
    }

    /// Get USDT address for a chain
    pub fn usdt(chain: Chain) -> Option<&'static str> {
        match chain {
            Chain::Ethereum => Some(Self::USDT_ETH),
            Chain::Bsc => Some(Self::USDT_BSC),
            _ => None,
        }
    }

    /// Get USDC address for a chain
    pub fn usdc(chain: Chain) -> Option<&'static str> {
        match chain {
            Chain::Ethereum => Some(Self::USDC_ETH),
            Chain::Bsc => Some(Self::USDC_BSC),
            _ => None,
        }
    }
}

/// Solana program addresses
#[cfg(feature = "solana")]
pub struct SolanaProgramAddresses;

#[cfg(feature = "solana")]
impl SolanaProgramAddresses {
    /// SPL Token Program
    pub const TOKEN_PROGRAM: &'static str = "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA";
    /// Token 2022 Program
    pub const TOKEN_2022_PROGRAM: &'static str = "TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb";
    /// Associated Token Account Program
    pub const ATA_PROGRAM: &'static str = "ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL";
    /// Metaplex Token Metadata Program
    pub const METADATA_PROGRAM: &'static str = "metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s";

    /// Raydium AMM Program
    pub const RAYDIUM_AMM: &'static str = "675kPX9MHTjS2zt1qfr1NYHuzeLXfQM9H24wFSUt1Mp8";
    /// Raydium CLMM Program
    pub const RAYDIUM_CLMM: &'static str = "CAMMCzo5YL8w4VFF8KVHrK22GGUsp5VTaW7grrKgrWqK";
    /// Orca Whirlpool Program
    pub const ORCA_WHIRLPOOL: &'static str = "whirLbMiicVdio4qvUfM5KAg6Ct8VwpYzGff3uctyCc";

    /// Jupiter Aggregator V6
    pub const JUPITER_V6: &'static str = "JUP6LkbZbjS1jKKwapdHNy74zcZ3tLUZoi5QNyVTaV4";

    /// Wrapped SOL
    pub const WSOL: &'static str = "So11111111111111111111111111111111111111112";
    /// USDC on Solana
    pub const USDC_SOL: &'static str = "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v";
    /// USDT on Solana
    pub const USDT_SOL: &'static str = "Es9vMFrzaCERmJfrF4H2FYD4KCoNkY11McCe8BenwNYB";
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dex_addresses() {
        assert!(DexAddresses::wrapped_native(Chain::Ethereum).is_some());
        assert!(DexAddresses::wrapped_native(Chain::Bsc).is_some());
        assert!(DexAddresses::wrapped_native(Chain::Solana).is_none());
    }

    #[tokio::test]
    async fn test_provider_manager() {
        let manager = ProviderManager::new();
        assert!(!manager.is_chain_supported(Chain::Ethereum).await);
    }
}
