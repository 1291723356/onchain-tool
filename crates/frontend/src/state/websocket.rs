//! WebSocket 连接管理

use common::types::{Signal, WsMessage};
use futures::StreamExt;
use gloo_net::websocket::{futures::WebSocket, Message};
use gloo_timers::callback::{Interval, Timeout};
use leptos::*;
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen_futures::spawn_local;

/// WebSocket 连接状态
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WsConnectionState {
    Disconnected,
    Connecting,
    Connected,
    Reconnecting,
}

/// WebSocket 管理器状态
#[derive(Clone)]
pub struct WsState {
    /// 连接状态
    pub connection_state: RwSignal<WsConnectionState>,
    /// 最新信号列表
    pub signals: RwSignal<Vec<Signal>>,
    /// 未读信号数量
    pub unread_count: RwSignal<u32>,
    /// 最后一次心跳时间
    pub last_heartbeat: RwSignal<Option<f64>>,
    /// 重连次数
    pub reconnect_attempts: RwSignal<u32>,
}

impl WsState {
    pub fn new() -> Self {
        Self {
            connection_state: create_rw_signal(WsConnectionState::Disconnected),
            signals: create_rw_signal(Vec::new()),
            unread_count: create_rw_signal(0),
            last_heartbeat: create_rw_signal(None),
            reconnect_attempts: create_rw_signal(0),
        }
    }

    /// 添加新信号
    pub fn add_signal(&self, signal: Signal) {
        self.signals.update(|signals| {
            signals.insert(0, signal);
            // 保留最近 100 条
            if signals.len() > 100 {
                signals.truncate(100);
            }
        });
        self.unread_count.update(|c| *c += 1);
    }

    /// 标记所有信号为已读
    pub fn mark_all_read(&self) {
        self.unread_count.set(0);
    }

    /// 是否已连接
    pub fn is_connected(&self) -> bool {
        self.connection_state.get() == WsConnectionState::Connected
    }
}

impl Default for WsState {
    fn default() -> Self {
        Self::new()
    }
}

/// WebSocket 管理器
pub struct WebSocketManager {
    state: WsState,
    ws_url: String,
    heartbeat_interval: Rc<RefCell<Option<Interval>>>,
    reconnect_timeout: Rc<RefCell<Option<Timeout>>>,
}

impl WebSocketManager {
    /// 创建新的 WebSocket 管理器
    pub fn new(state: WsState) -> Self {
        // 构建 WebSocket URL
        let window = web_sys::window().expect("no window");
        let location = window.location();
        let protocol = location.protocol().unwrap_or_default();
        let host = location.host().unwrap_or_default();

        let ws_protocol = if protocol == "https:" { "wss:" } else { "ws:" };
        let ws_url = format!("{}//{}/ws/signals", ws_protocol, host);

        Self {
            state,
            ws_url,
            heartbeat_interval: Rc::new(RefCell::new(None)),
            reconnect_timeout: Rc::new(RefCell::new(None)),
        }
    }

    /// 连接到 WebSocket 服务器
    pub fn connect(&self) {
        let state = self.state.clone();
        let ws_url = self.ws_url.clone();
        let heartbeat_interval = self.heartbeat_interval.clone();
        let reconnect_timeout = self.reconnect_timeout.clone();

        state.connection_state.set(WsConnectionState::Connecting);

        spawn_local(async move {
            log::info(&format!("Connecting to WebSocket: {}", ws_url));

            match WebSocket::open(&ws_url) {
                Ok(ws) => {
                    state.connection_state.set(WsConnectionState::Connected);
                    state.reconnect_attempts.set(0);
                    log::info("WebSocket connected successfully");

                    let (_write, mut read) = ws.split();

                    // 启动心跳
                    let state_clone = state.clone();
                    let interval = Interval::new(30_000, move || {
                        let now = js_sys::Date::now();
                        state_clone.last_heartbeat.set(Some(now));
                    });
                    *heartbeat_interval.borrow_mut() = Some(interval);

                    // 处理接收消息
                    while let Some(msg) = read.next().await {
                        match msg {
                            Ok(Message::Text(text)) => {
                                if let Ok(ws_msg) = serde_json::from_str::<WsMessage>(&text) {
                                    Self::handle_message(&state, ws_msg);
                                }
                            }
                            Ok(Message::Bytes(bytes)) => {
                                if let Ok(text) = String::from_utf8(bytes) {
                                    if let Ok(ws_msg) = serde_json::from_str::<WsMessage>(&text) {
                                        Self::handle_message(&state, ws_msg);
                                    }
                                }
                            }
                            Err(e) => {
                                log::error(&format!("WebSocket error: {:?}", e));
                                break;
                            }
                        }
                    }

                    // 连接断开
                    state.connection_state.set(WsConnectionState::Disconnected);
                    *heartbeat_interval.borrow_mut() = None;

                    // 自动重连
                    Self::schedule_reconnect(state, reconnect_timeout);
                }
                Err(e) => {
                    log::error(&format!("WebSocket connection failed: {:?}", e));
                    state.connection_state.set(WsConnectionState::Disconnected);

                    // 自动重连
                    Self::schedule_reconnect(state, reconnect_timeout);
                }
            }
        });
    }

    /// 处理 WebSocket 消息
    fn handle_message(state: &WsState, msg: WsMessage) {
        match msg {
            WsMessage::NewSignal(signal) => {
                log::info(&format!(
                    "New signal received: {} - {}",
                    signal.token_symbol, signal.signal_type
                ));
                state.add_signal(signal);
            }
            WsMessage::PriceUpdate {
                token_address,
                chain,
                price,
                change_24h: _,
            } => {
                log::info(&format!(
                    "Price update: {} on {:?} = ${:.6}",
                    token_address, chain, price
                ));
                // TODO: 更新价格缓存
            }
            WsMessage::Ping => {
                log::info("Received ping");
            }
            WsMessage::Pong => {
                let now = js_sys::Date::now();
                state.last_heartbeat.set(Some(now));
            }
            WsMessage::Subscribed { channels } => {
                log::info(&format!("Subscribed to channels: {:?}", channels));
            }
            WsMessage::Error { message } => {
                log::error(&format!("WebSocket error message: {}", message));
            }
        }
    }

    /// 安排重连
    fn schedule_reconnect(state: WsState, reconnect_timeout: Rc<RefCell<Option<Timeout>>>) {
        let attempts = state.reconnect_attempts.get();

        // 指数退避，最大 30 秒
        let delay = std::cmp::min(1000 * 2u32.pow(attempts), 30000);

        state.connection_state.set(WsConnectionState::Reconnecting);
        state.reconnect_attempts.update(|a| *a += 1);

        log::info(&format!(
            "Scheduling reconnect in {}ms (attempt {})",
            delay,
            attempts + 1
        ));

        let timeout = Timeout::new(delay, move || {
            let new_manager = WebSocketManager::new(state.clone());
            new_manager.connect();
        });

        *reconnect_timeout.borrow_mut() = Some(timeout);
    }

    /// 断开连接
    pub fn disconnect(&self) {
        *self.heartbeat_interval.borrow_mut() = None;
        *self.reconnect_timeout.borrow_mut() = None;
        self.state
            .connection_state
            .set(WsConnectionState::Disconnected);
    }
}

/// 创建 WebSocket 上下文
pub fn provide_websocket_context() -> WsState {
    let state = WsState::new();
    provide_context(state.clone());

    // 自动连接
    let manager = WebSocketManager::new(state.clone());
    manager.connect();

    state
}

/// 获取 WebSocket 状态
pub fn use_websocket() -> WsState {
    expect_context::<WsState>()
}

/// 日志工具
pub mod log {
    pub fn info(msg: &str) {
        web_sys::console::log_1(&format!("[WS] {}", msg).into());
    }

    pub fn error(msg: &str) {
        web_sys::console::error_1(&format!("[WS] {}", msg).into());
    }

    pub fn warn(msg: &str) {
        web_sys::console::warn_1(&format!("[WS] {}", msg).into());
    }
}
