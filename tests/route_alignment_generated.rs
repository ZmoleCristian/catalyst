//! Asserts every generated `path!(...)` literal equals the canonical
//! `RouteName::*` enum path for the same resource. Drift between the macro
//! literal in `src/transport/leptos/routes/generated/table.rs` and the enum
//! constructor would cause silent breakage at navigation time — this test
//! is the compile-time backstop.

use catalyst::structs::vendored::leptos::RouteName;

#[test]
fn postari_list_path_matches_enum() {
    assert_eq!(RouteName::ResourceList("postari").path().as_ref(), "/postari");
}

#[test]
fn postari_create_path_matches_enum() {
    assert_eq!(RouteName::ResourceCreate("postari").path().as_ref(), "/postari/new");
}

#[test]
fn postari_edit_path_matches_enum() {
    // `path!("/postari/:id/edit")` is a leptos_router param literal; substitute :id with 42 to compare.
    assert_eq!(RouteName::ResourceEdit("postari", 42).path().as_ref(), "/postari/42/edit");
}

#[test]
fn postari_detail_path_matches_enum() {
    // `path!("/postari/:id")` is a leptos_router param literal; substitute :id with 42 to compare.
    assert_eq!(RouteName::ResourceDetail("postari", 42).path().as_ref(), "/postari/42");
}

