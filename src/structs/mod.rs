pub mod custom;
pub mod generated;
pub mod icons;
pub mod vendored;

pub use vendored::{auth, list_query};

pub use vendored::auth::SessionContext;
pub use generated::{UserPublic, UserRole};

#[cfg(not(target_arch = "wasm32"))]
pub use vendored::auth::{NewSession, Session};

#[cfg(not(target_arch = "wasm32"))]
pub use generated::{
    auth::{AuthResponse, LoginBody, LoginInput, LoginOutput, RegisterBody, RegisterInput, RegisterOutput},
    users::{NewUser, User},
};

pub use vendored::list_query::*;
#[cfg(not(target_arch = "wasm32"))]
pub use vendored::services::*;
