use std::collections::HashMap;
use leptos::prelude::*;
use serde::Serialize;
use serde_json::{to_value, Value};
use stylance::import_crate_style;
use catalyst::cata_log;
use catalyst::views::builders::vendored::table::*;

#[derive(Serialize, Clone)]
    struct DemoRow {
        id: i64,
        name: String,
        secret: String,
    }

    fn demo_rows() -> Vec<DemoRow> {
        vec![
            DemoRow {
                id: 1,
                name: "alpha".to_string(),
                secret: "hush".to_string(),
            },
            DemoRow {
                id: 2,
                name: "beta".to_string(),
                secret: "shh".to_string(),
            },
        ]
    }

    fn render_to_string<T>(builder: TableBuilder<T>) -> String
    where
        T: Serialize + Clone + Send + Sync + 'static,
    {
        builder.into_view().to_html()
    }

    #[test]
    fn empty_vec_renders_fallback() {
        let html = render_to_string(TableBuilder::<DemoRow>::new(Vec::new()).empty_text("nothing here"));
        assert!(html.contains("nothing here"), "expected empty fallback text in: {}", html);
        assert!(!html.contains("<table"), "expected no <table> in fallback: {}", html);
    }

    #[test]
    fn empty_vec_uses_default_text() {
        let html = render_to_string(TableBuilder::<DemoRow>::new(Vec::new()));
        assert!(html.contains("No items."), "expected default empty text in: {}", html);
    }

    #[test]
    fn ignored_field_is_absent_from_headers_and_cells() {
        let html = render_to_string(TableBuilder::new(demo_rows()).ignore("secret"));
        assert!(html.contains("<table"), "expected table tag in: {}", html);
        assert!(html.contains(">id<"), "expected id header: {}", html);
        assert!(html.contains(">name<"), "expected name header: {}", html);
        assert!(!html.contains("hush"), "secret value leaked: {}", html);
        assert!(!html.contains("shh"), "secret value leaked: {}", html);
    }

    #[test]
    fn ignore_accepts_comma_and_whitespace_separators() {
        let html = render_to_string(TableBuilder::new(demo_rows()).ignore("secret, id"));
        assert!(!html.contains(">id<"), "id should be ignored: {}", html);
        assert!(!html.contains("hush"), "secret should be ignored: {}", html);
        assert!(html.contains(">name<"), "name should remain: {}", html);
    }

    #[test]
    fn formatter_override_used_for_column() {
        let html = render_to_string(TableBuilder::new(demo_rows()).formatter("name", |v| {
            let raw = match v {
                Value::String(s) => s.clone(),
                other => format!("{}", other),
            };
            view! { <strong class="custom-fmt">{raw}</strong> }.into_any()
        }));
        assert!(html.contains("custom-fmt"), "formatter class missing in: {}", html);
        assert!(html.contains("<strong"), "formatter tag missing in: {}", html);
        assert!(html.contains("alpha"), "formatter content missing in: {}", html);
    }

    #[test]
    fn class_injection_threads_through_to_html() {
        let html = render_to_string(
            TableBuilder::new(demo_rows())
                .class_table("my-table")
                .class_thead("my-thead")
                .class_tr("my-tr")
                .class_td("my-td"),
        );
        assert!(html.contains("my-table"), "table class missing: {}", html);
        assert!(html.contains("my-thead"), "thead class missing: {}", html);
        assert!(html.contains("my-tr"), "tr class missing: {}", html);
        assert!(html.contains("my-td"), "td class missing: {}", html);
    }

    #[test]
    fn rows_render_in_declared_order() {
        let html = render_to_string(TableBuilder::new(demo_rows()));
        let alpha_pos = match html.find("alpha") {
            Some(p) => p,
            None => panic!("alpha missing in: {}", html),
        };
        let beta_pos = match html.find("beta") {
            Some(p) => p,
            None => panic!("beta missing in: {}", html),
        };
        assert!(alpha_pos < beta_pos, "rows out of order: {}", html);
    }

    #[test]
    fn columns_follow_struct_field_order() {
        let html = render_to_string(TableBuilder::new(demo_rows()).ignore("secret"));
        let id_pos = match html.find(">id<") {
            Some(p) => p,
            None => panic!("id header missing: {}", html),
        };
        let name_pos = match html.find(">name<") {
            Some(p) => p,
            None => panic!("name header missing: {}", html),
        };
        assert!(id_pos < name_pos, "header order wrong: {}", html);
    }
