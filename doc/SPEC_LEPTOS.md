# SPEC_LEPTOS

Leptos 0.7 SSR + islands hydration. Single crate compiles to host (server binary) and `wasm32-unknown-unknown` (hydrate bundle) via target-arch cfg split — no feature flags.

Lives at `src/views/{vendored,custom}/`. Plumbing in vendored (typed building blocks, signals, leptos wrapper helpers); pages and app composites in custom. Views import `structs` + leptos/web-sys + `meltdown`. No models, no routines, no routes. Logging banned (LOG:27); errors render via `<ErrorBanner>` / toasts.

## Layout

```
src/views/
├── vendored/
│   ├── builders/                  ← runtime composition: CardGridBuilder, TableBuilder, DetailBuilder, ListBuilder, FormBuilder
│   ├── components/                ← typed visual primitives (~40 files, single-word names)
│   ├── leptos/                    ← leptos plumbing: api_client (wasm), app shell wiring, shell html emit
│   └── signals/                   ← reactivity primitives: use_live_resource, toast, theme, hydration boundary
└── custom/
    ├── pages/                     ← URL-mapped Leptos pages (LoginPage, RegisterPage, RafflesPublicPage, …)
    ├── components/                ← app-level composites (AppShell, PublicShell, brand chrome, app-specific cards)
    └── signals/                   ← optional shared signals (session, etc.)
```

**No `generated/`.** Codegen kills view emission entirely; the runtime builders + derives cover it. Each app writes its own pages from typed primitives.

## Vendored building blocks

Framework ships ~40 single-word components. No `Cata*` prefix — the crate path provides namespace.

### Builders (`views/vendored/builders/`)

| Builder | Renders | Default widget surface |
|---|---|---|
| `CardGridBuilder<T,F,S>` | responsive grid of user-rendered cards | `<EnumChipBar>` + `<SortMenu>` typical |
| `TableBuilder<T,F>` | `<table>` with sortable headers + paginator | header click sort, slot for filter row |
| `DetailBuilder<T>` | key/value grid for one row | none |
| `ListBuilder<T>` | `<ol>` / `<ul>` | none |
| `FormBuilder<T>` | `<form>` with typed inputs | per-field widget by type |

Shared surface:

- `.filter_signal(s: RwSignal<F>)` — optional.
- `.sort_signal(s: RwSignal<S>)` + `.sort_default(initial: S)` — optional.
- `.page_size(n)` / pagination signals — optional (default 24 for cards).
- `.refetch_topic(t: &'static str)` — Relay integration.
- `.render(|row| view!{ ... })` for grid/list, `.columns([...])` for table.
- Skeleton, error, empty states built in.

Each builder consumes a fetcher returning **pure data** (`(Vec<T>, i64)` for offset, `(Vec<T>, Option<Cursor>)` for cursor) and packages the wire `Page<T>` envelope. See `tests/example_card_grid.rs` and `tests/example_table.rs` for canonical references.

### Components (`views/vendored/components/`)

Single-word, flat layout. Each is a real Leptos component with typed props.

Cards: `Card`, `CardImage`, `CardTitle`, `CardSpecs`, `CardProgress`, `CardChip`, `CardCta`.

Cells (for `TableBuilder`): `CellText`, `CellNumber`, `CellMoney`, `CellTime`, `CellChip`, `CellImage`.

Enum widgets (generic over `E: EnumLabel + EnumIter + SubEnum<_>`): `EnumChipBar<E>`, `EnumDropdown<E>`, `EnumMultiChipBar<E>`, `EnumSelect<E>`, `EnumRadioGroup<E>`.

Filter widgets: `RangeSlider<N>`, `SearchBox`, `DateRangePicker`, `ToggleSwitch`, `FilterBar`.

Sort widgets: `SortMenu<S>`, `SortChips<S>`.

Validated inputs (driven by `Validate::rules_for(field)`): `ValidatedInput`, `ValidatedTextarea`, `ValidatedNumberInput`, `ValidatedPasswordInput`.

State / chrome: `Skeleton`, `ErrorBanner`, `EmptyState`, `Paginator`, `CursorPaginator`, `AuthedPage`, `RoleGate`.

### What's NOT in views/vendored

- ❌ `AppShell` / `PublicShell` — app-level chrome lives in `views/custom/components/`.
- ❌ Brand topbar / sidebar / user menu / dark-mode toggle — app concerns.
- ❌ Login / Register / Profile pages — auth-as-primitives, app writes its own.
- ❌ Per-component `.module.scss` siblings — most styling moved to `style/cata.scss` plain class hooks (some components still ship per-component scss; migration ongoing).
- ❌ `Cata*` prefix on anything.

## Per-context sub-enums (typed-everywhere)

App declares a parent enum with sub-enum projections:

```rust
#[derive(EnumLabel, EnumIter, SubEnum, diesel::DbEnum, Serialize, Deserialize,
         Clone, Copy, PartialEq, Eq, Hash)]
#[sub(Browsable, include(Open, Grace, PendingDraw, Drawing))]
#[sub(Active,    include(Open, Grace, PendingDraw, Drawing))]
#[sub(Terminal,  include(Refunded, Awarded, Cancelled))]
pub enum RaffleStatus {
    #[label("Hidden")]       Hidden,
    #[label("Open")]         Open,
    #[label("Grace")]        Grace,
    #[label("Pending draw")] PendingDraw,
    #[label("Drawing")]      Drawing,
    #[label("Refunded")]     Refunded,
    #[label("Awarded")]      Awarded,
    #[label("Cancelled")]    Cancelled,
}
```

Rules:

- **Include, not exclude.** Default-deny. Adding a parent variant doesn't silently leak into existing sub-enums.
- **Labels live on the parent only.** Sub-enums forward via the derive.
- **Sub-enum names come from the app domain** (`Browsable`, `Active`, `Terminal`). Framework ships zero defaults.
- **Variant render order = include-list order.** Reorder the include → chips/dropdowns reorder.
- **`TryFrom<Parent>` auto-generated.** Smuggling `Hidden` into a `RaffleStatusBrowsable` context errors at the model boundary.
- **Sub-enum is `Copy` if parent is `Copy`.**

The `SubEnum` derive emits the sub-enum type + `EnumLabel`/`EnumIter` forwarders + `TryFrom<Parent>` + `From<SubEnum> for Parent` + `SubEnum<Parent>` marker trait.

## Sort enums (TableBuilder)

`SortFields` derive on the row DTO emits the field enum, per-field consts, `sql_name()`, `label()`:

```rust
#[derive(QueryableByName, SortFields, Serialize, Deserialize, Clone, Debug)]
#[diesel(check_for_backend(Pg))]
pub struct RaffleAdminRow {
    #[diesel(sql_type = BigInt)]        pub id: i64,
    #[diesel(sql_type = Text)]          pub title: String,
    #[diesel(sql_type = BigInt)]        pub entries_count: i64,
    #[diesel(sql_type = Timestamp)]
    #[sort_as("created_at AT TIME ZONE 'UTC'")]
    pub created_at: NaiveDateTime,

    #[diesel(sql_type = Nullable<Text>)]
    #[sort_exclude]
    pub manager_email: Option<String>,
}
```

Emits: `enum RaffleAdminRowSortField { Title, EntriesCount, CreatedAt }` (excluded fields dropped); `impl SortFields for RaffleAdminRow { type Field = ... }`; per-field consts `RaffleAdminRow::TITLE` etc.; `sql_name()` and `label()` methods.

Column header click cycles direction; click a different sortable column jumps to its asc variant. See `lessons_learned/datatable.md` (or the example file) for the full TableBuilder contract.

## Wire envelopes

```rust
// structs/vendored/list_query.rs
pub struct ListQuery<F, S> { pub filter: F, pub sort: S, pub pagination: Pagination }

#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Pagination {
    Offset { page: u32, size: u32 },
    Cursor { after: Option<i64>, size: u32 },
}

pub struct Sort<T: SortFields> { pub field: T::Field, pub dir: SortDir }
pub enum SortDir { Asc, Desc }
pub struct Page<T> { pub items: Vec<T>, pub total: i64, pub pagination: Pagination }
```

Wire shape: `{ "field": "entries_count", "dir": "desc" }`. Unknown field → `Deserialize` error (because `T::Field` is finite). No stringly-typed escape that could carry injection.

## Data flow — isomorphic helpers

Per-resource fetchers cfg-branch:

```rust
// views/custom/data/raffles.rs (or similar)
pub async fn fetch_raffle_cards(q: ListQuery<RaffleFilters, Sort<RaffleCardRow>>)
    -> Result<Page<RaffleCardPublic>, MeltDown>
{
    #[cfg(not(target_arch = "wasm32"))]
    {
        let ctx = leptos::expect_context::<Ctx>();
        routines::raffles::list_cards(&ctx, q).await
    }
    #[cfg(target_arch = "wasm32")]
    {
        crate::views::vendored::leptos::api_client::post_json("/api/raffles", &q).await
    }
}
```

SSR path calls the routine directly via `Ctx` from leptos context (provided per-request by `services/vendored/bootstrap`). Wasm path posts JSON to the REST endpoint. Same fn signature both sides; same `MeltDown` decoded via `WireError::into_meltdown()`.

## Authed page pattern — render-prop

```rust
#[component]
pub fn ProfilePage() -> impl IntoView {
    view! {
        <AuthedPage children=|session: SessionContext| view! {
            <PageShell layout=PageLayout::Cards>
                <h1>{format!("Hello, {}", session.user.email)}</h1>
            </PageShell>
        }/>
    }
}
```

The page body never sees `Option<Session>`. Compile-time enforced via the render-prop signature. Replaces the `if let Some(s) = session` pattern (which ERROR:3 bans anyway).

Roles via `<RoleGate role=Role::Admin>{ ... }</RoleGate>` inside the children block.

## SSR session injection

`main.rs`'s leptos mount passes a per-request closure that reads `axum::http::request::Parts` from leptos context, parses session cookie, resolves via `services::vendored::session_hooks::resolve`, and `provide_context::<Ctx>(ctx_with_session)`. `provide_session_store` reads `use_context::<Ctx>()` on SSR and seeds the store synchronously — AuthedPage renders authenticated on first paint, no flash-of-unauthed.

Wasm side reads `window.__cata_session` synchronously from a `<script>` tag injected during SSR (`shell()` in vendored leptos plumbing). Same session on both render paths → tachys hydration sees identical trees → no marker-node panic.

## Live updates

WS topics integrate via `use_live_resource(loader, topic)` from `views/vendored/signals/`. Builder `.refetch_topic("raffles:list")` is the equivalent for builders. Frame arrival triggers re-fetch from DB (per the state-hierarchy rule). See `SPEC_RELAY.md`.

## CSS

Plain class hooks in framework components; app ships `style/cata.scss` defining the classes. Tokens in `style/tokens.scss`, root scaling in `style/base.scss`, per-component stylance modules where complexity warrants. See `SPEC_CSS.md` for the full pipeline.

## Build.rs lint family (LEPTOS:1–11)

| Lint | Rule |
|---|---|
| `LEPTOS:1` | No inline `style=` in `view!` macros — class + module scss + `var(--app-*)` |
| `LEPTOS:2` | No raw hex/rgb/hsl outside `style/` — use tokens |
| `LEPTOS:3` | No raw `px` outside niches (tokens.scss, base.scss, thaw theme override, hairline borders `0.0625rem`, `@media` breakpoints) |
| `LEPTOS:4` | Every page component wraps top-level view in `<PageShell layout=...>` |
| `LEPTOS:5` | Route paths reference `RouteName::` consts or composable expressions, not stringly-typed URLs |
| `LEPTOS:6` | (current rule — see build.rs for exact wording) |
| `LEPTOS:7` | `"Loading…"` only inside `Option::None =>` match arms — otherwise use `<Skeleton variant=...>` |
| `LEPTOS:8` | (current rule — see build.rs) |
| `LEPTOS:9` | (current rule — see build.rs) |
| `LEPTOS:10` | Form-control selectors in `.module.scss` must set `font-size` via `var(--app-fs-*)` or `inherit` (4K scaling) |
| `LEPTOS:11` | (current rule — see build.rs) |

Read `build.rs` for the live message text — that's the authoritative source.

## ENUM family (ENUM:33–36)

| Lint | Rule |
|---|---|
| `ENUM:33` | Enum referenced as a model field must derive `EnumLabel` + `EnumIter` with `#[label("...")]` per variant |
| `ENUM:34` | Sub-enum-shaped types must be declared via `#[sub(Name, include(...))]` on a parent — no hand-rolled sub-enums |
| `ENUM:35` | Every variant of an `EnumLabel`-deriving enum needs `#[label("...")]` |
| `ENUM:36` | `#[sub(_, include(...))]` variants must exist on the parent |

(See `build.rs` for live wording; family was introduced as part of the codegen rethink.)

## Hard rules

- **No logging in `src/views/`.** LOG:27 enforces. Errors render via `<ErrorBanner>` or toasts.
- **No `Option<T>` in pub fn signatures** (TYPE:26). Use `String` + empty sentinel, split `open()` / `open_with_id(i64)`, or `Result<Option<T>, MeltDown>`.
- **No models/routines/routes imports.** Views only see `structs`, leptos, web-sys, meltdown.
- **`PageShell` wraps every page** (LEPTOS:4).
- **Render-prop AuthedPage** for protected pages — no body-level `Option<Session>`.
- **Single-word component names.** Compound only when single-word would collide (`CardImage` vs `Image`).
- **Class hooks not module scss in vendored.** Most framework components emit `class="cata-card"` and rely on app-owned `style/cata.scss` for visuals.

## Related specs

- `SPEC_CSS.md` — token pipeline, OKLCH, stylance, 4K scaling, dark mode
- `SPEC_VALIDATORS.md` — `<ValidatedInput>` consumes `Type::rules_for(field)`
- `SPEC_RELAY.md` — `use_live_resource` + builder `.refetch_topic`
- `SPEC_MELTDOWN.md` — `WireError` envelope decoded on the wasm side
- `SPEC_ARCHITECTURE.md` — layer rules, views bucket
