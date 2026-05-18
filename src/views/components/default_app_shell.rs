#![allow(non_snake_case)]

use std::sync::Arc;

use leptos::prelude::*;

use crate::views::{
    components::{topbar_auth_actions, AppNav, AppShell},
    vendored::components::PageTitle,
};

#[component]
pub fn DefaultAppShell(#[prop(into)] title: String, children: Children) -> impl IntoView {
    let title_for_left = title.clone();
    let sidebar: ChildrenFn = Arc::new(|| view! { <AppNav/> }.into_any());
    let topbar_left: ChildrenFn = Arc::new(move || view! { <PageTitle text=title_for_left.clone()/> }.into_any());
    let topbar_right = topbar_auth_actions();
    view! {
        <AppShell sidebar=sidebar topbar_left=topbar_left topbar_right=topbar_right>
            {children()}
        </AppShell>
    }
}
