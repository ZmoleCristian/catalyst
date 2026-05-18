use leptos::prelude::*;

use crate::structs::vendored::{auth::SessionContext, leptos::SessionStore};
#[cfg(not(target_arch = "wasm32"))]
use crate::Ctx;

pub fn provide_session_store() -> SessionStore {
    let store = match boot_session() {
        Some(session) => SessionStore::with_session(session),
        None => SessionStore::new(),
    };
    provide_context(store);
    store
}

#[cfg(not(target_arch = "wasm32"))]
fn boot_session() -> Option<SessionContext> {
    let ctx = use_context::<Ctx>()?;
    let Ok(s) = ctx.require_session_pending_ok() else {
        return None;
    };
    Some(s.clone())
}

#[cfg(target_arch = "wasm32")]
fn boot_session() -> Option<SessionContext> {
    let window = match web_sys::window() {
        Some(w) => w,
        None => return None,
    };
    let Ok(val) = js_sys::Reflect::get(&window, &wasm_bindgen::JsValue::from_str("__cata_session")) else {
        return None;
    };
    if val.is_null() || val.is_undefined() {
        return None;
    }
    let Ok(json_jsval) = js_sys::JSON::stringify(&val) else {
        return None;
    };
    let json_str = match json_jsval.as_string() {
        Some(s) => s,
        None => return None,
    };
    let Ok(opt) = serde_json::from_str::<Option<SessionContext>>(&json_str) else {
        return None;
    };
    opt
}

pub fn use_session() -> SessionStore {
    match use_context::<SessionStore>() {
        Some(store) => store,
        None => {
            let store = SessionStore::new();
            provide_context(store);
            store
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn ssr_session_payload() -> String {
    let session: Option<SessionContext> = boot_session();
    let Ok(json) = serde_json::to_string(&session) else {
        return "window.__cata_session = null;".to_string();
    };
    format!("window.__cata_session = {};", json)
}

#[cfg(target_arch = "wasm32")]
pub fn ssr_session_payload() -> String {
    String::new()
}
