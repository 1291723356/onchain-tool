//! 信号处理引擎 - 将扫描事件转换为投资信号

use crate::algorithms::{TokenRiskAlgorithm, TokenRiskAnalysis};
use crate::scanner::ScanEvent;
use crate::services::DataAggregator;
use common::{Chain, Signal, SignalStrength, SignalType};
use db::Repository;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::{broadcast, RwLock};
use tracing::{debug, error, info};

/// 信号处理引擎
pub struct SignalProcessor {
    data_aggregator: Arc<DataAggregator>,
    repo: Arc<Repository>,
    risk_algo: TokenRiskAlgorithm,
    /// 信号输出通道
    signal_tx: broadcast::Sender<Signal>,
    /// 配置
    config: SignalProcessorConfig,
    /// 代币风险缓存
    risk_cache: Arc<RwLock<HashMap<String, CachedRisk>>>,
    /// 最近处理的事件 (去重)
    recent_events: Arc<RwLock<HashMap<String, Instant>>>,
}

/// 缓存的风险评估
struct CachedRisk {
    score: f64,
    level: common::RiskLevel,
    cached_at: Instant,
}

/// 信号处理器配置
#[derive(Debug, Clone)]
pub struct SignalProcessorConfig {
    /// 最大风险评分 (超过则不生成信号)
    pub max_risk_score: f64,
    /// 最小信号强度
    pub min_signal_strength: f64,
    /// 风险缓存时间 (秒)
    pub risk_cache_ttl_secs: u64,
    /// 事件去重时间窗口 (秒)
    pub dedup_window_secs: u64,
    /// 是否启用 AI 分析
    pub enable_ai_analysis: bool,
    /// 多聪明钱买入的强度加成
    pub multi_buy_strength_bonus: f64,
    /// 新币早期买入的强度加成
    pub early_buy_strength_bonus: f64,
}

impl Default for SignalProcessorConfig {
    fn default() -> Self {
        Self {
            max_risk_score: 70.0,
            min_signal_strength: 40.0,
            risk_cache_ttl_secs: 300,
            dedup_window_secs: 60,
            enable_ai_analysis: true,
            multi_buy_strength_bonus: 20.0,
            early_buy_strength_bonus: 15.0,
        }
    }
}

impl SignalProcessor {
    pub fn new(
        data_aggregator: Arc<DataAggregator>,
        repo: Arc<Repository>,
        config: SignalProcessorConfig,
    ) -> (Self, broadcast::Receiver<Signal>) {
        let (signal_tx, signal_rx) = broadcast::channel(1000);

        let processor = Self {
            data_aggregator,
            repo,
            risk_algo: TokenRiskAlgorithm::new(),
            signal_tx,
            config,
            risk_cache: Arc::new(RwLock::new(HashMap::new())),
            recent_events: Arc::new(RwLock::new(HashMap::new())),
        };

        (processor, signal_rx)
    }

    /// 订阅信号
    pub fn subscribe(&self) -> broadcast::Receiver<Signal> {
        self.signal_tx.subscribe()
    }

    /// 处理扫描事件
    pub async fn process_event(&self, event: ScanEvent) -> Option<Signal> {
        // 去重检查
        let event_key = self.get_event_key(&event);
        if self.is_duplicate(&event_key).await {
            debug!("Duplicate event ignored: {}", event_key);
            return None;
        }

        // 根据事件类型处理
        let signal = match event {
            ScanEvent::SmartMoneyTrade {
                chain,
                wallet_address,
                wallet_grade,
                token_address,
                token_symbol,
                is_buy,
                amount_usd,
                tx_hash,
                ..
            } => {
                self.process_smart_money_trade(
                    chain,
                    &wallet_address,
                    &wallet_grade,
                    &token_address,
                    &token_symbol,
                    is_buy,
                    amount_usd,
                    &tx_hash,
                )
                .await
            }

            ScanEvent::LargeTransaction {
                chain,
                token_address,
                token_symbol,
                is_buy,
                amount_usd,
                tx_hash,
                ..
            } => {
                self.process_large_transaction(
                    chain,
                    &token_address,
                    &token_symbol,
                    is_buy,
                    amount_usd,
                    &tx_hash,
                )
                .await
            }

            ScanEvent::NewPairCreated {
                chain,
                token_address,
                pair_address,
                dex,
                initial_liquidity,
                tx_hash,
                ..
            } => {
                self.process_new_pair(
                    chain,
                    &token_address,
                    &pair_address,
                    &dex,
                    initial_liquidity,
                    &tx_hash,
                )
                .await
            }

            ScanEvent::SmartMoneyEarlyBuy {
                chain,
                wallet_address,
                wallet_grade,
                token_address,
                token_symbol,
                token_age_minutes,
                amount_usd,
                tx_hash,
            } => {
                self.process_early_buy(
                    chain,
                    &wallet_address,
                    &wallet_grade,
                    &token_address,
                    &token_symbol,
                    token_age_minutes,
                    amount_usd,
                    &tx_hash,
                )
                .await
            }

            ScanEvent::MultipleSmartMoneyBuy {
                chain,
                token_address,
                token_symbol,
                smart_money_count,
                total_amount_usd,
                wallets,
            } => {
                self.process_multi_buy(
                    chain,
                    &token_address,
                    &token_symbol,
                    smart_money_count,
                    total_amount_usd,
                    &wallets,
                )
                .await
            }

            ScanEvent::AbnormalFlow {
                chain,
                token_address,
                token_symbol,
                flow_type,
                amount_usd,
                description,
            } => {
                self.process_abnormal_flow(
                    chain,
                    &token_address,
                    &token_symbol,
                    &flow_type,
                    amount_usd,
                    &description,
                )
                .await
            }

            _ => None,
        };

        // 如果生成了信号，保存并广播
        if let Some(ref signal) = signal {
            // 记录事件
            self.mark_processed(&event_key).await;

            // 保存到数据库
            if let Err(e) = self.repo.save_signal(signal).await {
                error!("Failed to save signal: {}", e);
            }

            // 广播信号
            let _ = self.signal_tx.send(signal.clone());

            info!(
                "Generated signal: {:?} for {} on {}",
                signal.signal_type, signal.token_symbol, signal.chain
            );
        }

        signal
    }

    /// 处理聪明钱交易
    async fn process_smart_money_trade(
        &self,
        chain: Chain,
        wallet_address: &str,
        wallet_grade: &str,
        token_address: &str,
        token_symbol: &str,
        is_buy: bool,
        amount_usd: f64,
        tx_hash: &str,
    ) -> Option<Signal> {
        // 检查代币风险
        let risk = self.get_token_risk(token_address, chain).await;
        if risk.0 > self.config.max_risk_score {
            debug!("Token {} risk too high: {:.1}", token_symbol, risk.0);
            return None;
        }

        // 计算信号强度
        let mut strength = self.calculate_base_strength(wallet_grade, amount_usd);

        // 根据风险调整强度
        strength *= (100.0 - risk.0) / 100.0;

        if strength < self.config.min_signal_strength {
            return None;
        }

        let signal_type = if is_buy {
            SignalType::SmartMoneyBuy
        } else {
            SignalType::SmartMoneySell
        };

        let description = format!(
            "{}({}) {} ${:.0} {}，风险评分 {:.0}",
            wallet_grade,
            &wallet_address[..8],
            if is_buy { "买入" } else { "卖出" },
            amount_usd,
            token_symbol,
            risk.0
        );

        let mut signal = Signal::new(
            signal_type,
            chain,
            token_address.to_string(),
            token_symbol.to_string(),
            description,
        );
        signal.wallet_address = Some(wallet_address.to_string());
        signal.wallet_grade = Some(wallet_grade.to_string());
        signal.tx_hash = Some(tx_hash.to_string());
        signal.amount_usd = amount_usd;
        signal.confidence = strength;
        signal.strength = SignalStrength::from_score(strength);

        Some(signal)
    }

    /// 处理大额交易
    async fn process_large_transaction(
        &self,
        chain: Chain,
        token_address: &str,
        token_symbol: &str,
        is_buy: bool,
        amount_usd: f64,
        tx_hash: &str,
    ) -> Option<Signal> {
        // 检查代币风险
        let risk = self.get_token_risk(token_address, chain).await;
        if risk.0 > self.config.max_risk_score {
            return None;
        }

        // 大额交易的强度基于金额
        let strength = match amount_usd {
            a if a >= 100_000.0 => 80.0,
            a if a >= 50_000.0 => 65.0,
            a if a >= 20_000.0 => 50.0,
            _ => 40.0,
        };

        let description = format!(
            "大额{} ${:.0} {}，风险评分 {:.0}",
            if is_buy { "买入" } else { "卖出" },
            amount_usd,
            token_symbol,
            risk.0
        );

        let mut signal = Signal::new(
            SignalType::LargeTransaction,
            chain,
            token_address.to_string(),
            token_symbol.to_string(),
            description,
        );
        signal.tx_hash = Some(tx_hash.to_string());
        signal.amount_usd = amount_usd;
        signal.confidence = strength;
        signal.strength = SignalStrength::from_score(strength);

        Some(signal)
    }

    /// 处理新交易对
    async fn process_new_pair(
        &self,
        chain: Chain,
        token_address: &str,
        _pair_address: &str,
        dex: &str,
        initial_liquidity: f64,
        tx_hash: &str,
    ) -> Option<Signal> {
        // 新币默认高风险，但仍然通知
        let description = format!("新代币上线 {} - 初始流动性 ${:.0}", dex, initial_liquidity);

        let strength = if initial_liquidity >= 50_000.0 {
            50.0
        } else if initial_liquidity >= 10_000.0 {
            40.0
        } else {
            30.0
        };

        let mut signal = Signal::new(
            SignalType::NewTokenEarlyBuy,
            chain,
            token_address.to_string(),
            "NEW".to_string(),
            description,
        );
        signal.tx_hash = Some(tx_hash.to_string());
        signal.amount_usd = initial_liquidity;
        signal.confidence = strength;
        signal.strength = SignalStrength::from_score(strength);

        Some(signal)
    }

    /// 处理聪明钱早期买入
    async fn process_early_buy(
        &self,
        chain: Chain,
        wallet_address: &str,
        wallet_grade: &str,
        token_address: &str,
        token_symbol: &str,
        token_age_minutes: u64,
        amount_usd: f64,
        tx_hash: &str,
    ) -> Option<Signal> {
        // 早期买入是强信号
        let mut strength = self.calculate_base_strength(wallet_grade, amount_usd);
        strength += self.config.early_buy_strength_bonus;

        // 越早买入，信号越强
        if token_age_minutes < 5 {
            strength += 10.0;
        } else if token_age_minutes < 15 {
            strength += 5.0;
        }

        strength = strength.min(100.0);

        let description = format!(
            "{}({}) 在代币上线 {} 分钟内买入 ${:.0} {}",
            wallet_grade,
            &wallet_address[..8],
            token_age_minutes,
            amount_usd,
            token_symbol
        );

        let mut signal = Signal::new(
            SignalType::NewTokenEarlyBuy,
            chain,
            token_address.to_string(),
            token_symbol.to_string(),
            description,
        );
        signal.wallet_address = Some(wallet_address.to_string());
        signal.wallet_grade = Some(wallet_grade.to_string());
        signal.tx_hash = Some(tx_hash.to_string());
        signal.amount_usd = amount_usd;
        signal.confidence = strength;
        signal.strength = SignalStrength::from_score(strength);

        Some(signal)
    }

    /// 处理多聪明钱买入 (最强信号)
    async fn process_multi_buy(
        &self,
        chain: Chain,
        token_address: &str,
        token_symbol: &str,
        smart_money_count: u32,
        total_amount_usd: f64,
        wallets: &[String],
    ) -> Option<Signal> {
        // 检查代币风险
        let risk = self.get_token_risk(token_address, chain).await;
        if risk.0 > self.config.max_risk_score {
            return None;
        }

        // 多聪明钱买入是最强信号
        let mut strength = 70.0;
        strength += (smart_money_count as f64 - 3.0) * 5.0; // 每多一个聪明钱 +5
        strength += self.config.multi_buy_strength_bonus;
        strength = strength.min(100.0);

        let description = format!(
            "{} 个聪明钱在短时间内买入 {}，总金额 ${:.0}，风险评分 {:.0}",
            smart_money_count, token_symbol, total_amount_usd, risk.0
        );

        let mut signal = Signal::new(
            SignalType::SmartMoneyBuy,
            chain,
            token_address.to_string(),
            token_symbol.to_string(),
            description,
        );
        signal.amount_usd = total_amount_usd;
        signal.confidence = strength;
        signal.strength = SignalStrength::VeryStrong;

        // 添加 AI 分析说明
        let ai_note = format!(
            "多聪明钱共识信号：{} 个高质量地址同时买入，这是非常强的看涨信号。参与地址：{}",
            smart_money_count,
            wallets
                .iter()
                .take(3)
                .map(|w| &w[..8])
                .collect::<Vec<_>>()
                .join(", ")
        );
        signal.ai_analysis = Some(ai_note);

        Some(signal)
    }

    /// 处理异常资金流
    async fn process_abnormal_flow(
        &self,
        chain: Chain,
        token_address: &str,
        token_symbol: &str,
        _flow_type: &str,
        amount_usd: f64,
        description: &str,
    ) -> Option<Signal> {
        let strength = 50.0;

        let mut signal = Signal::new(
            SignalType::AbnormalFlow,
            chain,
            token_address.to_string(),
            token_symbol.to_string(),
            description.to_string(),
        );
        signal.amount_usd = amount_usd;
        signal.confidence = strength;
        signal.strength = SignalStrength::from_score(strength);

        Some(signal)
    }

    /// 获取代币风险评分 (带缓存)
    async fn get_token_risk(&self, token_address: &str, chain: Chain) -> (f64, common::RiskLevel) {
        let key = format!("{}:{}", chain, token_address.to_lowercase());

        // 检查缓存
        {
            let cache = self.risk_cache.read().await;
            if let Some(cached) = cache.get(&key) {
                if cached.cached_at.elapsed() < Duration::from_secs(self.config.risk_cache_ttl_secs)
                {
                    return (cached.score, cached.level);
                }
            }
        }

        // 获取代币信息并计算风险 (使用 DataAggregator)
        let (score, level) = match self
            .data_aggregator
            .get_token_info(token_address, chain)
            .await
        {
            Ok((token, _source)) => {
                // 简化的风险分析
                let analysis = TokenRiskAnalysis {
                    liquidity_usd: token.market_cap * 0.1, // 估算
                    top10_holder_percent: 50.0,            // 默认值
                    top1_holder_percent: 15.0,
                    is_verified: true,
                    token_age_hours: 24.0,
                    ..Default::default()
                };
                let (score, _) = self.risk_algo.calculate_risk_score(&token, &analysis);
                (score, common::RiskLevel::from_score(score))
            }
            Err(_) => (50.0, common::RiskLevel::Medium), // 默认中等风险
        };

        // 更新缓存
        {
            let mut cache = self.risk_cache.write().await;
            cache.insert(
                key,
                CachedRisk {
                    score,
                    level,
                    cached_at: Instant::now(),
                },
            );
        }

        (score, level)
    }

    /// 计算基础信号强度
    fn calculate_base_strength(&self, wallet_grade: &str, amount_usd: f64) -> f64 {
        // 基于钱包等级
        let grade_score = match wallet_grade {
            "S" => 40.0,
            "A" => 30.0,
            "B" => 20.0,
            "C" => 10.0,
            _ => 5.0,
        };

        // 基于金额
        let amount_score = match amount_usd {
            a if a >= 50_000.0 => 30.0,
            a if a >= 20_000.0 => 25.0,
            a if a >= 10_000.0 => 20.0,
            a if a >= 5_000.0 => 15.0,
            _ => 10.0,
        };

        grade_score + amount_score
    }

    /// 获取事件唯一键
    fn get_event_key(&self, event: &ScanEvent) -> String {
        match event {
            ScanEvent::SmartMoneyTrade { tx_hash, .. } => format!("sm:{}", tx_hash),
            ScanEvent::LargeTransaction { tx_hash, .. } => format!("lt:{}", tx_hash),
            ScanEvent::NewPairCreated { tx_hash, .. } => format!("np:{}", tx_hash),
            ScanEvent::SmartMoneyEarlyBuy { tx_hash, .. } => format!("eb:{}", tx_hash),
            ScanEvent::MultipleSmartMoneyBuy {
                token_address,
                smart_money_count,
                ..
            } => format!("mb:{}:{}", token_address, smart_money_count),
            ScanEvent::AbnormalFlow {
                token_address,
                flow_type,
                ..
            } => format!("af:{}:{}", token_address, flow_type),
            _ => "unknown".to_string(),
        }
    }

    /// 检查是否是重复事件
    async fn is_duplicate(&self, key: &str) -> bool {
        let recent = self.recent_events.read().await;
        if let Some(time) = recent.get(key) {
            time.elapsed() < Duration::from_secs(self.config.dedup_window_secs)
        } else {
            false
        }
    }

    /// 标记事件已处理
    async fn mark_processed(&self, key: &str) {
        let mut recent = self.recent_events.write().await;
        recent.insert(key.to_string(), Instant::now());

        // 清理过期记录
        let cutoff = Instant::now() - Duration::from_secs(self.config.dedup_window_secs * 2);
        recent.retain(|_, v| *v > cutoff);
    }

    /// 清理缓存
    pub async fn cleanup_cache(&self) {
        // 清理风险缓存
        let mut risk_cache = self.risk_cache.write().await;
        let cutoff = Instant::now() - Duration::from_secs(self.config.risk_cache_ttl_secs);
        risk_cache.retain(|_, v| v.cached_at > cutoff);

        // 清理事件记录
        let mut recent = self.recent_events.write().await;
        let event_cutoff = Instant::now() - Duration::from_secs(self.config.dedup_window_secs * 2);
        recent.retain(|_, v| *v > event_cutoff);
    }
}
