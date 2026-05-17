use leptos::prelude::*;
use stylance::import_crate_style;

use crate::structs::vendored::derives::EnumLabel;

import_crate_style!(style, "src/views/vendored/components/card.module.scss");

#[component]
pub fn CardChip<E>(value: E) -> impl IntoView
where
    E: EnumLabel + Copy + 'static + Send + Sync,
{
    let label = value.label();
    view! { <span class=style::chip>{label}</span> }
}
