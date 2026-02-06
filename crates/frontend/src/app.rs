//! 主应用组件和路由配置

use leptos::*;
use leptos_router::*;

use crate::components::common::{provide_toast_context, ToastContainer};
use crate::components::layout::{Navbar, Sidebar};
use crate::pages::*;
use crate::state::{provide_websocket_context, AppState};

/// 主应用组件
#[component]
pub fn App() -> impl IntoView {
    // 提供全局状态
    let app_state = AppState::new();
    provide_context(app_state);

    // 提供 Toast 上下文
    provide_toast_context();

    // 提供 WebSocket 上下文并自动连接
    let ws_state = provide_websocket_context();

    // 同步 WebSocket 状态到 AppState
    create_effect(move |_| {
        let connected = ws_state.is_connected();
        app_state.ws_connected.set(connected);
        app_state.unread_signals.set(ws_state.unread_count.get());
    });

    view! {
        <Router>
            <div style="display: flex; height: 100vh; overflow: hidden;">
                <Sidebar />
                <div style="flex: 1; display: flex; flex-direction: column; overflow: hidden; min-width: 0;">
                    <Navbar />
                    <main style="flex: 1; overflow-y: auto; background: var(--bg-primary);">
                        <Routes>
                            <Route path="/" view=DashboardPage />
                            <Route path="/addresses" view=AddressesPage />
                            <Route path="/addresses/:address" view=AddressDetailPage />
                            <Route path="/tokens" view=TokensPage />
                            <Route path="/tokens/:chain/:address" view=TokenDetailPage />
                            <Route path="/trending" view=TrendingPage />
                            <Route path="/discovery" view=DiscoveryPage />
                            <Route path="/signals" view=SignalsPage />
                            <Route path="/*any" view=NotFoundPage />
                        </Routes>
                    </main>
                </div>
            </div>

            // Toast 容器
            <ToastContainer />
        </Router>
    }
}
