use crate::{meltdown::*, structs::vendored::config::env::env_parse_required};

#[derive(Debug, Clone)]
pub struct UserConfig {
    pub demo_setting: String,
}

impl UserConfig {
    pub fn load() -> Result<Self, MeltDown> {
        Ok(Self {
            demo_setting: env_parse_required::<String>("APP_DEMO_SETTING")?,
        })
    }
}
