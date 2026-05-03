use std::sync::OnceLock;

use crate::cata_log;
use crate::meltdown::*;
use crate::structs::vendored::config::AppConfig;

const BAKED_TOML: &str = include_str!("../catalyst.toml");

pub fn cfg() -> &'static AppConfig {
    static C: OnceLock<AppConfig> = OnceLock::new();
    C.get_or_init(parse_baked)
}

fn parse_baked() -> AppConfig {
    let parsed: Result<AppConfig, toml::de::Error> = toml::from_str(BAKED_TOML);
    match parsed {
        Ok(c) => c,
        Err(e) => {
            cata_log!(Error, format!("wasm_cfg: parse baked catalyst.toml failed: {}", e));
            MeltDown::new(MeltType::ConfigurationError, format!("baked catalyst.toml parse: {}", e)).log();
            panic!("wasm_cfg: parse baked catalyst.toml failed");
        }
    }
}
