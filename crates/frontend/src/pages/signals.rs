//! AI 信号页面

use crate::components::common::EmptyState;
use crate::components::layout::PageContainer;
use crate::state::use_app_state;
use leptos::*;

/// 信号页面
#[component]
pub fn SignalsPage() -> impl IntoView {
    let _app_state = use_app_state();

    view! {
        <PageContainer
            title="AI 信号"
            description="智能分析生成的交易信号"
        >
            // 筛选和统计
            <div style="
                display: flex;
                align-items: center;
                justify-content: space-between;
                margin-bottom: var(--spacing-lg);
            ">
                // 信号类型筛选
                <div style="display: flex; gap: var(--spacing-xs); flex-wrap: wrap;">
                    {["全部", "聪明钱", "大额交易", "新币早期", "异常流动", "巨鲸"].iter().enumerate().map(|(i, filter)| {
                        let is_active = i == 0;
                        view! {
                            <button style=format!(
                                "padding: 6px 12px; border-radius: var(--radius-md);
                                 font-size: 13px; cursor: pointer;
                                 transition: all var(--transition-fast);
                                 background: {}; color: {}; border: 1px solid {};",
                                if is_active { "var(--accent-cyan)" } else { "transparent" },
                                if is_active { "var(--bg-primary)" } else { "var(--text-secondary)" },
                                if is_active { "var(--accent-cyan)" } else { "var(--border-default)" }
                            )>
                                {*filter}
                            </button>
                        }
                    }).collect_view()}
                </div>

                // 未读标记
                <div style="display: flex; align-items: center; gap: var(--spacing-sm);">
                    <label style="
                        display: flex;
                        align-items: center;
                        gap: var(--spacing-xs);
                        color: var(--text-secondary);
                        font-size: 13px;
                        cursor: pointer;
                    ">
                        <input type="checkbox" style="cursor: pointer;" />
                        "仅显示未读"
                    </label>
                </div>
            </div>

            // 信号列表
            <div style="
                display: flex;
                flex-direction: column;
                gap: var(--spacing-sm);
            ">
                <EmptyState
                    icon="📡".to_string()
                    title="暂无信号".to_string()
                    description="AI 正在分析链上数据，新信号将实时推送".to_string()
                />
            </div>
        </PageContainer>
    }
}
