use leptos::prelude::*;

use crate::cfg;
use crate::structs::vendored::leptos::ButtonKind;

fn classes_for(kind: ButtonKind, full: bool, compact: bool, extra: &str) -> String {
    let mut out = String::from("button");
    match kind {
        ButtonKind::Primary => out.push_str(" button-primary"),
        ButtonKind::Danger => out.push_str(" button-danger"),
        ButtonKind::Ghost => out.push_str(" button-ghost"),
        ButtonKind::Secondary => {}
    }
    if full {
        out.push_str(" button-full");
    }
    if compact {
        out.push_str(" button-compact");
    }
    if !extra.is_empty() {
        out.push(' ');
        out.push_str(extra);
    }
    out
}

#[component]
pub fn Button(
    #[prop(default = ButtonKind::Secondary)] kind: ButtonKind,
    #[prop(default = "button".to_string())] kind_attr: String,
    #[prop(default = false)] full: bool,
    #[prop(default = false)] compact: bool,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let cls = classes_for(kind, full, compact, &class);
    view! {
        <button class=cls type=kind_attr disabled=move || disabled.get()>
            {children()}
        </button>
    }
}

#[component]
pub fn LinkButton(
    href: String,
    #[prop(default = ButtonKind::Secondary)] kind: ButtonKind,
    #[prop(default = false)] full: bool,
    #[prop(default = false)] compact: bool,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let cls = classes_for(kind, full, compact, &class);
    let href = cfg().with_base(&href);
    view! {
        <a class=cls href=href>{children()}</a>
    }
}
