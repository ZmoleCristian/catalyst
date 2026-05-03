use leptos::prelude::*;
use stylance::import_crate_style;
use catalyst::views::components::vendored::cells::number::*;

#[test]
    fn thousands_separator() {
        assert_eq!(format_number(1234567.89, 2, true), "1,234,567.89");
    }

    #[test]
    fn no_thousands_separator() {
        assert_eq!(format_number(1234.5, 1, false), "1234.5");
    }

    #[test]
    fn negative_value() {
        assert_eq!(format_number(-9876.0, 0, true), "-9,876");
    }
