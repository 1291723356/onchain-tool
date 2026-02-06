//! OKX DEX 服务

use super::types::{
    chain_to_api_name, chain_to_chain_id, DexError, DexQuote, DexSource, RouteStep,
    SwapQuoteParams, SwapRoute,
};
use common::Chain;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};
use tracing::{debug, error};

/// OKX DEX 服务
pub struct OkxDexService {
    client: Client,
    api_key: Option<String>,
    secret_key: Option<String>,
    passphrase: Option<String>,
    base_url: String,
}

/// OKX API 响应
#[derive(Debug, Deserialize)]
struct OkxResponse<T> {
    code: String,
    msg: String,
    data: Option<T>,
}

/// OKX 报价数据
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct OkxQuoteData {
    from_token_amount: String,
    to_token_amount: String,
    router_result: OkxRouterResult,
    price_impact: Option<String>,
    estimate_gas_fee: Option<String>,
}

/// OKX 路由结果
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct OkxRouterResult {
    from_token: OkxTokenInfo,
    to_token: OkxTokenInfo,
    routes: Vec<OkxRoute>,
}

/// OKX 代币信息
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct OkxTokenInfo {
    token_contract_address: String,
    token_symbol: String,
    decimal: String,
}

/// OKX 路由
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct OkxRoute {
    percentage: String,
    sub_routes: Vec<OkxSubRoute>,
}

/// OKX 子路由
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct OkxSubRoute {
    dex_name: String,
    from_token: OkxTokenInfo,
    to_token: OkxTokenInfo,
}

impl OkxDexService {
    pub fn new(
        api_key: Option<String>,
        secret_key: Option<String>,
        passphrase: Option<String>,
    ) -> Self {
        Self {
            client: Client::new(),
            api_key,
            secret_key,
            passphrase,
            base_url: "https://www.okx.com".to_string(),
        }
    }

    /// 检查是否支持该链
    pub fn supports_chain(&self, chain: Chain) -> bool {
        matches!(chain, Chain::Ethereum | Chain::Bsc | Chain::Base)
    }

    /// 获取报价
    pub async fn get_quote(&self, params: &SwapQuoteParams) -> Result<DexQuote, DexError> {
        if !self.supports_chain(params.chain) {
            return Err(DexError {
                code: "UNSUPPORTED_CHAIN".to_string(),
                message: format!("OKX DEX 不支持 {} 链", params.chain.display_name()),
                source: DexSource::OkxDex,
            });
        }

        let chain_id = chain_to_chain_id(params.chain);
        let url = format!(
            "{}/api/v5/dex/aggregator/quote?chainId={}&fromTokenAddress={}&toTokenAddress={}&amount={}&slippage={}",
            self.base_url,
            chain_id,
            params.from_token,
            params.to_token,
            params.amount,
            params.slippage
        );

        debug!("OKX DEX quote request: {}", url);

        let mut request = self.client.get(&url);

        // 添加 API 认证头 (如果有)
        if let (Some(api_key), Some(secret_key), Some(passphrase)) =
            (&self.api_key, &self.secret_key, &self.passphrase)
        {
            let timestamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs()
                .to_string();

            request = request
                .header("OK-ACCESS-KEY", api_key)
                .header("OK-ACCESS-TIMESTAMP", &timestamp)
                .header("OK-ACCESS-PASSPHRASE", passphrase);

            // 注意：实际生产环境需要计算签名
            // let sign = self.sign(&timestamp, "GET", &url, "", secret_key);
            // request = request.header("OK-ACCESS-SIGN", sign);
        }

        let response = request.send().await.map_err(|e| DexError {
            code: "REQUEST_FAILED".to_string(),
            message: e.to_string(),
            source: DexSource::OkxDex,
        })?;

        let okx_response: OkxResponse<Vec<OkxQuoteData>> =
            response.json().await.map_err(|e| DexError {
                code: "PARSE_FAILED".to_string(),
                message: e.to_string(),
                source: DexSource::OkxDex,
            })?;

        if okx_response.code != "0" {
            return Err(DexError {
                code: okx_response.code,
                message: okx_response.msg,
                source: DexSource::OkxDex,
            });
        }

        let quote_data = okx_response
            .data
            .and_then(|d| d.into_iter().next())
            .ok_or_else(|| DexError {
                code: "NO_QUOTE".to_string(),
                message: "未获取到报价".to_string(),
                source: DexSource::OkxDex,
            })?;

        // 转换为通用格式
        let from_amount: f64 = quote_data.from_token_amount.parse().unwrap_or(0.0);
        let to_amount: f64 = quote_data.to_token_amount.parse().unwrap_or(0.0);
        let price = if from_amount > 0.0 {
            to_amount / from_amount
        } else {
            0.0
        };

        let routes: Vec<SwapRoute> = quote_data
            .router_result
            .routes
            .iter()
            .map(|r| SwapRoute {
                name: "OKX Route".to_string(),
                percentage: r.percentage.parse().unwrap_or(100.0),
                steps: r
                    .sub_routes
                    .iter()
                    .map(|sr| RouteStep {
                        dex_name: sr.dex_name.clone(),
                        from_token: sr.from_token.token_contract_address.clone(),
                        to_token: sr.to_token.token_contract_address.clone(),
                        pool_address: None,
                    })
                    .collect(),
            })
            .collect();

        Ok(DexQuote {
            source: DexSource::OkxDex,
            chain: params.chain,
            from_token: params.from_token.clone(),
            to_token: params.to_token.clone(),
            from_amount: quote_data.from_token_amount,
            to_amount: quote_data.to_token_amount,
            price,
            price_impact: quote_data
                .price_impact
                .and_then(|p| p.parse().ok())
                .unwrap_or(0.0),
            gas_estimate_usd: quote_data
                .estimate_gas_fee
                .and_then(|g| g.parse().ok())
                .unwrap_or(0.0),
            routes,
            valid_for_seconds: 30,
            quoted_at: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs() as i64,
        })
    }

    /// 获取支持的代币列表
    pub async fn get_supported_tokens(&self, chain: Chain) -> Result<Vec<String>, DexError> {
        if !self.supports_chain(chain) {
            return Err(DexError {
                code: "UNSUPPORTED_CHAIN".to_string(),
                message: format!("OKX DEX 不支持 {} 链", chain.display_name()),
                source: DexSource::OkxDex,
            });
        }

        let chain_id = chain_to_chain_id(chain);
        let url = format!(
            "{}/api/v5/dex/aggregator/all-tokens?chainId={}",
            self.base_url, chain_id
        );

        let response = self.client.get(&url).send().await.map_err(|e| DexError {
            code: "REQUEST_FAILED".to_string(),
            message: e.to_string(),
            source: DexSource::OkxDex,
        })?;

        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct TokenData {
            token_contract_address: String,
        }

        let okx_response: OkxResponse<Vec<TokenData>> =
            response.json().await.map_err(|e| DexError {
                code: "PARSE_FAILED".to_string(),
                message: e.to_string(),
                source: DexSource::OkxDex,
            })?;

        Ok(okx_response
            .data
            .unwrap_or_default()
            .into_iter()
            .map(|t| t.token_contract_address)
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_supports_chain() {
        let service = OkxDexService::new(None, None, None);

        assert!(service.supports_chain(Chain::Ethereum));
        assert!(service.supports_chain(Chain::Bsc));
        assert!(service.supports_chain(Chain::Base));
        assert!(!service.supports_chain(Chain::Solana));
        assert!(!service.supports_chain(Chain::Tron));
    }

    #[test]
    fn test_chain_id_mapping() {
        assert_eq!(chain_to_chain_id(Chain::Ethereum), 1);
        assert_eq!(chain_to_chain_id(Chain::Bsc), 56);
        assert_eq!(chain_to_chain_id(Chain::Base), 8453);
    }
}
