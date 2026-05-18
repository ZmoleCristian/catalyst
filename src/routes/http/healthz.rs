use std::time::Duration;

use axum::{
    extract::Extension,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
    Router,
};
use tokio::time::timeout;

use crate::{bootstrap::cfg, cata_log, meltdown::MeltDown, Ctx};

pub fn router() -> Router<Ctx> {
    Router::new().route("/healthz", get(handler))
}

async fn handler(Extension(ctx): Extension<Ctx>) -> Response {
    let pool_timeout = Duration::from_millis(cfg().health.pool_timeout_ms);
    match timeout(pool_timeout, ctx.conn()).await {
        Ok(Ok(conn)) => {
            drop(conn);
            (StatusCode::OK, "ok").into_response()
        }
        Ok(Err(e)) => {
            cata_log!(Warning, format!("healthz pool acquire failed: {}", e));
            e.into_response()
        }
        Err(elapsed) => {
            cata_log!(Warning, format!("healthz pool acquire timed out: {}", elapsed));
            MeltDown::db_connection(format!("pool acquire timed out after {}ms", cfg().health.pool_timeout_ms)).into_response()
        }
    }
}
