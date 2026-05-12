use serde::Deserialize;

use crate::structs::custom::config::UserConfig;

#[derive(Debug, Clone, Deserialize)]
pub struct AppConfig {
    pub app: AppMeta,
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
    pub custom: UserConfig,
    pub email: Option<EmailConfig>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AppMeta {
    pub name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Features {
    pub email: bool,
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
    pub theme_cookie_name: String,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct HealthConfig {
    pub pool_timeout_ms: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct EmailConfig {
    #[serde(skip)]
    pub host: String,
    pub port: u16,
    #[serde(skip)]
    pub user: String,
    #[serde(skip)]
    pub pass: String,
    #[serde(skip)]
    pub from: String,
    pub tls: bool,
}
