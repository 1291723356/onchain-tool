//! Material Design 3 统计卡片

use leptos::*;
use crate::components::cards::GlassCard;

/// Material Design 3 统计卡片组件
#[component]
pub fn StatCard<V>(
    /// 标题
    #[prop(into)]
    title: String,
    /// 数值 (支持响应式)
    value: V,
    /// 图标 (Material Symbols 名称)
    #[prop(optional, into)]
    icon: Option<String>,
    /// 变化值 (正数为增长，负数为下降)
    #[prop(optional)]
    change: Option<f64>,
    /// 变化描述
    #[prop(optional, into)]
    change_label: Option<String>,
) -> impl IntoView
where
    V: Fn() -> String + 'static,
{
    let change_color = change.map(|c| {
        if c >= 0.0 { "var(--md-success)" } else { "var(--md-error)" }
    });

    let change_icon = change.map(|c| {
        if c >= 0.0 { "trending_up" } else { "trending_down" }
    });

    view! {
        <GlassCard>
            <div style="display: flex; align-items: flex-start; justify-content: space-between;">
                <div style="display: flex; flex-direction: column; gap: var(--spacing-xs);">
                    <p style="
                        color: var(--md-on-surface-variant);
                        font-size: var(--md-typescale-label-medium);
                        text-transform: uppercase;
                        letter-spacing: 0.5px;
                        margin: 0;
                    ">{title}</p>
                    <p style="
                        font-size: var(--md-typescale-headline-medium);
                        font-weight: 500;
                        color: var(--md-on-surface);
                        font-family: 'JetBrains Mono', monospace;
                        margin: 0;
                    ">{value}</p>
                    {change.map(|c| view! {
                        <div style=format!(
                            "display: flex; align-items: center; gap: var(--spacing-xs);
                             color: {};",
                            change_color.unwrap_or("var(--md-on-surface-variant)")
                        )>
                            <span class="material-symbols-outlined" style="font-size: 16px;">
                                {change_icon.unwrap_or("trending_flat")}
                            </span>
                            <span style="font-size: var(--md-typescale-label-medium); font-weight: 500;">
                                {format!("{:.1}%", c.abs())}
                            </span>
                            {change_label.clone().map(|label| view! {
                                <span style="color: var(--md-outline); font-size: var(--md-typescale-label-small);">
                                    {label}
                                </span>
                            })}
                        </div>
                    })}
                </div>
                {icon.map(|i| view! {
                    <span
                        class="material-symbols-outlined"
                        style="font-size: 32px; color: var(--md-primary); opacity: 0.8;"
                    >{i}</span>
                })}
            </div>
        </GlassCard>
    }
}

/// Material Design 3 简单统计卡片 (静态值)
#[component]
pub fn SimpleStatCard(
    /// 标题
    #[prop(into)]
    title: String,
    /// 数值
    #[prop(into)]
    value: String,
    /// 图标 (Material Symbols 名称)
    #[prop(optional, into)]
    icon: Option<String>,
) -> impl IntoView {
    view! {
        <GlassCard>
            <div style="display: flex; align-items: flex-start; justify-content: space-between;">
                <div style="display: flex; flex-direction: column; gap: var(--spacing-xs);">
                    <p style="
                        color: var(--md-on-surface-variant);
                        font-size: var(--md-typescale-label-medium);
                        text-transform: uppercase;
                        letter-spacing: 0.5px;
                        margin: 0;
                    ">{title}</p>
                    <p style="
                        font-size: var(--md-typescale-headline-medium);
                        font-weight: 500;
                        color: var(--md-on-surface);
                        font-family: 'JetBrains Mono', monospace;
                        margin: 0;
                    ">{value}</p>
                </div>
                {icon.map(|i| view! {
                    <span
                        class="material-symbols-outlined"
                        style="font-size: 32px; color: var(--md-primary); opacity: 0.8;"
                    >{i}</span>
                })}
            </div>
        </GlassCard>
    }
}
