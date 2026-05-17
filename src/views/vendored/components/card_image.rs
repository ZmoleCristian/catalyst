use leptos::prelude::*;
use stylance::import_crate_style;

import_crate_style!(style, "src/views/vendored/components/card.module.scss");

#[component]
pub fn CardImage(
    #[prop(into)] src: String,
    #[prop(into, default = String::new())] alt: String,
) -> impl IntoView {
    view! {
        <figure class=style::image_wrap>
            <img class=style::image src=src alt=alt/>
        </figure>
    }
}
