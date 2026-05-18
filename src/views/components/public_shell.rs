use leptos::prelude::*;
use leptos_router::components::A;

use crate::structs::vendored::leptos::RouteName;

#[component]
pub fn PublicShell(
    #[prop(into)] brand: String,
    #[prop(into, default = String::new())] kicker: String,
    #[prop(into, default = String::new())] logo_src: String,
    #[prop(optional, into)] class: String,
    topbar_actions: ChildrenFn,
    children: Children,
) -> impl IntoView {
    let brand_for_alt = brand.clone();
    let header_view = match logo_src.is_empty() {
        true => {
            let kicker_view = match kicker.is_empty() {
                true => ().into_any(),
                false => view! { <span class="public-shell-brand-kicker">{kicker}</span> }.into_any(),
            };
            view! {
                <span class="public-shell-brand">
                    {kicker_view}
                    <span class="public-shell-brand-name">{brand}</span>
                </span>
            }
            .into_any()
        }
        false => view! {
            <img class="public-shell-topbar-logo" src=logo_src alt=brand_for_alt/>
        }
        .into_any(),
    };
    view! {
        <div class=format!("public-shell {class}")>
            <header class="public-shell-topbar">
                <A href={RouteName::Welcome.path().to_string()} exact=true>
                    {header_view}
                </A>
                <div class="public-shell-topbar-actions">
                    {topbar_actions()}
                </div>
            </header>
            <main class="public-shell-scroll">
                <div class="public-shell-content">
                    {children()}
                </div>
            </main>
        </div>
    }
}
