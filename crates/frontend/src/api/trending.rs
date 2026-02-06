//! 趋势 API

use common::types::{Chain, TrendingToken};
use serde::Serialize;

use super::client::{ApiClient, ApiError};

/// 趋势 API
pub struct TrendingApi;

impl TrendingApi {
    /// 获取趋势代币
    pub async fn tokens(chain: Chain, limit: Option<u32>) -> Result<Vec<TrendingToken>, ApiError> {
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

        ApiClient::get_with_params("/trending/tokens", &params).await
    }

    /// 获取所有链的趋势代币
    pub async fn all(limit: Option<u32>) -> Result<Vec<TrendingToken>, ApiError> {
        #[derive(Serialize)]
        struct Params {
            #[serde(skip_serializing_if = "Option::is_none")]
            limit: Option<u32>,
        }

        let params = Params { limit };

        ApiClient::get_with_params("/trending/all", &params).await
    }

    /// 获取热门代币
    pub async fn hot(limit: Option<u32>) -> Result<Vec<TrendingToken>, ApiError> {
        #[derive(Serialize)]
        struct Params {
            #[serde(skip_serializing_if = "Option::is_none")]
            limit: Option<u32>,
        }

        let params = Params { limit };

        ApiClient::get_with_params("/trending/hot", &params).await
    }

    /// 获取聪明钱流入代币
    pub async fn smart_money(
        chain: Chain,
        limit: Option<u32>,
    ) -> Result<Vec<TrendingToken>, ApiError> {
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

        ApiClient::get_with_params("/trending/smart-money", &params).await
    }

    /// 获取高买压代币
    pub async fn buy_pressure(
        chain: Chain,
        limit: Option<u32>,
    ) -> Result<Vec<TrendingToken>, ApiError> {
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

        ApiClient::get_with_params("/trending/buy-pressure", &params).await
    }
}
