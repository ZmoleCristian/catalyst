use std::sync::OnceLock;

use crate::{cata_log, meltdown::*, structs::vendored::config::app::AppConfig};

static APP_CONFIG: OnceLock<AppConfig> = OnceLock::new();

pub fn install(cfg: AppConfig) -> Result<(), MeltDown> {
    match APP_CONFIG.set(cfg) {
        Ok(()) => Ok(()),
        Err(returned) => {
            drop(returned);
            Err(MeltDown::new(MeltType::ConfigurationError, "AppConfig already installed"))
        }
    }
}

pub fn cfg() -> &'static AppConfig {
    let Some(c) = APP_CONFIG.get() else {
        cata_log!(Error, "AppConfig not installed — call install() at bootstrap");
        panic!("AppConfig not installed — call install() at bootstrap");
    };
    c
}
