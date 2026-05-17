use chrono::{DateTime, Utc};
use leptos::prelude::*;

pub fn relative_label(value: &DateTime<Utc>, now: &DateTime<Utc>) -> String {
    let diff = now.signed_duration_since(*value);
    let secs = diff.num_seconds();
    let future = secs < 0;
    let abs = secs.unsigned_abs();

    let (n, unit) = if abs < 60 {
        (abs, "second")
    } else if abs < 3600 {
        (abs / 60, "minute")
    } else if abs < 86400 {
        (abs / 3600, "hour")
    } else if abs < 86400 * 30 {
        (abs / 86400, "day")
    } else if abs < 86400 * 365 {
        (abs / (86400 * 30), "month")
    } else {
        (abs / (86400 * 365), "year")
    };

    let plural = if n == 1 { "" } else { "s" };
    if future {
        format!("in {} {}{}", n, unit, plural)
    } else {
        format!("{} {}{} ago", n, unit, plural)
    }
}

#[component]
pub fn RelativeDateCell(
    value: DateTime<Utc>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let iso = value.to_rfc3339();
    let label = relative_label(&value, &Utc::now());
    view! {
        <time class=format!("relative-date-relative {class}") datetime=iso.clone() title=iso>{label}</time>
    }
}

