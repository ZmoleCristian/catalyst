use leptos::prelude::*;

#[component]
pub fn CardImage(
    #[prop(into)] src: String,
    #[prop(into, default = String::new())] alt: String,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    view! {
        <figure class=format!("card-image-wrap {class}")>
            <img class="card-image" src=src alt=alt/>
        </figure>
    }
}
