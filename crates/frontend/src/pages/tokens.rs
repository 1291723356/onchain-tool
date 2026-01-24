//! 代币分析页面

use leptos::*;
use crate::components::layout::PageContainer;
use crate::components::common::EmptyState;
use crate::state::use_app_state;

/// 代币列表页面
#[component]
pub fn TokensPage() -> impl IntoView {
    let _app_state = use_app_state();

    view! {
        <PageContainer
            title="代币分析"
            description="分析代币风险与投资机会"
        >
            // 搜索和筛选
            <div style="
                display: flex;
                align-items: center;
                gap: var(--spacing-md);
                margin-bottom: var(--spacing-lg);
            ">
                // 搜索框
                <div style="
                    flex: 1;
                    max-width: 400px;
                    display: flex;
                    align-items: center;
                    gap: var(--spacing-sm);
                    background: var(--bg-secondary);
                    border: 1px solid var(--border-default);
                    border-radius: var(--radius-md);
                    padding: var(--spacing-sm) var(--spacing-md);
                ">
                    <span style="color: var(--text-muted);">"🔍"</span>
                    <input
                        type="text"
                        placeholder="输入代币地址或名称..."
                        style="
                            flex: 1;
                            background: transparent;
                            border: none;
                            outline: none;
                            color: var(--text-primary);
                            font-size: 14px;
                        "
                    />
                </div>

                // 风险筛选
                <select style="
                    background: var(--bg-secondary);
                    border: 1px solid var(--border-default);
                    border-radius: var(--radius-md);
                    padding: 8px 12px;
                    color: var(--text-primary);
                    font-size: 13px;
                    cursor: pointer;
                ">
                    <option>"全部风险等级"</option>
                    <option>"安全"</option>
                    <option>"低风险"</option>
                    <option>"中风险"</option>
                    <option>"高风险"</option>
                </select>
            </div>

            // 代币网格
            <div style="
                display: grid;
                grid-template-columns: repeat(auto-fill, minmax(320px, 1fr));
                gap: var(--spacing-md);
            ">
                <EmptyState
                    icon="🪙".to_string()
                    title="搜索代币".to_string()
                    description="输入代币地址或名称开始分析".to_string()
                />
            </div>
        </PageContainer>
    }
}

/// 代币详情页面
#[component]
pub fn TokenDetailPage() -> impl IntoView {
    let params = leptos_router::use_params_map();
    let chain = move || params.get().get("chain").cloned().unwrap_or_default();
    let address = move || params.get().get("address").cloned().unwrap_or_default();

    view! {
        <PageContainer
            title="代币详情"
            description="链上代币分析"
        >
            <div style="
                background: var(--bg-glass);
                border-radius: var(--radius-xl);
                padding: var(--spacing-xl);
                border: 1px solid var(--border-default);
            ">
                <p style="color: var(--text-secondary);">
                    "链: " <code style="color: var(--accent-cyan);">{chain}</code>
                </p>
                <p style="color: var(--text-secondary); margin-top: var(--spacing-sm);">
                    "地址: " <code style="color: var(--accent-cyan);">{address}</code>
                </p>
                <p style="color: var(--text-muted); margin-top: var(--spacing-md);">
                    "详情页面开发中..."
                </p>
            </div>
        </PageContainer>
    }
}
