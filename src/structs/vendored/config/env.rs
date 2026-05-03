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

pub fn env_parse_or<T>(key: &str, default: T) -> Result<T, MeltDown>
where
    T: FromStr,
    T::Err: std::fmt::Display,
{
    let raw = match std::env::var(key) {
        Ok(v) => v,
        Err(std::env::VarError::NotPresent) => return Ok(default),
        Err(other) => return Err(MeltDown::new(MeltType::EnvironmentError, format!("env var {} read failed: {}", key, other))),
    };
    raw.parse::<T>().map_err(|e| MeltDown::new(MeltType::EnvironmentError, format!("env var {} parse failed: {}", key, e)))
}

pub fn env_bool_or(key: &str, default: bool) -> Result<bool, MeltDown> {
    let raw = match std::env::var(key) {
        Ok(v) => v,
        Err(std::env::VarError::NotPresent) => return Ok(default),
        Err(other) => return Err(MeltDown::new(MeltType::EnvironmentError, format!("env var {} read failed: {}", key, other))),
    };
    match raw.to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "on" => Ok(true),
        "false" | "0" | "no" | "off" => Ok(false),
        other => Err(MeltDown::new(MeltType::ConfigurationError, format!("env var {} must be true/false, got `{}`", key, other))),
    }
}
