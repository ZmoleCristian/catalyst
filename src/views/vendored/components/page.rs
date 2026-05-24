use leptos::prelude::*;
use leptos_meta::Title;

use crate::structs::vendored::leptos::PageLayout;

#[component]
pub fn Page(#[prop(into)] title: String, layout: PageLayout, children: Children) -> impl IntoView {
    let layout_attr = layout.as_str();
    provide_context(layout);
    view! {
        <Title text=title/>
        <main class="page-shell" data-layout=layout_attr>
            {children()}
        </main>
    }
}
