use leptos::prelude::*;

pub use crate::structs::vendored::leptos::SkeletonVariant;

#[component]
pub fn Skeleton(
    #[prop(default = SkeletonVariant::Line)] variant: SkeletonVariant,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let variant_attr = variant.as_str();
    view! {
        <span class=format!("skeleton {class}") data-variant=variant_attr aria-hidden="true"></span>
    }
}

