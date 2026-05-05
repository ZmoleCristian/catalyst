use leptos::prelude::*;
use stylance::import_crate_style;

use crate::structs::custom::icons::IconKind;
use crate::structs::vendored::leptos::{IconSize, Theme};
use crate::views::components::vendored::Icon;
use crate::views::signals::vendored::theme::use_theme;

import_crate_style!(style, "src/views/components/vendored/dark_mode_toggle.module.scss");

#[component]
pub fn DarkModeToggle() -> impl IntoView {
    let theme = use_theme();
    let on_click = move |_| theme.set(theme.get().toggled());
    view! {
        <button type="button" on:click=on_click class=style::toggle aria-label="Toggle theme">
            {move || match theme.get() {
                Theme::Dark => view! { <Icon kind=IconKind::Sun size=IconSize::Sm/> }.into_any(),
                Theme::Light => view! { <Icon kind=IconKind::Moon size=IconSize::Sm/> }.into_any(),
            }}
        </button>
    }
}
