#[cfg(not(target_arch = "wasm32"))]
use std::path::Path;
use std::sync::OnceLock;

use crate::{cata_log, meltdown::*, structs::vendored::config::AppConfig};
#[cfg(not(target_arch = "wasm32"))]
use crate::ctx::Ctx;
#[cfg(not(target_arch = "wasm32"))]
use crate::database::auto_migrate::run_pending as run_pending_migrations;
#[cfg(not(target_arch = "wasm32"))]
use crate::database::db::{init_connection_pool, pool};
#[cfg(not(target_arch = "wasm32"))]
use crate::services::file_processors::register_all as register_file_processors;
#[cfg(not(target_arch = "wasm32"))]
use crate::services::meltdown::AppProvider;
#[cfg(not(target_arch = "wasm32"))]
use crate::services::session_extras;
#[cfg(not(target_arch = "wasm32"))]
use crate::services::vendored::file_processor;
#[cfg(not(target_arch = "wasm32"))]
use crate::services::vendored::fuses;
#[cfg(not(target_arch = "wasm32"))]
use crate::services::vendored::meltdown::register_provider;
#[cfg(not(target_arch = "wasm32"))]
use crate::services::vendored::storage;
#[cfg(not(target_arch = "wasm32"))]
use crate::structs::vendored::fuses::registry::FuseRegistry;
#[cfg(not(target_arch = "wasm32"))]
use crate::structs::vendored::services::file_processor::FileProcessorRegistry;

static APP_CONFIG: OnceLock<AppConfig> = OnceLock::new();

#[cfg(target_arch = "wasm32")]
const BAKED_TOML: &str = include_str!("../../../catalyst.toml");

#[cfg(not(target_arch = "wasm32"))]
const MIGRATIONS: diesel_migrations::EmbeddedMigrations = diesel_migrations::embed_migrations!("src/database/migrations");

#[cfg(not(target_arch = "wasm32"))]
pub fn cfg() -> &'static AppConfig {
    let Some(c) = APP_CONFIG.get() else {
        cata_log!(Error, "AppConfig not installed — call bootstrap::ignite() first");
        panic!("AppConfig not installed — call bootstrap::ignite() first");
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
pub async fn ignite() -> Result<Ctx, MeltDown> {
    if let Err(e) = dotenv::dotenv() {
        eprintln!("Could not load .env file: {}", e);
    }
    cata_log::init_tracing();

    install(load_config(Path::new("catalyst.toml"))?)?;

    register_provider(Box::new(AppProvider));
    session_extras::install();

    cata_log!(Info, "Starting Catalyst bootstrap...");
    run_migrations()?;
    init_pool().await?;
    install_storage()?;
    install_file_processors()?;
    launch_fuses().await?;
    cata_log!(Info, "Bootstrap completed successfully");
    Ok(Ctx::anonymous(pool().clone()))
}

#[cfg(not(target_arch = "wasm32"))]
fn install_storage() -> Result<(), MeltDown> {
    storage::install(&cfg().storage)
}

#[cfg(not(target_arch = "wasm32"))]
fn install_file_processors() -> Result<(), MeltDown> {
    let mut registry = FileProcessorRegistry::new();
    register_file_processors(&mut registry);
    file_processor::install(registry)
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

#[cfg(not(target_arch = "wasm32"))]
fn required_env(key: &str) -> Result<String, MeltDown> {
    std::env::var(key).map_err(|e| MeltDown::new(MeltType::EnvironmentError, format!("required env var {} not set: {}", key, e)))
}

#[cfg(not(target_arch = "wasm32"))]
fn run_migrations() -> Result<(), MeltDown> {
    use diesel::{Connection, PgConnection};
    cata_log!(Info, "Running pending migrations");
    let mut sync_conn = PgConnection::establish(&cfg().database.url).map_err(|e| MeltDown::new(MeltType::DatabaseConnection, format!("sync conn for migrations: {}", e)).with_source(e))?;
    run_pending_migrations(&mut sync_conn, MIGRATIONS)
}

#[cfg(not(target_arch = "wasm32"))]
async fn init_pool() -> Result<(), MeltDown> {
    cata_log!(Debug, "Initializing database connection pool");
    init_connection_pool(&cfg().database).await
}

#[cfg(not(target_arch = "wasm32"))]
async fn launch_fuses() -> Result<(), MeltDown> {
    cata_log!(Debug, "Launching fuses scheduler");
    let registry = FuseRegistry::new();
    fuses::launch(pool().clone(), registry).await
}
