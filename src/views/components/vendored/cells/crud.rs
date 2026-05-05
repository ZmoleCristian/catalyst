use chrono::{DateTime, Utc};
use leptos::prelude::*;
use serde_json::Value;

use crate::cata_log;
use crate::structs::vendored::leptos::{DateFormat, RouteName};
use crate::views::components::vendored::cells::{BoolCell, DateCell, EmptyCell, RelativeDateCell};

pub fn pk_link_cell(table: &'static str, value: &Value) -> AnyView {
    let id = match value.as_i64() {
        Some(n) => n,
        None => -1,
    };
    let href = RouteName::ResourceDetail(table, id).path().to_string();
    let label = format!("#{}", id);
    view! { <a class="crud-id-link" href=href>{label}</a> }.into_any()
}

pub fn epoch_seconds_cell(value: &Value) -> AnyView {
    let secs = match value.as_i64() {
        Some(n) => n,
        None => return view! { <EmptyCell/> }.into_any(),
    };
    match DateTime::<Utc>::from_timestamp(secs, 0) {
        Some(dt) => view! { <span class="crud-meta"><RelativeDateCell value=dt/></span> }.into_any(),
        None => view! { <EmptyCell/> }.into_any(),
    }
}

pub fn epoch_seconds_long_cell(value: &Value) -> AnyView {
    let secs = match value.as_i64() {
        Some(n) => n,
        None => return view! { <EmptyCell/> }.into_any(),
    };
    match DateTime::<Utc>::from_timestamp(secs, 0) {
        Some(dt) => view! { <DateCell value=dt format=DateFormat::Long/> }.into_any(),
        None => view! { <EmptyCell/> }.into_any(),
    }
}

pub fn timestamp_cell(value: &Value) -> AnyView {
    let raw = match value {
        Value::String(s) => s.as_str(),
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::Array(_) | Value::Object(_) => {
            return view! { <EmptyCell/> }.into_any();
        }
    };
    match DateTime::parse_from_rfc3339(raw) {
        Ok(dt) => view! { <DateCell value=dt.with_timezone(&Utc) format=DateFormat::Short/> }.into_any(),
        Err(parse_err) => {
            cata_log!(Debug, format!("timestamp_cell: rfc3339 parse failed for '{}': {}", raw, parse_err));
            view! { <EmptyCell/> }.into_any()
        }
    }
}

pub fn timestamp_long_cell(value: &Value) -> AnyView {
    let raw = match value {
        Value::String(s) => s.as_str(),
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::Array(_) | Value::Object(_) => {
            return view! { <EmptyCell/> }.into_any();
        }
    };
    match DateTime::parse_from_rfc3339(raw) {
        Ok(dt) => view! { <DateCell value=dt.with_timezone(&Utc) format=DateFormat::Long/> }.into_any(),
        Err(parse_err) => {
            cata_log!(Debug, format!("timestamp_long_cell: rfc3339 parse failed for '{}': {}", raw, parse_err));
            view! { <EmptyCell/> }.into_any()
        }
    }
}

pub fn bool_value_cell(value: &Value) -> AnyView {
    let b = match value.as_bool() {
        Some(v) => v,
        None => return view! { <EmptyCell/> }.into_any(),
    };
    view! { <BoolCell value=b/> }.into_any()
}

pub fn cents_cell(value: &Value) -> AnyView {
    let n = match value.as_i64() {
        Some(v) => v,
        None => return view! { <EmptyCell/> }.into_any(),
    };
    let whole = n / 100;
    let frac = (n % 100).abs();
    let text = format!("{}.{:02}", whole, frac);
    view! { <span class="crud-money">{text}</span> }.into_any()
}
