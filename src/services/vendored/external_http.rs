use std::time::Duration;

use reqwest::Response;

use crate::meltdown::{MeltDown, MeltType};

pub fn parse_retry_after(response: &Response) -> Result<Duration, MeltDown> {
    let header = response
        .headers()
        .get("Retry-After")
        .ok_or_else(|| MeltDown::new(MeltType::NotFound, "Retry-After header absent"))?;
    let s = header
        .to_str()
        .map_err(|e| MeltDown::new(MeltType::ExternalServiceError, format!("Retry-After header not utf-8: {}", e)))?;
    let secs = s
        .trim()
        .parse::<u64>()
        .map_err(|e| MeltDown::new(MeltType::ExternalServiceError, format!("Retry-After parse failed for value '{}': {} (HTTP-date format not supported)", s, e)))?;
    Ok(Duration::from_secs(secs))
}
