use leptos::children::ChildrenFn;
use leptos::prelude::*;

use crate::cfg;
use crate::views::vendored::components::empty_slot;

#[component]
pub fn CardImage(
    #[prop(into, default = String::new())] src: String,
    #[prop(into, default = String::new())] alt: String,
    #[prop(optional, into)] class: String,
    #[prop(into, default = empty_slot())] placeholder: ChildrenFn,
    #[prop(into, default = empty_slot())] overlay: ChildrenFn,
) -> impl IntoView {
    let src = cfg().with_base(&src);
    let img_view = match src.is_empty() {
        true => ().into_any(),
        false => view! { <img class="card-image" src=src alt=alt/> }.into_any(),
    };
    view! {
        <figure class=format!("card-image-wrap {class}")>
            {img_view}
            {placeholder()}
            {overlay()}
        </figure>
    }
}
