//! 趋势代币页面

use crate::api::TrendingApi;
use crate::components::badges::ChainBadge;
use crate::components::common::{EmptyState, Loading};
use crate::components::layout::PageContainer;
use crate::state::use_app_state;
use crate::utils::format::{format_percent, format_usd};
use common::types::{Chain, TrendingToken};
use leptos::*;

/// 趋势标签类型
#[derive(Clone, Copy, PartialEq, Eq)]
enum TrendingTab {
    Hot,
    SmartMoney,
    BuyPressure,
    New,
}

impl TrendingTab {
    fn label(&self) -> &'static str {
        match self {
            TrendingTab::Hot => "热门",
            TrendingTab::SmartMoney => "聪明钱流入",
            TrendingTab::BuyPressure => "高买压",
            TrendingTab::New => "新上榜",
        }
    }
}

/// 趋势页面
#[component]
pub fn TrendingPage() -> impl IntoView {
    let app_state = use_app_state();
    let (active_tab, set_active_tab) = create_signal(TrendingTab::Hot);
    let (loading, set_loading) = create_signal(true);
    let (error, set_error) = create_signal(Option::<String>::None);
    let (tokens, set_tokens) = create_signal(Vec::<TrendingToken>::new());

    // 获取当前链
    let current_chain = move || app_state.current_chain.get();

    // 加载数据
    let load_data = move |tab: TrendingTab, chain: Chain| {
        set_loading.set(true);
        set_error.set(None);

        spawn_local(async move {
            let result = match tab {
                TrendingTab::Hot => TrendingApi::hot(Some(50)).await,
                TrendingTab::SmartMoney => TrendingApi::smart_money(chain, Some(50)).await,
                TrendingTab::BuyPressure => TrendingApi::buy_pressure(chain, Some(50)).await,
                TrendingTab::New => TrendingApi::tokens(chain, Some(50)).await,
            };

            match result {
                Ok(data) => {
                    set_tokens.set(data);
                    set_error.set(None);
                }
                Err(e) => {
                    set_error.set(Some(e.message));
                }
            }
            set_loading.set(false);
        });
    };

    // 初始加载
    create_effect(move |_| {
        load_data(active_tab.get(), current_chain());
    });

    // 标签切换
    let on_tab_click = move |tab: TrendingTab| {
        set_active_tab.set(tab);
        load_data(tab, current_chain());
    };

    view! {
        <PageContainer
            title="趋势代币"
            description="发现当前最热门的代币"
        >
            // 分类标签
            <div style="
                display: flex;
                gap: var(--spacing-sm);
                margin-bottom: var(--spacing-lg);
                border-bottom: 1px solid var(--border-default);
                padding-bottom: var(--spacing-md);
            ">
                {[TrendingTab::Hot, TrendingTab::SmartMoney, TrendingTab::BuyPressure, TrendingTab::New]
                    .iter()
                    .map(|tab| {
                        let tab = *tab;
                        let is_active = move || active_tab.get() == tab;
                        view! {
                            <button
                                style=move || format!(
                                    "padding: 8px 16px; border-radius: var(--radius-md);
                                     font-size: 14px; font-weight: 500; cursor: pointer;
                                     transition: all var(--transition-fast);
                                     background: {}; color: {}; border: none;",
                                    if is_active() { "var(--accent-cyan)" } else { "transparent" },
                                    if is_active() { "var(--bg-primary)" } else { "var(--text-secondary)" }
                                )
                                on:click=move |_| on_tab_click(tab)
                            >
                                {tab.label()}
                            </button>
                        }
                    })
                    .collect_view()}
            </div>

            // 趋势列表
            <div style="
                background: var(--bg-glass);
                border-radius: var(--radius-xl);
                border: 1px solid var(--border-default);
                overflow: hidden;
            ">
                // 表头
                <div style="
                    display: grid;
                    grid-template-columns: 60px 1fr 120px 120px 100px 100px;
                    gap: var(--spacing-md);
                    padding: var(--spacing-md) var(--spacing-lg);
                    background: var(--bg-secondary);
                    border-bottom: 1px solid var(--border-default);
                    font-size: 12px;
                    color: var(--text-muted);
                    text-transform: uppercase;
                ">
                    <span>"排名"</span>
                    <span>"代币"</span>
                    <span>"价格"</span>
                    <span>"24h 变化"</span>
                    <span>"趋势分"</span>
                    <span>"买压"</span>
                </div>

                // 内容区域
                <Show
                    when=move || loading.get()
                    fallback=move || {
                        view! {
                            <Show
                                when=move || error.get().is_some()
                                fallback=move || {
                                    view! {
                                        <Show
                                            when=move || tokens.get().is_empty()
                                            fallback=move || {
                                                view! {
                                                    <div style="max-height: 600px; overflow-y: auto;">
                                                        {move || {
                                                            tokens.get().into_iter().map(|token| {
                                                                view! { <TrendingRow token=token /> }
                                                            }).collect_view()
                                                        }}
                                                    </div>
                                                }
                                            }
                                        >
                                            <EmptyState
                                                icon="🔥".to_string()
                                                title="暂无趋势数据".to_string()
                                                description="当前没有符合条件的趋势代币".to_string()
                                            />
                                        </Show>
                                    }
                                }
                            >
                                <EmptyState
                                    icon="⚠️".to_string()
                                    title="加载失败".to_string()
                                    description=error.get().unwrap_or_default()
                                />
                            </Show>
                        }
                    }
                >
                    <div style="padding: var(--spacing-xl); text-align: center;">
                        <Loading />
                        <p style="color: var(--text-muted); margin-top: var(--spacing-md);">
                            "正在加载趋势数据..."
                        </p>
                    </div>
                </Show>
            </div>
        </PageContainer>
    }
}

/// 趋势行组件
#[component]
fn TrendingRow(token: TrendingToken) -> impl IntoView {
    let price_change_color = if token.token.price_change_24h >= 0.0 {
        "var(--accent-green)"
    } else {
        "var(--accent-red)"
    };

    let rank_change_display = if token.rank_change > 0 {
        format!("↑{}", token.rank_change)
    } else if token.rank_change < 0 {
        format!("↓{}", token.rank_change.abs())
    } else {
        "-".to_string()
    };

    let rank_change_color = if token.rank_change > 0 {
        "var(--accent-green)"
    } else if token.rank_change < 0 {
        "var(--accent-red)"
    } else {
        "var(--text-muted)"
    };

    view! {
        <div style="
            display: grid;
            grid-template-columns: 60px 1fr 120px 120px 100px 100px;
            gap: var(--spacing-md);
            padding: var(--spacing-md) var(--spacing-lg);
            border-bottom: 1px solid var(--border-subtle);
            transition: background var(--transition-fast);
            cursor: pointer;
        "
        class="hover-row"
        >
            // 排名
            <div style="display: flex; align-items: center; gap: var(--spacing-xs);">
                <span style="font-weight: 600; color: var(--text-primary);">
                    {format!("#{}", token.rank)}
                </span>
                <span style=format!("font-size: 12px; color: {};", rank_change_color)>
                    {rank_change_display}
                </span>
            </div>

            // 代币信息
            <div style="display: flex; align-items: center; gap: var(--spacing-sm);">
                <div style="
                    width: 32px; height: 32px;
                    background: var(--bg-tertiary);
                    border-radius: 50%;
                    display: flex; align-items: center; justify-content: center;
                    font-weight: 600; font-size: 12px;
                    color: var(--text-secondary);
                ">
                    {token.token.symbol.chars().next().unwrap_or('?')}
                </div>
                <div>
                    <div style="font-weight: 500; color: var(--text-primary);">
                        {&token.token.symbol}
                    </div>
                    <div style="font-size: 12px; color: var(--text-muted);">
                        {&token.token.name}
                    </div>
                </div>
                <ChainBadge chain=token.token.chain />
            </div>

            // 价格
            <div style="color: var(--text-primary); font-weight: 500;">
                {format_usd(token.token.price_usd)}
            </div>

            // 24h 变化
            <div style=format!("color: {}; font-weight: 500;", price_change_color)>
                {format_percent(token.token.price_change_24h)}
            </div>

            // 趋势分
            <div style="color: var(--accent-cyan); font-weight: 500;">
                {format!("{:.0}", token.trending_score)}
            </div>

            // 买压
            <div>
                <div style="
                    height: 6px;
                    background: var(--bg-tertiary);
                    border-radius: 3px;
                    overflow: hidden;
                ">
                    <div style=format!(
                        "height: 100%; width: {}%; background: {};",
                        token.buy_pressure * 100.0,
                        if token.buy_pressure > 0.5 { "var(--accent-green)" } else { "var(--accent-red)" }
                    )></div>
                </div>
                <div style="font-size: 11px; color: var(--text-muted); margin-top: 2px;">
                    {format!("{:.0}%", token.buy_pressure * 100.0)}
                </div>
            </div>
        </div>
    }
}
