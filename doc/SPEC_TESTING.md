# SPEC_TESTING

Testing strategy. Real Postgres, transaction rollback, integration-first. No DB mocks.

## Core principle

Mocking the DB tests nothing useful. DB is the canonical state store — tests hit it for real. Any test passing against a mock but failing against Postgres is a false negative. Prior incident: mock/prod divergence masked a broken migration that reached production.

## Test DB

- **Dev:** scratch DB named `<appname>_test_<pid>` on local Postgres.
- **CI:** disposable Postgres container; `DATABASE_URL_TEST` points at it.
- `blast test` creates the test DB, runs all migrations, runs the suite, drops the DB on exit.
- Migrations run on the test DB before every invocation. Stale schema → test failure, not silent skip. Safety net working.

## Transaction rollback harness

Each test runs inside a Postgres transaction that rolls back on completion. ~10× faster than schema-per-test; isolation without teardown SQL.

```rust
async fn with_test_tx<F, Fut>(f: F)
where
    F: FnOnce(TestConn) -> Fut,
    Fut: Future<Output = ()>,
{
    let mut conn = test_pool().await.get().await.unwrap();
    conn.begin_test_transaction().await.unwrap();
    f(conn).await;
    // implicit rollback on conn drop
}
```

Tests run **serially by default** — rollback on a shared pool isn't parallel-safe. Fast enough at target scale.

### Limits

- Tests spanning multiple DB connections need a separate schema. Opt-in: `#[blast_test(schema_per_test)]` (future).
- Tests verifying Postgres triggers or deferred constraints may need full commit. Handle when encountered.

## What gets tested

The 6 layers map onto test types:

| Layer | Test type | Setup |
|---|---|---|
| `structs/` | unit (`#[cfg(test)] mod tests`) | none — pure types + derive output |
| `services/` (pure: crypto, time, rate_limit) | unit | none |
| `services/` (stateful: email, storage, external_http) | unit with test doubles | `InMemoryMailer`, `TmpDirStorage`, `wiremock` |
| `models/` | integration | `with_test_tx` |
| `routines/` | integration | `with_test_tx` (call routine, assert returned values + DB state) |
| `routes/` (http) | integration | `axum::ServiceExt::oneshot` end-to-end through middleware |
| `routes/` (ws) | integration | tokio-tungstenite client against test server |
| `views/` | manual via dev server + fantoccini (e2e/) | not unit-tested; Leptos render asserts via fantoccini |

## Per-routine baseline

```rust
#[tokio::test]
async fn test_get_user_baseline() {
    with_test_tx(|conn| async move {
        let user = fixtures::create_user(&conn, Default::default()).await.unwrap();
        let ctx = Ctx::with_conn(conn.clone());
        let result = crate::routines::users::get(&ctx, user.id).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap().id, user.id);
    }).await;
}
```

User adds edge-case assertions alongside.

## Per-route baseline

```rust
#[tokio::test]
async fn test_get_user_route_baseline() {
    with_test_tx(|conn| async move {
        let user = fixtures::create_user(&conn, Default::default()).await.unwrap();
        let app = create_test_app(conn.clone());
        let response = app
            .oneshot(
                Request::builder()
                    .uri(format!("/api/users/{}", user.id))
                    .header("Authorization", format!("Bearer {}", test_session_token(&conn, user.id).await))
                    .body(Body::empty()).unwrap()
            )
            .await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
    }).await;
}
```

Fires through full middleware → handler → routine chain. No mocked handler; real routine execution, real DB write, real response.

## Fixtures via routines

Test setup calls routines (or thin fixture helpers that call routines). Raw `INSERT INTO` is banned in test setup.

```rust
// tests/fixtures/users.rs
pub async fn create_user(conn: &TestConn, overrides: UserOverrides) -> Result<User, MeltDown> {
    let ctx = Ctx::anonymous_with_conn(conn.clone());
    crate::routines::auth::register(&ctx, RegisterInput {
        email: overrides.email.unwrap_or_else(|| format!("test-{}@example.com", Uuid::new_v4())),
        password: overrides.password.unwrap_or_else(|| "testpassword123".to_string()),
        ..Default::default()
    }).await
}
```

Fixtures are thin. They delegate to routines. If a routine breaks, fixtures break first — loud signal before the actual test asserts.

Fixtures live in `tests/fixtures/<resource>.rs`.

## Service test doubles

- **Email** — `InMemoryMailer` captures sent messages; tests assert against the outbox.
- **Storage** — `TmpDirStorage` backed by temp dir; no network.
- **External HTTP** — `wiremock` for HTTP fixtures.
- **Rate-limit** — already in-memory in production; no swap needed.

Everything touching DB → integration test via `with_test_tx`.

## E2E (browser)

`e2e/` is a separate workspace member with fantoccini (rust webdriver) + geckodriver/chromedriver. Headless browser drives real registration / login / page navigation flows against a running dev server.

```
e2e/
├── Cargo.toml
└── src/
    └── bin/
        ├── smoke.rs              boot + welcome page sanity
        ├── auth_flow.rs          register → logout → login → /api/auth/me
        └── …                     more specific flows
```

Run via `cargo leptos end-to-end` or `blast e2e` (wraps the same). Server boots, e2e binaries execute against `http://127.0.0.1:8000`, exit codes signal pass/fail.

Hydration regressions caught via `window.__e2e_console` capture (injected hook draining `console.error` + `unhandledrejection`). Fingerprint match on `"hydration"`, `"panicked"`, `"expected a marker node"` fails the run.

## Command surface

```
blast test                   # full suite (creates test DB, migrates, runs, drops)
blast test <filter>          # matching tests (cargo test -- <filter>)
blast test --no-drop         # keep test DB (inspect state)
blast e2e                    # cargo leptos end-to-end wrapper
```

## CI recipe

```yaml
services:
  postgres:
    image: postgres:16
    env:
      POSTGRES_PASSWORD: test
      POSTGRES_DB: app_test
    ports: ["5432:5432"]

env:
  DATABASE_URL_TEST: postgres://postgres:test@localhost/app_test

steps:
  - run: blast test
  - run: blast e2e
```

No schema import needed — `blast test` runs migrations fresh.

## Anti-patterns

**Mocking the DB layer:**
Mock passes, Postgres fails. Use real DB in transaction.

**`INSERT INTO` in fixtures:**
Bypasses routines, skips validation, doesn't fire Relay events. Use `fixtures::create_<thing>(...)`.

**Sharing DB state between tests:**
Each test gets its own transaction. Never share across tests; the rollback boundary IS the test.

**Asserting on `MeltDown::default_message()`:**
Default messages are bland generics meant to be overridden by provider. Assert on `melt_type` variant + `context` keys, not on message string.

## Related specs

- `SPEC_ARCHITECTURE.md` — layer rules; routines call models + services; tests call routines
- `SPEC_MELTDOWN.md` — `MeltDown` returned by routines; assert on variant
- `SPEC_SERVICES.md` — test-double implementations
