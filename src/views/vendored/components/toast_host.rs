use leptos::prelude::*;

use crate::views::vendored::signals::toast::{use_toast, ToastKind};

#[component]
pub fn ToastHost(
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let toasts = use_toast();
    let list = toasts.list();

    view! {
        <div class=format!("toast-host {class}")>
            <For
                each=move || list.get()
                key=|t| t.id
                let:toast
            >
                <div class=move || match toast.kind {
                    ToastKind::Success => "toast-host-toast toast-host-success".to_string(),
                    ToastKind::Error => "toast-host-toast toast-host-error".to_string(),
                    ToastKind::Info => "toast-host-toast toast-host-info".to_string(),
                    ToastKind::Warning => "toast-host-toast toast-host-warning".to_string(),
                }>
                    <span>{toast.message.clone()}</span>
                    <button on:click=move |_ev| toasts.dismiss(toast.id)>"×"</button>
                </div>
            </For>
        </div>
    }
}
