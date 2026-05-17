use leptos::prelude::*;
use stylance::import_crate_style;

use crate::meltdown::MeltDown;
use crate::structs::vendored::validators::Rule;

import_crate_style!(style, "src/views/vendored/components/validated_input.module.scss");

fn first_failure(rules: &[Rule], field: &str, value: &str) -> Result<(), MeltDown> {
    for rule in rules {
        rule.check(field, value)?;
    }
    Ok(())
}

#[component]
pub fn ValidatedInput(
    #[prop(into)] field: String,
    rules: &'static [Rule],
    value: RwSignal<String>,
    #[prop(into, default = String::new())] label: String,
    #[prop(into, default = String::new())] placeholder: String,
    #[prop(into, default = "text".to_string())] input_type: String,
) -> impl IntoView {
    let id = format!("vi-{}", field);
    let id_for_input = id.clone();
    let id_for_label = id.clone();
    let error = RwSignal::new(None::<String>);
    let touched = RwSignal::new(false);
    let field_for_input = field.clone();
    let field_for_blur = field.clone();

    let project_error = |result: Result<(), MeltDown>| -> Option<String> {
        let Err(meltdown) = result else {
            return None;
        };
        Some(meltdown.user_message())
    };

    let on_input = move |ev: leptos::ev::Event| {
        let raw = event_target_value(&ev);
        value.set(raw.clone());
        if !touched.get() {
            return;
        }
        error.set(project_error(first_failure(rules, &field_for_input, &raw)));
    };

    let on_blur = move |_| {
        touched.set(true);
        error.set(project_error(first_failure(rules, &field_for_blur, &value.get())));
    };

    let label_view = match label.is_empty() {
        true => ().into_any(),
        false => view! { <label class=style::label for=id_for_label>{label}</label> }.into_any(),
    };

    view! {
        <div class=style::group>
            {label_view}
            <input
                id=id_for_input
                type=input_type
                class=style::input
                class:invalid=move || error.get().is_some()
                placeholder=placeholder
                prop:value=move || value.get()
                on:input=on_input
                on:blur=on_blur
            />
            {move || error.get().map(|msg| view! {
                <span class=style::error role="alert">{msg}</span>
            })}
        </div>
    }
}
