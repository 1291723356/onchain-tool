//! 聪明钱地址页面

use leptos::*;
use leptos_router::*;
use wasm_bindgen_futures::spawn_local;
use common::types::{AddressGrade, WalletAddress};
use crate::api::addresses::{AddressApi, AddressListParams};
use crate::components::layout::PageContainer;
use crate::components::badges::{GradeBadge, ChainBadge};
use crate::components::common::{EmptyState, Loading};
use crate::state::use_app_state;
use crate::utils::format::{format_usd, format_percent, format_address};

/// 地址列表页面
#[component]
pub fn AddressesPage() -> impl IntoView {
    let app_state = use_app_state();
    let _navigate = use_navigate();

    // 筛选状态
    let selected_grade = create_rw_signal(None::<AddressGrade>);
    let sort_by = create_rw_signal("score");

    // 数据状态
    let addresses = create_rw_signal(Vec::<WalletAddress>::new());
    let loading = create_rw_signal(true);
    let error = create_rw_signal(None::<String>);

    // 加载数据
    let load_addresses = move || {
        let chain = app_state.current_chain.get();
        let grade = selected_grade.get();

        spawn_local(async move {
            loading.set(true);
            error.set(None);

            let params = AddressListParams {
                chain: Some(chain.to_string()),
                min_score: grade.map(|g| match g {
                    AddressGrade::S => 85.0,
                    AddressGrade::A => 70.0,
                    AddressGrade::B => 55.0,
                    AddressGrade::C => 40.0,
                    AddressGrade::D => 0.0,
                }),
                max_score: grade.map(|g| match g {
                    AddressGrade::S => 100.0,
                    AddressGrade::A => 84.99,
                    AddressGrade::B => 69.99,
                    AddressGrade::C => 54.99,
                    AddressGrade::D => 39.99,
                }),
                limit: Some(50),
                ..Default::default()
            };

            match AddressApi::list(params).await {
                Ok(data) => {
                    addresses.set(data);
                }
                Err(e) => {
                    error.set(Some(e.message));
                }
            }

            loading.set(false);
        });
    };

    // 初始加载和链切换时重新加载
    create_effect(move |_| {
        let _ = app_state.current_chain.get();
        let _ = selected_grade.get();
        load_addresses();
    });

    view! {
        <PageContainer
            title="聪明钱地址"
            description="追踪高胜率交易者的链上活动"
        >
            // 筛选栏
            <div style="
                display: flex;
                align-items: center;
                gap: var(--spacing-md);
                margin-bottom: var(--spacing-lg);
                flex-wrap: wrap;
            ">
                // 等级筛选
                <div style="display: flex; gap: var(--spacing-xs);">
                    <GradeFilterButton
                        label="全部"
                        grade=None
                        selected=selected_grade
                    />
                    <GradeFilterButton
                        label="S"
                        grade=Some(AddressGrade::S)
                        selected=selected_grade
                    />
                    <GradeFilterButton
                        label="A"
                        grade=Some(AddressGrade::A)
                        selected=selected_grade
                    />
                    <GradeFilterButton
                        label="B"
                        grade=Some(AddressGrade::B)
                        selected=selected_grade
                    />
                    <GradeFilterButton
                        label="C"
                        grade=Some(AddressGrade::C)
                        selected=selected_grade
                    />
                </div>

                <div style="flex: 1;"></div>

                // 排序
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
                    on:change=move |ev| {
                        sort_by.set(event_target_value(&ev).leak());
                    }
                >
                    <option value="score">"评分 (高到低)"</option>
                    <option value="win_rate">"胜率 (高到低)"</option>
                    <option value="pnl">"盈亏 (高到低)"</option>
                    <option value="trades">"交易数 (多到少)"</option>
                </select>
            </div>

            // 地址列表
            <div style="
                background: var(--bg-glass);
                border-radius: var(--radius-xl);
                border: 1px solid var(--border-default);
                overflow: hidden;
            ">
                // 表头
                <div style="
                    display: grid;
                    grid-template-columns: 60px 1fr 100px 100px 120px 100px 80px;
                    gap: var(--spacing-md);
                    padding: var(--spacing-md) var(--spacing-lg);
                    background: var(--bg-secondary);
                    border-bottom: 1px solid var(--border-default);
                    font-size: 12px;
                    color: var(--text-muted);
                    text-transform: uppercase;
                    letter-spacing: 0.5px;
                ">
                    <span>"等级"</span>
                    <span>"地址"</span>
                    <span>"评分"</span>
                    <span>"胜率"</span>
                    <span>"总盈亏"</span>
                    <span>"交易数"</span>
                    <span>"操作"</span>
                </div>

                // 内容
                <Show
                    when=move || !loading.get()
                    fallback=|| view! { <Loading text="加载地址...".to_string() /> }
                >
                    <Show
                        when=move || error.get().is_none()
                        fallback=move || view! {
                            <div style="padding: var(--spacing-xl); text-align: center; color: var(--accent-red);">
                                {error.get().unwrap_or_default()}
                            </div>
                        }
                    >
                        <Show
                            when=move || !addresses.get().is_empty()
                            fallback=|| view! {
                                <EmptyState
                                    icon="👛".to_string()
                                    title="暂无地址数据".to_string()
                                    description="选择一个链开始追踪聪明钱地址".to_string()
                                />
                            }
                        >
                            <div style="max-height: 600px; overflow-y: auto;">
                                {move || {
                                    addresses.get().into_iter().map(|addr| {
                                        let addr_str = addr.address.clone();
                                        view! {
                                            <AddressRow
                                                address=addr
                                                on_click=move |_| {
                                                    let nav = use_navigate();
                                                    nav(&format!("/addresses/{}", addr_str), Default::default());
                                                }
                                            />
                                        }
                                    }).collect_view()
                                }}
                            </div>
                        </Show>
                    </Show>
                </Show>
            </div>
        </PageContainer>
    }
}

/// 等级筛选按钮
#[component]
fn GradeFilterButton(
    label: &'static str,
    grade: Option<AddressGrade>,
    selected: RwSignal<Option<AddressGrade>>,
) -> impl IntoView {
    let is_active = move || selected.get() == grade;

    view! {
        <button
            style=move || format!(
                "padding: 6px 12px; border-radius: var(--radius-md);
                 font-size: 13px; font-weight: 500; cursor: pointer;
                 transition: all var(--transition-fast);
                 background: {}; color: {}; border: 1px solid {};",
                if is_active() { "var(--accent-cyan)" } else { "transparent" },
                if is_active() { "var(--bg-primary)" } else { "var(--text-secondary)" },
                if is_active() { "var(--accent-cyan)" } else { "var(--border-default)" }
            )
            on:click=move |_| selected.set(grade)
        >
            {label}
        </button>
    }
}

/// 地址行组件
#[component]
fn AddressRow(
    address: WalletAddress,
    on_click: impl Fn(()) + 'static,
) -> impl IntoView {
    let pnl_color = if address.stats.total_pnl >= 0.0 {
        "var(--accent-green)"
    } else {
        "var(--accent-red)"
    };

    view! {
        <div
            style="
                display: grid;
                grid-template-columns: 60px 1fr 100px 100px 120px 100px 80px;
                gap: var(--spacing-md);
                padding: var(--spacing-md) var(--spacing-lg);
                border-bottom: 1px solid var(--border-default);
                transition: background var(--transition-fast);
                cursor: pointer;
            "
            on:click=move |_| on_click(())
        >
            <div>
                <GradeBadge grade=address.grade />
            </div>
            <div style="display: flex; align-items: center; gap: var(--spacing-sm);">
                <span style="
                    font-family: 'JetBrains Mono', monospace;
                    color: var(--text-primary);
                    font-size: 13px;
                ">
                    {format_address(&address.address)}
                </span>
                <ChainBadge chain=address.chain />
                {address.label.map(|label| view! {
                    <span style="
                        background: var(--bg-tertiary);
                        padding: 2px 6px;
                        border-radius: var(--radius-sm);
                        font-size: 10px;
                        color: var(--text-muted);
                    ">
                        {label}
                    </span>
                })}
            </div>
            <div style="
                font-family: 'JetBrains Mono', monospace;
                color: var(--accent-cyan);
                font-weight: 600;
            ">
                {format!("{:.0}", address.score)}
            </div>
            <div style="color: var(--accent-green);">
                {format_percent(address.stats.win_rate)}
            </div>
            <div style=format!("color: {};", pnl_color)>
                {format_usd(address.stats.total_pnl)}
            </div>
            <div style="color: var(--text-secondary);">
                {address.stats.total_trades}
            </div>
            <div>
                <button style="
                    background: var(--bg-tertiary);
                    border: none;
                    padding: 4px 8px;
                    border-radius: var(--radius-sm);
                    color: var(--text-secondary);
                    font-size: 12px;
                    cursor: pointer;
                ">
                    "详情"
                </button>
            </div>
        </div>
    }
}

/// 地址详情页面
#[component]
pub fn AddressDetailPage() -> impl IntoView {
    let params = use_params_map();
    let app_state = use_app_state();

    let address_str = move || params.get().get("address").cloned().unwrap_or_default();

    // 数据状态
    let address = create_rw_signal(None::<WalletAddress>);
    let loading = create_rw_signal(true);
    let error = create_rw_signal(None::<String>);

    // 加载数据
    create_effect(move |_| {
        let addr = address_str();
        let chain = app_state.current_chain.get();

        if addr.is_empty() {
            return;
        }

        spawn_local(async move {
            loading.set(true);
            error.set(None);

            match AddressApi::get(&addr, Some(chain)).await {
                Ok(data) => {
                    address.set(Some(data));
                }
                Err(e) => {
                    error.set(Some(e.message));
                }
            }

            loading.set(false);
        });
    });

    view! {
        <PageContainer
            title="地址详情"
            description="查看地址的详细信息"
        >
            <Show
                when=move || !loading.get()
                fallback=|| view! { <Loading text="加载地址详情...".to_string() /> }
            >
                <Show
                    when=move || error.get().is_none()
                    fallback=move || view! {
                        <div style="
                            background: var(--bg-glass);
                            border-radius: var(--radius-xl);
                            padding: var(--spacing-xl);
                            border: 1px solid var(--border-default);
                            text-align: center;
                            color: var(--accent-red);
                        ">
                            {error.get().unwrap_or_default()}
                        </div>
                    }
                >
                    {move || address.get().map(|addr| view! {
                        <div style="display: flex; flex-direction: column; gap: var(--spacing-lg);">
                            // 头部信息
                            <div style="
                                background: var(--bg-glass);
                                border-radius: var(--radius-xl);
                                padding: var(--spacing-xl);
                                border: 1px solid var(--border-default);
                            ">
                                <div style="display: flex; align-items: center; gap: var(--spacing-md); margin-bottom: var(--spacing-lg);">
                                    <GradeBadge grade=addr.grade />
                                    <code style="
                                        font-size: 18px;
                                        color: var(--text-primary);
                                        font-family: 'JetBrains Mono', monospace;
                                    ">
                                        {addr.address.clone()}
                                    </code>
                                    <ChainBadge chain=addr.chain show_name=true />
                                </div>

                                // 统计数据
                                <div style="
                                    display: grid;
                                    grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
                                    gap: var(--spacing-lg);
                                ">
                                    <StatItem label="评分" value=format!("{:.0}", addr.score) color="var(--accent-cyan)" />
                                    <StatItem label="胜率" value=format_percent(addr.stats.win_rate) color="var(--accent-green)" />
                                    <StatItem
                                        label="总盈亏"
                                        value=format_usd(addr.stats.total_pnl)
                                        color={if addr.stats.total_pnl >= 0.0 { "var(--accent-green)" } else { "var(--accent-red)" }}
                                    />
                                    <StatItem label="交易数" value=format!("{}", addr.stats.total_trades) color="var(--text-primary)" />
                                    <StatItem label="活跃代币" value=format!("{}", addr.stats.active_tokens) color="var(--text-primary)" />
                                    <StatItem label="7日盈亏" value=format_usd(addr.stats.pnl_7d) color="var(--text-primary)" />
                                </div>
                            </div>

                            // 更多内容占位
                            <div style="
                                background: var(--bg-glass);
                                border-radius: var(--radius-xl);
                                padding: var(--spacing-xl);
                                border: 1px solid var(--border-default);
                                text-align: center;
                                color: var(--text-muted);
                            ">
                                "交易历史和持仓信息开发中..."
                            </div>
                        </div>
                    })}
                </Show>
            </Show>
        </PageContainer>
    }
}

/// 统计项组件
#[component]
fn StatItem(
    label: &'static str,
    value: String,
    color: &'static str,
) -> impl IntoView {
    view! {
        <div>
            <p style="color: var(--text-muted); font-size: 12px; margin-bottom: var(--spacing-xs);">
                {label}
            </p>
            <p style=format!(
                "color: {}; font-size: 20px; font-weight: 600; font-family: 'JetBrains Mono', monospace;",
                color
            )>
                {value}
            </p>
        </div>
    }
}
