# SPEC_SERVICES

This spec is stale.

Current authoritative sources:

- **`lessons_learned/layout.md` §5** — `services/vendored/` engine room inventory.
- **`lessons_learned/codegen.md` §5** — render-service builders (TableBuilder, CardGridBuilder, FormBuilder, ...).
- **`lessons_learned/datatable.md`** — TableBuilder deep dive.
- **`CLAUDE.md` § "The Cardinal Rule: layered architecture"** — services bucket rules + import laws.
- **`build.rs`** — `LAYER:15`, `STRUCTS:22` enforcement.

The post-refactor services layer:
- `services/vendored/` — framework plumbing (log, ctx, meltdown, sessions, password, files, crank, relay, fuses_runner, auth_middleware, bootstrap). Sync-overwriteable.
- `services/custom/` — app-specific adapters (external API clients, app providers). User-owned.

`MeltDown` plumbing/custom split: `services/vendored/meltdown.rs` owns `MeltType` + `MeltKind` + `MeltMessageProvider` trait. `services/custom/meltdown.rs` owns the `AppProvider` impl. Build.rs `ERROR:28–32` enforces locality.
