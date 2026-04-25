//! Boot-time migration runner. Call from app's bootstrap:
//!
//! ```ignore
//! use diesel::prelude::*;
//! use diesel_migrations::{embed_migrations, EmbeddedMigrations};
//!
//! pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!();
//!
//! // Acquire a sync PgConnection for the migration step.
//! // diesel_migrations only supports synchronous execution; this connection
//! // is separate from the async pool used at runtime.
//! let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
//! let mut conn = diesel::pg::PgConnection::establish(&database_url)
//!     .expect("failed to connect for migrations");
//!
//! catalyst::database::auto_migrate::run_pending(&mut conn, MIGRATIONS)?;
//! ```
//!
//! The app refuses to start when `run_pending` returns `Err`.

use diesel::pg::PgConnection;
use diesel_migrations::{EmbeddedMigrations, HarnessWithOutput, MigrationHarness};

use crate::{cata_log, meltdown::*};

/// Run all pending embedded migrations against `conn`.
///
/// Returns `Ok(())` when the schema is up-to-date (zero or more migrations
/// applied). Returns `Err(MeltDown)` on any failure — the caller should treat
/// this as fatal and refuse to start the application.
///
/// `migrations` must be produced by the `embed_migrations!()` macro from the
/// user's app crate (path resolved at the user app's compile time, not
/// Catalyst's).
pub fn run_pending(conn: &mut PgConnection, migrations: EmbeddedMigrations) -> Result<(), MeltDown> {
    let mut harness = HarnessWithOutput::write_to_stdout(conn);
    let applied = harness
        .run_pending_migrations(migrations)
        .map_err(|e| {
            MeltDown::new(
                MeltType::DatabaseError,
                format!("migration failed: {}", e),
            )
        })?;

    if applied.is_empty() {
        cata_log!(Info, "no pending migrations; schema is up-to-date");
    } else {
        cata_log!(Info, format!("running {} pending migration(s)", applied.len()));
        for version in &applied {
            cata_log!(Info, format!("migration applied: {}", version));
        }
    }

    Ok(())
}
