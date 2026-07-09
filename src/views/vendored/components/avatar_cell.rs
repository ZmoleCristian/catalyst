use leptos::prelude::*;

use crate::cfg;
pub use crate::structs::vendored::leptos::AvatarSize;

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
pub fn AvatarCell(name: String, #[prop(into, default = String::new())] url: String, #[prop(default = AvatarSize::Md)] size: AvatarSize, #[prop(optional, into)] class: String) -> impl IntoView {
    let initials = initials_for(&name);
    let alt = name.clone();
    let url = cfg().with_base(&url);
    let size_attr = size.as_str();
    let body = if url.is_empty() {
        view! { <span class="avatar-cell-initials">{initials}</span> }.into_any()
    } else {
        view! { <img class="avatar-cell-img" src=url alt=alt/> }.into_any()
    };
    view! {
        <span class=format!("avatar-cell {class}") data-size=size_attr>
            {body}
        </span>
    }
}
