//! Material Design 3 链标识徽章

use common::types::Chain;
use leptos::*;

/// Material Design 3 链徽章组件
#[component]
pub fn ChainBadge(
    /// 链
    chain: Chain,
    /// 是否显示名称
    #[prop(optional)]
    show_name: bool,
) -> impl IntoView {
    let (icon, name, color, bg_color) = match chain {
        Chain::Solana => (
            "currency_bitcoin",
            "Solana",
            "#9945FF",
            "rgba(153, 69, 255, 0.15)",
        ),
        Chain::Ethereum => ("diamond", "Ethereum", "#627EEA", "rgba(98, 126, 234, 0.15)"),
        Chain::Bsc => ("hexagon", "BSC", "#F0B90B", "rgba(240, 185, 11, 0.15)"),
        Chain::Base => ("circle", "Base", "#0052FF", "rgba(0, 82, 255, 0.15)"),
        Chain::Tron => (
            "change_history",
            "Tron",
            "#FF0013",
            "rgba(255, 0, 19, 0.15)",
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
            {if show_name { name } else { "" }}
        </span>
    }
}
