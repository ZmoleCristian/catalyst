use std::fmt::Display;

use leptos::prelude::*;

#[component]
pub fn EnumCell<E>(
    value: E,
    color: fn(&E) -> &'static str,
    #[prop(optional, into)] class: String,
) -> impl IntoView
where
    E: Display + Clone + Send + Sync + 'static,
{
    let label = value.to_string();
    let suffix = color(&value);
    let cls = format!("enum-cell-pill enum-cell-colored {class}");
    view! {
        <span
            class=cls
            data-variant=suffix
        >
            {label}
        </span>
    }
}

