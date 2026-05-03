use leptos::prelude::*;
use stylance::import_crate_style;
use catalyst::views::signals::vendored::use_url_list_state;
use catalyst::views::components::vendored::sort_header::*;

#[test]
    fn parse_asc() {
        let (c, d) = parse_first_sort(Some("name"));
        assert_eq!(c.as_deref(), Some("name"));
        assert_eq!(d, SortDir::Asc);
    }

    #[test]
    fn parse_desc() {
        let (c, d) = parse_first_sort(Some("-name"));
        assert_eq!(c.as_deref(), Some("name"));
        assert_eq!(d, SortDir::Desc);
    }

    #[test]
    fn parse_empty() {
        let (c, d) = parse_first_sort(None);
        assert!(c.is_none());
        assert_eq!(d, SortDir::None);
    }

    #[test]
    fn cycle_none_to_asc() {
        let next = next_sort_string("col", SortDir::None);
        assert_eq!(next.as_deref(), Some("col"));
    }

    #[test]
    fn cycle_asc_to_desc() {
        let next = next_sort_string("col", SortDir::Asc);
        assert_eq!(next.as_deref(), Some("-col"));
    }

    #[test]
    fn cycle_desc_to_none() {
        let next = next_sort_string("col", SortDir::Desc);
        assert!(next.is_none());
    }
