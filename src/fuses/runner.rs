//! Runtime piece of the fuses subsystem: the per-process runner loop, DB
//! reconciliation on launch, and the `Ctx` handle exposed to flows.

use std::collections::HashMap;
use std::sync::Arc;

use chrono::{DateTime, Utc};
use diesel::prelude::*;
use diesel_async::pooled_connection::deadpool::Pool;
use diesel_async::{AsyncPgConnection, RunQueryDsl};

use crate::cata_log;
use crate::fuses::registry::{FuseFn, FuseRegistry};
use crate::meltdown::{MeltDown, MeltType};

/// Pool alias used by the runner. Matches the deadpool wrapping used in
/// [`crate::database`].
pub type Pool_ = Pool<AsyncPgConnection>;

/// Inline diesel definition of the `fuses` table. Lives here (not in
/// `database/schema.rs`) because the table is reserved for Catalyst and
/// shouldn't be visible to user code.
pub(crate) mod schema {
    diesel::table! {
        fuses (id) {
            id -> Int8,
            name -> Text,
            flow_name -> Text,
            schedule_kind -> Text,
            schedule_spec -> Text,
            enabled -> Bool,
            last_run_at -> Nullable<Timestamptz>,
            last_run_status -> Nullable<Text>,
            last_error -> Nullable<Text>,
            next_run_at -> Timestamptz,
            run_count -> Int8,
            created_at -> Timestamptz,
            updated_at -> Timestamptz,
        }
    }
}

use schema::fuses;

#[derive(Debug, Clone, Queryable)]
#[allow(dead_code)]
pub(crate) struct FuseRow {
    pub id: i64,
    pub name: String,
    pub flow_name: String,
    pub schedule_kind: String,
    pub schedule_spec: String,
    pub enabled: bool,
    pub last_run_at: Option<DateTime<Utc>>,
    pub last_run_status: Option<String>,
    pub last_error: Option<String>,
    pub next_run_at: DateTime<Utc>,
    pub run_count: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Insertable)]
#[diesel(table_name = fuses)]
struct NewFuseRow<'a> {
    name: &'a str,
    flow_name: &'a str,
    schedule_kind: &'a str,
    schedule_spec: &'a str,
    next_run_at: DateTime<Utc>,
}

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

/// Map of fuse name -> flow function, populated from the registry at launch
/// and consulted by the runner loop on each due row.
pub(crate) type FuseFnMap = Arc<HashMap<String, FuseFn>>;

async fn pool_conn(
    pool: &Pool_,
) -> Result<diesel_async::pooled_connection::deadpool::Object<AsyncPgConnection>, MeltDown> {
    pool.get()
        .await
        .map_err(|e| MeltDown::db_connection(format!("fuses: failed to get pool conn: {}", e)))
}

/// Reconciles the registered fuses with the `fuses` DB table and spawns the
/// background runner loop. Returns once reconciliation finishes; the loop
/// runs until process exit.
pub async fn launch(pool: Pool_, registry: FuseRegistry) -> Result<(), MeltDown> {
    let mut conn = pool_conn(&pool).await?;
    let now = Utc::now();

    // Read current DB rows, keyed by name.
    let existing: Vec<FuseRow> = fuses::table
        .select((
            fuses::id,
            fuses::name,
            fuses::flow_name,
            fuses::schedule_kind,
            fuses::schedule_spec,
            fuses::enabled,
            fuses::last_run_at,
            fuses::last_run_status,
            fuses::last_error,
            fuses::next_run_at,
            fuses::run_count,
            fuses::created_at,
            fuses::updated_at,
        ))
        .load::<FuseRow>(&mut conn)
        .await
        .map_err(|e| {
            MeltDown::new(MeltType::DatabaseError, format!("fuses: load failed: {}", e))
        })?;

    let mut by_name: HashMap<String, FuseRow> =
        existing.into_iter().map(|r| (r.name.clone(), r)).collect();

    let mut fn_map: HashMap<String, FuseFn> = HashMap::new();

    for fuse in registry.iter() {
        let kind = fuse.schedule.kind_string();
        let spec = fuse.schedule.spec_string();
        let next = fuse.schedule.next_run_after(now);
        // Flow path is best-effort: registry doesn't carry it, so we use the
        // fuse name as the flow_name for now (one-to-one mapping per spec).
        let flow_name = fuse.name.clone();

        match by_name.remove(&fuse.name) {
            None => {
                let row = NewFuseRow {
                    name: &fuse.name,
                    flow_name: &flow_name,
                    schedule_kind: kind,
                    schedule_spec: &spec,
                    next_run_at: next,
                };
                diesel::insert_into(fuses::table)
                    .values(&row)
                    .execute(&mut conn)
                    .await
                    .map_err(|e| {
                        MeltDown::new(
                            MeltType::DatabaseError,
                            format!("fuses: insert {} failed: {}", fuse.name, e),
                        )
                    })?;
                cata_log!(Info, format!("fuse registered: {} ({})", fuse.name, spec));
            }
            Some(row) => {
                if row.schedule_kind != kind || row.schedule_spec != spec {
                    diesel::update(fuses::table.filter(fuses::name.eq(&fuse.name)))
                        .set((
                            fuses::schedule_kind.eq(kind),
                            fuses::schedule_spec.eq(&spec),
                            fuses::next_run_at.eq(next),
                            fuses::updated_at.eq(now),
                        ))
                        .execute(&mut conn)
                        .await
                        .map_err(|e| {
                            MeltDown::new(
                                MeltType::DatabaseError,
                                format!("fuses: update {} failed: {}", fuse.name, e),
                            )
                        })?;
                    cata_log!(
                        Info,
                        format!("fuse schedule updated: {} -> {}", fuse.name, spec)
                    );
                }
                // else: already aligned, leave alone (preserve enabled flag,
                // last_run, run_count etc.)
            }
        }

        fn_map.insert(fuse.name.clone(), fuse.run_fn.clone());
    }

    // Anything left in by_name is in the DB but not registered in code.
    for (name, _) in by_name.iter() {
        cata_log!(
            Warning,
            format!(
                "fuse '{}' present in DB but missing from code; leaving row in place",
                name
            )
        );
    }

    drop(conn);

    let pool_for_loop = pool.clone();
    let fn_map_arc: FuseFnMap = Arc::new(fn_map);
    tokio::spawn(async move {
        run_loop(pool_for_loop, fn_map_arc).await;
    });

    Ok(())
}

/// Background loop driver. Stub for now — implementation lands in the next
/// commit (poll due fuses + spawn run_fuse).
pub(crate) async fn run_loop(_pool: Pool_, _fn_map: FuseFnMap) {
    // Placeholder: real polling logic added in the runner-loop commit.
}
