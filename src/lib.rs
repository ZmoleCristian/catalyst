#![recursion_limit = "2048"]

pub mod structs;
pub mod routes;
pub mod services;
pub mod views;

#[cfg(not(target_arch = "wasm32"))]
pub mod database;

#[cfg(not(target_arch = "wasm32"))]
pub mod models;

#[cfg(not(target_arch = "wasm32"))]
pub mod routines;

pub use services::vendored::bootstrap;
pub use services::vendored::log as cata_log;
pub use services::vendored::meltdown;
pub use bootstrap::cfg;

#[cfg(not(target_arch = "wasm32"))]
pub use services::vendored::crank;

#[cfg(not(target_arch = "wasm32"))]
pub use services::vendored::ctx;

#[cfg(not(target_arch = "wasm32"))]
pub use bootstrap::ignite;

#[cfg(not(target_arch = "wasm32"))]
pub use ctx::Ctx;
