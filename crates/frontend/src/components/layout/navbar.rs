//! Material Design 3 顶部导航栏

use leptos::*;
use crate::state::use_app_state;
use crate::components::domain::ChainSelector;
use crate::components::layout::sidebar::MobileMenuButton;

/// Material Design 3 导航栏组件
#[component]
pub fn Navbar() -> impl IntoView {
    let app_state = use_app_state();

    view! {
        <header style="
            height: var(--navbar-height);
            background: var(--md-surface-container);
            border-bottom: 1px solid var(--md-outline-variant);
            display: flex;
            align-items: center;
            justify-content: space-between;
            padding: 0 var(--spacing-md);
            position: sticky;
            top: 0;
            z-index: 100;
            gap: var(--spacing-md);
        ">
            // 左侧: 移动端菜单按钮 + 搜索框
            <div style="display: flex; align-items: center; gap: var(--spacing-sm); flex: 1; min-width: 0;">
                // 移动端菜单按钮
                <MobileMenuButton />

                // Material Design 3 搜索框
                <div
                    class="search-box md-search-bar"
                    style="
                        flex: 1;
                        max-width: 480px;
                        height: 48px;
                        display: flex;
                        align-items: center;
                        gap: var(--spacing-sm);
                        background: var(--md-surface-container-high);
                        border-radius: var(--md-shape-extra-large);
                        padding: 0 var(--spacing-md);
                        transition: box-shadow var(--transition-fast);
                    "
                >
                    <span class="material-symbols-outlined" style="color: var(--md-on-surface-variant); font-size: 20px;">"search"</span>
                    <input
                        type="text"
                        placeholder="搜索地址或代币..."
                        style="
                            flex: 1;
                            background: transparent;
                            border: none;
                            outline: none;
                            color: var(--md-on-surface);
                            font-size: var(--md-typescale-body-large);
                            min-width: 0;
                        "
                    />
                    <kbd
                        class="search-shortcut"
                        style="
                            background: var(--md-surface-container-highest);
                            padding: 4px 8px;
                            border-radius: var(--md-shape-extra-small);
                            font-size: var(--md-typescale-label-small);
                            color: var(--md-on-surface-variant);
                            font-family: inherit;
                        "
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
                // WebSocket 状态 - Material Design 3 风格
                <div
                    class="ws-status"
                    style="display: flex; align-items: center; gap: var(--spacing-sm);"
                >
                    <span style=move || format!(
                        "width: 8px; height: 8px; border-radius: 50%; background: {};",
                        if app_state.ws_connected.get() { "var(--md-success)" } else { "var(--md-error)" }
                    )></span>
                    <span
                        class="ws-status-text"
                        style="color: var(--md-on-surface-variant); font-size: var(--md-typescale-label-medium);"
                    >
                        {move || if app_state.ws_connected.get() { "已连接" } else { "未连接" }}
                    </span>
                </div>

                // 未读信号 - Material Design 3 Badge
                <Show when=move || { app_state.unread_signals.get() > 0 }>
                    <a
                        href="/signals"
                        class="md-state-layer"
                        style="
                            display: flex;
                            align-items: center;
                            gap: var(--spacing-xs);
                            background: var(--md-primary);
                            color: var(--md-on-primary);
                            padding: 6px 12px;
                            border-radius: var(--md-shape-full);
                            font-size: var(--md-typescale-label-medium);
                            font-weight: 500;
                            text-decoration: none;
                            min-width: 48px;
                            min-height: 32px;
                            justify-content: center;
                            position: relative;
                            overflow: hidden;
                        "
                    >
                        <span class="material-symbols-outlined" style="font-size: 18px;">"notifications"</span>
                        <span>{move || app_state.unread_signals.get()}</span>
                    </a>
                </Show>
            </div>
        </header>

        // 响应式样式
        <style>
            {"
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
