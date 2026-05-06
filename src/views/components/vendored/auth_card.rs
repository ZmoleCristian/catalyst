use leptos::prelude::*;
use stylance::import_crate_style;

import_crate_style!(style, "src/views/components/vendored/auth_card.module.scss");

#[component]
pub fn AuthCard(
    title: String,
    #[prop(into, default = String::new())] lede: String,
    children: Children,
) -> impl IntoView {
    let lede_view = if lede.is_empty() {
        None
    } else {
        Some(view! { <p class=style::lede>{lede}</p> })
    };
    let app_name = crate::cfg().app.name.clone();
    view! {
        <div class=style::wrap>
            <div class=style::card>
                <div class=style::brand>
                    <span class=style::brand_kicker>{app_name}</span>
                    <h1 class=style::title>{title}</h1>
                    {lede_view}
                </div>
                {children()}
            </div>
        </div>
    }
}

#[component]
pub fn AuthCardAlt(children: Children) -> impl IntoView {
    view! {
        <p class=style::alt>{children()}</p>
    }
}
