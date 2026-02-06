//! On-chain data services
//!
//! This module provides direct blockchain data access for:
//! - Token information (price, market cap, liquidity)
//! - Wallet holdings and balances
//! - Price aggregation from DEX contracts

pub mod price_service;
pub mod provider;
pub mod token_service;
pub mod wallet_service;

pub use price_service::PriceService;
pub use provider::{ChainProvider, DexAddresses, ProviderManager};
pub use token_service::OnchainTokenService;
pub use wallet_service::OnchainWalletService;

#[cfg(feature = "evm")]
pub use provider::EvmProvider;

#[cfg(feature = "solana")]
pub use provider::{SolanaProgramAddresses, SolanaProvider};
