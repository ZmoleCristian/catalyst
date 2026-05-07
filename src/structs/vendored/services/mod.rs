#[cfg(not(target_arch = "wasm32"))]
pub mod email;
#[cfg(not(target_arch = "wasm32"))]
pub mod file_processor;
#[cfg(not(target_arch = "wasm32"))]
pub mod rate_limit;
#[cfg(not(target_arch = "wasm32"))]
pub mod storage;

#[cfg(not(target_arch = "wasm32"))]
pub use email::*;
#[cfg(not(target_arch = "wasm32"))]
pub use rate_limit::*;
#[cfg(not(target_arch = "wasm32"))]
pub use storage::*;
