use axum::{extract::DefaultBodyLimit, middleware::from_fn, Router};
use std::net::SocketAddr;
use tower::ServiceBuilder;
use tower_http::{cors::CorsLayer, services::ServeDir, trace::TraceLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod bootstrap;
mod database;
mod meltdown;
mod middleware;
mod models;
mod routes;
mod services;
mod structs;

mod logger;

use bootstrap::bootstrap;
use middleware::*;
use routes::*;

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "catalyst=debug,tower_http=debug,axum::rejection=trace".into()))
        .with(tracing_subscriber::fmt::layer())
        .init();

    bootstrap().await;
    cata_log!(Info, "Starting Axum server...");

    let app = create_app().await;

    let addr = SocketAddr::from(([0, 0, 0, 0], 8000));
    cata_log!(Info, format!("Server listening on {}", addr));

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn create_app() -> Router {
    let api_routes = Router::new()
        .merge(auth::routes())         // Authentication endpoints
        .merge(home::routes())         // Health/welcome endpoints  
        .merge(user_api::routes())     // User management APIs
        .merge(protected::routes())    // Protected user/admin endpoints
        .merge(error_demo::routes());  // Error demo endpoints

    let mut app = Router::new()
        .nest("", api_routes)
        .nest_service("/static", ServeDir::new("public/static"))
        .fallback_service(ServeDir::new("public").append_index_html_on_directories(true));

    app = app.layer(
        ServiceBuilder::new()
            .layer(TraceLayer::new_for_http())
            .layer(CorsLayer::permissive())
            .layer(DefaultBodyLimit::max(1024 * 1024))
            .layer(from_fn(error_handling_middleware))
            .layer(from_fn(api_logger_middleware))
            .layer(from_fn(spark_logging_middleware)),
    );

    cata_log!(Info, "Development mode: cache control disabled");

    app
}
