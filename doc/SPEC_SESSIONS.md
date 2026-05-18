# SPEC_SESSIONS

Opaque bearer token auth. Dual transport: cookies for web, `Authorization: Bearer` for mobile/API. Single DB-backed source of truth.

NOT JWT. Chosen explicitly because:

- Revocation is instant (delete a row).
- Mid-session permission changes propagate immediately.
- No refresh token choreography.
- No algorithm-confusion / key-rotation footguns.
- Claim staleness isn't a problem.
- Token payload isn't base64-visible to the client.

## DB table

```sql
CREATE TABLE sessions (
    id              BIGSERIAL PRIMARY KEY,
    user_id         BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    token_hash      BYTEA NOT NULL UNIQUE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    last_seen_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    expires_at      TIMESTAMPTZ NOT NULL,
    user_agent      TEXT,
    ip              INET,
    revoked         BOOLEAN NOT NULL DEFAULT false
);

CREATE INDEX sessions_token_hash_idx ON sessions (token_hash) WHERE NOT revoked;
CREATE INDEX sessions_user_id_idx ON sessions (user_id);
CREATE INDEX sessions_expires_at_idx ON sessions (expires_at) WHERE NOT revoked;
```

Token shape: `cb_<32 random base58 chars>`. Raw token shown to client once at creation. Only the SHA-256 hash is persisted.

## Token issuance

Routines call models + services; routes call routines. The login route delegates credential check + session creation:

```rust
// routines/auth.rs
pub async fn login(ctx: &Ctx, input: LoginInput) -> Result<LoginOutput, MeltDown> {
    ctx.require_anonymous()?;

    let user = find_user_by_credentials(ctx, &input.email, &input.password).await?;
    let outcome = create_session(ctx, &user, &input.meta).await?;
    Ok(outcome)
}

async fn find_user_by_credentials(ctx: &Ctx, email: &str, password: &str) -> Result<User, MeltDown> {
    let user = models::users::find_by_email(&mut ctx.db().await?, email).await?
        .ok_or_else(MeltDown::auth_rejected)?;
    if !services::vendored::crypto::verify_password(password, &user.password_hash)? {
        return Err(MeltDown::auth_rejected());
    }
    Ok(user)
}

async fn create_session(ctx: &Ctx, user: &User, meta: &RequestMeta) -> Result<LoginOutput, MeltDown> {
    let raw_token = services::vendored::crypto::generate_session_token();
    let token_hash = services::vendored::crypto::sha256(&raw_token);
    let expires_at = Utc::now() + Duration::from_secs(cfg().auth.session_ttl_secs);
    models::sessions::insert(&mut ctx.db().await?, &NewSession {
        user_id: user.id,
        token_hash,
        expires_at,
        user_agent: meta.user_agent.clone(),
        ip: meta.ip,
    }).await?;
    Ok(LoginOutput { token: raw_token, user: user.into_public(), expires_at })
}
```

## Transport integration

### Web (cookie)

After login, the route handler sets an httpOnly cookie:

```rust
// routes/http/auth.rs
pub async fn login(ctx: Ctx, jar: CookieJar, Json(input): Json<LoginInput>) -> Result<impl IntoResponse, MeltDown> {
    let outcome = crate::routines::auth::login(&ctx, input).await?;
    let cookie = Cookie::build((cfg().auth.session_cookie_name, outcome.token.clone()))
        .http_only(true)
        .same_site(SameSite::Lax)
        .max_age((outcome.expires_at - Utc::now()).to_std()?)
        .path("/")
        .build();
    Ok((jar.add(cookie), Json(SessionContext::from(outcome))))
}
```

**Don't set `Secure` in dev** — Firefox/Chrome silently drop Secure cookies on `http://` origins. Set conditionally in prod via the env-aware `cfg()`.

### Mobile / API (bearer)

Both `/api/auth/login` and `/api/auth/register` return `SessionContext` directly. Register mints a session inline so client is logged in immediately. `SessionContext.token` is `#[serde(skip_serializing, default)]` so the body never leaks the cookie token to JS.

Client stores token in Keychain / Keystore, sends on every request:

```
Authorization: Bearer cb_abc...
```

## Middleware

Middleware loads the token (if present) and constructs `Ctx`. Does NOT enforce authorization — that's the routine's job via `ctx.require_session()` / `ctx.require_role(...)`.

- No token → anonymous `Ctx`.
- Valid token → session-loaded `Ctx`.
- Invalid / expired / revoked token → **fall through to anonymous Ctx** (do NOT propagate `SessionInvalid`).

The fall-through matters: if middleware propagates `MeltDown::session_invalid` for any leftover cookie, the user can't log back in (login itself returns 401 because the stale cookie poisons the request). Pattern: catch the resolve error, log `Debug`, attach anonymous Ctx.

```rust
// routes/http/middleware/session_ctx.rs
pub async fn session_ctx<B>(
    State(pool): State<PgPool>,
    mut req: Request<B>,
    next: Next<B>,
) -> Result<Response, MeltDown> {
    let raw_token = match extract_token(req.headers(), req.cookies()) {
        None => {
            req.extensions_mut().insert(Ctx::anonymous(pool));
            return Ok(next.run(req).await);
        }
        Some(t) => t,
    };

    let ctx = match crate::services::vendored::session_hooks::resolve(pool.clone(), &raw_token).await {
        Ok(session_ctx) => session_ctx,
        Err(e) => {
            cata_log!(Debug, format!("stale session token: {}", e));
            Ctx::anonymous(pool)
        }
    };
    req.extensions_mut().insert(ctx);
    Ok(next.run(req).await)
}
```

Apply globally (not per-route). Every handler receives `Ctx`; routines decide auth.

`extract_token` checks:

1. `Authorization: Bearer <token>` header.
2. `cfg().auth.session_cookie_name` cookie.

First match wins.

## Revocation

### Single session (logout)

```rust
// routines/auth.rs
pub async fn logout(ctx: &Ctx) -> Result<(), MeltDown> {
    let session_id = ctx.require_session()?.id;
    models::sessions::revoke(&mut ctx.db().await?, session_id).await?;
    Ok(())
}
```

Route clears the cookie:

```rust
let jar = jar.add(Cookie::build((cfg().auth.session_cookie_name, ""))
    .max_age(Duration::ZERO)
    .path("/")
    .build());
```

### All sessions for a user

Used on password change, lost device, role revocation:

```rust
// routines/auth.rs
pub async fn revoke_all_for_user(ctx: &Ctx, user_id: i64) -> Result<(), MeltDown> {
    ctx.require_admin()?;
    models::sessions::revoke_all_for_user(&mut ctx.db().await?, user_id).await?;
    Ok(())
}
```

### Auto-prune expired

A fuse runs periodically:

```rust
// routes/fuses/prune_expired_sessions.rs
registry.add(
    Fuse::named("prune_expired_sessions")
        .schedule(Schedule::every(Duration::from_secs(3600)))
        .run(crate::routines::sessions::prune_expired)
);
```

```sql
DELETE FROM sessions WHERE expires_at < NOW() - INTERVAL '7 days';
```

Or mark `revoked = true` and keep rows for audit. Policy per app.

## Rotation

Sliding expiration: on each request, extend `expires_at` if `last_seen_at` is older than threshold. Keeps active users logged in; inactive ones time out.

Token rotation (new token issued) is less important since tokens are opaque + DB-validated. Compromised token → revoke, not rotate.

## WebSocket auth

Same middleware on WS upgrade:

```rust
let app = Router::new()
    .route("/ws", get(crate::routes::ws::upgrade::handler))
    .layer(middleware::from_fn(session_ctx));
```

Session attached to `WsSession.ctx`. Used by Relay subscription auth (`can_subscribe`).

## SSR session injection

`main.rs`'s Leptos mount passes a per-request closure that reads `axum::http::request::Parts` from leptos context, parses the session cookie, resolves it, and `provide_context::<Ctx>(ctx_with_session)`. Wasm side reads `window.__cata_session` synchronously from a `<script>` tag emitted during SSR. Same session both render paths → no flash-of-unauthed, no hydration mismatch.

See `SPEC_LEPTOS.md` § "SSR session injection".

## API key variant (future)

For machine-to-machine access: separate table (same shape as `sessions`, named `api_keys`, with `user_id` possibly null and `scopes` column). Same opaque token model, same SHA-256 hashing, same middleware pattern with a different table. Pending design.

## Anti-patterns

**JWT:**
Killed explicitly. Don't reintroduce.

**Storing raw tokens in DB:**
Always hash. If DB is compromised, plain tokens = account takeover.

**Token in URL:**
```
GET /api/orders?token=cb_abc...
```
Tokens leak via referrer, logs, analytics. Cookie or `Authorization` header only.

**`Secure` cookie over plain http://**:
Browsers silently drop it. Set `Secure` only in prod (env-aware).

**Propagating `SessionInvalid` from middleware:**
Poisons every request, makes re-login impossible. Catch, log Debug, fall through to anonymous.

**Over-long sessions:**
Default 7 days. For high-risk apps, shorter.

## Related specs

- `SPEC_MELTDOWN.md` — `SessionMissing` / `SessionExpired` / `SessionInvalid` variants
- `SPEC_RELAY.md` — WS auth reuses this middleware
- `SPEC_CONFIG.md` — `[auth].session_ttl_secs` + cookie name
- `SPEC_LEPTOS.md` — SSR session injection wire shape
