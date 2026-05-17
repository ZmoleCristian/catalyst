use leptos::prelude::*;

pub use crate::structs::vendored::leptos::StatusKind;

#[component]
pub fn StatusDot(
    kind: StatusKind,
    label: String,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let kind_attr = kind.as_str();
    view! {
        <span class=format!("status-dot {class}") data-kind=kind_attr>
            <span class="status-dot-dot"></span>
            <span class="status-dot-label">{label}</span>
        </span>
    }
}

