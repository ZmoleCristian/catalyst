use leptos::html;
use leptos::prelude::*;

use crate::structs::vendored::enum_options::EnumOptions;

#[component]
pub fn EnumGroupTagPicker<E>(
    value: RwSignal<Vec<E>>,
    #[prop(into)] id: String,
    #[prop(into, default = String::from("Add…"))] placeholder: String,
    #[prop(into, default = String::from("Other"))] uncategorized_label: String,
    #[prop(optional, into)] class: String,
) -> impl IntoView
where
    E: EnumOptions + Send + Sync,
{
    let query = RwSignal::new(String::new());
    let open = RwSignal::new(false);
    let highlighted: RwSignal<usize> = RwSignal::new(0);
    let direction_up = RwSignal::new(false);
    let uncategorized_stored = StoredValue::new(uncategorized_label);
    let wrap_ref: NodeRef<html::Div> = NodeRef::new();

    let recompute_direction = move || {
        direction_up.set(measure_should_flip_up(wrap_ref));
    };

    let on_input = move |ev: leptos::ev::Event| {
        query.set(event_target_value(&ev));
        highlighted.set(0);
        open.set(true);
        recompute_direction();
    };
    let on_focus = move |_| {
        open.set(true);
        recompute_direction();
    };
    let on_blur = move |_| open.set(false);

    let on_keydown = move |ev: leptos::ev::KeyboardEvent| {
        let key = ev.key();
        let selected = value.get_untracked();
        let q = query.get_untracked();
        let filtered = compute_filtered::<E>(&selected, &q, &uncategorized_stored.get_value());
        let count = filtered.len();
        match key.as_str() {
            "ArrowDown" => {
                ev.prevent_default();
                open.set(true);
                match count {
                    0 => highlighted.set(0),
                    n => highlighted.update(|h| *h = (*h + 1) % n),
                }
            }
            "ArrowUp" => {
                ev.prevent_default();
                open.set(true);
                match count {
                    0 => highlighted.set(0),
                    n => highlighted.update(|h| *h = (*h + n - 1) % n),
                }
            }
            "Enter" => match count {
                0 => {}
                n => {
                    ev.prevent_default();
                    let idx = highlighted.get_untracked().min(n - 1);
                    let picked = filtered[idx].0;
                    value.update(|vs| vs.push(picked));
                    query.set(String::new());
                    highlighted.set(0);
                    open.set(true);
                }
            },
            "Escape" => {
                open.set(false);
            }
            _other => {}
        }
    };

    view! {
        <div class=format!("enum-tag-picker {class}") node_ref=wrap_ref>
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
                                <span role="button" tabindex="-1" class="enum-tag-picker-chip-remove" on:mousedown=on_remove aria-label="Remove">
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
                    on:keydown=on_keydown
                />
            </div>
            <Show when=move || open.get() fallback=|| ()>
                <div
                    class="enum-tag-picker-dropdown"
                    data-direction=move || match direction_up.get() {
                        true => "up",
                        false => "down",
                    }
                >
                    {move || render_filtered::<E>(value, query, open, highlighted, uncategorized_stored.get_value())}
                </div>
            </Show>
        </div>
    }
}

#[cfg(target_arch = "wasm32")]
const DROPDOWN_MAX_HEIGHT_PX: f64 = 288.0;

#[cfg(target_arch = "wasm32")]
fn measure_should_flip_up(wrap_ref: NodeRef<html::Div>) -> bool {
    let el = match wrap_ref.get_untracked() {
        Some(e) => e,
        None => return false,
    };
    let window = match web_sys::window() {
        Some(w) => w,
        None => return false,
    };
    let Ok(v) = window.inner_height() else {
        return false;
    };
    let viewport_h = match v.as_f64() {
        Some(h) => h,
        None => return false,
    };
    let rect = el.get_bounding_client_rect();
    let space_below = viewport_h - rect.bottom();
    let space_above = rect.top();
    space_below < DROPDOWN_MAX_HEIGHT_PX && space_above > space_below
}

#[cfg(not(target_arch = "wasm32"))]
fn measure_should_flip_up(_wrap_ref: NodeRef<html::Div>) -> bool {
    false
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

fn compute_filtered<E>(selected: &[E], query: &str, uncategorized_label: &str) -> Vec<(E, &'static str, String)>
where
    E: EnumOptions,
{
    let q = query.to_lowercase();
    let mut out: Vec<(E, &'static str, String)> = Vec::new();
    for (v, label, category) in E::options() {
        if selected.contains(v) {
            continue;
        }
        if !q.is_empty() && !label.to_lowercase().contains(&q) {
            continue;
        }
        let cat = match category {
            Some(c) => c.to_string(),
            None => uncategorized_label.to_string(),
        };
        out.push((*v, *label, cat));
    }
    out.sort_by(|a, b| a.2.cmp(&b.2));
    out
}

fn render_filtered<E>(
    value: RwSignal<Vec<E>>,
    query: RwSignal<String>,
    open: RwSignal<bool>,
    highlighted: RwSignal<usize>,
    uncategorized_label: String,
) -> impl IntoView
where
    E: EnumOptions + Send + Sync,
{
    let selected = value.with(|vs| vs.clone());
    let q = query.get();
    let filtered = compute_filtered::<E>(&selected, &q, &uncategorized_label);
    let highlight = highlighted.get();

    match filtered.is_empty() {
        true => view! { <div class="enum-tag-picker-empty">"No match"</div> }.into_any(),
        false => {
            let mut last_cat: Option<String> = None;
            let mut nodes: Vec<leptos::prelude::AnyView> = Vec::new();
            for (idx, (v, label, cat)) in filtered.into_iter().enumerate() {
                let new_group = match &last_cat {
                    Some(prev) => prev != &cat,
                    None => true,
                };
                match new_group {
                    true => {
                        let head = cat.clone();
                        nodes.push(view! { <div class="enum-tag-picker-group-head">{head}</div> }.into_any());
                        last_cat = Some(cat);
                    }
                    false => {}
                }
                let active = idx == highlight;
                let on_pick = move |ev: leptos::ev::MouseEvent| {
                    ev.prevent_default();
                    value.update(|vs| vs.push(v));
                    query.set(String::new());
                    highlighted.set(0);
                    open.set(true);
                };
                let cls = match active {
                    true => "enum-tag-picker-option enum-tag-picker-option-active".to_string(),
                    false => "enum-tag-picker-option".to_string(),
                };
                nodes.push(
                    view! {
                        <button type="button" tabindex="-1" class=cls on:mousedown=on_pick>
                            <span>{label}</span>
                        </button>
                    }
                    .into_any(),
                );
            }
            nodes.collect_view().into_any()
        }
    }
}
