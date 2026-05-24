use leptos::prelude::*;

#[component]
pub fn Card(
    #[prop(into, default = String::new())] class: String,
    #[prop(into, default = String::new())] href: String,
    children: Children,
) -> impl IntoView {
    match href.is_empty() {
        true => view! { <section class=format!("card {class}")>{children()}</section> }.into_any(),
        false => view! { <a class=format!("card {class}") href=href>{children()}</a> }.into_any(),
    }
}
