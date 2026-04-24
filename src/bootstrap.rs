use crate::{cata_log, database::db};

pub async fn bootstrap() {
    cata_log!(Info, "Starting Catalyst bootstrap...");

    if let Err(e) = dotenv::dotenv() {
        cata_log!(Warning, format!("Could not load .env file: {}", e));
    }

    cata_log!(Debug, "Initializing database connection pool");
    if let Err(e) = db::init_connection_pool().await {
        cata_log!(Error, format!("Failed to initialize database connection pool: {}", e));
        panic!("Database initialization failed");
    }

    cata_log!(Info, "Bootstrap completed successfully");
}

