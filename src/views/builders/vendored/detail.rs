use std::collections::HashMap;
use std::sync::Arc;

use leptos::prelude::*;
use serde::Serialize;
use serde_json::{to_value, Value};
use stylance::import_crate_style;

use crate::cata_log;
pub use crate::structs::vendored::views::builders::{DetailBuilder, DetailFormatter};

import_crate_style!(style, "src/views/builders/vendored/detail.module.scss");

const DEFAULT_EMPTY_TEXT: &str = "No details.";

impl<T> DetailBuilder<T>
where
    T: Serialize + Clone + Send + Sync + 'static,
{
    pub fn new(item: T) -> Self {
        Self {
            item,
            ignore: Vec::new(),
            labels: HashMap::new(),
            formatters: HashMap::new(),
            class_card: None,
            class_label: None,
            class_value: None,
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

    pub fn label(mut self, field: &str, label: &str) -> Self {
        self.labels.insert(field.to_string(), label.to_string());
        self
    }

    pub fn formatter<F>(mut self, field: &str, f: F) -> Self
    where
        F: Fn(&Value) -> AnyView + Send + Sync + 'static,
    {
        self.formatters.insert(field.to_string(), Arc::new(f) as DetailFormatter);
        self
    }

    pub fn class_card(mut self, c: &str) -> Self {
        self.class_card = Some(c.to_string());
        self
    }

    pub fn class_label(mut self, c: &str) -> Self {
        self.class_label = Some(c.to_string());
        self
    }

    pub fn class_value(mut self, c: &str) -> Self {
        self.class_value = Some(c.to_string());
        self
    }

    pub fn empty_text(mut self, msg: &str) -> Self {
        self.empty_text = msg.to_string();
        self
    }

    pub fn into_view(self) -> AnyView {
        let serialized = match to_value(&self.item) {
            Ok(v) => v,
            Err(err) => {
                cata_log!(Error, format!("DetailBuilder serialize failure: {}", err));
                return render_empty(&format!("render error: {}", err));
            }
        };

        let map = match serialized {
            Value::Object(m) => m,
            other => {
                cata_log!(Error, format!("DetailBuilder<T>: T must serialize to JSON object, got {:?}", other));
                return render_empty(&self.empty_text);
            }
        };

        let entries: Vec<(String, Value)> = map.into_iter().filter(|(k, _)| !self.ignore.iter().any(|i| i == k)).collect();

        if entries.is_empty() {
            return render_empty(&self.empty_text);
        }

        let card_class = merge_class(style::card, self.class_card.as_deref());
        let label_class = merge_class(style::label, self.class_label.as_deref());
        let value_class = merge_class(style::value, self.class_value.as_deref());

        let labels = self.labels.clone();
        let formatters = self.formatters.clone();

        let pairs: Vec<AnyView> = entries
            .into_iter()
            .flat_map(|(field, value)| {
                let label_text = match labels.get(&field).cloned() {
                    Some(l) => l,
                    None => field.clone(),
                };
                let value_view = match formatters.get(&field) {
                    Some(f) => f(&value),
                    None => fallback_value(&value),
                };
                let label_class_clone = label_class.clone();
                let value_class_clone = value_class.clone();
                let dt = view! { <dt class=label_class_clone>{label_text}</dt> }.into_any();
                let dd = view! { <dd class=value_class_clone>{value_view}</dd> }.into_any();
                vec![dt, dd]
            })
            .collect();

        view! {
            <dl class=card_class>{pairs}</dl>
        }
        .into_any()
    }
}

fn fallback_value(value: &Value) -> AnyView {
    let text = match value {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        Value::Bool(_) | Value::Number(_) | Value::Array(_) | Value::Object(_) => format!("{}", value),
    };
    view! { <span>{text}</span> }.into_any()
}

fn render_empty(message: &str) -> AnyView {
    let msg = message.to_string();
    let cls = style::empty.to_string();
    view! { <p class=cls>{msg}</p> }.into_any()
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

