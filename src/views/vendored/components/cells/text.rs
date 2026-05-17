use leptos::prelude::*;

#[component]
pub fn TextCell(
    #[prop(into)] text: String,
    #[prop(into, default = String::new())] href: String,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let body = text.clone();
    match href.is_empty() {
        true => view! { <span class=format!("text {class}")>{body}</span> }.into_any(),
        false => view! { <a class=format!("text {class}") href=href>{body}</a> }.into_any(),
    }
}
