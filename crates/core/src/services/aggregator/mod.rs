//! Data aggregation layer
//!
//! Provides unified interface with fallback logic:
//! - Primary: On-chain direct queries
//! - Secondary: The Graph subgraphs
//! - Fallback: DexScreener/GMGN APIs

pub mod data_aggregator;

pub use data_aggregator::{DataAggregator, DataAggregatorConfig, DataSource};
