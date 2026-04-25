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

// `next_run_after` lives in a follow-up commit; this skeleton only carries types.
