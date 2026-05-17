#![recursion_limit = "2048"]

mod bootstrap;
mod cata_log;
mod crank;
mod ctx;
mod database;
mod meltdown;
mod models;
mod routines;
mod services;
mod structs;
mod routes;
mod views;

pub use bootstrap::cfg;
pub use ctx::Ctx;

#[tokio::main]
async fn main() -> Result<(), meltdown::MeltDown> {
    let ctx = bootstrap::ignite().await?;
    let exts = structs::vendored::middleware::router_extensions::RouterExtensions::new();
    routes::serve(ctx, exts).await
}
