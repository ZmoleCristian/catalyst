use leptos::prelude::*;

use crate::structs::vendored::enum_options::EnumOptions;

#[component]
pub fn EnumTagPicker<E>(
    value: RwSignal<Vec<E>>,
    #[prop(into)] id: String,
    #[prop(into, default = String::from("Add…"))] placeholder: String,
    #[prop(optional, into)] class: String,
) -> impl IntoView
where
    E: EnumOptions + Send + Sync,
{
    let query = RwSignal::new(String::new());
    let open = RwSignal::new(false);

    let on_input = move |ev: leptos::ev::Event| {
        query.set(event_target_value(&ev));
        open.set(true);
    };
    let on_focus = move |_| open.set(true);
    let on_blur = move |_| open.set(false);

    view! {
        <div class=format!("enum-tag-picker {class}")>
            <div class="enum-tag-picker-field">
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
                            <span class="enum-tag-picker-chip">
                                {label}
                                <span role="button" tabindex="0" class="enum-tag-picker-chip-remove" on:mousedown=on_remove aria-label="Remove">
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
                    class="enum-tag-picker-input"
                    placeholder=placeholder
                    autocomplete="off"
                    prop:value=move || query.get()
                    on:input=on_input
                    on:focus=on_focus
                    on:blur=on_blur
                />
            </div>
            <Show when=move || open.get() fallback=|| ()>
                <div class="enum-tag-picker-dropdown">
                    {move || render_options::<E>(value, query, open)}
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

fn render_options<E>(value: RwSignal<Vec<E>>, query: RwSignal<String>, open: RwSignal<bool>) -> impl IntoView
where
    E: EnumOptions + Send + Sync,
{
    let q = query.get().to_lowercase();
    let selected = value.with(|vs| vs.clone());
    let filtered: Vec<&'static (E, &'static str, Option<&'static str>)> =
        E::options().iter().filter(|(v, label, _)| !selected.contains(v) && (q.is_empty() || label.to_lowercase().contains(&q))).collect();

    match filtered.is_empty() {
        true => view! { <div class="enum-tag-picker-empty">"No match"</div> }.into_any(),
        false => filtered
            .into_iter()
            .map(|(v, label, category)| {
                let v = *v;
                let label = *label;
                let category = *category;
                let on_pick = move |_| {
                    value.update(|vs| vs.push(v));
                    query.set(String::new());
                    open.set(true);
                };
                view! {
                    <button type="button" class="enum-tag-picker-option" on:mousedown=on_pick>
                        <span>{label}</span>
                        {match category {
                            Some(c) => view! { <span class="enum-tag-picker-category-kicker">{c}</span> }.into_any(),
                            None => ().into_any(),
                        }}
                    </button>
                }
            })
            .collect_view()
            .into_any(),
    }
}
