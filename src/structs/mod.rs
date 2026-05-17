pub mod custom;
pub mod vendored;

pub use vendored::{auth, list_query};

pub use vendored::auth::SessionContext;
pub use vendored::{UserPublic, UserRole};

#[cfg(not(target_arch = "wasm32"))]
pub use vendored::auth::{NewSession, Session};

#[cfg(not(target_arch = "wasm32"))]
pub use vendored::{
    auth::{AuthResponse, LoginBody, LoginInput, LoginOutput, RegisterBody, RegisterInput, RegisterOutput},
    users::{User, UserInsertable},
};

pub use vendored::list_query::*;
#[cfg(not(target_arch = "wasm32"))]
pub use vendored::services::*;
