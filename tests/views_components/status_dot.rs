use leptos::prelude::*;
use stylance::import_crate_style;
use catalyst::views::components::vendored::status_dot::*;

#[test]
    fn each_kind_has_distinct_str() {
        assert_eq!(StatusKind::Online.as_str(), "online");
        assert_eq!(StatusKind::Offline.as_str(), "offline");
        assert_eq!(StatusKind::Pending.as_str(), "pending");
        assert_eq!(StatusKind::Error.as_str(), "error");
    }
