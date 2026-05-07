use axum::{middleware::from_fn_with_state, Router};

use crate::structs::vendored::middleware::router_extensions::RouterExtensions;
use crate::transport::http::vendored::middleware::auth::request_ctx_middleware;
use crate::Ctx;

pub fn router(ctx: Ctx, mut exts: RouterExtensions) -> Router {
    let base: Router<Ctx> = crate::transport::http::generated::auth::router()
        .merge(crate::transport::http::vendored::healthz::router())
        .merge(crate::transport::http::vendored::files::router())
        .merge(crate::transport::http::generated::router());

    let extended = match exts.api_transform.take() {
        Some(transform) => transform(base),
        None => base,
    };

    extended.layer(from_fn_with_state(ctx.clone(), request_ctx_middleware)).with_state(ctx)
}
