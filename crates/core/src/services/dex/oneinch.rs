//! 1inch DEX 服务

use super::types::{
    chain_to_chain_id, DexError, DexQuote, DexSource, RouteStep, SwapQuoteParams, SwapRoute,
};
use common::Chain;
use reqwest::Client;
use serde::Deserialize;
use std::time::{SystemTime, UNIX_EPOCH};
use tracing::debug;

/// 1inch DEX 服务
pub struct OneInchService {
    client: Client,
    api_key: Option<String>,
    base_url: String,
}

/// 1inch API 响应
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct OneInchQuoteResponse {
    from_token: OneInchToken,
    to_token: OneInchToken,
    from_amount: String,
    to_amount: String,
    protocols: Vec<Vec<Vec<OneInchProtocol>>>,
    gas: Option<u64>,
}

/// 1inch 代币信息
#[derive(Debug, Deserialize)]
struct OneInchToken {
    symbol: String,
    name: String,
    address: String,
    decimals: u8,
}

/// 1inch 协议信息
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct OneInchProtocol {
    name: String,
    part: f64,
    from_token_address: String,
    to_token_address: String,
}

/// 1inch 错误响应
#[derive(Debug, Deserialize)]
struct OneInchError {
    error: String,
    description: Option<String>,
    #[serde(rename = "statusCode")]
    status_code: Option<u16>,
}

impl OneInchService {
    pub fn new(api_key: Option<String>) -> Self {
        Self {
            client: Client::new(),
            api_key,
            base_url: "https://api.1inch.dev".to_string(),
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
                message: format!("1inch 不支持 {} 链", params.chain.display_name()),
                source: DexSource::OneInch,
            });
        }

        let chain_id = chain_to_chain_id(params.chain);
        let url = format!(
            "{}/swap/v6.0/{}/quote?src={}&dst={}&amount={}",
            self.base_url, chain_id, params.from_token, params.to_token, params.amount
        );

        debug!("1inch quote request: {}", url);

        let mut request = self.client.get(&url);

        // 添加 API Key (如果有)
        if let Some(api_key) = &self.api_key {
            request = request.header("Authorization", format!("Bearer {}", api_key));
        }

        let response = request.send().await.map_err(|e| DexError {
            code: "REQUEST_FAILED".to_string(),
            message: e.to_string(),
            source: DexSource::OneInch,
        })?;

        if !response.status().is_success() {
            let error: OneInchError = response.json().await.unwrap_or(OneInchError {
                error: "Unknown error".to_string(),
                description: None,
                status_code: None,
            });

            return Err(DexError {
                code: error
                    .status_code
                    .map(|c| c.to_string())
                    .unwrap_or_else(|| "ERROR".to_string()),
                message: error.description.unwrap_or(error.error),
                source: DexSource::OneInch,
            });
        }

        let quote_data: OneInchQuoteResponse = response.json().await.map_err(|e| DexError {
            code: "PARSE_FAILED".to_string(),
            message: e.to_string(),
            source: DexSource::OneInch,
        })?;

        // 转换为通用格式
        let from_amount: f64 = quote_data.from_amount.parse().unwrap_or(0.0);
        let to_amount: f64 = quote_data.to_amount.parse().unwrap_or(0.0);
        let price = if from_amount > 0.0 {
            to_amount / from_amount
        } else {
            0.0
        };

        // 转换路由信息
        let routes: Vec<SwapRoute> = quote_data
            .protocols
            .iter()
            .enumerate()
            .map(|(i, route_group)| {
                let steps: Vec<RouteStep> = route_group
                    .iter()
                    .flatten()
                    .map(|p| RouteStep {
                        dex_name: p.name.clone(),
                        from_token: p.from_token_address.clone(),
                        to_token: p.to_token_address.clone(),
                        pool_address: None,
                    })
                    .collect();

                let percentage: f64 = route_group.iter().flatten().map(|p| p.part).sum();

                SwapRoute {
                    name: format!("Route {}", i + 1),
                    percentage,
                    steps,
                }
            })
            .collect();

        // 估算 Gas 费用 (简化计算)
        let gas_estimate_usd = quote_data.gas.map(|g| g as f64 * 0.00001).unwrap_or(0.0);

        Ok(DexQuote {
            source: DexSource::OneInch,
            chain: params.chain,
            from_token: params.from_token.clone(),
            to_token: params.to_token.clone(),
            from_amount: quote_data.from_amount,
            to_amount: quote_data.to_amount,
            price,
            price_impact: 0.0, // 1inch quote API 不返回价格影响
            gas_estimate_usd,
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
                message: format!("1inch 不支持 {} 链", chain.display_name()),
                source: DexSource::OneInch,
            });
        }

        let chain_id = chain_to_chain_id(chain);
        let url = format!("{}/swap/v6.0/{}/tokens", self.base_url, chain_id);

        let mut request = self.client.get(&url);

        if let Some(api_key) = &self.api_key {
            request = request.header("Authorization", format!("Bearer {}", api_key));
        }

        let response = request.send().await.map_err(|e| DexError {
            code: "REQUEST_FAILED".to_string(),
            message: e.to_string(),
            source: DexSource::OneInch,
        })?;

        #[derive(Deserialize)]
        struct TokensResponse {
            tokens: std::collections::HashMap<String, serde_json::Value>,
        }

        let tokens_response: TokensResponse = response.json().await.map_err(|e| DexError {
            code: "PARSE_FAILED".to_string(),
            message: e.to_string(),
            source: DexSource::OneInch,
        })?;

        Ok(tokens_response.tokens.keys().cloned().collect())
    }

    /// 获取交换数据 (用于执行交易)
    pub async fn get_swap_data(&self, params: &SwapQuoteParams) -> Result<SwapCallData, DexError> {
        if !self.supports_chain(params.chain) {
            return Err(DexError {
                code: "UNSUPPORTED_CHAIN".to_string(),
                message: format!("1inch 不支持 {} 链", params.chain.display_name()),
                source: DexSource::OneInch,
            });
        }

        let user_address = params.user_address.as_ref().ok_or_else(|| DexError {
            code: "MISSING_ADDRESS".to_string(),
            message: "执行交换需要用户地址".to_string(),
            source: DexSource::OneInch,
        })?;

        let chain_id = chain_to_chain_id(params.chain);
        let url = format!(
            "{}/swap/v6.0/{}/swap?src={}&dst={}&amount={}&from={}&slippage={}",
            self.base_url,
            chain_id,
            params.from_token,
            params.to_token,
            params.amount,
            user_address,
            params.slippage
        );

        let mut request = self.client.get(&url);

        if let Some(api_key) = &self.api_key {
            request = request.header("Authorization", format!("Bearer {}", api_key));
        }

        let response = request.send().await.map_err(|e| DexError {
            code: "REQUEST_FAILED".to_string(),
            message: e.to_string(),
            source: DexSource::OneInch,
        })?;

        if !response.status().is_success() {
            let error: OneInchError = response.json().await.unwrap_or(OneInchError {
                error: "Unknown error".to_string(),
                description: None,
                status_code: None,
            });

            return Err(DexError {
                code: error
                    .status_code
                    .map(|c| c.to_string())
                    .unwrap_or_else(|| "ERROR".to_string()),
                message: error.description.unwrap_or(error.error),
                source: DexSource::OneInch,
            });
        }

        let swap_data: SwapCallData = response.json().await.map_err(|e| DexError {
            code: "PARSE_FAILED".to_string(),
            message: e.to_string(),
            source: DexSource::OneInch,
        })?;

        Ok(swap_data)
    }
}

/// 交换调用数据
#[derive(Debug, Clone, Deserialize)]
pub struct SwapCallData {
    /// 目标合约地址
    pub to: String,
    /// 调用数据
    pub data: String,
    /// 发送的 ETH 数量
    pub value: String,
    /// Gas 限制
    pub gas: Option<u64>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_supports_chain() {
        let service = OneInchService::new(None);

        assert!(service.supports_chain(Chain::Ethereum));
        assert!(service.supports_chain(Chain::Bsc));
        assert!(service.supports_chain(Chain::Base));
        assert!(!service.supports_chain(Chain::Solana));
        assert!(!service.supports_chain(Chain::Tron));
    }
}
