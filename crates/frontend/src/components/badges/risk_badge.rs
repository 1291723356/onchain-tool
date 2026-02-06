//! Material Design 3 风险等级徽章

use common::types::RiskLevel;
use leptos::*;

/// Material Design 3 风险等级徽章组件
#[component]
pub fn RiskBadge(
    /// 风险等级
    level: RiskLevel,
    /// 是否显示标签文字
    #[prop(optional)]
    show_label: bool,
) -> impl IntoView {
    let (icon, color, bg_color, label) = match level {
        RiskLevel::Safe => (
            "verified_user",
            "var(--md-success)",
            "rgba(129, 199, 132, 0.15)",
            "安全",
        ),
        RiskLevel::Low => ("shield", "#a8e6cf", "rgba(168, 230, 207, 0.15)", "低风险"),
        RiskLevel::Medium => (
            "warning",
            "var(--md-warning)",
            "rgba(255, 213, 79, 0.15)",
            "中风险",
        ),
        RiskLevel::High => (
            "gpp_maybe",
            "#ff6b6b",
            "rgba(255, 107, 107, 0.15)",
            "高风险",
        ),
        RiskLevel::Critical => (
            "dangerous",
            "var(--md-error)",
            "rgba(242, 184, 181, 0.15)",
            "极高风险",
        ),
    };

    view! {
        <span
            class="md-chip"
            style=format!(
                "display: inline-flex; align-items: center; gap: var(--spacing-xs);
                 background: {}; color: {}; padding: 4px 12px;
                 border-radius: var(--md-shape-small); font-size: var(--md-typescale-label-medium);
                 font-weight: 500; border: none; height: 28px;",
                bg_color, color
            )
        >
            <span class="material-symbols-outlined" style="font-size: 16px;">{icon}</span>
            {if show_label { label } else { "" }}
        </span>
    }
}
