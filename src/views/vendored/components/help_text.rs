use leptos::prelude::*;

#[component]
pub fn HelpText(
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    view! {
        <span class=format!("help-text {class}")>{children()}</span>
    }
}
