use std::sync::Arc;

use leptos::prelude::*;

use crate::views::components::{topbar_auth_actions, AppNav};
use crate::views::vendored::components::{empty_slot, ShellFrame};

#[component]
pub fn AppShell(#[prop(default = empty_slot())] secondary: ChildrenFn, children: Children) -> impl IntoView {
    let sidebar: ChildrenFn = Arc::new(|| view! { <AppNav/> }.into_any());
    let topbar_right = topbar_auth_actions();
    view! {
        <ShellFrame sidebar=sidebar topbar_right=topbar_right secondary=secondary>
            {children()}
        </ShellFrame>
    }
}
