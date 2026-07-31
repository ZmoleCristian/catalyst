# SPEC_CRANK

Retry combinator. Lives in `src/services/vendored/crank.rs`. Used **inline at call sites that genuinely need retry** — external API calls, idempotent writes, network blips. Most routine→model paths don't wrap; they call directly.

There is no `flows/` layer. Crank is a tool, not a layer.

## Metaphor

Engines crank the starter until they fire. `Crank::run(...)` invokes an async closure until it succeeds or the policy exhausts.

## Constructors

```rust
Crank::none()                                  // single attempt, no retry
Crank::backoff(3, Duration::from_millis(500))  // exp backoff, default classifier
Crank::fixed(5, Duration::from_secs(1))        // fixed delay, default classifier
Crank::new(custom_policy)                      // escape hatch — requires .classify(...)
```

The first three set a default classifier; `Crank::new` requires explicit `.classify(...)` (panics on `.run()` if missing).

## Default classifier

```rust
|e: &MeltDown| !e.is_permanent()
```

Retry on every error EXCEPT permanent ones. Permanent set (from `MeltDown::is_permanent()`):

- Validation: `ValidationFailed`, `BadRequest`, `UnprocessableEntity`, `MethodNotAllowed`
- Auth: `AuthRejected`, `Unauthorized`, `Forbidden`, `InsufficientPermissions`
- Sessions: `SessionMissing`, `SessionInvalid`, `SessionExpired`
- Not found: `NotFound`, `RecordNotFound`, `FileNotFound`
- Conflicts: `Conflict`, `UniqueViolation`, `ForeignKeyViolation`, `CheckViolation`, `NotNullViolation`
- Permission: `FilePermissionDenied`
- Marshaling: `SerializationFailed`, `DeserializationFailed`
- Setup: `ConfigurationError`, `EnvironmentError`

Everything else (DB connection blips, external service hiccups, IO errors, `Custom`) retries. `Crank::none()` keeps `|_| false` — never retries.

## Builder methods

```rust
Crank::backoff(3, Duration::from_millis(500))
    .classify(|e| e.is_transient())            // override classifier
    .deadline(Duration::from_secs(10))         // overall time budget
    .on_attempt(|n, e| cata_log!(Warning, format!("retry {} : {}", n, e)))
    .on_giveup(|n, e| cata_log!(Error, format!("gave up after {}: {}", n, e)))
    .run(|| external::charge(card, amount))
    .await?;
```

| Method | Required | Meaning |
|---|---|---|
| `Crank::none()` | — | single-attempt |
| `Crank::backoff(attempts, base)` | — | exp backoff + default classifier |
| `Crank::fixed(attempts, delay)` | — | fixed delay + default classifier |
| `Crank::new(policy)` | yes | full control; chain `.classify(...)` |
| `.classify(closure)` | depends | override classifier |
| `.deadline(Duration)` | — | overall time budget |
| `.on_attempt(closure)` | — | sync hook before each retry (not the first attempt) |
| `.on_giveup(closure)` | — | sync hook when retries exhaust |
| `.run(closure)` | yes | invokes; returns `Result<T, MeltDown>` |

Closure signature: `FnMut() -> impl Future<Output = Result<T, MeltDown>>`. Called at least once; re-called on retryable failures.

## Retry-After override

When the call returns `Err(MeltDown { retry_after: Some(d), .. })`, Crank uses `d` as the next sleep instead of the policy's `delay(attempt_no)`. Useful when upstream sends `Retry-After` header (429, 503).

`services::vendored::external_http::parse_retry_after(&resp)` extracts the header into a `Duration`.

```rust
let resp = reqwest::Client::new().post(url).send().await
    .map_err(|e| MeltDown::external_service(format!("upstream: {}", e)))?;

if resp.status() == 429 {
    let retry = parse_retry_after(&resp).unwrap_or(Duration::from_secs(60));
    return Err(MeltDown::too_many_requests(retry));
}
```

## Policies (low-level)

For `Crank::new(...)` callers:

```rust
ExpBackoff::new(max_attempts, base).with_jitter().with_cap(Duration::from_secs(10))
FixedDelay::new(max_attempts, delay)
Immediate::new(max_attempts)
```

Custom policies implement `RetryPolicy`:

```rust
pub trait RetryPolicy {
    fn max_attempts(&self) -> usize;
    fn delay(&self, attempt: usize) -> Duration;
}
```

## Deadline behavior

After each failure, Crank checks `elapsed + next_delay >= deadline`. If so, returns the last error without waiting or retrying. Aggressive deadlines on user-facing paths; generous on background fuses.

## Hook semantics

- `on_attempt(n, err)` fires BEFORE attempt `n` (so the first call doesn't trigger; only retries do).
- `on_giveup(n, err)` fires once after all attempts exhaust (or deadline hits).

Hooks are synchronous — keep them tiny. For logging/metrics, not async side-effects.

## Where to put Crank

| Site | Wrap? |
|---|---|
| `routes/` HTTP handler calling a routine | If the routine itself doesn't retry and the operation is idempotent + worth retrying, inline a Crank wrap. |
| `routes/` WS frame handler | Same. |
| fuse callback (registered in the fuse registry) | Long deadlines acceptable (background work). |
| `routines/` calling an external service (Stripe, SMS, S3) | Inline Crank wrap in the routine — that's where the retry decision is most informed. |
| `routines/` calling models for DB writes | Generally no — DB conflicts (`UniqueViolation`) are permanent; connection blips are rare. |
| `models/` calling Diesel | No. Models are atomic single-shot. |
| `services/` | No. Services are stateless adapters; callers decide retry. |
| `views/` | No (and `LAYER` rules forbid the import path anyway). |

## Examples

### Payment routine

```rust
pub async fn charge(ctx: &Ctx, input: ChargeInput) -> Result<Receipt, MeltDown> {
    ctx.require_role(UserRole::Member)?;

    Crank::backoff(3, Duration::from_millis(200))
        .deadline(Duration::from_secs(15))
        .on_attempt(|n, e| cata_log!(Warning, format!("retrying charge {}: {}", n, e)))
        .run(|| services::stripe::charge(&input.card, input.amount))
        .await
}
```

### Trivial routine (no retry)

```rust
pub async fn register(ctx: &Ctx, input: RegisterInput) -> Result<UserPublic, MeltDown> {
    // direct call — no Crank
    let mut conn = ctx.conn().await?;
    let user = models::users::insert(&mut conn, &input.into()).await?;
    Ok(UserPublic::from(user))
}
```

`Crank::none()` is NOT mandatory anywhere. Wrap only when retry is genuinely useful.

### Fuse-dispatched routine

```rust
// routines/cleanup.rs — dispatched by a registered fuse
pub async fn prune_expired_sessions(ctx: &Ctx) -> Result<(), MeltDown> {
    Crank::backoff(5, Duration::from_secs(2))
        .deadline(Duration::from_secs(300))
        .run(|| async {
            let mut conn = ctx.conn().await?;
            models::sessions::delete_expired(&mut conn).await
        })
        .await?;
    Ok(())
}
```

## Anti-patterns

**Wrapping every call by reflex:**
```rust
Crank::none().run(|| routines::foo::run(ctx, input)).await
```
Overhead with no benefit. Just call directly.

**Retrying validation errors:**
```rust
Crank::backoff(3, ...).classify(|_| true).run(...)  // BAD — retries 400/422/Conflict
```
Default classifier excludes permanent errors. Forcing `|_| true` only when you genuinely know retrying every error is correct.

**Long retry loops in hot paths:**
```rust
Crank::backoff(10, Duration::from_secs(1)).run(...)  // BAD on a 500ms-budget request
```
Set `.deadline(...)` aggressively for sync request paths.

## See also

Crank lives in `src/services/vendored/crank.rs` and is inlined at call sites in
`routines/` and `routes/`. Its retry decisions read `MeltDown::is_transient()` /
`is_permanent()` / `retry_after` — see `src/services/vendored/meltdown.rs`.
