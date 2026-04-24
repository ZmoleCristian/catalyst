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

use rand::Rng;
use std::future::Future;
use std::time::{Duration, Instant};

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

    fn delay(&self, attempt: usize) -> Duration {
        // base * 2^(attempt-1), saturating. attempt is 1-based.
        let shift = attempt.saturating_sub(1).min(32) as u32;
        let factor: u64 = 1u64.checked_shl(shift).unwrap_or(u64::MAX);
        let mut delay = self.base.saturating_mul(factor.min(u32::MAX as u64) as u32);

        if let Some(cap) = self.cap {
            if delay > cap {
                delay = cap;
            }
        }

        if self.jitter {
            // ±25% jitter
            let nanos = delay.as_nanos() as i128;
            let jitter_range = nanos / 4; // 25%
            if jitter_range > 0 {
                let mut rng = rand::thread_rng();
                let offset: i128 = rng.gen_range(-jitter_range..=jitter_range);
                let adjusted = (nanos + offset).max(0) as u128;
                delay = Duration::from_nanos(adjusted.min(u64::MAX as u128) as u64);
            }
        }

        delay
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
/// A classifier **must** be attached via [`Crank::classify`] before calling
/// [`Crank::run`]; running without one panics.
///
/// See module docs for usage.
pub struct Crank<P, E>
where
    P: RetryPolicy,
{
    policy: P,
    classifier: Option<Box<dyn FnMut(&E) -> bool>>,
    deadline: Option<Duration>,
    on_attempt: Option<Box<dyn FnMut(usize, &E)>>,
    on_giveup: Option<Box<dyn FnMut(usize, &E)>>,
}

impl<P, E> Crank<P, E>
where
    P: RetryPolicy,
{
    /// Constructs a new combinator with the given retry policy.
    ///
    /// A classifier **must** be attached via [`Crank::classify`] before
    /// [`Crank::run`]; unclassified errors panic at runtime.
    pub fn new(policy: P) -> Self {
        Self {
            policy,
            classifier: None,
            deadline: None,
            on_attempt: None,
            on_giveup: None,
        }
    }

    /// Attaches the error classifier: return `true` to retry, `false` to fail fast.
    ///
    /// The classifier is called on every error. It runs synchronously.
    pub fn classify<C>(mut self, classifier: C) -> Self
    where
        C: FnMut(&E) -> bool + 'static,
    {
        self.classifier = Some(Box::new(classifier));
        self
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
    ///
    /// # Panics
    ///
    /// Panics if no classifier was set via [`Crank::classify`] before calling
    /// `run`.
    pub async fn run<T, F, Fut>(mut self, mut f: F) -> Result<T, E>
    where
        F: FnMut() -> Fut,
        Fut: Future<Output = Result<T, E>>,
    {
        let mut classifier = self
            .classifier
            .take()
            .expect("Crank::run called without a classifier; call .classify(...) first");

        let max_attempts = self.policy.max_attempts().max(1);
        let start = Instant::now();

        // attempt_no is 1-based: first call is attempt 1.
        let mut attempt_no: usize = 1;
        let mut last_err: E;

        loop {
            match f().await {
                Ok(value) => return Ok(value),
                Err(err) => {
                    last_err = err;
                }
            }

            // Retryable?
            let retryable = classifier(&last_err);
            if !retryable {
                return Err(last_err);
            }

            // Exhausted attempts?
            if attempt_no >= max_attempts {
                if let Some(hook) = self.on_giveup.as_mut() {
                    hook(attempt_no, &last_err);
                }
                return Err(last_err);
            }

            // Compute delay (1-based: after failure #1 we consult delay(1)).
            let delay = self.policy.delay(attempt_no);

            // Deadline check: if elapsed + delay would exceed budget, give up.
            if let Some(budget) = self.deadline {
                if start.elapsed() + delay >= budget {
                    if let Some(hook) = self.on_giveup.as_mut() {
                        hook(attempt_no, &last_err);
                    }
                    return Err(last_err);
                }
            }

            // Fire on_attempt *before* the retry.
            attempt_no += 1;
            if let Some(hook) = self.on_attempt.as_mut() {
                hook(attempt_no, &last_err);
            }

            if !delay.is_zero() {
                tokio::time::sleep(delay).await;
            }
        }
    }
}
