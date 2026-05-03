use std::collections::HashMap;
use leptos::prelude::*;
use stylance::import_crate_style;
use catalyst::views::signals::vendored::use_url_list_state;
use catalyst::views::components::vendored::filter_bar::*;

#[test]
    fn filter_bar_text_kind() {
        let f = FilterDef::text("name", "Name");
        assert_eq!(f.column, "name");
        assert_eq!(f.label, "Name");
    }

    #[test]
    fn filter_bar_select_kind() {
        let f = FilterDef::select("status", "Status", vec![("a".into(), "Alpha".into())]);
        match f.kind {
            FilterKind::Select(options) => assert_eq!(options.len(), 1),
            FilterKind::Text => panic!("expected select"),
            FilterKind::Bool => panic!("expected select"),
        }
    }
