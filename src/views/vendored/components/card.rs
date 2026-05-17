use leptos::prelude::*;
use stylance::import_crate_style;

import_crate_style!(style, "src/views/vendored/components/card.module.scss");

#[component]
pub fn Card(
    #[prop(into, default = String::new())] title: String,
    children: Children,
) -> impl IntoView {
    let header = if title.is_empty() {
        None
    } else {
        Some(view! {
            <header class=style::header>
                <h3 class=style::title>{title}</h3>
            </header>
        })
    };
    view! {
        <section class=style::card>
            {header}
            <div class=style::body>{children()}</div>
        </section>
    }
}
