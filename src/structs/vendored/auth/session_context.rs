use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::structs::generated::UserRole;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionContext {
    pub session_id: i64,
    pub user_id: i64,
    pub role: UserRole,
    #[serde(default = "default_extras")]
    pub extras: Value,
    #[serde(skip_serializing, default)]
    pub token: String,
}

fn default_extras() -> Value {
    Value::Null
}

impl SessionContext {
    pub fn new(session_id: i64, user_id: i64, role: UserRole, token: impl Into<String>) -> Self {
        Self {
            session_id,
            user_id,
            role,
            extras: Value::Null,
            token: token.into(),
        }
    }

    pub fn with_extras(mut self, extras: Value) -> Self {
        self.extras = extras;
        self
    }
}
