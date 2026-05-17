use leptos::prelude::*;

#[component]
pub fn EmptyCell(#[prop(optional, into)] class: String) -> impl IntoView {
    view! {
        <span class=format!("empty {class}")>"\u{2014}"</span>
    }
}

