pub mod auth;
pub mod config;
pub mod icons;
pub mod meltdown;
pub mod user;
pub mod vendored;

pub use auth::{AuthResponse, LoginBody, LoginInput, LoginOutput, RegisterBody, RegisterInput, RegisterOutput};
pub use user::UserPublic;
#[cfg(not(target_arch = "wasm32"))]
pub use user::{User, UserInsertable};
#[cfg(not(target_arch = "wasm32"))]
pub use vendored::auth::{NewSession, Session};
#[cfg(not(target_arch = "wasm32"))]
pub use vendored::services::*;
pub use vendored::{auth::SessionContext, list_query, list_query::*, UserRole};
