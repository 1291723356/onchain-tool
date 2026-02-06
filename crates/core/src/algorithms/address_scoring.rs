//! 地址评分算法

use common::{AddressGrade, WalletAddress, WalletStats};

/// 地址评分算法
pub struct AddressScoringAlgorithm {
    /// 胜率权重
    pub win_rate_weight: f64,
    /// 盈亏权重
    pub pnl_weight: f64,
    /// 交易频率权重
    pub frequency_weight: f64,
    /// 持仓时间权重
    pub holding_time_weight: f64,
    /// 稳定性权重
    pub stability_weight: f64,
}

impl Default for AddressScoringAlgorithm {
    fn default() -> Self {
        Self {
            win_rate_weight: 0.30,
            pnl_weight: 0.25,
            frequency_weight: 0.15,
            holding_time_weight: 0.15,
            stability_weight: 0.15,
        }
    }
}

impl AddressScoringAlgorithm {
    pub fn new() -> Self {
        Self::default()
    }

    /// 计算地址综合评分
    pub fn calculate_score(&self, stats: &WalletStats) -> f64 {
        let win_rate_score = self.calculate_win_rate_score(stats.win_rate);
        let pnl_score = self.calculate_pnl_score(stats.total_pnl, stats.realized_pnl);
        let frequency_score = self.calculate_frequency_score(stats.total_trades);
        let holding_time_score = self.calculate_holding_time_score(stats.avg_holding_time);
        let stability_score =
            self.calculate_stability_score(stats.max_profit, stats.max_loss, stats.total_pnl);

        let total_score = win_rate_score * self.win_rate_weight
            + pnl_score * self.pnl_weight
            + frequency_score * self.frequency_weight
            + holding_time_score * self.holding_time_weight
            + stability_score * self.stability_weight;

        // 确保分数在 0-100 范围内
        total_score.clamp(0.0, 100.0)
    }

    /// 计算胜率得分 (0-100)
    fn calculate_win_rate_score(&self, win_rate: f64) -> f64 {
        // 胜率 50% 以下得分较低，50% 以上线性增长
        if win_rate < 30.0 {
            win_rate * 0.5
        } else if win_rate < 50.0 {
            15.0 + (win_rate - 30.0) * 1.0
        } else if win_rate < 70.0 {
            35.0 + (win_rate - 50.0) * 2.0
        } else {
            75.0 + (win_rate - 70.0) * 0.83
        }
    }

    /// 计算盈亏得分 (0-100)
    fn calculate_pnl_score(&self, total_pnl: f64, realized_pnl: f64) -> f64 {
        // 基于总盈亏和已实现盈亏计算
        let pnl = total_pnl.max(realized_pnl);

        if pnl <= 0.0 {
            // 亏损情况
            (50.0 + pnl / 1000.0).max(0.0)
        } else if pnl < 10_000.0 {
            50.0 + (pnl / 10_000.0) * 20.0
        } else if pnl < 100_000.0 {
            70.0 + ((pnl - 10_000.0) / 90_000.0) * 20.0
        } else {
            90.0 + ((pnl - 100_000.0) / 900_000.0).min(1.0) * 10.0
        }
    }

    /// 计算交易频率得分 (0-100)
    fn calculate_frequency_score(&self, total_trades: u64) -> f64 {
        // 交易次数越多，经验越丰富
        match total_trades {
            0..=10 => total_trades as f64 * 3.0,
            11..=50 => 30.0 + (total_trades - 10) as f64 * 1.0,
            51..=200 => 70.0 + (total_trades - 50) as f64 * 0.15,
            _ => 92.5 + ((total_trades - 200) as f64 * 0.01).min(7.5),
        }
    }

    /// 计算持仓时间得分 (0-100)
    fn calculate_holding_time_score(&self, avg_holding_hours: f64) -> f64 {
        // 适中的持仓时间得分最高 (4-48小时)
        if avg_holding_hours < 1.0 {
            // 过短，可能是机器人
            avg_holding_hours * 30.0
        } else if avg_holding_hours < 4.0 {
            30.0 + (avg_holding_hours - 1.0) * 15.0
        } else if avg_holding_hours <= 48.0 {
            // 最佳区间
            75.0 + ((48.0 - (avg_holding_hours - 4.0).abs()) / 44.0) * 25.0
        } else if avg_holding_hours <= 168.0 {
            // 一周内
            75.0 - ((avg_holding_hours - 48.0) / 120.0) * 25.0
        } else {
            // 过长
            50.0 - ((avg_holding_hours - 168.0) / 500.0).min(1.0) * 30.0
        }
    }

    /// 计算稳定性得分 (0-100)
    fn calculate_stability_score(&self, max_profit: f64, max_loss: f64, total_pnl: f64) -> f64 {
        if total_pnl == 0.0 {
            return 50.0;
        }

        // 计算盈亏比
        let profit_loss_ratio = if max_loss.abs() > 0.0 {
            max_profit / max_loss.abs()
        } else {
            max_profit / 1.0
        };

        // 盈亏比越高越好
        let ratio_score = match profit_loss_ratio {
            r if r < 0.5 => r * 40.0,
            r if r < 1.0 => 20.0 + (r - 0.5) * 40.0,
            r if r < 2.0 => 40.0 + (r - 1.0) * 30.0,
            r if r < 5.0 => 70.0 + (r - 2.0) * 8.0,
            _ => 94.0 + (profit_loss_ratio - 5.0).min(1.0) * 6.0,
        };

        ratio_score.clamp(0.0, 100.0)
    }

    /// 计算并更新地址评分
    pub fn score_address(&self, address: &mut WalletAddress) {
        let score = self.calculate_score(&address.stats);
        address.update_score(score);
    }

    /// 批量评分
    pub fn score_addresses(&self, addresses: &mut [WalletAddress]) {
        for addr in addresses.iter_mut() {
            self.score_address(addr);
        }
    }

    /// 获取评分等级
    pub fn get_grade(score: f64) -> AddressGrade {
        AddressGrade::from_score(score)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scoring() {
        let algo = AddressScoringAlgorithm::new();

        let stats = WalletStats {
            total_trades: 100,
            winning_trades: 70,
            win_rate: 70.0,
            total_pnl: 50000.0,
            realized_pnl: 45000.0,
            unrealized_pnl: 5000.0,
            avg_holding_time: 24.0,
            max_profit: 10000.0,
            max_loss: -3000.0,
            pnl_7d: 5000.0,
            pnl_30d: 20000.0,
            active_tokens: 5,
        };

        let score = algo.calculate_score(&stats);
        assert!(
            score >= 65.0,
            "High performer should have score >= 65, got {}",
            score
        );
    }

    #[test]
    fn test_grade_from_score() {
        assert_eq!(AddressScoringAlgorithm::get_grade(90.0), AddressGrade::S);
        assert_eq!(AddressScoringAlgorithm::get_grade(75.0), AddressGrade::A);
        assert_eq!(AddressScoringAlgorithm::get_grade(60.0), AddressGrade::B);
        assert_eq!(AddressScoringAlgorithm::get_grade(45.0), AddressGrade::C);
        assert_eq!(AddressScoringAlgorithm::get_grade(30.0), AddressGrade::D);
    }
}
