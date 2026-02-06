//! Glassmorphism 卡片组件

use leptos::*;

/// 卡片变体 - Glassmorphism + Shadcn
#[derive(Clone, Copy, Default, PartialEq)]
pub enum CardVariant {
    /// 默认玻璃态卡片
    #[default]
    Default,
    /// 提升卡片 - 带更强阴影
    Elevated,
    /// 轻量卡片 - 更透明
    Subtle,
    /// 轮廓卡片 - 带边框
    Outlined,
    /// 高亮卡片 - 主色调发光
    Highlighted,
}

/// Glassmorphism 卡片组件
#[component]
pub fn GlassCard(
    /// 卡片变体
    #[prop(optional)]
    variant: CardVariant,
    /// 额外的 CSS 类
    #[prop(optional, into)]
    class: String,
    /// 点击事件
    #[prop(optional)]
    on_click: Option<Callback<()>>,
    /// 子内容
    children: Children,
) -> impl IntoView {
    let variant_class = match variant {
        CardVariant::Default => "glass-card",
        CardVariant::Elevated => "glass-card glass-card-elevated",
        CardVariant::Subtle => "glass-subtle",
        CardVariant::Outlined => "card",
        CardVariant::Highlighted => "glass-card glass-card-highlighted",
    };

    let has_click = on_click.is_some();
    let interactive_class = if has_click { " cursor-pointer" } else { "" };

    view! {
        <div
            class=format!("{} {} {}", variant_class, interactive_class, class)
            style="padding: var(--spacing-md);"
            on:click=move |_| {
                if let Some(ref cb) = on_click {
                    cb.call(());
                }
            }
        >
            {children()}
        </div>
        <style>
            {"
            .glass-card-elevated {
                box-shadow: var(--glass-shadow-lg);
            }
            .glass-card-highlighted {
                border-color: hsl(var(--primary) / 0.5);
                box-shadow: var(--glow-primary);
            }
            .glass-card-highlighted:hover {
                box-shadow: var(--glow-primary-intense);
            }
            .cursor-pointer {
                cursor: pointer;
            }
            "}
        </style>
    }
}
