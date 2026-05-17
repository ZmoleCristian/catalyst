pub mod auth;
pub mod config;
pub mod icons;
pub mod meltdown;
pub mod user;
pub mod vendored;

pub use vendored::list_query;

pub use auth::{AuthResponse, LoginBody, LoginInput, LoginOutput, RegisterBody, RegisterInput, RegisterOutput};
pub use user::UserPublic;
pub use vendored::auth::SessionContext;
pub use vendored::UserRole;

#[cfg(not(target_arch = "wasm32"))]
pub use vendored::auth::{NewSession, Session};

#[cfg(not(target_arch = "wasm32"))]
pub use user::{User, UserInsertable};

pub use vendored::list_query::*;
#[cfg(not(target_arch = "wasm32"))]
pub use vendored::services::*;
