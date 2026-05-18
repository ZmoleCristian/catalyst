# SPEC_PRIMER

The **Primer** is the per-resource RON state file that drives codegen. One file per resource at `storage/blast/state/resources/<name>.ron`. Hand-editable; Blast wizard writes it; `blast gen all` reads it.

## File location

```
storage/blast/state/resources/<resource_name>.ron
```

`<resource_name>` is `snake_case`, matches the SQL table name (singularization handled at codegen time via inflector; override below if needed).

## Top-level shape

```ron
ResourceState(
    schema_version: 4,
    name: "books",
    fields: { /* IndexMap<FieldName, FieldState> */ },
    verbs:  { /* IndexMap<Verb, VerbState> */ },
    ws_events: None,
    singular_override: None,
    soft_delete: None,
    relations: {},
    gen_level: Pages,
)
```

Authoritative Rust type: `blast::state::resource::ResourceState`.

| Field | Required | Default | Notes |
|---|---|---|---|
| `schema_version` | yes | — | Current: `4`. Loader runs upgraders for older files. |
| `name` | yes | — | Snake-case table name; matches `CREATE TABLE <name>`. |
| `fields` | yes | — | `IndexMap<FieldName, FieldState>`. Order preserved (drives struct field order in some passes). |
| `verbs` | yes | — | `IndexMap<Verb, VerbState>`. Each declared verb generates structs + (optionally) handlers/pages. |
| `ws_events` | no | `None` | Pub/sub config for `Relay`. |
| `singular_override` | no | `None` | Override inflector default. E.g. `data` → `Datum`. |
| `soft_delete` | no | `None` | Soft-delete column config. |
| `relations` | no | `{}` | `BTreeMap<String, Relation>`. Named FK relations to other tables. |
| `gen_level` | no | `Pages` | Codegen depth ceiling. |

## Fields (`FieldState`)

```ron
fields: {
    "id": FieldState(
        sql_type: "Int8",
        variants: [Db, Public, Admin],
        nullable: false,
        primary_key: true,
        validators: [],
    ),
    "title": FieldState(
        sql_type: "Text",
        variants: [Db, Insertable, Patch, Public, Admin],
        nullable: false,
        primary_key: false,
        validators: [Required, MaxLen(200)],
    ),
}
```

| Field | Required | Default | Notes |
|---|---|---|---|
| `sql_type` | yes | — | Diesel sql-type tag (string). |
| `variants` | yes | — | `BTreeSet<FieldVariant>`. Which projection structs include this field. |
| `nullable` | no | `false` | Maps to `Option<T>` in the row struct. |
| `primary_key` | no | `false` | Exactly one PK per resource. |
| `validators` | no | `[]` | `BTreeSet<ValidatorRule>`. |

### SQL type strings

| `sql_type` | Postgres | Rust |
|---|---|---|
| `"Text"` | `TEXT` | `String` |
| `"Varchar"` | `VARCHAR(N)` | `String` |
| `"Int4"` | `INTEGER` | `i32` |
| `"Int8"` | `BIGINT` | `i64` |
| `"Bool"` | `BOOLEAN` | `bool` |
| `"Timestamp"` | `TIMESTAMP` | `chrono::NaiveDateTime` |
| `"Timestamptz"` | `TIMESTAMPTZ` | `chrono::DateTime<Utc>` |
| `"Date"` | `DATE` | `chrono::NaiveDate` |
| `"Uuid"` | `UUID` | `uuid::Uuid` |
| `"Jsonb"` | `JSONB` | `serde_json::Value` |
| `"Numeric"` | `NUMERIC` | `bigdecimal::BigDecimal` |
| `"Enum"` | custom enum | generated Rust enum (shared SSR + wasm) |

For Postgres `ENUM` columns: `sql_type` is `"Enum"`. Codegen scans `migrations/**/up.sql` for `CREATE TYPE <x> AS ENUM (...)` and matches by column → enum-type binding. See the Pg ENUM pipeline note in `SPEC_VALIDATORS.md` and the Leptos enum-widget pattern in `SPEC_LEPTOS.md`.

FK columns: `sql_type: "Int8"` for the column itself; declare the relation under `relations`.

### FieldVariant — projection structs

| Variant | Emits to | Used for |
|---|---|---|
| `Db` | `<Type>` (`Queryable` row) | DB read result; mirrors table 1:1 |
| `Insertable` | `<Type>Insertable` | POST body for `Create` |
| `Patch` | `<Type>Patch` | PATCH body for `Update` (all fields `Option`-wrapped) |
| `Public` | `<Type>Public` | Response body for unauthenticated reads |
| `Admin` | `<Type>Admin` | Response body for admin reads (includes hidden columns) |

Common patterns:

- `id` (PK): `[Db, Public, Admin]` — read-only.
- `created_at` / `updated_at`: `[Db, Public, Admin]` — auto-managed.
- `deleted_at` (soft-delete): `[Db, Admin]` — admin visibility only.
- User-input column: `[Db, Insertable, Patch, Public, Admin]`.
- Sensitive (`password_hash`): `[Db, Insertable, Patch, Admin]` — never `Public`.

### Validators

```ron
validators: [Required, MinLen(3), MaxLen(200), Email]
```

`ValidatorRule` variants (see `SPEC_VALIDATORS.md` for full list):

| Variant | Effect |
|---|---|
| `Required` | Non-empty (string) / Some (Option) |
| `MinLen(N)` / `MaxLen(N)` / `ExactLen(N)` | String/array length bounds |
| `MinValue(f64)` / `MaxValue(f64)` | Numeric bounds |
| `Positive` / `NonNegative` / `Negative` | Numeric sign |
| `MultipleOf(f64)` | Numeric modulo |
| `Pattern(s)` | Regex (RE2 — linear time, no backtracking) |
| `OneOf([...])` | Value in set |
| `Email` / `Url` / `Uuid` / `Slug` | Format checks |
| `Alpha` / `AlphaNumeric` / `Numeric` / `Integer` / `Decimal` | Char class |
| `Ipv4` / `Ipv6` / `IpAddr` / `Hostname` / `HexColor` / `PhoneE164` | Network / format |
| `Trimmed` / `NoWhitespace` / `Lowercase` / `Uppercase` / `Ascii` | Shape |

Codegen emits `impl Validate` consumed by both REST handler (`?` propagation) and Leptos `<ValidatedInput>` widget (live FE checks via `Type::rules_for(field)`).

## Verbs (`VerbState`)

```ron
verbs: {
    List: VerbState(
        auth: Public,
        list_options: Some(ListOptions(
            paginated: true,
            filterable_columns: { "title": IlikeContains, "published": Bool },
            sortable_columns: ["created_at", "title"],
            default_sort: Some("created_at"),
            max_page_size: Some(100),
        )),
        emit_rest_api: true,
        emit_html_page: true,
        crank_policy: None,
    ),
    Get:    VerbState(auth: Public,        list_options: None, emit_rest_api: true,  emit_html_page: true,  crank_policy: None),
    Create: VerbState(auth: AuthRequired,  list_options: None, emit_rest_api: true,  emit_html_page: true,  crank_policy: Backoff(max_attempts: 3, base_ms: 100, only_transient: true, deadline_ms: Some(5000))),
    Update: VerbState(auth: AdminOnly,     list_options: None, emit_rest_api: true,  emit_html_page: true,  crank_policy: None),
    Delete: VerbState(auth: Roles(["admin"]), list_options: None, emit_rest_api: true, emit_html_page: false, crank_policy: None),
}
```

Five verbs, all optional. Each emits structs and (depending on flags) handlers:

| Verb | HTTP | Body type | Response |
|---|---|---|---|
| `List` | `GET /<r>` | — | `Page<<Type>Public>` |
| `Get` | `GET /<r>/:id` | — | `<Type>Public` |
| `Create` | `POST /<r>` | `<Type>Insertable` | `<Type>Public` |
| `Update` | `PATCH /<r>/:id` | `<Type>Patch` | `<Type>Public` |
| `Delete` | `DELETE /<r>/:id` | — | `()` |

`list_options` is required on `List` if you want pagination/filter/sort, else `None`.

### Per-verb flags

| Field | Type | Default | Effect when `false` |
|---|---|---|---|
| `emit_rest_api` | bool | `true` | Skip `/api/<r>...` axum handler emission |
| `emit_html_page` | bool | `true` | Skip the Leptos page component + route registration |

Set to `false` for internal-only resources (HTML-only admin) or headless data resources (JSON API only).

### `crank_policy` per verb

```rust
pub enum CrankPolicy {
    None,
    Backoff   { max_attempts: u32, base_ms: u32,  only_transient: bool, deadline_ms: Option<u32> },
    FixedDelay{ max_attempts: u32, delay_ms: u32, only_transient: bool, deadline_ms: Option<u32> },
    Immediate { max_attempts: u32,                only_transient: bool, deadline_ms: Option<u32> },
}
```

Codegen reads this and emits the matching `Crank::*` chain in the generated handler. `None` → direct call, no Crank wrap.

### AuthMode

```ron
auth: Public                          // no auth check
auth: AuthRequired                    // any valid session
auth: AdminOnly                       // role == Admin
auth: Roles(["admin", "moderator"])   // role in set
auth: ScopedTo("user_id")             // session.user_id matches resource.<col>
```

Maps to gates in the generated routine:

| AuthMode | Code |
|---|---|
| `Public` | (no check) |
| `AuthRequired` | `ctx.require_session()?` |
| `AdminOnly` | `ctx.require_role(Role::Admin)?` |
| `Roles(set)` | `ctx.require_any(&[Role::X, ...])?` |
| `ScopedTo(field)` | `ctx.require_session()?` + row predicate |

### ListOptions

```ron
list_options: Some(ListOptions(
    paginated: true,
    filterable_columns: {
        "title":     IlikeContains,
        "author_id": Eq,
        "price":     Range,
        "tags":      In,
        "published": Bool,
    },
    sortable_columns: ["created_at", "title", "price"],
    default_sort: Some("created_at"),
    max_page_size: Some(100),
)),
```

| Field | Type | Notes |
|---|---|---|
| `paginated` | bool | If `true`, response is `Page<T>` with offset/cursor pagination per the Pagination enum. |
| `filterable_columns` | `BTreeMap<FieldName, FilterKind>` | Each emits `?filter[col]=val` plumbing. |
| `sortable_columns` | `BTreeSet<FieldName>` | Allowed values for the typed `Sort<T>` field. |
| `default_sort` | `Option<FieldName>` | Applied when no `sort` provided. |
| `max_page_size` | `Option<u32>` | Caps `size`. |

**FilterKind values:**

| Variant | SQL | Wire |
|---|---|---|
| `Eq` | `col = $1` | `filter[col] = val` |
| `Range` | `col BETWEEN $1 AND $2` | `filter[col][from] = ...&filter[col][to] = ...` |
| `IlikeContains` | `col ILIKE '%' \|\| $1 \|\| '%'` | `filter[col] = substring` |
| `In` | `col = ANY($1)` | `filter[col][] = a&filter[col][] = b` |
| `Bool` | `col = $1` | `filter[col] = true` |

Inline `<select>` for Varchar+OneOf — the form codegen emits a `<select>` with one `<option>` per OneOf value (no synthetic enum required).

## WebSocket events (`WsEventsState`)

```ron
ws_events: Some(WsEventsState(
    trigger_columns: ["title", "published"],
    payload_shape: Public,
    topic_scope: PerRow,
)),
```

| Field | Notes |
|---|---|
| `trigger_columns` | Columns whose change emits a `Relay` event. Empty = any column change. |
| `payload_shape` | `Public` / `Admin` / `IdOnly` — projection shipped in event. |
| `topic_scope` | `Global` (broadcast all) / `PerRow` (`<r>:row:<id>`) / `ScopedTo(field)` (`<r>:<field>:<value>`). |

See `SPEC_RELAY.md` for transport.

## Soft delete (`SoftDeleteConfig`)

```ron
soft_delete: Some(SoftDeleteConfig(
    column: "deleted_at",
    default_behavior: ExcludeDeleted,
)),
```

The named column must exist in `fields` (typically `Timestamptz` or `Int8`, nullable, variants `[Db, Admin]`).

| `default_behavior` | Effect on `List` / `Get` |
|---|---|
| `ExcludeDeleted` | `WHERE <column> IS NULL` unless caller opts in (`?include_deleted=true`). |
| `IncludeDeleted` | Return all rows; caller opts out (`?exclude_deleted=true`). |

When set, `Delete` verb generates an `UPDATE` setting `<column> = NOW()` instead of `DELETE`.

## Relations

```ron
relations: {
    "author":   BelongsTo(table: "users",    fk_local_field: "author_id"),
    "comments": HasMany(table: "comments",  fk_remote_field: "book_id"),
}
```

| Variant | Meaning |
|---|---|
| `BelongsTo` | This resource carries the FK in `fk_local_field` → `<table>.id` |
| `HasMany` | The other `table` carries the FK in `fk_remote_field` → this resource's id |

Many-to-many: author the join table as a separate resource.

Loader functions emitted: `load_author(book) -> User`, `load_comments(book) -> Vec<Comment>`.

## GenLevel — codegen depth

```ron
gen_level: Pages
```

| Level | Emits |
|---|---|
| `Struct` | `src/structs/...` projections only (`Db`, `Insertable`, `Patch`, `Public`, `Admin` projection structs + validator impls) |
| `Model` | + `src/models/<r>.rs` (Diesel CRUD) |
| `Route` | + `src/routines/<r>.rs` + `src/routes/http/<r>.rs` |
| `Pages` (default) | + Leptos page wiring under `src/views/custom/pages/<r>/` (List/Detail/Create/Edit) |

Pick the lowest level that ships your needed surface. `Pages` is the default and gives full CRUD UI.

## Full example: `books`

```ron
ResourceState(
    schema_version: 4,
    name: "books",
    fields: {
        "id": FieldState(sql_type: "Int8", variants: [Db, Public, Admin], nullable: false, primary_key: true, validators: []),
        "title": FieldState(sql_type: "Text", variants: [Db, Insertable, Patch, Public, Admin], nullable: false, primary_key: false, validators: [Required, MaxLen(200)]),
        "author_id": FieldState(sql_type: "Int8", variants: [Db, Insertable, Patch, Public, Admin], nullable: false, primary_key: false, validators: [Required]),
        "published": FieldState(sql_type: "Bool", variants: [Db, Insertable, Patch, Public, Admin], nullable: false, primary_key: false, validators: []),
        "created_at": FieldState(sql_type: "Timestamptz", variants: [Db, Public, Admin], nullable: false, primary_key: false, validators: []),
        "updated_at": FieldState(sql_type: "Timestamptz", variants: [Db, Public, Admin], nullable: false, primary_key: false, validators: []),
        "deleted_at": FieldState(sql_type: "Timestamptz", variants: [Db, Admin], nullable: true, primary_key: false, validators: []),
    },
    verbs: {
        List: VerbState(
            auth: Public,
            list_options: Some(ListOptions(
                paginated: true,
                filterable_columns: { "title": IlikeContains, "author_id": Eq, "published": Bool },
                sortable_columns: ["created_at", "title"],
                default_sort: Some("created_at"),
                max_page_size: Some(100),
            )),
            emit_rest_api: true,
            emit_html_page: true,
            crank_policy: None,
        ),
        Get:    VerbState(auth: Public,       list_options: None, emit_rest_api: true,  emit_html_page: true,  crank_policy: None),
        Create: VerbState(auth: AuthRequired, list_options: None, emit_rest_api: true,  emit_html_page: true,  crank_policy: Backoff(max_attempts: 3, base_ms: 100, only_transient: true, deadline_ms: Some(5000))),
        Update: VerbState(auth: AuthRequired, list_options: None, emit_rest_api: true,  emit_html_page: true,  crank_policy: None),
        Delete: VerbState(auth: AdminOnly,    list_options: None, emit_rest_api: true,  emit_html_page: false, crank_policy: None),
    },
    ws_events: Some(WsEventsState(
        trigger_columns: ["title", "published"],
        payload_shape: Public,
        topic_scope: PerRow,
    )),
    singular_override: None,
    soft_delete: Some(SoftDeleteConfig(column: "deleted_at", default_behavior: ExcludeDeleted)),
    relations: { "author": BelongsTo(table: "users", fk_local_field: "author_id") },
    gen_level: Pages,
)
```

Matching SQL:

```sql
-- migrations/<timestamp>_books/up.sql
CREATE TABLE books (
    id          BIGSERIAL    PRIMARY KEY,
    title       TEXT         NOT NULL,
    author_id   BIGINT       NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    published   BOOLEAN      NOT NULL DEFAULT false,
    created_at  TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at  TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    deleted_at  TIMESTAMPTZ
);
CREATE INDEX books_author_id ON books(author_id);
CREATE INDEX books_created_at ON books(created_at);
```

## Authoring workflow

```bash
# 1. Write SQL migration
mkdir migrations/$(date +%Y-%m-%d-%H%M%S)_books
$EDITOR migrations/*_books/up.sql
$EDITOR migrations/*_books/down.sql

# 2. Apply
blast migrate
blast schema                # refresh src/database/schema.rs

# 3. Author the Primer
$EDITOR storage/blast/state/resources/books.ron

# 4. Codegen + build
blast gen all
cargo check
cargo leptos build
```

Codegen fails loudly if:
- `sql_type` doesn't match `schema.rs` for that column
- `Filter`/`Sort` references a column not in `fields`
- `Relation` references a non-existent table
- PK count ≠ 1

## Hard rules

- **One PK per resource.** Composite PKs not supported.
- **`schema_version` must be current.** Loader auto-upgrades older files through registered raw-text upgraders.
- **Field name = SQL column name.** Codegen does not rename.
- **Verbs are independent.** Declare only what you need (read-only resource = `List` + `Get`).
- **`fields` order is preserved** in some passes — order naturally.

## Related specs

- `SPEC_ARCHITECTURE.md` — layer rules driving what each verb generates
- `SPEC_VALIDATORS.md` — `ValidatorRule` enum, codegen output
- `SPEC_RELAY.md` — WS events
- `SPEC_CRANK.md` — `crank_policy` per verb consumed
- `SPEC_LEPTOS.md` — pages emitted at `gen_level: Pages`
- `blast/src/state/resource.rs` — authoritative Rust types
