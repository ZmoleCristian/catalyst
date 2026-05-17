use leptos::prelude::*;
use stylance::import_crate_style;

import_crate_style!(style, "src/views/vendored/components/card.module.scss");

#[component]
pub fn CardProgress(
    pct: i32,
    #[prop(into, optional)] label: String,
) -> impl IntoView {
    let clamped = pct.clamp(0, 100);
    let style_attr = format!("width: {}%", clamped);
    let caption = match label.is_empty() {
        true => ().into_any(),
        false => view! { <span class=style::progress_label>{label}</span> }.into_any(),
    };
    view! {
        <div class=style::progress>
            <div class=style::progress_track>
                <div class=style::progress_fill style=style_attr/>
            </div>
            {caption}
        </div>
    }
}
