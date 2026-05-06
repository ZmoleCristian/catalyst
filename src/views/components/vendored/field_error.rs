use leptos::prelude::*;
use stylance::import_crate_style;

import_crate_style!(style, "src/views/components/vendored/field_error.module.scss");

#[component]
pub fn FieldError(#[prop(into)] message: Signal<String>) -> impl IntoView {
    view! {
        {move || {
            let m = message.get();
            if m.is_empty() {
                None
            } else {
                Some(view! { <span class=style::error role="alert">{m}</span> })
            }
        }}
    }
}
