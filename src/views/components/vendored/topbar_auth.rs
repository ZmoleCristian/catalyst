use leptos::prelude::*;
use leptos_router::components::A;
use stylance::import_crate_style;

use crate::structs::vendored::leptos::{ButtonKind, RouteName};
use crate::views::components::vendored::button::LinkButton;
use crate::views::signals::vendored::session::use_session;

import_crate_style!(style, "src/views/components/vendored/topbar_auth.module.scss");

#[component]
pub fn TopbarAuth() -> impl IntoView {
    let session_signal = use_session().signal();
    view! {
        <nav class=style::actions>
            {move || match session_signal.get() {
                Some(ctx) => view! {
                    <span class=style::user_chip>"user #" {ctx.user_id.to_string()}</span>
                    <LinkButton href=RouteName::Logout.path().to_string() kind=ButtonKind::Ghost compact=true>
                        "Sign out"
                    </LinkButton>
                }.into_any(),
                None => view! {
                    <A href={RouteName::Login.path().to_string()}>
                        <span class={format!("{} {}", style::btn, style::btn_ghost)}>"Sign in"</span>
                    </A>
                    <A href={RouteName::Register.path().to_string()}>
                        <span class={format!("{} {}", style::btn, style::btn_primary)}>"Get started"</span>
                    </A>
                }.into_any(),
            }}
        </nav>
    }
}
