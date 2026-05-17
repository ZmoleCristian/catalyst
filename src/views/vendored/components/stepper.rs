use leptos::prelude::*;

pub use crate::structs::vendored::leptos::{StepItem, StepStatus};

#[component]
pub fn Stepper(
    items: Vec<StepItem>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let last_idx = items.len().saturating_sub(1);
    view! {
        <ol class=format!("stepper {class}")>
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
                    <li class="stepper-item" data-status=status_attr>
                        <span class="stepper-marker" aria-hidden="true">{glyph}</span>
                        <span class="stepper-label">{label}</span>
                        <Show when=move || show_connector fallback=|| ()>
                            <span class="stepper-connector" aria-hidden="true"></span>
                        </Show>
                    </li>
                }
            }).collect_view()}
        </ol>
    }
}

