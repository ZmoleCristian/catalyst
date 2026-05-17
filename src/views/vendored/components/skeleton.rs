use leptos::prelude::*;
use stylance::import_crate_style;

pub use crate::structs::vendored::leptos::SkeletonVariant;

import_crate_style!(style, "src/views/vendored/components/skeleton.module.scss");

#[component]
pub fn Skeleton(#[prop(default = SkeletonVariant::Line)] variant: SkeletonVariant) -> impl IntoView {
    let variant_attr = variant.as_str();
    view! {
        <span class=style::skeleton data-variant=variant_attr aria-hidden="true"></span>
    }
}

