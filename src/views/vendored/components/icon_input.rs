use leptos::prelude::*;

use crate::views::vendored::components::{icon::Iconic, icon_field::IconField};

#[component]
pub fn IconInput<I>(
    value: RwSignal<String>,
    icon: I,
    #[prop(into)] label: String,
    #[prop(into, default = String::from("text"))] input_type: String,
    #[prop(into, default = String::new())] id: String,
    #[prop(into, default = String::new())] inputmode: String,
    #[prop(into, default = String::new())] autocomplete: String,
    #[prop(default = 0u32)] maxlength: u32,
    #[prop(default = false)] uppercase: bool,
    #[prop(optional, into)] class: String,
) -> impl IntoView
where
    I: Iconic + Send + Sync,
{
    let has_browser_placeholder = matches!(
        input_type.as_str(),
        "datetime-local" | "date" | "time" | "month" | "week" | "color" | "file",
    );
    let id_stored = StoredValue::new(id);
    let type_stored = StoredValue::new(input_type);
    let inputmode_stored = StoredValue::new(inputmode);
    let autocomplete_stored = StoredValue::new(autocomplete);

    let on_input = move |ev: leptos::ev::Event| {
        let raw = event_target_value(&ev);
        match uppercase {
            true => value.set(raw.to_uppercase()),
            false => value.set(raw),
        }
    };

    let id_attr = move || {
        let s = id_stored.get_value();
        match s.is_empty() {
            true => None,
            false => Some(s),
        }
    };
    let inputmode_attr = move || {
        let s = inputmode_stored.get_value();
        match s.is_empty() {
            true => None,
            false => Some(s),
        }
    };
    let autocomplete_attr = move || {
        let s = autocomplete_stored.get_value();
        match s.is_empty() {
            true => None,
            false => Some(s),
        }
    };
    let maxlength_attr = move || match maxlength {
        0 => None,
        n => Some(n.to_string()),
    };
    let type_attr = move || type_stored.get_value();

    let is_empty = match has_browser_placeholder {
        true => Signal::derive(|| false),
        false => Signal::derive(move || value.with(|s| s.is_empty())),
    };

    let outer_class = format!("icon-input {class}");

    view! {
        <IconField icon=icon label=label is_empty=is_empty class=outer_class>
            <input
                id=id_attr
                type=type_attr
                class="icon-input-input"
                inputmode=inputmode_attr
                autocomplete=autocomplete_attr
                maxlength=maxlength_attr
                prop:value=move || value.get()
                on:input=on_input
            />
        </IconField>
    }
}
