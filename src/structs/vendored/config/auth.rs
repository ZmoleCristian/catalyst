use crate::{meltdown::*, structs::vendored::config::env::env_parse_required};

#[derive(Debug, Clone)]
pub struct AuthConfig {
    pub session_ttl_secs: i64,
    pub session_cookie_name: String,
}

impl AuthConfig {
    pub fn load() -> Result<Self, MeltDown> {
        Ok(Self {
            session_ttl_secs: env_parse_required::<i64>("SESSION_TTL_SECS")?,
            session_cookie_name: env_parse_required::<String>("SESSION_COOKIE_NAME")?,
        })
    }
}
