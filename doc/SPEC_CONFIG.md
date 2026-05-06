# SPEC_CONFIG

Three-source topology:

1. **`catalyst.toml`** — non-secret runtime config (single TOML file, parsed once at boot into `AppConfig`)
2. **`.env`** — secrets + per-environment overrides (DATABASE_URL, SMTP_*)
3. **`storage/blast/state/*.ron`** — codegen IR (read by Blast, never by the runtime app)

Single-crate Leptos app: there is no `frontend/` tree. SSR + wasm both compile from `src/`.

## File Layout (user's app)

```
my-app/
├── Cargo.toml                  (main app — single crate, cdylib + bin)
├── catalyst.toml               (runtime config; FE-visible app.name, pagination, ws, fuses, etc.)
├── build.rs                    (lint engine: LAYER:*, LEPTOS:*, ERROR:*, TYPE:*, LOG:*, DEAD:* families)
├── .env                        (DATABASE_URL + SMTP_* secrets, gitignored)
├── .env.example                (template, optional)
├── .gitignore                  (ignores .env, target/, storage/uploads/, storage/fuses/*.log)
├── src/                        (app code)
│   ├── main.rs                 (~12 lines: bootstrap::ignite + transport::serve)
│   ├── bootstrap.rs            (cfg() + ignite() — dotenv + tracing + load + migrate + pool + fuses)
│   ├── meltdown.rs / cata_log.rs / crank.rs / ctx.rs (top-level utility modules)
│   ├── structs/{generated,custom,vendored}/
│   ├── database/               (db.rs + auto_migrate.rs + schema.rs — no generated/ subdir)
│   ├── models/{generated,custom,vendored}/
│   ├── services/{custom,vendored}/   (no generated/ subdir — services are hand-written adapters)
│   ├── routines/{generated,custom,vendored}/
│   ├── flows/{generated,custom,vendored}/
│   ├── views/{builders,components,signals}/{generated,custom,vendored}/
│   └── transport/{http,ws,fuses,leptos}/{generated,custom,vendored}/
├── migrations/                 (Diesel migration SQL files)
└── storage/
    ├── blast/
    │   └── state/
    │       ├── app.ron             (app-level state: pages, nav, fuses, services, env spec)
    │       └── resources/
    │           ├── users.ron       (per-resource: fields, verbs, auth, gen_level, validators, etc.)
    │           └── orders.ron
    ├── fuses/                  (runtime fuse logs, gitignored)
    └── uploads/                (runtime user uploads, gitignored)
```

## State File Format: RON

All Blast state files use [RON](https://github.com/ron-rs/ron) (Rusty Object Notation).

- Serde-derive compatible: Blast parses to typed Rust structs.
- Line-diffable: one field per line; `git diff` is readable.
- No invisible whitespace sensitivity.
- Each file carries `schema_version: N`; Blast auto-upgrades old files on load.

RON files live under `storage/blast/state/`. The `storage/` directory is for runtime + tooling artifacts; the `blast/state/` subtree is Blast's exclusive territory.

## State File Ownership

| File | Mutated by | Read by |
|------|-----------|---------|
| `storage/blast/state/app.ron` | Blast TUI (`blast gen app`) | Blast codegen |
| `storage/blast/state/resources/<name>.ron` | Blast TUI (`blast gen resource`) | Blast codegen |
| `src/<layer>/generated/` | `blast gen all` | Rust compiler |
| `.env` | Developer/ops (hand-edit or `blast env set`) | Runtime app |
| `.env.example` | `blast gen all` | Developers |

## Sources of Truth

| Concern | Where |
|---------|-------|
| Per-resource shape/flows/WS/admin hints | `storage/blast/state/resources/<name>.ron` |
| Project name | `storage/blast/state/app.ron` |
| Env var spec | `storage/blast/state/app.ron` |
| Global default struct derives | `storage/blast/state/app.ron` |
| FE lint rules | `storage/blast/state/app.ron` |
| Admin actions | `storage/blast/state/app.ron` |
| Runtime values / secrets | `.env` |
| DB schema (physical truth) | `src/database/schema.rs` (regenerated from migrations) |
| Rust deps | `Cargo.toml` (tool-imposed) |
| Frontend deps | `frontend/package.json` (tool-imposed) |

No `Catalyst.toml`. No alternative config file. No overlap.

## Workflow: Explicit Two-Step

State mutation and code generation are intentionally separate steps:

1. **TUI mutates state** — `blast gen resource orders` opens the dialoguer wizard, writes `storage/blast/state/resources/orders.ron`.
2. **Codegen regenerates** — `blast gen all` reads all RON files + `schema.rs`, stomps `src/<layer>/generated/`, emits FE types.

Never automatic. Always explicit. The user sees exactly what changed (state diff), then explicitly re-generates.

Power users may edit `.ron` files directly. Blast re-reads on next `blast gen all`.

## Stale Codegen Guard

Every generated file header carries the SHA-256 hash of the source state file:

```rust



```

`build.rs` verifies: for each generated file, re-hashes the corresponding state file and fails the build if the hash mismatches. Result: `cargo build` hard-fails with a clear message if the user edited a state file but forgot to run `blast gen all`.

## `.env` Role

Anything the RUNTIME app reads: `.env`. Anything CODEGEN reads: RON state files. No mixing.

```bash

DATABASE_URL=postgres://catalyst:hunter2@localhost/catalyst_dev
SESSION_SIGNING_KEY=<32+ random bytes>
STRIPE_API_KEY=sk_test_abc123...

PORT=8000
LOG_LEVEL=debug
MAINTENANCE_MODE=false
RATE_LIMIT_PER_MIN=60

PUBLIC_BASE_URL=http://localhost:8000
```

Flip a value, restart the binary, done. No rebuild.

## `.env.example` Auto-Generation

Blast reads the env var spec from `app.ron`, emits:

```bash


DATABASE_URL=postgres://user:pass@host/db
SESSION_SIGNING_KEY=<generate with: openssl rand -hex 32>


PORT=8000
LOG_LEVEL=info
MAINTENANCE_MODE=false
RATE_LIMIT_PER_MIN=60
```

Template is always in sync with the state spec. Never hand-maintained.

## Escape Hatch

Anything the TUI cannot express, hand-write directly in `src/<layer>/`. No `raw_rust` field in RON state — that would leak the DSL problem into the state files. If you need behavior beyond what the state model supports, add a file at the layer root and wire it in the layer's `mod.rs`.

Two-tier ownership: `<layer>/generated/` is Blast-owned (rewritten on `blast gen`); everything else in the layer is user-owned forever — Blast never reads, touches, deletes, or renames it.

## Path Conventions (Not Configurable)

Blast bakes paths into itself. No config for:

- `migrations/` directory location
- `src/database/schema.rs` generated file location
- `src/structs/generated/`, `src/models/generated/`, `src/flows/generated/` output dirs
- `storage/blast/state/` state file root
- `frontend/src/generated/` output dir

If a user needs a non-standard layout, they fork Blast.

## `catalyst.toml`

Non-secret runtime config. One file at the project root, parsed into `crate::structs::vendored::config::AppConfig` at boot via `bootstrap::load_config(...)`. Accessed everywhere via `crate::cfg() -> &'static AppConfig` (panics if `bootstrap::ignite()` hasn't run; on wasm the parse is keyed off a `BAKED_TOML = include_str!("../catalyst.toml")` constant so the FE has the same shape).

Key sections:

```toml
[app]
name = "Catalyst"   # branded everywhere on the FE: <Title>, AppShell/AuthCard kickers, docs brand.
                    # Defaults to "Catalyst" in the framework; blast new <project> rewrites this
                    # to the project name on scaffold (3-line Cargo.toml swap + 1-line app.name swap).

[features]
email = false       # toggles whether [email] section is required + the smtp service is wired.

[database]
max_pool_size = 10  # url comes from DATABASE_URL env (#[serde(skip)])

[auth]
session_ttl_secs = 604800
session_cookie_name = "session"

[pagination]
default_page = 1
default_page_size = 25
max_page_size = 200

[rate_limit]
auth_max = 5
auth_window_secs = 60

[ws]
outbound_queue_depth = 64
backoff_initial_ms = 250
backoff_cap_ms = 8000

[fuses]
poll_interval_secs = 1

[ui]
filter_debounce_ms = 250
theme_cookie_name = "theme"

[health]
pool_timeout_ms = 500

[custom]
# crate::structs::custom::config::UserConfig — hand-rolled, user-owned.

# [email]              # only required when [features].email = true
# port = 587
# tls = true
```

Secrets (`DATABASE_URL`, `SMTP_HOST`, `SMTP_USER`, `SMTP_PASS`, `SMTP_FROM`) come from `.env`; the corresponding TOML fields are `#[serde(skip)]` and are populated by `bootstrap::load_config()` after the TOML parse from `required_env(KEY)` calls.

## What's Deleted / Not Used

Not present in Catalyst's model:
- `catalyst_primer` sub-crate — dead. State lives in `storage/blast/state/resources/`.
- `catalyst_blueprint` sub-crate — dead. State lives in `storage/blast/state/app.ron`.
- `target/primer/*.json` IR files — dead. RON files are the IR.
- `target/blueprint/*.json` IR files — dead.
- `frontend/` Vue/Vite tree — dead. Single-crate Leptos compiles to host (SSR) and wasm32 (hydration) from one `src/`.
- `[codegen.hooks]` — hooks in generated code are banned
- `[assets.htmx]` — HTMX killed from stack
- `[required_env] JWT_SECRET` — JWT killed, sessions use opaque tokens stored in DB
- `database/generated/` — empty subdir, deleted; `database/` has no codegen tier
- `services/generated/` — empty subdir, deleted; services are stateless adapters, never codegen'd
- Path configuration — baked convention

## Daily Workflows

**Flip a runtime setting** (log level, maintenance mode):
```
vim .env
# save, restart binary
```

**Change app-level config** (new env var, new lint rule, new default derive):
```
blast gen app     # TUI; updates storage/blast/state/app.ron
blast gen all     # re-emits generated code, .env.example, Governor config
cargo build
```

**Add or modify a resource:**
```
blast gen resource orders     # TUI; writes storage/blast/state/resources/orders.ron
blast gen all                 # regenerates all derived code
cargo build
```

**Nuke from orbit:**
```
blast gen all     # regenerates everything from state files + schema.rs
```

## Related Specs

- `SPEC_ARCHITECTURE.md` — where generated files land
- `blast/doc/SPEC_BLAST_COMMANDS.md` — command surface around these
- `blast/doc/SPEC_CODEGEN.md` — how Blast consumes state files + schema.rs
