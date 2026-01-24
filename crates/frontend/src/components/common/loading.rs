//! 加载组件

use leptos::*;

/// 加载动画组件
#[component]
pub fn Loading(
    /// 尺寸
    #[prop(optional)]
    size: LoadingSize,
    /// 提示文字
    #[prop(optional, into)]
    text: Option<String>,
) -> impl IntoView {
    let size_px = match size {
        LoadingSize::Small => 20,
        LoadingSize::Medium => 32,
        LoadingSize::Large => 48,
    };

    view! {
        <div style="
            display: flex;
            flex-direction: column;
            align-items: center;
            justify-content: center;
            gap: var(--spacing-md);
            padding: var(--spacing-xl);
        ">
            <div style=format!(
                "width: {}px; height: {}px;
                 border: 3px solid var(--bg-tertiary);
                 border-top-color: var(--accent-cyan);
                 border-radius: 50%;
                 animation: spin 1s linear infinite;",
                size_px, size_px
            )></div>
            {text.map(|t| view! {
                <p style="color: var(--text-secondary); font-size: 14px;">{t}</p>
            })}
        </div>
    }
}

/// 加载尺寸
#[derive(Clone, Copy, Default, PartialEq)]
pub enum LoadingSize {
    Small,
    #[default]
    Medium,
    Large,
}

/// 骨架屏组件
#[component]
pub fn Skeleton(
    /// 宽度
    #[prop(optional, into)]
    width: Option<String>,
    /// 高度
    #[prop(optional, into)]
    height: Option<String>,
    /// 是否圆形
    #[prop(optional)]
    circle: bool,
) -> impl IntoView {
    let width = width.unwrap_or_else(|| "100%".to_string());
    let height = height.unwrap_or_else(|| "20px".to_string());
    let radius = if circle { "50%" } else { "var(--radius-md)" };

    view! {
        <div
            class="animate-pulse"
            style=format!(
                "width: {}; height: {}; background: var(--bg-tertiary);
                 border-radius: {};",
                width, height, radius
            )
        ></div>
    }
}

/// 空状态组件
#[component]
pub fn EmptyState(
    /// 图标
    #[prop(optional, into)]
    icon: Option<String>,
    /// 标题
    #[prop(into)]
    title: String,
    /// 描述
    #[prop(optional, into)]
    description: Option<String>,
    /// 操作按钮
    #[prop(optional)]
    action: Option<Children>,
) -> impl IntoView {
    view! {
        <div style="
            display: flex;
            flex-direction: column;
            align-items: center;
            justify-content: center;
            padding: var(--spacing-2xl);
            text-align: center;
        ">
            {icon.map(|i| view! {
                <span style="font-size: 48px; margin-bottom: var(--spacing-md); opacity: 0.5;">
                    {i}
                </span>
            })}
            <h3 style="
                color: var(--text-primary);
                font-size: 18px;
                font-weight: 600;
                margin-bottom: var(--spacing-xs);
            ">{title}</h3>
            {description.map(|d| view! {
                <p style="color: var(--text-secondary); font-size: 14px; max-width: 400px;">
                    {d}
                </p>
            })}
            {action.map(|a| view! {
                <div style="margin-top: var(--spacing-lg);">
                    {a()}
                </div>
            })}
        </div>
    }
}
