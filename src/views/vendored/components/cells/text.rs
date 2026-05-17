use leptos::prelude::*;
use stylance::import_crate_style;

import_crate_style!(style, "src/views/vendored/components/cells/text.module.scss");

#[component]
pub fn TextCell(
    #[prop(into)] text: String,
    #[prop(into, default = String::new())] href: String,
) -> impl IntoView {
    let body = text.clone();
    match href.is_empty() {
        true => view! { <span class=style::text>{body}</span> }.into_any(),
        false => view! { <a class=style::text href=href>{body}</a> }.into_any(),
    }
}
