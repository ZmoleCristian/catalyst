use leptos::prelude::*;
use stylance::import_crate_style;

import_crate_style!(style, "src/views/vendored/components/card.module.scss");

#[component]
pub fn Card(
    #[prop(into, default = String::new())] class: String,
    children: Children,
) -> impl IntoView {
    view! {
        <section class=format!("{} {}", style::card, class)>
            {children()}
        </section>
    }
}
