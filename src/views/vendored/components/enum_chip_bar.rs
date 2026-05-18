use leptos::prelude::*;

use crate::structs::vendored::derives::{EnumIter, EnumLabel};

#[component]
pub fn EnumChipBar<E>(signal: RwSignal<Option<E>>, #[prop(into, default = String::from("All"))] all_label: String, #[prop(default = true)] all_chip: bool, #[prop(optional, into)] class: String) -> impl IntoView
where
    E: EnumLabel + EnumIter + PartialEq + Send + Sync + 'static,
{
    let chips = E::ALL
        .iter()
        .map(|variant| {
            let v = *variant;
            let label = v.label();
            let is_active = Signal::derive(move || signal.get() == Some(v));
            let chip_class = move || match is_active.get() {
                true => "enum-chip-bar-chip enum-chip-bar-chip-active".to_string(),
                false => "enum-chip-bar-chip".to_string(),
            };
            view! {
                <button
                    type="button"
                    class=chip_class
                    on:click=move |_| signal.set(Some(v))>
                    {label}
                </button>
            }
        })
        .collect_view();

    let all_btn = match all_chip {
        true => {
            let is_active = Signal::derive(move || signal.get().is_none());
            let chip_class = move || match is_active.get() {
                true => "enum-chip-bar-chip enum-chip-bar-chip-active".to_string(),
                false => "enum-chip-bar-chip".to_string(),
            };
            view! {
                <button
                    type="button"
                    class=chip_class
                    on:click=move |_| signal.set(None)>
                    {all_label.clone()}
                </button>
            }
            .into_any()
        }
        false => ().into_any(),
    };

    view! {
        <div class=format!("enum-chip-bar {class}")>
            {all_btn}
            {chips}
        </div>
    }
}
