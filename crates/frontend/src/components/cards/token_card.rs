//! 代币卡片

use crate::components::badges::{ChainBadge, RiskBadge};
use crate::components::cards::GlassCard;
use crate::utils::format::{format_number, format_percent, format_usd};
use common::types::Token;
use leptos::*;

/// 代币卡片组件
#[component]
pub fn TokenCard(
    /// 代币数据
    token: Token,
    /// 点击事件
    #[prop(optional)]
    on_click: Option<Callback<Token>>,
) -> impl IntoView {
    let token_for_click = token.clone();

    let price_change_color = if token.price_change_24h >= 0.0 {
        "var(--accent-green)"
    } else {
        "var(--accent-red)"
    };

    let price_change_icon = if token.price_change_24h >= 0.0 {
        "↑"
    } else {
        "↓"
    };

    let click_handler: Option<Callback<()>> = on_click.map(move |cb| {
        let t = token_for_click.clone();
        Callback::new(move |_: ()| cb.call(t.clone()))
    });

    view! {
        <GlassCard on_click=click_handler.unwrap_or_else(|| Callback::new(|_| {}))>
            <div style="display: flex; flex-direction: column; gap: var(--spacing-md);">
                // 头部: 代币信息
                <div style="display: flex; align-items: center; gap: var(--spacing-md);">
                    // 代币图标占位
                    <div style="
                        width: 40px; height: 40px;
                        background: var(--bg-tertiary);
                        border-radius: var(--radius-full);
                        display: flex; align-items: center; justify-content: center;
                        font-size: 18px;
                    ">
                        {token.symbol.chars().next().unwrap_or('?')}
                    </div>
                    <div style="flex: 1; min-width: 0;">
                        <div style="display: flex; align-items: center; gap: var(--spacing-sm);">
                            <span style="font-weight: 600; color: var(--text-primary);">
                                {token.symbol.clone()}
                            </span>
                            <ChainBadge chain=token.chain />
                            <RiskBadge level=token.risk_level show_label=true />
                        </div>
                        <p style="
                            color: var(--text-secondary);
                            font-size: 12px;
                            overflow: hidden;
                            text-overflow: ellipsis;
                            white-space: nowrap;
                        ">
                            {token.name.clone()}
                        </p>
                    </div>
                </div>

                // 价格信息
                <div style="display: flex; align-items: baseline; gap: var(--spacing-sm);">
                    <span style="
                        font-size: 24px;
                        font-weight: 700;
                        color: var(--text-primary);
                        font-family: 'JetBrains Mono', monospace;
                    ">
                        {format_usd(token.price_usd)}
                    </span>
                    <span style=format!("color: {}; font-size: 14px;", price_change_color)>
                        {price_change_icon} {format_percent(token.price_change_24h.abs())}
                    </span>
                </div>

                // 统计数据
                <div style="
                    display: grid;
                    grid-template-columns: repeat(3, 1fr);
                    gap: var(--spacing-sm);
                    padding-top: var(--spacing-sm);
                    border-top: 1px solid var(--border-default);
                ">
                    <div>
                        <p style="color: var(--text-muted); font-size: 11px;">"市值"</p>
                        <p style="color: var(--text-primary); font-size: 13px; font-weight: 500;">
                            {format_number(token.market_cap)}
                        </p>
                    </div>
                    <div>
                        <p style="color: var(--text-muted); font-size: 11px;">"24h 交易量"</p>
                        <p style="color: var(--text-primary); font-size: 13px; font-weight: 500;">
                            {format_number(token.volume_24h)}
                        </p>
                    </div>
                    <div>
                        <p style="color: var(--text-muted); font-size: 11px;">"持有人"</p>
                        <p style="color: var(--text-primary); font-size: 13px; font-weight: 500;">
                            {format_number(token.holders as f64)}
                        </p>
                    </div>
                </div>
            </div>
        </GlassCard>
    }
}
