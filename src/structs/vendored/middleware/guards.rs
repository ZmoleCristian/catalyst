use crate::structs::vendored::auth::SessionContext;

pub struct AdminGuard(pub SessionContext);
pub struct UserGuard(pub SessionContext);
pub struct Referer(pub String);
