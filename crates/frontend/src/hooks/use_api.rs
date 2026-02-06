//! API 请求 Hook

use leptos::*;
use std::future::Future;

/// API 请求状态
#[derive(Clone)]
pub struct UseApiState<T: Clone + 'static> {
    /// 数据
    pub data: RwSignal<Option<T>>,
    /// 是否加载中
    pub loading: RwSignal<bool>,
    /// 错误信息
    pub error: RwSignal<Option<String>>,
}

impl<T: Clone + 'static> UseApiState<T> {
    /// 创建新的 API 状态
    pub fn new() -> Self {
        Self {
            data: create_rw_signal(None),
            loading: create_rw_signal(false),
            error: create_rw_signal(None),
        }
    }

    /// 是否有数据
    pub fn has_data(&self) -> bool {
        self.data.get().is_some()
    }

    /// 是否有错误
    pub fn has_error(&self) -> bool {
        self.error.get().is_some()
    }
}

impl<T: Clone + 'static> Default for UseApiState<T> {
    fn default() -> Self {
        Self::new()
    }
}

/// 创建 API 请求 Hook
pub fn use_api<T, F, Fut>(fetch_fn: F) -> UseApiState<T>
where
    T: Clone + 'static,
    F: Fn() -> Fut + 'static,
    Fut: Future<Output = Result<T, crate::api::ApiError>> + 'static,
{
    let state = UseApiState::new();
    let state_clone = state.clone();

    create_effect(move |_| {
        let state = state_clone.clone();
        let fetch = fetch_fn();

        wasm_bindgen_futures::spawn_local(async move {
            state.loading.set(true);
            state.error.set(None);

            match fetch.await {
                Ok(data) => {
                    state.data.set(Some(data));
                }
                Err(e) => {
                    state.error.set(Some(e.message));
                }
            }

            state.loading.set(false);
        });
    });

    state
}

/// 手动触发的 API 请求 Hook
pub fn use_api_manual<T>() -> (
    UseApiState<T>,
    impl Fn(std::pin::Pin<Box<dyn Future<Output = Result<T, crate::api::ApiError>>>>),
)
where
    T: Clone + 'static,
{
    let state = UseApiState::new();
    let state_clone = state.clone();

    let trigger =
        move |fetch: std::pin::Pin<Box<dyn Future<Output = Result<T, crate::api::ApiError>>>>| {
            let state = state_clone.clone();

            wasm_bindgen_futures::spawn_local(async move {
                state.loading.set(true);
                state.error.set(None);

                match fetch.await {
                    Ok(data) => {
                        state.data.set(Some(data));
                    }
                    Err(e) => {
                        state.error.set(Some(e.message));
                    }
                }

                state.loading.set(false);
            });
        };

    (state, trigger)
}
