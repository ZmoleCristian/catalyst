use leptos::prelude::*;

use crate::structs::vendored::leptos::PageLayout;

#[component]
pub fn PageShell(
    layout: PageLayout,
    children: Children,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    view! {
        <main class=format!("page-shell {class}") data-layout=layout.as_str()>
            {children()}
        </main>
    }
}
