use leptos::prelude::*;
use stylance::import_crate_style;

import_crate_style!(style, "src/views/components/vendored/page_title.module.scss");

#[component]
pub fn PageTitle(#[prop(into)] text: String) -> impl IntoView {
    view! { <h2 class=style::title>{text}</h2> }
}
