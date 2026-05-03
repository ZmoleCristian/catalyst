use crate::meltdown::*;

#[derive(Debug, Clone, Copy)]
pub struct WsConfig {
    pub outbound_queue_depth: usize,
    pub backoff_initial_ms: u32,
    pub backoff_cap_ms: u32,
}

impl WsConfig {
    pub const DEFAULTS: Self = Self {
        outbound_queue_depth: 64,
        backoff_initial_ms: 250,
        backoff_cap_ms: 8_000,
    };

    #[cfg(not(target_arch = "wasm32"))]
    pub fn load() -> Result<Self, MeltDown> {
        use crate::structs::vendored::config::env::env_parse_or;
        Ok(Self {
            outbound_queue_depth: env_parse_or::<usize>("WS_OUTBOUND_QUEUE_DEPTH", Self::DEFAULTS.outbound_queue_depth)?,
            backoff_initial_ms: env_parse_or::<u32>("WS_BACKOFF_INITIAL_MS", Self::DEFAULTS.backoff_initial_ms)?,
            backoff_cap_ms: env_parse_or::<u32>("WS_BACKOFF_CAP_MS", Self::DEFAULTS.backoff_cap_ms)?,
        })
    }
}
