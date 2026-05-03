use leptos::prelude::*;
use leptos_router::hooks::{use_location, use_navigate, use_query_map};
use leptos_router::NavigateOptions;
use stylance::import_crate_style;
use catalyst::views::components::vendored::tabs::*;

#[test]
    fn first_tab_picks_first_key() {
        let items = vec![TabItem::new("a", "A"), TabItem::new("b", "B")];
        assert_eq!(first_tab_key(&items), "a");
    }

    #[test]
    fn first_tab_empty_when_no_items() {
        let items: Vec<TabItem> = Vec::new();
        assert_eq!(first_tab_key(&items), "");
    }

    #[test]
    fn read_tab_uses_default_when_missing() {
        assert_eq!(read_tab_or_default(None, "x"), "x");
    }

    #[test]
    fn read_tab_uses_default_when_empty() {
        assert_eq!(read_tab_or_default(Some(String::new()), "x"), "x");
    }

    #[test]
    fn read_tab_returns_value_when_present() {
        assert_eq!(read_tab_or_default(Some("y".to_string()), "x"), "y");
    }

    #[test]
    fn build_url_replaces_existing_tab() {
        let url = build_tab_url("/p", "?tab=a&n=1", "", "b");
        assert!(url.contains("tab=b"));
        assert!(url.contains("n=1"));
        assert!(!url.contains("tab=a"));
    }
