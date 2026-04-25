//! Testing primitives for Catalyst-based apps.
//!
//! This module is gated behind the `testing` Cargo feature so test-only types
//! never leak into production binaries. Enable in your app's `[dev-dependencies]`:
//!
//! ```toml
//! catalyst = { path = "...", features = ["testing"] }
//! ```
//!
//! Per `project_testing.md`: integration tests run against real Postgres with
//! transaction rollback. Mocking the DB tests nothing useful. See
//! `doc/SPEC_TESTING.md` (pending) for the full doctrine.
//!
//! Surface:
//! - [`harness::with_test_transaction`] — wrap a closure in a guaranteed-rollback transaction.
//! - [`ctx::TestCtx`] / [`ctx::TestCtxBuilder`] — flow-shaped test context.
//! - [`fixtures::Fixture`] — trait for flow-based test fixtures.

pub mod ctx;
pub mod fixtures;
pub mod harness;

pub use ctx::{run_in_test, TestCtx, TestCtxBuilder, UserId};
pub use fixtures::{make_fixture, Fixture};
pub use harness::{with_test_transaction, TestPool};
