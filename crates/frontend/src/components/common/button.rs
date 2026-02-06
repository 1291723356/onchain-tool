//! Shadcn/ui 按钮组件

use leptos::*;

/// 按钮变体 - Shadcn/ui
#[derive(Clone, Copy, Default, PartialEq)]
pub enum ButtonVariant {
    /// 主要按钮 - 填充主色
    #[default]
    Primary,
    /// 次要按钮 - 填充次色
    Secondary,
    /// 轮廓按钮 - 透明带边框
    Outline,
    /// 幽灵按钮 - 透明无边框
    Ghost,
    /// 危险按钮 - 破坏性操作
    Destructive,
    /// 玻璃态按钮 - Glassmorphism
    Glass,
}

/// 按钮尺寸
#[derive(Clone, Copy, Default, PartialEq)]
pub enum ButtonSize {
    Small,
    #[default]
    Medium,
    Large,
}

/// Shadcn/ui 按钮组件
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
    let variant_class = match variant {
        ButtonVariant::Primary => "btn btn-primary",
        ButtonVariant::Secondary => "btn btn-secondary",
        ButtonVariant::Outline => "btn btn-outline",
        ButtonVariant::Ghost => "btn btn-ghost",
        ButtonVariant::Destructive => "btn btn-destructive",
        ButtonVariant::Glass => "btn btn-glass",
    };

    let size_class = match size {
        ButtonSize::Small => "btn-sm",
        ButtonSize::Medium => "",
        ButtonSize::Large => "btn-lg",
    };

    view! {
        <button
            disabled=disabled || loading
            class=format!("{} {}", variant_class, size_class)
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
    }
}

/// 图标按钮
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
    let variant_class = if filled {
        "btn btn-secondary btn-icon"
    } else {
        "btn btn-ghost btn-icon"
    };

    view! {
        <button
            disabled=disabled
            class=variant_class
            aria-label=aria_label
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
                style="font-size: 20px;"
            >
                {icon}
            </span>
        </button>
    }
}

/// FAB (Floating Action Button)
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
    let size_class = if small {
        "fab-sm"
    } else if label.is_some() {
        "fab-extended"
    } else {
        ""
    };

    view! {
        <button
            class=format!("fab {}", size_class)
            on:click=move |_| {
                if let Some(cb) = on_click {
                    cb.call(());
                }
            }
        >
            <span class="material-symbols-outlined" style="font-size: 24px;">{icon}</span>
            {label.map(|l| view! { <span style="font-weight: 500;">{l}</span> })}
        </button>
        <style>
            {"
            .fab {
                display: inline-flex;
                align-items: center;
                justify-content: center;
                gap: var(--spacing-sm);
                width: 56px;
                height: 56px;
                background: hsl(var(--primary));
                color: hsl(var(--primary-foreground));
                border: none;
                border-radius: var(--radius-xl);
                box-shadow: var(--glass-shadow);
                cursor: pointer;
                transition: all var(--transition-fast);
            }
            .fab:hover {
                box-shadow: var(--glass-shadow-lg);
                transform: translateY(-2px);
            }
            .fab-sm {
                width: 40px;
                height: 40px;
                border-radius: var(--radius-lg);
            }
            .fab-extended {
                width: auto;
                height: 56px;
                padding: 0 1rem;
                border-radius: var(--radius-xl);
            }
            "}
        </style>
    }
}
