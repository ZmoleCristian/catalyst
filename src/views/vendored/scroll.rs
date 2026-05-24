#[cfg(target_arch = "wasm32")]
pub fn scroll_to_id(id: &str) {
    let window = match web_sys::window() {
        Some(w) => w,
        None => return,
    };
    let document = match window.document() {
        Some(d) => d,
        None => return,
    };
    let element = match document.get_element_by_id(id) {
        Some(e) => e,
        None => return,
    };
    element.scroll_into_view_with_bool(true);
}

#[cfg(not(target_arch = "wasm32"))]
pub fn scroll_to_id(_id: &str) {}

#[cfg(target_arch = "wasm32")]
pub fn on_anchor_click(href: &str, ev: leptos::ev::MouseEvent) {
    let (path_part, hash_part) = match href.split_once('#') {
        Some(parts) => parts,
        None => return,
    };
    if hash_part.is_empty() {
        return;
    }
    let window = match web_sys::window() {
        Some(w) => w,
        None => return,
    };
    let current_path = match window.location().pathname() {
        Ok(p) => p,
        Err(err) => {
            drop(err);
            return;
        }
    };
    let on_target = path_part.is_empty()
        || path_part == current_path
        || (path_part == "/" && current_path.is_empty());
    if !on_target {
        return;
    }
    ev.prevent_default();
    scroll_to_id(hash_part);
    let history = match window.history() {
        Ok(h) => h,
        Err(err) => {
            drop(err);
            return;
        }
    };
    let url = format!("{path_part}#{hash_part}");
    let _ignored: ::std::result::Result<(), wasm_bindgen::JsValue> =
        history.replace_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some(&url));
}

#[cfg(not(target_arch = "wasm32"))]
pub fn on_anchor_click(_href: &str, _ev: leptos::ev::MouseEvent) {}
