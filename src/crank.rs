//! Retry combinator. Invokes an async closure until it succeeds or policy exhausts.
//!
//! Use from **flows only** — retries are operation-level decisions, not
//! implementation-level. Services single-shot; flows wrap them in `Crank`.
//!
//! See `doc/SPEC_CRANK.md` for the full contract.
//!
//! # Example
//!
//! ```ignore
//! use catalyst::crank::{Crank, ExpBackoff};
//! use std::time::Duration;
//!
//! let result = Crank::new(ExpBackoff::new(3, Duration::from_millis(200)).with_jitter())
//!     .classify(MeltDown::is_transient)
//!     .deadline(Duration::from_secs(10))
//!     .on_attempt(|n, e| tracing::warn!(attempt = n, error = ?e, "retrying"))
//!     .on_giveup(|n, e| tracing::error!(attempts = n, final_error = ?e, "gave up"))
//!     .run(|| services::payments::charge(&card, amount))
//!     .await?;
//! ```

use std::future::Future;
use std::time::Duration;

/// Retry policy: decides how many attempts are allowed and the delay between them.
///
/// The combinator consults `max_attempts()` once at the start and `delay(attempt)`
/// after each failed attempt. `attempt` is 1-based: the first retry delay is
/// `delay(1)`, the second is `delay(2)`, etc.
pub trait RetryPolicy {
    /// Maximum number of attempts (including the initial call). Must be `>= 1`.
    fn max_attempts(&self) -> usize;

    /// Delay before the `attempt`-th retry (1-based; called after the 1st failure
    /// with `attempt = 1`).
    fn delay(&self, attempt: usize) -> Duration;
}

/// Exponential backoff policy.
///
/// Delay for attempt `n` is `base * 2^(n-1)`, optionally clamped to `cap`, with
/// optional ±25% jitter.
#[derive(Debug, Clone)]
pub struct ExpBackoff {
    max_attempts: usize,
    base: Duration,
    cap: Option<Duration>,
    jitter: bool,
}

impl ExpBackoff {
    /// Constructs an exponential backoff with the given max attempts and base delay.
    pub fn new(max_attempts: usize, base: Duration) -> Self {
        Self {
            max_attempts,
            base,
            cap: None,
            jitter: false,
        }
    }

    /// Enables ±25% jitter on every delay.
    pub fn with_jitter(mut self) -> Self {
        self.jitter = true;
        self
    }

    /// Clamps each delay to at most `cap`.
    pub fn with_cap(mut self, cap: Duration) -> Self {
        self.cap = Some(cap);
        self
    }
}

impl RetryPolicy for ExpBackoff {
    fn max_attempts(&self) -> usize {
        self.max_attempts
    }

    fn delay(&self, _attempt: usize) -> Duration {
        // filled in next commit.
        Duration::ZERO
    }
}

/// Fixed delay between retries.
#[derive(Debug, Clone)]
pub struct FixedDelay {
    max_attempts: usize,
    delay: Duration,
}

impl FixedDelay {
    /// Constructs a fixed-delay policy.
    pub fn new(max_attempts: usize, delay: Duration) -> Self {
        Self { max_attempts, delay }
    }
}

impl RetryPolicy for FixedDelay {
    fn max_attempts(&self) -> usize {
        self.max_attempts
    }
    fn delay(&self, _attempt: usize) -> Duration {
        self.delay
    }
}

/// Immediate retry (no delay between attempts).
#[derive(Debug, Clone)]
pub struct Immediate {
    max_attempts: usize,
}

impl Immediate {
    /// Constructs an immediate-retry policy.
    pub fn new(max_attempts: usize) -> Self {
        Self { max_attempts }
    }
}

impl RetryPolicy for Immediate {
    fn max_attempts(&self) -> usize {
        self.max_attempts
    }
    fn delay(&self, _attempt: usize) -> Duration {
        Duration::ZERO
    }
}

/// Retry combinator builder.
///
/// Construct with [`Crank::new`], configure via the builder methods, then invoke
/// [`Crank::run`] with an async closure. The closure is called at least once
/// and re-called on retryable failures until it succeeds, the policy exhausts,
/// or the deadline elapses.
///
/// See module docs for usage.
pub struct Crank<P, E, C>
where
    P: RetryPolicy,
    C: FnMut(&E) -> bool,
{
    policy: P,
    classifier: Option<C>,
    deadline: Option<Duration>,
    on_attempt: Option<Box<dyn FnMut(usize, &E)>>,
    on_giveup: Option<Box<dyn FnMut(usize, &E)>>,
}

impl<P, E> Crank<P, E, fn(&E) -> bool>
where
    P: RetryPolicy,
{
    /// Constructs a new combinator with the given retry policy.
    ///
    /// A classifier **must** be attached via [`Crank::classify`] before
    /// [`Crank::run`]; unclassified errors are a compile-time mistake.
    pub fn new(policy: P) -> Self {
        Self {
            policy,
            classifier: None,
            deadline: None,
            on_attempt: None,
            on_giveup: None,
        }
    }
}

impl<P, E, C> Crank<P, E, C>
where
    P: RetryPolicy,
    C: FnMut(&E) -> bool,
{
    /// Attaches the error classifier: return `true` to retry, `false` to fail fast.
    ///
    /// The classifier is called on every error. It runs synchronously.
    pub fn classify<C2>(self, classifier: C2) -> Crank<P, E, C2>
    where
        C2: FnMut(&E) -> bool,
    {
        Crank {
            policy: self.policy,
            classifier: Some(classifier),
            deadline: self.deadline,
            on_attempt: self.on_attempt,
            on_giveup: self.on_giveup,
        }
    }

    /// Sets an overall time budget. If the wall-clock elapsed time plus the next
    /// scheduled delay would exceed this, the loop returns the last error
    /// without retrying.
    pub fn deadline(mut self, deadline: Duration) -> Self {
        self.deadline = Some(deadline);
        self
    }

    /// Hook fired **before each retry** (not before the first attempt). Passes
    /// the 1-based retry attempt number and a reference to the error that
    /// triggered the retry.
    pub fn on_attempt<F>(mut self, hook: F) -> Self
    where
        F: FnMut(usize, &E) + 'static,
    {
        self.on_attempt = Some(Box::new(hook));
        self
    }

    /// Hook fired once when all retries exhaust (or deadline hits). Passes the
    /// final 1-based attempt number and a reference to the last error.
    pub fn on_giveup<F>(mut self, hook: F) -> Self
    where
        F: FnMut(usize, &E) + 'static,
    {
        self.on_giveup = Some(Box::new(hook));
        self
    }

    /// Invokes `f` under the retry policy.
    ///
    /// Returns `Ok(T)` on first success. On failure, consults the classifier:
    /// if it returns `false`, the error is returned immediately; otherwise
    /// `f` is called again after the policy-dictated delay, subject to
    /// `max_attempts` and (if set) the deadline.
    pub async fn run<T, F, Fut>(self, mut f: F) -> Result<T, E>
    where
        F: FnMut() -> Fut,
        Fut: Future<Output = Result<T, E>>,
    {
        // stub; implementation filled in next commit.
        let _ = &self.policy;
        let _ = self.deadline;
        let _ = self.on_attempt;
        let _ = self.on_giveup;
        f().await
    }
}
