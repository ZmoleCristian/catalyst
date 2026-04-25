//! Schedule kinds and `next_run_at` computation.

use chrono::{DateTime, NaiveTime, Utc};
use std::time::Duration;

/// Schedule kind for a Fuse. Each variant produces a `next_run_at` timestamp
/// when consulted via [`Schedule::next_run_after`].
#[derive(Debug, Clone)]
pub enum Schedule {
    /// Fire every `Duration`. The next run is `now + dur`.
    Every(Duration),

    /// Standard cron expression (e.g. `"0 2 * * *"` = 02:00 daily).
    /// Parsed via the `cron` crate; bad expressions panic at registration time.
    Cron(String),

    /// Daily at a specific wall-clock time. Today's instance if still in the
    /// future; otherwise tomorrow's.
    DailyAt(NaiveTime),
}

impl Schedule {
    /// Convenience constructor for an interval schedule.
    pub fn every(d: Duration) -> Self {
        Schedule::Every(d)
    }

    /// Convenience constructor for a cron schedule.
    pub fn cron(expr: impl Into<String>) -> Self {
        Schedule::Cron(expr.into())
    }

    /// Convenience constructor for a daily-at schedule.
    pub fn at(time: NaiveTime) -> Self {
        Schedule::DailyAt(time)
    }

    /// Returns a stable string spec for persisting in the `schedule_spec`
    /// column. Used for change-detection during registry/DB reconciliation.
    pub fn spec_string(&self) -> String {
        match self {
            Schedule::Every(d) => format!("every:{}s", d.as_secs()),
            Schedule::Cron(expr) => format!("cron:{}", expr),
            Schedule::DailyAt(t) => format!("daily_at:{}", t.format("%H:%M:%S")),
        }
    }

    /// Returns the `schedule_kind` discriminator for the DB column.
    pub fn kind_string(&self) -> &'static str {
        match self {
            Schedule::Every(_) => "interval",
            Schedule::Cron(_) => "cron",
            Schedule::DailyAt(_) => "daily_at",
        }
    }
}

impl Schedule {
    /// Computes the next firing time strictly after `now`.
    ///
    /// - `Every(d)`: `now + d` (saturating).
    /// - `Cron(expr)`: next cron match after `now`. Falls back to `now + 60s`
    ///   if the parsed expression yields no upcoming match (degenerate
    ///   schedules like cron with all impossible fields).
    /// - `DailyAt(t)`: today at `t` if still future, else tomorrow at `t`.
    ///
    /// Panics if a `Cron` schedule's expression fails to parse — fuses are
    /// validated at registration, not at runtime, so a bad expression here
    /// indicates a programmer error.
    pub fn next_run_after(&self, now: DateTime<Utc>) -> DateTime<Utc> {
        match self {
            Schedule::Every(d) => {
                let delta = chrono::Duration::from_std(*d)
                    .unwrap_or_else(|_| chrono::Duration::seconds(i64::MAX));
                now.checked_add_signed(delta).unwrap_or(now)
            }
            Schedule::Cron(expr) => {
                let parsed: cron::Schedule = expr
                    .parse()
                    .unwrap_or_else(|e| panic!("invalid cron expression {:?}: {}", expr, e));
                parsed
                    .after(&now)
                    .next()
                    .unwrap_or_else(|| now + chrono::Duration::seconds(60))
            }
            Schedule::DailyAt(t) => {
                let today = now
                    .date_naive()
                    .and_time(*t)
                    .and_utc();
                if today > now {
                    today
                } else {
                    today + chrono::Duration::days(1)
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{NaiveDate, TimeZone};

    fn at(y: i32, m: u32, d: u32, h: u32, mi: u32, s: u32) -> DateTime<Utc> {
        Utc.from_utc_datetime(
            &NaiveDate::from_ymd_opt(y, m, d)
                .unwrap()
                .and_hms_opt(h, mi, s)
                .unwrap(),
        )
    }

    #[test]
    fn every_adds_duration() {
        let now = at(2026, 4, 25, 12, 0, 0);
        let next = Schedule::Every(Duration::from_secs(300)).next_run_after(now);
        assert_eq!(next, at(2026, 4, 25, 12, 5, 0));
    }

    #[test]
    fn cron_picks_next_match() {
        // "at 02:00 every day" — 6 fields: sec min hour dom mon dow
        let now = at(2026, 4, 25, 12, 0, 0);
        let next = Schedule::Cron("0 0 2 * * *".to_string()).next_run_after(now);
        assert_eq!(next, at(2026, 4, 26, 2, 0, 0));
    }

    #[test]
    fn daily_at_picks_today_or_tomorrow() {
        let morning = at(2026, 4, 25, 8, 0, 0);
        let target = NaiveTime::from_hms_opt(9, 0, 0).unwrap();
        // Today's 09:00 is still ahead.
        let next = Schedule::DailyAt(target).next_run_after(morning);
        assert_eq!(next, at(2026, 4, 25, 9, 0, 0));

        let evening = at(2026, 4, 25, 21, 0, 0);
        // Today's 09:00 has passed → tomorrow.
        let next = Schedule::DailyAt(target).next_run_after(evening);
        assert_eq!(next, at(2026, 4, 26, 9, 0, 0));
    }
}
