# SPEC_PRIMER

Per-resource **policy overlay**. One Primer per resource (table). Defines HOW a resource is exposed, not WHAT shape it has.

**Primer does not own schema.** Schema is owned by SQL migrations; `src/database/schema.rs` (Diesel's output) is the authoritative source of Rust field types.

## Location

User's app has a `primer/` sub-crate:

```
primer/
├── Cargo.toml          (depends on catalyst_primer + the app's schema crate)
└── src/
    ├── lib.rs          (aggregate + IR emit binary)
    ├── users.rs
    ├── orders.rs
    └── posts.rs
```

Each `.rs` file attaches policy to one existing table.

`blast gen primer` compiles the sub-crate, runs the IR emitter, writes JSON to `target/primer/{resource}.json`. Blast downstream reads that IR **and** `schema.rs`.

## What a Primer Defines (complete list)

1. **Target table** — the table this policy attaches to (must exist in `schema.rs`; otherwise IR emit fails).
2. **Field variant membership** — which columns appear in Public/Admin/Insertable/Patch shapes. No field types here; those come from `schema.rs`.
3. **App-level validation overlay** (optional per field) — max_len stricter than DB, regex, enum mappings for JSON columns, custom typed-as for `jsonb` columns.
4. **Exposed flow verbs** — list/get/create/update/delete, per-verb auth hints, per-verb modifiers.
5. **WebSocket event declarations** — which column changes emit events, payload shape, topic scope.
6. **Per-resource codegen overrides** (rare) — override default struct derives, imports.

A Primer does NOT define:
- Column presence, column types, DB constraints, indexes, defaults (all in SQL migrations)
- Project-wide env, default derives (those are Blueprint)
- FE lint rules (Blueprint)

## Authoritative sources

| Thing | Owned by | Read by |
|-------|----------|---------|
| Column existence, type, nullability | SQL migrations → `schema.rs` | Blast codegen |
| Default values, CHECK constraints, indexes, triggers, FKs | SQL migrations | Postgres |
| Field variant membership (Public/Admin/…) | Primer | Blast codegen |
| App-level validation (regex, enum mapping) | Primer | Blast codegen |
| Flow enablement, auth hints | Primer | Blast codegen |
| WS events, topic scope | Primer | Blast codegen |

## Builder API

```rust
use catalyst_primer::prelude::*;

pub fn users() -> Contract {
    Contract::attach("users")
        // FIELD POLICIES (columns must exist in schema.rs)
        .field("id",             Policy::variants([DB, Public, Admin]))
        .field("email",          Policy::variants([DB, Insertable, Patch, Public, Admin])
                                     .max_len(255)
                                     .pattern(patterns::EMAIL))
        .field("password_hash",  Policy::variants([DB]))         // never leaves backend
        .field("role",           Policy::variants([DB, Admin])
                                     .typed_as::<UserRole>())    // JSON-ish mapping hint
        .field("created_at",     Policy::variants([DB, Public, Admin]))

        // FLOWS (opt-in per verb)
        .flows(Flows::new()
            .list()
                .auth_required()
                .paginated()
                .filtered_by(["role", "created_at"])
            .get()
                .auth_required()
            .update()
                .auth_required()
                .scoped_to("id")                   // session user_id == row.id
            .delete()
                .admin_only()
            // NOTE: no .create() — custom signup flow handles public registration
        )

        // WEBSOCKET EVENTS (optional)
        .ws_events(WsEvents::new()
            .emit_on_change_of(["role"])
            .payload(WsPayload::FullPublicRow)
            .scope(WsScope::TopicParam("id"))
        )
}
```

**Columns declared in Primer but missing in `schema.rs`:** IR emitter errors out at compile/codegen time. Compile-time drift detection is free.

**Columns in `schema.rs` not referenced in Primer:** ignored. No codegen pipeline for them; accessible only via hand-written `models/custom/` code or `sql_query`. Legit for audit logs, analytics tables, etc.

## Field Variants

Each field declares which variants it appears in. Blast generates struct types per variant by cross-referencing `schema.rs` field types.

| Variant | Purpose | Shape |
|---------|---------|-------|
| `DB` | Physical DB row | Queryable / AsChangeset from Diesel |
| `Insertable` | POST body for create | Accepted from FE; validated |
| `Patch` | PATCH body for update | All fields optional |
| `Public` | Response body for public reads | FE-visible shape |
| `Admin` | Response body for admin reads | Includes admin-only columns |

Standard combinations:
- Field in all variants: `variants([DB, Insertable, Patch, Public, Admin])`
- Never exposed (password hash, internal refs): `variants([DB])`
- Read-only (`id`, `created_at`): `variants([DB, Public, Admin])`
- Admin-only: `variants([DB, Admin])`

Future variants (when needed): `List` (index-page shape), `Detail` (deep-fetch shape), `Filters` (query param shape).

## Field Policy Modifiers

**App-level validation (not DB-level):**
- `.max_len(n)` — stricter than DB varchar limit
- `.min_len(n)`
- `.pattern(&str)` — regex, validated at transport layer
- `.min(n).max(n)` — numeric bounds
- `.enum_values(&[...])` — whitelist for text columns
- `.typed_as::<T>()` — for `jsonb` columns, declares Rust type used in codegen

**Variant adjustments:**
- `.readonly_in(variant)` — appears but cannot be written (e.g. `created_at` in Public)
- `.hidden_in(variant)` — excluded from the variant

Note: `.nullable()`, `.default(...)`, `.max_len(255)` **as schema concerns** are not here — those live in the SQL migration.

## Flows Declaration

Opt-in per verb. V1 verbs: `list`, `get`, `create`, `update`, `delete`.

**Auth hints (pick one per flow):**
- `.public()` — no auth
- `.auth_required()` — valid session
- `.admin_only()` — admin role
- `.scoped_to(field)` — session user_id matches `row.{field}` (ownership check)
- `.roles(["editor", "admin"])` — allow list

**List modifiers:**
- `.paginated()` — auto-add offset/limit query params
- `.filtered_by(["col", "col"])` — whitelist of filterable columns (must exist in schema.rs)

**Complex auth (team membership, conditional, etc):** don't declare the verb. Write a custom flow in `flows/custom/`.

## WebSocket Events

Opt-in per resource. Integrates with `Relay` (see `SPEC_RELAY.md`).

```rust
.ws_events(WsEvents::new()
    .emit_on_change_of(["status", "updated_at"])
    .payload(WsPayload::FullPublicRow)   // or WsPayload::IdOnly
    .scope(WsScope::TopicParam("owner_id"))  // topic = "orders:owner:42"
    .driver(WsDriver::AppLayer)          // default. Postgres LISTEN/NOTIFY as opt-in
)
```

Blast generates:
- Event enum (`OrderEvent`) in Rust + matching TS union
- Publish calls in generated model write functions
- Topic registration in Relay
- Subscription auth stub (user writes `can_subscribe` for the topic)

## Admin Hints

Per-field display hints for the generated admin shell. Policy overlay only — no schema impact.

Declared as `.admin_hints(...)` on a field policy:

```rust
.field("bio",
    Policy::variants([DB, Admin])
        .admin_hints(AdminHints::new()
            .label("Biography")
            .helptext("Short bio shown on the user profile.")
            .widget("textarea")
        )
)
.field("role",
    Policy::variants([DB, Admin])
        .admin_hints(AdminHints::new()
            .widget("select")          // admin UI renders a <select>
        )
)
.field("created_at",
    Policy::variants([DB, Public, Admin])
        .admin_hints(AdminHints::new()
            .widget("datetime")
            .readonly()                // rendered but not editable in admin
        )
)
.field("password_hash",
    Policy::variants([DB])
        .admin_hints(AdminHints::new()
            .redact()                  // force-excluded from admin even if Admin variant were added
        )
)
```

### Available modifiers

| Modifier | Effect |
|----------|--------|
| `.label("Display Name")` | Override the column heading in the admin list + form. Default: humanized field name (`user_id` → `User Id`). |
| `.helptext("...")` | Tooltip / help string shown under the field in the admin form. Default: none. |
| `.widget("textarea"\|"select"\|"datetime"\|"checkbox"\|"json"\|"text")` | Force a specific input widget. Default: inferred from `schema.rs` type (`text` for `varchar`, `datetime` for `timestamp`, `checkbox` for `bool`, `json` for `jsonb`). |
| `.redact()` | Force-exclude the field from the admin shell even if it appears in the `Admin` variant. Use for fields that should never be rendered (e.g. internal hashes). |
| `.readonly()` | Field appears in the admin detail view but renders as read-only (no edit input). |

### Defaults

- Label: humanized column name (`snake_case` → `Title Case`).
- Widget: inferred from Diesel type mapping: `TEXT`/`VARCHAR` → `text`, `TEXT` longer fields → `textarea` if `.max_len()` absent or > 512, `BOOLEAN` → `checkbox`, `TIMESTAMP`/`TIMESTAMPTZ` → `datetime`, `JSONB`/`JSON` → `json`, integer types → `text` (formatted).
- Helptext: none unless declared.
- Redact: false unless `.redact()` called.
- Readonly: false unless `.readonly()` called.

Admin hints are consumed by the admin shell codegen pass in Blast. They are absent from the app's runtime path. See `catalyst/doc/SPEC_ADMIN.md` for the admin shell layout.

## Codegen Overrides (optional)

```rust
.overrides(Overrides::new()
    .struct_derives(["Debug", "Clone", "Queryable", "Serialize"])  // adds to blueprint defaults
    .skip_variant(Variant::Admin)
)
```

Rarely needed. Blueprint holds global defaults.

## What Blast Emits From a Primer

For `users.rs` primer with `list`/`get`/`update`/`delete` flows + WS events on role changes (field types come from `schema.rs`):

```
src/structs/generated/users.rs          (User, NewUser, UserPublic, UserAdmin, UserPatch, UserEvent)
src/models/generated/users.rs           (list, get, update, delete Diesel queries)
src/flows/generated/users/list.rs
src/flows/generated/users/get.rs
src/flows/generated/users/update.rs
src/flows/generated/users/delete.rs
src/transport/http/generated/users.rs   (4 route handlers)
src/transport/ws/generated/users.rs     (topic registration)
frontend/src/generated/types/users.ts
frontend/src/generated/api/users.ts
frontend/src/generated/composables/users.ts
```

`create` flow NOT generated (not declared). User writes `flows/custom/signup.rs` and a corresponding route.

## Regeneration Behavior

- Regenerates from IR + schema.rs deterministically; same inputs → byte-identical output
- Stomps `generated/` without mercy
- Never touches `custom/`
- If a resource is marked `.frozen()` (future), Blast skips it entirely

## TUI Flow (`blast gen primer [resource]`)

User-interactive authoring. **Pre-reqs:** the table must already exist in a migration and `schema.rs` must be current.

1. Scan `schema.rs`, pick a table (FuzzySelect)
2. For each column discovered: multi-select variants, add validation modifiers
3. Per verb: toggle on/off, pick auth mode, pick modifiers
4. WS events: toggle, pick trigger columns (must be columns in schema.rs)
5. Confirm → Blast writes `primer/src/{resource}.rs`

Re-run parses existing primer, pre-selects, user confirms updates. Overwrites on confirm.

Power user bypass: edit `primer/src/{resource}.rs` directly. Compile-checked against `schema.rs` at IR-emit time.

## Table authoring (separate concern)

For creating the table itself, see `SPEC_BLAST_COMMANDS.md` — `blast gen table` launches a migration wizard (form-based for the 80% case, raw SQL escape hatch for the rest). After the migration runs, `blast gen primer <resource>` attaches policy.

Order of operations for a new resource:
1. `blast gen table <name>` (or write migration by hand) → migration file
2. `blast migrate` → runs migration, Diesel updates `schema.rs`
3. `blast gen primer <name>` → TUI walks through policy, writes `primer/src/<name>.rs`
4. `blast gen all` → full pipeline (structs/models/flows/transport/FE)

## Why Typed Rust (Not TOML/YAML/JSON)

- Compiler catches typos on variant names, validation methods, and column references
- rust-analyzer autocompletes every builder method
- Refactoring a shared enum propagates across primers
- Agents writing primers get real compiler errors instead of failing codegen at runtime
- "Eat compile-time cost for safety" rule applies

Plain builder syntax chosen over declarative macro so the builder's type system is visible to users and tools.

## Related Specs

- `SPEC_ARCHITECTURE.md` — where generated code lands
- `SPEC_BLUEPRINT.md` — app-level config (companion sub-crate)
- `SPEC_FLOWS.md` — what generated flows look like, custom flow patterns
- `SPEC_RELAY.md` — WS multiplexer that consumes `.ws_events()`
- `SPEC_CONFIG.md` — sub-crate layout, IR emission
- `blast/doc/SPEC_CODEGEN.md` — how Blast consumes primer IR + schema.rs
- `blast/doc/SPEC_BLAST_COMMANDS.md` — `blast gen table` migration wizard
