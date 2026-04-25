//! Schema view used by the admin shell.
//!
//! Two construction paths:
//!
//! 1. **Caller-supplied** — the user's app hands us a fully-built [`AdminConfig`]
//!    (typed, no IO).
//! 2. **Primer IR discovery** — best-effort scan of `target/primer/*.json`
//!    written by `blast gen primer`. Each file is a serialized
//!    [`catalyst_primer::Contract`]; we project each Contract down to one
//!    [`AdminTable`] using the `Public` variant (falling back to `DB`) and
//!    skipping fields that look secret.
//!
//! No call-out to Blast — discovery is pure file IO.

use std::{
    fs,
    path::{Path, PathBuf},
};

use catalyst_primer::{Contract, Variant};
use serde::{Deserialize, Serialize};

use crate::{cata_log, meltdown::*};

/// Top-level admin config. Lists every table the admin shell exposes.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AdminConfig {
    /// Tables exposed in the admin shell.
    pub tables: Vec<AdminTable>,
}

/// One table the admin shell knows about. Drives nav, list, detail, and form
/// pages for that table.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdminTable {
    /// SQL table name. Used in raw queries and URL paths.
    pub name: String,
    /// Human-readable label for the nav and headings.
    pub display_name: String,
    /// Columns the admin shell may render. Already filtered for redact rules.
    pub columns: Vec<AdminColumn>,
    /// Subset of column names rendered in the list view (in order). Empty
    /// means "fall back to all columns".
    pub list_columns: Vec<String>,
}

/// One column on an [`AdminTable`].
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdminColumn {
    /// SQL column name.
    pub name: String,
    /// True if this column was declared in the Primer's `Public` variant. The
    /// fallback `DB`-only projection sets this to `false`.
    pub public: bool,
}

impl AdminConfig {
    /// Construct from an explicit list of tables. The caller has already
    /// done any filtering they want.
    pub fn from_tables(tables: Vec<AdminTable>) -> Self {
        Self { tables }
    }

    /// Best-effort discovery from primer IR. Reads `<root>/target/primer/*.json`,
    /// projects each Contract to an [`AdminTable`]. Missing directory is fine
    /// (returns an empty config); malformed JSON files are skipped with a
    /// warning. A genuine IO error on the directory itself surfaces as a
    /// `MeltDown`.
    pub fn from_primer_ir(root: impl AsRef<Path>) -> Result<Self, MeltDown> {
        let dir = root.as_ref().join("target").join("primer");
        if !dir.exists() {
            return Ok(Self::default());
        }

        let mut tables = Vec::new();
        let entries = fs::read_dir(&dir).map_err(|e| {
            MeltDown::new(
                MeltType::FileOperationFailed,
                format!("failed to read primer IR dir {}: {}", dir.display(), e),
            )
        })?;

        let mut paths: Vec<PathBuf> = entries
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("json"))
            .collect();
        paths.sort();

        for path in paths {
            match load_contract(&path) {
                Ok(contract) => tables.push(table_from_contract(&contract)),
                Err(e) => {
                    cata_log!(
                        Warning,
                        format!("admin: skipping primer IR {}: {}", path.display(), e.log_message())
                    );
                }
            }
        }

        Ok(Self { tables })
    }

    /// Look up a table by name.
    pub fn table(&self, name: &str) -> Option<&AdminTable> {
        self.tables.iter().find(|t| t.name == name)
    }
}

fn load_contract(path: &Path) -> Result<Contract, MeltDown> {
    let bytes = fs::read(path).map_err(|e| {
        MeltDown::new(
            MeltType::FileOperationFailed,
            format!("read primer IR {}: {}", path.display(), e),
        )
    })?;

    serde_json::from_slice::<Contract>(&bytes).map_err(|e| {
        MeltDown::new(
            MeltType::DeserializationFailed,
            format!("parse primer IR {}: {}", path.display(), e),
        )
    })
}

/// Project a primer Contract to an admin table. Picks the `Public` variant if
/// any field declares it; otherwise falls back to `DB`. Drops anything that
/// looks like a secret.
fn table_from_contract(c: &Contract) -> AdminTable {
    let any_public = c
        .fields
        .iter()
        .any(|f| f.variants.contains(&Variant::Public));

    let target_variant = if any_public { Variant::Public } else { Variant::DB };

    let columns: Vec<AdminColumn> = c
        .fields
        .iter()
        .filter(|f| f.variants.contains(&target_variant))
        .filter(|f| !is_redacted_column(&f.name))
        .map(|f| AdminColumn {
            name: f.name.clone(),
            public: f.variants.contains(&Variant::Public),
        })
        .collect();

    let list_columns = c
        .admin_hints
        .as_ref()
        .map(|h| {
            h.list_columns
                .iter()
                .filter(|c| !is_redacted_column(c))
                .cloned()
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    let display_name = c
        .admin_hints
        .as_ref()
        .and_then(|h| h.label.clone())
        .unwrap_or_else(|| default_display_name(&c.table));

    AdminTable {
        name: c.table.clone(),
        display_name,
        columns,
        list_columns,
    }
}

/// Columns Catalyst will never display in the admin shell. We treat any name
/// containing `password_hash`, ending in `_secret`, or literally tagged
/// `redact` as off-limits.
fn is_redacted_column(name: &str) -> bool {
    let lower = name.to_lowercase();
    lower == "password_hash"
        || lower == "redact"
        || lower.ends_with("_secret")
        || lower.contains("password_hash")
}

/// Trivial `users` -> `Users` titlecasing for nav labels when no admin_hints
/// label is set. Underscores become spaces; each word starts uppercase.
fn default_display_name(table: &str) -> String {
    table
        .split('_')
        .map(|w| {
            let mut chars = w.chars();
            match chars.next() {
                None => String::new(),
                Some(c) => c.to_uppercase().chain(chars).collect(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redact_filter_catches_secrets() {
        assert!(is_redacted_column("password_hash"));
        assert!(is_redacted_column("api_secret"));
        assert!(is_redacted_column("user_password_hash"));
        assert!(!is_redacted_column("email"));
        assert!(!is_redacted_column("created_at"));
    }

    #[test]
    fn display_name_titlecases() {
        assert_eq!(default_display_name("users"), "Users");
        assert_eq!(default_display_name("api_keys"), "Api Keys");
    }

    #[test]
    fn from_tables_round_trips() {
        let tables = vec![AdminTable {
            name: "users".into(),
            display_name: "Users".into(),
            columns: vec![AdminColumn { name: "id".into(), public: true }],
            list_columns: vec!["id".into()],
        }];
        let cfg = AdminConfig::from_tables(tables);
        assert_eq!(cfg.tables.len(), 1);
        assert!(cfg.table("users").is_some());
        assert!(cfg.table("missing").is_none());
    }
}
