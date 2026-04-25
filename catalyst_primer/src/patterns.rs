//! Common regex patterns reusable as `.pattern(...)` modifiers on a
//! [`Validation`](crate::Validation).
//!
//! Patterns are conservative — primer authors should override with stricter
//! variants if their domain requires.

/// RFC-5322-ish email pattern. Pragmatic, not exhaustive.
pub const EMAIL: &str = r"^[A-Za-z0-9._%+\-]+@[A-Za-z0-9.\-]+\.[A-Za-z]{2,}$";

/// URL-safe slug: lowercase letters, digits, single hyphens between words.
pub const SLUG: &str = r"^[a-z0-9]+(?:-[a-z0-9]+)*$";

/// UUID v4 (case-insensitive).
pub const UUID: &str = r"^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}$";
