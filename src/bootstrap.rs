use std::{path::Path, sync::OnceLock};

use diesel::{Connection, PgConnection};
use diesel_migrations::EmbeddedMigrations;

use crate::{
    cata_log,
    database::{auto_migrate, db},
    meltdown::*,
    structs::vendored::{config::AppConfig, fuses::registry::FuseRegistry},
    transport::fuses,
};

static APP_CONFIG: OnceLock<AppConfig> = OnceLock::new();

pub fn cfg() -> &'static AppConfig {
    let Some(c) = APP_CONFIG.get() else {
        cata_log!(Error, "AppConfig not installed — call bootstrap::load_config() first");
        panic!("AppConfig not installed — call bootstrap::load_config() first");
    };
    c
}

pub fn install(cfg: AppConfig) -> Result<(), MeltDown> {
    match APP_CONFIG.set(cfg) {
        Ok(()) => Ok(()),
        Err(returned) => {
            drop(returned);
            Err(MeltDown::new(MeltType::ConfigurationError, "AppConfig already installed"))
        }
    }
}

pub fn load_config(toml_path: &Path) -> Result<AppConfig, MeltDown> {
    let raw = std::fs::read_to_string(toml_path).map_err(|e| MeltDown::new(MeltType::ConfigurationError, format!("read {}: {}", toml_path.display(), e)).with_source(e))?;
    let mut cfg: AppConfig = toml::from_str(&raw).map_err(|e| MeltDown::new(MeltType::ConfigurationError, format!("parse {}: {}", toml_path.display(), e)).with_source(e))?;

    cfg.database.url = required_env("DATABASE_URL")?;

    if cfg.features.email {
        let mut email = match cfg.email.take() {
            Some(e) => e,
            None => return Err(MeltDown::new(MeltType::ConfigurationError, "features.email=true but [email] section missing in catalyst.toml")),
        };
        email.host = required_env("SMTP_HOST")?;
        email.user = required_env("SMTP_USER")?;
        email.pass = required_env("SMTP_PASS")?;
        email.from = required_env("SMTP_FROM")?;
        cfg.email = Some(email);
    } else {
        cfg.email = None;
    }

    Ok(cfg)
}

fn required_env(key: &str) -> Result<String, MeltDown> {
    std::env::var(key).map_err(|e| MeltDown::new(MeltType::EnvironmentError, format!("required env var {} not set: {}", key, e)))
}

pub async fn bootstrap(migrations: EmbeddedMigrations) {
    let cfg = cfg();
    cata_log!(Info, "Starting Catalyst bootstrap...");
    cata_log!(Info, "Running pending migrations");
    let mut sync_conn = match PgConnection::establish(&cfg.database.url) {
        Ok(c) => c,
        Err(e) => {
            cata_log!(Error, format!("Failed to open sync connection for migrations: {}", e));
            panic!("Failed to open sync connection for migrations: {}", e)
        }
    };
    if let Err(e) = auto_migrate::run_pending(&mut sync_conn, migrations) {
        panic!("Migration failed; refusing to start: {}", e);
    }

    cata_log!(Debug, "Initializing database connection pool");
    if let Err(e) = db::init_connection_pool(&cfg.database).await {
        cata_log!(Error, format!("Failed to initialize database connection pool: {}", e));
        panic!("Database initialization failed");
    }

    cata_log!(Debug, "Launching fuses scheduler");
    let registry = FuseRegistry::new();
    if let Err(e) = fuses::launch(db::pool().clone(), registry).await {
        cata_log!(Error, format!("Failed to launch fuses scheduler: {}", e));
        panic!("Fuses scheduler launch failed: {}", e);
    }

    cata_log!(Info, "Bootstrap completed successfully");
}
