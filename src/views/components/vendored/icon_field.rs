use leptos::prelude::*;
use stylance::import_crate_style;

use crate::structs::vendored::leptos::IconSize;
use crate::views::components::vendored::icon::{Icon, Iconic};

import_crate_style!(style, "src/views/components/vendored/icon_field.module.scss");

#[component]
pub fn IconField<I>(
    icon: I,
    #[prop(into)] label: String,
    #[prop(into)] is_empty: Signal<bool>,
    children: Children,
) -> impl IntoView
where
    I: Iconic + Send + Sync,
{
    let label_stored = StoredValue::new(label);

    let data_filled = move || match is_empty.get() {
        true => "false",
        false => "true",
    };

    view! {
        <label class=style::wrap data-bare="true" data-filled=data_filled>
            <span class=style::icon>
                <Icon kind=icon size=IconSize::Md/>
            </span>
            <span class=style::field>
                {children()}
                <span class=style::label>{move || label_stored.get_value()}</span>
            </span>
        </label>
    }
}
