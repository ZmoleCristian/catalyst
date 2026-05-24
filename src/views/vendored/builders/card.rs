use leptos::prelude::*;

pub use crate::structs::vendored::views::builders::CardBuilder;
use crate::structs::vendored::views::builders::card::CardSlot;

impl CardBuilder {
    pub fn new() -> Self {
        Self {
            href: String::new(),
            class: String::new(),
            slots: Vec::new(),
        }
    }

    pub fn href(mut self, h: impl Into<String>) -> Self {
        self.href = h.into();
        self
    }

    pub fn class(mut self, c: impl Into<String>) -> Self {
        self.class = c.into();
        self
    }

    pub fn title(mut self, t: impl Into<String>) -> Self {
        self.slots.push(CardSlot::Title(t.into()));
        self
    }

    pub fn image(mut self, url: impl Into<String>) -> Self {
        self.slots.push(CardSlot::Image(url.into()));
        self
    }

    pub fn chip<V: IntoView + 'static>(mut self, v: V) -> Self {
        self.slots.push(CardSlot::Chip(v.into_any()));
        self
    }

    pub fn body<V: IntoView + 'static>(mut self, v: V) -> Self {
        self.slots.push(CardSlot::Body(v.into_any()));
        self
    }

    pub fn footer<V: IntoView + 'static>(mut self, v: V) -> Self {
        self.slots.push(CardSlot::Footer(v.into_any()));
        self
    }

    pub fn with<V: IntoView + 'static>(mut self, v: V) -> Self {
        self.slots.push(CardSlot::Custom(v.into_any()));
        self
    }

    pub fn build(self) -> AnyView {
        let CardBuilder { href, class, slots } = self;
        let class_attr = format!("card {class}");

        let mut image: Option<String> = None;
        let mut chip: Option<AnyView> = None;
        let mut body: Vec<AnyView> = Vec::new();
        let mut footer: Option<AnyView> = None;

        for slot in slots {
            match slot {
                CardSlot::Image(url) => image = Some(url),
                CardSlot::Chip(v) => chip = Some(v),
                CardSlot::Title(t) => body.push(view! { <h3 class="card-title">{t}</h3> }.into_any()),
                CardSlot::Body(v) => body.push(v),
                CardSlot::Custom(v) => body.push(v),
                CardSlot::Footer(v) => footer = Some(v),
            }
        }

        let image_zone = render_image_zone(image, chip);
        let body_zone = match body.is_empty() {
            true => ().into_any(),
            false => view! { <div class="card-body">{body}</div> }.into_any(),
        };
        let footer_zone = match footer {
            Some(v) => view! { <footer class="card-footer">{v}</footer> }.into_any(),
            None => ().into_any(),
        };

        match href.is_empty() {
            true => view! { <section class=class_attr>{image_zone}{body_zone}{footer_zone}</section> }.into_any(),
            false => view! { <a class=class_attr href=href>{image_zone}{body_zone}{footer_zone}</a> }.into_any(),
        }
    }
}

impl Default for CardBuilder {
    fn default() -> Self {
        Self::new()
    }
}

fn render_image_zone(image: Option<String>, chip: Option<AnyView>) -> AnyView {
    let chip_view = chip.map(|c| view! { <div class="card-chip-slot">{c}</div> });
    match image {
        Some(url) => {
            let img = match url.is_empty() {
                true => ().into_any(),
                false => view! { <img class="card-image" src=url alt=""/> }.into_any(),
            };
            view! { <figure class="card-image-wrap">{img}{chip_view}</figure> }.into_any()
        }
        None => match chip_view {
            Some(c) => c.into_any(),
            None => ().into_any(),
        },
    }
}
