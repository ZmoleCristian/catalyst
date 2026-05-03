use std::sync::OnceLock;

use crate::{cata_log, meltdown::*, structs::vendored::config::AppConfig};

static APP_CONFIG: OnceLock<AppConfig> = OnceLock::new();

#[cfg(target_arch = "wasm32")]
const BAKED_TOML: &str = include_str!("../catalyst.toml");

#[cfg(not(target_arch = "wasm32"))]
pub fn cfg() -> &'static AppConfig {
    let Some(c) = APP_CONFIG.get() else {
        cata_log!(Error, "AppConfig not installed — call bootstrap::load_config() first");
        panic!("AppConfig not installed — call bootstrap::load_config() first");
    };
    c
}

#[cfg(target_arch = "wasm32")]
pub fn cfg() -> &'static AppConfig {
    APP_CONFIG.get_or_init(parse_baked_toml)
}

#[cfg(target_arch = "wasm32")]
fn parse_baked_toml() -> AppConfig {
    match toml::from_str::<AppConfig>(BAKED_TOML) {
        Ok(c) => c,
        Err(e) => {
            cata_log!(Error, format!("wasm cfg: parse baked catalyst.toml failed: {}", e));
            MeltDown::new(MeltType::ConfigurationError, format!("baked catalyst.toml parse: {}", e)).log();
            panic!("wasm cfg: parse baked catalyst.toml failed");
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn install(cfg: AppConfig) -> Result<(), MeltDown> {
    match APP_CONFIG.set(cfg) {
        Ok(()) => Ok(()),
        Err(returned) => {
            drop(returned);
            Err(MeltDown::new(MeltType::ConfigurationError, "AppConfig already installed"))
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn load_config(toml_path: &std::path::Path) -> Result<AppConfig, MeltDown> {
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

#[cfg(not(target_arch = "wasm32"))]
fn required_env(key: &str) -> Result<String, MeltDown> {
    std::env::var(key).map_err(|e| MeltDown::new(MeltType::EnvironmentError, format!("required env var {} not set: {}", key, e)))
}

#[cfg(not(target_arch = "wasm32"))]
pub async fn bootstrap(migrations: diesel_migrations::EmbeddedMigrations) {
    use crate::{
        database::{auto_migrate, db},
        structs::vendored::fuses::registry::FuseRegistry,
        transport::fuses,
    };
    use diesel::{Connection, PgConnection};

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
