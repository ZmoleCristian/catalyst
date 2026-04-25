//! Flow-dispatched scheduler. DB-backed, registration-based.
//!
//! See `doc/SPEC_FUSES.md` for the full contract.
//!
//! # Usage
//!
//! ```ignore
//! use catalyst::fuses::*;
//! use std::time::Duration;
//!
//! let mut registry = FuseRegistry::new();
//! registry.add(
//!     Fuse::named("cleanup_expired_sessions")
//!         .schedule(Schedule::Every(Duration::from_secs(300)))
//!         .run(crate::flows::custom::cleanup_expired_sessions::run),
//! );
//! catalyst::fuses::launch(pool, registry).await?;
//! ```

pub mod registry;
pub mod runner;
pub mod schedule;

pub use registry::{Fuse, FuseRegistry};
pub use runner::{launch, Ctx};
pub use schedule::Schedule;
