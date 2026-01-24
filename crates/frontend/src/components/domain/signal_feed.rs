//! 实时信号流组件

use common::types::Signal as TradingSignal;
use leptos::*;
use crate::components::cards::SignalCard;
use crate::components::common::EmptyState;

/// 信号流组件
#[component]
pub fn SignalFeed(
    /// 信号列表
    signals: ReadSignal<Vec<TradingSignal>>,
    /// 最大显示数量
    #[prop(optional)]
    max_items: Option<usize>,
) -> impl IntoView {
    let max = max_items.unwrap_or(10);

    view! {
        <div style="display: flex; flex-direction: column; gap: var(--spacing-sm);">
            <Show
                when=move || !signals.get().is_empty()
                fallback=|| view! {
                    <EmptyState
                        icon="📡".to_string()
                        title="暂无信号".to_string()
                        description="等待新的交易信号...".to_string()
                    />
                }
            >
                {move || {
                    signals.get().into_iter().take(max).map(|signal| {
                        view! {
                            <SignalCard signal=signal.clone() />
                        }
                    }).collect_view()
                }}
            </Show>
        </div>
    }
}
