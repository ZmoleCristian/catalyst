#![recursion_limit = "2048"]

mod bootstrap;
mod database;
mod models;
mod routes;
mod routines;
mod services;
mod structs;
mod views;

pub use bootstrap::cfg;
pub use ctx::Ctx;
pub use services::vendored::{crank, ctx, log as cata_log, meltdown};

#[tokio::main]
async fn main() -> Result<(), meltdown::MeltDown> {
    let ctx = bootstrap::ignite().await?;
    let exts = structs::vendored::middleware::router_extensions::RouterExtensions::new();
    routes::serve(ctx, exts).await
}
