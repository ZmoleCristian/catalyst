use leptos::prelude::*;
use stylance::import_crate_style;

pub use crate::structs::vendored::leptos::{StepItem, StepStatus};

import_crate_style!(style, "src/views/vendored/components/stepper.module.scss");

#[component]
pub fn Stepper(items: Vec<StepItem>) -> impl IntoView {
    let last_idx = items.len().saturating_sub(1);
    view! {
        <ol class=style::wrap>
            {items.into_iter().enumerate().map(|(idx, item)| {
                let status_attr = item.status.as_str();
                let label = item.label;
                let number = format!("{}", idx + 1);
                let show_connector = idx < last_idx;
                let glyph = match item.status {
                    StepStatus::Done => "\u{2713}".to_string(),
                    StepStatus::Error => "\u{2717}".to_string(),
                    StepStatus::Pending => number.clone(),
                    StepStatus::Active => number.clone(),
                };
                view! {
                    <li class=style::item data-status=status_attr>
                        <span class=style::marker aria-hidden="true">{glyph}</span>
                        <span class=style::label>{label}</span>
                        <Show when=move || show_connector fallback=|| ()>
                            <span class=style::connector aria-hidden="true"></span>
                        </Show>
                    </li>
                }
            }).collect_view()}
        </ol>
    }
}

