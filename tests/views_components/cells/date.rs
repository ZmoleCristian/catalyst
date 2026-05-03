use chrono::{DateTime, Datelike, Timelike, Utc};
use leptos::prelude::*;
use stylance::import_crate_style;
use catalyst::views::components::vendored::cells::date::*;
use chrono::TimeZone;

fn sample() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 1, 15, 9, 30, 0).unwrap()
    }

    #[test]
    fn short_format() {
        assert_eq!(format_date(&sample(), DateFormat::Short), "2026-01-15");
    }

    #[test]
    fn long_format() {
        assert_eq!(format_date(&sample(), DateFormat::Long), "Thu, Jan 15 2026");
    }

    #[test]
    fn time_format() {
        assert_eq!(format_date(&sample(), DateFormat::Time), "09:30");
    }
