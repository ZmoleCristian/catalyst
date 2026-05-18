#![allow(non_snake_case)]

use leptos::prelude::*;

use crate::{
    structs::{
        icons::IconKind,
        vendored::leptos::{IconSize, RouteName},
    },
    views::vendored::components::{Icon, PageLayout, PageShell},
};

#[component]
pub fn NotFoundPage() -> impl IntoView {
    view! {
        <PageShell layout=PageLayout::Cards>
            <h1>"404 — not found"</h1>
            <p>
                <a href={RouteName::Welcome.path().to_string()}>
                    <Icon kind=IconKind::Home size=IconSize::Sm/>
                    " Back home"
                </a>
            </p>
        </PageShell>
    }
}
