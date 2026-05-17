use leptos::prelude::*;

#[component]
pub fn Card(
    #[prop(into, default = String::new())] class: String,
    children: Children,
) -> impl IntoView {
    view! {
        <section class=format!("card {class}")>
            {children()}
        </section>
    }
}
