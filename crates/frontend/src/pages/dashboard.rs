//! 仪表盘页面

use leptos::*;
use wasm_bindgen_futures::spawn_local;
use crate::api::{AddressApi, TrendingApi, SignalApi};
use crate::components::layout::{PageContainer, PageSection};
use crate::components::cards::{StatCard, TokenCard, SignalCard};
use crate::components::common::{Loading, EmptyState};
use crate::state::use_app_state;

/// 仪表盘页面
#[component]
pub fn DashboardPage() -> impl IntoView {
    let app_state = use_app_state();

    // 统计数据
    let stats = create_rw_signal(DashboardStats::default());
    let stats_loading = create_rw_signal(true);

    // 热门代币
    let trending_tokens = create_rw_signal(Vec::new());
    let trending_loading = create_rw_signal(true);

    // 最新信号
    let recent_signals = create_rw_signal(Vec::new());
    let signals_loading = create_rw_signal(true);

    // 加载数据
    create_effect(move |_| {
        let chain = app_state.current_chain.get();

        // 加载统计数据
        spawn_local(async move {
            stats_loading.set(true);

            // 并行加载多个 API
            let addresses_result = AddressApi::top(Some(chain), Some(100)).await;
            let signals_result = SignalApi::unread_count().await;

            let mut new_stats = DashboardStats::default();

            if let Ok(addresses) = addresses_result {
                new_stats.tracked_addresses = addresses.len() as u32;
                new_stats.smart_money_count = addresses.iter()
                    .filter(|a| a.grade as u8 >= common::types::AddressGrade::A as u8)
                    .count() as u32;
            }

            if let Ok(unread) = signals_result {
                new_stats.unread_signals = unread.unread_count;
            }

            stats.set(new_stats);
            stats_loading.set(false);
        });

        // 加载热门代币
        spawn_local(async move {
            trending_loading.set(true);

            if let Ok(tokens) = TrendingApi::hot(Some(6)).await {
                trending_tokens.set(tokens);
            }

            trending_loading.set(false);
        });

        // 加载最新信号
        spawn_local(async move {
            signals_loading.set(true);

            let params = crate::api::signals::SignalListParams {
                chain: Some(chain.to_string()),
                limit: Some(5),
                ..Default::default()
            };

            if let Ok(signals) = SignalApi::list(params).await {
                recent_signals.set(signals);
            }

            signals_loading.set(false);
        });
    });

    view! {
        <PageContainer
            title="仪表盘"
            description="链上数据概览与实时信号"
        >
            // 统计卡片
            <PageSection title="数据概览">
                <Show
                    when=move || !stats_loading.get()
                    fallback=|| view! { <StatsSkeletons /> }
                >
                    <div style="
                        display: grid;
                        grid-template-columns: repeat(auto-fit, minmax(240px, 1fr));
                        gap: var(--spacing-md);
                    ">
                        <StatCard
                            title="追踪地址"
                            value=move || format!("{}", stats.get().tracked_addresses)
                            icon="account_balance_wallet".to_string()
                        />
                        <StatCard
                            title="聪明钱地址"
                            value=move || format!("{}", stats.get().smart_money_count)
                            icon="diamond".to_string()
                        />
                        <StatCard
                            title="未读信号"
                            value=move || format!("{}", stats.get().unread_signals)
                            icon="sensors".to_string()
                        />
                        <StatCard
                            title="当前链"
                            value=move || app_state.current_chain.get().to_string()
                            icon="link".to_string()
                        />
                    </div>
                </Show>
            </PageSection>

            // 实时信号
            <PageSection title="最新信号">
                <div style="
                    background: var(--bg-glass);
                    border-radius: var(--radius-xl);
                    padding: var(--spacing-lg);
                    border: 1px solid var(--border-default);
                    min-height: 200px;
                ">
                    <Show
                        when=move || !signals_loading.get()
                        fallback=|| view! { <Loading text="加载信号...".to_string() /> }
                    >
                        <Show
                            when=move || !recent_signals.get().is_empty()
                            fallback=|| view! {
                                <div style="text-align: center; padding: var(--spacing-xl);">
                                    <span style="font-size: 48px; display: block; margin-bottom: var(--spacing-md);">
                                        "📡"
                                    </span>
                                    <p style="color: var(--text-secondary);">"暂无信号"</p>
                                    <p style="font-size: 12px; color: var(--text-muted); margin-top: var(--spacing-xs);">
                                        "等待新的交易信号..."
                                    </p>
                                </div>
                            }
                        >
                            <div style="display: flex; flex-direction: column; gap: var(--spacing-sm);">
                                {move || {
                                    recent_signals.get().into_iter().map(|signal| {
                                        view! { <SignalCard signal=signal /> }
                                    }).collect_view()
                                }}
                            </div>
                        </Show>
                    </Show>
                </div>
            </PageSection>

            // 热门代币
            <PageSection title="热门代币">
                <Show
                    when=move || !trending_loading.get()
                    fallback=|| view! { <TokenSkeletons /> }
                >
                    <Show
                        when=move || !trending_tokens.get().is_empty()
                        fallback=|| view! {
                            <EmptyState
                                icon="🔥".to_string()
                                title="暂无热门代币".to_string()
                                description="切换链或稍后再试".to_string()
                            />
                        }
                    >
                        <div style="
                            display: grid;
                            grid-template-columns: repeat(auto-fit, minmax(300px, 1fr));
                            gap: var(--spacing-md);
                        ">
                            {move || {
                                trending_tokens.get().into_iter().map(|trending| {
                                    view! { <TokenCard token=trending.token /> }
                                }).collect_view()
                            }}
                        </div>
                    </Show>
                </Show>
            </PageSection>
        </PageContainer>
    }
}

/// 仪表盘统计数据
#[derive(Clone, Default)]
struct DashboardStats {
    tracked_addresses: u32,
    smart_money_count: u32,
    unread_signals: u32,
}

/// 统计卡片骨架屏
#[component]
fn StatsSkeletons() -> impl IntoView {
    view! {
        <div style="
            display: grid;
            grid-template-columns: repeat(auto-fit, minmax(240px, 1fr));
            gap: var(--spacing-md);
        ">
            {(0..4).map(|_| view! {
                <div style="
                    background: var(--bg-glass);
                    border-radius: var(--radius-xl);
                    padding: var(--spacing-lg);
                    border: 1px solid var(--border-default);
                    height: 120px;
                ">
                    <div class="animate-pulse">
                        <div style="
                            width: 40%; height: 12px;
                            background: var(--bg-tertiary);
                            border-radius: var(--radius-sm);
                            margin-bottom: var(--spacing-md);
                        "></div>
                        <div style="
                            width: 60%; height: 28px;
                            background: var(--bg-tertiary);
                            border-radius: var(--radius-sm);
                        "></div>
                    </div>
                </div>
            }).collect_view()}
        </div>
    }
}

/// 代币卡片骨架屏
#[component]
fn TokenSkeletons() -> impl IntoView {
    view! {
        <div style="
            display: grid;
            grid-template-columns: repeat(auto-fit, minmax(300px, 1fr));
            gap: var(--spacing-md);
        ">
            {(0..6).map(|_| view! {
                <div style="
                    background: var(--bg-glass);
                    border-radius: var(--radius-xl);
                    padding: var(--spacing-lg);
                    border: 1px solid var(--border-default);
                    height: 180px;
                ">
                    <div class="animate-pulse" style="
                        display: flex;
                        flex-direction: column;
                        gap: var(--spacing-md);
                    ">
                        <div style="display: flex; gap: var(--spacing-sm);">
                            <div style="
                                width: 40px; height: 40px;
                                background: var(--bg-tertiary);
                                border-radius: var(--radius-full);
                            "></div>
                            <div style="flex: 1;">
                                <div style="
                                    width: 60%; height: 16px;
                                    background: var(--bg-tertiary);
                                    border-radius: var(--radius-sm);
                                    margin-bottom: var(--spacing-xs);
                                "></div>
                                <div style="
                                    width: 40%; height: 12px;
                                    background: var(--bg-tertiary);
                                    border-radius: var(--radius-sm);
                                "></div>
                            </div>
                        </div>
                        <div style="
                            width: 50%; height: 24px;
                            background: var(--bg-tertiary);
                            border-radius: var(--radius-sm);
                        "></div>
                        <div style="
                            display: grid;
                            grid-template-columns: repeat(3, 1fr);
                            gap: var(--spacing-sm);
                        ">
                            {(0..3).map(|_| view! {
                                <div style="
                                    height: 32px;
                                    background: var(--bg-tertiary);
                                    border-radius: var(--radius-sm);
                                "></div>
                            }).collect_view()}
                        </div>
                    </div>
                </div>
            }).collect_view()}
        </div>
    }
}
