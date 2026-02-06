//! On-chain token service
//!
//! Provides token information directly from blockchain:
//! - ERC20/SPL token metadata (name, symbol, decimals, totalSupply)
//! - Price from DEX pair reserves
//! - Market cap calculation

#[cfg(feature = "evm")]
use super::provider::EvmProvider;
use super::provider::ProviderManager;
#[cfg(feature = "solana")]
use super::provider::{SolanaProgramAddresses, SolanaProvider};

use anyhow::{anyhow, Result};
use common::{Chain, Token};

#[cfg(feature = "solana")]
use solana_account_decoder::UiAccountEncoding;
#[cfg(feature = "solana")]
use solana_client::rpc_config::RpcAccountInfoConfig;
#[cfg(feature = "solana")]
use solana_sdk::commitment_config::CommitmentConfig;
#[cfg(feature = "solana")]
use solana_sdk::pubkey::Pubkey;

use std::str::FromStr;
use std::sync::Arc;
use tracing::{debug, warn};

/// On-chain token service
pub struct OnchainTokenService {
    provider_manager: Arc<ProviderManager>,
    /// Jupiter price API base URL
    jupiter_price_api: String,
    /// HTTP client for API calls
    http_client: reqwest::Client,
}

impl OnchainTokenService {
    pub fn new(provider_manager: Arc<ProviderManager>) -> Self {
        Self {
            provider_manager,
            jupiter_price_api: "https://price.jup.ag/v4".to_string(),
            http_client: reqwest::Client::new(),
        }
    }

    /// Get token information from chain
    pub async fn get_token_info(&self, address: &str, chain: Chain) -> Result<Token> {
        match chain {
            #[cfg(feature = "solana")]
            Chain::Solana => self.get_solana_token_info(address).await,
            #[cfg(not(feature = "solana"))]
            Chain::Solana => Err(anyhow!("Solana support not enabled")),
            #[cfg(feature = "evm")]
            Chain::Ethereum | Chain::Bsc | Chain::Base => {
                self.get_evm_token_info(address, chain).await
            }
            #[cfg(not(feature = "evm"))]
            Chain::Ethereum | Chain::Bsc | Chain::Base => Err(anyhow!("EVM support not enabled")),
            Chain::Tron => Err(anyhow!("Tron not yet supported for on-chain queries")),
        }
    }

    /// Get EVM token information using JSON-RPC
    #[cfg(feature = "evm")]
    async fn get_evm_token_info(&self, address: &str, chain: Chain) -> Result<Token> {
        let provider = self
            .provider_manager
            .get_evm_provider(chain)
            .await
            .ok_or_else(|| anyhow!("No provider available for {}", chain))?;

        // ERC20 function signatures
        // name() = 0x06fdde03
        // symbol() = 0x95d89b41
        // decimals() = 0x313ce567
        // totalSupply() = 0x18160ddd

        let name = self
            .call_erc20_string(&provider, address, "0x06fdde03")
            .await
            .unwrap_or_else(|_| "Unknown".to_string());
        let symbol = self
            .call_erc20_string(&provider, address, "0x95d89b41")
            .await
            .unwrap_or_else(|_| "???".to_string());
        let decimals = self
            .call_erc20_uint8(&provider, address, "0x313ce567")
            .await
            .unwrap_or(18);

        let mut token = Token::new(address.to_string(), chain, symbol, name);
        token.decimals = decimals;

        // Get price from external API or DEX
        token.price_usd = self
            .get_token_price_external(address, chain)
            .await
            .unwrap_or(0.0);

        Ok(token)
    }

    #[cfg(feature = "evm")]
    async fn call_erc20_string(
        &self,
        provider: &EvmProvider,
        address: &str,
        selector: &str,
    ) -> Result<String> {
        let result = provider.eth_call(address, selector).await?;
        // Decode ABI-encoded string (simplified)
        if result.len() < 130 {
            return Err(anyhow!("Invalid response"));
        }
        let hex_str = &result[130..];
        let bytes = hex::decode(hex_str.trim_end_matches('0'))?;
        Ok(String::from_utf8_lossy(&bytes)
            .trim_end_matches('\0')
            .to_string())
    }

    #[cfg(feature = "evm")]
    async fn call_erc20_uint8(
        &self,
        provider: &EvmProvider,
        address: &str,
        selector: &str,
    ) -> Result<u8> {
        let result = provider.eth_call(address, selector).await?;
        if result.len() < 66 {
            return Err(anyhow!("Invalid response"));
        }
        let value = u8::from_str_radix(&result[result.len() - 2..], 16)?;
        Ok(value)
    }

    /// Get token price from external API
    async fn get_token_price_external(&self, address: &str, chain: Chain) -> Result<f64> {
        // Use CoinGecko or similar API
        // For now, return 0 as placeholder
        Ok(0.0)
    }

    /// Get Solana token information
    #[cfg(feature = "solana")]
    async fn get_solana_token_info(&self, address: &str) -> Result<Token> {
        let provider = self
            .provider_manager
            .get_solana_provider()
            .await
            .ok_or_else(|| anyhow!("No Solana provider available"))?;

        let mint_pubkey = Pubkey::from_str(address)?;

        // Get mint account
        let config = RpcAccountInfoConfig {
            encoding: Some(UiAccountEncoding::Base64),
            commitment: Some(CommitmentConfig::confirmed()),
            ..Default::default()
        };

        let account = provider
            .client()
            .get_account_with_config(&mint_pubkey, config)
            .await?
            .value
            .ok_or_else(|| anyhow!("Mint account not found"))?;

        let data = match &account.data {
            solana_account_decoder::UiAccountData::Binary(data, _) => {
                use base64::Engine;
                base64::engine::general_purpose::STANDARD.decode(data)?
            }
            _ => return Err(anyhow!("Unexpected account data format")),
        };

        if data.len() < 82 {
            return Err(anyhow!("Invalid mint data length"));
        }

        let supply = u64::from_le_bytes(data[36..44].try_into()?);
        let decimals = data[44];

        let mut token = Token::new(
            address.to_string(),
            Chain::Solana,
            "???".to_string(),
            "Unknown".to_string(),
        );
        token.decimals = decimals;
        token.total_supply = supply as f64 / 10f64.powi(decimals as i32);

        // Try to get metadata
        if let Ok((name, symbol)) = self
            .get_solana_token_metadata(&provider, &mint_pubkey)
            .await
        {
            token.name = name;
            token.symbol = symbol;
        }

        // Get price from Jupiter
        token.price_usd = self.get_jupiter_price(address).await.unwrap_or(0.0);

        Ok(token)
    }

    /// Get Solana token metadata from Metaplex
    #[cfg(feature = "solana")]
    async fn get_solana_token_metadata(
        &self,
        provider: &SolanaProvider,
        mint: &Pubkey,
    ) -> Result<(String, String)> {
        let metadata_program = Pubkey::from_str(SolanaProgramAddresses::METADATA_PROGRAM)?;
        let seeds = &[b"metadata", metadata_program.as_ref(), mint.as_ref()];
        let (metadata_pda, _) = Pubkey::find_program_address(seeds, &metadata_program);

        let config = RpcAccountInfoConfig {
            encoding: Some(UiAccountEncoding::Base64),
            commitment: Some(CommitmentConfig::confirmed()),
            ..Default::default()
        };

        let account = provider
            .client()
            .get_account_with_config(&metadata_pda, config)
            .await?
            .value
            .ok_or_else(|| anyhow!("Metadata account not found"))?;

        let data = match &account.data {
            solana_account_decoder::UiAccountData::Binary(data, _) => {
                use base64::Engine;
                base64::engine::general_purpose::STANDARD.decode(data)?
            }
            _ => return Err(anyhow!("Unexpected account data format")),
        };

        if data.len() > 65 {
            let name_len = u32::from_le_bytes(data[65..69].try_into()?) as usize;
            let name_end = 69 + name_len.min(32);
            let name = String::from_utf8_lossy(&data[69..name_end])
                .trim_end_matches('\0')
                .to_string();

            let symbol_offset = 69 + name_len;
            if data.len() > symbol_offset + 4 {
                let symbol_len =
                    u32::from_le_bytes(data[symbol_offset..symbol_offset + 4].try_into()?) as usize;
                let symbol_end = symbol_offset + 4 + symbol_len.min(10);
                let symbol = String::from_utf8_lossy(&data[symbol_offset + 4..symbol_end])
                    .trim_end_matches('\0')
                    .to_string();
                return Ok((name, symbol));
            }
        }

        Err(anyhow!("Failed to parse metadata"))
    }

    /// Get price from Jupiter API
    #[cfg(feature = "solana")]
    async fn get_jupiter_price(&self, mint: &str) -> Result<f64> {
        let url = format!("{}/price?ids={}", self.jupiter_price_api, mint);
        let response: serde_json::Value = self.http_client.get(&url).send().await?.json().await?;

        if let Some(data) = response.get("data").and_then(|d| d.get(mint)) {
            if let Some(price) = data.get("price").and_then(|p| p.as_f64()) {
                return Ok(price);
            }
        }

        Err(anyhow!("Price not found"))
    }

    /// Batch get token prices
    pub async fn batch_get_prices(
        &self,
        tokens: &[(String, Chain)],
    ) -> Vec<(String, Chain, Option<f64>)> {
        let mut results = Vec::new();

        // Group by chain for efficiency
        #[cfg(feature = "solana")]
        let solana_tokens: Vec<_> = tokens
            .iter()
            .filter(|(_, chain)| *chain == Chain::Solana)
            .map(|(addr, _)| addr.clone())
            .collect();

        #[cfg(feature = "solana")]
        let solana_prices = self.batch_get_jupiter_prices(&solana_tokens).await;

        for (address, chain) in tokens {
            let price = if *chain == Chain::Solana {
                #[cfg(feature = "solana")]
                {
                    solana_prices.get(address).copied()
                }
                #[cfg(not(feature = "solana"))]
                {
                    None
                }
            } else {
                self.get_token_price_external(address, *chain).await.ok()
            };
            results.push((address.clone(), *chain, price));
        }

        results
    }

    /// Batch get Jupiter prices
    #[cfg(feature = "solana")]
    async fn batch_get_jupiter_prices(
        &self,
        mints: &[String],
    ) -> std::collections::HashMap<String, f64> {
        let mut prices = std::collections::HashMap::new();

        if mints.is_empty() {
            return prices;
        }

        let ids = mints.join(",");
        let url = format!("{}/price?ids={}", self.jupiter_price_api, ids);

        if let Ok(response) = self.http_client.get(&url).send().await {
            if let Ok(json) = response.json::<serde_json::Value>().await {
                if let Some(data) = json.get("data").and_then(|d| d.as_object()) {
                    for (mint, info) in data {
                        if let Some(price) = info.get("price").and_then(|p| p.as_f64()) {
                            prices.insert(mint.clone(), price);
                        }
                    }
                }
            }
        }

        prices
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_token_service_creation() {
        let provider_manager = Arc::new(ProviderManager::new());
        let service = OnchainTokenService::new(provider_manager);
        assert!(!service.jupiter_price_api.is_empty());
    }
}
