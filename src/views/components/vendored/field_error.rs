use leptos::prelude::*;
use stylance::import_crate_style;

import_crate_style!(style, "src/views/components/vendored/field_error.module.scss");

#[component]
pub fn FieldError(#[prop(into)] message: Signal<Option<String>>) -> impl IntoView {
    view! {
        {move || message.get().map(|m| view! {
            <span class=style::error role="alert">{m}</span>
        })}
    }
}
