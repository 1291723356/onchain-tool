//! Material Design 3 Snackbar/Toast 通知组件

use gloo_timers::callback::Timeout;
use leptos::*;
use std::collections::VecDeque;

/// Toast 类型
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ToastType {
    Success,
    Error,
    Warning,
    Info,
}

impl ToastType {
    fn icon(&self) -> &'static str {
        match self {
            ToastType::Success => "check_circle",
            ToastType::Error => "error",
            ToastType::Warning => "warning",
            ToastType::Info => "info",
        }
    }

    fn color(&self) -> &'static str {
        match self {
            ToastType::Success => "var(--md-success)",
            ToastType::Error => "var(--md-error)",
            ToastType::Warning => "var(--md-warning)",
            ToastType::Info => "var(--md-info)",
        }
    }

    fn container_color(&self) -> &'static str {
        match self {
            ToastType::Success => "var(--md-success-container)",
            ToastType::Error => "var(--md-error-container)",
            ToastType::Warning => "var(--md-warning-container)",
            ToastType::Info => "var(--md-info-container)",
        }
    }
}

/// Toast 消息
#[derive(Clone)]
pub struct Toast {
    pub id: u32,
    pub toast_type: ToastType,
    pub message: String,
    pub duration_ms: u32,
    pub action: Option<(String, Box<fn()>)>,
}

/// Toast 状态
#[derive(Clone)]
pub struct ToastState {
    toasts: RwSignal<VecDeque<Toast>>,
    next_id: RwSignal<u32>,
}

impl ToastState {
    pub fn new() -> Self {
        Self {
            toasts: create_rw_signal(VecDeque::new()),
            next_id: create_rw_signal(0),
        }
    }

    /// 显示 Toast
    pub fn show(
        &self,
        toast_type: ToastType,
        message: impl Into<String>,
        duration_ms: Option<u32>,
    ) {
        let id = self.next_id.get();
        self.next_id.update(|n| *n += 1);

        let duration = duration_ms.unwrap_or(4000);

        let toast = Toast {
            id,
            toast_type,
            message: message.into(),
            duration_ms: duration,
            action: None,
        };

        self.toasts.update(|toasts| {
            toasts.push_back(toast);
            // 最多显示 3 条 (Material Design 建议)
            while toasts.len() > 3 {
                toasts.pop_front();
            }
        });

        // 自动移除
        let toasts = self.toasts;
        Timeout::new(duration, move || {
            toasts.update(|t| {
                t.retain(|toast| toast.id != id);
            });
        })
        .forget();
    }

    /// 快捷方法
    pub fn success(&self, message: impl Into<String>) {
        self.show(ToastType::Success, message, None);
    }

    pub fn error(&self, message: impl Into<String>) {
        self.show(ToastType::Error, message, Some(6000));
    }

    pub fn warning(&self, message: impl Into<String>) {
        self.show(ToastType::Warning, message, None);
    }

    pub fn info(&self, message: impl Into<String>) {
        self.show(ToastType::Info, message, None);
    }

    /// 移除 Toast
    pub fn dismiss(&self, id: u32) {
        self.toasts.update(|toasts| {
            toasts.retain(|t| t.id != id);
        });
    }
}

impl Default for ToastState {
    fn default() -> Self {
        Self::new()
    }
}

/// 提供 Toast 上下文
pub fn provide_toast_context() -> ToastState {
    let state = ToastState::new();
    provide_context(state.clone());
    state
}

/// 获取 Toast 状态
pub fn use_toast() -> ToastState {
    expect_context::<ToastState>()
}

/// Material Design 3 Snackbar 容器组件
#[component]
pub fn ToastContainer() -> impl IntoView {
    let toast_state = use_toast();

    view! {
        <div style="
            position: fixed;
            bottom: var(--spacing-lg);
            left: 50%;
            transform: translateX(-50%);
            z-index: 9999;
            display: flex;
            flex-direction: column;
            gap: var(--spacing-sm);
            max-width: 560px;
            min-width: 344px;
            pointer-events: none;
        ">
            {move || {
                let state = toast_state.clone();
                state.toasts.get().into_iter().map(move |toast| {
                    let id = toast.id;
                    let dismiss_state = state.clone();
                    view! {
                        <ToastItem
                            toast=toast
                            on_dismiss=move || dismiss_state.dismiss(id)
                        />
                    }
                }).collect_view()
            }}
        </div>
    }
}

/// Material Design 3 Snackbar 单项组件
#[component]
fn ToastItem(toast: Toast, on_dismiss: impl Fn() + 'static) -> impl IntoView {
    view! {
        <div
            class="animate-slide-in"
            style=format!(
                "display: flex; align-items: center; gap: var(--spacing-md);
                 background: var(--md-inverse-surface);
                 color: var(--md-inverse-on-surface);
                 border-radius: var(--md-shape-extra-small);
                 padding: var(--spacing-sm) var(--spacing-md);
                 min-height: 48px;
                 box-shadow: var(--md-elevation-3);
                 pointer-events: auto;
                 border-left: 4px solid {};",
                toast.toast_type.color()
            )
        >
            // 图标
            <span
                class="material-symbols-outlined"
                style=format!(
                    "font-size: 24px; color: {}; flex-shrink: 0;",
                    toast.toast_type.color()
                )
            >
                {toast.toast_type.icon()}
            </span>

            // 消息文本
            <p style="
                flex: 1;
                font-size: var(--md-typescale-body-medium);
                line-height: 1.43;
                margin: 0;
            ">
                {toast.message}
            </p>

            // 关闭按钮
            <button
                class="md-state-layer"
                style="
                    background: none; border: none;
                    color: var(--md-inverse-primary);
                    cursor: pointer;
                    padding: var(--spacing-sm);
                    border-radius: var(--md-shape-full);
                    font-size: var(--md-typescale-label-large);
                    font-weight: 500;
                    transition: background var(--transition-fast);
                    position: relative;
                    overflow: hidden;
                "
                on:click=move |_| on_dismiss()
            >
                <span class="material-symbols-outlined" style="font-size: 20px;">"close"</span>
            </button>
        </div>
    }
}
