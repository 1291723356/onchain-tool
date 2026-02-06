//! 价格显示组件

use crate::utils::format::{format_percent, format_usd};
use leptos::*;

/// 显示尺寸
#[derive(Clone, Copy, Default, PartialEq)]
pub enum DisplaySize {
    Small,
    #[default]
    Medium,
    Large,
}

/// 价格显示组件
#[component]
pub fn PriceDisplay(
    /// 价格
    price: f64,
    /// 24小时变化
    #[prop(optional)]
    change_24h: Option<f64>,
    /// 尺寸
    #[prop(optional)]
    size: DisplaySize,
) -> impl IntoView {
    let font_size = match size {
        DisplaySize::Small => "14px",
        DisplaySize::Medium => "18px",
        DisplaySize::Large => "24px",
    };

    let change_color = change_24h.map(|c| {
        if c >= 0.0 {
            "var(--accent-green)"
        } else {
            "var(--accent-red)"
        }
    });

    let change_icon = change_24h.map(|c| if c >= 0.0 { "↑" } else { "↓" });

    view! {
        <div style="display: flex; align-items: baseline; gap: var(--spacing-sm);">
            <span style=format!(
                "color: var(--text-primary); font-weight: 600;
                 font-size: {}; font-family: 'JetBrains Mono', monospace;",
                font_size
            )>
                {format_usd(price)}
            </span>
            {change_24h.map(|change| view! {
                <span style=format!(
                    "color: {}; font-size: 14px; display: flex; align-items: center; gap: 2px;",
                    change_color.unwrap_or("var(--text-secondary)")
                )>
                    <span>{change_icon}</span>
                    <span>{format_percent(change.abs())}</span>
                </span>
            })}
        </div>
    }
}

/// 盈亏显示组件
#[component]
pub fn PnlDisplay(
    /// 盈亏金额
    value: f64,
    /// 尺寸
    #[prop(optional)]
    size: DisplaySize,
) -> impl IntoView {
    let font_size = match size {
        DisplaySize::Small => "14px",
        DisplaySize::Medium => "18px",
        DisplaySize::Large => "24px",
    };

    let color = if value >= 0.0 {
        "var(--accent-green)"
    } else {
        "var(--accent-red)"
    };
    let prefix = if value >= 0.0 { "+" } else { "" };

    view! {
        <span style=format!(
            "color: {}; font-weight: 600; font-size: {};
             font-family: 'JetBrains Mono', monospace;",
            color, font_size
        )>
            {prefix}{format_usd(value)}
        </span>
    }
}
