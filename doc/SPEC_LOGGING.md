# SPEC_LOGGING

Structured logging. Two layers: `cata_log!` macro + `#[track_caller]` wrappers over `tracing`, and `tower_http::TraceLayer` for per-request spans.

Authoritative implementation: `src/services/vendored/log.rs`.

`build.rs LOG:27` bans every `cata_log!`, `.log()`, and direct `tracing::*` call inside `src/views/`. Views render errors via `<ErrorBanner>` / toasts. Logging belongs at the surface (transport / fuses / explicit spawn site) so SSR + wasm don't double-count and user-facing copy doesn't leak into ops dashboards.

## `cata_log!` macro

```rust
cata_log!(Debug,   "schema_parser: parsed 12 tables");
cata_log!(Info,    "bootstrap: database pool initialized");
cata_log!(Warning, format!("missing .env: {}", e));
cata_log!(Error,   format!("flow failed: {}", err));
cata_log!(Trace,   "relay: tick");
```

Five levels: Trace, Debug, Info, Warning, Error. Each arm dispatches to a `#[track_caller]` wrapper that reads `std::panic::Location::caller()` and attaches `src.file` + `src.line` as structured fields on the emitted `tracing` event. Structured log output always carries the user's call site, not the logger file.

### `#[track_caller]` wrappers

```rust
pub fn log_debug(msg: impl AsRef<str>)
pub fn log_info(msg: impl AsRef<str>)
pub fn log_warn(msg: impl AsRef<str>)
pub fn log_error(msg: impl AsRef<str>)
pub fn log_trace(msg: impl AsRef<str>)
```

All `#[track_caller]`. Don't call directly — use `cata_log!` so the macro expansion resolves `caller()` at the actual user site.

### Standard structured fields

| Field | Source | Value |
|---|---|---|
| `src.file` | `Location::caller().file()` | relative source path |
| `src.line` | `Location::caller().line()` | line number |

App code may add extra fields by calling `tracing` directly:

```rust
tracing::info!(user_id = %ctx.session_user_id().unwrap_or(0), order_id = id, "order created");
```

Use `cata_log!` for plain text. Use `tracing::*` directly when attaching typed structured fields.

## Tower trace layer

Axum installs `tower_http::trace::TraceLayer` on every request. The middleware lives at `src/routes/http/middleware/trace.rs` (or analogous — check actual path). Per-request `tracing::Span` carries:

- `method`
- `uri`
- `status` (populated on response)
- `latency_ms` (populated on response)
- `request_id` — emitted in prod only (configurable)

Wired in `main.rs`:

```rust
ServiceBuilder::new()
    .layer(crate::routes::http::middleware::trace::make_trace_layer())
```

All `cata_log!` calls inside a request's async task are automatically associated with this span, so structured log backends correlate via `request_id`.

The error-handling middleware emits the per-request access log line (`200 OK - 0ms` style) at the end of `next.run()`. **Method and URI are NOT in the message body** — the span already attaches them as fields. Duplicating in the body produces noisy double-printed lines.

## Boot order: dotenv before tracing

`src/main.rs` MUST load `.env` BEFORE calling `init_tracing()`:

```rust
#[tokio::main]
async fn main() {
    if let Err(e) = dotenv::dotenv() {
        eprintln!("Could not load .env file: {}", e);
    }
    crate::services::vendored::log::init_tracing();
    crate::services::vendored::bootstrap::ignite().await;
    // ...
}
```

`init_tracing` calls `EnvFilter::try_from_default_env()` which reads `RUST_LOG`/`LOG_LEVEL` from the process env. `dotenv::dotenv()` populates env vars from `.env` but does NOT override existing ones. If you init tracing first, `.env` values are invisible — fallback default kicks in.

`bootstrap::ignite()` runs `dotenv` defensively too (idempotent), but `main.rs` should do it explicitly first so `init_tracing` sees the env.

## Subscriber init

```rust
tracing_subscriber::registry()
    .with(tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| "catalyst=debug,tower_http=debug,axum::rejection=trace".into()))
    .with(tracing_subscriber::fmt::layer())
    .init();
```

### JSON formatter

Production swaps the formatter for JSON:

```rust
.with(tracing_subscriber::fmt::layer().json())
```

Controlled by `LOG_FORMAT` env var (declared in `storage/blast/state/app.ron`):

| `LOG_FORMAT` | Formatter | Output |
|---|---|---|
| `text` (dev default) | `fmt::layer()` | Human-readable, colored |
| `json` (prod default) | `fmt::layer().json()` | Newline-delimited JSON for aggregators |

Blast scaffolds the conditional in `src/main.rs` on `blast new`. App.ron declares the env var with `EnvKind::Enum(&["text", "json"])`.

## Log level

Controlled via `LOG_LEVEL` env var (standard `tracing_subscriber::EnvFilter`).

Declared in `storage/blast/state/app.ron` as an enum env var with allowed values `["trace","debug","info","warn","error"]` and default `"info"`. At boot, `EnvFilter::try_from_default_env()` reads it. If unset or invalid, the fallback filter applies.

Fine-grained per-crate filtering (`RUST_LOG=catalyst=debug,tower_http=warn`) is also supported via the same `EnvFilter`.

## Single error surface

`MeltDown::IntoResponse` is the ONE place that logs per failed HTTP request. The fuse runner is the other logging surface (for background work). Spawn-tasks not tied to a request log at their spawn site or via `Ctx::system()` flow.

Layers below transport propagate via `?` ONLY. No `cata_log!`, no `.log()`. The breadcrumb (`origin` + `chain`) travels with the error to the surface and gets logged there. See `SPEC_MELTDOWN.md`.

## Anti-patterns

**`println!` / `eprintln!` in app code:**
All output goes through `tracing`. `println!` bypasses the subscriber and won't appear in JSON, won't carry span context, won't be filterable. Exception: Blast CLI uses its own `logger` module — dev tooling, not app code.

**`tracing::info!` directly for plain messages:**
Loses the `src.file` / `src.line` fields that `cata_log!` provides via `#[track_caller]`. Prefer `cata_log!` for plain-text sites; use `tracing::*` directly only when attaching extra structured fields.

**Logging inside `MeltDown::into_response`:**
The vendored `IntoResponse` impl calls `self.log()` once before serializing the body. Don't double-log at the call site if you're going to bubble with `?`.

**Logging from `src/views/`:**
LOG:27 panics. Errors render via `<ErrorBanner>` / toasts. If you genuinely need to log something view-side (rare — e.g. wasm-only console warning), call `MeltDown::log()` which is platform-aware (`web_sys::console::warn_1` on wasm).

## Related specs

- `SPEC_MELTDOWN.md` — error type; logging policy at surface
- `SPEC_SESSIONS.md` — middleware; session info attached to spans
- `src/services/vendored/log.rs` — authoritative implementation
