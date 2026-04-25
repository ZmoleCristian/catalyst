//! Runtime piece of the fuses subsystem: the per-process runner loop and the
//! `Ctx` handle exposed to Fuse-dispatched flows.

use diesel_async::pooled_connection::deadpool::Pool;
use diesel_async::AsyncPgConnection;

use crate::fuses::registry::FuseRegistry;
use crate::meltdown::MeltDown;

/// Pool alias used by the runner. Matches the deadpool wrapping used in
/// [`crate::database`].
pub type Pool_ = Pool<AsyncPgConnection>;

/// Context handed to Fuse-dispatched flows. For now this is a thin wrapper
/// around the connection pool; richer fields land alongside the rest of the
/// framework's `Ctx` work.
#[derive(Clone)]
pub struct Ctx {
    pool: Pool_,
}

impl Ctx {
    /// Constructs a new context from a pool handle.
    pub fn new(pool: Pool_) -> Self {
        Self { pool }
    }

    /// Borrow the pool. Flows acquire connections via
    /// `ctx.pool().get().await?`.
    pub fn pool(&self) -> &Pool_ {
        &self.pool
    }
}

/// Reconciles the registered fuses with the `fuses` DB table and spawns the
/// runner loop. Returns once reconciliation finishes; the loop runs until
/// process exit.
///
/// Implementation lands in a follow-up commit.
pub async fn launch(_pool: Pool_, _registry: FuseRegistry) -> Result<(), MeltDown> {
    // Skeleton: real reconciliation + runner loop arrive in later commits.
    Ok(())
}
