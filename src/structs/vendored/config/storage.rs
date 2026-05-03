use crate::meltdown::*;

#[derive(Debug, Clone)]
pub struct StorageConfig {
    pub root: String,
}

impl StorageConfig {
    pub const DEFAULTS: Self = Self { root: String::new() };

    #[cfg(not(target_arch = "wasm32"))]
    pub fn load() -> Result<Self, MeltDown> {
        use crate::structs::vendored::config::env::env_parse_or;
        Ok(Self {
            root: env_parse_or::<String>("STORAGE_ROOT", "./storage".to_string())?,
        })
    }
}
