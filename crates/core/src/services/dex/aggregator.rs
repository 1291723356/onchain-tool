//! DEX 聚合器

use super::okx_dex::OkxDexService;
use super::oneinch::OneInchService;
use super::types::{BestQuote, DexError, DexQuote, DexSource, SwapQuoteParams};
use common::Chain;
use std::sync::Arc;
use tracing::{debug, warn};

/// DEX 聚合器
pub struct DexAggregator {
    okx: Arc<OkxDexService>,
    oneinch: Arc<OneInchService>,
}

impl DexAggregator {
    pub fn new(
        okx_api_key: Option<String>,
        okx_secret_key: Option<String>,
        okx_passphrase: Option<String>,
        oneinch_api_key: Option<String>,
    ) -> Self {
        Self {
            okx: Arc::new(OkxDexService::new(
                okx_api_key,
                okx_secret_key,
                okx_passphrase,
            )),
            oneinch: Arc::new(OneInchService::new(oneinch_api_key)),
        }
    }

    /// 获取最优报价
    pub async fn get_best_quote(&self, params: &SwapQuoteParams) -> Result<BestQuote, DexError> {
        let mut quotes: Vec<DexQuote> = Vec::new();
        let mut errors: Vec<DexError> = Vec::new();

        // 并行获取所有 DEX 的报价
        let (okx_result, oneinch_result) =
            tokio::join!(self.get_okx_quote(params), self.get_oneinch_quote(params));

        // 收集成功的报价
        match okx_result {
            Ok(quote) => quotes.push(quote),
            Err(e) => {
                debug!("OKX DEX quote failed: {}", e);
                errors.push(e);
            }
        }

        match oneinch_result {
            Ok(quote) => quotes.push(quote),
            Err(e) => {
                debug!("1inch quote failed: {}", e);
                errors.push(e);
            }
        }

        // 如果没有获取到任何报价
        if quotes.is_empty() {
            return Err(DexError {
                code: "NO_QUOTES".to_string(),
                message: format!(
                    "无法获取任何报价: {}",
                    errors
                        .iter()
                        .map(|e| e.message.clone())
                        .collect::<Vec<_>>()
                        .join("; ")
                ),
                source: DexSource::Aggregated,
            });
        }

        // 找到最优报价 (输出数量最多)
        let best_quote = quotes
            .iter()
            .max_by(|a, b| {
                let a_amount: f64 = a.to_amount.parse().unwrap_or(0.0);
                let b_amount: f64 = b.to_amount.parse().unwrap_or(0.0);
                a_amount
                    .partial_cmp(&b_amount)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .cloned()
            .unwrap();

        // 计算节省金额
        let (savings_usd, savings_percent) = if quotes.len() > 1 {
            let best_amount: f64 = best_quote.to_amount.parse().unwrap_or(0.0);
            let worst_amount: f64 = quotes
                .iter()
                .map(|q| q.to_amount.parse::<f64>().unwrap_or(0.0))
                .min_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal))
                .unwrap_or(0.0);

            let diff = best_amount - worst_amount;
            let percent = if worst_amount > 0.0 {
                (diff / worst_amount) * 100.0
            } else {
                0.0
            };

            // 简化的 USD 计算 (实际应该使用价格)
            (diff * best_quote.price, percent)
        } else {
            (0.0, 0.0)
        };

        Ok(BestQuote {
            quote: best_quote,
            all_quotes: quotes,
            savings_usd,
            savings_percent,
        })
    }

    /// 获取 OKX DEX 报价
    async fn get_okx_quote(&self, params: &SwapQuoteParams) -> Result<DexQuote, DexError> {
        self.okx.get_quote(params).await
    }

    /// 获取 1inch 报价
    async fn get_oneinch_quote(&self, params: &SwapQuoteParams) -> Result<DexQuote, DexError> {
        self.oneinch.get_quote(params).await
    }

    /// 获取可用的 DEX 列表
    pub fn get_available_dexes(&self, chain: Chain) -> Vec<DexSource> {
        let mut dexes = Vec::new();

        if self.okx.supports_chain(chain) {
            dexes.push(DexSource::OkxDex);
        }

        if self.oneinch.supports_chain(chain) {
            dexes.push(DexSource::OneInch);
        }

        dexes
    }

    /// 检查是否支持该链
    pub fn supports_chain(&self, chain: Chain) -> bool {
        self.okx.supports_chain(chain) || self.oneinch.supports_chain(chain)
    }

    /// 获取支持的代币列表 (聚合)
    pub async fn get_supported_tokens(&self, chain: Chain) -> Result<Vec<String>, DexError> {
        let mut tokens = std::collections::HashSet::new();

        // 获取 OKX 支持的代币
        if self.okx.supports_chain(chain) {
            if let Ok(okx_tokens) = self.okx.get_supported_tokens(chain).await {
                tokens.extend(okx_tokens);
            }
        }

        // 获取 1inch 支持的代币
        if self.oneinch.supports_chain(chain) {
            if let Ok(oneinch_tokens) = self.oneinch.get_supported_tokens(chain).await {
                tokens.extend(oneinch_tokens);
            }
        }

        if tokens.is_empty() {
            return Err(DexError {
                code: "NO_TOKENS".to_string(),
                message: "无法获取支持的代币列表".to_string(),
                source: DexSource::Aggregated,
            });
        }

        Ok(tokens.into_iter().collect())
    }

    /// 获取指定 DEX 的报价
    pub async fn get_quote_from_dex(
        &self,
        params: &SwapQuoteParams,
        source: DexSource,
    ) -> Result<DexQuote, DexError> {
        match source {
            DexSource::OkxDex => self.okx.get_quote(params).await,
            DexSource::OneInch => self.oneinch.get_quote(params).await,
            DexSource::Aggregated => self.get_best_quote(params).await.map(|bq| bq.quote),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_aggregator_creation() {
        let aggregator = DexAggregator::new(None, None, None, None);
        assert!(aggregator.supports_chain(Chain::Ethereum));
        assert!(aggregator.supports_chain(Chain::Bsc));
        assert!(!aggregator.supports_chain(Chain::Solana));
    }

    #[test]
    fn test_available_dexes() {
        let aggregator = DexAggregator::new(None, None, None, None);

        let eth_dexes = aggregator.get_available_dexes(Chain::Ethereum);
        assert!(eth_dexes.contains(&DexSource::OkxDex));
        assert!(eth_dexes.contains(&DexSource::OneInch));

        let sol_dexes = aggregator.get_available_dexes(Chain::Solana);
        assert!(sol_dexes.is_empty());
    }
}
