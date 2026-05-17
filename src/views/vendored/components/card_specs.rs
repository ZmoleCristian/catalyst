use leptos::prelude::*;
use stylance::import_crate_style;

import_crate_style!(style, "src/views/vendored/components/card.module.scss");

#[component]
pub fn CardSpecs(items: Vec<(String, String)>) -> impl IntoView {
    let cells = items.into_iter().map(|(label, value)| {
        view! {
            <div class=style::spec_cell>
                <span class=style::spec_label>{label}</span>
                <span class=style::spec_value>{value}</span>
            </div>
        }
    }).collect::<Vec<_>>();
    view! { <div class=style::specs>{cells}</div> }
}
