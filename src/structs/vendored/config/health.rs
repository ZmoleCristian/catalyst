use crate::meltdown::*;

#[derive(Debug, Clone, Copy)]
pub struct HealthConfig {
    pub pool_timeout_ms: u64,
}

impl HealthConfig {
    pub const DEFAULTS: Self = Self { pool_timeout_ms: 500 };

    #[cfg(not(target_arch = "wasm32"))]
    pub fn load() -> Result<Self, MeltDown> {
        use crate::structs::vendored::config::env::env_parse_or;
        Ok(Self {
            pool_timeout_ms: env_parse_or::<u64>("HEALTH_POOL_TIMEOUT_MS", Self::DEFAULTS.pool_timeout_ms)?,
        })
    }
}
