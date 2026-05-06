use leptos::prelude::*;
use leptos_router::components::A;
use stylance::import_crate_style;

use crate::structs::vendored::leptos::RouteName;
use crate::views::components::vendored::topbar_auth::TopbarAuth;

import_crate_style!(style, "src/views/components/vendored/public_shell.module.scss");

#[component]
pub fn PublicShell(
    #[prop(into)] brand: String,
    #[prop(into, default = String::new())] kicker: String,
    children: Children,
) -> impl IntoView {
    let kicker_view = match kicker.is_empty() {
        true => ().into_any(),
        false => view! { <span class=style::brand_kicker>{kicker}</span> }.into_any(),
    };
    view! {
        <div class=style::shell>
            <header class=style::topbar>
                <A href={RouteName::Welcome.path().to_string()} exact=true>
                    <span class=style::brand>
                        {kicker_view}
                        <span class=style::brand_name>{brand}</span>
                    </span>
                </A>
                <TopbarAuth/>
            </header>
            <main class=style::content>
                {children()}
            </main>
        </div>
    }
}
