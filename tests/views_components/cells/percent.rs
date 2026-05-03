use leptos::prelude::*;
use stylance::import_crate_style;
use catalyst::views::components::vendored::cells::percent::*;

#[test]
    fn percent_format() {
        let val = 99.9_f64;
        let s = format!("{:.1}%", val);
        assert_eq!(s, "99.9%");
    }
