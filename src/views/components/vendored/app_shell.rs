use leptos::prelude::*;
use stylance::import_crate_style;

use crate::structs::vendored::leptos::{ButtonKind, RouteName};
use crate::views::components::vendored::button::LinkButton;
use crate::views::components::vendored::dark_mode_toggle::DarkModeToggle;
use crate::views::components::generated::nav::AppNav;
use crate::views::signals::vendored::session::use_session;

import_crate_style!(style, "src/views/components/vendored/app_shell.module.scss");

#[component]
pub fn AppShell(title: String, children: Children) -> impl IntoView {
    let session = use_session();
    let authed = session.authed_signal();
    let session_signal = session.signal();
    let has_user = move || authed.get();
    let user_id = move || match session_signal.get() {
        Some(ctx) => ctx.user_id.to_string(),
        None => "—".to_string(),
    };
    let app_name = crate::cfg().app.name.clone();
    view! {
        <div class=style::shell>
            <aside class=style::sidebar>
                <div class=style::brand>
                    <span class=style::brand_kicker>{app_name}</span>
                    <h1 class=style::brand_title>"App"</h1>
                </div>
                <AppNav/>
            </aside>
            <div class=style::main>
                <header class=style::topbar>
                    <h2 class=style::topbar_title>{title}</h2>
                    <div class=style::topbar_actions>
                        <Show when=has_user fallback=|| ()>
                            <span class=style::user_chip>"user #" {user_id.clone()}</span>
                        </Show>
                        <DarkModeToggle/>
                        <LinkButton href=RouteName::Logout.path().to_string() kind=ButtonKind::Ghost compact=true>
                            "Sign out"
                        </LinkButton>
                    </div>
                </header>
                <div class=style::content>
                    {children()}
                </div>
            </div>
        </div>
    }
}
