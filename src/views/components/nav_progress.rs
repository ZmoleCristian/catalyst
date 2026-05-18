#![allow(non_snake_case)]

use leptos::prelude::*;
use leptos_router::hooks::use_location;

use crate::views::vendored::signals::nav::{schedule_idle, use_nav_store, NavState};

#[component]
pub fn NavProgress(#[prop(optional, into)] class: String) -> impl IntoView {
    let store = use_nav_store();
    let pathname = use_location().pathname;

    Effect::new(move |_| {
        let current = pathname.get();
        let target = store.target.get_untracked();
        let state = store.state.get_untracked();
        if let (NavState::Pending(_start), Some(target_path)) = (state, target.as_ref()) {
            if &current == target_path {
                store.state.set(NavState::Settled);
                schedule_idle(store, 200);
            }
        }
    });

    let extra_class = class;
    let class_attr = move || {
        let state_class = match store.state.get() {
            NavState::Idle => "nav-progress-idle",
            NavState::Pending(_) => "nav-progress-pending",
            NavState::Settled => "nav-progress-settled",
        };
        format!("nav-progress {} {}", state_class, extra_class)
    };

    view! {
        <div class=class_attr role="progressbar" aria-hidden="true"></div>
    }
}
