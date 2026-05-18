# SPEC_ADMIN

Generic ops-admin UI built from the same typed runtime builders that ship everywhere else. No dedicated `AdminShell` framework primitive — the app composes one from `<AppShell>` (in `views/custom/components/`) + `TableBuilder` / `DetailBuilder` / `FormBuilder`.

## Scope

**In scope:** ops-admin — the dev/staff UI for inspecting, creating, editing, deleting records. App-owned pages under `src/views/custom/pages/admin/`.

**Out of scope:** customer-facing admin panels (product features like "tenant admin manages their org users"). Those are regular app pages.

There is no codegen'd admin shell, no schema-driven widget registry, no `admin_hints` Primer field. The runtime builders ARE the admin UI. The same `TableBuilder` that powers `/raffles` powers `/admin/raffles` — different DTO, different filter, different sort, same builder.

## Why not a framework admin

The old Django-admin-style approach (one shell, schema-driven, widget registry, per-resource hints) was deleted because:

1. The runtime builders cover 90% of admin UI for free — table, detail, form.
2. The remaining 10% (custom actions, action buttons, role-gated chrome) was always app-specific anyway.
3. App-level visual consistency comes from app-level wrapper components — write a `<RaffleAdminActions row=…/>` once, reuse across pages.
4. A schema-driven widget registry inevitably bakes assumptions that break the first time an app needs a non-standard shape.

The framework gives building blocks (`Card`, `Cell`, `EnumChipBar`, builders). The app locks the shape.

## Typical admin page

```rust
#[component]
pub fn AdminRafflesPage() -> impl IntoView {
    let filters = RwSignal::new(RaffleAdminFilters::default());
    let sort    = RwSignal::new(Sort {
        field: RaffleAdminRow::CREATED_AT,
        dir:   SortDir::Desc,
    });

    view! {
        <AuthedPage children=|s: SessionContext| {
            view! {
                <RoleGate role=Role::Admin>
                    <AppShell title="Raffles">
                        <FilterBar>
                            <EnumDropdown<RaffleStatus>
                                signal=Signal::derive(move || filters.read().status)
                                on_change=move |v| filters.update(|f| f.status = v)/>
                            <SearchBox
                                signal=Signal::derive(move || filters.read().search.clone())
                                on_change=move |s| filters.update(|f| f.search = s)
                                debounce_ms=300/>
                        </FilterBar>

                        {TableBuilder::new(fetch_admin_raffles)
                            .filter_signal(filters)
                            .sort_signal(sort)
                            .page_size(50)
                            .columns([
                                Col::new("Title", |r| view!{ <CellText text=&r.title link=Some(format!("/admin/raffles/{}", r.id))/> })
                                    .sortable(RaffleAdminRow::TITLE),
                                Col::new("Status", |r| view!{ <CellChip<RaffleStatus> value=r.status/> })
                                    .sortable(RaffleAdminRow::STATUS),
                                Col::new("Entries", |r| view!{ <CellNumber n=r.entries_count/> })
                                    .sortable(RaffleAdminRow::ENTRIES_COUNT)
                                    .align(CellAlign::End),
                                Col::new("Created", |r| view!{ <CellTime ts=r.created_at/> })
                                    .sortable(RaffleAdminRow::CREATED_AT),
                                Col::new("Actions", |r| view!{ <RaffleAdminActions row=r.clone()/> })
                                    .align(CellAlign::End),
                            ])
                            .build()}
                    </AppShell>
                </RoleGate>
            }
        }/>
    }
}
```

`<AppShell>` is app-owned (`views/custom/components/app_shell.rs`). `<RaffleAdminActions>` is app-owned and per-resource — calls routines, opens modals, navigates.

## Per-resource admin DTOs

Admin views usually want more fields than `Public`:

- `<R>Admin` row struct includes hidden columns (`deleted_at`, `manager_id`, `internal_notes`).
- `<R>AdminRow` may be a JOIN-aggregated DTO (counts, joins to related tables) — hand-written model with raw SQL when codegen falls short.

For complex admin lists, the row DTO is the contract. Codegen kills the `Admin` projection from the Primer; the JOIN-aggregate model is hand-written:

```rust
// structs/custom/raffle_admin.rs
#[derive(QueryableByName, SortFields, Serialize, Deserialize, Clone, Debug)]
#[diesel(check_for_backend(Pg))]
pub struct RaffleAdminRow {
    #[diesel(sql_type = BigInt)]   pub id: i64,
    #[diesel(sql_type = Text)]     pub title: String,
    // ...
    #[diesel(sql_type = BigInt)]   pub entries_count: i64,
}
```

```rust
// models/raffles.rs (or custom sub-module)
pub async fn list_admin(
    conn: &mut AsyncPgConnection,
    q: &ListQuery<RaffleAdminFilters, Sort<RaffleAdminRow>>,
) -> Result<(Vec<RaffleAdminRow>, i64), MeltDown> {
    // JOIN raffles + users + COUNT(ticket_purchases) + …
}
```

```rust
// routines/raffles.rs
pub async fn list_admin(ctx: &Ctx, q: ListQuery<RaffleAdminFilters, Sort<RaffleAdminRow>>)
    -> Result<Page<RaffleAdminRow>, MeltDown>
{
    ctx.require_admin()?;
    let (items, total) = models::raffles::list_admin(&mut ctx.db().await?, &q).await?;
    Ok(Page { items, total, pagination: q.pagination })
}
```

```rust
// routes/http/admin_raffles.rs
pub fn router() -> Router<AppState> {
    Router::new().route("/api/admin/raffles", post(list_admin_handler))
}

async fn list_admin_handler(
    Extension(ctx): Extension<Ctx>,
    Json(q): Json<ListQuery<RaffleAdminFilters, Sort<RaffleAdminRow>>>,
) -> Result<Json<Page<RaffleAdminRow>>, MeltDown> {
    let page = crate::routines::raffles::list_admin(&ctx, q).await?;
    Ok(Json(page))
}
```

## Custom admin actions

Just components. The page's `Actions` column renders `<RaffleAdminActions row=row.clone()/>` — that component is app-written, calls routines via the wasm data layer.

```rust
// views/custom/components/raffle_admin_actions.rs
#[component]
pub fn RaffleAdminActions(row: RaffleAdminRow) -> impl IntoView {
    let pending = RwSignal::new(false);
    let on_cancel = move |_| {
        pending.set(true);
        let id = row.id;
        spawn_local(async move {
            match crate::views::custom::data::admin_raffles::cancel(id).await {
                Ok(_) => toast::success("Raffle cancelled"),
                Err(e) => toast::error(e.user_message()),
            }
            pending.set(false);
        });
    };

    view! {
        <Button disabled=pending on_click=on_cancel>"Cancel"</Button>
    }
}
```

No framework abstraction for "admin actions". Different actions per resource — that's correct.

## Auth gate

The runtime check is `ctx.require_admin()?` in the routine. The FE `<RoleGate role=Role::Admin>` (or just the `AuthedPage` + role check) is cosmetic — server enforces. FE hides what the API would refuse anyway.

## Admin routes typical layout

```
/admin                              dashboard (KPI cards)
/admin/raffles                      list (TableBuilder)
/admin/raffles/:id                  detail (DetailBuilder + AdminActions)
/admin/raffles/:id/edit             form (FormBuilder)
/admin/users                        list
/admin/users/:id                    detail (SMS compose, KYC review, raffles joined)
/admin/raffles/new                  form (FormBuilder for creation)
```

All app-written under `src/views/custom/pages/admin/`. Same primitives as public pages.

## Navigation chrome

`<AppShell>` is app-owned. Typical layout: sidebar (nav menu computed from current role) + topbar (user menu + sign-out) + main content. Active-route highlight via most-specific-path match.

`<RoleGate>` wraps nav items that should hide for non-admins. Hidden in UX, enforced by routine.

## What's gone

- ❌ `AdminShell` / `AdminList` / `AdminForm` / `AdminDetail` codegen'd Vue components — replaced by runtime builders.
- ❌ Widget registry (`registry.ts`) — types drive widgets via generic bounds.
- ❌ `admin_hints` Primer field — the row DTO is the contract.
- ❌ "PrimeVue Lara" aesthetic — Leptos primitives + app-owned stylance modules.
- ❌ Custom action via Primer (`admin_actions: [AdminAction(...)]`) — write a component.
- ❌ Codegen'd admin flows — routines + routes, hand-written, app-owned.

## Anti-patterns

**Calling models directly from admin routes:**
LAYER:11. Routes call routines. Always.

**Hand-rolled `<table>` instead of `TableBuilder`:**
Loses sort/filter/pagination plumbing. Use `TableBuilder` unless you genuinely need something the builder doesn't expose — at which point file a builder feature request.

**Per-page admin chrome:**
Compose `<AppShell>` once, reuse across `/admin/*` pages. Don't sprinkle topbar / sidebar markup into each page.

**Role check only in the page:**
`<RoleGate>` is UX. The routine's `ctx.require_admin()?` is the authority.

## Related specs

- `SPEC_LEPTOS.md` — `TableBuilder`, `DetailBuilder`, `FormBuilder`, `<AuthedPage>`, `<RoleGate>`
- `SPEC_PRIMER.md` — per-verb auth modes (`AdminOnly`, `Roles([...])`)
- `SPEC_SESSIONS.md` — role check primitives on `Ctx`
- `SPEC_ARCHITECTURE.md` — layer rules
