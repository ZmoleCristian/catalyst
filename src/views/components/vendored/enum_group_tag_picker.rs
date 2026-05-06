use std::collections::BTreeMap;

use leptos::prelude::*;
use stylance::import_crate_style;

use crate::structs::vendored::enum_options::EnumOptions;

import_crate_style!(style, "src/views/components/vendored/enum_tag_picker.module.scss");

#[component]
pub fn EnumGroupTagPicker<E>(
    value: RwSignal<Vec<E>>,
    #[prop(into)] id: String,
    #[prop(into, default = String::from("Add…"))] placeholder: String,
    #[prop(into, default = String::from("Other"))] uncategorized_label: String,
) -> impl IntoView
where
    E: EnumOptions + Send + Sync,
{
    let query = RwSignal::new(String::new());
    let open = RwSignal::new(false);
    let uncategorized_label = StoredValue::new(uncategorized_label);

    let on_input = move |ev: leptos::ev::Event| {
        query.set(event_target_value(&ev));
        open.set(true);
    };
    let on_focus = move |_| open.set(true);
    let on_blur = move |_| open.set(false);

    view! {
        <div class=style::wrap>
            <div class=style::field>
                {move || {
                    let chips = value.with(|vs| vs.iter().copied().collect::<Vec<E>>());
                    chips.into_iter().map(|chip| {
                        let label = label_of::<E>(&chip);
                        let on_remove = move |ev: leptos::ev::MouseEvent| {
                            ev.prevent_default();
                            ev.stop_propagation();
                            value.update(|vs| vs.retain(|v| *v != chip));
                        };
                        view! {
                            <span class=style::chip>
                                {label}
                                <span role="button" tabindex="0" class=style::chip_remove on:mousedown=on_remove aria-label="Remove">
                                    <svg viewBox="0 0 16 16" width="0.75rem" height="0.75rem" fill="none" stroke="currentColor" stroke-width="2.25" stroke-linecap="round">
                                        <path d="M4 4 L12 12 M12 4 L4 12"/>
                                    </svg>
                                </span>
                            </span>
                        }
                    }).collect_view()
                }}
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
            </div>
            <Show when=move || open.get() fallback=|| ()>
                <div class=style::dropdown>
                    {move || render_groups::<E>(value, query, open, uncategorized_label.get_value())}
                </div>
            </Show>
        </div>
    }
}

fn label_of<E>(value: &E) -> &'static str
where
    E: EnumOptions,
{
    for (v, label, _) in E::options() {
        if v == value {
            return *label;
        }
    }
    ""
}

fn render_groups<E>(value: RwSignal<Vec<E>>, query: RwSignal<String>, open: RwSignal<bool>, uncategorized_label: String) -> impl IntoView
where
    E: EnumOptions + Send + Sync,
{
    let q = query.get().to_lowercase();
    let selected = value.with(|vs| vs.clone());
    let mut groups: BTreeMap<String, Vec<(E, &'static str)>> = BTreeMap::new();
    for (v, label, category) in E::options() {
        if selected.contains(v) {
            continue;
        }
        if !q.is_empty() && !label.to_lowercase().contains(&q) {
            continue;
        }
        let group_key = match category {
            Some(c) => c.to_string(),
            None => uncategorized_label.clone(),
        };
        groups.entry(group_key).or_default().push((*v, *label));
    }

    match groups.is_empty() {
        true => view! { <div class=style::empty>"No match"</div> }.into_any(),
        false => groups
            .into_iter()
            .map(|(group_label, items)| {
                let head = group_label.clone();
                view! {
                    <>
                        <div class=style::group_head>{head}</div>
                        {items.into_iter().map(|(v, label)| {
                            let on_pick = move |_| {
                                value.update(|vs| vs.push(v));
                                query.set(String::new());
                                open.set(true);
                            };
                            view! {
                                <button type="button" class=style::option on:mousedown=on_pick>
                                    <span>{label}</span>
                                </button>
                            }
                        }).collect_view()}
                    </>
                }
            })
            .collect_view()
            .into_any(),
    }
}
