use chrono::{DateTime, Timelike, Utc};
use leptos::prelude::*;

#[component]
pub fn TimeCell(
    value: DateTime<Utc>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let iso = value.to_rfc3339();
    let display = format!("{:02}:{:02}:{:02}", value.hour(), value.minute(), value.second());
    view! {
        <time class=format!("time {class}") datetime=iso>{display}</time>
    }
}

