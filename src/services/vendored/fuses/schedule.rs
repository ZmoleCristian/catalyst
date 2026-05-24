use std::time::Duration;

use chrono::{DateTime, NaiveTime, Utc};

use crate::{
    cata_log,
    meltdown::{MeltDown, MeltType},
    structs::vendored::fuses::schedule::Schedule,
};

impl Schedule {
    pub fn every(d: Duration) -> Self {
        Schedule::Every(d)
    }

    pub fn cron(expr: impl Into<String>) -> Self {
        Schedule::Cron(expr.into())
    }

    pub fn at(time: NaiveTime) -> Self {
        Schedule::DailyAt(time)
    }

    pub fn spec_string(&self) -> String {
        match self {
            Schedule::Every(d) => format!("every:{}s", d.as_secs()),
            Schedule::Cron(expr) => format!("cron:{}", expr),
            Schedule::DailyAt(t) => format!("daily_at:{}", t.format("%H:%M:%S")),
        }
    }

    pub fn kind_string(&self) -> &'static str {
        match self {
            Schedule::Every(_) => "interval",
            Schedule::Cron(_) => "cron",
            Schedule::DailyAt(_) => "daily_at",
        }
    }
}

pub fn schedule_from_row(kind: &str, spec: &str) -> Result<Schedule, MeltDown> {
    match kind {
        "interval" => {
            let stripped = spec
                .strip_prefix("every:")
                .ok_or_else(|| MeltDown::new(MeltType::BadRequest, format!("schedule interval missing 'every:' prefix: {:?}", spec)))?
                .strip_suffix('s')
                .ok_or_else(|| MeltDown::new(MeltType::BadRequest, format!("schedule interval missing 's' suffix: {:?}", spec)))?;
            let secs: u64 = stripped.parse().map_err(|e| MeltDown::new(MeltType::BadRequest, format!("schedule interval parse '{}': {}", stripped, e)))?;
            Ok(Schedule::Every(Duration::from_secs(secs)))
        }
        "cron" => {
            let expr = spec
                .strip_prefix("cron:")
                .ok_or_else(|| MeltDown::new(MeltType::BadRequest, format!("schedule cron missing 'cron:' prefix: {:?}", spec)))?;
            Ok(Schedule::Cron(expr.to_string()))
        }
        "daily_at" => {
            let raw = spec
                .strip_prefix("daily_at:")
                .ok_or_else(|| MeltDown::new(MeltType::BadRequest, format!("schedule daily_at missing prefix: {:?}", spec)))?;
            let t = NaiveTime::parse_from_str(raw, "%H:%M:%S").map_err(|e| MeltDown::new(MeltType::BadRequest, format!("schedule daily_at parse '{}': {}", raw, e)))?;
            Ok(Schedule::DailyAt(t))
        }
        other => Err(MeltDown::new(MeltType::BadRequest, format!("schedule_from_row: unknown kind '{}'", other))),
    }
}

impl Schedule {
    pub fn next_run_after(&self, now_unix: i64) -> i64 {
        let now = match DateTime::<Utc>::from_timestamp(now_unix, 0) {
            Some(dt) => dt,
            None => return now_unix,
        };
        let next_dt: DateTime<Utc> = match self {
            Schedule::Every(d) => {
                let delta = match chrono::Duration::from_std(*d) {
                    Ok(dur) => dur,
                    Err(e) => {
                        cata_log!(Warning, format!("Schedule::Every duration overflow: {}", e));
                        chrono::Duration::seconds(i64::MAX)
                    }
                };
                let Some(result) = now.checked_add_signed(delta) else {
                    return now_unix;
                };
                result
            }
            Schedule::Cron(expr) => {
                let parsed: cron::Schedule = match expr.parse() {
                    Ok(p) => p,
                    Err(e) => panic!("invalid cron expression {:?}: {}", expr, e),
                };
                let Some(next) = parsed.after(&now).next() else {
                    return now_unix + 60;
                };
                next
            }
            Schedule::DailyAt(t) => {
                let today = now.date_naive().and_time(*t).and_utc();
                if today > now {
                    today
                } else {
                    today + chrono::Duration::days(1)
                }
            }
        };
        next_dt.timestamp()
    }
}
