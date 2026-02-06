//! 链选择器

use crate::state::use_app_state;
use common::types::Chain;
use leptos::*;

/// 链选择器组件
#[component]
pub fn ChainSelector() -> impl IntoView {
    let app_state = use_app_state();
    let (is_open, set_is_open) = create_signal(false);

    let chains = vec![
        Chain::Solana,
        Chain::Ethereum,
        Chain::Bsc,
        Chain::Base,
        Chain::Tron,
    ];

    let get_chain_info = |chain: Chain| -> (&'static str, &'static str, &'static str) {
        match chain {
            Chain::Solana => ("◎", "Solana", "#9945FF"),
            Chain::Ethereum => ("Ξ", "Ethereum", "#627EEA"),
            Chain::Bsc => ("⬡", "BSC", "#F0B90B"),
            Chain::Base => ("🔵", "Base", "#0052FF"),
            Chain::Tron => ("◈", "Tron", "#FF0013"),
        }
    };

    view! {
        <div style="position: relative;">
            // 选择按钮
            <button
                style="
                    display: flex; align-items: center; gap: var(--spacing-sm);
                    background: var(--bg-secondary);
                    border: 1px solid var(--border-default);
                    border-radius: var(--radius-md);
                    padding: var(--spacing-sm) var(--spacing-md);
                    color: var(--text-primary);
                    cursor: pointer;
                    transition: border-color var(--transition-fast);
                    min-width: 140px;
                "
                on:click=move |_| set_is_open.update(|v| *v = !*v)
            >
                {move || {
                    let chain = app_state.current_chain.get();
                    let (icon, name, color) = get_chain_info(chain);
                    view! {
                        <span style=format!("color: {};", color)>{icon}</span>
                        <span style="flex: 1; text-align: left;">{name}</span>
                        <span style="color: var(--text-muted); font-size: 12px;">
                            {if is_open.get() { "▲" } else { "▼" }}
                        </span>
                    }
                }}
            </button>

            // 下拉菜单
            <Show when=move || is_open.get()>
                <div style="
                    position: absolute;
                    top: calc(100% + 4px);
                    left: 0;
                    right: 0;
                    background: var(--bg-secondary);
                    border: 1px solid var(--border-default);
                    border-radius: var(--radius-md);
                    overflow: hidden;
                    z-index: 1000;
                    box-shadow: var(--shadow-lg);
                    animation: fadeIn 0.15s ease-out;
                ">
                    {chains.iter().map(|chain| {
                        let chain = *chain;
                        let (icon, name, color) = get_chain_info(chain);
                        view! {
                            <button
                                style=move || format!(
                                    "display: flex; align-items: center; gap: var(--spacing-sm);
                                     width: 100%; padding: var(--spacing-sm) var(--spacing-md);
                                     background: {}; border: none;
                                     color: var(--text-primary); cursor: pointer;
                                     transition: background var(--transition-fast);",
                                    if app_state.current_chain.get() == chain {
                                        "var(--bg-tertiary)"
                                    } else {
                                        "transparent"
                                    }
                                )
                                on:click=move |_| {
                                    app_state.current_chain.set(chain);
                                    set_is_open.set(false);
                                }
                            >
                                <span style=format!("color: {};", color)>{icon}</span>
                                <span>{name}</span>
                                {move || if app_state.current_chain.get() == chain {
                                    view! { <span style="margin-left: auto; color: var(--accent-cyan);">"✓"</span> }.into_view()
                                } else {
                                    view! {}.into_view()
                                }}
                            </button>
                        }
                    }).collect_view()}
                </div>
            </Show>
        </div>
    }
}
