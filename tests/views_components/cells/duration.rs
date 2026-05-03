use leptos::prelude::*;
use stylance::import_crate_style;
use catalyst::views::components::vendored::cells::duration::*;

#[test]
    fn seconds_only() {
        assert_eq!(humanize_ms(45_000), "45s");
    }

    #[test]
    fn minutes_and_seconds() {
        assert_eq!(humanize_ms(135_000), "2m 15s");
    }

    #[test]
    fn hours_and_minutes() {
        assert_eq!(humanize_ms(8_100_000), "2h 15m");
    }

    #[test]
    fn days_and_hours() {
        assert_eq!(humanize_ms(90_000_000), "1d 1h");
    }

    #[test]
    fn days_only() {
        assert_eq!(humanize_ms(3 * 86400 * 1000), "3d");
    }

    #[test]
    fn zero_ms() {
        assert_eq!(humanize_ms(0), "0s");
    }
