use leptos::prelude::*;

use crate::structs::vendored::derives::EnumLabel;

#[component]
pub fn CardChip<E>(
    value: E,
    #[prop(optional, into)] class: String,
) -> impl IntoView
where
    E: EnumLabel + Copy + 'static + Send + Sync,
{
    let label = value.label();
    view! { <span class=format!("card-chip {class}")>{label}</span> }
}
