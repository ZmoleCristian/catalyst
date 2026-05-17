use std::sync::Arc;

use leptos::callback::Callback;
use leptos::ev::MouseEvent;
use leptos::prelude::*;
use leptos_router::components::A;
use stylance::import_crate_style;

use crate::structs::custom::icons::IconKind;
use crate::structs::vendored::leptos::{IconSize, RouteName, Theme};
use crate::views::vendored::components::dark_mode_toggle::DarkModeToggle;
use crate::views::vendored::components::icon::Icon;
use crate::views::vendored::components::user_menu::{UserMenuButton, UserMenuDivider, UserMenuHeader, UserMenuLink, UserMenuPanel, UserMenuRoot, UserMenuTrigger};
use crate::views::vendored::signals::session::use_session;
use crate::views::vendored::signals::theme::use_theme;

import_crate_style!(style, "src/views/vendored/components/topbar_auth.module.scss");

pub fn topbar_auth_actions() -> ChildrenFn {
    Arc::new(|| view! { <TopbarAuth/> }.into_any())
}

#[component]
pub fn TopbarAuth() -> impl IntoView {
    let session_signal = use_session().signal();
    view! {
        <nav class=style::actions>
            {move || match session_signal.get() {
                Some(ctx) => {
                    let label = user_label_for(&ctx);
                    view! {
                        <UserMenuRoot>
                            <UserMenuTrigger>
                                <Icon kind=IconKind::User size=IconSize::Sm/>
                            </UserMenuTrigger>
                            <UserMenuPanel>
                                <UserMenuHeader>{label}</UserMenuHeader>
                                <UserMenuLink href=RouteName::Profile.path().to_string()>
                                    <Icon kind=IconKind::User size=IconSize::Sm/>
                                    <span>"Profile"</span>
                                </UserMenuLink>
                                <ThemeToggleRow/>
                                <UserMenuDivider/>
                                <UserMenuLink href=RouteName::Logout.path().to_string()>
                                    <Icon kind=IconKind::Logout size=IconSize::Sm/>
                                    <span>"Sign out"</span>
                                </UserMenuLink>
                            </UserMenuPanel>
                        </UserMenuRoot>
                    }.into_any()
                },
                None => view! {
                    <A href={RouteName::Login.path().to_string()}>
                        <span class={format!("{} {}", style::btn, style::btn_ghost)}>"Sign in"</span>
                    </A>
                    <A href={RouteName::Register.path().to_string()}>
                        <span class={format!("{} {}", style::btn, style::btn_primary)}>"Get started"</span>
                    </A>
                    <DarkModeToggle/>
                }.into_any(),
            }}
        </nav>
    }
}

#[component]
fn ThemeToggleRow() -> impl IntoView {
    let theme = use_theme();
    let on_click: Callback<MouseEvent> = Callback::new(move |ev: MouseEvent| {
        ev.prevent_default();
        theme.set(theme.get().toggled());
    });
    view! {
        <UserMenuButton on_click=on_click>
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
        </UserMenuButton>
    }
}

fn user_label_for(ctx: &crate::structs::vendored::auth::SessionContext) -> String {
    match ctx.extras.get("display_name").and_then(|v| v.as_str()) {
        Some(name) => name.to_string(),
        None => format!("user #{}", ctx.user_id),
    }
}
