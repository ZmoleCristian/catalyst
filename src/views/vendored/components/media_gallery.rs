use leptos::prelude::*;

use crate::cfg;

#[component]
pub fn MediaGallery(photos: Vec<String>, #[prop(default = String::from("Photo"))] alt_prefix: String, #[prop(optional, into)] class: String) -> impl IntoView {
    let photos: Vec<String> = photos.into_iter().map(|url| cfg().with_base(&url)).collect();
    let active_idx: RwSignal<usize> = RwSignal::new(0);
    let stored = StoredValue::new(photos.clone());
    let has_photos = !photos.is_empty();
    let alt_main = StoredValue::new(alt_prefix.clone());
    let alt_thumb = StoredValue::new(format!("{} thumbnail", alt_prefix));
    let class_root = StoredValue::new(class);

    view! {
        <Show
            when=move || has_photos
            fallback=move || {
                let extra = class_root.get_value();
                view! {
                    <div class=format!("media-gallery {extra}")>
                        <div class="media-gallery-empty">"No photos yet."</div>
                    </div>
                }
            }
        >
            <div class=format!("media-gallery {}", class_root.get_value())>
                {move || {
                    let i = active_idx.get();
                    let url = stored.with_value(|p| match p.get(i) {
                        Some(s) => s.clone(),
                        None => String::new(),
                    });
                    let alt = alt_main.get_value();
                    view! { <img class="media-gallery-main" src=url alt=alt/> }
                }}
                <Show when=move || stored.with_value(|p| p.len() > 1) fallback=|| ().into_any()>
                    <div class="media-gallery-thumbs">
                        {move || stored.with_value(|p| {
                            p.iter().enumerate().map(|(i, url)| {
                                let url = url.clone();
                                let alt = alt_thumb.get_value();
                                let on_click = move |_| active_idx.set(i);
                                let class_signal = Signal::derive(move || match active_idx.get() == i {
                                    true => "media-gallery-thumb media-gallery-thumb-active".to_string(),
                                    false => "media-gallery-thumb".to_string(),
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
