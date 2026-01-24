//! 信号卡片

use common::types::{Signal, SignalStrength};
use leptos::*;
use crate::components::badges::{ChainBadge, SignalBadge};
use crate::utils::format::{format_usd, format_time_ago};

/// 信号卡片组件
#[component]
pub fn SignalCard(
    /// 信号数据
    signal: Signal,
    /// 点击事件
    #[prop(optional)]
    on_click: Option<Callback<Signal>>,
) -> impl IntoView {
    let signal_clone = signal.clone();

    let strength_border = match signal.strength {
        SignalStrength::VeryStrong => "border-left: 4px solid var(--accent-green);",
        SignalStrength::Strong => "border-left: 4px solid var(--accent-cyan);",
        SignalStrength::Moderate => "border-left: 4px solid var(--accent-yellow);",
        SignalStrength::Weak => "border-left: 4px solid var(--text-muted);",
    };

    view! {
        <div
            style=format!(
                "background: var(--bg-glass); padding: var(--spacing-md);
                 border-radius: var(--radius-lg); {} transition: transform var(--transition-fast);
                 cursor: pointer;",
                strength_border
            )
            on:click=move |_| {
                if let Some(cb) = on_click {
                    cb.call(signal_clone.clone());
                }
            }
        >
            <div style="display: flex; align-items: flex-start; gap: var(--spacing-md);">
                // 左侧: 信号图标
                <span style="font-size: 24px;">
                    {signal.signal_type.icon()}
                </span>

                // 中间: 信号信息
                <div style="flex: 1; min-width: 0;">
                    <div style="display: flex; align-items: center; gap: var(--spacing-sm); flex-wrap: wrap;">
                        <span style="font-weight: 600; color: var(--text-primary);">
                            {signal.token_symbol.clone()}
                        </span>
                        <ChainBadge chain=signal.chain />
                        <SignalBadge signal_type=signal.signal_type />
                    </div>
                    <p style="
                        color: var(--text-secondary);
                        font-size: 13px;
                        margin-top: var(--spacing-xs);
                        overflow: hidden;
                        text-overflow: ellipsis;
                        white-space: nowrap;
                    ">
                        {signal.description.clone()}
                    </p>
                    {signal.wallet_grade.clone().map(|grade| view! {
                        <span style="
                            display: inline-block;
                            margin-top: var(--spacing-xs);
                            font-size: 11px;
                            color: var(--text-muted);
                        ">
                            "钱包等级: " {grade}
                        </span>
                    })}
                </div>

                // 右侧: 金额和时间
                <div style="text-align: right; flex-shrink: 0;">
                    <div style="
                        color: var(--accent-cyan);
                        font-weight: 600;
                        font-family: 'JetBrains Mono', monospace;
                    ">
                        {format_usd(signal.amount_usd)}
                    </div>
                    <div style="
                        color: var(--text-muted);
                        font-size: 12px;
                        margin-top: var(--spacing-xs);
                    ">
                        {format_time_ago(signal.created_at)}
                    </div>
                </div>
            </div>
        </div>
    }
}
