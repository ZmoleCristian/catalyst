use axum::{middleware::from_fn_with_state, Router};

use crate::structs::vendored::middleware::router_extensions::RouterExtensions;
use crate::routes::http::vendored::middleware::auth::request_ctx_middleware;
use crate::Ctx;

pub fn router(ctx: Ctx, mut exts: RouterExtensions) -> Router {
    let base: Router<Ctx> = crate::routes::http::vendored::auth::router()
        .merge(crate::routes::http::vendored::healthz::router())
        .merge(crate::routes::http::vendored::files::router())
        .merge(crate::routes::http::vendored::router::router());

    let extended = match exts.api_transform.take() {
        Some(transform) => transform(base),
        None => base,
    };

    extended.layer(from_fn_with_state(ctx.clone(), request_ctx_middleware)).with_state(ctx)
}
