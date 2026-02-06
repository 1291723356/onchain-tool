//! AI 信号引擎

use crate::algorithms::AddressScoringAlgorithm;
use crate::services::{DataAggregator, GrokService};
use common::{Chain, Signal, SignalType, WalletAddress};
use std::sync::Arc;
use tracing::{debug, info, warn};

/// AI 信号引擎
pub struct AiSignalEngine {
    data_aggregator: Arc<DataAggregator>,
    grok: Option<Arc<GrokService>>,
    scoring_algo: AddressScoringAlgorithm,
    /// 最小信号金额 (USD)
    min_signal_amount: f64,
    /// 最小钱包评分
    min_wallet_score: f64,
}

impl AiSignalEngine {
    pub fn new(data_aggregator: Arc<DataAggregator>, grok: Option<Arc<GrokService>>) -> Self {
        Self {
            data_aggregator,
            grok,
            scoring_algo: AddressScoringAlgorithm::new(),
            min_signal_amount: 1000.0,
            min_wallet_score: 60.0,
        }
    }

    pub fn with_min_amount(mut self, amount: f64) -> Self {
        self.min_signal_amount = amount;
        self
    }

    pub fn with_min_score(mut self, score: f64) -> Self {
        self.min_wallet_score = score;
        self
    }

    /// 分析交易并生成信号
    pub async fn analyze_transaction(
        &self,
        wallet_address: &str,
        token_address: &str,
        token_symbol: &str,
        chain: Chain,
        amount_usd: f64,
        is_buy: bool,
    ) -> Option<Signal> {
        // 检查金额阈值
        if amount_usd < self.min_signal_amount {
            debug!("Transaction amount {} below threshold", amount_usd);
            return None;
        }

        // 获取钱包信息 (使用 DataAggregator 自动降级)
        let (wallet, source) = match self
            .data_aggregator
            .get_wallet_info(wallet_address, chain)
            .await
        {
            Ok(w) => w,
            Err(e) => {
                warn!("Failed to get wallet info: {}", e);
                return None;
            }
        };

        debug!("Wallet info fetched from {:?} for signal analysis", source);

        // 检查钱包评分
        if wallet.score < self.min_wallet_score {
            debug!("Wallet score {} below threshold", wallet.score);
            return None;
        }

        // 确定信号类型
        let signal_type = self.determine_signal_type(&wallet, amount_usd, is_buy);

        // 计算信号强度
        let strength_score = self.calculate_signal_strength(&wallet, amount_usd);

        // 生成描述
        let description = self.generate_description(&wallet, token_symbol, amount_usd, is_buy);

        // 创建信号
        let mut signal = Signal::new(
            signal_type,
            chain,
            token_address.to_string(),
            token_symbol.to_string(),
            description,
        )
        .with_wallet(&wallet)
        .with_strength(strength_score);

        signal.amount_usd = amount_usd;

        // 如果有 Grok 服务，添加 AI 分析
        if let Some(ref grok) = self.grok {
            match grok
                .analyze_signal(
                    signal_type.display_name(),
                    token_symbol,
                    Some(&wallet.grade.to_string()),
                    amount_usd,
                )
                .await
            {
                Ok(analysis) => {
                    signal = signal.with_ai_analysis(analysis);
                }
                Err(e) => {
                    warn!("Failed to get AI analysis: {}", e);
                }
            }
        }

        info!(
            "Generated signal: {:?} for {} on {}",
            signal_type, token_symbol, chain
        );

        Some(signal)
    }

    /// 确定信号类型
    fn determine_signal_type(
        &self,
        wallet: &WalletAddress,
        amount_usd: f64,
        is_buy: bool,
    ) -> SignalType {
        // 大额交易
        if amount_usd >= 50000.0 {
            return SignalType::WhaleActivity;
        }

        // 聪明钱交易
        if wallet.score >= 70.0 {
            return if is_buy {
                SignalType::SmartMoneyBuy
            } else {
                SignalType::SmartMoneySell
            };
        }

        // 大额交易
        if amount_usd >= 10000.0 {
            return SignalType::LargeTransaction;
        }

        // 默认
        if is_buy {
            SignalType::SmartMoneyBuy
        } else {
            SignalType::SmartMoneySell
        }
    }

    /// 计算信号强度
    fn calculate_signal_strength(&self, wallet: &WalletAddress, amount_usd: f64) -> f64 {
        let mut score = 0.0;

        // 钱包评分贡献 (40%)
        score += wallet.score * 0.4;

        // 金额贡献 (30%)
        let amount_score = match amount_usd {
            a if a >= 100000.0 => 100.0,
            a if a >= 50000.0 => 80.0,
            a if a >= 10000.0 => 60.0,
            a if a >= 5000.0 => 40.0,
            _ => 20.0,
        };
        score += amount_score * 0.3;

        // 胜率贡献 (20%)
        score += wallet.stats.win_rate * 0.2;

        // 历史盈亏贡献 (10%)
        let pnl_score = if wallet.stats.total_pnl > 0.0 {
            (wallet.stats.total_pnl / 10000.0).min(100.0)
        } else {
            0.0
        };
        score += pnl_score * 0.1;

        score.clamp(0.0, 100.0)
    }

    /// 生成信号描述
    fn generate_description(
        &self,
        wallet: &WalletAddress,
        token_symbol: &str,
        amount_usd: f64,
        is_buy: bool,
    ) -> String {
        let action = if is_buy { "买入" } else { "卖出" };
        let grade_desc = wallet.grade.description();

        format!(
            "{}({}){}了 ${:.2} 的 {}，胜率 {:.1}%，总盈亏 ${:.2}",
            grade_desc,
            wallet.grade,
            action,
            amount_usd,
            token_symbol,
            wallet.stats.win_rate,
            wallet.stats.total_pnl
        )
    }

    /// 批量分析交易
    pub async fn analyze_transactions(&self, transactions: Vec<TransactionInput>) -> Vec<Signal> {
        let mut signals = Vec::new();

        for tx in transactions {
            if let Some(signal) = self
                .analyze_transaction(
                    &tx.wallet_address,
                    &tx.token_address,
                    &tx.token_symbol,
                    tx.chain,
                    tx.amount_usd,
                    tx.is_buy,
                )
                .await
            {
                signals.push(signal);
            }
        }

        signals
    }
}

/// 交易输入
#[derive(Debug, Clone)]
pub struct TransactionInput {
    pub wallet_address: String,
    pub token_address: String,
    pub token_symbol: String,
    pub chain: Chain,
    pub amount_usd: f64,
    pub is_buy: bool,
    pub tx_hash: Option<String>,
}
