//! 新币发现页面

use crate::api::{DiscoveryApi, NewPairsFilterParams};
use crate::components::badges::{ChainBadge, RiskBadge};
use crate::components::common::{EmptyState, Loading};
use crate::components::layout::PageContainer;
use crate::state::use_app_state;
use crate::utils::format::{format_address, format_usd};
use common::types::{Chain, NewPair, RiskLevel};
use leptos::*;

/// 筛选类型
#[derive(Clone, Copy, PartialEq, Eq)]
enum FilterType {
    All,
    SmartMoney,
    LowRisk,
    HighLiquidity,
}

impl FilterType {
    fn label(&self) -> &'static str {
        match self {
            FilterType::All => "全部",
            FilterType::SmartMoney => "聪明钱精选",
            FilterType::LowRisk => "低风险",
            FilterType::HighLiquidity => "高流动性",
        }
    }
}

/// 发现页面
#[component]
pub fn DiscoveryPage() -> impl IntoView {
    let app_state = use_app_state();
    let (active_filter, set_active_filter) = create_signal(FilterType::All);
    let (selected_dex, set_selected_dex) = create_signal(String::new());
    let (loading, set_loading) = create_signal(true);
    let (error, set_error) = create_signal(Option::<String>::None);
    let (pairs, set_pairs) = create_signal(Vec::<NewPair>::new());

    // 获取当前链
    let current_chain = move || app_state.current_chain.get();

    // 加载数据
    let load_data = move |filter: FilterType, chain: Chain, dex: String| {
        set_loading.set(true);
        set_error.set(None);

        spawn_local(async move {
            let result = match filter {
                FilterType::All => {
                    if dex.is_empty() {
                        DiscoveryApi::new_pairs(chain, Some(50)).await
                    } else {
                        DiscoveryApi::filtered(NewPairsFilterParams {
                            chain: Some(chain.to_string()),
                            dex: Some(dex),
                            limit: Some(50),
                            ..Default::default()
                        })
                        .await
                    }
                }
                FilterType::SmartMoney => DiscoveryApi::smart_money_picks(chain, Some(50)).await,
                FilterType::LowRisk => DiscoveryApi::safe(chain, Some(50)).await,
                FilterType::HighLiquidity => {
                    DiscoveryApi::filtered(NewPairsFilterParams {
                        chain: Some(chain.to_string()),
                        min_liquidity: Some(50000.0),
                        limit: Some(50),
                        ..Default::default()
                    })
                    .await
                }
            };

            match result {
                Ok(data) => {
                    set_pairs.set(data);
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
        load_data(active_filter.get(), current_chain(), selected_dex.get());
    });

    // 筛选切换
    let on_filter_click = move |filter: FilterType| {
        set_active_filter.set(filter);
        load_data(filter, current_chain(), selected_dex.get());
    };

    // DEX 切换
    let on_dex_change = move |ev: web_sys::Event| {
        let value = event_target_value(&ev);
        set_selected_dex.set(value.clone());
        load_data(active_filter.get(), current_chain(), value);
    };

    view! {
        <PageContainer
            title="新币发现"
            description="发现新上线的代币和交易对"
        >
            // 筛选条件
            <div style="
                display: flex;
                align-items: center;
                gap: var(--spacing-md);
                margin-bottom: var(--spacing-lg);
                flex-wrap: wrap;
            ">
                // 快捷筛选
                <div style="display: flex; gap: var(--spacing-xs);">
                    {[FilterType::All, FilterType::SmartMoney, FilterType::LowRisk, FilterType::HighLiquidity]
                        .iter()
                        .map(|filter| {
                            let filter = *filter;
                            let is_active = move || active_filter.get() == filter;
                            view! {
                                <button
                                    style=move || format!(
                                        "padding: 6px 12px; border-radius: var(--radius-md);
                                         font-size: 13px; cursor: pointer;
                                         transition: all var(--transition-fast);
                                         background: {}; color: {}; border: 1px solid {};",
                                        if is_active() { "var(--accent-cyan)" } else { "transparent" },
                                        if is_active() { "var(--bg-primary)" } else { "var(--text-secondary)" },
                                        if is_active() { "var(--accent-cyan)" } else { "var(--border-default)" }
                                    )
                                    on:click=move |_| on_filter_click(filter)
                                >
                                    {filter.label()}
                                </button>
                            }
                        })
                        .collect_view()}
                </div>

                <div style="flex: 1;"></div>

                // DEX 筛选
                <select
                    style="
                        background: var(--bg-secondary);
                        border: 1px solid var(--border-default);
                        border-radius: var(--radius-md);
                        padding: 8px 12px;
                        color: var(--text-primary);
                        font-size: 13px;
                        cursor: pointer;
                    "
                    on:change=on_dex_change
                >
                    <option value="">"全部 DEX"</option>
                    <option value="Raydium">"Raydium"</option>
                    <option value="Pump.fun">"Pump.fun"</option>
                    <option value="Uniswap V2">"Uniswap V2"</option>
                    <option value="Uniswap V3">"Uniswap V3"</option>
                    <option value="PancakeSwap V2">"PancakeSwap V2"</option>
                </select>
            </div>

            // 新币列表
            <Show
                when=move || loading.get()
                fallback=move || {
                    view! {
                        <Show
                            when=move || error.get().is_some()
                            fallback=move || {
                                view! {
                                    <Show
                                        when=move || pairs.get().is_empty()
                                        fallback=move || {
                                            view! {
                                                <div style="
                                                    display: grid;
                                                    grid-template-columns: repeat(auto-fill, minmax(350px, 1fr));
                                                    gap: var(--spacing-md);
                                                ">
                                                    {move || {
                                                        pairs.get().into_iter().map(|pair| {
                                                            view! { <NewPairCard pair=pair /> }
                                                        }).collect_view()
                                                    }}
                                                </div>
                                            }
                                        }
                                    >
                                        <EmptyState
                                            icon="🆕".to_string()
                                            title="暂无新代币".to_string()
                                            description="当前没有符合条件的新代币".to_string()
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
                <div style="
                    display: flex;
                    justify-content: center;
                    align-items: center;
                    padding: var(--spacing-xl);
                ">
                    <Loading />
                    <p style="color: var(--text-muted); margin-left: var(--spacing-md);">
                        "正在扫描链上新创建的交易对..."
                    </p>
                </div>
            </Show>
        </PageContainer>
    }
}

/// 新交易对卡片组件
#[component]
fn NewPairCard(pair: NewPair) -> impl IntoView {
    let risk_level = if pair.rug_risk < 30.0 {
        RiskLevel::Low
    } else if pair.rug_risk < 50.0 {
        RiskLevel::Medium
    } else if pair.rug_risk < 70.0 {
        RiskLevel::High
    } else {
        RiskLevel::Critical
    };

    let liquidity_change = if pair.initial_liquidity > 0.0 {
        ((pair.current_liquidity / pair.initial_liquidity) - 1.0) * 100.0
    } else {
        0.0
    };

    let liquidity_change_color = if liquidity_change >= 0.0 {
        "var(--accent-green)"
    } else {
        "var(--accent-red)"
    };

    let created_ago = {
        let now = chrono::Utc::now();
        let duration = now.signed_duration_since(pair.created_at);
        if duration.num_hours() > 0 {
            format!("{}h ago", duration.num_hours())
        } else {
            format!("{}m ago", duration.num_minutes())
        }
    };

    view! {
        <div style="
            background: var(--bg-glass);
            border-radius: var(--radius-xl);
            border: 1px solid var(--border-default);
            padding: var(--spacing-lg);
            transition: all var(--transition-fast);
            cursor: pointer;
        "
        class="hover-card"
        >
            // 头部
            <div style="display: flex; justify-content: space-between; align-items: flex-start; margin-bottom: var(--spacing-md);">
                <div style="display: flex; align-items: center; gap: var(--spacing-sm);">
                    <div style="
                        width: 40px; height: 40px;
                        background: var(--bg-tertiary);
                        border-radius: 50%;
                        display: flex; align-items: center; justify-content: center;
                        font-weight: 600; font-size: 14px;
                        color: var(--text-secondary);
                    ">
                        {pair.token.symbol.chars().next().unwrap_or('?')}
                    </div>
                    <div>
                        <div style="font-weight: 600; color: var(--text-primary); font-size: 16px;">
                            {&pair.token.symbol}
                        </div>
                        <div style="font-size: 12px; color: var(--text-muted);">
                            {format_address(&pair.token.address)}
                        </div>
                    </div>
                </div>
                <div style="display: flex; gap: var(--spacing-xs);">
                    <ChainBadge chain=pair.token.chain />
                    <RiskBadge level=risk_level />
                </div>
            </div>

            // DEX 和时间
            <div style="
                display: flex;
                justify-content: space-between;
                align-items: center;
                margin-bottom: var(--spacing-md);
                padding-bottom: var(--spacing-md);
                border-bottom: 1px solid var(--border-subtle);
            ">
                <span style="
                    background: var(--bg-tertiary);
                    padding: 4px 8px;
                    border-radius: var(--radius-sm);
                    font-size: 12px;
                    color: var(--text-secondary);
                ">
                    {&pair.dex}
                </span>
                <span style="font-size: 12px; color: var(--text-muted);">
                    {created_ago}
                </span>
            </div>

            // 流动性信息
            <div style="display: grid; grid-template-columns: 1fr 1fr; gap: var(--spacing-md);">
                <div>
                    <div style="font-size: 11px; color: var(--text-muted); text-transform: uppercase; margin-bottom: 4px;">
                        "当前流动性"
                    </div>
                    <div style="font-weight: 600; color: var(--text-primary);">
                        {format_usd(pair.current_liquidity)}
                    </div>
                </div>
                <div>
                    <div style="font-size: 11px; color: var(--text-muted); text-transform: uppercase; margin-bottom: 4px;">
                        "流动性变化"
                    </div>
                    <div style=format!("font-weight: 600; color: {};", liquidity_change_color)>
                        {format!("{:+.1}%", liquidity_change)}
                    </div>
                </div>
            </div>

            // 底部标签
            <div style="
                display: flex;
                gap: var(--spacing-xs);
                margin-top: var(--spacing-md);
                flex-wrap: wrap;
            ">
                <Show when=move || pair.smart_money_bought>
                    <span style="
                        background: var(--accent-green);
                        color: var(--bg-primary);
                        padding: 2px 8px;
                        border-radius: var(--radius-sm);
                        font-size: 11px;
                        font-weight: 500;
                    ">
                        "聪明钱买入"
                    </span>
                </Show>
                <Show when=move || { pair.early_buyers > 5 }>
                    <span style="
                        background: var(--accent-yellow);
                        color: var(--bg-primary);
                        padding: 2px 8px;
                        border-radius: var(--radius-sm);
                        font-size: 11px;
                        font-weight: 500;
                    ">
                        {format!("{} 早期买家", pair.early_buyers)}
                    </span>
                </Show>
                <Show when=move || pair.rug_risk < 30.0>
                    <span style="
                        background: var(--accent-cyan);
                        color: var(--bg-primary);
                        padding: 2px 8px;
                        border-radius: var(--radius-sm);
                        font-size: 11px;
                        font-weight: 500;
                    ">
                        "低风险"
                    </span>
                </Show>
            </div>
        </div>
    }
}
