use serde::Deserialize;

use crate::structs::config::UserConfig;

#[derive(Debug, Clone, Deserialize)]
pub struct AppConfig {
    pub app: AppMeta,
    pub brand: BrandConfig,
    pub features: Features,
    pub database: DatabaseConfig,
    pub auth: AuthConfig,
    pub storage: StorageConfig,
    pub pagination: PaginationConfig,
    pub rate_limit: RateLimitConfig,
    pub ws: WsConfig,
    pub fuses: FusesConfig,
    pub ui: UiConfig,
    pub health: HealthConfig,
    #[serde(default)]
    pub base_path: String,
    pub custom: UserConfig,
}

impl AppConfig {
    pub fn base_path(&self) -> &str {
        &self.base_path
    }

    pub fn with_base(&self, path: &str) -> String {
        if self.base_path.is_empty() || !path.starts_with('/') || path.starts_with("//") {
            return path.to_string();
        }
        format!("{}{}", self.base_path, path)
    }

    pub fn strip_base<'a>(&self, path: &'a str) -> &'a str {
        if self.base_path.is_empty() {
            return path;
        }
        match path.strip_prefix(self.base_path.as_str()) {
            Some("") => "/",
            Some(rest) => rest,
            None => path,
        }
    }
}

pub fn normalize_base_path(raw: &str) -> String {
    let trimmed = raw.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        return String::new();
    }
    match trimmed.starts_with('/') {
        true => trimmed.to_string(),
        false => format!("/{trimmed}"),
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct AppMeta {
    pub name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BrandConfig {
    pub slogan: String,
    pub logo: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub address: Option<String>,
    pub hours: Option<String>,
    #[serde(default)]
    pub socials: BrandSocials,
    pub brand_hue: u16,
    pub brand_chroma: f32,
    pub accent_hue: u16,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct BrandSocials {
    pub facebook: Option<String>,
    pub instagram: Option<String>,
    pub tiktok: Option<String>,
    pub youtube: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Features {
    pub ws: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DatabaseConfig {
    #[serde(skip)]
    pub url: String,
    pub max_pool_size: usize,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AuthConfig {
    pub session_ttl_secs: i64,
    pub session_cookie_name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct StorageConfig {
    pub root: String,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct PaginationConfig {
    pub default_page: u32,
    pub default_page_size: u32,
    pub max_page_size: u32,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct RateLimitConfig {
    pub auth_max: u32,
    pub auth_window_secs: u64,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct WsConfig {
    pub outbound_queue_depth: usize,
    pub backoff_initial_ms: u32,
    pub backoff_cap_ms: u32,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct FusesConfig {
    pub poll_interval_secs: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UiConfig {
    pub filter_debounce_ms: u32,
    #[serde(alias = "theme_cookie_name")]
    pub theme_storage_key: String,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct HealthConfig {
    pub pool_timeout_ms: u64,
}

