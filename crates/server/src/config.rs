//! 配置管理

use std::env;

/// 应用配置
#[derive(Debug, Clone)]
pub struct Config {
    /// 服务器主机
    pub server_host: String,
    /// 服务器端口
    pub server_port: u16,
    /// 数据库 URL
    pub database_url: String,

    // ==================== GMGN API ====================
    pub gmgn_api_base_url: String,
    pub gmgn_api_key: Option<String>,

    // ==================== Grok AI API ====================
    pub grok_api_base_url: String,
    pub grok_api_key: Option<String>,

    // ==================== BSC RPC ====================
    /// BSC WebSocket URL (如 wss://bsc-ws-node.nariox.org:443)
    pub bsc_ws_url: Option<String>,
    /// BSC HTTP URL (备用)
    pub bsc_http_url: Option<String>,
    /// BSC API Key (如 BscScan API Key)
    pub bsc_api_key: Option<String>,

    // ==================== Ethereum RPC ====================
    pub eth_ws_url: Option<String>,
    pub eth_http_url: Option<String>,
    pub eth_api_key: Option<String>,

    // ==================== Solana RPC ====================
    pub solana_ws_url: Option<String>,
    pub solana_http_url: Option<String>,

    // ==================== 扫描器配置 ====================
    /// 最小大额交易金额 (USD)
    pub min_large_tx_usd: f64,
    /// 最小聪明钱交易金额 (USD)
    pub min_smart_money_tx_usd: f64,
    /// 最大风险评分 (超过则不生成信号)
    pub max_risk_score: f64,

    // ==================== 缓存配置 ====================
    pub cache_ttl_addresses: u64,
    pub cache_ttl_tokens: u64,
    pub cache_ttl_trending: u64,

    // ==================== WebSocket 配置 ====================
    pub ws_heartbeat_interval: u64,
    pub ws_client_timeout: u64,

    // ==================== RSI 技术指标配置 ====================
    pub rsi_period: Option<u64>,
    pub rsi_overbought: Option<f64>,
    pub rsi_oversold: Option<f64>,

    // ==================== 庄家检测配置 ====================
    pub mm_time_window_seconds: Option<u64>,
    pub mm_min_coordinated_wallets: Option<u32>,

    // ==================== 聪明钱发现配置 ====================
    pub sm_lookback_hours: Option<u64>,
    pub sm_min_early_buys: Option<u32>,
}

impl Config {
    /// 从环境变量加载配置
    pub fn from_env() -> Self {
        Self {
            server_host: env::var("SERVER_HOST").unwrap_or_else(|_| "127.0.0.1".to_string()),
            server_port: env::var("SERVER_PORT")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(3000),
            database_url: env::var("DATABASE_URL")
                .unwrap_or_else(|_| "sqlite:data/addresses.db".to_string()),

            // GMGN
            gmgn_api_base_url: env::var("GMGN_API_BASE_URL")
                .unwrap_or_else(|_| "https://gmgn.ai/api".to_string()),
            gmgn_api_key: env::var("GMGN_API_KEY").ok().filter(|s| !s.is_empty()),

            // Grok
            grok_api_base_url: env::var("GROK_API_BASE_URL")
                .unwrap_or_else(|_| "https://api.x.ai/v1".to_string()),
            grok_api_key: env::var("GROK_API_KEY").ok().filter(|s| !s.is_empty()),

            // BSC RPC
            bsc_ws_url: env::var("BSC_WS_URL").ok().filter(|s| !s.is_empty()),
            bsc_http_url: env::var("BSC_HTTP_URL").ok().filter(|s| !s.is_empty()),
            bsc_api_key: env::var("BSC_API_KEY").ok().filter(|s| !s.is_empty()),

            // Ethereum RPC
            eth_ws_url: env::var("ETH_WS_URL").ok().filter(|s| !s.is_empty()),
            eth_http_url: env::var("ETH_HTTP_URL").ok().filter(|s| !s.is_empty()),
            eth_api_key: env::var("ETH_API_KEY").ok().filter(|s| !s.is_empty()),

            // Solana RPC
            solana_ws_url: env::var("SOLANA_WS_URL").ok().filter(|s| !s.is_empty()),
            solana_http_url: env::var("SOLANA_HTTP_URL").ok().filter(|s| !s.is_empty()),

            // 扫描器配置
            min_large_tx_usd: env::var("MIN_LARGE_TX_USD")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(10_000.0),
            min_smart_money_tx_usd: env::var("MIN_SMART_MONEY_TX_USD")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(1_000.0),
            max_risk_score: env::var("MAX_RISK_SCORE")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(70.0),

            // 缓存
            cache_ttl_addresses: env::var("CACHE_TTL_ADDRESSES")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(300),
            cache_ttl_tokens: env::var("CACHE_TTL_TOKENS")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(60),
            cache_ttl_trending: env::var("CACHE_TTL_TRENDING")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(30),

            // WebSocket
            ws_heartbeat_interval: env::var("WS_HEARTBEAT_INTERVAL")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(30),
            ws_client_timeout: env::var("WS_CLIENT_TIMEOUT")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(60),

            // RSI 技术指标
            rsi_period: env::var("RSI_PERIOD").ok().and_then(|s| s.parse().ok()),
            rsi_overbought: env::var("RSI_OVERBOUGHT").ok().and_then(|s| s.parse().ok()),
            rsi_oversold: env::var("RSI_OVERSOLD").ok().and_then(|s| s.parse().ok()),

            // 庄家检测
            mm_time_window_seconds: env::var("MM_TIME_WINDOW_SECONDS")
                .ok()
                .and_then(|s| s.parse().ok()),
            mm_min_coordinated_wallets: env::var("MM_MIN_COORDINATED_WALLETS")
                .ok()
                .and_then(|s| s.parse().ok()),

            // 聪明钱发现
            sm_lookback_hours: env::var("SM_LOOKBACK_HOURS")
                .ok()
                .and_then(|s| s.parse().ok()),
            sm_min_early_buys: env::var("SM_MIN_EARLY_BUYS")
                .ok()
                .and_then(|s| s.parse().ok()),
        }
    }

    /// 获取服务器绑定地址
    pub fn server_addr(&self) -> String {
        format!("{}:{}", self.server_host, self.server_port)
    }

    /// 检查 Grok AI 是否可用
    pub fn has_grok(&self) -> bool {
        self.grok_api_key.is_some()
    }

    /// 检查是否配置了任何扫描器
    pub fn has_any_scanner(&self) -> bool {
        self.bsc_ws_url.is_some() || self.eth_ws_url.is_some() || self.solana_ws_url.is_some()
    }
}

impl Default for Config {
    fn default() -> Self {
        Self::from_env()
    }
}
