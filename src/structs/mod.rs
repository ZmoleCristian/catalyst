pub mod custom;
pub mod vendored;

pub use vendored::list_query;

pub use custom::auth::{AuthResponse, LoginBody, LoginInput, LoginOutput, RegisterBody, RegisterInput, RegisterOutput};
pub use custom::users::UserPublic;
pub use vendored::auth::SessionContext;
pub use vendored::UserRole;

#[cfg(not(target_arch = "wasm32"))]
pub use vendored::auth::{NewSession, Session};

#[cfg(not(target_arch = "wasm32"))]
pub use custom::users::{User, UserInsertable};

pub use vendored::list_query::*;
#[cfg(not(target_arch = "wasm32"))]
pub use vendored::services::*;
