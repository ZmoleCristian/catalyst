use std::sync::Arc;

use leptos::prelude::*;
use stylance::import_crate_style;

import_crate_style!(style, "src/views/vendored/components/app_shell.module.scss");

fn empty_slot() -> ChildrenFn {
    Arc::new(|| ().into_any())
}

#[component]
pub fn AppShell(
    #[prop(default = empty_slot())] sidebar: ChildrenFn,
    #[prop(default = empty_slot())] topbar_left: ChildrenFn,
    #[prop(default = empty_slot())] topbar_right: ChildrenFn,
    children: Children,
) -> impl IntoView {
    view! {
        <div class=style::shell>
            <header class=style::topbar>
                <div class=style::topbar_left>{topbar_left()}</div>
                <div class=style::topbar_right>{topbar_right()}</div>
            </header>
            <aside class=style::sidebar>{sidebar()}</aside>
            <main class=style::content>{children()}</main>
        </div>
    }
}
