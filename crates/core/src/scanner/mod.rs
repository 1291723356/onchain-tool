//! 链上扫描模块

pub mod chain_scanner;
pub mod smart_money_tracker;
pub mod transaction_parser;

#[cfg(feature = "evm")]
pub mod base_scanner;
#[cfg(feature = "evm")]
pub mod bsc_scanner;
#[cfg(feature = "evm")]
pub mod eth_scanner;
#[cfg(feature = "evm")]
pub mod tron_scanner;

#[cfg(feature = "solana")]
pub mod solana_scanner;

pub use chain_scanner::{ChainScanner, ScanEvent, ScannerConfig, ScannerStats};
pub use smart_money_tracker::SmartMoneyTracker;
pub use transaction_parser::{ParsedTransaction, TransactionParser};

#[cfg(feature = "evm")]
pub use base_scanner::BaseScanner;
#[cfg(feature = "evm")]
pub use bsc_scanner::BscScanner;
#[cfg(feature = "evm")]
pub use eth_scanner::EthScanner;
#[cfg(feature = "evm")]
pub use tron_scanner::TronScanner;

#[cfg(feature = "solana")]
pub use solana_scanner::SolanaScanner;
