use leptos::prelude::*;
use leptos_router::components::A;

pub use crate::structs::vendored::leptos::RouteName;

#[component]
pub fn LinkCell(
    to: RouteName,
    text: String,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let href = to.path().to_string();
    view! {
        <A href=href>
            <span class=format!("link-cell {class}")>{text}</span>
        </A>
    }
}
