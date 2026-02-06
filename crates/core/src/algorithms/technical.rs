//! RSI 技术指标计算模块

use serde::{Deserialize, Serialize};

/// RSI 信号类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RsiSignal {
    /// 超买 (RSI > 70)
    Overbought,
    /// 超卖 (RSI < 30)
    Oversold,
    /// 中性
    Neutral,
}

impl RsiSignal {
    pub fn display_name(&self) -> &'static str {
        match self {
            RsiSignal::Overbought => "超买",
            RsiSignal::Oversold => "超卖",
            RsiSignal::Neutral => "中性",
        }
    }
}

/// RSI 计算结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RsiResult {
    /// RSI 值 (0-100)
    pub value: f64,
    /// RSI 信号
    pub signal: RsiSignal,
    /// 计算周期
    pub period: usize,
}

/// 技术信号结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TechnicalSignalResult {
    /// RSI 结果
    pub rsi: RsiResult,
    /// 成交量变化百分比
    pub volume_change: f64,
    /// 价格变化百分比
    pub price_change: f64,
    /// 是否为阳线 (收盘价 > 开盘价)
    pub is_bullish: bool,
    /// 组合信号类型
    pub combined_signal: Option<CombinedSignal>,
    /// 信号强度 (0-100)
    pub strength: f64,
}

/// 组合信号类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CombinedSignal {
    /// RSI 超卖 + 成交量增加 + 阳线 = 强买入
    RsiVolumeBuy,
    /// RSI 超买 + 成交量减少 = 潜在顶部
    RsiVolumeSell,
}

impl CombinedSignal {
    pub fn display_name(&self) -> &'static str {
        match self {
            CombinedSignal::RsiVolumeBuy => "RSI+成交量买入",
            CombinedSignal::RsiVolumeSell => "RSI+成交量卖出",
        }
    }
}

/// 价格数据点
#[derive(Debug, Clone)]
pub struct PricePoint {
    pub price: f64,
    pub volume: f64,
    pub open: f64,
    pub close: f64,
    pub high: f64,
    pub low: f64,
}

/// RSI 计算器
pub struct RsiCalculator {
    /// 计算周期 (默认14)
    pub period: usize,
    /// 超买阈值 (默认70)
    pub overbought_threshold: f64,
    /// 超卖阈值 (默认30)
    pub oversold_threshold: f64,
}

impl Default for RsiCalculator {
    fn default() -> Self {
        Self {
            period: 14,
            overbought_threshold: 70.0,
            oversold_threshold: 30.0,
        }
    }
}

impl RsiCalculator {
    pub fn new(period: usize) -> Self {
        Self {
            period,
            ..Default::default()
        }
    }

    pub fn with_thresholds(mut self, overbought: f64, oversold: f64) -> Self {
        self.overbought_threshold = overbought;
        self.oversold_threshold = oversold;
        self
    }

    /// 计算 RSI 值
    ///
    /// RSI = 100 - (100 / (1 + RS))
    /// RS = 平均上涨幅度 / 平均下跌幅度
    pub fn calculate(&self, prices: &[f64]) -> Option<RsiResult> {
        if prices.len() < self.period + 1 {
            return None;
        }

        // 计算价格变化
        let changes: Vec<f64> = prices.windows(2).map(|w| w[1] - w[0]).collect();

        if changes.len() < self.period {
            return None;
        }

        // 分离上涨和下跌
        let mut gains: Vec<f64> = Vec::new();
        let mut losses: Vec<f64> = Vec::new();

        for change in &changes {
            if *change > 0.0 {
                gains.push(*change);
                losses.push(0.0);
            } else {
                gains.push(0.0);
                losses.push(change.abs());
            }
        }

        // 计算初始平均值 (使用 SMA)
        let initial_avg_gain: f64 = gains[..self.period].iter().sum::<f64>() / self.period as f64;
        let initial_avg_loss: f64 = losses[..self.period].iter().sum::<f64>() / self.period as f64;

        // 使用 EMA 平滑计算后续值
        let mut avg_gain = initial_avg_gain;
        let mut avg_loss = initial_avg_loss;

        for i in self.period..gains.len() {
            avg_gain = (avg_gain * (self.period - 1) as f64 + gains[i]) / self.period as f64;
            avg_loss = (avg_loss * (self.period - 1) as f64 + losses[i]) / self.period as f64;
        }

        // 计算 RSI
        let rsi = if avg_loss == 0.0 {
            100.0
        } else {
            let rs = avg_gain / avg_loss;
            100.0 - (100.0 / (1.0 + rs))
        };

        // 确定信号
        let signal = if rsi > self.overbought_threshold {
            RsiSignal::Overbought
        } else if rsi < self.oversold_threshold {
            RsiSignal::Oversold
        } else {
            RsiSignal::Neutral
        };

        Some(RsiResult {
            value: rsi,
            signal,
            period: self.period,
        })
    }

    /// 计算技术信号 (RSI + 成交量)
    pub fn calculate_technical_signal(&self, data: &[PricePoint]) -> Option<TechnicalSignalResult> {
        if data.len() < self.period + 2 {
            return None;
        }

        // 提取收盘价计算 RSI
        let prices: Vec<f64> = data.iter().map(|p| p.close).collect();
        let rsi = self.calculate(&prices)?;

        // 计算成交量变化
        let recent_volume: f64 = data[data.len() - 5..].iter().map(|p| p.volume).sum::<f64>() / 5.0;
        let prev_volume: f64 = data[data.len() - 10..data.len() - 5]
            .iter()
            .map(|p| p.volume)
            .sum::<f64>()
            / 5.0;

        let volume_change = if prev_volume > 0.0 {
            ((recent_volume - prev_volume) / prev_volume) * 100.0
        } else {
            0.0
        };

        // 计算价格变化
        let current_price = data.last()?.close;
        let prev_price = data[data.len() - 2].close;
        let price_change = if prev_price > 0.0 {
            ((current_price - prev_price) / prev_price) * 100.0
        } else {
            0.0
        };

        // 判断是否为阳线
        let last_point = data.last()?;
        let is_bullish = last_point.close > last_point.open;

        // 判断组合信号
        let combined_signal = self.detect_combined_signal(&rsi, volume_change, is_bullish);

        // 计算信号强度
        let strength = self.calculate_signal_strength(&rsi, volume_change, is_bullish);

        Some(TechnicalSignalResult {
            rsi,
            volume_change,
            price_change,
            is_bullish,
            combined_signal,
            strength,
        })
    }

    /// 检测组合信号
    fn detect_combined_signal(
        &self,
        rsi: &RsiResult,
        volume_change: f64,
        is_bullish: bool,
    ) -> Option<CombinedSignal> {
        // RSI 超卖 + 成交量增加 + 阳线 = 强买入信号
        if rsi.signal == RsiSignal::Oversold && volume_change > 10.0 && is_bullish {
            return Some(CombinedSignal::RsiVolumeBuy);
        }

        // RSI 超买 + 成交量减少 = 潜在顶部信号
        if rsi.signal == RsiSignal::Overbought && volume_change < -10.0 {
            return Some(CombinedSignal::RsiVolumeSell);
        }

        None
    }

    /// 计算信号强度
    fn calculate_signal_strength(
        &self,
        rsi: &RsiResult,
        volume_change: f64,
        is_bullish: bool,
    ) -> f64 {
        let mut strength = 0.0;

        // RSI 极端值增加强度
        if rsi.value < 20.0 || rsi.value > 80.0 {
            strength += 40.0;
        } else if rsi.value < 30.0 || rsi.value > 70.0 {
            strength += 25.0;
        }

        // 成交量变化增加强度
        let volume_factor = (volume_change.abs() / 50.0).min(1.0) * 30.0;
        strength += volume_factor;

        // 价格方向与 RSI 信号一致增加强度
        match rsi.signal {
            RsiSignal::Oversold if is_bullish => strength += 20.0,
            RsiSignal::Overbought if !is_bullish => strength += 20.0,
            _ => {}
        }

        // 组合信号额外加分
        if self
            .detect_combined_signal(rsi, volume_change, is_bullish)
            .is_some()
        {
            strength += 10.0;
        }

        strength.min(100.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rsi_calculation() {
        let calculator = RsiCalculator::default();

        // 模拟上涨趋势的价格数据
        let prices: Vec<f64> = (0..20).map(|i| 100.0 + i as f64 * 2.0).collect();

        let result = calculator.calculate(&prices);
        assert!(result.is_some());

        let rsi = result.unwrap();
        assert!(rsi.value > 70.0, "上涨趋势应该产生高 RSI");
        assert_eq!(rsi.signal, RsiSignal::Overbought);
    }

    #[test]
    fn test_rsi_oversold() {
        let calculator = RsiCalculator::default();

        // 模拟下跌趋势的价格数据
        let prices: Vec<f64> = (0..20).map(|i| 100.0 - i as f64 * 2.0).collect();

        let result = calculator.calculate(&prices);
        assert!(result.is_some());

        let rsi = result.unwrap();
        assert!(rsi.value < 30.0, "下跌趋势应该产生低 RSI");
        assert_eq!(rsi.signal, RsiSignal::Oversold);
    }

    #[test]
    fn test_insufficient_data() {
        let calculator = RsiCalculator::default();
        let prices: Vec<f64> = vec![100.0, 101.0, 102.0];

        let result = calculator.calculate(&prices);
        assert!(result.is_none(), "数据不足应返回 None");
    }

    #[test]
    fn test_custom_thresholds() {
        let calculator = RsiCalculator::new(14).with_thresholds(80.0, 20.0);

        assert_eq!(calculator.overbought_threshold, 80.0);
        assert_eq!(calculator.oversold_threshold, 20.0);
    }

    #[test]
    fn test_combined_signal_buy() {
        let calculator = RsiCalculator::default();

        let rsi = RsiResult {
            value: 25.0,
            signal: RsiSignal::Oversold,
            period: 14,
        };

        let signal = calculator.detect_combined_signal(&rsi, 20.0, true);
        assert_eq!(signal, Some(CombinedSignal::RsiVolumeBuy));
    }

    #[test]
    fn test_combined_signal_sell() {
        let calculator = RsiCalculator::default();

        let rsi = RsiResult {
            value: 75.0,
            signal: RsiSignal::Overbought,
            period: 14,
        };

        let signal = calculator.detect_combined_signal(&rsi, -20.0, false);
        assert_eq!(signal, Some(CombinedSignal::RsiVolumeSell));
    }
}
