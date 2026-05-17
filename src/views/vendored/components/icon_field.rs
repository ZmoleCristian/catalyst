use leptos::prelude::*;

use crate::structs::vendored::leptos::IconSize;
use crate::views::vendored::components::icon::{Icon, Iconic};

#[component]
pub fn IconField<I>(
    icon: I,
    #[prop(into)] label: String,
    #[prop(into)] is_empty: Signal<bool>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView
where
    I: Iconic + Send + Sync,
{
    let label_stored = StoredValue::new(label);
    let class_stored = StoredValue::new(class);

    let data_filled = move || match is_empty.get() {
        true => "false",
        false => "true",
    };

    view! {
        <label class=format!("icon-field {}", class_stored.get_value()) data-bare="true" data-filled=data_filled>
            <span class="icon-field-icon">
                <Icon kind=icon size=IconSize::Md/>
            </span>
            <span class="icon-field-field">
                {children()}
                <span class="icon-field-label">{move || label_stored.get_value()}</span>
            </span>
        </label>
    }
}
