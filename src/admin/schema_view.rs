
use std::{
    fs,
    path::{Path, PathBuf},
};

use catalyst_primer::{Contract, Variant};
use serde::{Deserialize, Serialize};

use crate::{cata_log, meltdown::*};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AdminConfig {
    pub tables: Vec<AdminTable>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdminTable {
    pub name: String,
    pub display_name: String,
    pub columns: Vec<AdminColumn>,
    pub list_columns: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdminColumn {
    pub name: String,
    pub public: bool,
}

impl AdminConfig {
    pub fn from_tables(tables: Vec<AdminTable>) -> Self {
        Self { tables }
    }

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

fn is_redacted_column(name: &str) -> bool {
    let lower = name.to_lowercase();
    lower == "password_hash"
        || lower == "redact"
        || lower.ends_with("_secret")
        || lower.contains("password_hash")
}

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
