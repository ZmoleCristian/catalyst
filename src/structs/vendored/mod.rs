pub mod auth;
pub mod config;
pub mod enum_options;
pub mod leptos;
pub mod list_query;
pub mod services;
pub mod validators;
pub mod views;

#[cfg(not(target_arch = "wasm32"))]
pub mod files;
#[cfg(not(target_arch = "wasm32"))]
pub mod fuses;
#[cfg(not(target_arch = "wasm32"))]
pub mod middleware;
#[cfg(not(target_arch = "wasm32"))]
pub mod ws;
