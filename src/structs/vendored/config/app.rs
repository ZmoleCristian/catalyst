use crate::{
    meltdown::*,
    structs::vendored::config::{
        auth::AuthConfig, custom::UserConfig, database::DatabaseConfig, email::EmailConfig, fuses::FusesConfig, health::HealthConfig, pagination::PaginationConfig, rate_limit::RateLimitConfig,
        storage::StorageConfig, ui::UiConfig, ws::WsConfig,
    },
};

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub database: DatabaseConfig,
    pub auth: AuthConfig,
    pub custom: UserConfig,
    pub storage: StorageConfig,
    pub email: Option<EmailConfig>,
    pub pagination: PaginationConfig,
    pub rate_limit: RateLimitConfig,
    pub ws: WsConfig,
    pub fuses: FusesConfig,
    pub ui: UiConfig,
    pub health: HealthConfig,
}

impl AppConfig {
    #[cfg(not(target_arch = "wasm32"))]
    pub fn load() -> Result<Self, MeltDown> {
        Ok(Self {
            database: DatabaseConfig::load()?,
            auth: AuthConfig::load()?,
            custom: UserConfig::load()?,
            storage: StorageConfig::load()?,
            email: load_email_optional()?,
            pagination: PaginationConfig::load()?,
            rate_limit: RateLimitConfig::load()?,
            ws: WsConfig::load()?,
            fuses: FusesConfig::load()?,
            ui: UiConfig::load()?,
            health: HealthConfig::load()?,
        })
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn load_email_optional() -> Result<Option<EmailConfig>, MeltDown> {
    if std::env::var("SMTP_HOST").is_err() {
        return Ok(None);
    }
    EmailConfig::load().map(Some)
}
