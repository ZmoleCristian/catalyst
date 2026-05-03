use crate::meltdown::*;

#[derive(Debug, Clone, Copy)]
pub struct FusesConfig {
    pub poll_interval_secs: u64,
}

impl FusesConfig {
    pub const DEFAULTS: Self = Self { poll_interval_secs: 1 };

    #[cfg(not(target_arch = "wasm32"))]
    pub fn load() -> Result<Self, MeltDown> {
        use crate::structs::vendored::config::env::env_parse_or;
        Ok(Self {
            poll_interval_secs: env_parse_or::<u64>("FUSES_POLL_INTERVAL_SECS", Self::DEFAULTS.poll_interval_secs)?,
        })
    }
}
