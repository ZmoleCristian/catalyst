use axum::{middleware::from_fn_with_state, Router};

use crate::{
    routes::{
        http::{auth, files, healthz},
        middleware::request_ctx_middleware,
    },
    structs::vendored::middleware::router_extensions::RouterExtensions,
    Ctx,
};

pub fn router(ctx: Ctx, mut exts: RouterExtensions) -> Router {
    let base: Router<Ctx> = auth::router().merge(healthz::router()).merge(files::router());

    let extended = match exts.api_transform.take() {
        Some(transform) => transform(base),
        None => base,
    };

    extended.layer(from_fn_with_state(ctx.clone(), request_ctx_middleware)).with_state(ctx)
}
