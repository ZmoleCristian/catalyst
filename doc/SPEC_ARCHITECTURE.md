# SPEC_ARCHITECTURE

This spec is stale (it describes the pre-refactor layout with `flows/` and `transport/` layers).

The authoritative source for the current layered architecture is:

- **`CLAUDE.md` § "The Cardinal Rule: layered architecture"** — current 6-dir layout (`models / routines / routes / services / structs / views`), bucket rules (`vendored / custom`), hard import rules.
- **`lessons_learned/layout.md`** — full doctrine, per-dir contract, what's gone vs the old layout, migration sequence.
- **`build.rs`** — `LAYER:11–17` + `STRUCTS:22` + `DECOMPOSITION:1/2` lint families. The actual enforcement.

The old `flows/` layer is gone. `Crank` is inlined at retry-needing call sites. The old `transport/` umbrella collapsed into `routes/` (HTTP + WS + fuses entry points) and `views/custom/pages/` (Leptos pages).
