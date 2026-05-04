pub mod data;
pub mod routes;

#[cfg(target_arch = "wasm32")]
pub mod api_client;

#[cfg(target_arch = "wasm32")]
pub mod client;
