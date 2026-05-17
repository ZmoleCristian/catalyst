use leptos::prelude::*;
use stylance::import_crate_style;

import_crate_style!(style, "src/views/vendored/components/cells/empty.module.scss");

#[component]
pub fn EmptyCell() -> impl IntoView {
    view! {
        <span class=style::empty>"\u{2014}"</span>
    }
}

