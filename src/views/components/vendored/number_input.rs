use leptos::prelude::*;
use stylance::import_crate_style;

use crate::structs::custom::icons::IconKind;
use crate::structs::vendored::leptos::IconSize;
use crate::views::components::vendored::Icon;

import_crate_style!(style, "src/views/components/vendored/number_input.module.scss");

#[component]
pub fn NumberInput(
    #[prop(into, default = String::new())] id: String,
    #[prop(into, default = None)] prefix: Option<String>,
    #[prop(into, default = None)] suffix: Option<String>,
    #[prop(default = 0.0)] initial: f64,
    #[prop(default = 1.0)] step: f64,
    #[prop(default = None)] min: Option<f64>,
    #[prop(default = None)] max: Option<f64>,
) -> impl IntoView {
    let value = RwSignal::new(initial);

    let clamp = move |v: f64| -> f64 {
        let lo = match min {
            Some(m) => v.max(m),
            None => v,
        };
        match max {
            Some(m) => lo.min(m),
            None => lo,
        }
    };

    let inc = move |_| value.set(clamp(value.get() + step));
    let dec = move |_| value.set(clamp(value.get() - step));

    let on_input = move |ev: leptos::ev::Event| {
        let raw = event_target_value(&ev);
        match raw.parse::<f64>() {
            Ok(n) => value.set(clamp(n)),
            Err(err) => {
                crate::cata_log!(Trace, format!("number_input: parse skipped ({})", err));
            }
        }
    };

    view! {
        <div class=style::group>
            {prefix.map(|text| view! {
                <span class=style::affix data-position="prefix">{text}</span>
            })}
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
            {suffix.map(|text| view! {
                <span class=style::affix data-position="suffix">{text}</span>
            })}
        </div>
    }
}
