use leptos::prelude::*;
use stylance::import_crate_style;

import_crate_style!(style, "src/views/components/vendored/cells/percent.module.scss");

#[component]
pub fn PercentCell(value: f64, #[prop(default = 1)] decimals: u8) -> impl IntoView {
    let formatted = format!("{:.prec$}%", value, prec = decimals as usize);
    view! {
        <span class=style::percent>{formatted}</span>
    }
}

