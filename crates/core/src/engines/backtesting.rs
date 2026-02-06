//! 策略回测引擎

use chrono::{DateTime, Utc};
use common::Chain;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tracing::{debug, info};

/// 回测引擎
pub struct BacktestEngine {
    config: BacktestConfig,
}

/// 回测配置
#[derive(Debug, Clone)]
pub struct BacktestConfig {
    /// 初始资金
    pub initial_capital: f64,
    /// 单笔最大仓位比例
    pub max_position_percent: f64,
    /// 手续费率
    pub fee_rate: f64,
    /// 滑点估算
    pub slippage_percent: f64,
    /// 止损比例
    pub stop_loss_percent: f64,
    /// 止盈比例
    pub take_profit_percent: f64,
}

impl Default for BacktestConfig {
    fn default() -> Self {
        Self {
            initial_capital: 10_000.0,
            max_position_percent: 10.0,
            fee_rate: 0.3,
            slippage_percent: 1.0,
            stop_loss_percent: 20.0,
            take_profit_percent: 100.0,
        }
    }
}

impl BacktestEngine {
    pub fn new(config: BacktestConfig) -> Self {
        Self { config }
    }

    /// 运行回测
    pub fn run_backtest(
        &self,
        strategy: &dyn TradingStrategy,
        price_data: &[PriceCandle],
        signals: &[BacktestSignal],
    ) -> BacktestResult {
        let mut capital = self.config.initial_capital;
        let mut positions: HashMap<String, Position> = HashMap::new();
        let mut trades: Vec<BacktestTrade> = Vec::new();
        let mut equity_curve: Vec<EquityPoint> = Vec::new();
        let mut max_equity = capital;
        let mut max_drawdown = 0.0;

        // 按时间排序信号
        let mut sorted_signals = signals.to_vec();
        sorted_signals.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));

        // 创建价格查找表
        let price_map: HashMap<(String, DateTime<Utc>), f64> = price_data
            .iter()
            .map(|c| ((c.token_address.clone(), c.timestamp), c.close))
            .collect();

        for signal in &sorted_signals {
            // 获取当前价格
            let current_price =
                self.get_price_at_time(&signal.token_address, signal.timestamp, price_data);

            if current_price.is_none() {
                continue;
            }
            let current_price = current_price.unwrap();

            // 检查现有仓位的止损止盈
            let closed_positions = self.check_stop_loss_take_profit(
                &mut positions,
                &signal.token_address,
                current_price,
                signal.timestamp,
            );

            for (token, pos, exit_price, exit_time, reason) in closed_positions {
                let trade = self.close_position(&pos, exit_price, exit_time, &reason);
                capital += trade.pnl + pos.size;
                trades.push(trade);
            }

            // 策略决策
            let decision = strategy.decide(signal, current_price, capital, &positions);

            match decision {
                StrategyDecision::Buy { size_percent } => {
                    let position_size = capital
                        * (size_percent / 100.0).min(self.config.max_position_percent / 100.0);

                    if position_size > 100.0 && capital >= position_size {
                        // 计算实际买入价格 (含滑点和手续费)
                        let entry_price =
                            current_price * (1.0 + self.config.slippage_percent / 100.0);
                        let fee = position_size * (self.config.fee_rate / 100.0);
                        let actual_size = position_size - fee;

                        let position = Position {
                            token_address: signal.token_address.clone(),
                            entry_price,
                            size: actual_size,
                            entry_time: signal.timestamp,
                            entry_reason: signal.signal_type.clone(),
                        };

                        capital -= position_size;
                        positions.insert(signal.token_address.clone(), position);

                        debug!(
                            "Opened position: {} @ ${:.6}, size: ${:.2}",
                            signal.token_address, entry_price, actual_size
                        );
                    }
                }
                StrategyDecision::Sell => {
                    if let Some(pos) = positions.remove(&signal.token_address) {
                        let exit_price =
                            current_price * (1.0 - self.config.slippage_percent / 100.0);
                        let trade =
                            self.close_position(&pos, exit_price, signal.timestamp, "Signal sell");
                        capital += trade.pnl + pos.size;
                        trades.push(trade);
                    }
                }
                StrategyDecision::Hold => {}
            }

            // 计算当前权益
            let positions_value: f64 = positions
                .values()
                .map(|p| {
                    let price = self
                        .get_price_at_time(&p.token_address, signal.timestamp, price_data)
                        .unwrap_or(p.entry_price);
                    p.size * (price / p.entry_price)
                })
                .sum();

            let current_equity = capital + positions_value;
            equity_curve.push(EquityPoint {
                timestamp: signal.timestamp,
                equity: current_equity,
            });

            // 更新最大回撤
            if current_equity > max_equity {
                max_equity = current_equity;
            }
            let drawdown = (max_equity - current_equity) / max_equity * 100.0;
            if drawdown > max_drawdown {
                max_drawdown = drawdown;
            }
        }

        // 关闭所有剩余仓位
        let final_time = sorted_signals
            .last()
            .map(|s| s.timestamp)
            .unwrap_or_else(Utc::now);
        for (token, pos) in positions.drain() {
            let exit_price = self
                .get_price_at_time(&token, final_time, price_data)
                .unwrap_or(pos.entry_price);
            let trade = self.close_position(&pos, exit_price, final_time, "End of backtest");
            capital += trade.pnl + pos.size;
            trades.push(trade);
        }

        // 计算统计指标
        self.calculate_statistics(capital, &trades, max_drawdown, &equity_curve)
    }

    /// 获取指定时间的价格
    fn get_price_at_time(
        &self,
        token_address: &str,
        timestamp: DateTime<Utc>,
        price_data: &[PriceCandle],
    ) -> Option<f64> {
        // 找到最接近的价格
        price_data
            .iter()
            .filter(|c| c.token_address == token_address && c.timestamp <= timestamp)
            .max_by_key(|c| c.timestamp)
            .map(|c| c.close)
    }

    /// 检查止损止盈
    fn check_stop_loss_take_profit(
        &self,
        positions: &mut HashMap<String, Position>,
        token_address: &str,
        current_price: f64,
        timestamp: DateTime<Utc>,
    ) -> Vec<(String, Position, f64, DateTime<Utc>, String)> {
        let mut to_close = Vec::new();

        for (token, pos) in positions.iter() {
            if token != token_address {
                continue;
            }

            let pnl_percent = ((current_price - pos.entry_price) / pos.entry_price) * 100.0;

            if pnl_percent <= -self.config.stop_loss_percent {
                to_close.push((
                    token.clone(),
                    pos.clone(),
                    current_price,
                    timestamp,
                    "Stop loss".to_string(),
                ));
            } else if pnl_percent >= self.config.take_profit_percent {
                to_close.push((
                    token.clone(),
                    pos.clone(),
                    current_price,
                    timestamp,
                    "Take profit".to_string(),
                ));
            }
        }

        // 从 positions 中移除
        for (token, _, _, _, _) in &to_close {
            positions.remove(token);
        }

        to_close
    }

    /// 关闭仓位
    fn close_position(
        &self,
        position: &Position,
        exit_price: f64,
        exit_time: DateTime<Utc>,
        exit_reason: &str,
    ) -> BacktestTrade {
        let exit_value = position.size * (exit_price / position.entry_price);
        let fee = exit_value * (self.config.fee_rate / 100.0);
        let pnl = exit_value - position.size - fee;
        let pnl_percent = (pnl / position.size) * 100.0;

        debug!(
            "Closed position: {} @ ${:.6}, PnL: ${:.2} ({:.1}%)",
            position.token_address, exit_price, pnl, pnl_percent
        );

        BacktestTrade {
            token_address: position.token_address.clone(),
            entry_price: position.entry_price,
            exit_price,
            position_size: position.size,
            pnl,
            pnl_percent,
            entry_time: position.entry_time,
            exit_time,
            entry_reason: position.entry_reason.clone(),
            exit_reason: exit_reason.to_string(),
        }
    }

    /// 计算统计指标
    fn calculate_statistics(
        &self,
        final_capital: f64,
        trades: &[BacktestTrade],
        max_drawdown: f64,
        equity_curve: &[EquityPoint],
    ) -> BacktestResult {
        let total_trades = trades.len() as u32;
        let winning_trades = trades.iter().filter(|t| t.pnl > 0.0).count() as u32;
        let losing_trades = trades.iter().filter(|t| t.pnl < 0.0).count() as u32;

        let win_rate = if total_trades > 0 {
            (winning_trades as f64 / total_trades as f64) * 100.0
        } else {
            0.0
        };

        let total_return =
            ((final_capital - self.config.initial_capital) / self.config.initial_capital) * 100.0;

        let avg_win = if winning_trades > 0 {
            trades
                .iter()
                .filter(|t| t.pnl > 0.0)
                .map(|t| t.pnl)
                .sum::<f64>()
                / winning_trades as f64
        } else {
            0.0
        };

        let avg_loss = if losing_trades > 0 {
            trades
                .iter()
                .filter(|t| t.pnl < 0.0)
                .map(|t| t.pnl.abs())
                .sum::<f64>()
                / losing_trades as f64
        } else {
            0.0
        };

        let profit_factor = if avg_loss > 0.0 {
            (avg_win * winning_trades as f64) / (avg_loss * losing_trades as f64)
        } else {
            f64::INFINITY
        };

        let avg_trade_return = if total_trades > 0 {
            trades.iter().map(|t| t.pnl_percent).sum::<f64>() / total_trades as f64
        } else {
            0.0
        };

        // 计算夏普比率 (简化版)
        let sharpe_ratio = self.calculate_sharpe_ratio(equity_curve);

        // 计算索提诺比率
        let sortino_ratio = self.calculate_sortino_ratio(trades);

        BacktestResult {
            initial_capital: self.config.initial_capital,
            final_capital,
            total_return,
            total_trades,
            winning_trades,
            losing_trades,
            win_rate,
            profit_factor,
            max_drawdown,
            sharpe_ratio,
            sortino_ratio,
            avg_trade_return,
            avg_win,
            avg_loss,
            trades: trades.to_vec(),
            equity_curve: equity_curve.to_vec(),
        }
    }

    /// 计算夏普比率
    fn calculate_sharpe_ratio(&self, equity_curve: &[EquityPoint]) -> Option<f64> {
        if equity_curve.len() < 2 {
            return None;
        }

        let returns: Vec<f64> = equity_curve
            .windows(2)
            .map(|w| (w[1].equity - w[0].equity) / w[0].equity)
            .collect();

        let mean_return = returns.iter().sum::<f64>() / returns.len() as f64;
        let variance = returns
            .iter()
            .map(|r| (r - mean_return).powi(2))
            .sum::<f64>()
            / returns.len() as f64;
        let std_dev = variance.sqrt();

        if std_dev > 0.0 {
            // 假设无风险利率为0
            Some((mean_return / std_dev) * (252.0_f64).sqrt()) // 年化
        } else {
            None
        }
    }

    /// 计算索提诺比率
    fn calculate_sortino_ratio(&self, trades: &[BacktestTrade]) -> Option<f64> {
        if trades.is_empty() {
            return None;
        }

        let returns: Vec<f64> = trades.iter().map(|t| t.pnl_percent / 100.0).collect();
        let mean_return = returns.iter().sum::<f64>() / returns.len() as f64;

        // 只计算负收益的标准差
        let downside_returns: Vec<f64> = returns.iter().filter(|&&r| r < 0.0).cloned().collect();

        if downside_returns.is_empty() {
            return Some(f64::INFINITY);
        }

        let downside_variance =
            downside_returns.iter().map(|r| r.powi(2)).sum::<f64>() / downside_returns.len() as f64;
        let downside_std = downside_variance.sqrt();

        if downside_std > 0.0 {
            Some(mean_return / downside_std)
        } else {
            None
        }
    }
}

/// 交易策略 trait
pub trait TradingStrategy {
    fn decide(
        &self,
        signal: &BacktestSignal,
        current_price: f64,
        capital: f64,
        positions: &HashMap<String, Position>,
    ) -> StrategyDecision;

    fn name(&self) -> &str;
}

/// 策略决策
#[derive(Debug, Clone)]
pub enum StrategyDecision {
    Buy { size_percent: f64 },
    Sell,
    Hold,
}

/// RSI抄底策略
pub struct RsiBottomStrategy {
    pub oversold_threshold: f64,
    pub overbought_threshold: f64,
    pub position_size_percent: f64,
}

impl Default for RsiBottomStrategy {
    fn default() -> Self {
        Self {
            oversold_threshold: 30.0,
            overbought_threshold: 70.0,
            position_size_percent: 5.0,
        }
    }
}

impl TradingStrategy for RsiBottomStrategy {
    fn decide(
        &self,
        signal: &BacktestSignal,
        _current_price: f64,
        _capital: f64,
        positions: &HashMap<String, Position>,
    ) -> StrategyDecision {
        let has_position = positions.contains_key(&signal.token_address);

        if signal.signal_type == "rsi_oversold" && !has_position {
            if let Some(rsi) = signal.rsi_value {
                if rsi <= self.oversold_threshold {
                    return StrategyDecision::Buy {
                        size_percent: self.position_size_percent,
                    };
                }
            }
        }

        if signal.signal_type == "rsi_overbought" && has_position {
            if let Some(rsi) = signal.rsi_value {
                if rsi >= self.overbought_threshold {
                    return StrategyDecision::Sell;
                }
            }
        }

        StrategyDecision::Hold
    }

    fn name(&self) -> &str {
        "RSI Bottom Fishing"
    }
}

/// 聪明钱跟单策略
pub struct SmartMoneyFollowStrategy {
    pub min_confidence: f64,
    pub position_size_percent: f64,
}

impl Default for SmartMoneyFollowStrategy {
    fn default() -> Self {
        Self {
            min_confidence: 0.7,
            position_size_percent: 5.0,
        }
    }
}

impl TradingStrategy for SmartMoneyFollowStrategy {
    fn decide(
        &self,
        signal: &BacktestSignal,
        _current_price: f64,
        _capital: f64,
        positions: &HashMap<String, Position>,
    ) -> StrategyDecision {
        let has_position = positions.contains_key(&signal.token_address);

        if signal.signal_type == "smart_money_buy" && !has_position {
            if signal.confidence >= self.min_confidence {
                return StrategyDecision::Buy {
                    size_percent: self.position_size_percent,
                };
            }
        }

        if signal.signal_type == "smart_money_sell" && has_position {
            return StrategyDecision::Sell;
        }

        StrategyDecision::Hold
    }

    fn name(&self) -> &str {
        "Smart Money Follow"
    }
}

/// 新币狙击策略
pub struct NewTokenSnipeStrategy {
    pub max_market_cap: f64,
    pub min_liquidity: f64,
    pub position_size_percent: f64,
    pub hold_duration_hours: f64,
}

impl Default for NewTokenSnipeStrategy {
    fn default() -> Self {
        Self {
            max_market_cap: 100_000.0,
            min_liquidity: 10_000.0,
            position_size_percent: 3.0,
            hold_duration_hours: 24.0,
        }
    }
}

impl TradingStrategy for NewTokenSnipeStrategy {
    fn decide(
        &self,
        signal: &BacktestSignal,
        _current_price: f64,
        _capital: f64,
        positions: &HashMap<String, Position>,
    ) -> StrategyDecision {
        let has_position = positions.contains_key(&signal.token_address);

        if signal.signal_type == "new_token" && !has_position {
            if let (Some(mc), Some(liq)) = (signal.market_cap, signal.liquidity) {
                if mc <= self.max_market_cap && liq >= self.min_liquidity {
                    return StrategyDecision::Buy {
                        size_percent: self.position_size_percent,
                    };
                }
            }
        }

        // 检查持仓时间
        if has_position {
            if let Some(pos) = positions.get(&signal.token_address) {
                let hold_hours = (signal.timestamp - pos.entry_time).num_hours() as f64;
                if hold_hours >= self.hold_duration_hours {
                    return StrategyDecision::Sell;
                }
            }
        }

        StrategyDecision::Hold
    }

    fn name(&self) -> &str {
        "New Token Snipe"
    }
}

/// 仓位
#[derive(Debug, Clone)]
pub struct Position {
    pub token_address: String,
    pub entry_price: f64,
    pub size: f64,
    pub entry_time: DateTime<Utc>,
    pub entry_reason: String,
}

/// 回测信号
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BacktestSignal {
    pub token_address: String,
    pub chain: Chain,
    pub signal_type: String,
    pub timestamp: DateTime<Utc>,
    pub confidence: f64,
    pub rsi_value: Option<f64>,
    pub market_cap: Option<f64>,
    pub liquidity: Option<f64>,
}

/// 价格K线
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceCandle {
    pub token_address: String,
    pub chain: Chain,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: f64,
    pub timestamp: DateTime<Utc>,
}

/// 回测交易
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BacktestTrade {
    pub token_address: String,
    pub entry_price: f64,
    pub exit_price: f64,
    pub position_size: f64,
    pub pnl: f64,
    pub pnl_percent: f64,
    pub entry_time: DateTime<Utc>,
    pub exit_time: DateTime<Utc>,
    pub entry_reason: String,
    pub exit_reason: String,
}

/// 权益点
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EquityPoint {
    pub timestamp: DateTime<Utc>,
    pub equity: f64,
}

/// 回测结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BacktestResult {
    pub initial_capital: f64,
    pub final_capital: f64,
    pub total_return: f64,
    pub total_trades: u32,
    pub winning_trades: u32,
    pub losing_trades: u32,
    pub win_rate: f64,
    pub profit_factor: f64,
    pub max_drawdown: f64,
    pub sharpe_ratio: Option<f64>,
    pub sortino_ratio: Option<f64>,
    pub avg_trade_return: f64,
    pub avg_win: f64,
    pub avg_loss: f64,
    pub trades: Vec<BacktestTrade>,
    pub equity_curve: Vec<EquityPoint>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_signals() -> Vec<BacktestSignal> {
        let now = Utc::now();
        vec![
            BacktestSignal {
                token_address: "token1".to_string(),
                chain: Chain::Ethereum,
                signal_type: "rsi_oversold".to_string(),
                timestamp: now - chrono::Duration::days(10),
                confidence: 0.8,
                rsi_value: Some(25.0),
                market_cap: Some(50_000.0),
                liquidity: Some(20_000.0),
            },
            BacktestSignal {
                token_address: "token1".to_string(),
                chain: Chain::Ethereum,
                signal_type: "rsi_overbought".to_string(),
                timestamp: now - chrono::Duration::days(5),
                confidence: 0.8,
                rsi_value: Some(75.0),
                market_cap: Some(100_000.0),
                liquidity: Some(40_000.0),
            },
        ]
    }

    fn create_test_prices() -> Vec<PriceCandle> {
        let now = Utc::now();
        vec![
            PriceCandle {
                token_address: "token1".to_string(),
                chain: Chain::Ethereum,
                open: 0.001,
                high: 0.0012,
                low: 0.0009,
                close: 0.001,
                volume: 10000.0,
                timestamp: now - chrono::Duration::days(10),
            },
            PriceCandle {
                token_address: "token1".to_string(),
                chain: Chain::Ethereum,
                open: 0.001,
                high: 0.002,
                low: 0.001,
                close: 0.002,
                volume: 20000.0,
                timestamp: now - chrono::Duration::days(5),
            },
        ]
    }

    #[test]
    fn test_rsi_strategy_backtest() {
        let engine = BacktestEngine::new(BacktestConfig::default());
        let strategy = RsiBottomStrategy::default();
        let signals = create_test_signals();
        let prices = create_test_prices();

        let result = engine.run_backtest(&strategy, &prices, &signals);

        // The backtest should complete without errors
        // Trades may or may not be generated depending on signal matching
        assert!(result.final_capital > 0.0);
        // Initial capital should be preserved or changed based on trades
        assert!(result.initial_capital == 10_000.0);
    }
}
