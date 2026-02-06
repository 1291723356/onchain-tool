//! 统计卡片组件

use crate::components::cards::GlassCard;
use leptos::*;

/// 统计卡片组件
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
    let change_icon = change.map(|c| {
        if c >= 0.0 {
            "trending_up"
        } else {
            "trending_down"
        }
    });

    view! {
        <GlassCard>
            <div class="stat-card" style="padding: 0;">
                <div style="display: flex; align-items: flex-start; justify-content: space-between;">
                    <div style="display: flex; flex-direction: column; gap: var(--spacing-xs);">
                        <p class="stat-label">{title}</p>
                        <p class="stat-value">{value}</p>
                        {change.map(|c| view! {
                            <div
                                class=format!("stat-change {}", if c >= 0.0 { "positive" } else { "negative" })
                            >
                                <span class="material-symbols-outlined" style="font-size: 16px;">
                                    {change_icon.unwrap_or("trending_flat")}
                                </span>
                                <span>
                                    {format!("{:.1}%", c.abs())}
                                </span>
                                {change_label.clone().map(|label| view! {
                                    <span style="color: hsl(var(--muted-foreground)); font-size: 0.6875rem;">
                                        {label}
                                    </span>
                                })}
                            </div>
                        })}
                    </div>
                    {icon.map(|i| view! {
                        <span
                            class="material-symbols-outlined"
                            style="font-size: 32px; color: hsl(var(--primary)); opacity: 0.8;"
                        >{i}</span>
                    })}
                </div>
            </div>
        </GlassCard>
    }
}

/// 简单统计卡片 (静态值)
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
            <div class="stat-card" style="padding: 0;">
                <div style="display: flex; align-items: flex-start; justify-content: space-between;">
                    <div style="display: flex; flex-direction: column; gap: var(--spacing-xs);">
                        <p class="stat-label">{title}</p>
                        <p class="stat-value">{value}</p>
                    </div>
                    {icon.map(|i| view! {
                        <span
                            class="material-symbols-outlined"
                            style="font-size: 32px; color: hsl(var(--primary)); opacity: 0.8;"
                        >{i}</span>
                    })}
                </div>
            </div>
        </GlassCard>
    }
}
