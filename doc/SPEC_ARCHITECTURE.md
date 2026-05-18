# SPEC_ARCHITECTURE

The 6-dir layered Rust monolith. SSR + wasm from one crate. Layer rules enforced by `build.rs` — violations panic the build.

## Top-level layout

```
catalyst/
├── Cargo.toml
├── catalyst.toml            ← runtime config (FE-visible app.name, pagination, ws, fuses)
├── build.rs                 ← lint engine (LAYER / STRUCTS / ERROR / TYPE / LOG / LEPTOS / DEAD / DECOMPOSITION)
├── diesel.toml
├── catalyst-derive/         ← proc-macro crate: EnumLabel / EnumIter / SubEnum / SortFields
├── style/                   ← tokens.scss + base.scss + main.scss + generated/ (stylance)
├── e2e/                     ← fantoccini binaries
├── src/
│   ├── main.rs
│   ├── lib.rs
│   ├── database/            ← pool, schema.rs (regenerated), auto_migrate
│   ├── models/              ← flat; SQL lives here (sub-dirs for grouping only)
│   ├── routines/            ← flat; business logic on top of models + services
│   ├── routes/              ← flat; HTTP / WS / fuses entry-points (sub-dirs http/ ws/ fuses/ for grouping)
│   ├── services/{vendored,custom}/   ← framework plumbing vs app adapters
│   ├── structs/{vendored,custom}/    ← wire envelopes/derives vs app DTOs
│   └── views/{vendored,custom}/      ← typed building blocks vs app pages/composites
├── storage/                 ← runtime artifacts (uploads, fuse logs, blast state)
└── migrations/              ← hand-written Diesel SQL
```

**6 src layers.** That's the whole mental map. No `flows/`, no `transport/`, no `generated/` bucket anywhere.

## Bucket rules

| Layer | Buckets | Why |
|---|---|---|
| `database/` | n/a | basement; pool + schema; no app/plumbing split needed |
| `models/` | flat | framework ships zero baseline models; sub-dirs (`auth/`, `files/`) are organization only |
| `routines/` | flat | same; sub-dirs for grouping (`auth/`, `files/`) |
| `routes/` | flat | sub-dirs `http/`, `ws/`, `fuses/` group entry-point shapes — still one layer |
| `services/` | `{vendored, custom}` | plumbing surface is big (log, ctx, meltdown, sessions, files, …); app adapters separated |
| `structs/` | `{vendored, custom}` | wire envelopes + derives stay vendored; app DTOs go custom |
| `views/` | `{vendored, custom}` | typed building blocks (builders + cells + widgets) stay vendored; pages + app-level composites go custom |

`vendored/` = framework plumbing, sync-overwriteable. `custom/` = app surface, user-owned forever.

## The Cardinal Rule — layer dep graph

Imports cross layers in ONE direction. `build.rs` panics on violation (LAYER:11–17 family).

```
structs/   ← inert data; depends on nothing crate-internal except crate::database::schema
services/  ← stateless adapters; structs only
models/    ← SQL; only DB-touching layer; structs only (no services, routines, routes)
routines/  ← business logic; calls models + services + structs; conn handed via &Ctx
routes/    ← thin entry points (http/ws/fuses); calls routines; Crank inlined here if retry needed
views/     ← Leptos UI; structs + leptos/web-sys + meltdown; no routines, no models, no routes
```

`catalyst-derive/` and `database/` sit outside the graph: derive is a proc-macro crate, `database/` is the pool/schema basement.

### Banned imports (verbatim from build.rs)

| Lint | Layer | Forbidden imports |
|---|---|---|
| `LAYER:11` | `src/routes/` | `crate::models`, `crate::services`, `crate::database` |
| `LAYER:13` | `src/routines/` | `crate::database`, `crate::routes` |
| `LAYER:14` | `src/models/` | `crate::services`, `crate::routines`, `crate::routes` |
| `LAYER:15` | `src/services/` | `crate::database`, `crate::models`, `crate::routines`, `crate::routes` |
| `LAYER:16` | `src/database/` | `crate::models`, `crate::services`, `crate::routines`, `crate::routes` |
| `LAYER:17` | `src/structs/` | `crate::routes`, `crate::routines`, `crate::models`, `crate::services`, `crate::database` |

Views have no dedicated LAYER number — they're enforced via `STRUCTS:22` (no struct defs in views) + `LOG:27` (no logging in views) + the general layer rules forbidding model/routine imports.

`Crank` (retry combinator) is a `services/vendored/` adapter used inline at call sites that need retry. Most routine→model paths don't need retry; only external/idempotent calls do. There is no `flows/` layer.

## What's gone (vs the old architecture)

| Gone | Replacement |
|---|---|
| `src/flows/` | `Crank` inlined at routine/route call sites that need retry. Most calls are direct routine→model. |
| `src/transport/{http,ws,fuses,leptos}/` | `src/routes/{http,ws,fuses}/` (entry points) + `src/views/custom/pages/` (Leptos pages). |
| `src/<layer>/generated/` | No `generated/` bucket. Codegen lands in `vendored/`; view/route codegen replaced by derives + runtime builders. |
| `src/models/vendored/`, `src/routines/vendored/`, `src/routes/vendored/` | Framework ships no baseline business code. Auth, files, etc. are app-written from primitives. |
| HTMX / Tera / Vue / TS frontend / Vite / Governor | Leptos 0.7 SSR + islands, single crate, target-arch cfg split. |
| JWT | Opaque session tokens in DB (`sessions` table). |
| `Cata*` prefix on framework primitives | Single-word component names (`Card`, `Button`, `TableBuilder`). Crate path provides namespace. |

## Adding a new resource

1. Hand-write `migrations/<timestamp>_<name>/{up,down}.sql`.
2. `blast migrate` then `blast schema` (regen `src/database/schema.rs`).
3. Author `storage/blast/state/resources/<name>.ron` (Primer — see `SPEC_PRIMER.md`).
4. `blast gen all`.
5. Write the model (`src/models/<name>.rs`) — pure SQL via Diesel, return `Result<T, MeltDown>`.
6. Write the routine (`src/routines/<name>.rs`) — gate via `Ctx`, call model.
7. Write the route (`src/routes/http/<name>.rs` or analogous) — call the routine.
8. Write the page if needed (`src/views/custom/pages/<name>.rs`).
9. `cargo check` + `cargo leptos build`.

`blast gen all` covers schema-anchored derives (Diesel rows, enum derives, validators). View rendering composes typed building blocks at runtime via the builder family (`CardGridBuilder`, `TableBuilder`, etc.).

## Lint families (build.rs)

| Family | Concern | Examples |
|---|---|---|
| `LAYER:11–17` | Layer import graph | routes can't import models/services/database |
| `STRUCTS:22` | Struct/enum defs only in `src/structs/` | exempt: `services/vendored/` (framework plumbing types) |
| `DECOMPOSITION:1` | File ≤ 800 LOC | split by responsibility |
| `DECOMPOSITION:2` | `mod.rs` is wiring-only | mod / use / attributes; no logic |
| `ERROR:3` | `unwrap`/`expect`/`ok`/`if let Some`/`let _`/wildcard `_=>` banned | use `?` or explicit `Err()` |
| `ERROR:4` | Bound `Err(name)` arm must log or propagate | no silent swallow |
| `ERROR:18-20` | Silent error discard | `let _<ident>`, `.map_err(|_| _)` banned |
| `ERROR:28-32` | MeltDown plumbing/custom split | declare-locality, provider locality, `.user_message()` boundary |
| `TYPE:25` | `Result<_, X>` requires `X = MeltDown` | infallible fns returning concrete types are fine |
| `TYPE:26` | No top-level `Option<T>` in `pub fn` sigs | `Result<Option<T>, MeltDown>` / `Signal<Option<T>>` are fine |
| `LOG:27` | No logging in `src/views/` | use `<ErrorBanner>` / toasts; log at the surface |
| `LEPTOS:1-11` | UI invariants | no inline `style=`, no raw hex/px outside tokens, every page wraps in `<PageShell>` |
| `DEAD:8-10, 21` | No `#[allow(dead_code)]`, no comments in `src/` (models/ allows doc comments) | names are the documentation |

Each panic includes a canonical fix snippet. AI reads panic → mimics snippet → build passes.

## Hard rules

- **Vendored is plumbing-only.** Layout shells, login pages, branded chrome → app concern in `views/custom/`.
- **Codegen output never goes in app-editable files.** Everything in `vendored/` is sync-overwriteable.
- **Routes/views never bypass routines.** `routes/foo` calls `routines::foo`, not `models::foo`. View pages call data helpers, not routines directly.
- **One PK per resource.** Composite PKs not supported.
- **`schema.rs` is regenerated.** Hand-edit migrations, not the schema file.
- **No comments in `src/`** except `src/models/` doc comments (`DEAD:21`).

## Related specs

- `SPEC_SERVICES.md` — services/vendored engine room + render-service builders
- `SPEC_LEPTOS.md` — views layer, builders, lint family
- `SPEC_MELTDOWN.md` — plumbing/custom split, MeltKind catalogue, provider
- `SPEC_CRANK.md` — retry combinator (inlined at call sites)
- `SPEC_PRIMER.md` — per-resource RON shape
- `SPEC_CONFIG.md` — catalyst.toml + .env topology
