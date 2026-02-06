//! 地址卡片

use crate::components::badges::{ChainBadge, GradeBadge};
use crate::components::cards::GlassCard;
use crate::utils::format::{format_address, format_percent, format_usd};
use common::types::WalletAddress;
use leptos::*;

/// 地址卡片组件
#[component]
pub fn AddressCard(
    /// 地址数据
    address: WalletAddress,
    /// 点击事件
    #[prop(optional)]
    on_click: Option<Callback<WalletAddress>>,
) -> impl IntoView {
    let address_for_click = address.clone();

    let pnl_color = if address.stats.total_pnl >= 0.0 {
        "var(--accent-green)"
    } else {
        "var(--accent-red)"
    };

    let click_handler: Option<Callback<()>> = on_click.map(move |cb| {
        let a = address_for_click.clone();
        Callback::new(move |_: ()| cb.call(a.clone()))
    });

    view! {
        <GlassCard on_click=click_handler.unwrap_or_else(|| Callback::new(|_| {}))>
            <div style="display: flex; flex-direction: column; gap: var(--spacing-md);">
                // 头部: 地址信息
                <div style="display: flex; align-items: center; justify-content: space-between;">
                    <div style="display: flex; align-items: center; gap: var(--spacing-sm);">
                        <GradeBadge grade=address.grade />
                        <span style="
                            font-family: 'JetBrains Mono', monospace;
                            color: var(--text-primary);
                            font-size: 14px;
                        ">
                            {format_address(&address.address)}
                        </span>
                        <ChainBadge chain=address.chain />
                    </div>
                    {address.label.clone().map(|label| view! {
                        <span style="
                            background: var(--bg-tertiary);
                            padding: 2px 8px;
                            border-radius: var(--radius-sm);
                            font-size: 11px;
                            color: var(--text-secondary);
                        ">
                            {label}
                        </span>
                    })}
                </div>

                // 评分
                <div style="display: flex; align-items: center; gap: var(--spacing-md);">
                    <div>
                        <p style="color: var(--text-muted); font-size: 11px;">"评分"</p>
                        <p style="
                            font-size: 28px;
                            font-weight: 700;
                            color: var(--accent-cyan);
                            font-family: 'JetBrains Mono', monospace;
                        ">
                            {format!("{:.0}", address.score)}
                        </p>
                    </div>
                    <div style="flex: 1;">
                        <div style="
                            height: 8px;
                            background: var(--bg-tertiary);
                            border-radius: var(--radius-full);
                            overflow: hidden;
                        ">
                            <div style=format!(
                                "height: 100%; width: {}%; background: var(--accent-cyan);
                                 border-radius: var(--radius-full);",
                                address.score
                            )></div>
                        </div>
                    </div>
                </div>

                // 统计数据
                <div style="
                    display: grid;
                    grid-template-columns: repeat(4, 1fr);
                    gap: var(--spacing-sm);
                    padding-top: var(--spacing-sm);
                    border-top: 1px solid var(--border-default);
                ">
                    <div>
                        <p style="color: var(--text-muted); font-size: 11px;">"胜率"</p>
                        <p style="color: var(--accent-green); font-size: 14px; font-weight: 600;">
                            {format_percent(address.stats.win_rate)}
                        </p>
                    </div>
                    <div>
                        <p style="color: var(--text-muted); font-size: 11px;">"总盈亏"</p>
                        <p style=format!("color: {}; font-size: 14px; font-weight: 600;", pnl_color)>
                            {format_usd(address.stats.total_pnl)}
                        </p>
                    </div>
                    <div>
                        <p style="color: var(--text-muted); font-size: 11px;">"交易数"</p>
                        <p style="color: var(--text-primary); font-size: 14px; font-weight: 600;">
                            {address.stats.total_trades}
                        </p>
                    </div>
                    <div>
                        <p style="color: var(--text-muted); font-size: 11px;">"活跃代币"</p>
                        <p style="color: var(--text-primary); font-size: 14px; font-weight: 600;">
                            {address.stats.active_tokens}
                        </p>
                    </div>
                </div>
            </div>
        </GlassCard>
    }
}
