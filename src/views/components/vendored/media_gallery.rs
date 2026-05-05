use leptos::prelude::*;
use stylance::import_crate_style;

import_crate_style!(style, "src/views/components/vendored/media_gallery.module.scss");

#[component]
pub fn MediaGallery(
    photos: Vec<String>,
    #[prop(default = String::from("Photo"))] alt_prefix: String,
) -> impl IntoView {
    let active_idx: RwSignal<usize> = RwSignal::new(0);
    let stored = StoredValue::new(photos.clone());
    let has_photos = !photos.is_empty();
    let alt_main = StoredValue::new(alt_prefix.clone());
    let alt_thumb = StoredValue::new(format!("{} thumbnail", alt_prefix));

    view! {
        <Show
            when=move || has_photos
            fallback=move || view! {
                <div class=style::gallery>
                    <div class=style::empty>"No photos yet."</div>
                </div>
            }
        >
            <div class=style::gallery>
                {move || {
                    let i = active_idx.get();
                    let url = stored.with_value(|p| match p.get(i) {
                        Some(s) => s.clone(),
                        None => String::new(), // allow: idx out of bounds → empty src degrades cleanly
                    });
                    let alt = alt_main.get_value();
                    view! { <img class=style::main src=url alt=alt/> }
                }}
                <Show when=move || stored.with_value(|p| p.len() > 1) fallback=|| ().into_any()>
                    <div class=style::thumbs>
                        {move || stored.with_value(|p| {
                            p.iter().enumerate().map(|(i, url)| {
                                let url = url.clone();
                                let alt = alt_thumb.get_value();
                                let on_click = move |_| active_idx.set(i);
                                let class_signal = Signal::derive(move || match active_idx.get() == i {
                                    true => format!("{} {}", style::thumb, style::thumb_active),
                                    false => style::thumb.to_string(),
                                });
                                view! {
                                    <img class=class_signal src=url alt=alt on:click=on_click/>
                                }
                            }).collect_view()
                        })}
                    </div>
                </Show>
            </div>
        </Show>
    }
}
