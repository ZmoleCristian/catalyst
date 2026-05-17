use leptos::prelude::*;
use leptos_router::components::A;

use crate::structs::vendored::leptos::{DocsNavEntry, RouteName};
use crate::views::components::topbar_auth::TopbarAuth;

#[component]
pub fn DocsShell(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let entries = vec![
        DocsNavEntry::new(RouteName::Welcome, "Home").exact(),
        DocsNavEntry::new(RouteName::Ui, "UI kit"),
    ];
    let app_name = crate::cfg().app.name.clone();
    view! {
        <div class=format!("docs-shell {class}")>
            <header class="docs-shell-topbar">
                <A href={RouteName::Welcome.path().to_string()} exact=true>
                    <span class="docs-shell-brand">
                        <span class="docs-shell-brand-kicker">"the rust framework"</span>
                        <span class="docs-shell-brand-name">{app_name}</span>
                    </span>
                </A>
                <TopbarAuth/>
            </header>
            <aside class="docs-shell-sidebar">
                <DocsNavSection label="Project" entries=entries/>
            </aside>
            <main class="docs-shell-content">
                {children()}
            </main>
        </div>
    }
}

#[component]
fn DocsNavSection(
    label: &'static str,
    entries: Vec<DocsNavEntry>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    view! {
        <div class=format!("docs-shell-nav-section {class}")>
            <h3 class="docs-shell-nav-section-label">{label}</h3>
            <ul class="docs-shell-nav-list">
                {entries.into_iter().map(|entry| {
                    let DocsNavEntry { route, label, exact } = entry;
                    let href = route.path().to_string();
                    view! {
                        <li class="docs-shell-nav-item">
                            <A href=href exact=exact>
                                <span class="docs-shell-nav-link">{label}</span>
                            </A>
                        </li>
                    }
                }).collect_view()}
            </ul>
        </div>
    }
}
