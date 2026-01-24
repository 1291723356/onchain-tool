//! 页面容器

use leptos::*;

/// 页面容器组件
#[component]
pub fn PageContainer(
    /// 页面标题
    #[prop(into)]
    title: String,
    /// 页面描述 (可选)
    #[prop(optional, into)]
    description: Option<String>,
    /// 子内容
    children: Children,
) -> impl IntoView {
    view! {
        <div style="
            padding: var(--spacing-lg);
            max-width: 1600px;
            margin: 0 auto;
            animation: fadeIn 0.3s ease-out;
        ">
            // 页面头部
            <header style="margin-bottom: var(--spacing-xl);">
                <h1 style="
                    font-size: 28px;
                    font-weight: 700;
                    color: var(--text-primary);
                    margin-bottom: var(--spacing-xs);
                ">{title}</h1>
                {description.map(|desc| view! {
                    <p style="
                        color: var(--text-secondary);
                        font-size: 14px;
                    ">{desc}</p>
                })}
            </header>

            // 页面内容
            <div>
                {children()}
            </div>
        </div>
    }
}

/// 页面区块组件
#[component]
pub fn PageSection(
    /// 区块标题
    #[prop(into)]
    title: String,
    /// 右侧操作区 (可选)
    #[prop(optional)]
    actions: Option<Children>,
    /// 子内容
    children: Children,
) -> impl IntoView {
    view! {
        <section style="margin-bottom: var(--spacing-xl);">
            <div style="
                display: flex;
                align-items: center;
                justify-content: space-between;
                margin-bottom: var(--spacing-md);
            ">
                <h2 style="
                    font-size: 18px;
                    font-weight: 600;
                    color: var(--text-primary);
                ">{title}</h2>
                {actions.map(|a| view! { <div>{a()}</div> })}
            </div>
            <div>
                {children()}
            </div>
        </section>
    }
}
