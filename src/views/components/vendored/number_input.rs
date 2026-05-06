use leptos::prelude::*;
use stylance::import_crate_style;

use crate::structs::custom::icons::IconKind;
use crate::structs::vendored::leptos::IconSize;
use crate::views::components::vendored::Icon;

import_crate_style!(style, "src/views/components/vendored/number_input.module.scss");

#[component]
pub fn NumberInput(
    #[prop(into, default = String::new())] id: String,
    #[prop(into, default = String::new())] prefix: String,
    #[prop(into, default = String::new())] suffix: String,
    #[prop(default = 0.0)] initial: f64,
    #[prop(default = 1.0)] step: f64,
    #[prop(default = f64::NEG_INFINITY)] min: f64,
    #[prop(default = f64::INFINITY)] max: f64,
) -> impl IntoView {
    let value = RwSignal::new(initial);

    let clamp = move |v: f64| -> f64 { v.max(min).min(max) };

    let inc = move |_| value.set(clamp(value.get() + step));
    let dec = move |_| value.set(clamp(value.get() - step));

    let on_input = move |ev: leptos::ev::Event| {
        let raw = event_target_value(&ev);
        let Ok(n) = raw.parse::<f64>() else {
            return;
        };
        value.set(clamp(n));
    };

    let prefix_view = if prefix.is_empty() {
        None
    } else {
        Some(view! { <span class=style::affix data-position="prefix">{prefix}</span> })
    };
    let suffix_view = if suffix.is_empty() {
        None
    } else {
        Some(view! { <span class=style::affix data-position="suffix">{suffix}</span> })
    };

    view! {
        <div class=style::group>
            {prefix_view}
            <input
                id=id
                type="number"
                class=style::input
                step=step
                prop:value=move || value.get().to_string()
                on:input=on_input
            />
            <div class=style::stepper>
                <button type="button" class=style::stepper_btn on:click=inc aria-label="Increment">
                    <Icon kind=IconKind::ChevronUp size=IconSize::Xs/>
                </button>
                <button type="button" class=style::stepper_btn on:click=dec aria-label="Decrement">
                    <Icon kind=IconKind::ChevronDown size=IconSize::Xs/>
                </button>
            </div>
            {suffix_view}
        </div>
    }
}
