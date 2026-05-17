use chrono::{DateTime, Datelike, Timelike, Utc};
use leptos::prelude::*;
use stylance::import_crate_style;

pub use crate::structs::vendored::leptos::DateFormat;

import_crate_style!(style, "src/views/vendored/components/cells/date.module.scss");

const MONTH_SHORT: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun",
    "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
const DOW_SHORT: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

pub fn format_date(dt: &DateTime<Utc>, fmt: DateFormat) -> String {
    match fmt {
        DateFormat::Iso => dt.to_rfc3339(),
        DateFormat::Short => format!("{:04}-{:02}-{:02}", dt.year(), dt.month(), dt.day()),
        DateFormat::Long => {
            let dow = DOW_SHORT[dt.weekday().num_days_from_sunday() as usize];
            let mon = MONTH_SHORT[dt.month0() as usize];
            format!("{}, {} {} {}", dow, mon, dt.day(), dt.year())
        }
        DateFormat::Time => format!("{:02}:{:02}", dt.hour(), dt.minute()),
    }
}

#[component]
pub fn DateCell(
    value: DateTime<Utc>,
    #[prop(default = DateFormat::Short)] format: DateFormat,
) -> impl IntoView {
    let iso = value.to_rfc3339();
    let display = format_date(&value, format);
    view! {
        <time class=style::date datetime=iso>{display}</time>
    }
}

