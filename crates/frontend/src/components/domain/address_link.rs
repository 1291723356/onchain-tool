//! 地址链接组件

use leptos::*;
use common::types::Chain;
use crate::components::common::use_toast;
use crate::utils::format::format_address;

/// 可复制的地址组件
#[component]
pub fn CopyableAddress(
    /// 地址
    #[prop(into)]
    address: String,
    /// 链 (用于生成浏览器链接)
    #[prop(optional)]
    chain: Option<Chain>,
    /// 是否显示完整地址
    #[prop(optional)]
    full: bool,
    /// 字体大小
    #[prop(optional)]
    font_size: Option<&'static str>,
) -> impl IntoView {
    let toast = use_toast();
    let address_clone = address.clone();
    let address_for_copy = address.clone();
    let font_size = font_size.unwrap_or("13px");

    let display_address = if full {
        address.clone()
    } else {
        format_address(&address)
    };

    let copy_to_clipboard = move |_| {
        let addr = address_for_copy.clone();
        let toast = toast.clone();

        spawn_local(async move {
            if let Some(window) = web_sys::window() {
                let navigator = window.navigator();
                let clipboard = navigator.clipboard();
                let promise = clipboard.write_text(&addr);
                let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
                toast.success("地址已复制");
            }
        });
    };

    view! {
        <span style="display: inline-flex; align-items: center; gap: var(--spacing-xs);">
            <code style=format!(
                "font-family: 'JetBrains Mono', monospace;
                 color: var(--text-primary); font-size: {};",
                font_size
            )>
                {display_address}
            </code>

            // 复制按钮
            <button
                title="复制地址"
                style="
                    background: none; border: none; padding: 2px;
                    color: var(--text-muted); cursor: pointer;
                    font-size: 14px; line-height: 1;
                    transition: color var(--transition-fast);
                "
                on:click=copy_to_clipboard
            >
                "📋"
            </button>

            // 浏览器链接
            {chain.map(|c| {
                let explorer_url = get_explorer_url(c, &address_clone);
                view! {
                    <a
                        href=explorer_url
                        target="_blank"
                        rel="noopener noreferrer"
                        title="在浏览器中查看"
                        style="
                            color: var(--text-muted); font-size: 14px;
                            text-decoration: none; line-height: 1;
                            transition: color var(--transition-fast);
                        "
                    >
                        "↗"
                    </a>
                }
            })}
        </span>
    }
}

/// 获取区块浏览器 URL
fn get_explorer_url(chain: Chain, address: &str) -> String {
    match chain {
        Chain::Solana => format!("https://solscan.io/account/{}", address),
        Chain::Ethereum => format!("https://etherscan.io/address/{}", address),
        Chain::Bsc => format!("https://bscscan.com/address/{}", address),
        Chain::Base => format!("https://basescan.org/address/{}", address),
        Chain::Tron => format!("https://tronscan.org/#/address/{}", address),
    }
}

/// 交易哈希链接组件
#[component]
pub fn TxHashLink(
    /// 交易哈希
    #[prop(into)]
    tx_hash: String,
    /// 链
    chain: Chain,
    /// 是否显示完整哈希
    #[prop(optional)]
    full: bool,
) -> impl IntoView {
    let display_hash = if full {
        tx_hash.clone()
    } else {
        format_address(&tx_hash)
    };

    let explorer_url = get_tx_explorer_url(chain, &tx_hash);

    view! {
        <a
            href=explorer_url
            target="_blank"
            rel="noopener noreferrer"
            style="
                display: inline-flex; align-items: center; gap: var(--spacing-xs);
                color: var(--accent-cyan); text-decoration: none;
                font-family: 'JetBrains Mono', monospace; font-size: 13px;
                transition: color var(--transition-fast);
            "
        >
            <span>{display_hash}</span>
            <span style="font-size: 12px;">"↗"</span>
        </a>
    }
}

/// 获取交易浏览器 URL
fn get_tx_explorer_url(chain: Chain, tx_hash: &str) -> String {
    match chain {
        Chain::Solana => format!("https://solscan.io/tx/{}", tx_hash),
        Chain::Ethereum => format!("https://etherscan.io/tx/{}", tx_hash),
        Chain::Bsc => format!("https://bscscan.com/tx/{}", tx_hash),
        Chain::Base => format!("https://basescan.org/tx/{}", tx_hash),
        Chain::Tron => format!("https://tronscan.org/#/transaction/{}", tx_hash),
    }
}

/// 代币链接组件
#[component]
pub fn TokenLink(
    /// 代币地址
    #[prop(into)]
    address: String,
    /// 代币符号
    #[prop(into)]
    symbol: String,
    /// 链
    chain: Chain,
) -> impl IntoView {
    let explorer_url = get_token_explorer_url(chain, &address);

    view! {
        <a
            href=explorer_url
            target="_blank"
            rel="noopener noreferrer"
            style="
                display: inline-flex; align-items: center; gap: var(--spacing-xs);
                color: var(--text-primary); text-decoration: none;
                font-weight: 600; transition: color var(--transition-fast);
            "
        >
            <span>{symbol}</span>
            <span style="color: var(--text-muted); font-size: 12px;">"↗"</span>
        </a>
    }
}

/// 获取代币浏览器 URL
fn get_token_explorer_url(chain: Chain, address: &str) -> String {
    match chain {
        Chain::Solana => format!("https://solscan.io/token/{}", address),
        Chain::Ethereum => format!("https://etherscan.io/token/{}", address),
        Chain::Bsc => format!("https://bscscan.com/token/{}", address),
        Chain::Base => format!("https://basescan.org/token/{}", address),
        Chain::Tron => format!("https://tronscan.org/#/token20/{}", address),
    }
}

// 需要 spawn_local
use wasm_bindgen_futures::spawn_local;
