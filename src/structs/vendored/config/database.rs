use crate::{meltdown::*, structs::vendored::config::env::env_parse_required};

#[derive(Debug, Clone)]
pub struct DatabaseConfig {
    pub url: String,
    pub max_pool_size: usize,
}

impl DatabaseConfig {
    pub fn load() -> Result<Self, MeltDown> {
        Ok(Self {
            url: env_parse_required::<String>("DATABASE_URL")?,
            max_pool_size: env_parse_required::<usize>("DATABASE_MAX_POOL_SIZE")?,
        })
    }
}
