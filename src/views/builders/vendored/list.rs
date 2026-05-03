use std::sync::Arc;

use leptos::prelude::*;
use serde::Serialize;
use serde_json::{to_value, Value};
use stylance::import_crate_style;

use crate::cata_log;
pub use crate::structs::vendored::views::builders::{ListBuilder, ListItemTemplate, ListType};

import_crate_style!(style, "src/views/builders/vendored/list.module.scss");

const DEFAULT_EMPTY_TEXT: &str = "No items.";

impl<T> ListBuilder<T>
where
    T: Serialize + Clone + Send + Sync + 'static,
{
    pub fn new(list_type: ListType, items: Vec<T>) -> Self {
        Self {
            list_type,
            items,
            ignore: Vec::new(),
            item_template: None,
            class_list: None,
            class_item: None,
            empty_text: DEFAULT_EMPTY_TEXT.to_string(),
        }
    }

    pub fn ignore(mut self, fields: &str) -> Self {
        self.ignore = fields
            .split(|c: char| c.is_whitespace() || c == ',')
            .filter(|s| !s.is_empty())
            .map(String::from)
            .collect();
        self
    }

    pub fn item_template<F>(mut self, f: F) -> Self
    where
        F: Fn(&Value) -> AnyView + Send + Sync + 'static,
    {
        self.item_template = Some(Arc::new(f) as ListItemTemplate);
        self
    }

    pub fn class_list(mut self, c: &str) -> Self {
        self.class_list = Some(c.to_string());
        self
    }

    pub fn class_item(mut self, c: &str) -> Self {
        self.class_item = Some(c.to_string());
        self
    }

    pub fn empty_text(mut self, msg: &str) -> Self {
        self.empty_text = msg.to_string();
        self
    }

    pub fn into_view(self) -> AnyView {
        if self.items.is_empty() {
            return render_empty(&self.empty_text, merge_class(style::empty, None));
        }

        let serialized: Result<Vec<Value>, serde_json::Error> = self.items.iter().map(to_value).collect();
        let rows = match serialized {
            Ok(rs) => rs,
            Err(err) => {
                cata_log!(Error, format!("ListBuilder serialize failure: {}", err));
                return render_empty(&format!("render error: {}", err), merge_class(style::empty, None));
            }
        };

        let list_class = merge_class(style::list, self.class_list.as_deref());
        let item_class = merge_class(style::item, self.class_item.as_deref());

        let template = self.item_template.clone();
        let ignore = self.ignore.clone();

        let item_views: Vec<AnyView> = rows
            .into_iter()
            .map(|row| render_item(row, item_class.clone(), template.clone(), &ignore))
            .collect();

        match self.list_type {
            ListType::Unordered => view! {
                <ul class=list_class>{item_views}</ul>
            }
            .into_any(),
            ListType::Ordered => view! {
                <ol class=list_class>{item_views}</ol>
            }
            .into_any(),
        }
    }
}

fn render_item(row: Value, item_class: String, template: Option<ListItemTemplate>, ignore: &[String]) -> AnyView {
    let inner = match template {
        Some(t) => t(&row),
        None => default_item_view(&row, ignore),
    };
    view! {
        <li class=item_class>{inner}</li>
    }
    .into_any()
}

fn default_item_view(row: &Value, ignore: &[String]) -> AnyView {
    let text = match row {
        Value::Object(map) => map
            .iter()
            .filter(|(k, _)| !ignore.iter().any(|i| i == *k))
            .map(|(k, v)| format!("{}: {}", k, value_to_string(v)))
            .collect::<Vec<_>>()
            .join(", "),
        Value::Null => String::new(),
        Value::Bool(_) | Value::Number(_) | Value::String(_) | Value::Array(_) => value_to_string(row),
    };
    view! { <span>{text}</span> }.into_any()
}

fn value_to_string(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        Value::Bool(_) | Value::Number(_) | Value::Array(_) | Value::Object(_) => format!("{}", value),
    }
}

fn render_empty(message: &str, empty_class: String) -> AnyView {
    let msg = message.to_string();
    view! { <p class=empty_class>{msg}</p> }.into_any()
}

fn merge_class(base: &str, extra: Option<&str>) -> String {
    match extra {
        Some(c) => {
            if c.is_empty() {
                base.to_string()
            } else {
                format!("{} {}", base, c)
            }
        }
        None => base.to_string(),
    }
}

