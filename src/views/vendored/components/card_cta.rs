use leptos::prelude::*;

use crate::cfg;

#[component]
pub fn CardCta(#[prop(into)] href: String, #[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let href = cfg().with_base(&href);
    view! { <a class=format!("card-cta {class}") href=href>{children()}</a> }
}
