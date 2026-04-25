//! Admin sub-router. Mounted under `/admin/*` by the user's app.
//!
//! Note on state: catalyst's DB pool is a process-wide `OnceLock`, not an
//! axum `State`. The shell therefore returns a stateless `Router` rather
//! than `Router<Pool>` — wiring matches the rest of the codebase.
//! See `database::db` for the pool entry points.

use axum::Router;

/// Build the admin sub-router. Mount under `/admin/*` in the user's app, e.g.:
///
/// ```ignore
/// let app = Router::new()
///     .nest("/admin", catalyst::admin::admin_router());
/// ```
///
/// Routes inside are admin-only; auth is enforced by middleware applied here.
pub fn admin_router() -> Router {
    // Routes + auth middleware are added in subsequent commits.
    Router::new()
}
