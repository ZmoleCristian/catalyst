use leptos::prelude::*;

use crate::{cfg, structs::vendored::leptos::Theme};

fn theme_storage_key() -> String {
    let conf = cfg();
    let name = conf.ui.theme_storage_key.clone();
    match conf.base_path().is_empty() {
        true => name,
        false => format!("{}:{}", name, conf.base_path()),
    }
}

pub fn provide_theme_store() -> RwSignal<Theme> {
    let initial = boot_theme();
    let signal = RwSignal::new(initial);
    provide_context(signal);

    #[cfg(target_arch = "wasm32")]
    Effect::new(move |prev: Option<()>| {
        let value = signal.get();
        apply_theme_to_dom(value);
        if prev.is_some() {
            write_theme_storage(value);
        }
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
    Theme::default()
}

#[cfg(target_arch = "wasm32")]
fn boot_theme() -> Theme {
    match read_theme_from_storage() {
        Some(theme) => theme,
        None => detect_system_preference(),
    }
}

pub fn ssr_theme_attr() -> &'static str {
    Theme::default().as_str()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn theme_boot_script() -> String {
    let Ok(key) = serde_json::to_string(&theme_storage_key()) else {
        return String::new();
    };
    format!(
        "(function(){{try{{var v=window.localStorage.getItem({});if(v!==\"light\"&&v!==\"dark\"){{v=window.matchMedia(\"(prefers-color-scheme: \
         dark)\").matches?\"dark\":\"light\";}}document.documentElement.setAttribute(\"data-theme\",v);}}catch(e){{}}}})();",
        key
    )
}

#[cfg(target_arch = "wasm32")]
pub fn theme_boot_script() -> String {
    String::new()
}

#[cfg(target_arch = "wasm32")]
fn storage() -> Option<web_sys::Storage> {
    let window = web_sys::window()?;
    let Ok(store) = window.local_storage() else {
        return None;
    };
    store
}

#[cfg(target_arch = "wasm32")]
fn read_theme_from_storage() -> Option<Theme> {
    let store = storage()?;
    let Ok(Some(raw)) = store.get_item(&theme_storage_key()) else {
        return None;
    };
    let Ok(theme) = Theme::from_storage(&raw) else {
        return None;
    };
    Some(theme)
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
fn write_theme_storage(theme: Theme) {
    let Some(store) = storage() else {
        return;
    };
    let Ok(()) = store.set_item(&theme_storage_key(), theme.as_str()) else {
        return;
    };
}
