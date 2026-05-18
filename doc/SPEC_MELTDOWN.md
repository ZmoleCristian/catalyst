# SPEC_MELTDOWN

Unified error type. Plumbing in `src/services/vendored/meltdown.rs`; app surface in `src/services/custom/meltdown.rs`. The split is the whole point — sync-overwriteable framework infrastructure vs user-owned voice & catalogue.

## Two-file split

```
src/services/
├── vendored/meltdown.rs     ← framework plumbing, never edit
│   - MeltDown struct
│   - MeltType enum (core variants)
│   - MeltKind sealed newtype
│   - MeltMessageProvider trait
│   - OnceLock<Box<dyn MeltMessageProvider>> slot
│   - register_provider(Box<dyn MeltMessageProvider>)
│   - From<*> impls (Diesel, IO, env, json, etc.) — all #[track_caller]
│   - IntoResponse — single log site per failed request; serializes WireError
│   - default_message() — bland generic strings only
│
└── custom/meltdown.rs       ← app surface, user-owned forever
    - pub const KIND_*: MeltKind = MeltKind::declare("...");   (ONLY allowed place)
    - impl MeltDown { #[track_caller] pub fn <kind_helper>() -> Self { ... } }
    - pub struct AppProvider;
    - impl MeltMessageProvider for AppProvider { ... }
```

Plumbing changes when error infrastructure evolves — same for every app. Voice changes per app (which custom kinds exist, which constraint names map to which strings, what tone to use). Different cadences → different files → different ownership.

## `MeltType` (core variants — framework-owned)

```rust
pub enum MeltType {
    DatabaseConnection,
    DatabaseError,
    RecordNotFound,
    UniqueViolation,
    ForeignKeyViolation,
    CheckViolation,
    NotNullViolation,

    AuthRejected,
    SessionExpired,
    SessionInvalid,
    SessionMissing,
    InsufficientPermissions,

    ValidationFailed { fields: BTreeMap<String, Vec<String>> },
    BadRequest,

    Unauthorized,
    Forbidden,
    NotFound,
    Conflict,
    UnprocessableEntity,
    MethodNotAllowed,
    TooManyRequests,

    FileNotFound,
    FilePermissionDenied,
    FileOperationFailed,

    SerializationFailed,
    DeserializationFailed,
    ConfigurationError,
    EnvironmentError,
    ExternalServiceError,

    Custom(MeltKind),
}
```

Each core variant is HTTP-protocol-shaped (maps to a status code) or stdlib-shaped (env/IO). They're transport-layer concepts, not app-specific.

**`ValidationFailed { fields }` is the one payload-bearing variant.** Map is `field_name → Vec<error_string>` (BTreeMap for deterministic iteration). FE form layer reads the map directly into `<ValidatedInput>` widgets; no string parsing.

Constructors:
- `MeltDown::validation_failed(map)` — bulk multi-field.
- `MeltDown::validation_failed_field(field, msg)` — single-field shortcut.

Every other variant carries `details: String` (internal-only log breadcrumb) + `context: HashMap<String, String>` (typed metadata bag — constraint names, file ids, table names — used by AppProvider for routing).

## `MeltKind` — sealed newtype (app extension slot)

```rust
// services/vendored/meltdown.rs
pub struct MeltKind(&'static str);

impl MeltKind {
    pub const fn declare(s: &'static str) -> Self { Self(s) }
    pub const fn as_str(&self) -> &'static str { self.0 }
}
```

App declares kinds in ONE file:

```rust
// services/custom/meltdown.rs
pub const PHONE_VERIFICATION_REQUIRED: MeltKind = MeltKind::declare("phone_verification_required");
pub const DRAW_INDEX_OOB: MeltKind                = MeltKind::declare("draw_index_oob");
pub const ARGON2_HASH: MeltKind                   = MeltKind::declare("argon2_hash");
```

**Compile-time guarantee:** `MeltType::Custom("inline")` is a type error — `Custom` takes `MeltKind`, not `&str`. Minting a kind requires the explicit `MeltKind::declare(...)` call, visible in diffs.

**Build.rs guarantee (ERROR:28):** `MeltKind::declare(` is allowed ONLY in `src/services/custom/meltdown.rs`. Anywhere else → build panic. Forces catalogue locality.

**Framework ships zero kinds.** Every app kind is app-declared. The framework prescribes nothing about what app-specific errors exist.

Equality via the inner `&'static str`. Match arms compare against the consts:

```rust
MeltType::Custom(kind) if *kind == custom::meltdown::PHONE_VERIFICATION_REQUIRED => { ... }
```

## `MeltDown` struct

```rust
pub struct MeltDown {
    pub melt_type: MeltType,
    pub details: String,
    pub inline_message: Option<String>,       // instance-level override (use sparingly)
    pub context: HashMap<String, String>,
    pub retry_after: Option<Duration>,
    pub transient: bool,
    pub origin: String,                       // file:line via #[track_caller]
    pub chain: Vec<String>,                   // .context(msg) breadcrumbs
    pub source: Option<Arc<dyn Error + Send + Sync>>,
}
```

Constructors are all `#[track_caller]` — `origin` captures the user call site, not the framework file. `?` propagation hops appended to `chain` via `.context("looking up profile owner")`.

## Three-layer message authority

`MeltDown::user_message()` resolves through:

1. **Instance override** — `MeltDown::new(...).with_inline_message("...")`. Use only when framework's `From<X>` impl knows something the provider can't (e.g. body parse error from JsonRejection).
2. **App provider** — `AppProvider::user_message(&MeltDown) -> Option<String>`. The app voice.
3. **Framework default** — `default_message()` in vendored. Bland generics only ("Invalid credentials.", not "Incorrect email or password.").

```rust
impl MeltDown {
    pub fn user_message(&self) -> String {
        if let Some(s) = &self.inline_message { return s.clone(); }
        PROVIDER.get().and_then(|p| p.user_message(self)).unwrap_or_else(|| self.default_message())
    }
}
```

## `MeltMessageProvider` trait

```rust
pub trait MeltMessageProvider: Send + Sync {
    fn user_message(&self, m: &MeltDown) -> Option<String>;
}
```

Single method. Returns `Some(string)` to override; `None` to fall through to default.

App-side impl example:

```rust
// services/custom/meltdown.rs
pub struct AppProvider;

impl MeltMessageProvider for AppProvider {
    fn user_message(&self, m: &MeltDown) -> Option<String> {
        match &m.melt_type {
            MeltType::AuthRejected => Some("Incorrect email or password.".into()),
            MeltType::SessionExpired => Some("Your session has expired. Please sign in again.".into()),

            MeltType::Custom(kind) if *kind == PHONE_VERIFICATION_REQUIRED => {
                Some("Phone verification required. Verify your number from your profile.".into())
            }

            MeltType::UniqueViolation => match m.context.get("constraint").map(String::as_str) {
                Some("raffles_car_id_unique") => Some("This car already has a raffle.".into()),
                Some("users_email_key")       => Some("Email is already registered.".into()),
                _ => None,
            }

            _ => None,
        }
    }
}
```

**Storage:** `static PROVIDER: OnceLock<Box<dyn MeltMessageProvider>>`. Set once via `register_provider()` from `services/vendored/bootstrap::ignite()`. Double-registration panics.

**Locality (ERROR:29):** `impl MeltMessageProvider for` allowed ONLY in `src/services/custom/meltdown.rs`. One provider per app.

**Registration check (ERROR:31):** build.rs verifies `register_provider(` exists in `src/services/vendored/bootstrap.rs` or `src/main.rs`. Missing → build fails (silent feature degradation prevented).

## Builder API

```rust
MeltDown::new(MeltType::RecordNotFound, "user")
    .context("looking up profile owner")           // breadcrumb (pushed to chain)
    .with_context("table", "users")                 // typed kv for provider routing + JSON wire
    .with_context("id", user_id.to_string())
    .with_source(diesel_err)                        // Arc<dyn Error>
    .with_inline_message("That user was deleted.")  // skip provider, force this string
    .retry_after(Duration::from_secs(5))
    .mark_transient(true)
```

## Named constructors (vendored)

Core variant shortcuts:

```rust
MeltDown::db_connection("could not acquire pool")
MeltDown::record_not_found("user")
MeltDown::unique_violation("email")
MeltDown::auth_rejected()
MeltDown::session_expired()
MeltDown::session_invalid()
MeltDown::session_missing()
MeltDown::insufficient_permissions()
MeltDown::validation_failed(map)
MeltDown::validation_failed_field("email", "Invalid format")
MeltDown::bad_request("expected JSON body")
MeltDown::too_many_requests(Duration::from_secs(60))
```

App-kind helpers live in `custom/meltdown.rs`:

```rust
impl MeltDown {
    #[track_caller]
    pub fn phone_verification_required() -> Self {
        MeltDown::new(MeltType::Custom(PHONE_VERIFICATION_REQUIRED), "phone unverified")
    }
}
```

## HTTP status mapping

| Variant | Status |
|---|---|
| `AuthRejected`, `SessionExpired`, `SessionInvalid`, `SessionMissing`, `Unauthorized` | 401 |
| `InsufficientPermissions`, `Forbidden`, `FilePermissionDenied` | 403 |
| `ValidationFailed`, `UnprocessableEntity` | 422 |
| `BadRequest`, `CheckViolation`, `NotNullViolation` | 400 |
| `NotFound`, `RecordNotFound`, `FileNotFound` | 404 |
| `MethodNotAllowed` | 405 |
| `UniqueViolation`, `ForeignKeyViolation`, `Conflict` | 409 |
| `TooManyRequests` | 429 |
| `ExternalServiceError` | 503 |
| everything else (incl. `Custom`) | 500 |

`Custom(kind)` default = 500. Per-kind status overrides hang off `context["http_status"]` if needed.

## Classification

```rust
pub fn is_transient(&self) -> bool;   // true: DatabaseConnection, ExternalServiceError, TooManyRequests
pub fn is_permanent(&self) -> bool;   // true: validation, auth, not-found, conflict, serialization, config
pub fn category(&self) -> MeltCategory;
```

Used by `Crank` to decide retry. Default `Crank` classifier is `|e: &MeltDown| !e.is_permanent()`.

## Wire format — `WireError`

`services/vendored/meltdown.rs::IntoResponse for MeltDown` serializes:

```rust
pub struct WireError {
    pub code: u16,
    pub kind: String,        // "ValidationFailed" or "Custom:<kind_str>"
    pub message: String,     // resolved via 3-layer chain
    pub fields: BTreeMap<String, Vec<String>>,
    pub retry_after_secs: u32,
    pub context: BTreeMap<String, String>,
}
```

Sentinel-based: empty map = absent, `0` = absent. `serde(skip_serializing_if)` keeps wire payload tight; `default` makes deserialize tolerant. **No `Option<T>` on wire fields** (TYPE:26 consistency).

JSON example:

```json
{
  "code": 422,
  "kind": "ValidationFailed",
  "message": "Please fix the highlighted fields.",
  "fields": {
    "email": ["Required", "Must be a valid email"]
  }
}
```

Custom kinds:

```json
{
  "code": 500,
  "kind": "Custom:phone_verification_required",
  "message": "Phone verification required. Verify your number from your profile."
}
```

`structs/vendored/leptos/wire.rs` holds the `WireError` type + `WireError::into_meltdown()` for symmetric decoding on the wasm side. Unknown `Custom:<x>` kinds get `Box::leak`'d to obtain `&'static str` for the `MeltKind` reconstruction — small permanent allocation per unique unknown kind, negligible.

## Single error surface

`MeltDown::IntoResponse` is the ONE place that logs per failed HTTP request. Tower middleware wraps the request in a span carrying request id, route, method, etc. The error log line inherits all of that.

Layers below transport (services, models, routines) propagate via `?` ONLY. No `cata_log!`, no `.log()`. Views render errors via `<ErrorBanner>` / toasts — `LOG:27` panics on log calls inside `src/views/`.

**ERROR:30 boundary:** `.user_message()` is allowed in `src/routes/`, `src/views/`, `src/services/custom/meltdown.rs` (provider self-routing), `tests/`. Banned in `src/models/`, `src/routines/`, `src/services/vendored/`, `src/structs/`. Lower layers don't render for humans.

## Build.rs enforcement (ERROR:28–32)

| Lint | Rule |
|---|---|
| `ERROR:28` | `MeltKind::declare(` only in `src/services/custom/meltdown.rs` (plus vendored decl path + WireError decoder for runtime unknown kinds) |
| `ERROR:29` | `impl MeltMessageProvider for` only in `src/services/custom/meltdown.rs` |
| `ERROR:30` | `.user_message()` only in transport/views surfaces |
| `ERROR:31` | `register_provider(` must appear in bootstrap or main |
| `ERROR:32` | `MeltType::Custom("inline")` regex defence-in-depth (sealed newtype catches it at compile time, this is belt-and-braces) |

## `From` impls (framework-owned)

```rust
impl From<diesel::result::Error> for MeltDown;
impl From<diesel::ConnectionError> for MeltDown;
impl From<std::io::Error> for MeltDown;
impl From<std::env::VarError> for MeltDown;
impl From<axum::extract::rejection::JsonRejection> for MeltDown;
impl From<bcrypt::BcryptError> for MeltDown;
// ... all #[track_caller]
```

`From<DieselError>` populates `context["constraint"]`, `context["table"]`, `context["column"]` so AppProvider can route to user-facing strings.

**NOT present:**
- `From<&str>` / `From<String>` — force explicit typing.
- `From<anyhow::Error>` — force opt-in to a specific variant.

## Anti-patterns

- **Stuffing into `Custom`** without declaring a `KIND_*` const → ERROR:28 panic.
- **Inline `MeltType::Custom("foo")`** → won't compile (sealed newtype); ERROR:32 catches regression if newtype ever drops.
- **`impl MeltMessageProvider for X` outside `custom/meltdown.rs`** → ERROR:29 panic.
- **`.user_message()` in a routine/model** → ERROR:30 panic.
- **Custom per-flow error enums** — one app-wide `MeltDown`. Bridge external errors via `From<X>` impls.
- **Logging inside `into_response`** — handled by the single-surface contract; don't double-log.

## Related specs

- `SPEC_ARCHITECTURE.md` — layer rules, surface boundary
- `SPEC_LOGGING.md` — `cata_log!` + tower span + single-surface log site
- `SPEC_SESSIONS.md` — `Session*` variants used by middleware
- `SPEC_CRANK.md` — `is_transient()` / `is_permanent()` consumed by retry classifier
- `SPEC_VALIDATORS.md` — `ValidationFailed { fields }` payload shape
