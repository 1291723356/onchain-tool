//! DexScreener API 服务封装
//! 作为 GMGN 的备用数据源

use anyhow::Result;
use common::{Chain, Token, TrendingToken};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use tracing::{debug, info, warn};

/// DexScreener API 客户端
pub struct DexScreenerService {
    client: Client,
    base_url: String,
}

impl DexScreenerService {
    pub fn new() -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .expect("Failed to create HTTP client");

        Self {
            client,
            base_url: "https://api.dexscreener.com".to_string(),
        }
    }

    /// 获取链的 API 路径标识
    fn chain_id(chain: &Chain) -> &'static str {
        match chain {
            Chain::Solana => "solana",
            Chain::Ethereum => "ethereum",
            Chain::Bsc => "bsc",
            Chain::Base => "base",
            Chain::Tron => "tron",
        }
    }

    /// 获取代币信息
    pub async fn get_token_info(&self, address: &str, chain: Chain) -> Result<Option<DexToken>> {
        let chain_id = Self::chain_id(&chain);
        let url = format!("{}/latest/dex/tokens/{}", self.base_url, address);

        debug!("Fetching token info from DexScreener: {}", url);

        let response = self.client.get(&url).send().await?;

        if !response.status().is_success() {
            let status = response.status();
            warn!("DexScreener API error: {}", status);
            return Ok(None);
        }

        let data: DexTokenResponse = response.json().await?;

        // 找到匹配链的交易对
        let pair = data.pairs.into_iter().find(|p| p.chain_id == chain_id);

        Ok(pair.map(|p| p.into_dex_token(chain)))
    }

    /// 搜索代币
    pub async fn search_tokens(&self, query: &str) -> Result<Vec<DexToken>> {
        let encoded_query: String = query
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.' || c == '~' {
                    c.to_string()
                } else {
                    format!("%{:02X}", c as u8)
                }
            })
            .collect();

        let url = format!("{}/latest/dex/search?q={}", self.base_url, encoded_query);

        debug!("Searching tokens on DexScreener: {}", url);

        let response = self.client.get(&url).send().await?;

        if !response.status().is_success() {
            let status = response.status();
            warn!("DexScreener search API error: {}", status);
            return Ok(Vec::new());
        }

        let data: DexSearchResponse = response.json().await?;

        Ok(data
            .pairs
            .into_iter()
            .filter_map(|p| Chain::from_str(&p.chain_id).map(|chain| p.into_dex_token(chain)))
            .collect())
    }

    /// 获取交易对信息
    pub async fn get_pair_info(&self, pair_address: &str, chain: Chain) -> Result<Option<DexPair>> {
        let chain_id = Self::chain_id(&chain);
        let url = format!(
            "{}/latest/dex/pairs/{}/{}",
            self.base_url, chain_id, pair_address
        );

        debug!("Fetching pair info from DexScreener: {}", url);

        let response = self.client.get(&url).send().await?;

        if !response.status().is_success() {
            let status = response.status();
            warn!("DexScreener pair API error: {}", status);
            return Ok(None);
        }

        let data: DexPairResponse = response.json().await?;
        Ok(data.pair)
    }

    /// 获取热门代币 (通过 boosted tokens API)
    pub async fn get_trending_tokens(
        &self,
        chain: Chain,
        limit: u32,
    ) -> Result<Vec<TrendingToken>> {
        let chain_id = Self::chain_id(&chain);

        // 使用 DexScreener 的 boosted tokens API
        let url = "https://api.dexscreener.com/token-boosts/top/v1";

        debug!("Fetching trending tokens from DexScreener: {}", url);

        let response = self.client.get(url).send().await?;

        if !response.status().is_success() {
            warn!("DexScreener boosted API returned {}", response.status());
            return Ok(Vec::new());
        }

        let data: Vec<DexBoostedToken> = response.json().await?;

        // 过滤指定链的代币
        let filtered: Vec<_> = data
            .into_iter()
            .filter(|t| t.chain_id == chain_id)
            .take(limit as usize)
            .collect();

        // 获取每个代币的详细信息
        let mut trending = Vec::new();
        for (i, boosted) in filtered.into_iter().enumerate() {
            // 调用 token info API 获取详细信息
            let token_info = self
                .get_token_info(&boosted.token_address, chain)
                .await
                .ok()
                .flatten();

            let token = if let Some(info) = token_info {
                let mut t = Token::new(info.address, chain, info.symbol, info.name);
                t.price_usd = info.price_usd;
                t.volume_24h = info.volume_24h;
                t.market_cap = info.market_cap;
                t.price_change_24h = info.price_change_24h;
                t
            } else {
                let mut t = Token::new(
                    boosted.token_address.clone(),
                    chain,
                    "".to_string(),
                    "".to_string(),
                );
                t.price_usd = 0.0;
                t.volume_24h = 0.0;
                t.market_cap = 0.0;
                t
            };

            trending.push(TrendingToken {
                token,
                rank: (i + 1) as u32,
                rank_change: 0,
                trending_score: boosted.total_amount as f64,
                buy_pressure: 0.5,
                smart_money_flow: 0.0,
                unique_buyers_24h: 0,
                unique_sellers_24h: 0,
                large_txs_24h: 0,
            });
        }

        info!(
            "Fetched {} trending tokens from DexScreener for {}",
            trending.len(),
            chain
        );
        Ok(trending)
    }

    /// 获取新创建的交易对
    pub async fn get_new_pairs(&self, chain: Chain, limit: u32) -> Result<Vec<DexPair>> {
        let chain_id = Self::chain_id(&chain);
        let url = format!("{}/latest/dex/pairs/{}", self.base_url, chain_id);

        debug!("Fetching new pairs from DexScreener: {}", url);

        let response = self.client.get(&url).send().await?;

        if !response.status().is_success() {
            return Ok(Vec::new());
        }

        let data: DexPairsResponse = response.json().await?;

        // 按创建时间排序 (最新优先)
        let mut pairs = data.pairs;
        pairs.sort_by(|a, b| b.pair_created_at.cmp(&a.pair_created_at));

        Ok(pairs.into_iter().take(limit as usize).collect())
    }
}

impl Default for DexScreenerService {
    fn default() -> Self {
        Self::new()
    }
}

// ==================== API 响应类型 ====================

#[derive(Debug, Deserialize)]
struct DexTokenResponse {
    #[serde(default)]
    pairs: Vec<DexPairData>,
}

#[derive(Debug, Deserialize)]
struct DexSearchResponse {
    #[serde(default)]
    pairs: Vec<DexPairData>,
}

#[derive(Debug, Deserialize)]
struct DexPairResponse {
    pair: Option<DexPair>,
}

#[derive(Debug, Deserialize)]
struct DexPairsResponse {
    #[serde(default)]
    pairs: Vec<DexPair>,
}

/// DexScreener Boosted Token
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct DexBoostedToken {
    chain_id: String,
    token_address: String,
    #[serde(default)]
    icon: Option<String>,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    total_amount: u64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct DexPairData {
    #[serde(default)]
    chain_id: String,
    #[serde(default)]
    dex_id: String,
    #[serde(default)]
    pair_address: String,
    #[serde(default)]
    base_token: DexTokenData,
    #[serde(default)]
    quote_token: DexTokenData,
    #[serde(default)]
    price_usd: Option<String>,
    #[serde(default)]
    price_change: Option<DexPriceChange>,
    #[serde(default)]
    volume: Option<DexVolume>,
    #[serde(default)]
    liquidity: Option<DexLiquidity>,
    #[serde(default)]
    fdv: Option<f64>,
    #[serde(default)]
    market_cap: Option<f64>,
    #[serde(default)]
    pair_created_at: Option<i64>,
    #[serde(default)]
    txns: Option<DexTxns>,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct DexTokenData {
    #[serde(default)]
    address: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    symbol: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct DexLiquidity {
    #[serde(default)]
    usd: f64,
    #[serde(default)]
    base: f64,
    #[serde(default)]
    quote: f64,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct DexVolume {
    #[serde(default)]
    h24: f64,
    #[serde(default)]
    h6: f64,
    #[serde(default)]
    h1: f64,
    #[serde(default)]
    m5: f64,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct DexPriceChange {
    #[serde(default)]
    h24: f64,
    #[serde(default)]
    h6: f64,
    #[serde(default)]
    h1: f64,
    #[serde(default)]
    m5: f64,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct DexTxns {
    #[serde(default)]
    h24: DexTxnCount,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct DexTxnCount {
    #[serde(default)]
    buys: u64,
    #[serde(default)]
    sells: u64,
}

impl DexPairData {
    fn into_dex_token(self, chain: Chain) -> DexToken {
        let price = self
            .price_usd
            .and_then(|p| p.parse::<f64>().ok())
            .unwrap_or(0.0);

        let liquidity = self.liquidity.map(|l| l.usd).unwrap_or(0.0);
        let market_cap = self.market_cap.or(self.fdv).unwrap_or(0.0);
        let volume_24h = self.volume.as_ref().map(|v| v.h24).unwrap_or(0.0);
        let price_change_24h = self.price_change.as_ref().map(|p| p.h24).unwrap_or(0.0);

        DexToken {
            address: self.base_token.address,
            symbol: self.base_token.symbol,
            name: self.base_token.name,
            chain,
            price_usd: price,
            price_change_24h,
            volume_24h,
            liquidity_usd: liquidity,
            market_cap,
            pair_address: self.pair_address,
            dex: self.dex_id,
            buys_24h: self.txns.as_ref().map(|t| t.h24.buys).unwrap_or(0),
            sells_24h: self.txns.as_ref().map(|t| t.h24.sells).unwrap_or(0),
            created_at: self.pair_created_at,
        }
    }

    fn into_trending_token(self, chain: Chain, rank: u32) -> TrendingToken {
        let dex_token = self.into_dex_token(chain);

        let mut token = Token::new(dex_token.address, chain, dex_token.symbol, dex_token.name);
        // 填充价格和市值数据
        token.price_usd = dex_token.price_usd;
        token.market_cap = dex_token.market_cap;
        token.volume_24h = dex_token.volume_24h;
        token.price_change_24h = dex_token.price_change_24h;

        let total_txns = dex_token.buys_24h + dex_token.sells_24h;
        let buy_pressure = if total_txns > 0 {
            dex_token.buys_24h as f64 / total_txns as f64
        } else {
            0.5
        };

        TrendingToken {
            token,
            trending_score: 0.0, // 需要通过算法计算
            smart_money_flow: 0.0,
            buy_pressure,
            unique_buyers_24h: dex_token.buys_24h,
            unique_sellers_24h: dex_token.sells_24h,
            large_txs_24h: 0,
            rank,
            rank_change: 0,
        }
    }
}

/// DexScreener 交易对信息
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DexPair {
    #[serde(default)]
    pub chain_id: String,
    #[serde(default)]
    pub dex_id: String,
    #[serde(default)]
    pub pair_address: String,
    #[serde(default)]
    pub base_token: DexPairToken,
    #[serde(default)]
    pub quote_token: DexPairToken,
    #[serde(default)]
    pub price_usd: Option<String>,
    #[serde(default)]
    pub price_native: Option<String>,
    #[serde(default)]
    pub liquidity: Option<DexPairLiquidity>,
    #[serde(default)]
    pub fdv: Option<f64>,
    #[serde(default)]
    pub pair_created_at: Option<i64>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct DexPairToken {
    #[serde(default)]
    pub address: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub symbol: String,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct DexPairLiquidity {
    #[serde(default)]
    pub usd: f64,
}

/// DexScreener 代币信息
#[derive(Debug, Clone, Serialize)]
pub struct DexToken {
    pub address: String,
    pub symbol: String,
    pub name: String,
    pub chain: Chain,
    pub price_usd: f64,
    pub price_change_24h: f64,
    pub volume_24h: f64,
    pub liquidity_usd: f64,
    pub market_cap: f64,
    pub pair_address: String,
    pub dex: String,
    pub buys_24h: u64,
    pub sells_24h: u64,
    pub created_at: Option<i64>,
}

impl DexToken {
    /// 转换为通用 Token 类型
    pub fn into_token(self) -> Token {
        let mut token = Token::new(self.address, self.chain, self.symbol, self.name);
        token.price_usd = self.price_usd;
        token.price_change_24h = self.price_change_24h;
        token.volume_24h = self.volume_24h;
        token.market_cap = self.market_cap;
        token
    }
}

// ==================== 单元测试 ====================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_chain_id() {
        assert_eq!(DexScreenerService::chain_id(&Chain::Solana), "solana");
        assert_eq!(DexScreenerService::chain_id(&Chain::Ethereum), "ethereum");
        assert_eq!(DexScreenerService::chain_id(&Chain::Bsc), "bsc");
        assert_eq!(DexScreenerService::chain_id(&Chain::Base), "base");
        assert_eq!(DexScreenerService::chain_id(&Chain::Tron), "tron");
    }

    #[test]
    fn test_dex_pair_data_conversion() {
        let pair_data = DexPairData {
            chain_id: "solana".to_string(),
            dex_id: "raydium".to_string(),
            pair_address: "pair123".to_string(),
            base_token: DexTokenData {
                address: "token123".to_string(),
                name: "Test Token".to_string(),
                symbol: "TEST".to_string(),
            },
            quote_token: DexTokenData::default(),
            price_usd: Some("1.5".to_string()),
            price_change: Some(DexPriceChange {
                h24: 10.5,
                h6: 5.0,
                h1: 2.0,
                m5: 0.5,
            }),
            volume: Some(DexVolume {
                h24: 50000.0,
                h6: 20000.0,
                h1: 5000.0,
                m5: 1000.0,
            }),
            liquidity: Some(DexLiquidity {
                usd: 100000.0,
                base: 0.0,
                quote: 0.0,
            }),
            fdv: Some(1000000.0),
            market_cap: None,
            pair_created_at: Some(1700000000),
            txns: Some(DexTxns {
                h24: DexTxnCount {
                    buys: 100,
                    sells: 50,
                },
            }),
        };

        let dex_token = pair_data.into_dex_token(Chain::Solana);

        assert_eq!(dex_token.symbol, "TEST");
        assert_eq!(dex_token.price_usd, 1.5);
        assert_eq!(dex_token.volume_24h, 50000.0);
        assert_eq!(dex_token.liquidity_usd, 100000.0);
        assert_eq!(dex_token.buys_24h, 100);
        assert_eq!(dex_token.sells_24h, 50);
    }
}
