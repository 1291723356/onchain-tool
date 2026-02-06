//! The Graph integration
//!
//! Provides access to indexed blockchain data via subgraphs:
//! - Token holder statistics
//! - Historical trading data
//! - Liquidity pool information

pub mod subgraph_client;

pub use subgraph_client::{SubgraphClient, SubgraphConfig};
