//! 交易解析器 - 解析链上交易数据

use common::Chain;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

/// 解析后的交易
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedTransaction {
    pub tx_hash: String,
    pub block_number: u64,
    pub from: String,
    pub to: String,
    pub token_address: String,
    pub token_symbol: String,
    pub is_buy: bool,
    pub amount: f64,
    pub value_usd: f64,
    pub gas_price: u64,
    pub gas_used: u64,
}

/// 交易解析器
pub struct TransactionParser {
    chain: Chain,
    /// DEX Router 地址
    dex_routers: HashMap<String, String>,
    /// 已知代币信息缓存
    token_cache: HashMap<String, TokenInfo>,
}

#[derive(Debug, Clone)]
struct TokenInfo {
    symbol: String,
    decimals: u8,
    price_usd: f64,
}

impl TransactionParser {
    pub fn new(chain: Chain) -> Self {
        let mut dex_routers = HashMap::new();

        match chain {
            Chain::Bsc => {
                // PancakeSwap V2 Router
                dex_routers.insert(
                    "0x10ed43c718714eb63d5aa57b78b54704e256024e".to_string(),
                    "PancakeSwap V2".to_string(),
                );
                // PancakeSwap V3 Router
                dex_routers.insert(
                    "0x13f4ea83d0bd40e75c8222255bc855a974568dd4".to_string(),
                    "PancakeSwap V3".to_string(),
                );
                // BiSwap Router
                dex_routers.insert(
                    "0x3a6d8ca21d1cf76f653a67577fa0d27453350dd8".to_string(),
                    "BiSwap".to_string(),
                );
            }
            Chain::Ethereum => {
                // Uniswap V2 Router
                dex_routers.insert(
                    "0x7a250d5630b4cf539739df2c5dacb4c659f2488d".to_string(),
                    "Uniswap V2".to_string(),
                );
                // Uniswap V3 Router
                dex_routers.insert(
                    "0xe592427a0aece92de3edee1f18e0157c05861564".to_string(),
                    "Uniswap V3".to_string(),
                );
            }
            Chain::Solana => {
                // Raydium, Jupiter 等 (Solana 使用不同的解析方式)
            }
            _ => {}
        }

        Self {
            chain,
            dex_routers,
            token_cache: HashMap::new(),
        }
    }

    /// 解析交易
    pub fn parse_transaction(&self, tx: &Value) -> anyhow::Result<Option<ParsedTransaction>> {
        let to = tx.get("to").and_then(|t| t.as_str()).unwrap_or("");
        let from = tx.get("from").and_then(|f| f.as_str()).unwrap_or("");
        let input = tx.get("input").and_then(|i| i.as_str()).unwrap_or("");
        let tx_hash = tx.get("hash").and_then(|h| h.as_str()).unwrap_or("");
        let block_number = tx
            .get("blockNumber")
            .and_then(|n| n.as_str())
            .and_then(|s| u64::from_str_radix(s.trim_start_matches("0x"), 16).ok())
            .unwrap_or(0);

        // 检查是否是 DEX 交易
        if !self.dex_routers.contains_key(&to.to_lowercase()) {
            return Ok(None);
        }

        // 解析方法签名
        if input.len() < 10 {
            return Ok(None);
        }

        let method_id = &input[0..10];
        let (is_buy, token_address) = self.parse_swap_method(method_id, input)?;

        if token_address.is_empty() {
            return Ok(None);
        }

        // 获取代币信息
        let (token_symbol, value_usd) = self.get_token_info(&token_address, tx)?;

        Ok(Some(ParsedTransaction {
            tx_hash: tx_hash.to_string(),
            block_number,
            from: from.to_string(),
            to: to.to_string(),
            token_address,
            token_symbol,
            is_buy,
            amount: 0.0, // TODO: 解析实际数量
            value_usd,
            gas_price: 0,
            gas_used: 0,
        }))
    }

    /// 解析 Swap 方法
    fn parse_swap_method(&self, method_id: &str, input: &str) -> anyhow::Result<(bool, String)> {
        // 常见的 Swap 方法签名
        match method_id {
            // swapExactETHForTokens - 买入
            "0x7ff36ab5" => {
                let token = self.extract_token_from_path(input, true)?;
                Ok((true, token))
            }
            // swapExactTokensForETH - 卖出
            "0x18cbafe5" => {
                let token = self.extract_token_from_path(input, false)?;
                Ok((false, token))
            }
            // swapExactTokensForTokens
            "0x38ed1739" => {
                let token = self.extract_token_from_path(input, true)?;
                Ok((true, token))
            }
            // swapExactETHForTokensSupportingFeeOnTransferTokens - 买入 (支持手续费代币)
            "0xb6f9de95" => {
                let token = self.extract_token_from_path(input, true)?;
                Ok((true, token))
            }
            // swapExactTokensForETHSupportingFeeOnTransferTokens - 卖出
            "0x791ac947" => {
                let token = self.extract_token_from_path(input, false)?;
                Ok((false, token))
            }
            _ => Ok((false, String::new())),
        }
    }

    /// 从 path 参数中提取代币地址
    fn extract_token_from_path(&self, input: &str, is_buy: bool) -> anyhow::Result<String> {
        // 简化解析 - 实际需要完整的 ABI 解码
        // path 通常在 input 数据的后半部分
        if input.len() < 200 {
            return Ok(String::new());
        }

        // 尝试找到 path 数组中的代币地址
        // 买入时取最后一个地址，卖出时取第一个地址
        let data = &input[10..]; // 去掉方法签名

        // 简单提取 - 假设 path 在固定位置
        // 实际实现需要完整的 ABI 解码
        let addresses = self.extract_addresses_from_data(data);

        if addresses.is_empty() {
            return Ok(String::new());
        }

        let token = if is_buy {
            addresses.last().cloned().unwrap_or_default()
        } else {
            addresses.first().cloned().unwrap_or_default()
        };

        // 过滤掉 WBNB/WETH 等包装代币
        let wrapped_tokens = [
            "0xbb4cdb9cbd36b01bd1cbaebf2de08d9173bc095c", // WBNB
            "0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2", // WETH
        ];

        if wrapped_tokens.contains(&token.to_lowercase().as_str()) {
            // 如果是包装代币，取另一个
            if is_buy && addresses.len() > 1 {
                return Ok(addresses[addresses.len() - 2].clone());
            } else if !is_buy && addresses.len() > 1 {
                return Ok(addresses[1].clone());
            }
        }

        Ok(token)
    }

    /// 从数据中提取地址
    fn extract_addresses_from_data(&self, data: &str) -> Vec<String> {
        let mut addresses = Vec::new();

        // 每 64 个字符 (32 字节) 检查是否是地址
        // 地址在 32 字节中右对齐，前 12 字节为 0
        let chunks: Vec<&str> = data
            .as_bytes()
            .chunks(64)
            .filter_map(|c| std::str::from_utf8(c).ok())
            .collect();

        for chunk in chunks {
            if chunk.len() == 64 && chunk.starts_with("000000000000000000000000") {
                let addr = format!("0x{}", &chunk[24..]);
                // 验证是否像一个有效地址
                if addr.len() == 42 {
                    addresses.push(addr);
                }
            }
        }

        addresses
    }

    /// 获取代币信息
    fn get_token_info(&self, _token_address: &str, tx: &Value) -> anyhow::Result<(String, f64)> {
        // TODO: 从缓存或 API 获取代币信息
        // 这里返回占位符
        let value = tx
            .get("value")
            .and_then(|v| v.as_str())
            .and_then(|s| u128::from_str_radix(s.trim_start_matches("0x"), 16).ok())
            .unwrap_or(0);

        // 简单估算 USD 价值 (假设 BNB = $300)
        let value_usd = (value as f64 / 1e18) * 300.0;

        Ok(("UNKNOWN".to_string(), value_usd))
    }

    /// 更新代币缓存
    pub fn update_token_cache(
        &mut self,
        address: String,
        symbol: String,
        decimals: u8,
        price: f64,
    ) {
        self.token_cache.insert(
            address.to_lowercase(),
            TokenInfo {
                symbol,
                decimals,
                price_usd: price,
            },
        );
    }
}
