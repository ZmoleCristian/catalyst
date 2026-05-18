#![allow(non_snake_case)]

use std::sync::Arc;

use leptos::prelude::*;

fn empty_slot() -> ChildrenFn {
    Arc::new(|| ().into_any())
}

#[component]
pub fn AppShell(
    #[prop(default = empty_slot())] sidebar: ChildrenFn,
    #[prop(default = empty_slot())] topbar_left: ChildrenFn,
    #[prop(default = empty_slot())] topbar_right: ChildrenFn,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    view! {
        <div class=format!("app-shell {class}")>
            <header class="app-shell-topbar">
                <div class="app-shell-topbar-left">{topbar_left()}</div>
                <div class="app-shell-topbar-right">{topbar_right()}</div>
            </header>
            <aside class="app-shell-sidebar">{sidebar()}</aside>
            <main class="app-shell-content">{children()}</main>
        </div>
    }
}
