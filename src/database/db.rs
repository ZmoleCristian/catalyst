use std::sync::OnceLock;

use diesel_async::{
    pooled_connection::{
        deadpool::{Object, Pool},
        AsyncDieselConnectionManager,
    },
    AsyncPgConnection,
};

use crate::{cata_log, meltdown::*, structs::vendored::config::DatabaseConfig};

pub type DbPool = Pool<AsyncPgConnection>;

static DB_POOL: OnceLock<DbPool> = OnceLock::new();

pub async fn init_connection_pool(cfg: &DatabaseConfig) -> Result<(), MeltDown> {
    if DB_POOL.get().is_some() {
        cata_log!(Debug, "Connection pool already initialized");
        return Ok(());
    }

    cata_log!(Info, "Initializing database connection pool");

    let manager = AsyncDieselConnectionManager::<AsyncPgConnection>::new(&cfg.url);

    let pool = Pool::builder(manager)
        .max_size(cfg.max_pool_size)
        .build()
        .map_err(|e| MeltDown::db_connection(format!("Failed to create connection pool: {}", e)))?;

    let probe = pool.get().await.map_err(|e| MeltDown::db_connection(format!("Failed to verify connection pool: {}", e)))?;
    drop(probe);

    match DB_POOL.set(pool) {
        Ok(()) => {
            cata_log!(Info, "Database connection pool initialized successfully");
            Ok(())
        }
        Err(returned) => {
            drop(returned);
            Err(MeltDown::new(MeltType::ConfigurationError, "Failed to set connection pool: already initialized"))
        }
    }
}

pub fn pool() -> &'static DbPool {
    let Some(p) = DB_POOL.get() else {
        cata_log!(Error, "pool not initialized — call init_connection_pool() first");
        panic!("pool not initialized — call init_connection_pool() first");
    };
    p
}

pub async fn acquire_conn() -> Result<Object<AsyncPgConnection>, MeltDown> {
    pool().get().await.map_err(|e| MeltDown::db_connection(format!("acquire_conn: pool get failed: {}", e)))
}
