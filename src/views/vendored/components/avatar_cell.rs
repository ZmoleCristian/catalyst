use leptos::prelude::*;
use stylance::import_crate_style;

pub use crate::structs::vendored::leptos::AvatarSize;

import_crate_style!(style, "src/views/vendored/components/avatar_cell.module.scss");

pub fn initials_for(name: &str) -> String {
    let mut out = String::with_capacity(2);
    for word in name.split_whitespace().take(2) {
        match word.chars().next() {
            Some(c) => {
                for u in c.to_uppercase() {
                    out.push(u);
                }
            }
            None => {}
        }
    }
    if out.is_empty() {
        out.push('?');
    }
    out
}

#[component]
pub fn AvatarCell(
    name: String,
    #[prop(into, default = String::new())] url: String,
    #[prop(default = AvatarSize::Md)] size: AvatarSize,
) -> impl IntoView {
    let initials = initials_for(&name);
    let alt = name.clone();
    let size_attr = size.as_str();
    let body = if url.is_empty() {
        view! { <span class=style::initials>{initials}</span> }.into_any()
    } else {
        view! { <img class=style::img src=url alt=alt/> }.into_any()
    };
    view! {
        <span class=style::avatar data-size=size_attr>
            {body}
        </span>
    }
}

