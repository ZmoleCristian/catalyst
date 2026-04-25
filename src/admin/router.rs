//! Admin sub-router. Mounted under `/admin/*` by the user's app.
//!
//! Note on state: catalyst's DB pool is a process-wide `OnceLock`, not an
//! axum `State`. The shell therefore returns a stateless `Router` rather
//! than `Router<Pool>` — wiring matches the rest of the codebase.
//! See `database::db` for the pool entry points.
//!
//! The [`AdminConfig`] is attached as an `Extension` so handlers can look up
//! tables by name without an axum-state dependency.

use std::sync::Arc;

use axum::{
    middleware::from_fn,
    routing::{get, post},
    Extension, Router,
};

use crate::{
    admin::{handlers, AdminConfig},
    middleware::auth_middleware::admin_auth_middleware,
};

/// Build the admin sub-router using a caller-supplied [`AdminConfig`]. Mount
/// under `/admin/*` in the user's app, e.g.:
///
/// ```ignore
/// let app = Router::new()
///     .nest("/admin", catalyst::admin::admin_router_with(cfg));
/// ```
///
/// Every route is wrapped in [`admin_auth_middleware`] — non-admin sessions
/// (or unauthenticated requests) get a 401/403 before hitting any handler.
pub fn admin_router_with(config: AdminConfig) -> Router {
    let shared = Arc::new(config);
    Router::new()
        .route("/", get(handlers::index))
        .route("/:table/", get(handlers::list).post(handlers::create))
        .route("/:table/new", get(handlers::new_form))
        .route("/:table/:id", get(handlers::detail))
        .route("/:table/:id/edit", post(handlers::update))
        .route("/:table/:id/delete", post(handlers::delete))
        .layer(Extension(shared))
        .layer(from_fn(admin_auth_middleware))
}

/// Best-effort default constructor — discovers tables from `target/primer/*.json`
/// relative to the current working directory. Falls back to an empty config
/// (the index page renders an empty state) when discovery fails.
pub fn admin_router() -> Router {
    let cfg = AdminConfig::from_primer_ir(".").unwrap_or_default();
    admin_router_with(cfg)
}
