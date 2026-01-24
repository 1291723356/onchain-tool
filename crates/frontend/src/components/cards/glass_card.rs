//! Material Design 3 卡片组件

use leptos::*;

/// 卡片变体 - Material Design 3
#[derive(Clone, Copy, Default, PartialEq)]
pub enum CardVariant {
    /// 默认卡片 - 使用 surface container
    #[default]
    Default,
    /// 提升卡片 - 带阴影
    Elevated,
    /// 填充卡片 - 使用 surface container highest
    Filled,
    /// 轮廓卡片 - 带边框
    Outlined,
    /// 高亮卡片 - 主色调边框
    Highlighted,
}

/// Material Design 3 卡片组件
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
    let variant_style = match variant {
        CardVariant::Default => "
            background: var(--md-surface-container);
            border: none;
            box-shadow: none;
        ",
        CardVariant::Elevated => "
            background: var(--md-surface-container-low);
            border: none;
            box-shadow: var(--md-elevation-1);
        ",
        CardVariant::Filled => "
            background: var(--md-surface-container-highest);
            border: none;
            box-shadow: none;
        ",
        CardVariant::Outlined => "
            background: var(--md-surface);
            border: 1px solid var(--md-outline-variant);
            box-shadow: none;
        ",
        CardVariant::Highlighted => "
            background: var(--md-surface-container);
            border: 1px solid var(--md-primary);
            box-shadow: var(--shadow-glow-cyan);
        ",
    };

    let has_click = on_click.is_some();
    let interactive_style = if has_click {
        "cursor: pointer;"
    } else {
        ""
    };

    view! {
        <div
            class=format!("md-state-layer {}", class)
            style=format!(
                "border-radius: var(--md-shape-medium);
                 padding: var(--spacing-md);
                 transition: all var(--transition-normal);
                 position: relative; overflow: hidden;
                 {} {}",
                variant_style, interactive_style
            )
            on:click=move |_| {
                if let Some(ref cb) = on_click {
                    cb.call(());
                }
            }
        >
            {children()}
        </div>
    }
}
