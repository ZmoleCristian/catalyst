use leptos::prelude::*;
use serde_json::Value;
use stylance::import_crate_style;
use catalyst::views::components::vendored::cells::json::*;
use serde_json::json;

#[test]
    fn pretty_format() {
        let val = json!({"a": 1});
        let s = pretty_json(&val);
        assert!(s.contains("\"a\""));
        assert!(s.contains("1"));
    }

    #[test]
    fn summary_objects() {
        let val = json!({"x": 1, "y": 2});
        assert_eq!(collapsed_summary(&val), "{\u{2026}} (2 keys)");
    }

    #[test]
    fn summary_arrays() {
        let val = json!([1, 2, 3]);
        assert_eq!(collapsed_summary(&val), "[\u{2026}] (3 items)");
    }
