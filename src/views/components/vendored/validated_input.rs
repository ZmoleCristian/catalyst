use leptos::prelude::*;
use stylance::import_crate_style;

use crate::meltdown::MeltDown;
use crate::structs::vendored::validators::Rule;

import_crate_style!(style, "src/views/components/vendored/validated_input.module.scss");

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
    #[prop(optional, into)] label: Option<String>,
    #[prop(optional, into)] placeholder: Option<String>,
    #[prop(optional, into)] input_type: Option<String>,
) -> impl IntoView {
    let id = format!("vi-{}", field);
    let id_for_input = id.clone();
    let id_for_label = id.clone();
    let error = RwSignal::new(None::<String>);
    let touched = RwSignal::new(false);
    let field_for_input = field.clone();
    let field_for_blur = field.clone();
    let resolved_type = match input_type {
        Some(t) => t,
        None => "text".to_string(),
    };

    let project_error = |result: Result<(), MeltDown>| -> Option<String> {
        match result {
            Ok(()) => None,
            Err(meltdown) => {
                meltdown.log();
                Some(meltdown.user_message())
            }
        }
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

    let label_view = match label {
        Some(text) => Some(view! { <label class=style::label for=id_for_label>{text}</label> }),
        None => None,
    };

    view! {
        <div class=style::group>
            {label_view}
            <input
                id=id_for_input
                type=resolved_type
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
