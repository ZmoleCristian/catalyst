use leptos::prelude::*;
use stylance::import_crate_style;

use crate::views::signals::toast;

import_crate_style!(style, "src/views/components/vendored/permalink.module.scss");

#[component]
pub fn Permalink(#[prop(into)] to: String, #[prop(optional, into)] label: Option<String>) -> impl IntoView {
    let label_text = match label {
        Some(s) => s,
        None => "Copy link".to_string(), // allow: default label
    };
    let to_for_anchor = to.clone();
    let to_for_click = StoredValue::new(to);
    let on_click = move |_ev: leptos::ev::MouseEvent| {
        #[cfg(target_arch = "wasm32")]
        copy_to_clipboard_wasm(to_for_click.get_value());
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = to_for_click; // allow: SSR has no clipboard, anchor href falls through
        }
    };
    view! {
        <a class=style::permalink href=to_for_anchor on:click=on_click>
            <span class=style::label>{label_text}</span>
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
        match wasm_bindgen_futures::JsFuture::from(promise).await {
            Ok(_v) => toast::success("Link copied"), // allow: success path, value unused
            Err(_e) => toast::error("Copy failed"), // allow: clipboard rejected (permission/secure-context)
        }
    });
}
