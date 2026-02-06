//! 地址等级徽章

use common::types::AddressGrade;
use leptos::*;

/// 徽章尺寸
#[derive(Clone, Copy, Default, PartialEq)]
pub enum BadgeSize {
    Small,
    #[default]
    Medium,
    Large,
}

/// 地址等级徽章组件
#[component]
pub fn GradeBadge(
    /// 等级
    grade: AddressGrade,
    /// 尺寸
    #[prop(optional)]
    size: BadgeSize,
) -> impl IntoView {
    let (bg_color, text_color, glow) = match grade {
        AddressGrade::S => ("var(--accent-purple)", "#fff", "var(--shadow-glow-purple)"),
        AddressGrade::A => (
            "var(--accent-green)",
            "var(--bg-primary)",
            "var(--shadow-glow-green)",
        ),
        AddressGrade::B => (
            "var(--accent-cyan)",
            "var(--bg-primary)",
            "var(--shadow-glow-cyan)",
        ),
        AddressGrade::C => ("var(--text-muted)", "#fff", "none"),
        AddressGrade::D => ("var(--accent-red)", "#fff", "none"),
    };

    let size_style = match size {
        BadgeSize::Small => "font-size: 10px; padding: 2px 6px;",
        BadgeSize::Medium => "font-size: 12px; padding: 3px 8px;",
        BadgeSize::Large => "font-size: 14px; padding: 4px 12px;",
    };

    view! {
        <span style=format!(
            "display: inline-flex; align-items: center; justify-content: center;
             background: {}; color: {}; border-radius: var(--radius-sm);
             font-weight: 700; box-shadow: {}; {}",
            bg_color, text_color, glow, size_style
        )>
            {grade.to_string()}
        </span>
    }
}
