use leptos::prelude::*;

pub use crate::structs::vendored::leptos::BadgeColor;

#[component]
pub fn BadgeCell(
    #[prop(into)] text: Signal<String>,
    #[prop(default = BadgeColor::Default)] color: BadgeColor,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let cls = match color {
        BadgeColor::Default => format!("badge {class}"),
        BadgeColor::Success => format!("badge badge-success {class}"),
        BadgeColor::Warning => format!("badge badge-warning {class}"),
        BadgeColor::Danger => format!("badge badge-danger {class}"),
        BadgeColor::Info => format!("badge badge-info {class}"),
    };
    view! {
        <span class=cls>{move || text.get()}</span>
    }
}

