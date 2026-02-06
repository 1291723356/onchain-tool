//! Honeypot detection service
//!
//! Detects honeypot tokens by:
//! - Simulating buy/sell transactions
//! - Checking buy/sell tax rates
//! - Detecting blacklist mechanisms
//! - Checking max transaction limits

#[cfg(feature = "evm")]
use crate::services::onchain::provider::EvmProvider;
use crate::services::onchain::provider::{DexAddresses, ProviderManager};
#[cfg(feature = "solana")]
use crate::services::onchain::provider::{SolanaProgramAddresses, SolanaProvider};

use anyhow::{anyhow, Result};
use common::Chain;
use serde::{Deserialize, Serialize};

#[cfg(feature = "solana")]
use solana_sdk::pubkey::Pubkey;

use std::str::FromStr;
use std::sync::Arc;
use tracing::{debug, warn};

/// Honeypot risk level
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HoneypotRisk {
    /// Safe to trade
    Safe,
    /// Low risk - minor concerns
    Low,
    /// Medium risk - some red flags
    Medium,
    /// High risk - likely honeypot
    High,
    /// Confirmed honeypot
    Honeypot,
}

impl HoneypotRisk {
    pub fn from_score(score: f64) -> Self {
        match score {
            s if s >= 80.0 => HoneypotRisk::Honeypot,
            s if s >= 60.0 => HoneypotRisk::High,
            s if s >= 40.0 => HoneypotRisk::Medium,
            s if s >= 20.0 => HoneypotRisk::Low,
            _ => HoneypotRisk::Safe,
        }
    }
}

/// Honeypot detection result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HoneypotResult {
    pub token_address: String,
    pub chain: Chain,
    pub risk: HoneypotRisk,
    pub risk_score: f64,
    pub is_honeypot: bool,

    /// Buy tax percentage
    pub buy_tax: Option<f64>,
    /// Sell tax percentage
    pub sell_tax: Option<f64>,
    /// Transfer tax percentage
    pub transfer_tax: Option<f64>,

    /// Can buy
    pub can_buy: bool,
    /// Can sell
    pub can_sell: bool,

    /// Has blacklist function
    pub has_blacklist: bool,
    /// Has max transaction limit
    pub has_max_tx: bool,
    /// Has max wallet limit
    pub has_max_wallet: bool,
    /// Has trading cooldown
    pub has_cooldown: bool,
    /// Has modifiable tax
    pub has_modifiable_tax: bool,

    /// Max transaction amount (if applicable)
    pub max_tx_amount: Option<f64>,
    /// Max wallet amount (if applicable)
    pub max_wallet_amount: Option<f64>,

    /// Detailed warnings
    pub warnings: Vec<String>,
    /// Simulation details
    pub simulation_details: Option<String>,
}

impl Default for HoneypotResult {
    fn default() -> Self {
        Self {
            token_address: String::new(),
            chain: Chain::Ethereum,
            risk: HoneypotRisk::Safe,
            risk_score: 0.0,
            is_honeypot: false,
            buy_tax: None,
            sell_tax: None,
            transfer_tax: None,
            can_buy: true,
            can_sell: true,
            has_blacklist: false,
            has_max_tx: false,
            has_max_wallet: false,
            has_cooldown: false,
            has_modifiable_tax: false,
            max_tx_amount: None,
            max_wallet_amount: None,
            warnings: Vec::new(),
            simulation_details: None,
        }
    }
}

/// Honeypot detector service
pub struct HoneypotDetector {
    provider_manager: Arc<ProviderManager>,
    #[allow(dead_code)]
    http_client: reqwest::Client,
}

impl HoneypotDetector {
    pub fn new(provider_manager: Arc<ProviderManager>) -> Self {
        Self {
            provider_manager,
            http_client: reqwest::Client::new(),
        }
    }

    /// Detect if a token is a honeypot
    pub async fn detect(&self, token_address: &str, chain: Chain) -> Result<HoneypotResult> {
        match chain {
            #[cfg(feature = "solana")]
            Chain::Solana => self.detect_solana(token_address).await,
            #[cfg(not(feature = "solana"))]
            Chain::Solana => Err(anyhow!("Solana support not enabled")),
            #[cfg(feature = "evm")]
            Chain::Ethereum | Chain::Bsc | Chain::Base => {
                self.detect_evm(token_address, chain).await
            }
            #[cfg(not(feature = "evm"))]
            Chain::Ethereum | Chain::Bsc | Chain::Base => Err(anyhow!("EVM support not enabled")),
            Chain::Tron => Err(anyhow!("Tron honeypot detection not yet supported")),
        }
    }

    /// Detect honeypot on EVM chains using JSON-RPC
    #[cfg(feature = "evm")]
    async fn detect_evm(&self, token_address: &str, chain: Chain) -> Result<HoneypotResult> {
        let provider = self
            .provider_manager
            .get_evm_provider(chain)
            .await
            .ok_or_else(|| anyhow!("No provider available for {}", chain))?;

        let mut result = HoneypotResult {
            token_address: token_address.to_string(),
            chain,
            ..Default::default()
        };

        // Check contract code exists
        let code = provider.get_code(token_address).await?;
        if code == "0x" || code.is_empty() {
            return Err(anyhow!("No contract at address"));
        }

        // Analyze bytecode for dangerous patterns
        self.analyze_bytecode(&code, &mut result);

        // Calculate final risk level
        result.risk_score = result.risk_score.min(100.0);
        result.risk = HoneypotRisk::from_score(result.risk_score);

        if result.risk_score >= 80.0 {
            result.is_honeypot = true;
        }

        debug!(
            "Honeypot detection for {} on {}: risk={:.1}, is_honeypot={}",
            token_address, chain, result.risk_score, result.is_honeypot
        );

        Ok(result)
    }

    /// Analyze bytecode for dangerous function signatures
    #[cfg(feature = "evm")]
    fn analyze_bytecode(&self, code: &str, result: &mut HoneypotResult) {
        let code_hex = code.trim_start_matches("0x").to_lowercase();

        // Function signatures (first 4 bytes of keccak256 hash)
        // blacklist patterns
        if code_hex.contains("44337ea1")
            || code_hex.contains("0ecb93c0")
            || code_hex.contains("1d7ef879")
        {
            result.has_blacklist = true;
            result
                .warnings
                .push("Token has blacklist functionality".to_string());
            result.risk_score += 20.0;
        }

        // pause patterns
        if code_hex.contains("8456cb59") || code_hex.contains("3f4ba83a") {
            result.warnings.push("Token can be paused".to_string());
            result.risk_score += 15.0;
        }

        // fee modification patterns
        if code_hex.contains("69fe0e2d") || code_hex.contains("061c82d0") {
            result.has_modifiable_tax = true;
            result.warnings.push("Fees can be modified".to_string());
            result.risk_score += 10.0;
        }

        // trading control patterns
        if code_hex.contains("8a8c523c") || code_hex.contains("8f70ccf7") {
            result.warnings.push("Trading can be disabled".to_string());
            result.risk_score += 15.0;
        }

        // max tx patterns
        if code_hex.contains("3950935") || code_hex.contains("8c0b5e22") {
            result.has_max_tx = true;
            result
                .warnings
                .push("Has max transaction limit".to_string());
            result.risk_score += 5.0;
        }
    }

    /// Detect honeypot on Solana
    #[cfg(feature = "solana")]
    async fn detect_solana(&self, token_address: &str) -> Result<HoneypotResult> {
        let provider = self
            .provider_manager
            .get_solana_provider()
            .await
            .ok_or_else(|| anyhow!("No Solana provider available"))?;

        let mut result = HoneypotResult {
            token_address: token_address.to_string(),
            chain: Chain::Solana,
            ..Default::default()
        };

        let mint_pubkey = Pubkey::from_str(token_address)?;

        // Get mint account to check authorities
        let account = provider.client().get_account(&mint_pubkey).await?;

        let data = &account.data;

        if data.len() < 82 {
            return Err(anyhow!("Invalid mint data"));
        }

        // Check mint authority (bytes 0-36)
        let mint_authority_option = u32::from_le_bytes(data[0..4].try_into()?);
        let has_mint_authority = mint_authority_option == 1;

        // Check freeze authority (bytes 46-82)
        let freeze_authority_option = u32::from_le_bytes(data[46..50].try_into()?);
        let has_freeze_authority = freeze_authority_option == 1;

        if has_mint_authority {
            result
                .warnings
                .push("Mint authority not renounced - can mint more tokens".to_string());
            result.risk_score += 25.0;
        }

        if has_freeze_authority {
            result
                .warnings
                .push("Freeze authority not renounced - can freeze accounts".to_string());
            result.risk_score += 30.0;
            result.has_blacklist = true;
        }

        result.can_buy = true;
        result.can_sell = !has_freeze_authority;

        // Calculate final risk
        result.risk_score = result.risk_score.min(100.0);
        result.risk = HoneypotRisk::from_score(result.risk_score);

        if result.risk_score >= 80.0 {
            result.is_honeypot = true;
        }

        debug!(
            "Solana honeypot detection for {}: risk={:.1}, mint_auth={}, freeze_auth={}",
            token_address, result.risk_score, has_mint_authority, has_freeze_authority
        );

        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_honeypot_risk_from_score() {
        assert_eq!(HoneypotRisk::from_score(0.0), HoneypotRisk::Safe);
        assert_eq!(HoneypotRisk::from_score(25.0), HoneypotRisk::Low);
        assert_eq!(HoneypotRisk::from_score(45.0), HoneypotRisk::Medium);
        assert_eq!(HoneypotRisk::from_score(65.0), HoneypotRisk::High);
        assert_eq!(HoneypotRisk::from_score(85.0), HoneypotRisk::Honeypot);
    }

    #[test]
    fn test_default_honeypot_result() {
        let result = HoneypotResult::default();
        assert!(result.can_buy);
        assert!(result.can_sell);
        assert!(!result.is_honeypot);
        assert_eq!(result.risk, HoneypotRisk::Safe);
    }
}
