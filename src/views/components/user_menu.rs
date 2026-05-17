use leptos::callback::Callback;
use leptos::ev::{FocusEvent, MouseEvent};
use leptos::prelude::*;
use leptos_router::components::A;

use crate::structs::vendored::leptos::UserMenuOpen;

fn use_user_menu_open() -> RwSignal<bool> {
    match use_context::<UserMenuOpen>() {
        Some(c) => c.0,
        None => panic!("UserMenuTrigger / UserMenuPanel must be inside <UserMenuRoot>"),
    }
}

#[component]
pub fn UserMenuRoot(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let open = RwSignal::new(false);
    provide_context(UserMenuOpen(open));

    let on_focusout = move |ev: FocusEvent| match focus_target_within_menu(&ev) {
        true => {}
        false => open.set(false),
    };

    view! {
        <div class=format!("user-menu {class}") data-user-menu="root" on:focusout=on_focusout>
            {children()}
        </div>
    }
}

#[component]
pub fn UserMenuTrigger(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let open = use_user_menu_open();
    let on_click = move |ev: MouseEvent| {
        ev.prevent_default();
        open.update(|v| *v = !*v);
    };
    view! {
        <button
            type="button"
            class=format!("user-menu-trigger {class}")
            aria-haspopup="menu"
            aria-expanded=move || open.get().to_string()
            on:click=on_click
        >
            {children()}
        </button>
    }
}

#[component]
pub fn UserMenuPanel(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let open = use_user_menu_open();
    view! {
        <div
            class=format!("user-menu-dropdown {class}")
            role="menu"
            data-user-menu="panel"
            data-open=move || open.get().to_string()
        >
            {children()}
        </div>
    }
}

#[component]
pub fn UserMenuHeader(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! { <div class=format!("user-menu-header {class}")>{children()}</div> }
}

#[component]
pub fn UserMenuLink(
    #[prop(into)] href: String,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    view! {
        <A href=href>
            <span class=format!("user-menu-row {class}") role="menuitem">{children()}</span>
        </A>
    }
}

#[component]
pub fn UserMenuButton(
    on_click: Callback<MouseEvent>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let on_md = move |ev: MouseEvent| {
        on_click.run(ev);
    };
    view! {
        <button type="button" class=format!("user-menu-row {class}") role="menuitem" on:mousedown=on_md>
            {children()}
        </button>
    }
}

#[component]
pub fn UserMenuDivider(#[prop(optional, into)] class: String) -> impl IntoView {
    view! { <div class=format!("user-menu-divider {class}")/> }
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
