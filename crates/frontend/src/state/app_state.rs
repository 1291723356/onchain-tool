//! 全局应用状态

use common::types::{Chain, Signal};
use leptos::*;
use std::collections::VecDeque;

/// 全局应用状态
#[derive(Clone, Copy)]
pub struct AppState {
    /// 当前选中的链
    pub current_chain: RwSignal<Chain>,
    /// WebSocket 连接状态
    pub ws_connected: RwSignal<bool>,
    /// 未读信号数量
    pub unread_signals: RwSignal<u32>,
    /// 全局加载状态
    pub is_loading: RwSignal<bool>,
    /// 全局错误消息
    pub error: RwSignal<Option<String>>,
    /// 侧边栏是否折叠
    pub sidebar_collapsed: RwSignal<bool>,
}

impl AppState {
    /// 创建新的应用状态
    pub fn new() -> Self {
        Self {
            current_chain: create_rw_signal(Chain::Solana),
            ws_connected: create_rw_signal(false),
            unread_signals: create_rw_signal(0),
            is_loading: create_rw_signal(false),
            error: create_rw_signal(None),
            sidebar_collapsed: create_rw_signal(false),
        }
    }

    /// 设置错误消息
    pub fn set_error(&self, msg: impl Into<String>) {
        self.error.set(Some(msg.into()));
    }

    /// 清除错误消息
    pub fn clear_error(&self) {
        self.error.set(None);
    }

    /// 切换侧边栏折叠状态
    pub fn toggle_sidebar(&self) {
        self.sidebar_collapsed.update(|v| *v = !*v);
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

/// 实时信号状态
#[derive(Clone)]
pub struct SignalsState {
    /// 最近的信号 (最多 100 条)
    pub signals: RwSignal<VecDeque<Signal>>,
}

impl SignalsState {
    /// 创建新的信号状态
    pub fn new() -> Self {
        Self {
            signals: create_rw_signal(VecDeque::with_capacity(100)),
        }
    }

    /// 添加新信号
    pub fn add_signal(&self, signal: Signal) {
        self.signals.update(|signals| {
            signals.push_front(signal);
            if signals.len() > 100 {
                signals.pop_back();
            }
        });
    }

    /// 清空所有信号
    pub fn clear(&self) {
        self.signals.update(|signals| signals.clear());
    }
}

impl Default for SignalsState {
    fn default() -> Self {
        Self::new()
    }
}

/// 获取全局应用状态
pub fn use_app_state() -> AppState {
    expect_context::<AppState>()
}
