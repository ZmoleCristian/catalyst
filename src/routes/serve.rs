#![cfg(not(target_arch = "wasm32"))]

use std::sync::Arc;

use axum::{extract::DefaultBodyLimit, middleware::from_fn, Router};
use leptos::prelude::*;
use tower::ServiceBuilder;
use tower_http::cors::CorsLayer;

use crate::{
    cata_log,
    cfg,
    ctx::Ctx,
    meltdown::{MeltDown, MeltType},
    routes::{http, views_router, ws},
    services::vendored::middleware::{error_handler::error_handling_middleware, trace},
    structs::vendored::middleware::router_extensions::RouterExtensions,
};

pub async fn serve(base_ctx: Ctx, exts: RouterExtensions) -> Result<(), MeltDown> {
    let leptos_conf = leptos::prelude::get_configuration(None).map_err(|e| MeltDown::new(MeltType::ConfigurationError, format!("leptos config: {}", e)))?;
    let leptos_options = leptos_conf.leptos_options;
    let addr = leptos_options.site_addr;

    let app = build_app(base_ctx, leptos_options, exts);

    cata_log!(Info, format!("Server listening on {}", addr));

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app.into_make_service_with_connect_info::<std::net::SocketAddr>()).await?;
    Ok(())
}

fn build_app(base_ctx: Ctx, leptos_options: LeptosOptions, exts: RouterExtensions) -> Router {
    let base = cfg().base_path().to_string();
    let (ctx, ws_router) = match cfg().features.ws {
        true => {
            let registry = ws::Registry::new();
            let ctx = base_ctx.with_relay(Arc::clone(&registry));
            let router = ws::router::router(ctx.clone(), Arc::clone(&registry), &base);
            (ctx, Some(router))
        }
        false => (base_ctx, None),
    };

    let app = Router::new().nest(&format!("{base}/api"), http::router(ctx.clone(), exts));
    let app = match ws_router {
        Some(r) => app.merge(r),
        None => app,
    };
    app.merge(views_router::router(ctx, leptos_options)).layer(
        ServiceBuilder::new()
            .layer(trace::make_trace_layer())
            .layer(CorsLayer::permissive())
            .layer(DefaultBodyLimit::max(16 * 1024 * 1024))
            .layer(from_fn(error_handling_middleware)),
    )
}
