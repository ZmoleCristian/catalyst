use leptos::prelude::*;

use crate::views::vendored::signals::url::use_query_dialog;

#[component]
pub fn ConfirmDialog(
    name: &'static str,
    title: String,
    message: String,
    confirm_label: String,
    on_confirm: Callback<()>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let dialog = use_query_dialog(name);
    let visible = dialog.visible;
    let title_stored = StoredValue::new(title);
    let message_stored = StoredValue::new(message);
    let confirm_label_stored = StoredValue::new(confirm_label);

    let on_cancel = move |_ev: leptos::ev::MouseEvent| {
        dialog.close();
    };
    let on_overlay = move |_ev: leptos::ev::MouseEvent| {
        dialog.close();
    };
    let on_confirm_click = move |_ev: leptos::ev::MouseEvent| {
        on_confirm.run(());
        dialog.close();
    };

    view! {
        <Show when=move || visible.get() fallback=|| ()>
            <div class="confirm-dialog-overlay" on:click=on_overlay></div>
            <div class=format!("confirm-dialog {class}") role="dialog" aria-modal="true">
                <h2 class="confirm-dialog-title">{title_stored.get_value()}</h2>
                <p class="confirm-dialog-message">{message_stored.get_value()}</p>
                <div class="confirm-dialog-actions">
                    <button class="confirm-dialog-cancel" on:click=on_cancel>"Cancel"</button>
                    <button class="confirm-dialog-confirm" on:click=on_confirm_click>
                        {confirm_label_stored.get_value()}
                    </button>
                </div>
            </div>
        </Show>
    }
}
