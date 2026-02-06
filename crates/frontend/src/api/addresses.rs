//! 地址 API

use common::types::{Chain, WalletAddress};
use serde::{Deserialize, Serialize};

use super::client::{ApiClient, ApiError};

/// 地址列表查询参数
#[derive(Debug, Clone, Serialize, Default)]
pub struct AddressListParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_score: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_score: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_win_rate: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_pnl: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u32>,
}

/// 地址分布数据
#[derive(Debug, Clone, Deserialize)]
pub struct AddressDistribution {
    pub s: u32,
    pub a: u32,
    pub b: u32,
    pub c: u32,
    pub d: u32,
}

/// 地址统计数据
#[derive(Debug, Clone, Deserialize)]
pub struct AddressStats {
    pub total: u32,
    pub smart_money_count: u32,
    pub distribution: AddressDistribution,
}

/// 地址 API
pub struct AddressApi;

impl AddressApi {
    /// 获取地址列表
    pub async fn list(params: AddressListParams) -> Result<Vec<WalletAddress>, ApiError> {
        ApiClient::get_with_params("/addresses", &params).await
    }

    /// 获取 Top 地址
    pub async fn top(
        chain: Option<Chain>,
        limit: Option<u32>,
    ) -> Result<Vec<WalletAddress>, ApiError> {
        #[derive(Serialize)]
        struct Params {
            #[serde(skip_serializing_if = "Option::is_none")]
            chain: Option<String>,
            #[serde(skip_serializing_if = "Option::is_none")]
            limit: Option<u32>,
        }

        let params = Params {
            chain: chain.map(|c| c.to_string()),
            limit,
        };

        ApiClient::get_with_params("/addresses/top", &params).await
    }

    /// 获取地址统计
    pub async fn stats(chain: Option<Chain>) -> Result<AddressStats, ApiError> {
        #[derive(Serialize)]
        struct Params {
            #[serde(skip_serializing_if = "Option::is_none")]
            chain: Option<String>,
        }

        let params = Params {
            chain: chain.map(|c| c.to_string()),
        };

        ApiClient::get_with_params("/addresses/stats", &params).await
    }

    /// 获取单个地址详情
    pub async fn get(address: &str, chain: Option<Chain>) -> Result<WalletAddress, ApiError> {
        #[derive(Serialize)]
        struct Params {
            #[serde(skip_serializing_if = "Option::is_none")]
            chain: Option<String>,
        }

        let params = Params {
            chain: chain.map(|c| c.to_string()),
        };

        ApiClient::get_with_params(&format!("/addresses/{}", address), &params).await
    }

    /// 获取地址等级分布
    pub async fn distribution(chain: Option<Chain>) -> Result<AddressDistribution, ApiError> {
        #[derive(Serialize)]
        struct Params {
            #[serde(skip_serializing_if = "Option::is_none")]
            chain: Option<String>,
        }

        let params = Params {
            chain: chain.map(|c| c.to_string()),
        };

        ApiClient::get_with_params("/addresses/distribution", &params).await
    }
}
