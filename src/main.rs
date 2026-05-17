#![recursion_limit = "2048"]

mod database;
mod models;
mod routines;
mod routes;
mod services;
mod structs;
mod views;

pub use services::vendored::bootstrap;
pub use services::vendored::crank;
pub use services::vendored::ctx;
pub use services::vendored::log as cata_log;
pub use services::vendored::meltdown;

pub use bootstrap::cfg;
pub use ctx::Ctx;

#[tokio::main]
async fn main() -> Result<(), meltdown::MeltDown> {
    let ctx = bootstrap::ignite().await?;
    let exts = structs::vendored::middleware::router_extensions::RouterExtensions::new();
    routes::serve(ctx, exts).await
}
