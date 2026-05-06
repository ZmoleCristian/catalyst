use leptos::prelude::*;
use stylance::import_crate_style;

use crate::structs::vendored::enum_options::EnumOptions;

import_crate_style!(style, "src/views/components/vendored/enum_select.module.scss");

#[component]
pub fn EnumSelect<E>(
    value: RwSignal<Option<E>>,
    #[prop(into)] id: String,
    #[prop(into, default = String::new())] placeholder: String,
    #[prop(default = false)] required: bool,
) -> impl IntoView
where
    E: EnumOptions + Send + Sync,
{
    let on_change = move |ev: leptos::ev::Event| {
        let raw = event_target_value(&ev);
        if raw.is_empty() {
            value.set(None);
            return;
        }
        let mut found: Option<E> = None;
        for (variant, _, _) in E::options().iter() {
            if variant.as_str() == raw {
                found = Some(*variant);
            }
        }
        value.set(found);
    };

    let placeholder_visible = !placeholder.is_empty() || !required;

    view! {
        <select
            id=id
            class=style::select
            required=required
            prop:value=move || match value.get() {
                Some(v) => v.as_str().to_string(),
                None => String::new(),
            }
            on:change=on_change
        >
            <Show when=move || placeholder_visible fallback=|| ()>
                <option value="" selected=move || value.get().is_none()>
                    {placeholder.clone()}
                </option>
            </Show>
            {E::options().iter().map(|(v, label, _category)| {
                let value_str = v.as_str();
                let label_str = *label;
                let v_copy = *v;
                view! {
                    <option
                        value=value_str
                        selected=move || value.get() == Some(v_copy)
                    >
                        {label_str}
                    </option>
                }
            }).collect_view()}
        </select>
    }
}
