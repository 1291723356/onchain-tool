//! Contract risk analyzer
//!
//! Analyzes smart contract code and state for risks:
//! - Proxy/upgradeable contracts
//! - Dangerous functions (mint, blacklist, pause)
//! - Owner privileges
//! - Code verification status

#[cfg(feature = "evm")]
use crate::services::onchain::provider::EvmProvider;
use crate::services::onchain::provider::ProviderManager;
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

/// Contract risk level
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ContractRiskLevel {
    /// Verified and safe
    Safe,
    /// Minor concerns
    Low,
    /// Some risks present
    Medium,
    /// Significant risks
    High,
    /// Critical risks
    Critical,
}

impl ContractRiskLevel {
    pub fn from_score(score: f64) -> Self {
        match score {
            s if s >= 80.0 => ContractRiskLevel::Critical,
            s if s >= 60.0 => ContractRiskLevel::High,
            s if s >= 40.0 => ContractRiskLevel::Medium,
            s if s >= 20.0 => ContractRiskLevel::Low,
            _ => ContractRiskLevel::Safe,
        }
    }
}

/// Contract risk analysis result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContractRiskResult {
    pub token_address: String,
    pub chain: Chain,
    pub risk_level: ContractRiskLevel,
    pub risk_score: f64,

    /// Contract verification status
    pub is_verified: bool,
    /// Is proxy/upgradeable contract
    pub is_proxy: bool,
    /// Is ownership renounced
    pub is_renounced: bool,

    /// Has mint function
    pub has_mint: bool,
    /// Has blacklist function
    pub has_blacklist: bool,
    /// Has pause function
    pub has_pause: bool,
    /// Is currently paused
    pub is_paused: bool,
    /// Has fee modification function
    pub has_fee_modification: bool,
    /// Has trading enable/disable
    pub has_trading_control: bool,
    /// Has trading cooldown
    pub has_cooldown: bool,

    /// Owner address (if not renounced)
    pub owner: Option<String>,
    /// Contract creation timestamp
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Contract age in hours
    pub age_hours: Option<f64>,

    /// Solana specific: mint authority
    pub mint_authority: Option<String>,
    /// Solana specific: freeze authority
    pub freeze_authority: Option<String>,
    /// Solana specific: update authority (for metadata)
    pub update_authority: Option<String>,

    /// Risk factors found
    pub risk_factors: Vec<RiskFactor>,
    /// Detailed warnings
    pub warnings: Vec<String>,
}

/// Individual risk factor
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskFactor {
    pub name: String,
    pub description: String,
    pub severity: ContractRiskLevel,
    pub score_impact: f64,
}

impl Default for ContractRiskResult {
    fn default() -> Self {
        Self {
            token_address: String::new(),
            chain: Chain::Ethereum,
            risk_level: ContractRiskLevel::Safe,
            risk_score: 0.0,
            is_verified: false,
            is_proxy: false,
            is_renounced: true,
            has_mint: false,
            has_blacklist: false,
            has_pause: false,
            is_paused: false,
            has_fee_modification: false,
            has_trading_control: false,
            has_cooldown: false,
            owner: None,
            created_at: None,
            age_hours: None,
            mint_authority: None,
            freeze_authority: None,
            update_authority: None,
            risk_factors: Vec::new(),
            warnings: Vec::new(),
        }
    }
}

/// Contract analyzer service
pub struct ContractAnalyzer {
    provider_manager: Arc<ProviderManager>,
    #[allow(dead_code)]
    http_client: reqwest::Client,
}

impl ContractAnalyzer {
    pub fn new(provider_manager: Arc<ProviderManager>) -> Self {
        Self {
            provider_manager,
            http_client: reqwest::Client::new(),
        }
    }

    /// Analyze contract for risks
    pub async fn analyze(&self, token_address: &str, chain: Chain) -> Result<ContractRiskResult> {
        match chain {
            #[cfg(feature = "solana")]
            Chain::Solana => self.analyze_solana(token_address).await,
            #[cfg(not(feature = "solana"))]
            Chain::Solana => Err(anyhow!("Solana support not enabled")),
            #[cfg(feature = "evm")]
            Chain::Ethereum | Chain::Bsc | Chain::Base => {
                self.analyze_evm(token_address, chain).await
            }
            #[cfg(not(feature = "evm"))]
            Chain::Ethereum | Chain::Bsc | Chain::Base => Err(anyhow!("EVM support not enabled")),
            Chain::Tron => Err(anyhow!("Tron contract analysis not yet supported")),
        }
    }

    /// Analyze EVM contract using JSON-RPC
    #[cfg(feature = "evm")]
    async fn analyze_evm(&self, token_address: &str, chain: Chain) -> Result<ContractRiskResult> {
        let provider = self
            .provider_manager
            .get_evm_provider(chain)
            .await
            .ok_or_else(|| anyhow!("No provider available for {}", chain))?;

        let mut result = ContractRiskResult {
            token_address: token_address.to_string(),
            chain,
            ..Default::default()
        };

        // Check if contract exists
        let code = provider.get_code(token_address).await?;
        if code == "0x" || code.is_empty() {
            return Err(anyhow!("No contract at address"));
        }

        // Check for proxy pattern
        result.is_proxy = self.detect_proxy_pattern(&code);
        if result.is_proxy {
            result.add_risk_factor(
                "Proxy Contract",
                "Contract is upgradeable - logic can be changed",
                ContractRiskLevel::High,
                25.0,
            );
        }

        // Analyze bytecode for dangerous patterns
        self.analyze_bytecode(&code, &mut result);

        // Calculate final risk
        result.risk_score = result.risk_factors.iter().map(|f| f.score_impact).sum();
        result.risk_score = result.risk_score.min(100.0);
        result.risk_level = ContractRiskLevel::from_score(result.risk_score);

        debug!(
            "Contract analysis for {} on {}: risk={:.1}, level={:?}",
            token_address, chain, result.risk_score, result.risk_level
        );

        Ok(result)
    }

    /// Detect proxy pattern in bytecode
    #[cfg(feature = "evm")]
    fn detect_proxy_pattern(&self, code: &str) -> bool {
        let code_hex = code.trim_start_matches("0x").to_lowercase();

        // EIP-1167 minimal proxy
        if code_hex.starts_with("363d3d373d3d3d363d73") {
            return true;
        }

        // Check for delegatecall pattern (0xf4 opcode)
        if code_hex.contains("f4") {
            return true;
        }

        false
    }

    /// Analyze bytecode for dangerous function signatures
    #[cfg(feature = "evm")]
    fn analyze_bytecode(&self, code: &str, result: &mut ContractRiskResult) {
        let code_hex = code.trim_start_matches("0x").to_lowercase();

        // mint(address,uint256) = 0x40c10f19
        if code_hex.contains("40c10f19") || code_hex.contains("4e6ec247") {
            result.has_mint = true;
            result.add_risk_factor(
                "Mint Function",
                "Contract has mint function - supply can be increased",
                ContractRiskLevel::High,
                20.0,
            );
        }

        // blacklist patterns
        if code_hex.contains("44337ea1")
            || code_hex.contains("0ecb93c0")
            || code_hex.contains("1d7ef879")
        {
            result.has_blacklist = true;
            result.add_risk_factor(
                "Blacklist Function",
                "Contract can blacklist addresses from trading",
                ContractRiskLevel::High,
                20.0,
            );
        }

        // pause patterns
        if code_hex.contains("8456cb59") || code_hex.contains("3f4ba83a") {
            result.has_pause = true;
            result.add_risk_factor(
                "Pausable Contract",
                "Contract can be paused by owner",
                ContractRiskLevel::Medium,
                10.0,
            );
        }

        // fee modification patterns
        if code_hex.contains("69fe0e2d") || code_hex.contains("061c82d0") {
            result.has_fee_modification = true;
            result.add_risk_factor(
                "Modifiable Fees",
                "Contract fees can be changed by owner",
                ContractRiskLevel::Medium,
                10.0,
            );
        }

        // trading control patterns
        if code_hex.contains("8a8c523c") || code_hex.contains("8f70ccf7") {
            result.has_trading_control = true;
            result.add_risk_factor(
                "Trading Control",
                "Owner can enable/disable trading",
                ContractRiskLevel::Medium,
                15.0,
            );
        }
    }

    /// Analyze Solana token
    #[cfg(feature = "solana")]
    async fn analyze_solana(&self, token_address: &str) -> Result<ContractRiskResult> {
        let provider = self
            .provider_manager
            .get_solana_provider()
            .await
            .ok_or_else(|| anyhow!("No Solana provider available"))?;

        let mut result = ContractRiskResult {
            token_address: token_address.to_string(),
            chain: Chain::Solana,
            ..Default::default()
        };

        let mint_pubkey = Pubkey::from_str(token_address)?;

        // Get mint account
        let account = provider.client().get_account(&mint_pubkey).await?;
        let data = &account.data;

        if data.len() < 82 {
            return Err(anyhow!("Invalid mint data"));
        }

        // Parse mint authority (bytes 0-36)
        let mint_authority_option = u32::from_le_bytes(data[0..4].try_into()?);
        if mint_authority_option == 1 {
            let mint_authority = Pubkey::try_from(&data[4..36])?;
            result.mint_authority = Some(mint_authority.to_string());
            result.has_mint = true;
            result.is_renounced = false;
            result.add_risk_factor(
                "Active Mint Authority",
                "Token supply can be increased",
                ContractRiskLevel::High,
                25.0,
            );
        }

        // Parse freeze authority (bytes 46-82)
        let freeze_authority_option = u32::from_le_bytes(data[46..50].try_into()?);
        if freeze_authority_option == 1 {
            let freeze_authority = Pubkey::try_from(&data[50..82])?;
            result.freeze_authority = Some(freeze_authority.to_string());
            result.has_blacklist = true;
            result.add_risk_factor(
                "Active Freeze Authority",
                "Token accounts can be frozen",
                ContractRiskLevel::High,
                30.0,
            );
        }

        // If no authorities are active, it's renounced
        if result.mint_authority.is_none() && result.freeze_authority.is_none() {
            result.is_renounced = true;
        }

        // Calculate final risk
        result.risk_score = result.risk_factors.iter().map(|f| f.score_impact).sum();
        result.risk_score = result.risk_score.min(100.0);
        result.risk_level = ContractRiskLevel::from_score(result.risk_score);

        debug!(
            "Solana contract analysis for {}: risk={:.1}, mint_auth={:?}, freeze_auth={:?}",
            token_address, result.risk_score, result.mint_authority, result.freeze_authority
        );

        Ok(result)
    }
}

impl ContractRiskResult {
    /// Add a risk factor
    fn add_risk_factor(
        &mut self,
        name: &str,
        description: &str,
        severity: ContractRiskLevel,
        score_impact: f64,
    ) {
        self.risk_factors.push(RiskFactor {
            name: name.to_string(),
            description: description.to_string(),
            severity,
            score_impact,
        });
        self.warnings.push(format!("{}: {}", name, description));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_contract_risk_level_from_score() {
        assert_eq!(ContractRiskLevel::from_score(0.0), ContractRiskLevel::Safe);
        assert_eq!(ContractRiskLevel::from_score(25.0), ContractRiskLevel::Low);
        assert_eq!(
            ContractRiskLevel::from_score(45.0),
            ContractRiskLevel::Medium
        );
        assert_eq!(ContractRiskLevel::from_score(65.0), ContractRiskLevel::High);
        assert_eq!(
            ContractRiskLevel::from_score(85.0),
            ContractRiskLevel::Critical
        );
    }

    #[test]
    fn test_default_contract_risk_result() {
        let result = ContractRiskResult::default();
        assert!(result.is_renounced);
        assert!(!result.has_mint);
        assert!(!result.has_blacklist);
        assert_eq!(result.risk_level, ContractRiskLevel::Safe);
    }

    #[test]
    fn test_add_risk_factor() {
        let mut result = ContractRiskResult::default();
        result.add_risk_factor("Test", "Test description", ContractRiskLevel::Medium, 10.0);

        assert_eq!(result.risk_factors.len(), 1);
        assert_eq!(result.warnings.len(), 1);
        assert_eq!(result.risk_factors[0].name, "Test");
    }
}
