//! GMGN API 服务封装

use anyhow::Result;
use common::{Chain, Token, TrendingToken, WalletAddress, WalletStats, NewPair};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
use tokio::time::sleep;
use tracing::{debug, error, warn};

/// 用户代理列表，用于随机化请求
const USER_AGENTS: &[&str] = &[
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36",
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/119.0.0.0 Safari/537.36",
    "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36",
    "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.1 Safari/605.1.15",
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:121.0) Gecko/20100101 Firefox/121.0",
    "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36",
];

/// 获取链的 API 路径标识
fn chain_path(chain: &Chain) -> &'static str {
    match chain {
        Chain::Solana => "sol",
        Chain::Ethereum => "eth",
        Chain::Bsc => "bsc",
        Chain::Base => "base",
        Chain::Tron => "tron",
    }
}

/// GMGN API 客户端
pub struct GmgnService {
    client: Client,
    base_url: String,
    api_key: Option<String>,
    last_request_time: AtomicU64,
}

impl GmgnService {
    pub fn new(base_url: String, api_key: Option<String>) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .expect("Failed to create HTTP client");

        Self {
            client,
            base_url,
            api_key,
            last_request_time: AtomicU64::new(0),
        }
    }

    /// 构建请求 URL
    fn build_url(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }

    /// 获取随机 User-Agent
    fn random_user_agent() -> &'static str {
        let idx = rand::random::<usize>() % USER_AGENTS.len();
        USER_AGENTS[idx]
    }

    /// 添加浏览器请求头以避免 403 错误
    fn add_browser_headers(&self, builder: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        let mut builder = builder
            .header("User-Agent", Self::random_user_agent())
            .header("Accept", "application/json, text/plain, */*")
            .header("Accept-Language", "en-US,en;q=0.9,zh-CN;q=0.8,zh;q=0.7")
            .header("Accept-Encoding", "gzip, deflate, br")
            .header("Connection", "keep-alive")
            .header("Cache-Control", "no-cache")
            .header("Pragma", "no-cache")
            .header("Sec-Fetch-Dest", "empty")
            .header("Sec-Fetch-Mode", "cors")
            .header("Sec-Fetch-Site", "cross-site");

        if let Some(ref key) = self.api_key {
            builder = builder.header("Authorization", format!("Bearer {}", key));
        }

        builder
    }

    /// 请求间隔控制，随机化 100-500ms
    async fn rate_limit(&self) {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64;

        let last = self.last_request_time.load(Ordering::Relaxed);
        let min_interval = 100 + (rand::random::<u64>() % 400);

        if last > 0 && now - last < min_interval {
            let wait_time = min_interval - (now - last);
            sleep(Duration::from_millis(wait_time)).await;
        }

        self.last_request_time.store(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_millis() as u64,
            Ordering::Relaxed,
        );
    }

    /// 带指数退避重试的请求执行
    async fn execute_with_retry<T, F, Fut>(&self, operation: F, max_retries: u32) -> Result<T>
    where
        F: Fn() -> Fut,
        Fut: std::future::Future<Output = Result<T>>,
    {
        let mut last_error = None;

        for attempt in 0..max_retries {
            self.rate_limit().await;

            match operation().await {
                Ok(result) => return Ok(result),
                Err(e) => {
                    let error_str = e.to_string();

                    // 检查是否是 403 错误
                    if error_str.contains("403") {
                        let base_delay = 1000u64 * 2u64.pow(attempt);
                        // Use rand::random() which is Send-safe
                        let jitter: u64 = rand::random::<u64>() % 500;
                        let delay = base_delay + jitter;

                        warn!(
                            "GMGN API 403 error, attempt {}/{}, retrying in {}ms",
                            attempt + 1,
                            max_retries,
                            delay
                        );

                        sleep(Duration::from_millis(delay)).await;
                        last_error = Some(e);
                        continue;
                    }

                    // 其他错误直接返回
                    return Err(e);
                }
            }
        }

        Err(last_error.unwrap_or_else(|| anyhow::anyhow!("Max retries exceeded")))
    }

    /// 获取钱包信息
    pub async fn get_wallet_info(&self, address: &str, chain: Chain) -> Result<WalletAddress> {
        let chain_str = chain_path(&chain);
        let url = self.build_url(&format!(
            "/defi/quotation/v1/smartmoney/{}/walletNew/{}",
            chain_str, address
        ));

        debug!("Fetching wallet info: {}", url);

        let address = address.to_string();
        self.execute_with_retry(
            || async {
                let request = self.client.get(&url);
                let request = self.add_browser_headers(request);

                let response = request.send().await?;

                if !response.status().is_success() {
                    let status = response.status();
                    let text = response.text().await.unwrap_or_default();
                    error!("GMGN API error: {} - {}", status, text);
                    anyhow::bail!("GMGN API error: {}", status);
                }

                let data: GmgnWalletResponse = response.json().await?;
                Ok(data.into_wallet_address(&address, chain))
            },
            3,
        )
        .await
    }

    /// 获取代币信息
    pub async fn get_token_info(&self, address: &str, chain: Chain) -> Result<Token> {
        let chain_str = chain_path(&chain);
        let url = self.build_url(&format!(
            "/defi/quotation/v1/tokens/{}/{}",
            chain_str, address
        ));

        debug!("Fetching token info: {}", url);

        let address = address.to_string();
        self.execute_with_retry(
            || async {
                let request = self.client.get(&url);
                let request = self.add_browser_headers(request);

                let response = request.send().await?;

                if !response.status().is_success() {
                    let status = response.status();
                    error!("GMGN API error: {}", status);
                    anyhow::bail!("GMGN API error: {}", status);
                }

                let data: GmgnTokenResponse = response.json().await?;
                Ok(data.into_token(&address, chain))
            },
            3,
        )
        .await
    }

    /// 获取趋势代币
    pub async fn get_trending_tokens(&self, chain: Chain, limit: u32) -> Result<Vec<TrendingToken>> {
        let chain_str = chain_path(&chain);
        let url = self.build_url(&format!(
            "/defi/quotation/v1/rank/{}/swaps/1h",
            chain_str
        ));

        debug!("Fetching trending tokens: {}", url);

        self.execute_with_retry(
            || async {
                let request = self.client
                    .get(&url)
                    .query(&[("limit", &limit.to_string())]);
                let request = self.add_browser_headers(request);

                let response = request.send().await?;

                if !response.status().is_success() {
                    let status = response.status();
                    warn!("GMGN trending API error: {}", status);
                    return Ok(Vec::new());
                }

                let data: GmgnTrendingResponse = response.json().await?;
                Ok(data.into_trending_tokens(chain))
            },
            3,
        )
        .await
    }

    /// 获取趋势代币（指定时间框架）
    pub async fn get_trending_tokens_timeframe(
        &self,
        chain: Chain,
        timeframe: &str,
        limit: u32,
    ) -> Result<Vec<TrendingToken>> {
        let chain_str = chain_path(&chain);
        let url = self.build_url(&format!(
            "/defi/quotation/v1/rank/{}/swaps/{}",
            chain_str, timeframe
        ));

        debug!("Fetching trending tokens ({}): {}", timeframe, url);

        self.execute_with_retry(
            || async {
                let request = self.client
                    .get(&url)
                    .query(&[("limit", &limit.to_string())]);
                let request = self.add_browser_headers(request);

                let response = request.send().await?;

                if !response.status().is_success() {
                    let status = response.status();
                    warn!("GMGN trending API error: {}", status);
                    return Ok(Vec::new());
                }

                let data: GmgnTrendingResponse = response.json().await?;
                Ok(data.into_trending_tokens(chain))
            },
            3,
        )
        .await
    }

    /// 获取新交易对
    pub async fn get_new_pairs(&self, chain: Chain, limit: u32) -> Result<Vec<NewPair>> {
        let chain_str = chain_path(&chain);
        let url = self.build_url(&format!(
            "/defi/quotation/v1/pairs/{}/new_pairs",
            chain_str
        ));

        debug!("Fetching new pairs: {}", url);

        self.execute_with_retry(
            || async {
                let request = self.client
                    .get(&url)
                    .query(&[("limit", &limit.to_string())]);
                let request = self.add_browser_headers(request);

                let response = request.send().await?;

                if !response.status().is_success() {
                    let status = response.status();
                    warn!("GMGN new pairs API error: {}", status);
                    return Ok(Vec::new());
                }

                let data: GmgnNewPairsResponse = response.json().await?;
                Ok(data.into_new_pairs(chain))
            },
            3,
        )
        .await
    }

    /// 获取钱包持仓
    pub async fn get_wallet_holdings(&self, address: &str, chain: Chain) -> Result<Vec<common::TokenHolding>> {
        let chain_str = chain_path(&chain);
        let url = self.build_url(&format!(
            "/defi/quotation/v1/wallet/{}/{}/holdings",
            chain_str, address
        ));

        debug!("Fetching wallet holdings: {}", url);

        self.execute_with_retry(
            || async {
                let request = self.client.get(&url);
                let request = self.add_browser_headers(request);

                let response = request.send().await?;

                if !response.status().is_success() {
                    let status = response.status();
                    warn!("GMGN holdings API error: {}", status);
                    return Ok(Vec::new());
                }

                let data: GmgnHoldingsResponse = response.json().await?;
                Ok(data.into_holdings(chain))
            },
            3,
        )
        .await
    }

    /// 获取 Pump.Fun 代币列表
    pub async fn get_pump_tokens(&self, chain: Chain, limit: u32) -> Result<Vec<PumpToken>> {
        let chain_str = chain_path(&chain);
        let url = self.build_url(&format!(
            "/defi/quotation/v1/rank/{}/pump",
            chain_str
        ));

        debug!("Fetching pump tokens: {}", url);

        self.execute_with_retry(
            || async {
                let request = self.client
                    .get(&url)
                    .query(&[("limit", &limit.to_string())]);
                let request = self.add_browser_headers(request);

                let response = request.send().await?;

                if !response.status().is_success() {
                    let status = response.status();
                    warn!("GMGN pump API error: {}", status);
                    return Ok(Vec::new());
                }

                let data: GmgnPumpResponse = response.json().await?;
                Ok(data.into_pump_tokens(chain))
            },
            3,
        )
        .await
    }

    /// 按进度筛选 Pump.Fun 代币
    pub async fn get_pump_by_progress(
        &self,
        chain: Chain,
        min_progress: f64,
        max_progress: f64,
    ) -> Result<Vec<PumpToken>> {
        let tokens = self.get_pump_tokens(chain, 100).await?;
        Ok(tokens
            .into_iter()
            .filter(|t| {
                t.bonding_curve_progress >= min_progress && t.bonding_curve_progress <= max_progress
            })
            .collect())
    }

    /// 获取被狙击的代币
    pub async fn get_sniped_tokens(&self, chain: Chain, limit: u32) -> Result<Vec<SnipedToken>> {
        let chain_str = chain_path(&chain);
        let url = self.build_url(&format!(
            "/defi/quotation/v1/signals/{}/sniped",
            chain_str
        ));

        debug!("Fetching sniped tokens: {}", url);

        self.execute_with_retry(
            || async {
                let request = self.client
                    .get(&url)
                    .query(&[("limit", &limit.to_string())]);
                let request = self.add_browser_headers(request);

                let response = request.send().await?;

                if !response.status().is_success() {
                    let status = response.status();
                    warn!("GMGN sniped API error: {}", status);
                    return Ok(Vec::new());
                }

                let data: GmgnSnipedResponse = response.json().await?;
                Ok(data.into_sniped_tokens(chain))
            },
            3,
        )
        .await
    }
}

// ==================== API 响应类型 ====================

#[derive(Debug, Deserialize)]
struct GmgnWalletResponse {
    #[serde(default)]
    data: Option<GmgnWalletData>,
}

#[derive(Debug, Deserialize)]
struct GmgnWalletData {
    #[serde(default)]
    total_profit: f64,
    #[serde(default)]
    total_profit_pnl: f64,
    #[serde(default)]
    winrate: f64,
    #[serde(default)]
    total_value: f64,
    #[serde(default)]
    sol_balance: f64,
    #[serde(default)]
    pnl_7d: f64,
    #[serde(default)]
    pnl_30d: f64,
    #[serde(default)]
    realized_profit: f64,
    #[serde(default)]
    unrealized_profit: f64,
    #[serde(default)]
    buy_30d: i64,
    #[serde(default)]
    sell_30d: i64,
    #[serde(default)]
    tags: Vec<String>,
}

impl GmgnWalletResponse {
    fn into_wallet_address(self, address: &str, chain: Chain) -> WalletAddress {
        let data = self.data.unwrap_or(GmgnWalletData {
            total_profit: 0.0,
            total_profit_pnl: 0.0,
            winrate: 0.0,
            total_value: 0.0,
            sol_balance: 0.0,
            pnl_7d: 0.0,
            pnl_30d: 0.0,
            realized_profit: 0.0,
            unrealized_profit: 0.0,
            buy_30d: 0,
            sell_30d: 0,
            tags: Vec::new(),
        });

        let total_trades = (data.buy_30d + data.sell_30d) as u64;
        let winning_trades = (total_trades as f64 * data.winrate / 100.0) as u64;

        let mut wallet = WalletAddress::new(address.to_string(), chain);
        wallet.tags = data.tags;
        wallet.stats = WalletStats {
            total_trades,
            winning_trades,
            win_rate: data.winrate,
            total_pnl: data.total_profit,
            realized_pnl: data.realized_profit,
            unrealized_pnl: data.unrealized_profit,
            avg_holding_time: 24.0, // 默认值
            max_profit: data.total_profit.max(0.0),
            max_loss: data.total_profit.min(0.0),
            pnl_7d: data.pnl_7d,
            pnl_30d: data.pnl_30d,
            active_tokens: 0,
        };

        wallet
    }
}

#[derive(Debug, Deserialize)]
struct GmgnTokenResponse {
    #[serde(default)]
    data: Option<GmgnTokenData>,
}

#[derive(Debug, Deserialize)]
struct GmgnTokenData {
    #[serde(default)]
    symbol: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    decimals: u8,
    #[serde(default)]
    total_supply: f64,
    #[serde(default)]
    price: f64,
    #[serde(default)]
    market_cap: f64,
    #[serde(default)]
    volume_24h: f64,
    #[serde(default)]
    price_change_24h: f64,
    #[serde(default)]
    holder_count: u64,
}

impl GmgnTokenResponse {
    fn into_token(self, address: &str, chain: Chain) -> Token {
        let data = self.data.unwrap_or(GmgnTokenData {
            symbol: "UNKNOWN".to_string(),
            name: "Unknown Token".to_string(),
            decimals: 18,
            total_supply: 0.0,
            price: 0.0,
            market_cap: 0.0,
            volume_24h: 0.0,
            price_change_24h: 0.0,
            holder_count: 0,
        });

        let mut token = Token::new(
            address.to_string(),
            chain,
            data.symbol,
            data.name,
        );
        token.decimals = data.decimals;
        token.total_supply = data.total_supply;
        token.price_usd = data.price;
        token.market_cap = data.market_cap;
        token.volume_24h = data.volume_24h;
        token.price_change_24h = data.price_change_24h;
        token.holders = data.holder_count;

        token
    }
}

#[derive(Debug, Deserialize)]
struct GmgnTrendingResponse {
    #[serde(default)]
    data: Option<GmgnTrendingData>,
}

#[derive(Debug, Deserialize)]
struct GmgnTrendingData {
    #[serde(default)]
    rank: Vec<GmgnTrendingItem>,
}

#[derive(Debug, Deserialize)]
struct GmgnTrendingItem {
    #[serde(default)]
    address: String,
    #[serde(default)]
    symbol: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    price: f64,
    #[serde(default)]
    market_cap: f64,
    #[serde(default)]
    volume_24h: f64,
    #[serde(default)]
    price_change_24h: f64,
    #[serde(default)]
    swaps: u64,
    #[serde(default)]
    buys: u64,
    #[serde(default)]
    sells: u64,
    #[serde(default)]
    smart_buy: f64,
    #[serde(default)]
    smart_sell: f64,
}

impl GmgnTrendingResponse {
    fn into_trending_tokens(self, chain: Chain) -> Vec<TrendingToken> {
        let data = match self.data {
            Some(d) => d,
            None => return Vec::new(),
        };

        data.rank
            .into_iter()
            .enumerate()
            .map(|(i, item)| {
                let token = Token::new(
                    item.address,
                    chain,
                    item.symbol,
                    item.name,
                );

                TrendingToken {
                    token,
                    trending_score: 0.0, // 需要通过算法计算
                    smart_money_flow: item.smart_buy - item.smart_sell,
                    buy_pressure: item.buys as f64 / (item.buys + item.sells + 1) as f64,
                    unique_buyers_24h: item.buys,
                    unique_sellers_24h: item.sells,
                    large_txs_24h: 0,
                    rank: (i + 1) as u32,
                    rank_change: 0,
                }
            })
            .collect()
    }
}

#[derive(Debug, Deserialize)]
struct GmgnNewPairsResponse {
    #[serde(default)]
    data: Option<Vec<GmgnNewPairItem>>,
}

#[derive(Debug, Deserialize)]
struct GmgnNewPairItem {
    #[serde(default)]
    token_address: String,
    #[serde(default)]
    pair_address: String,
    #[serde(default)]
    symbol: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    dex: String,
    #[serde(default)]
    initial_liquidity: f64,
    #[serde(default)]
    liquidity: f64,
    #[serde(default)]
    created_timestamp: i64,
}

impl GmgnNewPairsResponse {
    fn into_new_pairs(self, chain: Chain) -> Vec<NewPair> {
        let items = match self.data {
            Some(d) => d,
            None => return Vec::new(),
        };

        items
            .into_iter()
            .map(|item| {
                let token = Token::new(
                    item.token_address,
                    chain,
                    item.symbol,
                    item.name,
                );

                NewPair {
                    token,
                    pair_address: item.pair_address,
                    dex: item.dex,
                    initial_liquidity: item.initial_liquidity,
                    current_liquidity: item.liquidity,
                    created_at: chrono::DateTime::from_timestamp(item.created_timestamp, 0)
                        .unwrap_or_else(|| chrono::Utc::now()),
                    smart_money_bought: false,
                    early_buyers: 0,
                    rug_risk: 0.0,
                }
            })
            .collect()
    }
}

#[derive(Debug, Deserialize)]
struct GmgnHoldingsResponse {
    #[serde(default)]
    data: Option<Vec<GmgnHoldingItem>>,
}

#[derive(Debug, Deserialize)]
struct GmgnHoldingItem {
    #[serde(default)]
    token_address: String,
    #[serde(default)]
    symbol: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    amount: f64,
    #[serde(default)]
    value_usd: f64,
    #[serde(default)]
    avg_buy_price: f64,
    #[serde(default)]
    current_price: f64,
    #[serde(default)]
    unrealized_pnl: f64,
    #[serde(default)]
    unrealized_pnl_percent: f64,
}

impl GmgnHoldingsResponse {
    fn into_holdings(self, chain: Chain) -> Vec<common::TokenHolding> {
        let items = match self.data {
            Some(d) => d,
            None => return Vec::new(),
        };

        items
            .into_iter()
            .map(|item| {
                let token = Token::new(
                    item.token_address,
                    chain,
                    item.symbol,
                    item.name,
                );

                common::TokenHolding {
                    token,
                    amount: item.amount,
                    value_usd: item.value_usd,
                    avg_buy_price: item.avg_buy_price,
                    current_price: item.current_price,
                    unrealized_pnl: item.unrealized_pnl,
                    unrealized_pnl_percent: item.unrealized_pnl_percent,
                    first_buy_at: chrono::Utc::now(),
                    last_trade_at: chrono::Utc::now(),
                }
            })
            .collect()
    }
}

// ==================== Pump.Fun 相关类型 ====================

/// Pump.Fun 代币信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PumpToken {
    pub token: Token,
    /// 联合曲线进度 (0-100)
    pub bonding_curve_progress: f64,
    /// 是否已创建流动性池
    pub liquidity_pool_created: bool,
    /// 创建时间
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// 当前市值
    pub market_cap: f64,
    /// 持有人数
    pub holder_count: u64,
    /// 交易次数
    pub tx_count: u64,
}

#[derive(Debug, Deserialize)]
struct GmgnPumpResponse {
    #[serde(default)]
    data: Option<Vec<GmgnPumpItem>>,
}

#[derive(Debug, Deserialize)]
struct GmgnPumpItem {
    #[serde(default)]
    address: String,
    #[serde(default)]
    symbol: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    bonding_curve_progress: f64,
    #[serde(default)]
    liquidity_pool_created: bool,
    #[serde(default)]
    created_timestamp: i64,
    #[serde(default)]
    market_cap: f64,
    #[serde(default)]
    holder_count: u64,
    #[serde(default)]
    tx_count: u64,
}

impl GmgnPumpResponse {
    fn into_pump_tokens(self, chain: Chain) -> Vec<PumpToken> {
        let items = match self.data {
            Some(d) => d,
            None => return Vec::new(),
        };

        items
            .into_iter()
            .map(|item| {
                let token = Token::new(
                    item.address,
                    chain,
                    item.symbol,
                    item.name,
                );

                PumpToken {
                    token,
                    bonding_curve_progress: item.bonding_curve_progress,
                    liquidity_pool_created: item.liquidity_pool_created,
                    created_at: chrono::DateTime::from_timestamp(item.created_timestamp, 0)
                        .unwrap_or_else(|| chrono::Utc::now()),
                    market_cap: item.market_cap,
                    holder_count: item.holder_count,
                    tx_count: item.tx_count,
                }
            })
            .collect()
    }
}

// ==================== 狙击信号相关类型 ====================

/// 被狙击的代币信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnipedToken {
    pub token: Token,
    /// 狙击者数量
    pub sniper_count: u32,
    /// 聪明钱参与数量
    pub smart_money_count: u32,
    /// 早期买家数量
    pub early_buyer_count: u32,
    /// 首次交易时间
    pub first_trade_at: chrono::DateTime<chrono::Utc>,
    /// 价格变化百分比
    pub price_change_percent: f64,
    /// 流动性变化
    pub liquidity_change: f64,
    /// 狙击信号强度 (0-100)
    pub snipe_strength: f64,
}

/// 狙击信号
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnipeSignal {
    pub token: Token,
    /// 信号类型
    pub signal_type: SnipeSignalType,
    /// 信号强度 (0-100)
    pub strength: f64,
    /// 检测时间
    pub detected_at: chrono::DateTime<chrono::Utc>,
    /// 相关钱包地址
    pub related_wallets: Vec<String>,
    /// 描述
    pub description: String,
}

/// 狙击信号类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SnipeSignalType {
    /// 早期买家聚集
    EarlyBuyerCluster,
    /// 聪明钱参与
    SmartMoneyEntry,
    /// 价格异常波动
    PriceAnomaly,
    /// 流动性异常变化
    LiquidityAnomaly,
    /// 多重狙击信号
    MultipleSnipe,
}

#[derive(Debug, Deserialize)]
struct GmgnSnipedResponse {
    #[serde(default)]
    data: Option<Vec<GmgnSnipedItem>>,
}

#[derive(Debug, Deserialize)]
struct GmgnSnipedItem {
    #[serde(default)]
    address: String,
    #[serde(default)]
    symbol: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    sniper_count: u32,
    #[serde(default)]
    smart_money_count: u32,
    #[serde(default)]
    early_buyer_count: u32,
    #[serde(default)]
    first_trade_timestamp: i64,
    #[serde(default)]
    price_change_percent: f64,
    #[serde(default)]
    liquidity_change: f64,
}

impl GmgnSnipedResponse {
    fn into_sniped_tokens(self, chain: Chain) -> Vec<SnipedToken> {
        let items = match self.data {
            Some(d) => d,
            None => return Vec::new(),
        };

        items
            .into_iter()
            .map(|item| {
                let token = Token::new(
                    item.address,
                    chain,
                    item.symbol,
                    item.name,
                );

                // 计算狙击信号强度
                let snipe_strength = Self::calculate_snipe_strength(
                    item.sniper_count,
                    item.smart_money_count,
                    item.early_buyer_count,
                    item.price_change_percent,
                );

                SnipedToken {
                    token,
                    sniper_count: item.sniper_count,
                    smart_money_count: item.smart_money_count,
                    early_buyer_count: item.early_buyer_count,
                    first_trade_at: chrono::DateTime::from_timestamp(item.first_trade_timestamp, 0)
                        .unwrap_or_else(|| chrono::Utc::now()),
                    price_change_percent: item.price_change_percent,
                    liquidity_change: item.liquidity_change,
                    snipe_strength,
                }
            })
            .collect()
    }

    /// 计算狙击信号强度
    fn calculate_snipe_strength(
        sniper_count: u32,
        smart_money_count: u32,
        early_buyer_count: u32,
        price_change: f64,
    ) -> f64 {
        let mut strength = 0.0;

        // 狙击者数量贡献 (最高 30 分)
        strength += (sniper_count as f64 * 5.0).min(30.0);

        // 聪明钱参与贡献 (最高 40 分)
        strength += (smart_money_count as f64 * 10.0).min(40.0);

        // 早期买家贡献 (最高 20 分)
        strength += (early_buyer_count as f64 * 2.0).min(20.0);

        // 价格变化贡献 (最高 10 分)
        if price_change > 0.0 {
            strength += (price_change / 10.0).min(10.0);
        }

        strength.min(100.0)
    }
}

// ==================== 单元测试 ====================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_chain_path() {
        assert_eq!(chain_path(&Chain::Solana), "sol");
        assert_eq!(chain_path(&Chain::Ethereum), "eth");
        assert_eq!(chain_path(&Chain::Bsc), "bsc");
        assert_eq!(chain_path(&Chain::Base), "base");
        assert_eq!(chain_path(&Chain::Tron), "tron");
    }

    #[test]
    fn test_snipe_strength_calculation() {
        // 测试基本计算
        let strength = GmgnSnipedResponse::calculate_snipe_strength(2, 1, 5, 50.0);
        assert!(strength > 0.0);
        assert!(strength <= 100.0);

        // 测试最大值限制
        let max_strength = GmgnSnipedResponse::calculate_snipe_strength(100, 100, 100, 1000.0);
        assert_eq!(max_strength, 100.0);

        // 测试零值
        let zero_strength = GmgnSnipedResponse::calculate_snipe_strength(0, 0, 0, 0.0);
        assert_eq!(zero_strength, 0.0);
    }

    #[test]
    fn test_wallet_response_parsing() {
        let response = GmgnWalletResponse {
            data: Some(GmgnWalletData {
                total_profit: 1000.0,
                total_profit_pnl: 50.0,
                winrate: 65.0,
                total_value: 5000.0,
                sol_balance: 10.0,
                pnl_7d: 200.0,
                pnl_30d: 800.0,
                realized_profit: 900.0,
                unrealized_profit: 100.0,
                buy_30d: 50,
                sell_30d: 30,
                tags: vec!["smart_money".to_string()],
            }),
        };

        let wallet = response.into_wallet_address("test_address", Chain::Solana);
        assert_eq!(wallet.address, "test_address");
        assert_eq!(wallet.chain, Chain::Solana);
        assert_eq!(wallet.stats.win_rate, 65.0);
        assert_eq!(wallet.stats.total_pnl, 1000.0);
        assert_eq!(wallet.tags, vec!["smart_money".to_string()]);
    }

    #[test]
    fn test_token_response_parsing() {
        let response = GmgnTokenResponse {
            data: Some(GmgnTokenData {
                symbol: "TEST".to_string(),
                name: "Test Token".to_string(),
                decimals: 9,
                total_supply: 1_000_000.0,
                price: 0.001,
                market_cap: 1000.0,
                volume_24h: 500.0,
                price_change_24h: 5.5,
                holder_count: 100,
            }),
        };

        let token = response.into_token("token_address", Chain::Bsc);
        assert_eq!(token.symbol, "TEST");
        assert_eq!(token.name, "Test Token");
        assert_eq!(token.decimals, 9);
        assert_eq!(token.price_usd, 0.001);
        assert_eq!(token.chain, Chain::Bsc);
    }

    #[test]
    fn test_trending_response_parsing() {
        let response = GmgnTrendingResponse {
            data: Some(GmgnTrendingData {
                rank: vec![
                    GmgnTrendingItem {
                        address: "addr1".to_string(),
                        symbol: "TK1".to_string(),
                        name: "Token 1".to_string(),
                        price: 1.0,
                        market_cap: 10000.0,
                        volume_24h: 5000.0,
                        price_change_24h: 10.0,
                        swaps: 100,
                        buys: 60,
                        sells: 40,
                        smart_buy: 1000.0,
                        smart_sell: 500.0,
                    },
                ],
            }),
        };

        let tokens = response.into_trending_tokens(Chain::Ethereum);
        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0].token.symbol, "TK1");
        assert_eq!(tokens[0].rank, 1);
        assert_eq!(tokens[0].smart_money_flow, 500.0); // 1000 - 500
        assert!(tokens[0].buy_pressure > 0.5); // 60 / (60 + 40 + 1)
    }

    #[test]
    fn test_pump_token_parsing() {
        let response = GmgnPumpResponse {
            data: Some(vec![
                GmgnPumpItem {
                    address: "pump_addr".to_string(),
                    symbol: "PUMP".to_string(),
                    name: "Pump Token".to_string(),
                    bonding_curve_progress: 75.5,
                    liquidity_pool_created: false,
                    created_timestamp: 1700000000,
                    market_cap: 50000.0,
                    holder_count: 200,
                    tx_count: 500,
                },
            ]),
        };

        let tokens = response.into_pump_tokens(Chain::Solana);
        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0].token.symbol, "PUMP");
        assert_eq!(tokens[0].bonding_curve_progress, 75.5);
        assert!(!tokens[0].liquidity_pool_created);
    }
}
