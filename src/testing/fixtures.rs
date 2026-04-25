//! Fixture trait for flow-based test data.
//!
//! ## Doctrine: fixtures via flows, not raw SQL
//!
//! Per `project_testing.md`: fixtures call the actual flow that creates the
//! resource (`flows::users::create::run(ctx, ...)`), not hand-written
//! `INSERT INTO`. This **dogfoods the flow** — if the flow is broken,
//! fixtures break first and the test suite gives a loud, early signal
//! instead of a confused mid-test failure.
//!
//! ```ignore
//! impl Fixture for User {
//!     async fn create(ctx: &mut TestCtx<'_>) -> Result<Self, MeltDown> {
//!         let input = NewUserInput::test_default();
//!         flows::users::create::run(ctx, input).await
//!     }
//! }
//! ```
//!
//! Resist the temptation to bypass the flow "for speed." If the flow is too
//! slow for fixture setup, the flow is the problem.

use crate::meltdown::MeltDown;

use super::ctx::TestCtx;

/// Test fixture: produce an instance of `Self` against the live test
/// transaction in `ctx`.
///
/// Implementations should call the canonical create-flow for the resource,
/// not raw SQL. See module docs for the rationale.
pub trait Fixture: Sized {
    /// Create the fixture row(s) and return the resulting struct.
    /// Errors flow up as `MeltDown` so the test fails with the same error
    /// type users see in production.
    fn create(
        ctx: &mut TestCtx<'_>,
    ) -> impl std::future::Future<Output = Result<Self, MeltDown>> + Send;
}

/// Convenience helper: build a fixture and unwrap-error into the test
/// result. Equivalent to `T::create(ctx).await?` but keeps the `Fixture`
/// trait import implicit at call sites that prefer free-function style.
///
/// ```ignore
/// let user = make_fixture::<User>(&mut ctx).await?;
/// ```
pub async fn make_fixture<T: Fixture>(ctx: &mut TestCtx<'_>) -> Result<T, MeltDown> {
    T::create(ctx).await
}

/// Shorthand macro for the common `let x = T::create(&mut ctx).await?;`
/// pattern. Expands to a `let` binding with `?` propagation.
///
/// ```ignore
/// fixture!(let alice: User = ctx);
/// fixture!(let post: Post  = ctx);
/// ```
#[macro_export]
macro_rules! fixture {
    (let $name:ident : $ty:ty = $ctx:expr) => {
        let $name: $ty = <$ty as $crate::testing::Fixture>::create($ctx).await?;
    };
}
