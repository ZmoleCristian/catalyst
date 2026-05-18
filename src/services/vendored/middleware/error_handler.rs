use std::time::Instant;

use axum::{extract::Request, http::HeaderValue, middleware::Next, response::Response};
use uuid::Uuid;

use crate::cata_log;

pub async fn error_handling_middleware(request: Request, next: Next) -> Response {
    let start = Instant::now();
    let request_id = Uuid::new_v4().to_string();

    let mut response = next.run(request).await;

    let headers = response.headers_mut();
    match HeaderValue::from_str(&request_id) {
        Ok(val) => {
            headers.insert("X-Request-ID", val);
        }
        Err(e) => {
            cata_log!(Debug, format!("Failed to parse request_id as HeaderValue: {}", e));
        }
    }
    match HeaderValue::from_str(&format!("{}ms", start.elapsed().as_millis())) {
        Ok(val) => {
            headers.insert("X-Response-Time", val);
        }
        Err(e) => {
            cata_log!(Debug, format!("Failed to parse response time as HeaderValue: {}", e));
        }
    }

    let status = response.status();
    let duration = start.elapsed();

    match status.as_u16() {
        200..=299 => cata_log!(Info, format!("{} - {}ms", status, duration.as_millis())),
        400..=499 => cata_log!(Warning, format!("{} - {}ms", status, duration.as_millis())),
        500..=599 => cata_log!(Error, format!("{} - {}ms", status, duration.as_millis())),
        other => cata_log!(Debug, format!("{} - {}ms", other, duration.as_millis())),
    }

    response
}
