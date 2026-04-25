//! Validator enum — discrete, named validation rules layered onto a field.
//!
//! These complement the legacy [`Validation`](crate::Validation) struct (which
//! holds flat optional modifiers like `max_len` / `pattern`). The [`Validator`]
//! enum is the canonical, typed list consumed by both the Rust transport-layer
//! validator and the codegen'd TS validators (see [`crate::ts_validator`]).
//!
//! The two surfaces are kept side-by-side for now: the flat struct stays for
//! schema-style modifiers (regex, max_len, …) so existing primers keep working,
//! while [`Validator`] carries the new semantic rules (`Email`, `Url`,
//! `OneOf`, `Required`).
//!
//! Pushed onto a field via [`Validation::validates`].

use serde::{Deserialize, Serialize};

/// One validation rule attached to a field.
///
/// Validators are evaluated in declaration order. Both Rust (transport-layer)
/// and TS (frontend forms) validators are codegen'd from the same list, so
/// authors declare a rule once and both sides enforce it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Validator {
    /// String must be at least `n` UTF-8 chars long.
    MinLen(usize),
    /// String must be at most `n` UTF-8 chars long.
    MaxLen(usize),
    /// Numeric value must be `>= n`.
    MinValue(f64),
    /// Numeric value must be `<= n`.
    MaxValue(f64),
    /// String must match the given regex.
    Regex(String),
    /// String must look like an email address.
    Email,
    /// String must look like an absolute URL.
    Url,
    /// Value must equal one of the given strings.
    OneOf(Vec<String>),
    /// Value must be present (non-null / non-empty for strings).
    Required,
}
