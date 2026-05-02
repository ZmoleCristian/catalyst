pub mod custom;
pub mod generated;
pub mod vendored;

pub use vendored::auth::SessionContext;
pub use generated::UserRole;

#[cfg(not(target_arch = "wasm32"))]
pub use vendored::auth::{NewSession, Session};

#[cfg(not(target_arch = "wasm32"))]
pub use generated::{
    auth::{AuthResponse, LoginBody, LoginInput, LoginOutput, RegisterBody, RegisterInput, RegisterOutput},
    users::{NewUser, User, UserPublic},
};

pub use vendored::list_query::*;
#[cfg(not(target_arch = "wasm32"))]
pub use vendored::services::*;
