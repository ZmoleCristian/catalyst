use leptos::prelude::*;

use crate::cfg;
use crate::meltdown::{MeltDown, MeltType};
use crate::structs::vendored::leptos::Theme;

fn theme_cookie() -> &'static str {
    cfg().ui.theme_cookie_name.as_str()
}

pub fn provide_theme_store() -> RwSignal<Theme> {
    let initial = boot_theme();
    let signal = RwSignal::new(initial);
    provide_context(signal);

    #[cfg(target_arch = "wasm32")]
    Effect::new(move |_| {
        let value = signal.get();
        apply_theme_to_dom(value);
        write_theme_cookie(value);
    });

    signal
}

pub fn use_theme() -> RwSignal<Theme> {
    match use_context::<RwSignal<Theme>>() {
        Some(signal) => signal,
        None => {
            let signal = RwSignal::new(Theme::default());
            provide_context(signal);
            signal
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn boot_theme() -> Theme {
    let Ok(t) = ssr_resolve_theme() else {
        return Theme::default();
    };
    t
}

#[cfg(target_arch = "wasm32")]
fn boot_theme() -> Theme {
    match read_theme_from_document_cookie() {
        Some(theme) => theme,
        None => detect_system_preference(),
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn ssr_resolve_theme() -> Result<Theme, MeltDown> {
    let parts = use_context::<axum::http::request::Parts>().ok_or_else(|| MeltDown::new(MeltType::NotFound, "no http parts in context"))?;
    let raw_value = parts
        .headers
        .get(axum::http::header::COOKIE)
        .ok_or_else(|| MeltDown::new(MeltType::NotFound, "no cookie header"))?;
    let raw = raw_value
        .to_str()
        .map_err(|e| MeltDown::new(MeltType::ValidationFailed, format!("cookie header not utf-8: {}", e)))?;
    let value = cookie_value_from_header(raw, theme_cookie()).ok_or_else(|| MeltDown::new(MeltType::NotFound, "theme cookie missing"))?;
    Theme::from_cookie(&value)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn ssr_theme_attr() -> &'static str {
    let Ok(t) = ssr_resolve_theme() else {
        return Theme::default().as_str();
    };
    t.as_str()
}

#[cfg(target_arch = "wasm32")]
pub fn ssr_theme_attr() -> &'static str {
    Theme::default().as_str()
}

#[cfg(not(target_arch = "wasm32"))]
fn cookie_value_from_header(header: &str, name: &str) -> Option<String> {
    for entry in header.split(';') {
        let trimmed = entry.trim();
        let (cookie_name, cookie_value) = match trimmed.split_once('=') {
            Some(pair) => pair,
            None => continue,
        };
        if cookie_name == name {
            let v = cookie_value.trim();
            if v.is_empty() {
                return None;
            }
            return Some(v.to_string());
        }
    }
    None
}

#[cfg(target_arch = "wasm32")]
fn read_theme_from_document_cookie() -> Option<Theme> {
    use wasm_bindgen::JsCast;
    let window = web_sys::window()?;
    let document = window.document()?;
    let Ok(html_doc) = document.dyn_into::<web_sys::HtmlDocument>() else {
        return None;
    };
    let Ok(raw) = html_doc.cookie() else {
        return None;
    };
    for entry in raw.split(';') {
        let trimmed = entry.trim();
        let (name, value) = match trimmed.split_once('=') {
            Some(pair) => pair,
            None => continue,
        };
        if name == theme_cookie() {
            let v = value.trim();
            if v.is_empty() {
                return None;
            }
            let Ok(theme) = Theme::from_cookie(v) else {
                return None;
            };
            return Some(theme);
        }
    }
    None
}

#[cfg(target_arch = "wasm32")]
fn detect_system_preference() -> Theme {
    let window = match web_sys::window() {
        Some(w) => w,
        None => return Theme::default(),
    };
    let Ok(query_opt) = window.match_media("(prefers-color-scheme: dark)") else {
        return Theme::default();
    };
    let Some(query) = query_opt else {
        return Theme::default();
    };
    if query.matches() {
        Theme::Dark
    } else {
        Theme::Light
    }
}

#[cfg(target_arch = "wasm32")]
fn apply_theme_to_dom(theme: Theme) {
    let window = match web_sys::window() {
        Some(w) => w,
        None => return,
    };
    let document = match window.document() {
        Some(d) => d,
        None => return,
    };
    let element = match document.document_element() {
        Some(e) => e,
        None => return,
    };
    let Ok(()) = element.set_attribute("data-theme", theme.as_str()) else {
        return;
    };
}

#[cfg(target_arch = "wasm32")]
fn write_theme_cookie(theme: Theme) {
    use wasm_bindgen::JsCast;
    let window = match web_sys::window() {
        Some(w) => w,
        None => return,
    };
    let document = match window.document() {
        Some(d) => d,
        None => return,
    };
    let Ok(html_doc) = document.dyn_into::<web_sys::HtmlDocument>() else {
        return;
    };
    let value = format!("{}={}; SameSite=Lax; Path=/; Max-Age=31536000", theme_cookie(), theme.as_str());
    let Ok(()) = html_doc.set_cookie(&value) else {
        return;
    };
}
