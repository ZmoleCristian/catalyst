#![recursion_limit = "2048"]

mod bootstrap;
mod cata_log;
mod crank;
mod ctx;
mod database;
mod flows;
mod meltdown;
mod models;
mod routines;
mod services;
mod structs;
mod transport;
mod views;

pub use bootstrap::cfg;
pub use ctx::Ctx;

#[tokio::main]
async fn main() -> Result<(), meltdown::MeltDown> {
    let ctx = bootstrap::ignite().await?;
    transport::serve(ctx).await
}
