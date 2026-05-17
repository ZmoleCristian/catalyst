# SPEC_LEPTOS

This spec is stale.

Current authoritative sources:

- **`lessons_learned/layout.md` §6** — `views/vendored/` typed building blocks inventory (~40 components: card family, cell family, enum widgets, filter widgets, sort widgets, validated inputs).
- **`lessons_learned/codegen.md`** — runtime-builder family doctrine. `CardGridBuilder<T,F,S>`, `TableBuilder<T,F>`, `FormBuilder<T>`, `DetailBuilder<T>`, `ListBuilder<T>`.
- **`lessons_learned/datatable.md`** — `TableBuilder<T,F>` deep dive with the typed `Sort<T>`, `Col<T>` DSL, click-cycle direction logic, the `ListQuery<F, Sort<T>>` wire envelope, and the canonical `tests/example_table.rs` reference.
- **`tests/example_card_grid.rs`** — canonical CardGridBuilder reference.
- **`tests/example_table.rs`** — canonical TableBuilder reference.
- **`CLAUDE.md` § hard noes (LEPTOS:1–4)** — the build.rs UI lint family.
- **`build.rs`** — `LEPTOS:1–11` enforcement (no inline `style=`, no raw hex/rgb/hsl, no raw px outside tokens, page components require `<PageShell layout=...>`, etc).

Old `transport/leptos/` is gone. Pages live in `views/custom/pages/` (URL-mapped Leptos components). Building blocks live in `views/vendored/{builders, components, signals, leptos}/`. The bucket rule (`vendored` = plumbing, `custom` = app surface) is the same as in `services/` and `structs/`.

`MeltDown` envelope on the wire is `WireError` (`structs/vendored/leptos/wire.rs`). The wasm `api_client.rs` decoders parse it back into `MeltDown` via `WireError::into_meltdown()`.
