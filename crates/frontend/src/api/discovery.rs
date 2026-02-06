//! 发现 API

use common::types::{Chain, NewPair};
use serde::Serialize;

use super::client::{ApiClient, ApiError};

/// 新交易对筛选参数
#[derive(Debug, Clone, Serialize, Default)]
pub struct NewPairsFilterParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_liquidity: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_liquidity: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_rug_risk: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub smart_money_only: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dex: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

/// 发现 API
pub struct DiscoveryApi;

impl DiscoveryApi {
    /// 获取新交易对
    pub async fn new_pairs(chain: Chain, limit: Option<u32>) -> Result<Vec<NewPair>, ApiError> {
        #[derive(Serialize)]
        struct Params {
            chain: String,
            #[serde(skip_serializing_if = "Option::is_none")]
            limit: Option<u32>,
        }

        let params = Params {
            chain: chain.to_string(),
            limit,
        };

        ApiClient::get_with_params("/discovery/new-pairs", &params).await
    }

    /// 获取筛选后的新交易对
    pub async fn filtered(params: NewPairsFilterParams) -> Result<Vec<NewPair>, ApiError> {
        ApiClient::get_with_params("/discovery/filtered", &params).await
    }

    /// 获取聪明钱精选
    pub async fn smart_money_picks(
        chain: Chain,
        limit: Option<u32>,
    ) -> Result<Vec<NewPair>, ApiError> {
        #[derive(Serialize)]
        struct Params {
            chain: String,
            #[serde(skip_serializing_if = "Option::is_none")]
            limit: Option<u32>,
        }

        let params = Params {
            chain: chain.to_string(),
            limit,
        };

        ApiClient::get_with_params("/discovery/smart-money-picks", &params).await
    }

    /// 获取低风险新交易对
    pub async fn safe(chain: Chain, limit: Option<u32>) -> Result<Vec<NewPair>, ApiError> {
        #[derive(Serialize)]
        struct Params {
            chain: String,
            #[serde(skip_serializing_if = "Option::is_none")]
            limit: Option<u32>,
        }

        let params = Params {
            chain: chain.to_string(),
            limit,
        };

        ApiClient::get_with_params("/discovery/safe", &params).await
    }
}
