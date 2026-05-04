//! Asserts every generated `path!(...)` literal equals the canonical
//! `RouteName::*` enum path for the same resource. Drift between the macro
//! literal in `src/transport/leptos/routes/generated/table.rs` and the enum
//! constructor would cause silent breakage at navigation time — this test
//! is the compile-time backstop.

use catalyst::structs::vendored::leptos::RouteName;

#[test]
fn no_generated_routes() {
    // Intentionally empty — no resources at gen_level >= Pages.
}
