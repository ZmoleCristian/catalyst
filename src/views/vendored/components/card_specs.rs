use leptos::prelude::*;

#[component]
pub fn CardSpecs(
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    view! { <ul class=format!("card-specs {class}")>{children()}</ul> }
}
