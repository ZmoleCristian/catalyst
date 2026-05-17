use leptos::prelude::*;

#[component]
pub fn EmptyState(
    title: String,
    message: String,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    view! {
        <div class=format!("empty-state {class}") role="status">
            <h2 class="empty-state-title">{title}</h2>
            <p class="empty-state-message">{message}</p>
        </div>
    }
}
