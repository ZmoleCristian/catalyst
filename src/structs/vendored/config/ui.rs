use crate::meltdown::*;

#[derive(Debug, Clone)]
pub struct UiConfig {
    pub filter_debounce_ms: u32,
    pub theme_cookie_name: String,
}

impl UiConfig {
    pub const DEFAULT_FILTER_DEBOUNCE_MS: u32 = 250;
    pub const DEFAULT_THEME_COOKIE_NAME: &str = "theme";

    #[cfg(not(target_arch = "wasm32"))]
    pub fn load() -> Result<Self, MeltDown> {
        use crate::structs::vendored::config::env::env_parse_or;
        Ok(Self {
            filter_debounce_ms: env_parse_or::<u32>("UI_FILTER_DEBOUNCE_MS", Self::DEFAULT_FILTER_DEBOUNCE_MS)?,
            theme_cookie_name: env_parse_or::<String>("UI_THEME_COOKIE_NAME", Self::DEFAULT_THEME_COOKIE_NAME.to_string())?,
        })
    }
}
