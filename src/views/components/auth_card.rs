use leptos::prelude::*;

#[component]
pub fn AuthCard(
    title: String,
    #[prop(into, default = String::new())] lede: String,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let lede_view = if lede.is_empty() {
        None
    } else {
        Some(view! { <p class="auth-card-lede">{lede}</p> })
    };
    let app_name = crate::cfg().app.name.clone();
    view! {
        <div class=format!("auth-card {class}")>
            <div class="auth-card-card">
                <div class="auth-card-brand">
                    <span class="auth-card-brand-kicker">{app_name}</span>
                    <h1 class="auth-card-title">{title}</h1>
                    {lede_view}
                </div>
                {children()}
            </div>
        </div>
    }
}

#[component]
pub fn AuthCardAlt(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <p class=format!("auth-card-alt {class}")>{children()}</p>
    }
}
