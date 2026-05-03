use std::collections::HashMap;
use std::sync::Arc;
use leptos::prelude::*;
use serde::Serialize;
use serde_json::{to_value, Value};
use stylance::import_crate_style;
use catalyst::cata_log;
use catalyst::views::builders::vendored::stat::*;

#[derive(Serialize, Clone)]
    struct Metrics {
        users: i64,
        revenue: f64,
        churn: f64,
    }

    fn sample() -> Metrics {
        Metrics {
            users: 1234,
            revenue: 9876.5,
            churn: 0.04,
        }
    }

    fn render_to_string<T>(builder: StatBuilder<T>) -> String
    where
        T: Serialize + Clone + Send + Sync + 'static,
    {
        builder.into_view().to_html()
    }

    #[test]
    fn empty_when_no_stats_declared() {
        let html = render_to_string(StatBuilder::new(sample()).empty_text("nothing here"));
        assert!(html.contains("nothing here"), "expected empty fallback in: {}", html);
        assert!(!html.contains("<section"), "expected no <section> in fallback: {}", html);
    }

    #[test]
    fn renders_grid_with_cards() {
        let html = render_to_string(StatBuilder::new(sample()).stat("users", "Users").stat("revenue", "Revenue"));
        assert!(html.contains("<section"), "expected <section> in: {}", html);
        assert!(html.contains("<article"), "expected <article> in: {}", html);
        assert!(html.contains("Users"), "expected Users label: {}", html);
        assert!(html.contains("1234"), "expected users count: {}", html);
    }

    #[test]
    fn formatter_override_used() {
        let html = render_to_string(StatBuilder::new(sample()).stat("users", "Users").formatter("users", |v| {
            let n = match v {
                Value::Number(n) => n.as_i64().unwrap_or(0),
                _ => 0,
            };
            let text = format!("{}+", n);
            view! { <strong class="custom-fmt">{text}</strong> }.into_any()
        }));
        assert!(html.contains("custom-fmt"), "formatter class missing: {}", html);
        assert!(html.contains("<strong"), "formatter tag missing: {}", html);
        assert!(html.contains("1234+"), "formatter content missing: {}", html);
    }

    #[test]
    fn class_injection_threads_through() {
        let html = render_to_string(
            StatBuilder::new(sample())
                .stat("users", "Users")
                .class_grid("my-grid")
                .class_card("my-card")
                .class_label("my-label")
                .class_value("my-value"),
        );
        assert!(html.contains("my-grid"), "grid class missing: {}", html);
        assert!(html.contains("my-card"), "card class missing: {}", html);
        assert!(html.contains("my-label"), "label class missing: {}", html);
        assert!(html.contains("my-value"), "value class missing: {}", html);
    }
