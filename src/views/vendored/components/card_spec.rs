use leptos::prelude::*;

#[component]
pub fn CardSpec(
    #[prop(into)] text: String,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    view! {
        <li class=format!("card-spec {class}")>
            {children()}
            <span class="card-spec-text">{text}</span>
        </li>
    }
}
