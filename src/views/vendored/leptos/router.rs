#![cfg(not(target_arch = "wasm32"))]

use axum::Router;
use leptos::prelude::*;
use leptos_axum::{file_and_error_handler, generate_route_list, LeptosRoutes};

use crate::{
    ctx::Ctx,
    views::vendored::leptos::{
        app::{shell, App},
        ssr_ctx::resolve_request_ctx,
    },
};

pub fn router(ctx: Ctx, leptos_options: LeptosOptions) -> Router {
    let routes = generate_route_list(App);
    let opts_for_leptos = leptos_options.clone();
    let ctx_for_leptos = ctx.clone();

    let with_state: Router<LeptosOptions> = Router::new()
        .leptos_routes_with_context(
            &leptos_options,
            routes,
            move || leptos::context::provide_context::<Ctx>(resolve_request_ctx(&ctx_for_leptos)),
            move || shell(opts_for_leptos.clone()),
        )
        .fallback(file_and_error_handler::<LeptosOptions, _>(shell));

    with_state.with_state(leptos_options)
}
