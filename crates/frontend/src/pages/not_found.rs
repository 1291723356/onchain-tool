//! 404 页面

use leptos::*;

/// 404 页面
#[component]
pub fn NotFoundPage() -> impl IntoView {
    view! {
        <div style="
            display: flex;
            flex-direction: column;
            align-items: center;
            justify-content: center;
            min-height: calc(100vh - var(--navbar-height));
            padding: var(--spacing-xl);
            text-align: center;
        ">
            <span style="font-size: 80px; margin-bottom: var(--spacing-lg);">"🔗"</span>
            <h1 style="
                font-size: 72px;
                font-weight: 700;
                color: var(--text-primary);
                margin-bottom: var(--spacing-sm);
            ">"404"</h1>
            <p style="
                font-size: 18px;
                color: var(--text-secondary);
                margin-bottom: var(--spacing-xl);
            ">"页面未找到"</p>
            <a
                href="/"
                style="
                    display: inline-flex;
                    align-items: center;
                    gap: var(--spacing-sm);
                    background: var(--accent-cyan);
                    color: var(--bg-primary);
                    padding: 12px 24px;
                    border-radius: var(--radius-md);
                    font-weight: 500;
                    text-decoration: none;
                    transition: opacity var(--transition-fast);
                "
            >
                "← 返回首页"
            </a>
        </div>
    }
}
