use std::sync::Arc;

use leptos::prelude::*;
use leptos_router::components::A;
use stylance::import_crate_style;

use crate::structs::vendored::leptos::RouteName;
use crate::views::components::vendored::dark_mode_toggle::DarkModeToggle;
use crate::views::components::vendored::user_menu::UserMenu;
use crate::views::signals::vendored::session::use_session;

import_crate_style!(style, "src/views/components/vendored/topbar_auth.module.scss");

pub fn topbar_auth_actions() -> ChildrenFn {
    Arc::new(|| view! { <TopbarAuth/> }.into_any())
}

#[component]
pub fn TopbarAuth() -> impl IntoView {
    let session_signal = use_session().signal();
    view! {
        <nav class=style::actions>
            {move || match session_signal.get().is_some() {
                true => view! {
                    <UserMenu/>
                }.into_any(),
                false => view! {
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
