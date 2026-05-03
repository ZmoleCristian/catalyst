use leptos::prelude::*;

use crate::structs::vendored::leptos::RouteName;
use crate::views::components::vendored::{PageLayout, PageShell};

#[component]
pub fn NotFoundPage() -> impl IntoView {
    view! {
        <PageShell layout=PageLayout::Cards>
            <h1>"404 — not found"</h1>
            <p><a href={RouteName::Welcome.path().to_string()}>"Back home"</a></p>
        </PageShell>
    }
}
