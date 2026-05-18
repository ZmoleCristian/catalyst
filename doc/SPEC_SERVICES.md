# SPEC_SERVICES

Stateless single-shot adapters and framework plumbing. Split into `vendored/` (framework, sync-overwriteable) and `custom/` (app, user-owned). Forbidden from importing `database`, `models`, `routines`, `routes` (LAYER:15).

## Layout

```
src/services/
├── vendored/        ← framework plumbing
│   ├── bootstrap.rs       ignite() — dotenv → tracing → load_config → install storages → register provider → pool init → fuses
│   ├── log.rs             cata_log! macro target + init_tracing subscriber bootstrap
│   ├── ctx.rs             Ctx — request context: pool, session, role, relay handle, require_* gates
│   ├── meltdown.rs        MeltType, MeltDown, MeltKind, MeltMessageProvider trait, OnceLock slot, register_provider
│   ├── crank.rs           Retry combinator — used inline at call sites
│   ├── crypto.rs          password hashing (argon2), sha256, generate_session_token
│   ├── session_hooks.rs   session resolve / claim / revoke hooks
│   ├── email.rs           lettre SMTP wrapper (gated behind catalyst.toml [features].email)
│   ├── external_http.rs   reqwest helpers + parse_retry_after
│   ├── file_processor.rs  FileProcessorRegistry + install + registry() accessor
│   ├── storage.rs         Storage put/get/delete (path-traversal safe), sandboxed under STORAGE_ROOT
│   ├── uploads.rs         allowed_ext + save_to_uploads — content-type sniff + per-user/year/month partitioned blob writes
│   ├── rate_limit.rs      in-memory rate limiter
│   └── time.rs            now_ms / Duration helpers
└── custom/          ← app adapters
    ├── meltdown.rs        AppProvider impl + KIND_* declarations (the ONLY place MeltKind::declare can appear)
    ├── file_processors.rs register_all(&mut FileProcessorRegistry) — app dispatches its image/pdf/etc processors
    └── …                  external API clients, vendor SDKs (0-5 typical)
```

## Vendored engine room

10 services cover everything every catalyst app needs but never edits directly.

| File | Surface | Pattern |
|---|---|---|
| `bootstrap.rs` | `ignite()` lifecycle | one-shot at `main()`; order matters (dotenv before tracing, register_provider before pool init) |
| `log.rs` | `cata_log!(Info, …)` macro | `#[track_caller]` wraps `tracing::*` so log lines carry `src.file` + `src.line` |
| `ctx.rs` | `Ctx` request context | passed through every layer; `require_session()`, `require_admin()`, `touch_row(table, id)`, `touch_list(table)`, `is_admin()`, `has_session()` |
| `meltdown.rs` | error machinery | see `SPEC_MELTDOWN.md` — split into plumbing here, app surface in `custom/meltdown.rs` |
| `crank.rs` | retry policies | `Crank::backoff(n, base).deadline(d).run(fut)` — call sites decide when to wrap; no separate `flows/` layer |
| `crypto.rs` | password + token | argon2 verify + sha256 + opaque session token mint |
| `session_hooks.rs` | session lifecycle | issue / validate / rotate / revoke; backed by `sessions` table |
| `email.rs` | SMTP | `Email::send_text(to, subject, body)` / `send_multipart(to, subject, text, html)` — split, no `Option<&str>` body |
| `external_http.rs` | reqwest helpers | `parse_retry_after(&Response) -> Result<Duration, MeltDown>` |
| `file_processor.rs` | processor registry | `OnceLock<FileProcessorRegistry>`; app installs via bootstrap |
| `storage.rs` | sandboxed blob IO | `STORAGE_ROOT`-rooted, rejects `..` paths |
| `uploads.rs` | multipart shape | `save_to_uploads(category_dir, stem, &bytes, ext)` → `/uploads/<dir>/<stem>_<ts>.<ext>` URL |
| `rate_limit.rs` | in-memory throttle | called from route middleware |
| `time.rs` | timestamps | UTC ms helpers |

### What's NOT in services/vendored

- ❌ Lettre/email machinery off by default (gated by `[features].email = true` in `catalyst.toml`).
- ❌ ClickSend / SMS / vendor SDKs — app concerns; live in `services/custom/`.
- ❌ Image processing — app concerns; register via the `FileProcessor` trait in `services/custom/file_processors.rs`.
- ❌ Any opinionated business-logic service.

## Extension pattern — trait + OnceLock provider

Apps extend vendored surfaces by implementing a trait + registering an impl at boot. The catalogue lives in app-owned code; framework never names app-specific concepts.

**MeltMessageProvider** — see `SPEC_MELTDOWN.md`. `services/custom/meltdown.rs` impls + `services/vendored/bootstrap::ignite()` calls `register_provider(Box::new(AppProvider))`. ERROR:29 + ERROR:31 enforce.

**FileProcessorRegistry** — see `SPEC_FILES.md`. `services/custom/file_processors.rs::register_all(&mut registry)` runs at boot; processors implement `FileProcessor` trait declared in `structs/vendored/services/file_processor.rs`.

## Custom adapters

`services/custom/` typically has 0-5 files:

- `meltdown.rs` — `AppProvider` + `KIND_*: MeltKind` declarations.
- `file_processors.rs` — `register_all` for image/pdf/etc processors.
- `<vendor>.rs` per external SDK (Stripe, ClickSend, S3 client, OpenAI, …).

Each is a stateless adapter. State lives in DB (per the state-hierarchy rule: DB > memory > FE).

## Service test doubles

Pure services (`crypto`, `time`, `rate_limit`) get `#[cfg(test)] mod tests` unit tests in-module.

Stateful adapters get test impls:
- `email.rs` — `InMemoryMailer` captures sent messages; tests assert against the outbox.
- `storage.rs` — `TmpDirStorage` backed by temp dir; no network.
- `external_http.rs` — `wiremock` for HTTP fixtures.

Everything touching DB → integration test via `with_test_tx`. See `SPEC_TESTING.md`.

## Render-service builders (where they live)

Runtime builders (`CardGridBuilder`, `TableBuilder`, `DetailBuilder`, `ListBuilder`, `FormBuilder`) are **view-layer** primitives, not services. They live in `src/views/vendored/builders/`. See `SPEC_LEPTOS.md`.

## Hard rules

- **Services are single-shot.** No retry — caller's job (Crank inline).
- **No DB import.** Service can't call models or query Postgres. Apps inject what's needed.
- **No struct definitions.** STRUCTS:22 — types live in `src/structs/`. `services/vendored/` has an exemption only for framework plumbing types (Ctx, MeltDown, Crank).
- **Extension via trait + OnceLock.** App registers impl at boot; runtime accessor returns `&'static dyn Trait`.

## Related specs

- `SPEC_ARCHITECTURE.md` — layer dep graph
- `SPEC_MELTDOWN.md` — error machinery split
- `SPEC_FILES.md` — file primitive (uploads + storage + processor)
- `SPEC_SESSIONS.md` — session token issuance
- `SPEC_LEPTOS.md` — view-layer render builders
