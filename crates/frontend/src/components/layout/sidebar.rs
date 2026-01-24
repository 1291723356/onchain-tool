//! Material Design 3 侧边导航栏

use leptos::*;
use leptos_router::*;
use crate::state::use_app_state;

/// 导航项 - 使用 Material Symbols 图标
struct NavItem {
    path: &'static str,
    icon: &'static str,
    label: &'static str,
}

const NAV_ITEMS: &[NavItem] = &[
    NavItem { path: "/", icon: "dashboard", label: "仪表盘" },
    NavItem { path: "/addresses", icon: "account_balance_wallet", label: "聪明钱" },
    NavItem { path: "/tokens", icon: "token", label: "代币分析" },
    NavItem { path: "/trending", icon: "trending_up", label: "趋势" },
    NavItem { path: "/discovery", icon: "explore", label: "新币发现" },
    NavItem { path: "/signals", icon: "sensors", label: "AI 信号" },
];

/// 移动端侧边栏状态
#[derive(Clone, Copy)]
pub struct MobileSidebarState {
    pub is_open: RwSignal<bool>,
}

impl MobileSidebarState {
    pub fn new() -> Self {
        Self {
            is_open: create_rw_signal(false),
        }
    }

    pub fn toggle(&self) {
        self.is_open.update(|v| *v = !*v);
    }

    pub fn open(&self) {
        self.is_open.set(true);
    }

    pub fn close(&self) {
        self.is_open.set(false);
    }
}

impl Default for MobileSidebarState {
    fn default() -> Self {
        Self::new()
    }
}

/// 提供移动端侧边栏上下文
pub fn provide_mobile_sidebar() -> MobileSidebarState {
    let state = MobileSidebarState::new();
    provide_context(state);
    state
}

/// 获取移动端侧边栏状态
pub fn use_mobile_sidebar() -> MobileSidebarState {
    use_context::<MobileSidebarState>().unwrap_or_else(MobileSidebarState::new)
}

/// Material Design 3 侧边栏组件
#[component]
pub fn Sidebar() -> impl IntoView {
    let app_state = use_app_state();
    let location = use_location();

    // 移动端状态
    let mobile_state = provide_mobile_sidebar();

    let is_collapsed = move || app_state.sidebar_collapsed.get();
    let is_mobile_open = move || mobile_state.is_open.get();

    // 点击导航项后关闭移动端侧边栏
    let close_mobile = move || mobile_state.close();

    view! {
        <>
            // 移动端遮罩 - Material Design 3 Scrim
            <div
                class="sidebar-overlay"
                style=move || format!(
                    "display: {}; position: fixed; inset: 0;
                     background: rgba(0, 0, 0, 0.32); z-index: 999;
                     transition: opacity var(--transition-normal);",
                    if is_mobile_open() { "block" } else { "none" }
                )
                on:click=move |_| close_mobile()
            ></div>

            // Material Design 3 Navigation Drawer
            <aside
                class="sidebar"
                style=move || {
                    let base_style = format!(
                        "height: 100vh; background: var(--md-surface-container);
                         border-right: none; display: flex;
                         flex-direction: column; transition: all var(--transition-normal);
                         overflow: hidden; z-index: 1000;"
                    );

                    // 桌面端样式
                    let desktop_style = format!(
                        "width: {}; min-width: {};",
                        if is_collapsed() { "80px" } else { "var(--sidebar-width)" },
                        if is_collapsed() { "80px" } else { "var(--sidebar-width)" }
                    );

                    format!("{} {}", base_style, desktop_style)
                }
            >
                // Logo 区域
                <div style="
                    height: var(--navbar-height);
                    display: flex;
                    align-items: center;
                    justify-content: space-between;
                    padding: 0 var(--spacing-md);
                ">
                    <a href="/" style="
                        display: flex;
                        align-items: center;
                        gap: var(--spacing-sm);
                        text-decoration: none;
                    ">
                        <span class="material-symbols-outlined" style="font-size: 28px; color: var(--md-primary);">
                            "link"
                        </span>
                        <Show when=move || !is_collapsed()>
                            <span style="
                                font-size: var(--md-typescale-title-large);
                                font-weight: 500;
                                color: var(--md-on-surface);
                                white-space: nowrap;
                            ">"链上神器"</span>
                        </Show>
                    </a>

                    // 移动端关闭按钮
                    <button
                        class="mobile-close-btn"
                        style="
                            display: none;
                            background: none; border: none;
                            color: var(--md-on-surface-variant); cursor: pointer;
                            padding: var(--spacing-sm);
                            border-radius: var(--md-shape-full);
                        "
                        on:click=move |_| close_mobile()
                    >
                        <span class="material-symbols-outlined">"close"</span>
                    </button>
                </div>

                // Material Design 3 Navigation Items
                <nav style="flex: 1; padding: var(--spacing-sm) var(--spacing-md); overflow-y: auto;">
                    <ul style="list-style: none; display: flex; flex-direction: column; gap: 4px;">
                        {NAV_ITEMS.iter().map(|item| {
                            let path = item.path;
                            let icon = item.icon;
                            let label = item.label;
                            let is_active = move || {
                                let pathname = location.pathname.get();
                                if path == "/" {
                                    pathname == "/"
                                } else {
                                    pathname.starts_with(path)
                                }
                            };

                            view! {
                                <li>
                                    <a
                                        href=path
                                        class="md-state-layer"
                                        style=move || format!(
                                            "display: flex; align-items: center; gap: var(--spacing-md);
                                             padding: var(--spacing-md);
                                             border-radius: var(--md-shape-full);
                                             text-decoration: none; transition: all var(--transition-fast);
                                             background: {}; color: {}; min-height: 56px;
                                             position: relative; overflow: hidden;
                                             {}",
                                            if is_active() { "var(--md-secondary-container)" } else { "transparent" },
                                            if is_active() { "var(--md-on-secondary-container)" } else { "var(--md-on-surface-variant)" },
                                            if is_collapsed() { "justify-content: center; padding: var(--spacing-md) 0;" } else { "" }
                                        )
                                        on:click=move |_| close_mobile()
                                    >
                                        <span
                                            class=move || format!(
                                                "material-symbols-outlined{}",
                                                if is_active() { " filled" } else { "" }
                                            )
                                            style="font-size: 24px;"
                                        >
                                            {icon}
                                        </span>
                                        <Show when=move || !is_collapsed()>
                                            <span style="
                                                font-size: var(--md-typescale-label-large);
                                                font-weight: 500;
                                                white-space: nowrap;
                                            ">{label}</span>
                                        </Show>
                                    </a>
                                </li>
                            }
                        }).collect_view()}
                    </ul>
                </nav>

                // 分隔线
                <div style="
                    height: 1px;
                    background: var(--md-outline-variant);
                    margin: 0 var(--spacing-md);
                "></div>

                // 折叠按钮 (仅桌面端) - Material Design 3 风格
                <div
                    class="collapse-btn-container"
                    style="padding: var(--spacing-md);"
                >
                    <button
                        class="md-state-layer"
                        on:click=move |_| app_state.toggle_sidebar()
                        style=move || format!(
                            "width: 100%;
                            display: flex;
                            align-items: center;
                            justify-content: center;
                            gap: var(--spacing-sm);
                            padding: var(--spacing-sm) var(--spacing-md);
                            background: transparent;
                            border: 1px solid var(--md-outline-variant);
                            border-radius: var(--md-shape-full);
                            color: var(--md-on-surface-variant);
                            cursor: pointer;
                            transition: all var(--transition-fast);
                            min-height: 40px;
                            position: relative;
                            overflow: hidden;
                            {}",
                            if is_collapsed() { "padding: var(--spacing-sm);" } else { "" }
                        )
                    >
                        <span class="material-symbols-outlined" style="font-size: 20px;">
                            {move || if is_collapsed() { "chevron_right" } else { "chevron_left" }}
                        </span>
                        <Show when=move || !is_collapsed()>
                            <span style="font-size: var(--md-typescale-label-medium);">"收起侧栏"</span>
                        </Show>
                    </button>
                </div>
            </aside>

            // 移动端样式注入
            <style>
                {"
                @media (max-width: 768px) {
                    .sidebar {
                        position: fixed !important;
                        left: -300px !important;
                        width: 300px !important;
                        min-width: 300px !important;
                        border-radius: 0 var(--md-shape-large) var(--md-shape-large) 0;
                        box-shadow: var(--md-elevation-3);
                    }
                    .sidebar-overlay.visible + .sidebar,
                    .sidebar:has(~ .sidebar-overlay[style*='block']) {
                        left: 0 !important;
                    }
                    .collapse-btn-container {
                        display: none !important;
                    }
                    .mobile-close-btn {
                        display: flex !important;
                        align-items: center;
                        justify-content: center;
                    }
                }
                "}
            </style>
        </>
    }
}

/// Material Design 3 移动端菜单按钮组件
#[component]
pub fn MobileMenuButton() -> impl IntoView {
    let mobile_state = use_mobile_sidebar();

    view! {
        <button
            class="mobile-menu-btn md-state-layer"
            style="
                display: none;
                background: none; border: none;
                color: var(--md-on-surface); cursor: pointer;
                padding: var(--spacing-sm);
                min-width: 48px; min-height: 48px;
                align-items: center; justify-content: center;
                border-radius: var(--md-shape-full);
                position: relative;
                overflow: hidden;
            "
            on:click=move |_| mobile_state.toggle()
        >
            <span class="material-symbols-outlined" style="font-size: 24px;">"menu"</span>
        </button>
        <style>
            {"
            @media (max-width: 768px) {
                .mobile-menu-btn {
                    display: flex !important;
                }
            }
            "}
        </style>
    }
}
