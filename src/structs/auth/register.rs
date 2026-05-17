use serde::{Deserialize, Serialize};

use crate::structs::{vendored::auth::SessionContext, UserPublic};

#[derive(Clone, Serialize, Deserialize)]
pub struct RegisterInput {
    pub email: String,
    pub password: String,
    pub first_name: String,
    pub last_name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RegisterBody {
    pub email: String,
    pub password: String,
    pub first_name: String,
    pub last_name: String,
}

pub struct RegisterOutput {
    pub token: String,
    pub user: UserPublic,
    pub session: SessionContext,
}
