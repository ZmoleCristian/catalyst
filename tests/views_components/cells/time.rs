use chrono::{DateTime, Timelike, Utc};
use leptos::prelude::*;
use stylance::import_crate_style;
use catalyst::views::components::vendored::cells::time::*;
use chrono::TimeZone;

#[test]
    fn time_format() {
        let dt = Utc.with_ymd_and_hms(2026, 3, 7, 14, 5, 9).unwrap();
        let s = format!("{:02}:{:02}:{:02}", dt.hour(), dt.minute(), dt.second());
        assert_eq!(s, "14:05:09");
    }
