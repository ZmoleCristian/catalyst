use leptos::prelude::*;

#[component]
pub fn FieldError(
    #[prop(into)] message: Signal<String>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let class_stored = StoredValue::new(class);
    view! {
        {move || {
            let m = message.get();
            if m.is_empty() {
                None
            } else {
                let extra = class_stored.get_value();
                Some(view! { <span class=format!("field-error {extra}") role="alert">{m}</span> })
            }
        }}
    }
}
