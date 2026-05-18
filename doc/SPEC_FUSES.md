# SPEC_FUSES

DB-backed scheduler. Dispatches to routines on schedule. One row per registered fuse; runner polls due rows and dispatches.

The runner lives in `src/services/vendored/fuses_runner.rs`. Registration code (`Fuse::named(...).schedule(...).run(...)`) lives in `src/routes/fuses/` per fuse. Catalyst-derive may emit the wiring; user writes the routine body.

## Why "Fuses"

A fuse is a timed trigger. When the schedule fires, the runner dispatches to exactly one routine. DB-backed so status / last-run / last-error persist. Tightly coupled to typed dispatch → themed name.

## DB Table

```sql
CREATE TABLE fuses (
    id              BIGSERIAL PRIMARY KEY,
    name            TEXT NOT NULL UNIQUE,
    routine_name    TEXT NOT NULL,
    schedule_kind   TEXT NOT NULL,
    schedule_spec   TEXT NOT NULL,
    enabled         BOOLEAN NOT NULL DEFAULT true,
    last_run_at     TIMESTAMPTZ,
    last_run_status TEXT,
    last_error      TEXT,
    next_run_at     TIMESTAMPTZ NOT NULL,
    run_count       BIGINT NOT NULL DEFAULT 0,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX fuses_next_run_at_idx ON fuses (next_run_at) WHERE enabled;
```

Table name is `fuses`, reserved for the framework.

## Registration (code)

```rust
// src/routes/fuses/cleanup_expired_sessions.rs
use crate::services::vendored::fuses_runner::*;
use std::time::Duration;

pub fn register(registry: &mut FuseRegistry) {
    registry.add(
        Fuse::named("cleanup_expired_sessions")
            .schedule(Schedule::every(Duration::from_secs(300)))
            .run(crate::routines::sessions::cleanup_expired)
    );
}
```

Barrel:

```rust
// src/routes/fuses/mod.rs
pub mod cleanup_expired_sessions;
pub mod prune_orphan_uploads;

pub fn register_all(registry: &mut FuseRegistry) {
    cleanup_expired_sessions::register(registry);
    prune_orphan_uploads::register(registry);
}
```

Boot wiring (in `services/vendored/bootstrap::ignite()`):

```rust
let mut registry = FuseRegistry::new();
crate::routes::fuses::register_all(&mut registry);
crate::services::vendored::fuses_runner::launch(pool.clone(), registry).await;
```

## Schedule kinds

```rust
Schedule::every(Duration)
Schedule::cron("0 2 * * *")
Schedule::at(chrono::NaiveTime::from_hms_opt(9, 0, 0).unwrap())
```

All resolve to `next_run_at` timestamps in the DB row.

## Registry → DB reconciliation

On boot, `fuses_runner::launch`:

1. Reads all registered fuses in code (`FuseRegistry`).
2. Reads all fuses in DB.
3. For each registered fuse:
   - Not in DB → insert.
   - In DB but schedule changed → update.
4. For each DB row missing from code → log warning (don't delete; operator may have manually paused).

**Rule:** code is source of truth for *existence*; DB is source of truth for *state* (enabled flag, last_run, next_run).

Operator can disable a fuse from DB (`UPDATE fuses SET enabled = false WHERE name = 'foo'`) without touching code. `blast fuses toggle foo` flips the flag.

## Runner loop

```
loop:
    now = Utc::now()
    due = SELECT * FROM fuses WHERE enabled AND next_run_at <= now
    for fuse in due:
        tokio::spawn(run_fuse(fuse))   // concurrent within safety limit
    sleep(poll_interval)               // default 1s, configurable via catalyst.toml [fuses].poll_interval_secs
```

`run_fuse`:

1. Mark `last_run_status = 'running'`, `last_run_at = now()`.
2. Lookup routine by `routine_name` in the registry.
3. Invoke `routine(&ctx)` (system Ctx, no session).
4. On success: mark `last_run_status = 'ok'`, bump `run_count`, compute new `next_run_at`.
5. On `MeltDown`: mark `last_run_status = 'error'`, persist `last_error`, compute `next_run_at` (same schedule — fuses don't retry within a run; retries live inside the routine via inline `Crank` if needed).

## Lifecycle semantics

- **Enabled/disabled toggle:** DB flag. No restart required; runner respects on next poll.
- **Schedule change:** edit code, restart → reconcile updates the row.
- **Removal:** remove from code; next boot leaves the DB row in place (manually disable if you want it dormant).
- **Concurrency:** one run at a time per fuse. If a run takes longer than the interval, next run waits. No overlapping.
- **Missed runs:** if the process was down when `next_run_at` passed, the runner fires it once on next start, then resumes schedule. No catch-up bursts.

## Routine contract

A fuse dispatches to a routine with signature:

```rust
pub async fn run(ctx: &Ctx) -> Result<(), MeltDown>;
```

Fuses don't take input. They're triggered by time, not request data. The routine reads whatever state it needs via models.

Long retries acceptable (fuses aren't user-facing). Wrap inline `Crank` if useful; set generous deadlines.

```rust
// routines/sessions.rs
pub async fn cleanup_expired(ctx: &Ctx) -> Result<(), MeltDown> {
    Crank::backoff(5, Duration::from_secs(2))
        .deadline(Duration::from_secs(300))
        .run(|| models::sessions::delete_expired(&mut ctx.db().await?))
        .await?;
    Ok(())
}
```

## CLI surface

```
blast fuses list                        — table output
blast fuses toggle <name>               — flip enabled flag
blast fuses run <name>                  — trigger one immediate run (bypass schedule)
blast fuses logs <name>                 — show last N runs with errors
```

## Observability

Every run logs structured events via `cata_log!`:

```
fuse_run_started { name, attempt }
fuse_run_succeeded { name, duration_ms }
fuse_run_failed { name, duration_ms, error_type, error_message }
```

The runner is one of the legitimate logging surfaces (alongside transport — `MeltDown::IntoResponse`).

## Anti-patterns

**Business logic inline in a fuse callback:**
```rust
Fuse::named("foo").schedule(...).run(|ctx| async move {
    diesel::delete(...).execute(&mut conn).await?;
    Ok(())
})
```
Extract into a routine file. Fuses dispatch — they don't carry logic.

**Using fuses for request-response:**
Fire-and-forget background work. HTTP handlers don't wait for fuse results. User actions needing side-effects belong in the routine for that action.

**Registering the same name twice:**
Boot-time panic. Names are unique.

**Fuses calling other fuses' routines:**
Fine — routines are reusable regardless of who triggers them. A fuse-dispatched routine can be the same routine an HTTP handler dispatches.

## Related specs

- `SPEC_ARCHITECTURE.md` — `routes/fuses/` is one of the entry-point sub-dirs
- `SPEC_CRANK.md` — long-deadline retries acceptable inside fuse-dispatched routines
- `SPEC_MELTDOWN.md` — error reporting
- `SPEC_CONFIG.md` — `[fuses].poll_interval_secs` knob
