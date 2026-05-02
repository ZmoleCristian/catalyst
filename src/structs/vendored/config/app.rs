use crate::{
    meltdown::*,
    structs::vendored::config::{auth::AuthConfig, custom::UserConfig, database::DatabaseConfig},
};

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub database: DatabaseConfig,
    pub auth: AuthConfig,
    pub custom: UserConfig,
}

impl AppConfig {
    pub fn load() -> Result<Self, MeltDown> {
        Ok(Self {
            database: DatabaseConfig::load()?,
            auth: AuthConfig::load()?,
            custom: UserConfig::load()?,
        })
    }
}
