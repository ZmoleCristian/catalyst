use serde::{Deserialize, Serialize};

use crate::structs::generated::UserRole;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionContext {
    pub session_id: i64,
    pub user_id: i64,
    pub role: UserRole,
    #[serde(skip_serializing, default)]
    pub token: String,
}

impl SessionContext {
    pub fn new(session_id: i64, user_id: i64, role: UserRole, token: impl Into<String>) -> Self {
        Self {
            session_id,
            user_id,
            role,
            token: token.into(),
        }
    }
}
