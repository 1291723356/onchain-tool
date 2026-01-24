//! Material Design 3 对话框组件

use leptos::*;

/// Material Design 3 对话框组件
#[component]
pub fn Modal(
    /// 是否显示
    show: RwSignal<bool>,
    /// 标题
    #[prop(optional, into)]
    title: Option<String>,
    /// 宽度
    #[prop(optional)]
    width: Option<&'static str>,
    /// 是否可以点击遮罩关闭
    #[prop(optional)]
    close_on_overlay: Option<bool>,
    /// 子内容
    children: Children,
) -> impl IntoView {
    let width = width.unwrap_or("560px");
    let close_on_overlay = close_on_overlay.unwrap_or(true);

    // Clone title for use in view
    let title_for_header = title.clone();

    // Call children once outside the reactive closure
    let children_view = children();

    view! {
        <Show when=move || show.get()>
            // Material Design 3 Scrim
            <div
                class="md-dialog-scrim"
                style="
                    position: fixed; inset: 0; z-index: 9998;
                    display: flex; align-items: center; justify-content: center;
                    padding: var(--spacing-lg);
                    animation: fadeIn var(--md-motion-duration-medium2) var(--md-motion-easing-decelerate);
                "
            >
                // 遮罩
                <div
                    style="
                        position: absolute; inset: 0;
                        background: rgba(0, 0, 0, 0.32);
                    "
                    on:click=move |_| {
                        if close_on_overlay {
                            show.set(false);
                        }
                    }
                ></div>

                // Material Design 3 Dialog
                <div
                    class="md-dialog"
                    style=format!(
                        "position: relative; width: 100%; max-width: {};
                         max-height: 90vh; overflow: hidden;
                         background: var(--md-surface-container-high);
                         border-radius: var(--md-shape-extra-large);
                         box-shadow: var(--md-elevation-3);
                         display: flex; flex-direction: column;
                         animation: fadeIn var(--md-motion-duration-medium2) var(--md-motion-easing-decelerate);",
                        width
                    )
                >
                    // 头部
                    {title_for_header.clone().map(|t| view! {
                        <div style="
                            display: flex; align-items: center; justify-content: space-between;
                            padding: var(--spacing-lg);
                        ">
                            <h2 style="
                                font-size: var(--md-typescale-headline-small);
                                font-weight: 400;
                                color: var(--md-on-surface);
                                margin: 0;
                            ">{t}</h2>
                            <button
                                class="md-state-layer"
                                style="
                                    background: none; border: none;
                                    color: var(--md-on-surface-variant);
                                    cursor: pointer;
                                    padding: var(--spacing-sm);
                                    border-radius: var(--md-shape-full);
                                    transition: background var(--transition-fast);
                                    position: relative;
                                    overflow: hidden;
                                "
                                on:click=move |_| show.set(false)
                            >
                                <span class="material-symbols-outlined" style="font-size: 24px;">"close"</span>
                            </button>
                        </div>
                    })}

                    // 内容
                    <div style="
                        flex: 1; overflow-y: auto;
                        padding: 0 var(--spacing-lg) var(--spacing-lg);
                    ">
                        {children_view.clone()}
                    </div>
                </div>
            </div>
        </Show>
    }
}

/// Material Design 3 确认对话框组件
#[component]
pub fn ConfirmDialog<F>(
    /// 是否显示
    show: RwSignal<bool>,
    /// 标题
    #[prop(into)]
    title: String,
    /// 消息
    #[prop(into)]
    message: String,
    /// 确认按钮文字
    #[prop(optional, into)]
    confirm_text: Option<String>,
    /// 取消按钮文字
    #[prop(optional, into)]
    cancel_text: Option<String>,
    /// 是否危险操作
    #[prop(optional)]
    danger: bool,
    /// 确认回调
    on_confirm: F,
    /// 取消回调
    #[prop(optional)]
    on_cancel: Option<Box<dyn Fn()>>,
) -> impl IntoView
where
    F: Fn() + 'static + Clone,
{
    let confirm_text = confirm_text.unwrap_or_else(|| "确认".to_string());
    let cancel_text = cancel_text.unwrap_or_else(|| "取消".to_string());
    let message_clone = message.clone();

    // 使用 store_value 来存储回调，避免移动问题
    let on_cancel_stored = store_value(on_cancel);
    let on_confirm_clone = on_confirm.clone();

    view! {
        <Show when=move || show.get()>
            // Material Design 3 Scrim
            <div
                class="md-dialog-scrim"
                style="
                    position: fixed; inset: 0; z-index: 9998;
                    display: flex; align-items: center; justify-content: center;
                    padding: var(--spacing-lg);
                    animation: fadeIn var(--md-motion-duration-medium2) var(--md-motion-easing-decelerate);
                "
            >
                // 遮罩
                <div
                    style="position: absolute; inset: 0; background: rgba(0, 0, 0, 0.32);"
                ></div>

                // Material Design 3 Dialog
                <div
                    class="md-dialog"
                    style="
                        position: relative; width: 100%; max-width: 312px;
                        background: var(--md-surface-container-high);
                        border-radius: var(--md-shape-extra-large);
                        box-shadow: var(--md-elevation-3);
                        padding: var(--spacing-lg);
                        animation: fadeIn var(--md-motion-duration-medium2) var(--md-motion-easing-decelerate);
                    "
                >
                    // 标题
                    <h2 style="
                        font-size: var(--md-typescale-headline-small);
                        font-weight: 400;
                        color: var(--md-on-surface);
                        margin: 0 0 var(--spacing-md) 0;
                    ">
                        {title.clone()}
                    </h2>

                    // 内容
                    <p style="
                        font-size: var(--md-typescale-body-medium);
                        color: var(--md-on-surface-variant);
                        margin: 0 0 var(--spacing-lg) 0;
                        line-height: 1.43;
                    ">
                        {message_clone.clone()}
                    </p>

                    // 操作按钮 - Material Design 3 风格
                    <div style="display: flex; gap: var(--spacing-sm); justify-content: flex-end;">
                        // 取消按钮 - Text Button
                        <button
                            class="md-state-layer"
                            style="
                                display: inline-flex;
                                align-items: center;
                                justify-content: center;
                                height: 40px;
                                padding: 0 12px;
                                background: transparent;
                                color: var(--md-primary);
                                border: none;
                                border-radius: var(--md-shape-full);
                                font-size: var(--md-typescale-label-large);
                                font-weight: 500;
                                letter-spacing: 0.1px;
                                cursor: pointer;
                                transition: background var(--transition-fast);
                                position: relative;
                                overflow: hidden;
                            "
                            on:click=move |_| {
                                on_cancel_stored.with_value(|cb| {
                                    if let Some(ref callback) = cb {
                                        callback();
                                    }
                                });
                                show.set(false);
                            }
                        >
                            {cancel_text.clone()}
                        </button>

                        // 确认按钮 - Filled/Tonal Button
                        <button
                            class="md-state-layer"
                            style=format!(
                                "display: inline-flex;
                                 align-items: center;
                                 justify-content: center;
                                 height: 40px;
                                 padding: 0 24px;
                                 background: {};
                                 color: {};
                                 border: none;
                                 border-radius: var(--md-shape-full);
                                 font-size: var(--md-typescale-label-large);
                                 font-weight: 500;
                                 letter-spacing: 0.1px;
                                 cursor: pointer;
                                 transition: box-shadow var(--transition-fast);
                                 position: relative;
                                 overflow: hidden;",
                                if danger { "var(--md-error)" } else { "var(--md-primary)" },
                                if danger { "var(--md-on-error)" } else { "var(--md-on-primary)" }
                            )
                            on:click={
                                let on_confirm = on_confirm_clone.clone();
                                move |_| {
                                    on_confirm();
                                    show.set(false);
                                }
                            }
                        >
                            {confirm_text.clone()}
                        </button>
                    </div>
                </div>
            </div>
        </Show>
    }
}
