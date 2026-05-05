use leptos::prelude::*;
use leptos_router::components::A;
use stylance::import_crate_style;

use crate::structs::vendored::leptos::RouteName;

import_crate_style!(style, "src/views/components/vendored/public_shell.module.scss");

#[component]
pub fn PublicShell(
    #[prop(into)] brand: String,
    #[prop(optional, into)] kicker: Option<String>,
    children: Children,
) -> impl IntoView {
    view! {
        <div class=style::shell>
            <header class=style::topbar>
                <A href={RouteName::Welcome.path().to_string()} exact=true>
                    <span class=style::brand>
                        {match kicker {
                            Some(k) => view! { <span class=style::brand_kicker>{k}</span> }.into_any(),
                            None => ().into_any(),
                        }}
                        <span class=style::brand_name>{brand}</span>
                    </span>
                </A>
                <nav class=style::topbar_actions>
                    <A href={RouteName::Login.path().to_string()}>
                        <span class={format!("{} {}", style::topbar_btn, style::topbar_btn_ghost)}>"Sign in"</span>
                    </A>
                    <A href={RouteName::Register.path().to_string()}>
                        <span class={format!("{} {}", style::topbar_btn, style::topbar_btn_primary)}>"Get started"</span>
                    </A>
                </nav>
            </header>
            <main class=style::content>
                {children()}
            </main>
        </div>
    }
}
