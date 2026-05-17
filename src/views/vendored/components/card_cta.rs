use leptos::prelude::*;

#[component]
pub fn CardCta(
    #[prop(into)] href: String,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    view! { <a class=format!("card-cta {class}") href=href>{children()}</a> }
}
