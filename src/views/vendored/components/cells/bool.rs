use leptos::prelude::*;

pub use crate::structs::vendored::leptos::BoolVariant;

#[component]
pub fn BoolCell(
    value: bool,
    #[prop(default = BoolVariant::Check)] variant: BoolVariant,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    match variant {
        BoolVariant::Check => {
            let glyph = if value { "\u{2713}" } else { "\u{2717}" };
            let cls = if value {
                format!("bool-check bool-true-val {class}")
            } else {
                format!("bool-check bool-false-val {class}")
            };
            view! {
                <span class=cls aria-label=if value { "true" } else { "false" }>{glyph}</span>
            }
            .into_any()
        }
        BoolVariant::YesNo => {
            let text = if value { "Yes" } else { "No" };
            let cls = if value {
                format!("bool-yesno bool-true-val {class}")
            } else {
                format!("bool-yesno bool-false-val {class}")
            };
            view! {
                <span class=cls>{text}</span>
            }
            .into_any()
        }
        BoolVariant::Badge => {
            let text = if value { "true" } else { "false" };
            let cls = if value {
                format!("bool-badge bool-badge-true {class}")
            } else {
                format!("bool-badge bool-badge-false {class}")
            };
            view! {
                <span class=cls>{text}</span>
            }
            .into_any()
        }
    }
}

