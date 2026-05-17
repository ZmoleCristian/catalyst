use leptos::prelude::*;
use stylance::import_crate_style;

use crate::structs::vendored::enum_options::EnumOptions;

import_crate_style!(style, "src/views/vendored/components/enum_autocomplete.module.scss");

#[component]
pub fn EnumAutocomplete<E>(
    value: RwSignal<Option<E>>,
    #[prop(into)] id: String,
    #[prop(into, default = String::from("Search…"))] placeholder: String,
) -> impl IntoView
where
    E: EnumOptions + Send + Sync,
{
    let query = RwSignal::new(String::new());
    let open = RwSignal::new(false);

    Effect::new(move |_| {
        match value.get() {
            Some(v) => match open.get_untracked() {
                false => query.set(label_of::<E>(&v).to_string()),
                true => {},
            },
            None => {},
        }
    });

    let on_input = move |ev: leptos::ev::Event| {
        query.set(event_target_value(&ev));
        open.set(true);
        value.set(None);
    };
    let on_focus = move |_| open.set(true);
    let on_blur = move |_| {
        open.set(false);
        if value.get_untracked().is_none() {
            query.set(String::new());
        }
    };

    view! {
        <div class=style::wrap>
            <input
                id=id
                type="text"
                class=style::input
                placeholder=placeholder
                autocomplete="off"
                prop:value=move || query.get()
                on:input=on_input
                on:focus=on_focus
                on:blur=on_blur
            />
            <Show when=move || open.get() fallback=|| ()>
                <div class=style::dropdown>
                    {move || render_options::<E>(value, query, open)}
                </div>
            </Show>
        </div>
    }
}

fn label_of<E>(v: &E) -> &'static str
where
    E: EnumOptions,
{
    for (variant, label, _) in E::options() {
        if variant == v {
            return *label;
        }
    }
    ""
}

fn render_options<E>(value: RwSignal<Option<E>>, query: RwSignal<String>, open: RwSignal<bool>) -> impl IntoView
where
    E: EnumOptions + Send + Sync,
{
    let q = query.get().to_lowercase();
    let filtered: Vec<&'static (E, &'static str, Option<&'static str>)> =
        E::options().iter().filter(|(_, label, _)| q.is_empty() || label.to_lowercase().contains(&q)).collect();

    match filtered.is_empty() {
        true => view! { <div class=style::empty>"No match"</div> }.into_any(),
        false => filtered
            .into_iter()
            .map(|(v, label, _)| {
                let v = *v;
                let label = *label;
                let on_pick = move |_| {
                    value.set(Some(v));
                    query.set(label.to_string());
                    open.set(false);
                };
                view! {
                    <button type="button" class=style::option on:mousedown=on_pick>
                        <span>{label}</span>
                    </button>
                }
            })
            .collect_view()
            .into_any(),
    }
}
