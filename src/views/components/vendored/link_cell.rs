use leptos::prelude::*;
use leptos_router::components::A;
use stylance::import_crate_style;

pub use crate::structs::vendored::leptos::RouteName;

import_crate_style!(style, "src/views/components/vendored/link_cell.module.scss");

#[component]
pub fn LinkCell(to: RouteName, text: String) -> impl IntoView {
    let href = to.path().to_string();
    view! {
        <A href=href>
            <span class=style::link>{text}</span>
        </A>
    }
}

