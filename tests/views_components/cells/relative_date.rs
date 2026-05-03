use chrono::{DateTime, Utc};
use leptos::prelude::*;
use stylance::import_crate_style;
use catalyst::views::components::vendored::cells::relative_date::*;
use chrono::TimeZone;

fn now_fixed() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 6, 1, 12, 0, 0).unwrap()
    }

    #[test]
    fn minutes_ago() {
        let value = Utc.with_ymd_and_hms(2026, 6, 1, 11, 55, 0).unwrap();
        assert_eq!(relative_label(&value, &now_fixed()), "5 minutes ago");
    }

    #[test]
    fn in_future() {
        let value = Utc.with_ymd_and_hms(2026, 6, 1, 13, 0, 0).unwrap();
        assert_eq!(relative_label(&value, &now_fixed()), "in 1 hour");
    }

    #[test]
    fn just_now() {
        let value = now_fixed();
        assert_eq!(relative_label(&value, &now_fixed()), "0 seconds ago");
    }

    #[test]
    fn days_ago() {
        let value = Utc.with_ymd_and_hms(2026, 5, 29, 12, 0, 0).unwrap();
        assert_eq!(relative_label(&value, &now_fixed()), "3 days ago");
    }
