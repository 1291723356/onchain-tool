//! Python GMGN 客户端桥接
//! 通过子进程调用 Python 脚本获取 GMGN 数据

use anyhow::{anyhow, Result};
use common::{Chain, NewPair, Token, TrendingToken, WalletAddress};
use serde::{Deserialize, Deserializer};
use std::process::Command;
use tracing::{debug, error, info, warn};

/// 反序列化字符串或数字为 f64
fn deserialize_string_or_f64<'de, D>(deserializer: D) -> std::result::Result<f64, D::Error>
where
    D: Deserializer<'de>,
{
    use serde::de::{self, Visitor};

    struct StringOrF64Visitor;

    impl<'de> Visitor<'de> for StringOrF64Visitor {
        type Value = f64;

        fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
            formatter.write_str("a string or number")
        }

        fn visit_f64<E>(self, v: f64) -> std::result::Result<f64, E>
        where
            E: de::Error,
        {
            Ok(v)
        }

        fn visit_i64<E>(self, v: i64) -> std::result::Result<f64, E>
        where
            E: de::Error,
        {
            Ok(v as f64)
        }

        fn visit_u64<E>(self, v: u64) -> std::result::Result<f64, E>
        where
            E: de::Error,
        {
            Ok(v as f64)
        }

        fn visit_str<E>(self, v: &str) -> std::result::Result<f64, E>
        where
            E: de::Error,
        {
            v.parse::<f64>().map_err(de::Error::custom)
        }
    }

    deserializer.deserialize_any(StringOrF64Visitor)
}

/// 反序列化字符串或数字为 f64，默认值为 0.0
fn deserialize_string_or_f64_default<'de, D>(deserializer: D) -> std::result::Result<f64, D::Error>
where
    D: Deserializer<'de>,
{
    use serde::de::{self, Visitor};

    struct StringOrF64Visitor;

    impl<'de> Visitor<'de> for StringOrF64Visitor {
        type Value = f64;

        fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
            formatter.write_str("a string, number, or null")
        }

        fn visit_f64<E>(self, v: f64) -> std::result::Result<f64, E>
        where
            E: de::Error,
        {
            Ok(v)
        }

        fn visit_i64<E>(self, v: i64) -> std::result::Result<f64, E>
        where
            E: de::Error,
        {
            Ok(v as f64)
        }

        fn visit_u64<E>(self, v: u64) -> std::result::Result<f64, E>
        where
            E: de::Error,
        {
            Ok(v as f64)
        }

        fn visit_str<E>(self, v: &str) -> std::result::Result<f64, E>
        where
            E: de::Error,
        {
            v.parse::<f64>().unwrap_or(0.0).pipe(Ok)
        }

        fn visit_none<E>(self) -> std::result::Result<f64, E>
        where
            E: de::Error,
        {
            Ok(0.0)
        }

        fn visit_unit<E>(self) -> std::result::Result<f64, E>
        where
            E: de::Error,
        {
            Ok(0.0)
        }
    }

    deserializer.deserialize_any(StringOrF64Visitor).or(Ok(0.0))
}

/// 反序列化字符串或数字为 u64，默认值为 0
fn deserialize_string_or_u64_default<'de, D>(deserializer: D) -> std::result::Result<u64, D::Error>
where
    D: Deserializer<'de>,
{
    use serde::de::{self, Visitor};

    struct StringOrU64Visitor;

    impl<'de> Visitor<'de> for StringOrU64Visitor {
        type Value = u64;

        fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
            formatter.write_str("a string, number, or null")
        }

        fn visit_f64<E>(self, v: f64) -> std::result::Result<u64, E>
        where
            E: de::Error,
        {
            Ok(v as u64)
        }

        fn visit_i64<E>(self, v: i64) -> std::result::Result<u64, E>
        where
            E: de::Error,
        {
            Ok(v as u64)
        }

        fn visit_u64<E>(self, v: u64) -> std::result::Result<u64, E>
        where
            E: de::Error,
        {
            Ok(v)
        }

        fn visit_str<E>(self, v: &str) -> std::result::Result<u64, E>
        where
            E: de::Error,
        {
            v.parse::<u64>().unwrap_or(0).pipe(Ok)
        }

        fn visit_none<E>(self) -> std::result::Result<u64, E>
        where
            E: de::Error,
        {
            Ok(0)
        }

        fn visit_unit<E>(self) -> std::result::Result<u64, E>
        where
            E: de::Error,
        {
            Ok(0)
        }
    }

    deserializer.deserialize_any(StringOrU64Visitor).or(Ok(0))
}

trait Pipe: Sized {
    fn pipe<F, R>(self, f: F) -> R
    where
        F: FnOnce(Self) -> R,
    {
        f(self)
    }
}

impl<T> Pipe for T {}

/// Python GMGN 客户端
pub struct PythonGmgnClient {
    script_path: String,
    python_path: String,
}

impl PythonGmgnClient {
    pub fn new() -> Self {
        // 尝试找到 Python 路径 (Windows 使用 py, Linux/Mac 使用 python3)
        let python_path = std::env::var("PYTHON_PATH").unwrap_or_else(|_| {
            if cfg!(windows) {
                "py".to_string()
            } else {
                "python3".to_string()
            }
        });

        // 脚本路径
        let script_path = std::env::var("GMGN_SCRIPT_PATH")
            .unwrap_or_else(|_| "scripts/gmgn_client.py".to_string());

        Self {
            script_path,
            python_path,
        }
    }

    /// 执行 Python 脚本
    fn execute(&self, args: &[&str]) -> Result<String> {
        debug!(
            "Executing Python GMGN client: {} {:?}",
            self.script_path, args
        );

        let output = Command::new(&self.python_path)
            .arg(&self.script_path)
            .args(args)
            .output()?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            error!("Python script failed: {}", stderr);
            return Err(anyhow!("Python script failed: {}", stderr));
        }

        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        Ok(stdout)
    }

    /// 获取链的 API 标识
    fn chain_str(chain: Chain) -> &'static str {
        match chain {
            Chain::Solana => "sol",
            Chain::Ethereum => "eth",
            Chain::Bsc => "bsc",
            Chain::Base => "base",
            Chain::Tron => "tron",
        }
    }

    /// 获取趋势代币
    pub async fn get_trending_tokens(
        &self,
        chain: Chain,
        timeframe: &str,
        limit: u32,
    ) -> Result<Vec<TrendingToken>> {
        let chain_str = Self::chain_str(chain).to_string();
        let limit_str = limit.to_string();
        let timeframe = timeframe.to_string();

        let output = tokio::task::spawn_blocking({
            let client = Self::new();
            move || client.execute(&["trending_tokens", &chain_str, &timeframe, &limit_str])
        })
        .await??;

        let response: PythonResponse<Vec<GmgnTrendingItem>> = serde_json::from_str(&output)?;

        if !response.success {
            return Err(anyhow!(
                "GMGN API error: {}",
                response.error.unwrap_or_default()
            ));
        }

        let tokens: Vec<TrendingToken> = response
            .data
            .unwrap_or_default()
            .into_iter()
            .enumerate()
            .map(|(i, item)| item.into_trending_token(chain, (i + 1) as u32))
            .collect();

        info!(
            "Fetched {} trending tokens from GMGN for {}",
            tokens.len(),
            chain
        );
        Ok(tokens)
    }

    /// 获取新交易对
    pub async fn get_new_pairs(&self, chain: Chain, limit: u32) -> Result<Vec<NewPair>> {
        let chain_str = Self::chain_str(chain).to_string();
        let limit_str = limit.to_string();

        let output = tokio::task::spawn_blocking({
            let client = Self::new();
            move || client.execute(&["new_pairs", &chain_str, &limit_str])
        })
        .await??;

        let response: PythonResponse<Vec<GmgnNewPair>> = serde_json::from_str(&output)?;

        if !response.success {
            return Err(anyhow!(
                "GMGN API error: {}",
                response.error.unwrap_or_default()
            ));
        }

        let pairs: Vec<NewPair> = response
            .data
            .unwrap_or_default()
            .into_iter()
            .map(|item| item.into_new_pair(chain))
            .collect();

        info!("Fetched {} new pairs from GMGN for {}", pairs.len(), chain);
        Ok(pairs)
    }

    /// 获取代币信息
    pub async fn get_token_info(&self, chain: Chain, address: &str) -> Result<Option<Token>> {
        let chain_str = Self::chain_str(chain).to_string();
        let address = address.to_string();

        let output = tokio::task::spawn_blocking({
            let client = Self::new();
            move || client.execute(&["token_info", &chain_str, &address])
        })
        .await??;

        let response: PythonResponse<GmgnTokenInfo> = serde_json::from_str(&output)?;

        if !response.success {
            warn!(
                "GMGN token info error: {}",
                response.error.unwrap_or_default()
            );
            return Ok(None);
        }

        Ok(response.data.map(|info| info.into_token(chain)))
    }

    /// 获取趋势钱包
    pub async fn get_trending_wallets(
        &self,
        chain: Chain,
        timeframe: &str,
        tag: &str,
    ) -> Result<Vec<WalletAddress>> {
        let chain_str = Self::chain_str(chain).to_string();
        let timeframe = timeframe.to_string();
        let tag = tag.to_string();

        let output = tokio::task::spawn_blocking({
            let client = Self::new();
            move || client.execute(&["trending_wallets", &chain_str, &timeframe, &tag])
        })
        .await??;

        let response: PythonResponse<Vec<GmgnWallet>> = serde_json::from_str(&output)?;

        if !response.success {
            return Err(anyhow!(
                "GMGN API error: {}",
                response.error.unwrap_or_default()
            ));
        }

        let wallets: Vec<WalletAddress> = response
            .data
            .unwrap_or_default()
            .into_iter()
            .map(|item| item.into_wallet_address(chain))
            .collect();

        info!(
            "Fetched {} trending wallets from GMGN for {}",
            wallets.len(),
            chain
        );
        Ok(wallets)
    }
}

impl Default for PythonGmgnClient {
    fn default() -> Self {
        Self::new()
    }
}

// ==================== Python 响应类型 ====================

#[derive(Debug, Deserialize)]
struct PythonResponse<T> {
    success: bool,
    #[serde(default)]
    data: Option<T>,
    #[serde(default)]
    error: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GmgnTrendingItem {
    #[serde(default)]
    address: String,
    #[serde(default)]
    symbol: String,
    #[serde(default)]
    name: String,
    #[serde(default, deserialize_with = "deserialize_string_or_f64_default")]
    price: f64,
    #[serde(default, deserialize_with = "deserialize_string_or_f64_default")]
    price_change_percent: f64,
    #[serde(default, deserialize_with = "deserialize_string_or_f64_default")]
    volume: f64,
    #[serde(default, deserialize_with = "deserialize_string_or_f64_default")]
    liquidity: f64,
    #[serde(default, deserialize_with = "deserialize_string_or_f64_default")]
    market_cap: f64,
    #[serde(default, deserialize_with = "deserialize_string_or_u64_default")]
    holder_count: u64,
    #[serde(default, deserialize_with = "deserialize_string_or_u64_default")]
    swaps: u64,
    #[serde(default, deserialize_with = "deserialize_string_or_u64_default")]
    buys: u64,
    #[serde(default, deserialize_with = "deserialize_string_or_u64_default")]
    sells: u64,
    #[serde(default, deserialize_with = "deserialize_string_or_u64_default")]
    smart_buy_24h: u64,
    #[serde(default, deserialize_with = "deserialize_string_or_u64_default")]
    smart_sell_24h: u64,
}

impl GmgnTrendingItem {
    fn into_trending_token(self, chain: Chain, rank: u32) -> TrendingToken {
        let buy_pressure = if self.buys + self.sells > 0 {
            self.buys as f64 / (self.buys + self.sells) as f64
        } else {
            0.5
        };

        let smart_money_flow = self.smart_buy_24h as f64 - self.smart_sell_24h as f64;

        let mut token = Token::new(self.address, chain, self.symbol, self.name);
        token.price_usd = self.price;
        token.price_change_24h = self.price_change_percent;
        token.volume_24h = self.volume;
        token.market_cap = self.market_cap;
        token.holders = self.holder_count;

        TrendingToken {
            token,
            rank,
            rank_change: 0,
            trending_score: self.swaps as f64,
            buy_pressure,
            smart_money_flow,
            unique_buyers_24h: self.buys,
            unique_sellers_24h: self.sells,
            large_txs_24h: 0,
        }
    }
}

#[derive(Debug, Deserialize)]
struct GmgnNewPair {
    #[serde(default)]
    address: String,
    #[serde(default)]
    symbol: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    pair_address: String,
    #[serde(default)]
    dex: String,
    #[serde(default, deserialize_with = "deserialize_string_or_f64_default")]
    initial_liquidity: f64,
    #[serde(default, deserialize_with = "deserialize_string_or_f64_default")]
    liquidity: f64,
    #[serde(default)]
    open_timestamp: i64,
}

impl GmgnNewPair {
    fn into_new_pair(self, chain: Chain) -> NewPair {
        use chrono::{TimeZone, Utc};

        let token = Token::new(self.address, chain, self.symbol, self.name);
        let created_at = Utc
            .timestamp_opt(self.open_timestamp, 0)
            .single()
            .unwrap_or_else(Utc::now);

        NewPair {
            token,
            pair_address: self.pair_address,
            dex: self.dex,
            initial_liquidity: self.initial_liquidity,
            current_liquidity: self.liquidity,
            created_at,
            smart_money_bought: false,
            early_buyers: 0,
            rug_risk: 0.0,
        }
    }
}

#[derive(Debug, Default, Deserialize)]
struct GmgnTokenInfo {
    #[serde(default)]
    address: String,
    #[serde(default)]
    symbol: String,
    #[serde(default)]
    name: String,
    #[serde(default, deserialize_with = "deserialize_string_or_f64_default")]
    price: f64,
    #[serde(default, deserialize_with = "deserialize_string_or_f64_default")]
    market_cap: f64,
    #[serde(default, deserialize_with = "deserialize_string_or_f64_default")]
    volume_24h: f64,
    #[serde(default, deserialize_with = "deserialize_string_or_u64_default")]
    holder_count: u64,
}

impl GmgnTokenInfo {
    fn into_token(self, chain: Chain) -> Token {
        let mut token = Token::new(self.address, chain, self.symbol, self.name);
        token.price_usd = self.price;
        token.market_cap = self.market_cap;
        token.volume_24h = self.volume_24h;
        token.holders = self.holder_count;
        token
    }
}

#[derive(Debug, Deserialize)]
struct GmgnWallet {
    #[serde(default)]
    address: String,
    #[serde(default, deserialize_with = "deserialize_string_or_f64_default")]
    realized_profit: f64,
    #[serde(default, deserialize_with = "deserialize_string_or_f64_default")]
    unrealized_profit: f64,
    #[serde(default, deserialize_with = "deserialize_string_or_f64_default")]
    winrate: f64,
    #[serde(default, deserialize_with = "deserialize_string_or_f64_default")]
    total_value: f64,
    #[serde(
        default,
        alias = "buy_30d",
        deserialize_with = "deserialize_string_or_u64_default"
    )]
    buy_count: u64,
    #[serde(
        default,
        alias = "sell_30d",
        deserialize_with = "deserialize_string_or_u64_default"
    )]
    sell_count: u64,
    #[serde(default)]
    tags: Vec<String>,
}

impl GmgnWallet {
    fn into_wallet_address(self, chain: Chain) -> WalletAddress {
        use common::WalletStats;

        let total_pnl = self.realized_profit + self.unrealized_profit;
        let total_trades = self.buy_count + self.sell_count;

        let score = (self.winrate * 50.0 + (total_pnl / 1000.0).min(50.0)).min(100.0);

        let mut wallet = WalletAddress::new(self.address, chain);
        wallet.tags = self.tags;
        wallet.update_score(score);
        wallet.stats = WalletStats {
            total_trades,
            winning_trades: (total_trades as f64 * self.winrate) as u64,
            win_rate: self.winrate * 100.0,
            total_pnl,
            realized_pnl: self.realized_profit,
            unrealized_pnl: self.unrealized_profit,
            avg_holding_time: 24.0,
            max_profit: total_pnl.max(0.0),
            max_loss: 0.0,
            pnl_7d: 0.0,
            pnl_30d: total_pnl,
            active_tokens: 0,
        };
        wallet
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_python_client() {
        let client = PythonGmgnClient::new();
        // 这个测试需要 Python 环境
        // let result = client.get_trending_tokens(Chain::Solana, "1h", 5).await;
        // assert!(result.is_ok());
    }
}
