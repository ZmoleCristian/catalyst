use leptos::prelude::*;
use stylance::import_crate_style;

import_crate_style!(style, "src/views/vendored/components/empty_state.module.scss");

#[component]
pub fn EmptyState(title: String, message: String) -> impl IntoView {
    view! {
        <div class=style::wrap role="status">
            <h2 class=style::title>{title}</h2>
            <p class=style::message>{message}</p>
        </div>
    }
}
