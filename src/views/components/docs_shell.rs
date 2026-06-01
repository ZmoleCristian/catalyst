#![allow(non_snake_case)]

use leptos::prelude::*;
use leptos_router::components::A;

use crate::structs::vendored::leptos::{DocsNavEntry, RouteName};

#[component]
pub fn DocsShell(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let entries = vec![DocsNavEntry::new(RouteName::Welcome, "Home").exact(), DocsNavEntry::new(RouteName::Ui, "UI kit")];
    view! {
        <div class=format!("docs-shell {class}")>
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
fn DocsNavSection(label: &'static str, entries: Vec<DocsNavEntry>, #[prop(optional, into)] class: String) -> impl IntoView {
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
