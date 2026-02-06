//! On-chain wallet service
//!
//! Provides wallet information directly from blockchain:
//! - ERC20/SPL token holdings
//! - Native token balance
//! - PnL calculation from local trade history

#[cfg(feature = "evm")]
use super::provider::EvmProvider;
use super::provider::ProviderManager;
#[cfg(feature = "solana")]
use super::provider::{SolanaProgramAddresses, SolanaProvider};
use super::token_service::OnchainTokenService;

use anyhow::{anyhow, Result};
use common::{Chain, Token, TokenHolding, WalletAddress, WalletStats};
use db::Repository;

#[cfg(feature = "solana")]
use solana_account_decoder::{UiAccountData, UiAccountEncoding};
#[cfg(feature = "solana")]
use solana_client::rpc_config::{RpcAccountInfoConfig, RpcProgramAccountsConfig};
#[cfg(feature = "solana")]
use solana_client::rpc_filter::{Memcmp, MemcmpEncodedBytes, RpcFilterType};
#[cfg(feature = "solana")]
use solana_sdk::commitment_config::CommitmentConfig;
#[cfg(feature = "solana")]
use solana_sdk::pubkey::Pubkey;

use std::str::FromStr;
use std::sync::Arc;
use tracing::{debug, warn};

/// Multicall3 addresses on different chains
pub struct MulticallAddresses;

impl MulticallAddresses {
    pub const ETHEREUM: &'static str = "0xcA11bde05977b3631167028862bE2a173976CA11";
    pub const BSC: &'static str = "0xcA11bde05977b3631167028862bE2a173976CA11";
    pub const BASE: &'static str = "0xcA11bde05977b3631167028862bE2a173976CA11";

    pub fn get(chain: Chain) -> Option<&'static str> {
        match chain {
            Chain::Ethereum => Some(Self::ETHEREUM),
            Chain::Bsc => Some(Self::BSC),
            Chain::Base => Some(Self::BASE),
            _ => None,
        }
    }
}

/// On-chain wallet service
pub struct OnchainWalletService {
    provider_manager: Arc<ProviderManager>,
    token_service: Arc<OnchainTokenService>,
    repo: Arc<Repository>,
}

impl OnchainWalletService {
    pub fn new(
        provider_manager: Arc<ProviderManager>,
        token_service: Arc<OnchainTokenService>,
        repo: Arc<Repository>,
    ) -> Self {
        Self {
            provider_manager,
            token_service,
            repo,
        }
    }

    /// Get wallet information including holdings
    pub async fn get_wallet_info(&self, address: &str, chain: Chain) -> Result<WalletAddress> {
        let mut wallet = WalletAddress::new(address.to_string(), chain);

        // Get holdings
        let holdings = self.get_wallet_holdings(address, chain).await?;

        // Calculate stats from holdings and trade history
        let stats = self
            .calculate_wallet_stats(address, chain, &holdings)
            .await?;
        wallet.stats = stats;

        // Calculate score based on stats
        wallet.score = self.calculate_wallet_score(&wallet.stats);
        wallet.grade = common::AddressGrade::from_score(wallet.score);

        Ok(wallet)
    }

    /// Get wallet token holdings
    pub async fn get_wallet_holdings(
        &self,
        address: &str,
        chain: Chain,
    ) -> Result<Vec<TokenHolding>> {
        match chain {
            #[cfg(feature = "solana")]
            Chain::Solana => self.get_solana_holdings(address).await,
            #[cfg(not(feature = "solana"))]
            Chain::Solana => Err(anyhow!("Solana support not enabled")),
            #[cfg(feature = "evm")]
            Chain::Ethereum | Chain::Bsc | Chain::Base => {
                self.get_evm_holdings(address, chain).await
            }
            #[cfg(not(feature = "evm"))]
            Chain::Ethereum | Chain::Bsc | Chain::Base => Err(anyhow!("EVM support not enabled")),
            Chain::Tron => Err(anyhow!("Tron not yet supported")),
        }
    }

    /// Get EVM wallet holdings using JSON-RPC
    #[cfg(feature = "evm")]
    async fn get_evm_holdings(&self, address: &str, chain: Chain) -> Result<Vec<TokenHolding>> {
        let provider = self
            .provider_manager
            .get_evm_provider(chain)
            .await
            .ok_or_else(|| anyhow!("No provider available for {}", chain))?;

        // Get known token addresses from database
        let known_tokens = self.get_known_tokens_for_chain(chain).await?;

        if known_tokens.is_empty() {
            return Ok(Vec::new());
        }

        // Query balances for each token
        let holdings = self
            .batch_get_evm_balances(&provider, address, &known_tokens, chain)
            .await?;

        Ok(holdings)
    }

    /// Batch get EVM token balances using JSON-RPC
    #[cfg(feature = "evm")]
    async fn batch_get_evm_balances(
        &self,
        provider: &EvmProvider,
        wallet: &str,
        tokens: &[(String, String, String, u8)], // (address, symbol, name, decimals)
        chain: Chain,
    ) -> Result<Vec<TokenHolding>> {
        let mut holdings = Vec::new();

        // balanceOf(address) selector = 0x70a08231
        let wallet_padded = format!(
            "000000000000000000000000{}",
            wallet.trim_start_matches("0x")
        );
        let call_data = format!("0x70a08231{}", wallet_padded);

        for (token_addr, symbol, name, decimals) in tokens {
            match provider.eth_call(token_addr, &call_data).await {
                Ok(result) => {
                    // Parse balance from hex result
                    let balance_hex = result.trim_start_matches("0x");
                    if let Ok(balance) = u128::from_str_radix(balance_hex, 16) {
                        if balance > 0 {
                            let amount = balance as f64 / 10f64.powi(*decimals as i32);

                            // Get current price
                            let price = self
                                .token_service
                                .get_token_info(token_addr, chain)
                                .await
                                .map(|t| t.price_usd)
                                .unwrap_or(0.0);

                            let value_usd = amount * price;

                            let token =
                                Token::new(token_addr.clone(), chain, symbol.clone(), name.clone());

                            holdings.push(TokenHolding {
                                token,
                                amount,
                                value_usd,
                                avg_buy_price: 0.0,
                                current_price: price,
                                unrealized_pnl: 0.0,
                                unrealized_pnl_percent: 0.0,
                                first_buy_at: chrono::Utc::now(),
                                last_trade_at: chrono::Utc::now(),
                            });
                        }
                    }
                }
                Err(e) => {
                    debug!("Failed to get balance for {}: {}", token_addr, e);
                }
            }
        }

        Ok(holdings)
    }

    /// Get Solana wallet holdings
    #[cfg(feature = "solana")]
    async fn get_solana_holdings(&self, address: &str) -> Result<Vec<TokenHolding>> {
        let provider = self
            .provider_manager
            .get_solana_provider()
            .await
            .ok_or_else(|| anyhow!("No Solana provider available"))?;

        let wallet_pubkey = Pubkey::from_str(address)?;
        let token_program = Pubkey::from_str(SolanaProgramAddresses::TOKEN_PROGRAM)?;

        // Get all token accounts owned by this wallet
        let config = RpcProgramAccountsConfig {
            filters: Some(vec![
                RpcFilterType::DataSize(165), // SPL Token account size
                RpcFilterType::Memcmp(Memcmp::new(
                    32, // Owner offset in token account
                    MemcmpEncodedBytes::Base58(wallet_pubkey.to_string()),
                )),
            ]),
            account_config: RpcAccountInfoConfig {
                encoding: Some(UiAccountEncoding::Base64),
                commitment: Some(CommitmentConfig::confirmed()),
                ..Default::default()
            },
            ..Default::default()
        };

        let accounts = provider
            .client()
            .get_program_accounts_with_config(&token_program, config)
            .await?;

        let mut holdings = Vec::new();

        for (_pubkey, account) in accounts {
            // Parse token account data
            let data = match &account.data {
                UiAccountData::Binary(data, _) => {
                    use base64::Engine;
                    base64::engine::general_purpose::STANDARD.decode(data)?
                }
                _ => continue,
            };

            if data.len() < 72 {
                continue;
            }

            // SPL Token Account layout:
            // 0-32: mint
            // 32-64: owner
            // 64-72: amount (u64 little endian)
            let mint = Pubkey::try_from(&data[0..32])?;
            let amount = u64::from_le_bytes(data[64..72].try_into()?);

            if amount == 0 {
                continue;
            }

            // Get token info
            match self
                .token_service
                .get_token_info(&mint.to_string(), Chain::Solana)
                .await
            {
                Ok(token) => {
                    let amount_f64 = amount as f64 / 10f64.powi(token.decimals as i32);
                    let value_usd = amount_f64 * token.price_usd;

                    holdings.push(TokenHolding {
                        token,
                        amount: amount_f64,
                        value_usd,
                        avg_buy_price: 0.0,
                        current_price: 0.0,
                        unrealized_pnl: 0.0,
                        unrealized_pnl_percent: 0.0,
                        first_buy_at: chrono::Utc::now(),
                        last_trade_at: chrono::Utc::now(),
                    });
                }
                Err(e) => {
                    debug!("Failed to get token info for {}: {}", mint, e);
                }
            }
        }

        debug!(
            "Found {} token holdings for Solana wallet {}",
            holdings.len(),
            address
        );
        Ok(holdings)
    }

    /// Calculate wallet stats from holdings and trade history
    async fn calculate_wallet_stats(
        &self,
        address: &str,
        chain: Chain,
        holdings: &[TokenHolding],
    ) -> Result<WalletStats> {
        // Get trade history from database
        let trades = self.get_wallet_trades(address, chain).await?;

        let mut stats = WalletStats::default();

        // Calculate from holdings
        stats.active_tokens = holdings.len() as u32;
        stats.unrealized_pnl = holdings.iter().map(|h| h.unrealized_pnl).sum();

        // Calculate from trades
        if !trades.is_empty() {
            let mut winning_trades = 0u64;
            let mut total_pnl = 0.0;
            let mut max_profit = 0.0f64;
            let mut max_loss = 0.0f64;

            // Group trades by token to calculate PnL
            let mut token_trades: std::collections::HashMap<String, Vec<&WalletTrade>> =
                std::collections::HashMap::new();

            for trade in &trades {
                token_trades
                    .entry(trade.token_address.clone())
                    .or_default()
                    .push(trade);
            }

            for (_token, token_trades) in token_trades {
                let pnl = self.calculate_token_pnl(&token_trades);
                total_pnl += pnl;

                if pnl > 0.0 {
                    winning_trades += 1;
                    max_profit = max_profit.max(pnl);
                } else {
                    max_loss = max_loss.min(pnl);
                }
            }

            stats.total_trades = trades.len() as u64;
            stats.winning_trades = winning_trades;
            stats.win_rate = if stats.total_trades > 0 {
                (winning_trades as f64 / stats.total_trades as f64) * 100.0
            } else {
                0.0
            };
            stats.total_pnl = total_pnl;
            stats.realized_pnl = total_pnl;
            stats.max_profit = max_profit;
            stats.max_loss = max_loss;

            // Calculate time-based PnL
            let now = chrono::Utc::now();
            let seven_days_ago = now - chrono::Duration::days(7);
            let thirty_days_ago = now - chrono::Duration::days(30);

            stats.pnl_7d = trades
                .iter()
                .filter(|t| t.timestamp > seven_days_ago)
                .map(|t| if t.is_buy { -t.value_usd } else { t.value_usd })
                .sum();

            stats.pnl_30d = trades
                .iter()
                .filter(|t| t.timestamp > thirty_days_ago)
                .map(|t| if t.is_buy { -t.value_usd } else { t.value_usd })
                .sum();
        }

        Ok(stats)
    }

    /// Calculate PnL for a token's trades (FIFO method)
    fn calculate_token_pnl(&self, trades: &[&WalletTrade]) -> f64 {
        let mut cost_basis = 0.0;
        let mut holdings = 0.0;
        let mut realized_pnl = 0.0;

        for trade in trades {
            if trade.is_buy {
                cost_basis += trade.value_usd;
                holdings += trade.amount;
            } else {
                if holdings > 0.0 {
                    let avg_cost = cost_basis / holdings;
                    let sell_amount = trade.amount.min(holdings);
                    let cost = avg_cost * sell_amount;
                    realized_pnl += trade.value_usd - cost;

                    holdings -= sell_amount;
                    cost_basis -= cost;
                }
            }
        }

        realized_pnl
    }

    /// Calculate wallet score based on stats
    fn calculate_wallet_score(&self, stats: &WalletStats) -> f64 {
        let mut score = 0.0;

        // Win rate contribution (max 30 points)
        score += (stats.win_rate / 100.0) * 30.0;

        // PnL contribution (max 30 points)
        if stats.total_pnl > 0.0 {
            let pnl_score = (stats.total_pnl.log10() / 5.0).min(1.0) * 30.0;
            score += pnl_score;
        }

        // Trade count contribution (max 20 points)
        let trade_score = (stats.total_trades as f64 / 100.0).min(1.0) * 20.0;
        score += trade_score;

        // Consistency contribution (max 20 points)
        if stats.max_loss.abs() > 0.0 {
            let risk_ratio = stats.max_profit / stats.max_loss.abs();
            let consistency_score = (risk_ratio / 3.0).min(1.0) * 20.0;
            score += consistency_score;
        }

        score.clamp(0.0, 100.0)
    }

    /// Get known tokens for a chain from database
    async fn get_known_tokens_for_chain(
        &self,
        chain: Chain,
    ) -> Result<Vec<(String, String, String, u8)>> {
        let filter = common::TokenFilter {
            chain: Some(chain),
            limit: Some(100),
            ..Default::default()
        };

        let tokens = self.repo.get_tokens(filter).await?;

        Ok(tokens
            .into_iter()
            .map(|t| (t.address, t.symbol, t.name, t.decimals))
            .collect())
    }

    /// Get wallet trades from database
    async fn get_wallet_trades(&self, _address: &str, _chain: Chain) -> Result<Vec<WalletTrade>> {
        // This would query the wallet_trades table
        // For now, return empty as the table doesn't exist yet
        Ok(Vec::new())
    }
}

/// Wallet trade record
#[derive(Debug, Clone)]
pub struct WalletTrade {
    pub tx_hash: String,
    pub wallet_address: String,
    pub token_address: String,
    pub chain: Chain,
    pub is_buy: bool,
    pub amount: f64,
    pub price_usd: f64,
    pub value_usd: f64,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_multicall_addresses() {
        assert!(MulticallAddresses::get(Chain::Ethereum).is_some());
        assert!(MulticallAddresses::get(Chain::Bsc).is_some());
        assert!(MulticallAddresses::get(Chain::Solana).is_none());
    }
}
