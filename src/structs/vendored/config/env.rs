use std::str::FromStr;

use crate::meltdown::*;

pub fn env_parse_required<T>(key: &str) -> Result<T, MeltDown>
where
    T: FromStr,
    T::Err: std::fmt::Display,
{
    let raw = match std::env::var(key) {
        Ok(v) => v,
        Err(e) => return Err(MeltDown::new(MeltType::EnvironmentError, format!("required env var {} not set: {}", key, e))),
    };
    match raw.parse::<T>() {
        Ok(v) => Ok(v),
        Err(e) => Err(MeltDown::new(MeltType::EnvironmentError, format!("env var {} parse failed: {}", key, e))),
    }
}
