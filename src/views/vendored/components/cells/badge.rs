use leptos::prelude::*;
use stylance::import_crate_style;

pub use crate::structs::vendored::leptos::BadgeColor;

import_crate_style!(style, "src/views/vendored/components/cells/badge.module.scss");

#[component]
pub fn BadgeCell(
    #[prop(into)] text: Signal<String>,
    #[prop(default = BadgeColor::Default)] color: BadgeColor,
) -> impl IntoView {
    let cls = match color {
        BadgeColor::Default => style::badge.to_string(),
        BadgeColor::Success => format!("{} {}", style::badge, style::success),
        BadgeColor::Warning => format!("{} {}", style::badge, style::warning),
        BadgeColor::Danger => format!("{} {}", style::badge, style::danger),
        BadgeColor::Info => format!("{} {}", style::badge, style::info),
    };
    view! {
        <span class=cls>{move || text.get()}</span>
    }
}

