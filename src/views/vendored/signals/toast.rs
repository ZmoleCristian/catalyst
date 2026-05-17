use leptos::prelude::*;

pub use crate::structs::vendored::leptos::{Toast, ToastKind, ToastStore};

pub fn provide_toast_store() -> ToastStore {
    let store = ToastStore::new();
    provide_context(store);
    store
}

pub fn use_toast() -> ToastStore {
    match use_context::<ToastStore>() {
        Some(store) => store,
        None => {
            let store = ToastStore::new();
            provide_context(store);
            store
        }
    }
}

pub fn success(msg: impl Into<String>) {
    use_toast().success(msg);
}

pub fn error(msg: impl Into<String>) {
    use_toast().error(msg);
}

pub fn info(msg: impl Into<String>) {
    use_toast().info(msg);
}

pub fn warning(msg: impl Into<String>) {
    use_toast().warning(msg);
}

