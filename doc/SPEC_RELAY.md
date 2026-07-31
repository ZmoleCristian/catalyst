# SPEC_RELAY

WebSocket multiplexer + pub/sub. Lives in `src/routes/ws/` (handler) + `src/services/vendored/` (registry). One WS connection per authenticated session; all topics multiplex over it.

## Why multiplex

Opening one WS per resource subscription (orders, users, presence) creates N sockets per page, N TCP connections, N reconnect loops. Multiplexed single socket: one connection per session, subscribes dynamically to any topic. Shared reconnect logic.

## Protocol

```
client → server: {"op": "subscribe",   "topic": "orders:customer:42"}
client → server: {"op": "unsubscribe", "topic": "orders:customer:42"}
client → server: {"op": "ping"}

server → client: {"topic": "orders:customer:42", "event": {"type": "Changed", "row": {...}}}
server → client: {"op": "ack",   "topic": "orders:customer:42"}
server → client: {"op": "error", "topic": "...", "reason": "forbidden"}
server → client: {"op": "pong"}
```

Topics are string-valued: `{resource}:{scope_kind}:{scope_value}`. Examples:

- `orders:customer:42`
- `presence:team:all`
- `users:id:7`
- `orders:row:42`
- `orders:list`

Topic grammar derives from `ws_events` declarations in the Primer. Typed helpers construct topics; user code never builds raw topic strings by hand.

## Connection lifecycle

1. Client opens WS at `/ws` with auth (cookie or `Authorization: Bearer`).
2. Server validates session via the same middleware as HTTP; attaches `Ctx`.
3. Client sends subscribe messages for topics it wants.
4. Server per subscription: runs `can_subscribe()` auth check for that topic type.
5. On DB write matching a subscribed topic, the routine calls `ctx.touch_row(table, id)` or `ctx.touch_list(table)` after commit.
6. On unsubscribe or disconnect, server removes subscriptions.
7. Server keeps `session_id → HashSet<topic>` in memory.
8. Periodic ping/pong keeps connection alive; auto-reconnect in the FE client.

WS frame handlers live in `src/routes/ws/`. Per LAYER:11, they call routines — never models, services, or DB directly.

## Subscription authorization

Per WS-enabled Primer, user writes a `can_subscribe` impl:

```rust
impl WsAuth for OrderTopic {
    async fn can_subscribe(ctx: &Ctx, topic: &OrderTopic) -> bool {
        match topic {
            OrderTopic::Customer { customer_id } => {
                ctx.current_user_matches(*customer_id) || ctx.is_admin()
            }
        }
    }
}
```

`Ctx` is the universal session handle. The WS handler receives it on upgrade and passes it to `can_subscribe`.

- `true` → server adds the subscription, emits `{"op":"ack"}`.
- `false` → server emits `{"op":"error","reason":"forbidden"}`, doesn't add.

Blast scaffolds a stub for each WS-enabled resource. User fills in auth.

## Publish driver

Two supported drivers, per-Primer:

### App-layer (default)

Routines call `ctx.touch_row("orders", id)` / `ctx.touch_list("orders")` after successful commit:

```rust
pub async fn add_line_item(ctx: &Ctx, order_id: i64) -> Result<LineItem, MeltDown> {
    let mut conn = ctx.conn().await?;
    let item = models::line_items::insert(&mut conn, order_id).await?;
    ctx.touch_row("orders", order_id);
    Ok(item)
}
```

`touch_row` / `touch_list` publish a sentinel payload (`serde_json::Value::Null`). FE `use_live_resource` only cares about frame arrival, not payload — re-fetches from DB on every frame (per the state-hierarchy rule).

Simple. Fast. Only fires when writes go through routines. Changes from outside the app (raw SQL, migrations, admin consoles) won't publish.

### Postgres LISTEN/NOTIFY (opt-in)

For resources where changes come from outside the app layer, declare `ws_driver: "postgres"` in the Primer. Blast generates Postgres triggers on the table that `pg_notify` on change. Catalyst opens a LISTEN connection and routes notifies to relay channels.

Heavier infrastructure. Catches ALL changes regardless of source.

## Channel primitive

```rust
pub struct Channel<T: Serialize + Clone + Send + Sync + 'static> {
    topic: String,
    _phantom: PhantomData<T>,
}

impl<T> Channel<T> {
    pub fn publish(&self, event: T);
    pub fn subscribers_count(&self) -> usize;
}

pub fn channel<T>(topic: impl Into<String>) -> Channel<T>;
```

Internally backed by tokio broadcast channels. Topic → `broadcast::Sender<T>` map in the `Relay` app-state singleton.

## Per-session state

```rust
pub struct WsSession {
    pub ctx: Ctx,
    pub subscriptions: HashSet<String>,
    pub sender: mpsc::Sender<WsMessage>,
}
```

Per-connection while WS is open. On close, subscriptions are cleaned up.

## Leptos consumption

Pages opt into a topic via `use_live_resource(loader, topic)` from `src/views/vendored/signals/`. The helper opens a single multiplexed `/ws` connection per page mount, sends a `Subscribe` frame for the given topic, and re-runs `loader` on every inbound frame — payload-agnostic, DB-reconciliation per the rule below. Closes on owner cleanup with exponential backoff reconnect (250ms → 8s cap) for in-page disconnects.

Builders integrate via `.refetch_topic("orders:list")`. Same plumbing — the builder re-fetches when the topic fires.

## Reconnect — DB reconciliation

No in-memory replay buffer. Server does not record missed events.

Protocol on reconnect:

1. `WsClient` detects disconnect (socket error or ping timeout).
2. Exponential backoff (initial 250ms, cap 8s — configurable via `catalyst.toml [ws]`).
3. Open new connection, re-authenticate via cookie/bearer.
4. Re-send subscribe messages for all previously-active topics.
5. Server responds with `{"op":"ack","topic":"..."}` after `can_subscribe` check.
6. On ack, consumer re-fetches current state via HTTP from DB.
7. Consumer replaces local reactive data with fresh DB snapshot.

The re-fetch in step 6 is mandatory. Closes the gap that opened during disconnect.

**Why no replay buffer:**

- Fewer failure modes (no buffer overflow, no ordering ambiguity).
- "FE state is a war crime" — replaying events to reconstruct state is client-side state accumulation in disguise.
- Re-fetch is cheap at target scale (≤10K users, single VPS).

**Consequence:** if a client was offline for 10 minutes and 50 rows changed, it sees all 50 in the re-fetch. Doesn't receive 50 individual events. Correct — DB reflects current truth.

## FE reconciliation patterns

Per `DB > memory > FE state` rule, WS events do not drive client state directly.

### Pattern A — re-fetch on event (default)

WS event "orders:row:42 changed" → consumer re-GETs `/api/orders/42`. DB is authoritative.

### Pattern B — full-row push

Event payload IS the entire `OrderPublic` row. Consumer replaces local copy. Still DB-sourced; skips the round-trip. Pick via Primer `ws_payload: FullPublicRow`.

**Not allowed:** partial payloads like `{"op":"delete","id":42}` where FE infers DB state by mutating local arrays. FE-state-driven; banned.

## Typed events

Each WS-enabled resource gets a typed event enum:

```rust
pub enum OrderEvent {
    Changed(OrderPublic),
    Deleted { id: i64 },
}
```

Wire shape (server → client):

```json
{
  "topic": "orders:customer:42",
  "event": { "type": "Changed", "row": { ... } }
}
```

Wasm side deserializes via shared types. No stringly-typed event dispatch.

## Topic scope

Primer declares topic partitioning via `topic_scope`:

- `Global` — topic = `"<r>:all"`
- `PerRow` — topic = `"<r>:row:<id>"`
- `ScopedTo("field")` — topic = `"<r>:<field>:<value>"`
- `UserId` — topic = `"<r>:user:<session.user_id>"`
- `RoleGated(["admin"])` — topic = `"<r>:admin"`

Dictates topic shape and who can subscribe (via `can_subscribe`).

## Anti-patterns

**WS handler calling models directly:**
```rust
async fn handle_message(ctx: &Ctx, msg: WsMsg) {
    models::orders::update_status(&mut conn, msg.id, msg.status).await?;  // BAD — LAYER:11
}
```
WS handlers are entry points. One message → one routine call.

**Publishing ephemeral state:**
```rust
relay::publish(ChatEvent::UserTyping { user_id })  // belongs to a Presence pattern, not Relay
```
Typing indicators aren't in DB. Different pattern, not Relay's contract.

**Subscribing without auth check:**
The compiler requires a `WsAuth` impl per topic type before registration. Stub scaffolded; user fills it in.

**Many sockets per page:**
One `WsClient` singleton per session. Subscribe to many topics over one socket.

**Multi-process without Postgres driver:**
If the app runs multiple processes, app-layer publish only reaches subscribers on the same process. Switch resources' Primer to `WsDriver::Postgres` or accept single-process.

## Status

Relay is off by default — set `[features] ws = true` in `catalyst.toml` to mount `/ws`.

The Primer-declared knobs referenced above (`ws_driver`, `ws_payload`, `topic_scope`) are
design intent, not shipped: the Postgres LISTEN/NOTIFY driver and the codegen that would
emit typed topic enums are unimplemented. What works today is the multiplexed socket,
subscription auth, and app-layer `touch_row` / `touch_list` publish.
