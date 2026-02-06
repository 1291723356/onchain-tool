//! Glassmorphism 顶部导航栏

use crate::components::domain::ChainSelector;
use crate::components::layout::sidebar::MobileMenuButton;
use crate::state::use_app_state;
use leptos::*;

/// Glassmorphism 导航栏组件
#[component]
pub fn Navbar() -> impl IntoView {
    let app_state = use_app_state();

    view! {
        <header class="navbar" style="gap: var(--spacing-md);">
            // 左侧: 移动端菜单按钮 + 搜索框
            <div style="display: flex; align-items: center; gap: var(--spacing-sm); flex: 1; min-width: 0;">
                // 移动端菜单按钮
                <MobileMenuButton />

                // 搜索框
                <div
                    class="search-box glass-subtle"
                    style="
                        flex: 1;
                        max-width: 480px;
                        height: 44px;
                        display: flex;
                        align-items: center;
                        gap: var(--spacing-sm);
                        border-radius: var(--radius-full);
                        padding: 0 var(--spacing-md);
                        transition: all var(--transition-fast);
                    "
                >
                    <span class="material-symbols-outlined" style="color: hsl(var(--muted-foreground)); font-size: 20px;">"search"</span>
                    <input
                        type="text"
                        placeholder="搜索地址或代币..."
                        class="input-glass"
                        style="
                            flex: 1;
                            background: transparent;
                            border: none;
                            outline: none;
                            color: hsl(var(--foreground));
                            font-size: 0.875rem;
                            min-width: 0;
                            height: 100%;
                        "
                    />
                    <kbd
                        class="search-shortcut badge badge-secondary"
                        style="font-family: inherit;"
                    >"/"</kbd>
                </div>
            </div>

            // 中间: 链选择器
            <div style="display: flex; align-items: center; gap: var(--spacing-md); flex-shrink: 0;">
                <ChainSelector />
            </div>

            // 右侧: 状态指示器
            <div
                class="status-indicators"
                style="display: flex; align-items: center; gap: var(--spacing-md); flex-shrink: 0;"
            >
                // WebSocket 状态
                <div
                    class="ws-status"
                    style="display: flex; align-items: center; gap: var(--spacing-sm);"
                >
                    <span style=move || format!(
                        "width: 8px; height: 8px; border-radius: 50%; background: {};",
                        if app_state.ws_connected.get() { "hsl(var(--success))" } else { "hsl(0 84% 60%)" }
                    )></span>
                    <span
                        class="ws-status-text"
                        style="color: hsl(var(--muted-foreground)); font-size: 0.75rem;"
                    >
                        {move || if app_state.ws_connected.get() { "已连接" } else { "未连接" }}
                    </span>
                </div>

                // 未读信号
                <Show when=move || { app_state.unread_signals.get() > 0 }>
                    <a
                        href="/signals"
                        class="badge badge-default animate-pulse"
                        style="
                            display: flex;
                            align-items: center;
                            gap: var(--spacing-xs);
                            padding: 6px 12px;
                            text-decoration: none;
                        "
                    >
                        <span class="material-symbols-outlined" style="font-size: 16px;">"notifications"</span>
                        <span>{move || app_state.unread_signals.get()}</span>
                    </a>
                </Show>
            </div>
        </header>

        // 响应式样式
        <style>
            {"
            .search-box:focus-within {
                border-color: hsl(var(--primary) / 0.5);
                box-shadow: 0 0 0 2px hsl(var(--primary) / 0.1);
            }

            @media (max-width: 768px) {
                .search-box {
                    max-width: none !important;
                }
                .search-shortcut {
                    display: none !important;
                }
                .ws-status-text {
                    display: none !important;
                }
            }

            @media (max-width: 480px) {
                .search-box {
                    display: none !important;
                }
                .ws-status {
                    display: none !important;
                }
            }
            "}
        </style>
    }
}
