use std::collections::HashMap;
use std::sync::Arc;
use leptos::prelude::*;
use serde::Serialize;
use serde_json::{to_value, Value};
use stylance::import_crate_style;
use catalyst::cata_log;
use catalyst::views::builders::vendored::detail::*;

#[derive(Serialize, Clone, Default)]
    struct Profile {
        id: i64,
        name: String,
        secret: String,
    }

    fn sample() -> Profile {
        Profile {
            id: 7,
            name: "Alice".to_string(),
            secret: "hush".to_string(),
        }
    }

    fn render_to_string<T>(builder: DetailBuilder<T>) -> String
    where
        T: Serialize + Clone + Send + Sync + 'static,
    {
        builder.into_view().to_html()
    }

    #[test]
    fn empty_when_all_ignored_uses_fallback() {
        let html = render_to_string(DetailBuilder::new(sample()).ignore("id, name, secret").empty_text("nothing here"));
        assert!(html.contains("nothing here"), "expected empty fallback in: {}", html);
        assert!(!html.contains("<dl"), "expected no <dl> in fallback: {}", html);
    }

    #[test]
    fn renders_dl_with_pairs() {
        let html = render_to_string(DetailBuilder::new(sample()));
        assert!(html.contains("<dl"), "expected <dl> in: {}", html);
        assert!(html.contains("<dt"), "expected <dt> in: {}", html);
        assert!(html.contains("<dd"), "expected <dd> in: {}", html);
        assert!(html.contains("Alice"), "expected name value: {}", html);
    }

    #[test]
    fn ignored_field_excluded() {
        let html = render_to_string(DetailBuilder::new(sample()).ignore("secret"));
        assert!(!html.contains("hush"), "secret leaked: {}", html);
        assert!(html.contains("Alice"), "expected name to remain: {}", html);
    }

    #[test]
    fn label_override_replaces_default() {
        let html = render_to_string(DetailBuilder::new(sample()).label("name", "Display Name"));
        assert!(html.contains("Display Name"), "expected label override: {}", html);
    }

    #[test]
    fn formatter_override_used() {
        let html = render_to_string(DetailBuilder::new(sample()).formatter("name", |v| {
            let text = match v {
                Value::String(s) => s.clone(),
                other => format!("{}", other),
            };
            view! { <strong class="custom-fmt">{text}</strong> }.into_any()
        }));
        assert!(html.contains("custom-fmt"), "formatter class missing: {}", html);
        assert!(html.contains("<strong"), "formatter tag missing: {}", html);
    }

    #[test]
    fn class_injection_threads_through() {
        let html = render_to_string(
            DetailBuilder::new(sample())
                .class_card("my-card")
                .class_label("my-label")
                .class_value("my-value"),
        );
        assert!(html.contains("my-card"), "card class missing: {}", html);
        assert!(html.contains("my-label"), "label class missing: {}", html);
        assert!(html.contains("my-value"), "value class missing: {}", html);
    }
