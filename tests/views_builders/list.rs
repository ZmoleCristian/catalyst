use std::sync::Arc;
use leptos::prelude::*;
use serde::Serialize;
use serde_json::{to_value, Value};
use stylance::import_crate_style;
use catalyst::cata_log;
use catalyst::views::builders::vendored::list::*;

#[derive(Serialize, Clone)]
    struct DemoItem {
        id: i64,
        name: String,
        secret: String,
    }

    fn demo_items() -> Vec<DemoItem> {
        vec![
            DemoItem {
                id: 1,
                name: "alpha".to_string(),
                secret: "hush".to_string(),
            },
            DemoItem {
                id: 2,
                name: "beta".to_string(),
                secret: "shh".to_string(),
            },
        ]
    }

    fn render_to_string<T>(builder: ListBuilder<T>) -> String
    where
        T: Serialize + Clone + Send + Sync + 'static,
    {
        builder.into_view().to_html()
    }

    #[test]
    fn empty_vec_renders_fallback() {
        let html = render_to_string(ListBuilder::<DemoItem>::new(ListType::Unordered, Vec::new()));
        assert!(html.contains("No items."), "expected default empty text in: {}", html);
        assert!(!html.contains("<ul"), "expected no <ul> in fallback: {}", html);
    }

    #[test]
    fn empty_text_override() {
        let html = render_to_string(ListBuilder::<DemoItem>::new(ListType::Unordered, Vec::new()).empty_text("nothing here"));
        assert!(html.contains("nothing here"), "expected override empty text in: {}", html);
    }

    #[test]
    fn unordered_renders_ul() {
        let html = render_to_string(ListBuilder::new(ListType::Unordered, demo_items()));
        assert!(html.contains("<ul"), "expected <ul> in: {}", html);
        assert!(!html.contains("<ol"), "did not expect <ol> in: {}", html);
    }

    #[test]
    fn ordered_renders_ol() {
        let html = render_to_string(ListBuilder::new(ListType::Ordered, demo_items()));
        assert!(html.contains("<ol"), "expected <ol> in: {}", html);
    }

    #[test]
    fn ignored_field_absent_from_default_render() {
        let html = render_to_string(ListBuilder::new(ListType::Unordered, demo_items()).ignore("secret"));
        assert!(!html.contains("hush"), "secret value leaked: {}", html);
        assert!(!html.contains("shh"), "secret value leaked: {}", html);
        assert!(html.contains("alpha"), "expected name to remain: {}", html);
    }

    #[test]
    fn ignore_accepts_comma_and_whitespace_separators() {
        let html = render_to_string(ListBuilder::new(ListType::Unordered, demo_items()).ignore("secret, id"));
        assert!(!html.contains("hush"), "secret should be ignored: {}", html);
        assert!(!html.contains("id:"), "id should be ignored: {}", html);
        assert!(html.contains("alpha"), "name should remain: {}", html);
    }

    #[test]
    fn item_template_override_used() {
        let html = render_to_string(ListBuilder::new(ListType::Unordered, demo_items()).item_template(|v| {
            let raw = match v {
                Value::Object(m) => match m.get("name") {
                    Some(Value::String(s)) => s.clone(),
                    _ => String::new(),
                },
                _ => String::new(),
            };
            view! { <strong class="custom-fmt">{raw}</strong> }.into_any()
        }));
        assert!(html.contains("custom-fmt"), "template class missing in: {}", html);
        assert!(html.contains("<strong"), "template tag missing in: {}", html);
        assert!(html.contains("alpha"), "template content missing in: {}", html);
    }

    #[test]
    fn class_injection_threads_through() {
        let html = render_to_string(
            ListBuilder::new(ListType::Unordered, demo_items())
                .class_list("my-list")
                .class_item("my-item"),
        );
        assert!(html.contains("my-list"), "list class missing: {}", html);
        assert!(html.contains("my-item"), "item class missing: {}", html);
    }
