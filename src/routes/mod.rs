#[cfg(not(target_arch = "wasm32"))]
pub mod http;

#[cfg(not(target_arch = "wasm32"))]
pub mod middleware;

#[cfg(not(target_arch = "wasm32"))]
pub mod serve;

#[cfg(not(target_arch = "wasm32"))]
pub mod ws;

#[cfg(not(target_arch = "wasm32"))]
pub use serve::serve;
