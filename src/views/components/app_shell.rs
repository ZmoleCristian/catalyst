use std::sync::Arc;

use leptos::prelude::*;
use leptos_router::{components::A, hooks::use_location};

use crate::{
    cfg,
    structs::vendored::leptos::RouteName,
    views::{
        components::{topbar_auth_actions, AppNav, PublicFooter},
        vendored::{
            components::{empty_slot, AuthSwitch, ShellFrame},
            signals::session::use_session,
        },
    },
};

#[component]
pub fn AppShell(children: Children) -> impl IntoView {
    let pathname = use_location().pathname;
    let data_bare = Signal::derive(move || matches!(pathname.get().as_str(), "/login" | "/register" | "/logout"));

    let session_signal = use_session().signal();
    let data_authed = Signal::derive(move || session_signal.get().is_some());

    let topbar_left: ChildrenFn = Arc::new(|| view! { <ShellBrand/> }.into_any());
    let topbar_right = topbar_auth_actions();
    let sidebar: ChildrenFn = Arc::new(|| view! { <AppNav/> }.into_any());
    let footer: ChildrenFn = Arc::new(|| {
        view! {
            <AuthSwitch
                authed=empty_slot()
                anon=Arc::new(|| view! { <PublicFooter/> }.into_any())
            />
        }
        .into_any()
    });

    view! {
        <ShellFrame
            data_authed=data_authed
            data_bare=data_bare
            topbar_left=topbar_left
            sidebar=sidebar
            topbar_right=topbar_right
            footer=footer
        >
            {children()}
        </ShellFrame>
    }
}

#[component]
fn ShellBrand() -> impl IntoView {
    let name = cfg().app.name.clone();
    let slogan = cfg().brand.slogan.clone();
    let logo = cfg().brand.logo.clone();
    let logo_alt = name.clone();
    view! {
        <A href={RouteName::Welcome.path().to_string()} exact=true>
            <span class="shell-brand">
                {logo.map(|src| view! { <img class="shell-brand-logo" src=src alt=logo_alt/> })}
                <span class="shell-brand-stack">
                    <span class="shell-brand-kicker">{slogan}</span>
                    <span class="shell-brand-name">{name}</span>
                </span>
            </span>
        </A>
    }
}
