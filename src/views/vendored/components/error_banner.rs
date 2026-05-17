use leptos::prelude::*;

use crate::meltdown::MeltDown;

#[component]
pub fn ErrorBanner(
    error: MeltDown,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let msg = error.user_message();
    view! {
        <div class=format!("error-banner {class}")>
            <strong>"Error: "</strong>
            <span>{msg}</span>
        </div>
    }
}
