use leptos::prelude::*;

#[component]
pub fn CardProgress(
    pct: i32,
    #[prop(into, optional)] label: String,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let clamped = pct.clamp(0, 100);
    let style_attr = format!("width: {}%", clamped);
    let caption = match label.is_empty() {
        true => ().into_any(),
        false => view! { <span class="card-progress-label">{label}</span> }.into_any(),
    };
    view! {
        <div class=format!("card-progress {class}")>
            <div class="card-progress-track">
                <div class="card-progress-fill" style=style_attr/>
            </div>
            {caption}
        </div>
    }
}
