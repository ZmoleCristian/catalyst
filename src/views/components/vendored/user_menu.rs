use leptos::ev::{FocusEvent, MouseEvent};
use leptos::prelude::*;
use leptos_router::components::A;
use stylance::import_crate_style;

use crate::structs::custom::icons::IconKind;
use crate::structs::vendored::leptos::{IconSize, RouteName, Theme};
use crate::views::components::vendored::Icon;
use crate::views::signals::vendored::session::use_session;
use crate::views::signals::vendored::theme::use_theme;

import_crate_style!(style, "src/views/components/vendored/user_menu.module.scss");

#[component]
pub fn UserMenu() -> impl IntoView {
    let session_signal = use_session().signal();
    let theme = use_theme();
    let open = RwSignal::new(false);

    let user_label = move || match session_signal.get() {
        Some(ctx) => format!("user #{}", ctx.user_id),
        None => String::new(),
    };

    let on_trigger = move |ev: MouseEvent| {
        ev.prevent_default();
        open.update(|v| *v = !*v);
    };

    let on_focusout = move |ev: FocusEvent| {
        let still_inside = focus_target_within_menu(&ev);
        match still_inside {
            true => {}
            false => open.set(false),
        }
    };

    let on_theme_toggle = move |ev: MouseEvent| {
        ev.prevent_default();
        theme.set(theme.get().toggled());
    };

    view! {
        <div class=style::wrap data-user-menu="root" on:focusout=on_focusout>
            <button
                type="button"
                class=style::trigger
                aria-haspopup="menu"
                aria-expanded=move || open.get().to_string()
                on:click=on_trigger
            >
                <Icon kind=IconKind::User size=IconSize::Sm/>
            </button>
            <Show when=move || open.get() fallback=|| ()>
                <div class=style::dropdown role="menu" data-user-menu="panel">
                    <div class=style::header>{user_label}</div>
                    <button
                        type="button"
                        class=style::row
                        role="menuitem"
                        on:mousedown=on_theme_toggle
                    >
                        {move || match theme.get() {
                            Theme::Dark => view! {
                                <Icon kind=IconKind::Sun size=IconSize::Sm/>
                                <span>"Light mode"</span>
                            }.into_any(),
                            Theme::Light => view! {
                                <Icon kind=IconKind::Moon size=IconSize::Sm/>
                                <span>"Dark mode"</span>
                            }.into_any(),
                        }}
                    </button>
                    <div class=style::divider/>
                    <A href={RouteName::Logout.path().to_string()}>
                        <span class=style::row role="menuitem">
                            <Icon kind=IconKind::Logout size=IconSize::Sm/>
                            <span>"Sign out"</span>
                        </span>
                    </A>
                </div>
            </Show>
        </div>
    }
}

#[cfg(target_arch = "wasm32")]
fn focus_target_within_menu(ev: &FocusEvent) -> bool {
    use wasm_bindgen::JsCast;
    let related = match ev.related_target() {
        Some(t) => t,
        None => return false,
    };
    let node = match related.dyn_ref::<web_sys::Node>() {
        Some(n) => n.clone(),
        None => return false,
    };
    let mut cur = Some(node);
    loop {
        let n = match cur {
            Some(n) => n,
            None => return false,
        };
        let element_opt = n.dyn_ref::<web_sys::Element>().cloned();
        match element_opt {
            Some(el) => match el.get_attribute("data-user-menu").is_some() {
                true => return true,
                false => {}
            },
            None => {}
        }
        cur = n.parent_node();
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn focus_target_within_menu(_ev: &FocusEvent) -> bool {
    false
}
