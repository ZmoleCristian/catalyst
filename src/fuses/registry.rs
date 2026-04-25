//! Fuse registration types: `Fuse` (one named scheduled op) and
//! `FuseRegistry` (the collection assembled at boot).

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use crate::fuses::runner::Ctx;
use crate::fuses::schedule::Schedule;
use crate::meltdown::MeltDown;

/// Boxed future returned by a Fuse-dispatched flow.
pub type FuseFuture = Pin<Box<dyn Future<Output = Result<(), MeltDown>> + Send>>;

/// Type-erased flow function: `async fn(&Ctx) -> Result<(), MeltDown>`.
///
/// Wrapped in `Arc` so the runner can clone the handle into spawned tasks.
pub type FuseFn = Arc<dyn Fn(&Ctx) -> FuseFuture + Send + Sync>;

/// A named scheduled operation. One Fuse == one flow == one schedule.
pub struct Fuse {
    /// Unique fuse name; matches the `name` column in the `fuses` table.
    pub name: String,
    /// Schedule controlling when the fuse fires.
    pub schedule: Schedule,
    /// Type-erased flow handle invoked on each firing.
    pub run_fn: FuseFn,
}

impl Fuse {
    /// Begin building a fuse with the given unique name.
    ///
    /// ```ignore
    /// Fuse::named("cleanup_expired_sessions")
    ///     .schedule(Schedule::Every(Duration::from_secs(300)))
    ///     .run(flows::custom::cleanup_expired_sessions::run)
    /// ```
    pub fn named(name: impl Into<String>) -> FuseBuilder {
        FuseBuilder {
            name: name.into(),
            schedule: None,
            run_fn: None,
        }
    }
}

/// Builder for a [`Fuse`]. Use [`Fuse::named`] to construct.
pub struct FuseBuilder {
    name: String,
    schedule: Option<Schedule>,
    run_fn: Option<FuseFn>,
}

impl FuseBuilder {
    /// Sets the schedule for this fuse.
    pub fn schedule(mut self, schedule: Schedule) -> Self {
        self.schedule = Some(schedule);
        self
    }

    /// Sets the flow function this fuse dispatches to. The function must match
    /// `async fn(&Ctx) -> Result<(), MeltDown>`.
    pub fn run<F, Fut>(mut self, f: F) -> Fuse
    where
        F: Fn(&Ctx) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<(), MeltDown>> + Send + 'static,
    {
        let wrapped: FuseFn = Arc::new(move |ctx: &Ctx| {
            let fut = f(ctx);
            Box::pin(fut) as FuseFuture
        });
        self.run_fn = Some(wrapped);
        self.build()
    }

    fn build(self) -> Fuse {
        let schedule = self
            .schedule
            .unwrap_or_else(|| panic!("Fuse '{}' is missing .schedule(...)", self.name));
        let run_fn = self
            .run_fn
            .unwrap_or_else(|| panic!("Fuse '{}' is missing .run(...)", self.name));
        Fuse {
            name: self.name,
            schedule,
            run_fn,
        }
    }
}

/// Collection of registered fuses, assembled at boot before [`crate::fuses::launch`].
///
/// Names must be unique; duplicate registration panics.
#[derive(Default)]
pub struct FuseRegistry {
    fuses: Vec<Fuse>,
}

impl FuseRegistry {
    /// Constructs an empty registry.
    pub fn new() -> Self {
        Self { fuses: Vec::new() }
    }

    /// Registers a fuse. Panics if a fuse with the same name is already
    /// registered.
    pub fn add(&mut self, fuse: Fuse) -> &mut Self {
        if self.fuses.iter().any(|f| f.name == fuse.name) {
            panic!("Fuse '{}' registered twice; names must be unique", fuse.name);
        }
        self.fuses.push(fuse);
        self
    }

    /// Number of registered fuses.
    pub fn len(&self) -> usize {
        self.fuses.len()
    }

    /// Whether the registry is empty.
    pub fn is_empty(&self) -> bool {
        self.fuses.is_empty()
    }

    /// Iterator over registered fuses.
    pub fn iter(&self) -> std::slice::Iter<'_, Fuse> {
        self.fuses.iter()
    }

    /// Consumes the registry, returning the underlying vector.
    pub fn into_inner(self) -> Vec<Fuse> {
        self.fuses
    }
}
