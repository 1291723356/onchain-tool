//! 信号类型徽章

use common::types::SignalType;
use leptos::*;

/// 信号类型徽章组件
#[component]
pub fn SignalBadge(
    /// 信号类型
    signal_type: SignalType,
) -> impl IntoView {
    let (icon, label, color) = match signal_type {
        SignalType::SmartMoneyBuy => ("💰", "聪明钱买入", "var(--accent-green)"),
        SignalType::SmartMoneySell => ("💸", "聪明钱卖出", "var(--accent-red)"),
        SignalType::LargeTransaction => ("🐋", "大额交易", "var(--accent-cyan)"),
        SignalType::NewTokenEarlyBuy => ("🆕", "新币早期买入", "var(--accent-purple)"),
        SignalType::AbnormalFlow => ("⚠️", "异常资金流", "var(--accent-yellow)"),
        SignalType::WhaleActivity => ("🐳", "巨鲸活动", "var(--accent-cyan)"),
        SignalType::TrendingBreakout => ("📈", "趋势突破", "var(--accent-green)"),
        SignalType::RsiOversoldBuy => ("📊", "RSI超卖买入", "var(--accent-green)"),
        SignalType::RsiOverboughtSell => ("📊", "RSI超买卖出", "var(--accent-red)"),
        SignalType::RsiVolumeBuy => ("📊", "RSI量能买入", "var(--accent-green)"),
        SignalType::RsiVolumeSell => ("📊", "RSI量能卖出", "var(--accent-red)"),
        SignalType::MarketMakerDetected => ("🎯", "庄家检测", "var(--accent-yellow)"),
        SignalType::NewSmartMoneyDiscovered => ("🔍", "新聪明钱发现", "var(--accent-purple)"),
    };

    view! {
        <span style=format!(
            "display: inline-flex; align-items: center; gap: 4px;
             background: {}20; color: {}; padding: 4px 10px;
             border-radius: var(--radius-sm); font-size: 12px; font-weight: 500;
             border: 1px solid {}30;",
            color, color, color
        )>
            <span>{icon}</span>
            <span>{label}</span>
        </span>
    }
}
