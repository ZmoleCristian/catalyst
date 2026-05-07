use serde::Deserialize;

use crate::structs::{vendored::auth::SessionContext, UserPublic};

#[derive(Clone)]
pub struct RegisterInput {
    pub email: String,
    pub password: String,
    pub first_name: String,
    pub last_name: String,
    pub phone: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RegisterBody {
    pub email: String,
    pub password: String,
    pub first_name: String,
    pub last_name: String,
    pub phone: String,
}

pub struct RegisterOutput {
    pub token: String,
    pub user: UserPublic,
    pub session: SessionContext,
}
