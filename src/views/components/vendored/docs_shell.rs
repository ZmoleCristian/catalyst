use leptos::prelude::*;
use leptos_router::components::A;
use stylance::import_crate_style;

use crate::structs::vendored::leptos::{DocsNavEntry, RouteName};
use crate::views::components::vendored::topbar_auth::TopbarAuth;

import_crate_style!(style, "src/views/components/vendored/docs_shell.module.scss");

#[component]
pub fn DocsShell(children: Children) -> impl IntoView {
    let entries = vec![
        DocsNavEntry::new(RouteName::Welcome, "Home").exact(),
        DocsNavEntry::new(RouteName::Ui, "UI kit"),
    ];
    let app_name = crate::cfg().app.name.clone();
    view! {
        <div class=style::shell>
            <header class=style::topbar>
                <A href={RouteName::Welcome.path().to_string()} exact=true>
                    <span class=style::brand>
                        <span class=style::brand_kicker>"the rust framework"</span>
                        <span class=style::brand_name>{app_name}</span>
                    </span>
                </A>
                <TopbarAuth/>
            </header>
            <aside class=style::sidebar>
                <DocsNavSection label="Project" entries=entries/>
            </aside>
            <main class=style::content>
                {children()}
            </main>
        </div>
    }
}

#[component]
fn DocsNavSection(label: &'static str, entries: Vec<DocsNavEntry>) -> impl IntoView {
    view! {
        <div class=style::nav_section>
            <h3 class=style::nav_section_label>{label}</h3>
            <ul class=style::nav_list>
                {entries.into_iter().map(|entry| {
                    let DocsNavEntry { route, label, exact } = entry;
                    let href = route.path().to_string();
                    view! {
                        <li class=style::nav_item>
                            <A href=href exact=exact>
                                <span class=style::nav_link>{label}</span>
                            </A>
                        </li>
                    }
                }).collect_view()}
            </ul>
        </div>
    }
}
