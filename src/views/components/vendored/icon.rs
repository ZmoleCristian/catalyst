use leptos::prelude::*;
use stylance::import_crate_style;

use crate::structs::vendored::leptos::IconSize;

import_crate_style!(style, "src/views/components/vendored/icon.module.scss");

pub trait Iconic: Copy + 'static {
    fn icon_data(self) -> icondata::Icon;
    fn icon_label(self) -> &'static str;
}

#[component]
pub fn Icon<I: Iconic>(
    kind: I,
    #[prop(default = IconSize::Md)] size: IconSize,
    #[prop(optional, into)] class: Option<String>,
) -> impl IntoView {
    let d = kind.icon_data();
    let label = kind.icon_label();
    let cls = match class {
        Some(extra) => format!("{} {}", style::icon, extra),
        None => style::icon.to_string(),
    };
    let view_box = match d.view_box { Some(v) => v, None => "0 0 24 24" };
    let fill = match d.fill { Some(v) => v, None => "currentColor" };
    let stroke = match d.stroke { Some(v) => v, None => "none" };
    let stroke_width = match d.stroke_width { Some(v) => v, None => "0" };
    let stroke_linecap = match d.stroke_linecap { Some(v) => v, None => "butt" };
    let stroke_linejoin = match d.stroke_linejoin { Some(v) => v, None => "miter" };
    view! {
        <svg
            xmlns="http://www.w3.org/2000/svg"
            class=cls
            data-size=size.as_str()
            viewBox=view_box
            fill=fill
            stroke=stroke
            stroke-width=stroke_width
            stroke-linecap=stroke_linecap
            stroke-linejoin=stroke_linejoin
            role="img"
            aria-label=label
            inner_html=d.data
        />
    }
}
