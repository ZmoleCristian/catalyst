#![cfg(not(target_arch = "wasm32"))]

use axum::{
    body::Body,
    extract::State,
    http::{header::ACCEPT_ENCODING, HeaderMap, Request, StatusCode, Uri},
    response::{IntoResponse, Response},
    Router,
};
use leptos::prelude::*;
use leptos_axum::{file_and_error_handler, generate_route_list, LeptosRoutes};
use tower::ServiceExt;
use tower_http::services::ServeDir;

use crate::{
    cata_log, cfg,
    ctx::Ctx,
    meltdown::{MeltDown, MeltType},
    routes::ssr_ctx::resolve_request_ctx,
    views::app::{shell, App},
};

pub fn router(ctx: Ctx, leptos_options: LeptosOptions) -> Router {
    let routes = generate_route_list(App);
    let opts_for_leptos = leptos_options.clone();
    let ctx_for_leptos = ctx.clone();

    let with_state: Router<LeptosOptions> = Router::new()
        .leptos_routes_with_context(
            &leptos_options,
            routes,
            move || {
                leptos::context::provide_context::<Ctx>(resolve_request_ctx(&ctx_for_leptos));
                install_base_redirect();
            },
            move || shell(opts_for_leptos.clone()),
        )
        .fallback(base_aware_file_handler);

    with_state.with_state(leptos_options)
}

fn install_base_redirect() {
    let base = cfg().base_path().to_string();
    if base.is_empty() {
        return;
    }
    leptos_router::components::provide_server_redirect(move |path: &str| {
        let target = match path.starts_with(base.as_str()) {
            true => path.to_string(),
            false => format!("{base}{path}"),
        };
        leptos_axum::redirect(target.as_str());
    });
}

async fn base_aware_file_handler(uri: Uri, State(options): State<LeptosOptions>, req: Request<Body>) -> Response {
    let base = cfg().base_path().to_string();
    let path = uri.path().to_string();

    if !base.is_empty() {
        match static_under_base(&base, &uri, &options.site_root, req.headers()).await {
            Ok(Some(file)) => return file,
            Ok(None) => (),
            Err(error) => cata_log!(Warning, format!("base-path static serve failed: {}", error)),
        }
    }

    let handler = file_and_error_handler::<LeptosOptions, _>(shell);
    let mut response = handler(uri, State(options), req).await;
    if !base.is_empty() && (path == base || path == format!("{base}/")) {
        *response.status_mut() = StatusCode::OK;
    }
    response
}

async fn static_under_base(base: &str, uri: &Uri, site_root: &str, headers: &HeaderMap) -> Result<Option<Response>, MeltDown> {
    let rest = match uri.path().strip_prefix(base) {
        Some("") => return Ok(None),
        Some(rest) => rest.to_string(),
        None => return Ok(None),
    };
    serve_static(&rest, uri.query(), site_root, headers).await
}

async fn serve_static(path: &str, query: Option<&str>, site_root: &str, headers: &HeaderMap) -> Result<Option<Response>, MeltDown> {
    let target = match query {
        Some(q) => format!("{path}?{q}"),
        None => path.to_string(),
    };
    let uri = target
        .parse::<Uri>()
        .map_err(|error| MeltDown::new(MeltType::ExternalServiceError, format!("static uri parse {}: {}", target, error)))?;
    let mut builder = Request::builder().uri(uri);
    match headers.get(ACCEPT_ENCODING) {
        Some(value) => builder = builder.header(ACCEPT_ENCODING, value.clone()),
        None => (),
    }
    let request = builder
        .body(Body::empty())
        .map_err(|error| MeltDown::new(MeltType::ExternalServiceError, format!("static request build: {}", error)))?;
    let service = ServeDir::new(site_root).precompressed_gzip().precompressed_br();
    let response = match service.oneshot(request).await {
        Ok(res) => res,
        Err(error) => return Err(MeltDown::new(MeltType::ExternalServiceError, format!("static serve dir: {:?}", error))),
    };
    match response.status() == StatusCode::OK {
        true => Ok(Some(response.into_response())),
        false => Ok(None),
    }
}
