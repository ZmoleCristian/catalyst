use crate::meltdown::*;

#[derive(Debug, Clone)]
pub struct EmailConfig {
    pub host: String,
    pub port: u16,
    pub user: String,
    pub pass: String,
    pub from: String,
    pub tls: bool,
}

impl EmailConfig {
    #[cfg(not(target_arch = "wasm32"))]
    pub fn load() -> Result<Self, MeltDown> {
        use crate::structs::vendored::config::env::{env_bool_or, env_parse_or, env_parse_required};
        Ok(Self {
            host: env_parse_required::<String>("SMTP_HOST")?,
            port: env_parse_or::<u16>("SMTP_PORT", 587)?,
            user: env_parse_required::<String>("SMTP_USER")?,
            pass: env_parse_required::<String>("SMTP_PASS")?,
            from: env_parse_required::<String>("SMTP_FROM")?,
            tls: env_bool_or("SMTP_TLS", true)?,
        })
    }
}
