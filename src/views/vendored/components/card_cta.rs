use leptos::prelude::*;
use stylance::import_crate_style;

import_crate_style!(style, "src/views/vendored/components/card.module.scss");

#[component]
pub fn CardCta(
    #[prop(into)] href: String,
    children: Children,
) -> impl IntoView {
    view! { <a class=style::cta href=href>{children()}</a> }
}
