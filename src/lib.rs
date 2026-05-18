#![recursion_limit = "2048"]

pub mod bootstrap;
pub mod routes;
pub mod services;
pub mod structs;
pub mod views;

#[cfg(not(target_arch = "wasm32"))]
pub mod database;

#[cfg(not(target_arch = "wasm32"))]
pub mod models;

#[cfg(not(target_arch = "wasm32"))]
pub mod routines;

pub use bootstrap::cfg;
#[cfg(not(target_arch = "wasm32"))]
pub use bootstrap::ignite;
#[cfg(not(target_arch = "wasm32"))]
pub use ctx::Ctx;
#[cfg(not(target_arch = "wasm32"))]
pub use services::vendored::crank;
#[cfg(not(target_arch = "wasm32"))]
pub use services::vendored::ctx;
pub use services::vendored::{log as cata_log, meltdown};
