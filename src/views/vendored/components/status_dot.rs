use leptos::prelude::*;
use stylance::import_crate_style;

pub use crate::structs::vendored::leptos::StatusKind;

import_crate_style!(style, "src/views/vendored/components/status_dot.module.scss");

#[component]
pub fn StatusDot(kind: StatusKind, label: String) -> impl IntoView {
    let kind_attr = kind.as_str();
    view! {
        <span class=style::wrap data-kind=kind_attr>
            <span class=style::dot></span>
            <span class=style::label>{label}</span>
        </span>
    }
}

