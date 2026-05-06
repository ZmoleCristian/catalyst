use leptos::prelude::*;
use stylance::import_crate_style;

use crate::views::components::custom::AppNav;
use crate::views::components::vendored::dark_mode_toggle::DarkModeToggle;
use crate::views::components::vendored::topbar_auth::TopbarAuth;

import_crate_style!(style, "src/views/components/vendored/app_shell.module.scss");

#[component]
pub fn AppShell(
    title: String,
    #[prop(into, default = String::new())] logo_src: String,
    children: Children,
) -> impl IntoView {
    let app_name = crate::cfg().app.name.clone();
    let app_name_alt = app_name.clone();
    let logo_view = match logo_src.is_empty() {
        true => ().into_any(),
        false => view! { <img class=style::topbar_logo src=logo_src alt=app_name_alt/> }.into_any(),
    };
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
                    <div class=style::topbar_brand>
                        {logo_view}
                        <h2 class=style::topbar_title>{title}</h2>
                    </div>
                    <div class=style::topbar_actions>
                        <DarkModeToggle/>
                        <TopbarAuth/>
                    </div>
                </header>
                <div class=style::content>
                    {children()}
                </div>
            </div>
        </div>
    }
}
