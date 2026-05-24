use leptos::prelude::*;

#[cfg(target_arch = "wasm32")]
use crate::views::vendored::scroll::on_anchor_click;

#[component]
pub fn NavLink(
    #[prop(into)] label: String,
    #[prop(into)] href: String,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    #[cfg(target_arch = "wasm32")]
    let on_click = {
        let href = href.clone();
        move |ev: leptos::ev::MouseEvent| on_anchor_click(&href, ev)
    };
    #[cfg(not(target_arch = "wasm32"))]
    let on_click = |_ev: leptos::ev::MouseEvent| {};
    view! {
        <a class=format!("nav-link {class}") href=href on:click=on_click>{label}</a>
    }
}
