//! # catalyst_blueprint
//!
//! Typed builder DSL for **Blueprint** — the app-level config that lives in a
//! user's Catablast app under the `blueprint/` sub-crate. One Blueprint per
//! app. Replaces the previous `Catalyst.toml` entirely.
//!
//! Three independent pieces live here:
//!
//! - [`Manifest`] — project name, environment policy, env-var spec, default
//!   struct derives/imports
//! - [`FeLintConfig`] — frontend lint rule toggles + LOC limits + whitelist
//!   snippets (consumed by Governor)
//! - [`AdminActions`] — sketches for the generic admin shell (deferred spec —
//!   intentionally minimal until `SPEC_ADMIN.md` firms up)
//!
//! See `catalyst/doc/SPEC_BLUEPRINT.md` for the spec.
//!
//! ## IR emission
//!
//! [`Blueprint::emit_ir`] aggregates the three pieces, validates basic shape
//! (env keys non-empty, etc.), and produces a deterministic JSON IR for Blast
//! to consume during `blast gen blueprint`.

#![deny(missing_docs)]

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Convenience re-exports for blueprint authors.
pub mod prelude {
    pub use super::{
        AdminActions, Blueprint, BuildError, EnvKind, EnvSpec, FeLintConfig, IrJson, Manifest,
        Rule, RuleSpec,
    };
}

// ---------------------------------------------------------------------------
// Error
// ---------------------------------------------------------------------------

/// Errors produced when building or validating a [`Blueprint`].
#[derive(Debug, Error)]
pub enum BuildError {
    /// `Manifest::new("")` or empty app name.
    #[error("manifest app_name is empty")]
    EmptyAppName,
    /// An env var declaration has an empty key.
    #[error("env spec entry has empty key")]
    EmptyEnvKey,
    /// A duplicate env var key was declared.
    #[error("duplicate env spec key `{0}`")]
    DuplicateEnvKey(String),
    /// A `RuleSpec` referenced an empty pattern/snippet.
    #[error("fe_lint rule `{rule:?}` has empty parameter `{param}`")]
    EmptyRuleParam {
        /// The rule with the empty parameter.
        rule: Rule,
        /// Parameter name.
        param: String,
    },
    /// Serialization failure when producing the IR.
    #[error("failed to serialize blueprint IR: {0}")]
    Serde(#[from] serde_json::Error),
}

// ---------------------------------------------------------------------------
// Env spec
// ---------------------------------------------------------------------------

/// Kind of an environment variable. Drives boot-time parsing & validation in
/// the runtime, plus `.env.example` template emission in Blast.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum EnvKind {
    /// Plain string.
    String,
    /// Boolean (`true`/`false`/`1`/`0`).
    Bool,
    /// Unsigned 16-bit integer.
    U16,
    /// Unsigned 32-bit integer.
    U32,
    /// Unsigned 64-bit integer.
    U64,
    /// TCP port (1..=65535).
    Port,
    /// Duration string ("5s", "200ms", "1h").
    Duration,
    /// Postgres URL (`postgres://...`).
    PgUrl,
    /// Generic URL.
    Url,
    /// Secret key with a minimum length.
    SecretKey {
        /// Minimum length in bytes.
        min_len: usize,
    },
    /// One of a fixed set of allowed values.
    Enum {
        /// Allowed string values.
        allowed: Vec<String>,
    },
    /// Email address.
    Email,
    /// Free-form JSON value, deserialized into the runtime as a typed struct
    /// declared elsewhere.
    Json {
        /// Type name hint for codegen / docs.
        type_name: String,
    },
}

/// One env-var declaration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvSpec {
    /// Variable name (e.g. `DATABASE_URL`).
    pub key: String,
    /// Value kind for parsing & validation.
    pub kind: EnvKind,
    /// Optional default value (string-encoded; parsed via `kind` at boot).
    pub default: Option<String>,
    /// Whether the runtime refuses to start without this var.
    pub required: bool,
}

impl EnvSpec {
    /// Declare a required env var.
    pub fn required(key: impl Into<String>, kind: EnvKind) -> Self {
        Self {
            key: key.into(),
            kind,
            default: None,
            required: true,
        }
    }

    /// Declare an optional env var.
    pub fn optional(key: impl Into<String>, kind: EnvKind) -> Self {
        Self {
            key: key.into(),
            kind,
            default: None,
            required: false,
        }
    }

    /// Provide a default value (only meaningful for optional vars).
    pub fn default(mut self, value: impl Into<String>) -> Self {
        self.default = Some(value.into());
        self
    }
}

// ---------------------------------------------------------------------------
// Manifest
// ---------------------------------------------------------------------------

/// App-level manifest. Project name + env vars + struct codegen defaults.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Manifest {
    /// Project name (used for log scopes, `Cargo.toml` validation, etc.).
    pub app_name: String,
    /// Env-var spec list. Order is preserved for stable `.env.example` output.
    pub env_spec: Vec<EnvSpec>,
    /// Default `#[derive(...)]` list applied to every generated struct.
    pub struct_derive_defaults: Vec<String>,
    /// Default `use ...;` lines emitted in every generated struct module.
    pub struct_import_defaults: Vec<String>,
}

impl Manifest {
    /// Start a manifest with the given project name.
    pub fn new(app_name: impl Into<String>) -> Self {
        Self {
            app_name: app_name.into(),
            env_spec: Vec::new(),
            struct_derive_defaults: Vec::new(),
            struct_import_defaults: Vec::new(),
        }
    }

    /// Append an env var declaration.
    pub fn env(mut self, spec: EnvSpec) -> Self {
        self.env_spec.push(spec);
        self
    }

    /// Replace the env-var list wholesale.
    pub fn env_vars<I: IntoIterator<Item = EnvSpec>>(mut self, specs: I) -> Self {
        self.env_spec = specs.into_iter().collect();
        self
    }

    /// Set default struct derives.
    pub fn struct_derive_defaults<I, S>(mut self, derives: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.struct_derive_defaults = derives.into_iter().map(Into::into).collect();
        self
    }

    /// Set default struct imports.
    pub fn struct_import_defaults<I, S>(mut self, imports: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.struct_import_defaults = imports.into_iter().map(Into::into).collect();
        self
    }
}

// ---------------------------------------------------------------------------
// FE lint
// ---------------------------------------------------------------------------

/// Identifier of a Governor lint rule. The full rule semantics live in
/// `blast/doc/SPEC_GOVERNOR.md`; the blueprint only toggles them on/off and
/// supplies parameters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Rule {
    /// Forbid `console.log` in committed code.
    ConsoleLog,
    /// Forbid inline `style="..."` attributes.
    InlineStyle,
    /// Forbid raw `rem` / `px` literals outside the tokens file.
    RawRemOutsideTokens,
    /// Forbid `: any` and `as any` type assertions.
    TypeAny,
    /// Forbid `// @ts-ignore`.
    TsIgnore,
    /// Forbid `?? <fallback>` / `||` silent fallbacks where they hide errors.
    SilentFallback,
    /// Forbid icon class attributes outside the canonical icons file.
    IconClassOutsideIconsFile,
}

/// One enabled lint rule with optional parameters. Parameter set is rule-
/// dependent; consult `SPEC_GOVERNOR.md`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleSpec {
    /// Which rule this is.
    pub rule: Rule,
    /// Optional rule parameters as key/value strings.
    pub params: BTreeMap<String, String>,
}

impl RuleSpec {
    /// New rule with no parameters.
    pub fn deny(rule: Rule) -> Self {
        Self {
            rule,
            params: BTreeMap::new(),
        }
    }

    /// Attach a parameter.
    pub fn param(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.params.insert(key.into(), value.into());
        self
    }
}

/// Frontend lint configuration consumed by Governor (via Blast).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FeLintConfig {
    /// Enabled rules + their parameters.
    pub rules: Vec<RuleSpec>,
    /// Maximum lines per Vue SFC.
    pub max_lines_per_sfc: Option<usize>,
    /// Maximum lines per function.
    pub max_lines_per_fn: Option<usize>,
    /// Hairline border thickness (rem) — used by the no-hairlines rule.
    pub hairline_border_rem: Option<String>,
    /// Files exempt from the no-hardcoded-color rule.
    pub exempt_color_files: Vec<String>,
    /// Files exempt from the no-raw-px / no-raw-rem rule.
    pub exempt_px_files: Vec<String>,
    /// Source snippets that should NOT trip rules (per-string allow-list).
    pub whitelist_snippets: Vec<String>,
}

impl FeLintConfig {
    /// Append a denied rule.
    pub fn deny_rule(mut self, rule: Rule) -> Self {
        self.rules.push(RuleSpec::deny(rule));
        self
    }

    /// Append a parameterized rule spec.
    pub fn rule(mut self, spec: RuleSpec) -> Self {
        self.rules.push(spec);
        self
    }

    /// Set max LOC per SFC.
    pub fn max_lines_per_sfc(mut self, n: usize) -> Self {
        self.max_lines_per_sfc = Some(n);
        self
    }

    /// Set max LOC per function.
    pub fn max_lines_per_fn(mut self, n: usize) -> Self {
        self.max_lines_per_fn = Some(n);
        self
    }

    /// Set hairline border thickness in rem.
    pub fn hairline_border_rem(mut self, rem: impl Into<String>) -> Self {
        self.hairline_border_rem = Some(rem.into());
        self
    }

    /// Exempt one or more files from color hardcoding.
    pub fn exempt_color_files<I, S>(mut self, files: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.exempt_color_files
            .extend(files.into_iter().map(Into::into));
        self
    }

    /// Exempt one or more files from raw-px / raw-rem rules.
    pub fn exempt_px_files<I, S>(mut self, files: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.exempt_px_files
            .extend(files.into_iter().map(Into::into));
        self
    }

    /// Whitelist a literal snippet so rules don't fire on it.
    pub fn whitelist_snippet(mut self, s: impl Into<String>) -> Self {
        self.whitelist_snippets.push(s.into());
        self
    }
}

// ---------------------------------------------------------------------------
// Admin actions (deferred spec)
// ---------------------------------------------------------------------------

/// Admin shell action declarations.
///
/// `SPEC_BLUEPRINT.md` lists this section as deferred — the generic admin
/// shell design lives in `SPEC_ADMIN.md` and is still firming up. The fields
/// here are intentionally minimal; expect them to grow as the spec matures.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AdminActions {
    /// Display label shown in the admin nav root.
    pub label: Option<String>,
    /// Names of bulk actions exposed in the admin shell.
    pub bulk_actions: Vec<String>,
}

impl AdminActions {
    /// Set the admin label.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Add a bulk action name.
    pub fn bulk_action(mut self, name: impl Into<String>) -> Self {
        self.bulk_actions.push(name.into());
        self
    }
}

// ---------------------------------------------------------------------------
// Blueprint aggregator
// ---------------------------------------------------------------------------

/// Top-level Blueprint aggregator. A user's `blueprint/src/lib.rs` builds one
/// of these from its sub-modules and calls [`Blueprint::emit_ir`].
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Blueprint {
    /// Manifest section.
    pub manifest: Option<Manifest>,
    /// FE lint section.
    pub fe_lint: Option<FeLintConfig>,
    /// Admin section (sketch — see [`AdminActions`]).
    pub admin: Option<AdminActions>,
}

impl Blueprint {
    /// New empty blueprint.
    pub fn new() -> Self {
        Self::default()
    }

    /// Attach the manifest.
    pub fn with_manifest(mut self, m: Manifest) -> Self {
        self.manifest = Some(m);
        self
    }

    /// Attach the FE lint config.
    pub fn with_fe_lint(mut self, l: FeLintConfig) -> Self {
        self.fe_lint = Some(l);
        self
    }

    /// Attach the admin actions sketch.
    pub fn with_admin(mut self, a: AdminActions) -> Self {
        self.admin = Some(a);
        self
    }

    /// Validate basic shape and emit serializable IR JSON.
    pub fn emit_ir(&self) -> Result<IrJson, BuildError> {
        if let Some(m) = &self.manifest {
            if m.app_name.trim().is_empty() {
                return Err(BuildError::EmptyAppName);
            }
            let mut seen: std::collections::HashSet<&str> = std::collections::HashSet::new();
            for spec in &m.env_spec {
                if spec.key.trim().is_empty() {
                    return Err(BuildError::EmptyEnvKey);
                }
                if !seen.insert(spec.key.as_str()) {
                    return Err(BuildError::DuplicateEnvKey(spec.key.clone()));
                }
            }
        }
        if let Some(l) = &self.fe_lint {
            for r in &l.rules {
                for (k, v) in &r.params {
                    if v.trim().is_empty() {
                        return Err(BuildError::EmptyRuleParam {
                            rule: r.rule,
                            param: k.clone(),
                        });
                    }
                }
            }
        }
        let value = serde_json::to_value(self)?;
        Ok(IrJson { value })
    }
}

// ---------------------------------------------------------------------------
// IR
// ---------------------------------------------------------------------------

/// Serializable Blueprint IR.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IrJson {
    /// The JSON IR document.
    pub value: serde_json::Value,
}

impl IrJson {
    /// Render as deterministic, sorted-key pretty JSON.
    pub fn to_pretty_json(&self) -> Result<String, BuildError> {
        let normalized = sort_value(self.value.clone());
        Ok(serde_json::to_string_pretty(&normalized)?)
    }
}

fn sort_value(v: serde_json::Value) -> serde_json::Value {
    match v {
        serde_json::Value::Object(map) => {
            let sorted: BTreeMap<String, serde_json::Value> =
                map.into_iter().map(|(k, v)| (k, sort_value(v))).collect();
            serde_json::to_value(sorted).unwrap_or(serde_json::Value::Null)
        }
        serde_json::Value::Array(arr) => {
            serde_json::Value::Array(arr.into_iter().map(sort_value).collect())
        }
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn happy_path_emits_ir() {
        let bp = Blueprint::new()
            .with_manifest(
                Manifest::new("demo")
                    .env(EnvSpec::required("DATABASE_URL", EnvKind::PgUrl))
                    .env(
                        EnvSpec::required(
                            "SESSION_SIGNING_KEY",
                            EnvKind::SecretKey { min_len: 32 },
                        ),
                    )
                    .env(EnvSpec::optional("PORT", EnvKind::Port).default("8000"))
                    .struct_derive_defaults(["Debug", "Clone", "Serialize"]),
            )
            .with_fe_lint(
                FeLintConfig::default()
                    .max_lines_per_sfc(600)
                    .deny_rule(Rule::ConsoleLog)
                    .deny_rule(Rule::TypeAny),
            );
        let ir = bp.emit_ir().expect("emit_ir ok");
        let s = ir.to_pretty_json().unwrap();
        assert!(s.contains("\"app_name\""));
    }

    #[test]
    fn empty_app_name_errors() {
        let bp = Blueprint::new().with_manifest(Manifest::new("   "));
        assert!(matches!(bp.emit_ir(), Err(BuildError::EmptyAppName)));
    }

    #[test]
    fn duplicate_env_key_errors() {
        let bp = Blueprint::new().with_manifest(
            Manifest::new("demo")
                .env(EnvSpec::required("X", EnvKind::String))
                .env(EnvSpec::optional("X", EnvKind::String)),
        );
        assert!(matches!(bp.emit_ir(), Err(BuildError::DuplicateEnvKey(_))));
    }

    #[test]
    fn empty_env_key_errors() {
        let bp = Blueprint::new()
            .with_manifest(Manifest::new("demo").env(EnvSpec::required("", EnvKind::String)));
        assert!(matches!(bp.emit_ir(), Err(BuildError::EmptyEnvKey)));
    }
}
