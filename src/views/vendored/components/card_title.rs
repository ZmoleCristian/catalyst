use leptos::prelude::*;
use stylance::import_crate_style;

import_crate_style!(style, "src/views/vendored/components/card.module.scss");

#[component]
pub fn CardTitle(
    #[prop(into)] text: String,
    #[prop(into, default = String::new())] href: String,
) -> impl IntoView {
    let inner = text.clone();
    let rendered = match href.is_empty() {
        true => view! { <h3 class=style::title>{inner}</h3> }.into_any(),
        false => view! { <h3 class=style::title><a href=href class=style::title_link>{inner}</a></h3> }.into_any(),
    };
    view! { <header class=style::header>{rendered}</header> }
}
