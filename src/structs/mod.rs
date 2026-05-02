pub mod auth;
pub mod generated;
pub mod leptos;
pub mod list_query;
pub mod services;

#[cfg(not(target_arch = "wasm32"))]
pub mod config;

#[cfg(not(target_arch = "wasm32"))]
pub mod fuses;
#[cfg(not(target_arch = "wasm32"))]
pub mod middleware;
#[cfg(not(target_arch = "wasm32"))]
pub mod ws;

pub use auth::SessionContext;
pub use generated::UserRole;

#[cfg(not(target_arch = "wasm32"))]
pub use auth::{NewSession, Session};

#[cfg(not(target_arch = "wasm32"))]
pub use generated::{
    auth::{AuthResponse, LoginBody, LoginInput, LoginOutput, RegisterBody, RegisterInput, RegisterOutput},
    users::{NewUser, User, UserPublic},
};

pub use list_query::*;
#[cfg(not(target_arch = "wasm32"))]
pub use services::*;
