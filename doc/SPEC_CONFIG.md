# SPEC_CONFIG

Three-source topology:

1. **`catalyst.toml`** — non-secret runtime config (TOML, parsed once at boot into `AppConfig`)
2. **`.env`** — secrets + per-environment overrides (`DATABASE_URL`, `SMTP_*`, etc.)
3. **`storage/blast/state/*.ron`** — codegen IR (read by Blast, never by the runtime app)

Single-crate Leptos app: no `frontend/` tree. SSR + wasm compile from one `src/`.

## File layout

```
my-app/
├── Cargo.toml                ← main app (cdylib + bin)
├── catalyst.toml             ← runtime config (FE-visible app.name, pagination, ws, fuses, ui)
├── build.rs                  ← lint engine (LAYER / STRUCTS / ERROR / TYPE / LOG / LEPTOS / DEAD / DECOMPOSITION)
├── diesel.toml
├── catalyst-derive/          ← proc-macro crate
├── style/
│   ├── tokens.scss
│   ├── base.scss
│   ├── main.scss
│   └── generated/            ← stylance output (gitignored, build.rs writes stub)
├── .env                      ← gitignored
├── .env.example              ← committed template
├── .gitignore
├── src/
│   ├── main.rs               ← ~12 lines: ignite + serve
│   ├── lib.rs
│   ├── database/             ← pool, schema.rs (regenerated), auto_migrate
│   ├── models/               ← flat
│   ├── routines/             ← flat
│   ├── routes/               ← flat (http/ ws/ fuses/ sub-dirs for grouping)
│   ├── services/{vendored,custom}/
│   ├── structs/{vendored,custom}/
│   └── views/{vendored,custom}/
├── migrations/               ← hand-written Diesel SQL
├── e2e/                      ← fantoccini binaries (optional)
└── storage/
    ├── blast/
    │   └── state/
    │       ├── app.ron       ← app-level state (env spec, pages, nav)
    │       └── resources/
    │           ├── users.ron
    │           └── …
    ├── fuses/                ← runtime fuse logs (gitignored)
    └── uploads/              ← runtime user uploads (gitignored)
```

**No `<layer>/generated/` directories.** Codegen output lands in `vendored/`. The state hash check guards against drift (see below).

## State file format: RON

All Blast state files use [RON](https://github.com/ron-rs/ron).

- Serde-compatible: typed Rust structs.
- Line-diffable: one field per line.
- Each file carries `schema_version: N`; Blast auto-upgrades older files on load.

RON files live under `storage/blast/state/`. Blast's exclusive territory.

## State file ownership

| File | Mutated by | Read by |
|---|---|---|
| `storage/blast/state/app.ron` | Blast wizard / hand edit | Blast codegen |
| `storage/blast/state/resources/<name>.ron` | `blast migration` wizard / hand edit | Blast codegen |
| `src/structs/vendored/<r>.rs` (codegen) | `blast gen all` | Rust compiler |
| `.env` | Developer / ops | Runtime app |
| `.env.example` | `blast gen all` | Developers |

## Sources of truth

| Concern | Where |
|---|---|
| Per-resource shape (fields, verbs, validators, list options) | `storage/blast/state/resources/<name>.ron` |
| App name (FE brand) | `catalyst.toml [app].name` |
| Env var spec | `storage/blast/state/app.ron` |
| Runtime values / secrets | `.env` |
| Non-secret runtime config (pagination, fuses, ui) | `catalyst.toml` |
| DB schema (physical truth) | `src/database/schema.rs` (regenerated from migrations) |
| Rust deps | `Cargo.toml` |
| CSS tokens | `style/tokens.scss` |

No `Catalyst.toml`. No alternative config files.

## Workflow: explicit two-step

State mutation and codegen are separate steps:

1. **State write** — wizard or hand-edit writes the RON.
2. **Codegen** — `blast gen all` reads RON + `schema.rs`, regenerates everything under `vendored/`.

Never automatic. Power users hand-edit RON directly; Blast re-reads on next `blast gen all`.

## Stale codegen guard

Each generated file header carries the SHA-256 hash of the source state file. `build.rs` re-hashes the state file on every build and fails if the hash mismatches the marker. Result: `cargo check` hard-fails with a clear message if state was edited but codegen wasn't run.

## `.env` role

Anything the RUNTIME reads → `.env`. Anything CODEGEN reads → RON state files. No mixing.

```bash
# .env
DATABASE_URL=postgres://catalyst:hunter2@localhost/catalyst_dev
SESSION_SIGNING_KEY=<32+ random bytes>

# optional SMTP (only if [features].email = true in catalyst.toml)
SMTP_HOST=smtp.example.com
SMTP_PORT=587
SMTP_USER=...
SMTP_PASS=...
SMTP_FROM="noreply@example.com"

PORT=8000
LOG_LEVEL=debug
LOG_FORMAT=text
RATE_LIMIT_PER_MIN=60
PUBLIC_BASE_URL=http://localhost:8000
```

Flip a value, restart the binary, done. No rebuild.

## `.env.example` auto-generation

Blast reads the env var spec from `app.ron` and emits `.env.example`. Template stays in sync with the state spec; never hand-maintained.

## Escape hatch

Anything the wizard cannot express, hand-write directly in `src/<layer>/`. No `raw_rust` field in RON state — that would leak DSL problems into state files. If you need behavior beyond what the state model supports, add a file at the layer root and wire it in the layer's `mod.rs`.

Two-tier ownership:
- `vendored/` is Blast-owned (rewritten on `blast gen`).
- Everything else is user-owned forever — Blast never reads, touches, deletes, or renames it.

## Path conventions (not configurable)

Blast bakes paths:

- `migrations/` directory location
- `src/database/schema.rs` file location
- `storage/blast/state/` state file root

If a user needs a non-standard layout, they fork Blast.

## `catalyst.toml`

Non-secret runtime config. Parsed into `crate::structs::vendored::config::AppConfig` at boot via `bootstrap::load_config(...)`. Accessed everywhere via `crate::cfg() -> &'static AppConfig` (panics if `ignite()` hasn't run). On wasm, a `BAKED_TOML = include_str!("../catalyst.toml")` constant gives the FE the same shape.

```toml
[app]
name = "Catalyst"
# branded everywhere on the FE: <Title>, AppShell kickers, brand topbar.
# Default in the framework is "Catalyst"; `blast new <project>` rewrites this
# on scaffold (3-line Cargo.toml swap + 1-line app.name swap).

[features]
email = false       # toggles whether [email] section is required + smtp service is wired

[database]
max_pool_size = 10  # url comes from DATABASE_URL env (#[serde(skip)])

[auth]
session_ttl_secs = 604800       # 7 days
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

# [email]   # only required when [features].email = true
# port = 587
# tls = true
```

Secrets (`DATABASE_URL`, `SMTP_*`) come from `.env`; corresponding TOML fields are `#[serde(skip)]` and populated by `load_config()` via `required_env(KEY)`.

## What's deleted / not used

- `frontend/` Vue/Vite tree — dead. Single-crate Leptos compiles to host (SSR) and wasm32 (hydrate) from one `src/`.
- `catalyst_primer` sub-crate — dead. State lives in `storage/blast/state/resources/`.
- `catalyst_blueprint` sub-crate — dead. State lives in `storage/blast/state/app.ron`.
- `target/primer/*.json` / `target/blueprint/*.json` IR — dead. RON is the IR.
- `[codegen.hooks]` — hooks in generated code are banned.
- `[assets.htmx]` — HTMX killed.
- `JWT_SECRET` — JWT killed; sessions are opaque DB-backed tokens.
- `database/generated/`, `services/generated/` — deleted; no codegen tier at those layers.
- `<layer>/generated/` everywhere — codegen lands in `vendored/`.

## Daily workflows

**Flip a runtime setting** (log level, maintenance mode):
```
vim .env
# save, restart binary
```

**Change app-level config** (new env var, branding):
```
vim catalyst.toml          # for app.name, pagination, ws, ui
vim storage/blast/state/app.ron  # for new env vars
blast gen all              # re-emits .env.example
cargo build
```

**Add or modify a resource:**
```
blast migration            # wizard; writes storage/blast/state/resources/<name>.ron
blast gen all              # regenerates derived code
cargo check
```

## Related specs

- `SPEC_ARCHITECTURE.md` — layer rules
- `SPEC_PRIMER.md` — per-resource RON shape
- `SPEC_LOGGING.md` — `LOG_LEVEL` / `LOG_FORMAT` env vars
- `blast/doc/SPEC_BLAST_COMMANDS.md` — `blast` subcommand surface
