use leptos::prelude::*;

use crate::cfg;

#[component]
pub fn CardTitle(#[prop(into)] text: String, #[prop(into, default = String::new())] href: String, #[prop(optional, into)] class: String) -> impl IntoView {
    let inner = text.clone();
    let href = cfg().with_base(&href);
    let rendered = match href.is_empty() {
        true => view! { <h3 class="card-title">{inner}</h3> }.into_any(),
        false => view! { <h3 class="card-title"><a href=href class="card-title-link">{inner}</a></h3> }.into_any(),
    };
    view! { <header class=format!("card-header {class}")>{rendered}</header> }
}
