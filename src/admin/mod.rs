//! Generic ops-admin shell — Django-admin-style.
//!
//! Schema-driven, plain HTML, server-rendered. Mounted by the user's app under
//! `/admin/*`. NOT user-facing — this is for ops/dev only.
//!
//! See `doc/SPEC_ADMIN.md` for design.
//!
//! Public entry point: [`admin_router`].

pub mod handlers;
pub mod router;
pub mod schema_view;
pub mod templates;

pub use router::{admin_router, admin_router_with};
pub use schema_view::{AdminColumn, AdminConfig, AdminTable};
