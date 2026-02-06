//! 页面容器组件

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
        <div class="page-container">
            // 页面头部
            <header class="page-header">
                <h1 class="page-title">{title}</h1>
                {description.map(|desc| view! {
                    <p class="page-description">{desc}</p>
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
        <section class="page-section">
            <div class="section-header">
                <h2 class="section-title">{title}</h2>
                {actions.map(|a| view! { <div>{a()}</div> })}
            </div>
            <div>
                {children()}
            </div>
        </section>
    }
}
