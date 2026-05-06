use leptos::prelude::*;
use leptos_router::components::A;
use stylance::import_crate_style;

use crate::structs::vendored::leptos::RouteName;
use crate::views::components::vendored::dark_mode_toggle::DarkModeToggle;
use crate::views::components::vendored::topbar_auth::TopbarAuth;

import_crate_style!(style, "src/views/components/vendored/public_shell.module.scss");

#[component]
pub fn PublicShell(
    #[prop(into)] brand: String,
    #[prop(into, default = String::new())] kicker: String,
    #[prop(into, default = String::new())] logo_src: String,
    children: Children,
) -> impl IntoView {
    let brand_for_alt = brand.clone();
    let header_view = match logo_src.is_empty() {
        true => {
            let kicker_view = match kicker.is_empty() {
                true => ().into_any(),
                false => view! { <span class=style::brand_kicker>{kicker}</span> }.into_any(),
            };
            view! {
                <span class=style::brand>
                    {kicker_view}
                    <span class=style::brand_name>{brand}</span>
                </span>
            }.into_any()
        }
        false => view! {
            <img class=style::topbar_logo src=logo_src alt=brand_for_alt/>
        }.into_any(),
    };
    view! {
        <div class=style::shell>
            <header class=style::topbar>
                <A href={RouteName::Welcome.path().to_string()} exact=true>
                    {header_view}
                </A>
                <div class=style::topbar_actions>
                    <DarkModeToggle/>
                    <TopbarAuth/>
                </div>
            </header>
            <main class=style::scroll>
                <div class=style::content>
                    {children()}
                </div>
            </main>
        </div>
    }
}
