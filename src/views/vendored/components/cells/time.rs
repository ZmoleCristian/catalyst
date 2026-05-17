use chrono::{DateTime, Timelike, Utc};
use leptos::prelude::*;
use stylance::import_crate_style;

import_crate_style!(style, "src/views/vendored/components/cells/time.module.scss");

#[component]
pub fn TimeCell(value: DateTime<Utc>) -> impl IntoView {
    let iso = value.to_rfc3339();
    let display = format!("{:02}:{:02}:{:02}", value.hour(), value.minute(), value.second());
    view! {
        <time class=style::time datetime=iso>{display}</time>
    }
}

