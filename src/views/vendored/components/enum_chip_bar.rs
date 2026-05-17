use leptos::prelude::*;
use stylance::import_crate_style;

use crate::structs::vendored::derives::{EnumIter, EnumLabel};

import_crate_style!(style, "src/views/vendored/components/enum_chip_bar.module.scss");

#[component]
pub fn EnumChipBar<E>(
    signal: RwSignal<Option<E>>,
    #[prop(into, default = String::from("All"))] all_label: String,
    #[prop(default = true)] all_chip: bool,
) -> impl IntoView
where
    E: EnumLabel + EnumIter + PartialEq + Send + Sync + 'static,
{
    let chips = E::ALL.iter().map(|variant| {
        let v = *variant;
        let label = v.label();
        let is_active = Signal::derive(move || signal.get() == Some(v));
        let class = move || match is_active.get() {
            true => format!("{} {}", style::chip, style::chip_active),
            false => style::chip.to_string(),
        };
        view! {
            <button
                type="button"
                class=class
                on:click=move |_| signal.set(Some(v))>
                {label}
            </button>
        }
    }).collect_view();

    let all_btn = match all_chip {
        true => {
            let is_active = Signal::derive(move || signal.get().is_none());
            let class = move || match is_active.get() {
                true => format!("{} {}", style::chip, style::chip_active),
                false => style::chip.to_string(),
            };
            view! {
                <button
                    type="button"
                    class=class
                    on:click=move |_| signal.set(None)>
                    {all_label.clone()}
                </button>
            }.into_any()
        }
        false => ().into_any(),
    };

    view! {
        <div class=style::bar>
            {all_btn}
            {chips}
        </div>
    }
}
