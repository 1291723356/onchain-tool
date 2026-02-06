//! Security detection services
//!
//! This module provides security analysis for tokens:
//! - Honeypot detection (simulated buy/sell)
//! - Contract risk analysis
//! - Authority checks (mint, freeze, blacklist)

pub mod contract_analyzer;
pub mod honeypot_detector;

pub use contract_analyzer::{ContractAnalyzer, ContractRiskLevel, ContractRiskResult};
pub use honeypot_detector::{HoneypotDetector, HoneypotResult, HoneypotRisk};
