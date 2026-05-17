use leptos::prelude::*;

#[component]
pub fn PageTitle(
    #[prop(into)] text: String,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    view! { <h2 class=format!("page-title {class}")>{text}</h2> }
}
