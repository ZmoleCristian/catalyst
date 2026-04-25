// Tower request span middleware and /healthz route helpers.
//
// All items in this module are library helpers — Catalyst does not own a
// router. The user merges `healthz_route()` into their Axum router.
//
// Catalyst is a library — it does not own a router. The user composes
// `make_trace_layer()` into their Axum `ServiceBuilder` alongside their
// other middleware layers.
//
// Usage:
// ```rust,ignore
// use catalyst::observability::make_trace_layer;
//
// let app = Router::new()
//     /* ... routes ... */
//     .layer(
//         ServiceBuilder::new()
//             .layer(make_trace_layer())
//             // other layers
//     );
// ```
//
// Span fields emitted per request:
// - `request_id` — UUIDv4, generated per request
// - `method`     — HTTP method (GET, POST, …)
// - `uri`        — full request URI
// - `status`     — HTTP status code (filled on response)
// - `latency_ms` — request duration in milliseconds

use std::time::Duration;

use axum::{
    http::{HeaderName, HeaderValue, Request},
    routing::get,
    Router,
};
use tower_http::trace::{MakeSpan, OnResponse, TraceLayer};
use tracing::Span;
use uuid::Uuid;

/// Builds a configured [`TraceLayer`] that emits a structured span per HTTP
/// request. Attach this to your Axum router via [`tower::ServiceBuilder`].
///
/// Each span carries: `request_id`, `method`, `uri`, `status`, `latency_ms`.
/// All `cata_log!` calls inside a handler inherit these fields automatically
/// because they run inside the active span.
pub fn make_trace_layer() -> TraceLayer<
    tower_http::classify::SharedClassifier<tower_http::classify::ServerErrorsAsFailures>,
    CatalystMakeSpan,
    (),
    CatalystOnResponse,
> {
    TraceLayer::new_for_http()
        .make_span_with(CatalystMakeSpan)
        .on_response(CatalystOnResponse)
        .on_request(())
}

/// Injects a `request_id` header into the request before building the span,
/// then builds a tracing span carrying the key request fields.
#[derive(Clone)]
pub struct CatalystMakeSpan;

impl<B> MakeSpan<B> for CatalystMakeSpan {
    fn make_span(&mut self, request: &Request<B>) -> Span {
        let request_id = Uuid::new_v4().to_string();
        let method = request.method().as_str();
        let uri = request.uri().to_string();

        tracing::info_span!(
            "request",
            request_id = %request_id,
            method     = %method,
            uri        = %uri,
            status     = tracing::field::Empty,
            latency_ms = tracing::field::Empty,
        )
    }
}

/// Records `status` and `latency_ms` on the span once the response is ready.
#[derive(Clone)]
pub struct CatalystOnResponse;

impl<B> OnResponse<B> for CatalystOnResponse {
    fn on_response(self, response: &axum::http::Response<B>, latency: Duration, span: &Span) {
        span.record("status", response.status().as_u16());
        span.record("latency_ms", latency.as_millis() as u64);
    }
}

/// Returns the canonical `X-Request-ID` header name used by Catalyst.
pub fn request_id_header() -> HeaderName {
    HeaderName::from_static("x-request-id")
}

/// Creates a `X-Request-ID` header value from a UUID string.
///
/// Returns `None` if the string is not a valid header value (should not
/// happen with a UUID, but avoids an unwrap in caller code).
pub fn request_id_header_value(id: &str) -> Option<HeaderValue> {
    HeaderValue::from_str(id).ok()
}

// ── /healthz ─────────────────────────────────────────────────────────────────

/// Returns a `Router` that mounts `GET /healthz`.
///
/// Merge this into your app router (before auth middleware):
///
/// ```rust,ignore
/// use catalyst::observability::healthz_route;
///
/// let app = Router::new()
///     .merge(healthz_route())
///     /* ... other routes ... */
///     .layer(auth_layer);
/// ```
///
/// Response:
/// - `200 OK` with plain-text body `"ok"` when a DB pool connection is
///   successfully acquired within 500 ms.
/// - `503 Service Unavailable` with `MeltDown` JSON when the pool is
///   unavailable or the acquire times out.
pub fn healthz_route() -> Router {
    Router::new().route("/healthz", get(healthz_handler))
}

async fn healthz_handler() -> axum::response::Response {
    use axum::{
        http::StatusCode,
        response::IntoResponse,
    };
    use tokio::time::timeout;

    const POOL_TIMEOUT: Duration = Duration::from_millis(500);

    let result = timeout(POOL_TIMEOUT, crate::database::db::acquire_conn()).await;

    match result {
        Ok(Ok(_conn)) => (StatusCode::OK, "ok").into_response(),
        Ok(Err(meltdown)) => meltdown.into_response(),
        Err(_elapsed) => {
            crate::meltdown::MeltDown::db_connection("pool acquire timed out after 500ms")
                .into_response()
        }
    }
}
