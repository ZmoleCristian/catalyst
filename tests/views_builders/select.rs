use leptos::prelude::*;
use serde::Serialize;
use serde_json::{to_value, Value};
use stylance::import_crate_style;
use catalyst::cata_log;
use catalyst::views::builders::vendored::select::*;

#[derive(Serialize, Clone)]
    struct Option1 {
        id: i64,
        label: String,
    }

    fn options() -> Vec<Option1> {
        vec![
            Option1 {
                id: 1,
                label: "alpha".to_string(),
            },
            Option1 {
                id: 2,
                label: "beta".to_string(),
            },
        ]
    }

    fn render_to_string<T>(builder: SelectBuilder<T>) -> String
    where
        T: Serialize + Clone + Send + Sync + 'static,
    {
        builder.into_view().to_html()
    }

    #[test]
    fn empty_vec_renders_fallback() {
        let html = render_to_string(SelectBuilder::<Option1>::new(Vec::new()));
        assert!(html.contains("No options."), "expected default empty text in: {}", html);
        assert!(!html.contains("<select"), "expected no <select> in fallback: {}", html);
    }

    #[test]
    fn label_value_fields_used() {
        let html = render_to_string(SelectBuilder::new(options()).label_field("label").value_field("id"));
        assert!(html.contains("<select"), "expected <select> in: {}", html);
        assert!(html.contains("alpha"), "expected label alpha in: {}", html);
        assert!(html.contains("value=\"1\""), "expected value=1 in: {}", html);
        assert!(html.contains("value=\"2\""), "expected value=2 in: {}", html);
    }

    #[test]
    fn name_attribute_emits() {
        let html = render_to_string(SelectBuilder::new(options()).name("category"));
        assert!(html.contains("name=\"category\""), "expected name=category in: {}", html);
    }

    #[test]
    fn placeholder_emits_disabled_option() {
        let html = render_to_string(SelectBuilder::new(options()).placeholder("Choose..."));
        assert!(html.contains("Choose..."), "expected placeholder text in: {}", html);
        assert!(html.contains("disabled"), "expected disabled attribute in: {}", html);
    }

    #[test]
    fn class_injection_threads_through() {
        let html = render_to_string(
            SelectBuilder::new(options())
                .class_select("my-select")
                .class_option("my-option"),
        );
        assert!(html.contains("my-select"), "select class missing: {}", html);
        assert!(html.contains("my-option"), "option class missing: {}", html);
    }
