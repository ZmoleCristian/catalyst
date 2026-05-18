use serde::{Deserialize, Serialize};

use crate::structs::vendored::auth::SessionContext;

#[derive(Clone, Serialize, Deserialize)]
pub struct LoginInput {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LoginBody {
    pub email: String,
    pub password: String,
}

pub struct LoginOutput {
    pub token: String,
    pub session: SessionContext,
}
