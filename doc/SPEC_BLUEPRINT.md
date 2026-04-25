# SPEC_BLUEPRINT

App-level typed config. One Blueprint per Catablast app. Everything Catalyst-toml used to hold lives here in typed Rust.

## Location

```
blueprint/
├── Cargo.toml              (depends on catalyst_blueprint)
└── src/
    ├── lib.rs              (aggregate + IR emit binary)
    ├── manifest.rs         (project name, env vars, defaults)
    ├── fe_lint.rs          (frontend lint rule config)
    └── sparks.rs           (sparks list + pinning)
```

`blast gen blueprint` compiles the sub-crate, runs the IR emitter, writes JSON to `target/blueprint/*.json`. Blast downstream reads that IR.

## What a Blueprint Defines (complete list)

1. **Manifest** — project name, environment policies, env var spec, global default struct derives
2. **FE lint config** — rule toggles, LOC limits, exempt file globs, whitelist snippets
3. **Sparks** — declared extensions with git URLs, versions, feature flags

A blueprint does NOT define: per-resource fields/flows (those are primers), paths (convention), secrets (those are `.env`).

## Manifest (`blueprint/src/manifest.rs`)

```rust
use catalyst_blueprint::prelude::*;

pub fn manifest() -> Manifest {
    Manifest::new("catablast_demo")
        .environment_policy(EnvPolicy::new()
            .allowed([Env::Dev, Env::Prod])
            .default(Env::Dev)
        )
        .env_vars(EnvSpec::new()
            .required("DATABASE_URL", EnvKind::PgUrl)
            .required("SESSION_SIGNING_KEY",
                EnvKind::SecretKey.min_len(32))
            .optional("PORT", EnvKind::Port)
                .default("8000")
            .optional("LOG_LEVEL",
                EnvKind::Enum(&["trace", "debug", "info", "warn", "error"]))
                .default("info")
            .optional("MAINTENANCE_MODE", EnvKind::Bool)
                .default("false")
            .optional("RATE_LIMIT_PER_MIN",
                EnvKind::U32.min(1).max(10_000))
                .default("60")
        )
        .struct_derive_defaults([
            "Debug", "Clone",
            "Queryable", "Identifiable",
            "Serialize", "Deserialize",
        ])
        .struct_import_defaults([
            "serde::{Serialize, Deserialize}",
            "diesel::{Queryable, Identifiable}",
        ])
}
```

### What this gives you

- **Compile-time validation** of env declarations (bad `EnvKind`, missing required var → compile error in blueprint)
- **Boot-time validation** when the app starts: if `.env` is missing a required var or the value doesn't match the kind, the app fails loudly with a specific error
- **Typed accessors at runtime:** `env::log_level()` returns `LogLevel` enum, not `String`; `env::maintenance_mode()` returns `bool`
- **Auto-generated `.env.example`** — Blast emits a template file from the spec, always in sync
- **Global default struct derives** applied to every generated struct unless per-primer overrides

### Env kinds available

- `EnvKind::String`
- `EnvKind::Bool`
- `EnvKind::U16`, `U32`, `U64`
- `EnvKind::Port`
- `EnvKind::Duration` (parses "5s", "200ms", "1h")
- `EnvKind::PgUrl` (validates postgres:// URL shape at boot)
- `EnvKind::Url`
- `EnvKind::SecretKey` (with `.min_len()`)
- `EnvKind::Enum(&[&str])` — fixed set of allowed strings
- `EnvKind::Json<T: DeserializeOwned>` (escape hatch for structured config)

## FE Lint (`blueprint/src/fe_lint.rs`)

```rust
use catalyst_blueprint::prelude::*;

pub fn fe_lint() -> FeLintConfig {
    FeLintConfig::default()
        .max_lines_per_sfc(600)
        .max_lines_per_fn(120)
        .hairline_border_rem("0.0625rem")
        .exempt_color_files(["src/plugins/primevue.ts"])
        .exempt_px_files([
            "src/plugins/primevue.ts",
            "src/styles/tokens.css",
            "src/styles/base.css",
        ])
        .whitelist_snippet("schema.org")
        .whitelist_snippet("xmlns=\"http://www.w3.org/2000/svg\"")
        .deny_rule(Rule::ConsoleLog)
        .deny_rule(Rule::InlineStyle)
        .deny_rule(Rule::RawRemOutsideTokens)
        .deny_rule(Rule::TypeAny)
        .deny_rule(Rule::TsIgnore)
        .deny_rule(Rule::SilentFallback)
        .deny_rule(Rule::IconClassOutsideIconsFile)
}
```

Rule list and semantics are specified in `blast/doc/SPEC_GOVERNOR.md`. Blueprint merely configures which rules are enabled and with what parameters.

## Sparks (`blueprint/src/sparks.rs`)

```rust
use catalyst_blueprint::prelude::*;

pub fn sparks() -> Vec<Spark> {
    vec![
        Spark::git("github.com/tragdate/spark-rate-limit")
            .tag("v0.3.1")
            .features(["redis-backend"]),
        Spark::git("github.com/tragdate/spark-email")
            .branch("main")
            .env_require(["SMTP_HOST", "SMTP_USER", "SMTP_PASS"]),
    ]
}
```

Sparks are still in active design — treat this section as provisional until `sparks/CLAUDE.md` is written.

## Admin Actions (`blueprint/src/admin_actions.rs`)

Per-table custom action buttons in the admin shell. Appears as buttons in the admin detail view for a given resource. Each action invokes a named flow when clicked.

```rust
use catalyst_blueprint::prelude::*;

pub fn admin_actions() -> AdminActions {
    AdminActions::new()
        .resource("users", |r| r
            .action("Resend Welcome Email",  "users::resend_welcome_email")
            .action("Suspend Account",       "users::suspend_account")
            .action("Force Password Reset",  "users::force_password_reset")
        )
        .resource("orders", |r| r
            .action("Refund Order",          "orders::issue_refund")
            .action("Resend Confirmation",   "orders::resend_confirmation")
        )
}
```

Each `.action(label, flow_name)` pair declares:
- **`label`** — button text in the admin UI. Keep short (≤ 40 chars).
- **`flow_name`** — fully-qualified flow path in the user's app (`"resource::flow_fn_name"`). Blast validates this resolves to a real function in `flows/` at codegen time; unknown flow names are a codegen error, not a runtime error.

### What Blast generates

For each declared action:
- Admin detail view gets a button with the label.
- Button click fires `POST /admin/{resource}/{id}/actions/{action_slug}` (slug = kebab-case label).
- Route handler calls the named flow with `(ctx, id)` input.
- Flow result: success → redirect to detail view with success flash; `MeltDown` → display error inline.

The user must ensure the target flow accepts `(ctx: &Ctx, id: i64) -> Result<(), MeltDown>` (or equivalent typed ID). Blast does not generate the flow bodies — only the admin route wiring.

### Scope

Admin actions are ops tooling, not app features. The generated routes are under `/admin/` which is guarded by the admin-role middleware. App users do not see these buttons.

For complex multi-step admin operations (forms, confirmation dialogs), write a custom admin page in `frontend/src/custom/admin/`. Admin actions cover the one-click case.

## Aggregation (`blueprint/src/lib.rs`)

```rust
pub mod manifest;
pub mod fe_lint;
pub mod sparks;

pub fn emit_ir() -> BlueprintIr {
    BlueprintIr::new()
        .with_manifest(manifest::manifest())
        .with_fe_lint(fe_lint::fe_lint())
        .with_sparks(sparks::sparks())
}

fn main() {
    let ir = emit_ir();
    ir.write_json(std::path::Path::new("target/blueprint"))
        .expect("blueprint IR emission failed");
}
```

`blast gen blueprint` runs this binary. Writes `target/blueprint/manifest.json`, `target/blueprint/fe_lint.json`, `target/blueprint/sparks.json`.

## Regeneration Behavior

- Blueprint changes → `blast gen blueprint` → updates IR
- IR changes → Blast regenerates anything derived (`.env.example`, Governor config embedded in Vite plugin wrapper, spark manifests)
- No custom code in `blueprint/` gets stomped — every file is user-owned
- Blueprint builds independently from the main app crate; a broken blueprint doesn't break anything else, just fails blueprint rebuild

## Relationship to `.env`

| Concept | Lives in |
|---------|----------|
| **What env vars exist + their types + defaults** | `blueprint/src/manifest.rs` (typed, compile-checked) |
| **Actual values on this machine** | `.env` (runtime, not committed) |
| **Template for new environments** | `.env.example` (auto-generated from blueprint) |

Rule: anything read at **boot time** → `.env`. Anything read at **codegen time** → blueprint (or primer). Never overlap.

## Why Typed Rust (Not TOML)

- TOML config had already accumulated: dead `[assets.htmx]`, killed `required_env = ["JWT_SECRET"]`, empty `[codegen.hooks]`, redundant `[codegen.structs.ignore]` — classic drift
- Typed Rust gives the compiler a role in catching bad config
- `blast gen blueprint` is only slightly heavier than vim + save. Worth it for compile-enforced safety
- Agents writing blueprints get real compiler errors
- `.env` stays as the quick-flip file for ops

## Related Specs

- `SPEC_PRIMER.md` — per-resource config (companion sub-crate)
- `SPEC_CONFIG.md` — full config topology, why two sub-crates, why zero TOML
- `SPEC_MELTDOWN.md` — error type that env validation uses
- `blast/doc/SPEC_GOVERNOR.md` — FE lint rule implementation
