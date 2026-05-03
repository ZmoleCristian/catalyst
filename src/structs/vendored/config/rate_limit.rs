use crate::meltdown::*;

#[derive(Debug, Clone, Copy)]
pub struct RateLimitConfig {
    pub auth_max: u32,
    pub auth_window_secs: u64,
}

impl RateLimitConfig {
    pub const DEFAULTS: Self = Self {
        auth_max: 5,
        auth_window_secs: 60,
    };

    #[cfg(not(target_arch = "wasm32"))]
    pub fn load() -> Result<Self, MeltDown> {
        use crate::structs::vendored::config::env::env_parse_or;
        Ok(Self {
            auth_max: env_parse_or::<u32>("RATE_LIMIT_AUTH_MAX", Self::DEFAULTS.auth_max)?,
            auth_window_secs: env_parse_or::<u64>("RATE_LIMIT_AUTH_WINDOW_SECS", Self::DEFAULTS.auth_window_secs)?,
        })
    }
}
