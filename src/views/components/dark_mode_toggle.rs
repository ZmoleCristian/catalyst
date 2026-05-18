#![allow(non_snake_case)]

use leptos::prelude::*;

use crate::{
    structs::{
        icons::IconKind,
        vendored::leptos::{IconSize, Theme},
    },
    views::vendored::{components::Icon, signals::theme::use_theme},
};

#[component]
pub fn DarkModeToggle(#[prop(optional, into)] class: String) -> impl IntoView {
    let theme = use_theme();
    let on_click = move |_| theme.set(theme.get().toggled());
    view! {
        <button type="button" on:click=on_click class=format!("dark-mode-toggle {class}") aria-label="Toggle theme">
            {move || match theme.get() {
                Theme::Dark => view! { <Icon kind=IconKind::Sun size=IconSize::Sm/> }.into_any(),
                Theme::Light => view! { <Icon kind=IconKind::Moon size=IconSize::Sm/> }.into_any(),
            }}
        </button>
    }
}
