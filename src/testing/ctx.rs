//! Test context for flow-level integration tests.
//!
//! `TestCtx` is the test-side analogue of the production `Ctx` that flows
//! receive. It carries a transactional Postgres connection plus the
//! caller-identifying bits a flow needs (currently the session user id).
//!
//! ## Production parity
//!
//! Catalyst does not yet expose a unified production `Ctx` type — flows are
//! still being shaped. When the real `Ctx` lands (carrying conn, session,
//! request id, etc.), `TestCtx` should grow the same fields so a flow body
//! is identical under test and prod. Until then, this minimal shape is
//! intentional: keep it small, expand when prod expands.
//!
//! ## Why a builder
//!
//! Tests routinely want to swap out the caller identity:
//! ```ignore
//! run_in_test(&pool, |b| b.as_user(42), |ctx| Box::pin(async move {
//!     flows::posts::create::run(ctx, input).await
//! })).await?;
//! ```
//! `TestCtxBuilder` keeps the call site readable when more knobs land
//! (feature flags, fake clock, etc.) without churning every test signature.

use diesel_async::{scoped_futures::ScopedBoxFuture, AsyncPgConnection};

use crate::meltdown::MeltDown;

use super::harness::{with_test_transaction, TestPool};

/// User-id type used in test contexts. Mirrors `structs::Users::id` (i32).
/// If production switches to a newtype, mirror it here.
pub type UserId = i32;

/// Test-only context handed to flow invocations under [`run_in_test`].
///
/// Holds a mutable borrow of the transactional connection plus optional
/// session metadata. Flows that read `ctx.conn` for queries see the same
/// transaction the wrapper rolls back at the end of the test.
pub struct TestCtx<'a> {
    /// Transactional connection. All queries through this connection roll
    /// back at the end of the test.
    pub conn: &'a mut AsyncPgConnection,
    /// Authenticated user id, if the test is exercising an authenticated
    /// flow. `None` for anonymous calls.
    pub session_user_id: Option<UserId>,
}

impl<'a> TestCtx<'a> {
    /// Direct constructor for callers that already drive a transaction
    /// themselves (e.g. nested setup helpers). Most tests should go through
    /// [`run_in_test`].
    pub fn new(conn: &'a mut AsyncPgConnection) -> Self {
        Self { conn, session_user_id: None }
    }

    /// Entry point for the builder. Fluent shorthand:
    /// `TestCtx::builder().as_user(7)`.
    pub fn builder() -> TestCtxBuilder {
        TestCtxBuilder::default()
    }
}

/// Builder for the non-conn parts of a [`TestCtx`]. The connection is
/// supplied by [`run_in_test`] from the rollback wrapper, so the builder
/// only carries identity / mode toggles.
#[derive(Debug, Default, Clone)]
pub struct TestCtxBuilder {
    session_user_id: Option<UserId>,
}

impl TestCtxBuilder {
    /// Mark the test as running on behalf of `user_id`. Flows that read
    /// `ctx.session_user_id` will see this id, matching how the production
    /// auth middleware would attach it.
    pub fn as_user(mut self, user_id: UserId) -> Self {
        self.session_user_id = Some(user_id);
        self
    }

    /// Mark the test as anonymous. Default state — call this when you want
    /// it to be loud at the call site.
    pub fn anonymous(mut self) -> Self {
        self.session_user_id = None;
        self
    }

    /// Apply this builder's settings on top of an in-place `TestCtx`.
    /// Used by `run_in_test`; rarely needed directly.
    pub fn apply<'a>(self, ctx: &mut TestCtx<'a>) {
        ctx.session_user_id = self.session_user_id;
    }
}

/// Compose the rollback wrapper with builder-driven ctx setup.
///
/// `build` configures the ctx (auth, etc.); `f` is the flow body the test
/// is exercising. Everything `f` does runs inside a Postgres transaction
/// that always rolls back.
///
/// ```ignore
/// run_in_test(&pool, |b| b.as_user(7), |ctx| Box::pin(async move {
///     flows::posts::create::run(ctx, input).await
/// })).await?;
/// ```
pub async fn run_in_test<'a, T, B, F>(pool: &TestPool, build: B, f: F) -> Result<T, MeltDown>
where
    B: FnOnce(TestCtxBuilder) -> TestCtxBuilder + Send + 'a,
    F: for<'r> FnOnce(&'r mut TestCtx<'r>) -> ScopedBoxFuture<'a, 'r, Result<T, MeltDown>>
        + Send
        + 'a,
    T: Send + 'a,
{
    let builder = build(TestCtxBuilder::default());

    with_test_transaction(pool, move |conn| {
        Box::pin(async move {
            let mut ctx = TestCtx::new(conn);
            builder.apply(&mut ctx);
            f(&mut ctx).await
        })
    })
    .await
}
