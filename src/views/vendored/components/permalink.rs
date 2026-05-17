use leptos::prelude::*;

#[cfg(target_arch = "wasm32")]
use crate::views::vendored::signals::toast;

#[component]
pub fn Permalink(
    #[prop(into)] to: String,
    #[prop(into, default = "Copy link".to_string())] label: String,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    #[cfg(target_arch = "wasm32")]
    let on_click = {
        let to = to.clone();
        move |_ev: leptos::ev::MouseEvent| copy_to_clipboard_wasm(to.clone())
    };
    #[cfg(not(target_arch = "wasm32"))]
    let on_click = |_ev: leptos::ev::MouseEvent| {};
    view! {
        <a class=format!("permalink {class}") href=to on:click=on_click>
            <span class="permalink-label">{label}</span>
        </a>
    }
}

#[cfg(target_arch = "wasm32")]
fn copy_to_clipboard_wasm(text: String) {
    use wasm_bindgen_futures::spawn_local;
    let Some(window) = web_sys::window() else {
        return;
    };
    let nav = window.navigator();
    let clipboard = nav.clipboard();
    let promise = clipboard.write_text(&text);
    spawn_local(async move {
        match wasm_bindgen_futures::JsFuture::from(promise).await.is_ok() {
            true => toast::success("Link copied"),
            false => toast::error("Copy failed"),
        }
    });
}
