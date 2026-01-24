//! Material Design 3 按钮组件

use leptos::*;

/// 按钮变体 - Material Design 3
#[derive(Clone, Copy, Default, PartialEq)]
pub enum ButtonVariant {
    /// 填充按钮 - 主要操作
    #[default]
    Filled,
    /// 轮廓按钮 - 次要操作
    Outlined,
    /// 文本按钮 - 低优先级操作
    Text,
    /// 色调按钮 - 中等优先级
    Tonal,
    /// 危险按钮 - 破坏性操作
    Danger,
}

/// 按钮尺寸
#[derive(Clone, Copy, Default, PartialEq)]
pub enum ButtonSize {
    Small,
    #[default]
    Medium,
    Large,
}

/// Material Design 3 按钮组件
#[component]
pub fn Button(
    /// 按钮变体
    #[prop(optional)]
    variant: ButtonVariant,
    /// 按钮尺寸
    #[prop(optional)]
    size: ButtonSize,
    /// 是否禁用
    #[prop(optional)]
    disabled: bool,
    /// 是否加载中
    #[prop(optional)]
    loading: bool,
    /// 图标（Material Symbols 名称）
    #[prop(optional, into)]
    icon: Option<String>,
    /// 点击事件
    #[prop(optional)]
    on_click: Option<Callback<()>>,
    /// 子内容
    children: Children,
) -> impl IntoView {
    let variant_style = match variant {
        ButtonVariant::Filled => "
            background: var(--md-primary);
            color: var(--md-on-primary);
            border: none;
            box-shadow: none;
        ",
        ButtonVariant::Outlined => "
            background: transparent;
            color: var(--md-primary);
            border: 1px solid var(--md-outline);
        ",
        ButtonVariant::Text => "
            background: transparent;
            color: var(--md-primary);
            border: none;
        ",
        ButtonVariant::Tonal => "
            background: var(--md-secondary-container);
            color: var(--md-on-secondary-container);
            border: none;
        ",
        ButtonVariant::Danger => "
            background: var(--md-error);
            color: var(--md-on-error);
            border: none;
        ",
    };

    let hover_style = match variant {
        ButtonVariant::Filled | ButtonVariant::Tonal => "box-shadow: var(--md-elevation-1);",
        ButtonVariant::Outlined | ButtonVariant::Text => "background: rgba(128, 203, 196, 0.08);",
        ButtonVariant::Danger => "box-shadow: var(--md-elevation-1);",
    };

    let size_style = match size {
        ButtonSize::Small => "height: 32px; padding: 0 16px; font-size: var(--md-typescale-label-medium);",
        ButtonSize::Medium => "height: 40px; padding: 0 24px; font-size: var(--md-typescale-label-large);",
        ButtonSize::Large => "height: 48px; padding: 0 32px; font-size: var(--md-typescale-body-large);",
    };

    let disabled_style = if disabled || loading {
        "opacity: 0.38; cursor: not-allowed; pointer-events: none;"
    } else {
        "cursor: pointer;"
    };

    view! {
        <button
            disabled=disabled || loading
            class="md-state-layer"
            style=format!(
                "display: inline-flex; align-items: center; justify-content: center;
                 gap: var(--spacing-sm); border-radius: var(--md-shape-full);
                 font-weight: 500; letter-spacing: 0.1px;
                 transition: all var(--transition-fast);
                 position: relative; overflow: hidden;
                 {} {} {}",
                variant_style, size_style, disabled_style
            )
            on:click=move |_| {
                if !disabled && !loading {
                    if let Some(cb) = on_click {
                        cb.call(());
                    }
                }
            }
        >
            {if loading {
                view! {
                    <span class="material-symbols-outlined animate-spin" style="font-size: 18px;">"progress_activity"</span>
                }.into_view()
            } else if let Some(ref icon_name) = icon {
                view! {
                    <span class="material-symbols-outlined" style="font-size: 18px;">{icon_name.clone()}</span>
                }.into_view()
            } else {
                view! {}.into_view()
            }}
            {children()}
        </button>
        <style>
            {format!("
            button.md-state-layer:hover:not(:disabled) {{
                {}
            }}
            ", hover_style)}
        </style>
    }
}

/// Material Design 3 图标按钮
#[component]
pub fn IconButton(
    /// Material Symbols 图标名称
    icon: &'static str,
    /// 是否填充
    #[prop(optional)]
    filled: bool,
    /// 是否禁用
    #[prop(optional)]
    disabled: bool,
    /// 点击事件
    #[prop(optional)]
    on_click: Option<Callback<()>>,
    /// 无障碍标签
    #[prop(optional, into)]
    aria_label: Option<String>,
) -> impl IntoView {
    let bg_style = if filled {
        "background: var(--md-secondary-container); color: var(--md-on-secondary-container);"
    } else {
        "background: transparent; color: var(--md-on-surface-variant);"
    };

    view! {
        <button
            disabled=disabled
            class="md-state-layer"
            aria-label=aria_label
            style=format!(
                "display: inline-flex; align-items: center; justify-content: center;
                 width: 40px; height: 40px; border: none;
                 border-radius: var(--md-shape-full);
                 cursor: {}; transition: all var(--transition-fast);
                 position: relative; overflow: hidden;
                 {}",
                if disabled { "not-allowed" } else { "pointer" },
                bg_style
            )
            on:click=move |_| {
                if !disabled {
                    if let Some(cb) = on_click {
                        cb.call(());
                    }
                }
            }
        >
            <span
                class=format!("material-symbols-outlined{}", if filled { " filled" } else { "" })
                style="font-size: 24px;"
            >
                {icon}
            </span>
        </button>
    }
}

/// Material Design 3 FAB (Floating Action Button)
#[component]
pub fn Fab(
    /// Material Symbols 图标名称
    icon: &'static str,
    /// 是否小尺寸
    #[prop(optional)]
    small: bool,
    /// 扩展标签
    #[prop(optional, into)]
    label: Option<String>,
    /// 点击事件
    #[prop(optional)]
    on_click: Option<Callback<()>>,
) -> impl IntoView {
    let size_style = if small {
        "width: 40px; height: 40px; border-radius: var(--md-shape-medium);"
    } else if label.is_some() {
        "height: 56px; padding: 0 16px; border-radius: var(--md-shape-large);"
    } else {
        "width: 56px; height: 56px; border-radius: var(--md-shape-large);"
    };

    view! {
        <button
            class="md-state-layer"
            style=format!(
                "display: inline-flex; align-items: center; justify-content: center;
                 gap: var(--spacing-sm);
                 background: var(--md-primary-container);
                 color: var(--md-on-primary-container);
                 border: none; box-shadow: var(--md-elevation-3);
                 cursor: pointer; transition: box-shadow var(--transition-fast);
                 position: relative; overflow: hidden;
                 {}",
                size_style
            )
            on:click=move |_| {
                if let Some(cb) = on_click {
                    cb.call(());
                }
            }
        >
            <span class="material-symbols-outlined" style="font-size: 24px;">{icon}</span>
            {label.map(|l| view! { <span style="font-weight: 500;">{l}</span> })}
        </button>
    }
}
