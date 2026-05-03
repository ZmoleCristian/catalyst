use crate::meltdown::*;

#[derive(Debug, Clone, Copy)]
pub struct PaginationConfig {
    pub default_page: u32,
    pub default_page_size: u32,
    pub max_page_size: u32,
}

impl PaginationConfig {
    pub const DEFAULTS: Self = Self {
        default_page: 1,
        default_page_size: 25,
        max_page_size: 200,
    };

    #[cfg(not(target_arch = "wasm32"))]
    pub fn load() -> Result<Self, MeltDown> {
        use crate::structs::vendored::config::env::env_parse_or;
        Ok(Self {
            default_page: env_parse_or::<u32>("PAGINATION_DEFAULT_PAGE", Self::DEFAULTS.default_page)?,
            default_page_size: env_parse_or::<u32>("PAGINATION_DEFAULT_PAGE_SIZE", Self::DEFAULTS.default_page_size)?,
            max_page_size: env_parse_or::<u32>("PAGINATION_MAX_PAGE_SIZE", Self::DEFAULTS.max_page_size)?,
        })
    }
}
