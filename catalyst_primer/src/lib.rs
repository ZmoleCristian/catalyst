//! # catalyst_primer
//!
//! Typed builder DSL for **Primer** — the per-resource policy overlay contract
//! that lives in a user's Catablast app under the `primer/` sub-crate.
//!
//! A Primer is a **policy overlay only**. It does NOT define schema:
//!
//! - Column existence, types, nullability come from `src/database/schema.rs`
//!   (Diesel-generated from SQL migrations).
//! - The Primer declares which columns appear in which **variants**
//!   (`DB`, `Insertable`, `Patch`, `Public`, `Admin`), how they're validated
//!   at the app layer, which **flow verbs** are exposed for the resource,
//!   and which column changes emit **WebSocket events**.
//!
//! See `catalyst/doc/SPEC_PRIMER.md` for the authoritative spec.
//!
//! ## Shape of a primer file
//!
//! ```ignore
//! use catalyst_primer::prelude::*;
//!
//! pub fn users() -> Contract {
//!     Contract::attach("users")
//!         .field("id",    Validation::default(), [Variant::DB, Variant::Public, Variant::Admin])
//!         .field("email", Validation::default().max_len(255).pattern(patterns::EMAIL),
//!                         [Variant::DB, Variant::Insertable, Variant::Patch,
//!                          Variant::Public, Variant::Admin])
//!         .verb(VerbKind::List, Auth::AuthRequired,
//!               FilterSpec::paginated().filterable(["role", "created_at"]))
//!         .verb(VerbKind::Get, Auth::AuthRequired, FilterSpec::default())
//!         .verb(VerbKind::Update, Auth::ScopedTo("id".into()), FilterSpec::default())
//!         .verb(VerbKind::Delete, Auth::AdminOnly, FilterSpec::default())
//! }
//! ```
//!
//! ## IR emission
//!
//! [`Contract::emit_ir`] takes a [`SchemaSnapshot`] (parsed elsewhere by Blast
//! from `schema.rs`) and produces a deterministic JSON IR consumable by Blast
//! codegen. Validates column references against the snapshot.

#![deny(missing_docs)]

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub mod list_query;
pub mod patterns;
pub mod ts_validator;
pub mod validator;

pub use list_query::{ListQuery, ListQueryError, SortDir, SortSpec};
pub use validator::Validator;

/// Convenience re-exports for primer authors.
pub mod prelude {
    pub use super::patterns;
    pub use super::{
        Auth, Contract, FieldSpec, FilterSpec, ListQuery, ListQueryError, SchemaSnapshot, SortDir,
        SortSpec, TableSnap, Validation, Validator, Variant, VerbKind, VerbSpec, WsDriver,
        WsEvents, WsPayload, WsScope,
    };
}

// ---------------------------------------------------------------------------
// Error
// ---------------------------------------------------------------------------

/// Errors produced when building or validating a [`Contract`].
#[derive(Debug, Error)]
pub enum BuildError {
    /// The target table does not exist in the supplied [`SchemaSnapshot`].
    #[error("primer attached to unknown table `{0}` (not in schema.rs snapshot)")]
    UnknownTable(String),
    /// A column referenced by a field, filter, or WS event is missing from the
    /// table's schema snapshot.
    #[error("column `{column}` referenced by primer for `{table}` is missing in schema.rs")]
    UnknownColumn {
        /// Table the primer is attached to.
        table: String,
        /// Column referenced by the primer but absent from the snapshot.
        column: String,
    },
    /// A regex pattern modifier failed to compile.
    #[error("invalid regex pattern `{pattern}`: {source}")]
    InvalidPattern {
        /// The user-supplied regex.
        pattern: String,
        /// Underlying compile error.
        #[source]
        source: regex::Error,
    },
    /// A field appears with no variants — primers must place every field in at
    /// least one variant or omit it entirely.
    #[error("field `{0}` declared with no variants")]
    EmptyVariants(String),
    /// Serialization of the IR JSON failed.
    #[error("failed to serialize primer IR: {0}")]
    Serde(#[from] serde_json::Error),
}

// ---------------------------------------------------------------------------
// Schema snapshot (input from blast's schema.rs parser)
// ---------------------------------------------------------------------------

/// Minimal view of the user's `schema.rs` passed in by Blast. The parser lives
/// elsewhere (in Blast); this crate accepts the parsed snapshot to validate
/// primer column references at IR-emit time.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SchemaSnapshot(
    /// Tables present in the user's `schema.rs`.
    pub Vec<TableSnap>,
);

/// Snapshot of one Diesel-defined table.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableSnap {
    /// Table name, matching the SQL identifier.
    pub name: String,
    /// Tuples of `(column_name, sql_type, nullable)` as inferred from
    /// `schema.rs`.
    pub columns: Vec<(String, String, bool)>,
}

impl SchemaSnapshot {
    /// Find a table snapshot by name.
    pub fn table(&self, name: &str) -> Option<&TableSnap> {
        self.0.iter().find(|t| t.name == name)
    }
}

// ---------------------------------------------------------------------------
// Variants
// ---------------------------------------------------------------------------

/// The struct variant a field appears in. Blast generates separate Rust types
/// per variant by cross-referencing the schema snapshot for actual field types.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Variant {
    /// Physical DB row (Queryable / AsChangeset from Diesel).
    DB,
    /// POST body for create endpoints.
    Insertable,
    /// PATCH body for update endpoints (every field optional).
    Patch,
    /// Response body for public reads.
    Public,
    /// Response body for admin reads — may include admin-only columns.
    Admin,
}

// ---------------------------------------------------------------------------
// Validation
// ---------------------------------------------------------------------------

/// App-level validation overlay for a single field.
///
/// These are app-level concerns layered on top of DB constraints — DB-level
/// `NOT NULL`, `varchar(N)`, `CHECK`, defaults stay in SQL migrations. The
/// validation here is enforced at the transport layer (and codegen'd into both
/// Rust and TS validators).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Validation {
    /// Regex the value must match.
    pub pattern: Option<String>,
    /// Maximum string length (UTF-8 chars).
    pub max_len: Option<usize>,
    /// Minimum string length.
    pub min_len: Option<usize>,
    /// Numeric lower bound (inclusive).
    pub min: Option<i64>,
    /// Numeric upper bound (inclusive).
    pub max: Option<i64>,
    /// Whitelist of allowed string values (for text columns mapping to enums).
    pub enum_values: Option<Vec<String>>,
    /// Discrete typed validators pushed via [`Validation::validates`]. Codegen
    /// emits matching Rust + TS validator functions from this list.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub validators: Vec<Validator>,
}

impl Validation {
    /// Set a regex pattern modifier. Compiled at IR-emit time; an invalid
    /// regex surfaces as [`BuildError::InvalidPattern`].
    pub fn pattern(mut self, pat: impl Into<String>) -> Self {
        self.pattern = Some(pat.into());
        self
    }

    /// Set the maximum string length.
    pub fn max_len(mut self, n: usize) -> Self {
        self.max_len = Some(n);
        self
    }

    /// Set the minimum string length.
    pub fn min_len(mut self, n: usize) -> Self {
        self.min_len = Some(n);
        self
    }

    /// Set the numeric lower bound.
    pub fn min(mut self, n: i64) -> Self {
        self.min = Some(n);
        self
    }

    /// Set the numeric upper bound.
    pub fn max(mut self, n: i64) -> Self {
        self.max = Some(n);
        self
    }

    /// Restrict to a fixed set of allowed string values.
    pub fn enum_values<I, S>(mut self, vals: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.enum_values = Some(vals.into_iter().map(Into::into).collect());
        self
    }

    /// Push a discrete [`Validator`] onto this field. Validators are codegen'd
    /// to both Rust (transport-layer pre-flow validation) and TS (frontend
    /// form validators) — see [`crate::ts_validator::emit_ts`].
    pub fn validates(mut self, v: Validator) -> Self {
        self.validators.push(v);
        self
    }
}

// ---------------------------------------------------------------------------
// Field
// ---------------------------------------------------------------------------

/// A primer's declaration for one column on the target table.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldSpec {
    /// Column name (must exist in [`SchemaSnapshot`] at IR-emit time).
    pub name: String,
    /// Variants this column appears in.
    pub variants: Vec<Variant>,
    /// App-level validation modifiers.
    pub validation: Validation,
}

// ---------------------------------------------------------------------------
// Verbs / flows
// ---------------------------------------------------------------------------

/// One of the V1 flow verbs Blast can generate from a primer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VerbKind {
    /// `GET /resource` with paging + filters.
    List,
    /// `GET /resource/:id`.
    Get,
    /// `POST /resource`.
    Create,
    /// `PATCH /resource/:id`.
    Update,
    /// `DELETE /resource/:id`.
    Delete,
}

/// Auth hint declared on a verb. Picked once per verb; complex auth (team
/// membership, conditional, etc.) requires a custom flow instead.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Auth {
    /// No authentication required.
    Public,
    /// Any valid session.
    AuthRequired,
    /// Admin role required.
    AdminOnly,
    /// Session `user_id` must equal `row.{field}` (ownership check).
    ScopedTo(String),
    /// Allow-list of role names.
    Roles(Vec<String>),
}

/// Modifiers for the `List` verb (paging + filterable column whitelist +
/// sortable column whitelist + per-resource page-size cap).
/// Other verbs use [`FilterSpec::default()`].
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FilterSpec {
    /// Whether the endpoint supports `?page&page_size&sort=` parameters.
    pub paginated: bool,
    /// Whitelist of columns that may appear in `?filter[col]=val`. All names
    /// are validated against the schema snapshot at IR-emit time.
    pub filterable_columns: Vec<String>,
    /// Whitelist of columns the client may sort by via `?sort=col`. Empty
    /// means "PK only" — Blast resolves the PK from `schema.rs` at codegen
    /// time. All names are validated against the schema snapshot.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sortable_columns: Vec<String>,
    /// Default sort applied when the request omits `?sort=`. Stored as the
    /// raw wire form (`col` or `-col`); a `-` prefix means descending. The
    /// underlying column is validated against the schema snapshot.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_sort: Option<String>,
    /// Per-resource page-size cap. Overrides the global wire default
    /// ([`crate::list_query::MAX_PAGE_SIZE`]) downward — set to a smaller
    /// number for resources where larger pages are expensive. `None` means
    /// "use the wire-level cap".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_page_size: Option<u32>,
}

impl FilterSpec {
    /// A list-verb spec with paging enabled.
    pub fn paginated() -> Self {
        Self {
            paginated: true,
            ..Self::default()
        }
    }

    /// Set the filterable column whitelist.
    pub fn filterable<I, S>(mut self, cols: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.filterable_columns = cols.into_iter().map(Into::into).collect();
        self
    }

    /// Alias for [`FilterSpec::filterable`] matching the SPEC's
    /// `.filtered_by([...])` wording.
    pub fn filtered_by<I, S>(self, cols: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.filterable(cols)
    }

    /// Set the sortable column whitelist. Empty (the default) means "PK
    /// only", resolved by Blast at codegen time.
    pub fn sortable_by<I, S>(mut self, cols: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.sortable_columns = cols.into_iter().map(Into::into).collect();
        self
    }

    /// Set the default sort applied when `?sort=` is omitted. Accepts the raw
    /// wire form (`col` or `-col`).
    pub fn default_sort(mut self, sort: impl Into<String>) -> Self {
        self.default_sort = Some(sort.into());
        self
    }

    /// Override the per-resource page-size cap downward.
    pub fn max_page_size(mut self, n: u32) -> Self {
        self.max_page_size = Some(n);
        self
    }
}

/// One flow-verb declaration on a [`Contract`].
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerbSpec {
    /// Which verb this is (list, get, create, update, delete).
    pub kind: VerbKind,
    /// Auth hint applied at the transport layer.
    pub auth: Auth,
    /// Filter / paging spec (only meaningful for `List`).
    pub filter: FilterSpec,
}

// ---------------------------------------------------------------------------
// WebSocket events
// ---------------------------------------------------------------------------

/// Payload shape for emitted WS events.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum WsPayload {
    /// The full Public-variant row.
    FullPublicRow,
    /// Just the row id.
    IdOnly,
}

/// Topic scope for emitted WS events. The chosen variant determines how Relay
/// routes the event to subscribers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum WsScope {
    /// Single global topic shared by all subscribers.
    Global,
    /// Topic key is the value of the named column on the changed row, e.g.
    /// `WsScope::TopicParam("owner_id")` → `orders:owner:42`.
    TopicParam(String),
}

/// Publish driver for WS events.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WsDriver {
    /// In-process app-layer fanout (default).
    AppLayer,
    /// Postgres `LISTEN/NOTIFY` (opt-in).
    PgListenNotify,
}

impl Default for WsDriver {
    fn default() -> Self {
        Self::AppLayer
    }
}

/// WebSocket event declaration for a resource. Drives Relay topic registration
/// and publish call codegen.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WsEvents {
    /// Columns whose change emits an event. All names are validated against
    /// the schema snapshot at IR-emit time.
    pub trigger_columns: Vec<String>,
    /// Payload sent to subscribers.
    pub payload: WsPayload,
    /// Topic scope strategy.
    pub scope: WsScope,
    /// Publish driver.
    pub driver: WsDriver,
}

impl WsEvents {
    /// New WS event spec, defaulting to full public row + global scope +
    /// app-layer driver.
    pub fn new() -> Self {
        Self {
            trigger_columns: Vec::new(),
            payload: WsPayload::FullPublicRow,
            scope: WsScope::Global,
            driver: WsDriver::default(),
        }
    }

    /// Set the trigger columns.
    pub fn emit_on_change_of<I, S>(mut self, cols: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.trigger_columns = cols.into_iter().map(Into::into).collect();
        self
    }

    /// Set the payload shape.
    pub fn payload(mut self, p: WsPayload) -> Self {
        self.payload = p;
        self
    }

    /// Set the topic scope.
    pub fn scope(mut self, s: WsScope) -> Self {
        self.scope = s;
        self
    }

    /// Set the publish driver.
    pub fn driver(mut self, d: WsDriver) -> Self {
        self.driver = d;
        self
    }
}

impl Default for WsEvents {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------------------
// Admin hints
// ---------------------------------------------------------------------------

/// Optional hints for the generic admin shell. Currently a thin sketch — see
/// `catalyst/doc/SPEC_ADMIN.md` for the design and expand here when the spec
/// firms up.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AdminHints {
    /// Display label for the resource in the admin nav.
    pub label: Option<String>,
    /// Columns to show in the admin list view.
    pub list_columns: Vec<String>,
    /// Columns to use as a search filter in the admin list view.
    pub search_columns: Vec<String>,
}

// ---------------------------------------------------------------------------
// Contract
// ---------------------------------------------------------------------------

/// Per-resource policy contract. Built up via the typed builder, then handed
/// to [`Contract::emit_ir`] to produce serializable JSON IR for Blast.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Contract {
    /// Target table name (must exist in the [`SchemaSnapshot`]).
    pub table: String,
    /// Field declarations.
    pub fields: Vec<FieldSpec>,
    /// Verb declarations.
    pub verbs: Vec<VerbSpec>,
    /// Optional WS event declaration.
    pub ws_events: Option<WsEvents>,
    /// Optional admin hints.
    pub admin_hints: Option<AdminHints>,
}

impl Contract {
    /// Start a contract attached to the given table name.
    pub fn attach(table: impl Into<String>) -> Self {
        Self {
            table: table.into(),
            fields: Vec::new(),
            verbs: Vec::new(),
            ws_events: None,
            admin_hints: None,
        }
    }

    /// Declare a field policy. The `variants` argument may be any iterable of
    /// [`Variant`]s (slice, array, vec).
    pub fn field<I>(mut self, name: impl Into<String>, validation: Validation, variants: I) -> Self
    where
        I: IntoIterator<Item = Variant>,
    {
        self.fields.push(FieldSpec {
            name: name.into(),
            variants: variants.into_iter().collect(),
            validation,
        });
        self
    }

    /// Declare an exposed flow verb.
    pub fn verb(mut self, kind: VerbKind, auth: Auth, filter: FilterSpec) -> Self {
        self.verbs.push(VerbSpec { kind, auth, filter });
        self
    }

    /// Attach a WebSocket events block.
    pub fn ws_events(mut self, ws: WsEvents) -> Self {
        self.ws_events = Some(ws);
        self
    }

    /// Attach admin shell hints.
    pub fn admin_hints(mut self, hints: AdminHints) -> Self {
        self.admin_hints = Some(hints);
        self
    }

    /// Validate against the schema snapshot and produce serializable IR JSON.
    ///
    /// Errors out if:
    /// - the target table is not present in the snapshot
    /// - any referenced column (field, filter, WS trigger) is missing
    /// - any field has an empty variants list
    /// - any regex pattern fails to compile
    pub fn emit_ir(&self, schema: &SchemaSnapshot) -> Result<IrJson, BuildError> {
        let table = schema
            .table(&self.table)
            .ok_or_else(|| BuildError::UnknownTable(self.table.clone()))?;

        let known: std::collections::HashSet<&str> =
            table.columns.iter().map(|(n, _, _)| n.as_str()).collect();

        for f in &self.fields {
            if f.variants.is_empty() {
                return Err(BuildError::EmptyVariants(f.name.clone()));
            }
            if !known.contains(f.name.as_str()) {
                return Err(BuildError::UnknownColumn {
                    table: self.table.clone(),
                    column: f.name.clone(),
                });
            }
            if let Some(pat) = &f.validation.pattern {
                regex::Regex::new(pat).map_err(|source| BuildError::InvalidPattern {
                    pattern: pat.clone(),
                    source,
                })?;
            }
            for v in &f.validation.validators {
                if let Validator::Regex(pat) = v {
                    regex::Regex::new(pat).map_err(|source| BuildError::InvalidPattern {
                        pattern: pat.clone(),
                        source,
                    })?;
                }
            }
        }

        for v in &self.verbs {
            for col in &v.filter.filterable_columns {
                if !known.contains(col.as_str()) {
                    return Err(BuildError::UnknownColumn {
                        table: self.table.clone(),
                        column: col.clone(),
                    });
                }
            }
            for col in &v.filter.sortable_columns {
                if !known.contains(col.as_str()) {
                    return Err(BuildError::UnknownColumn {
                        table: self.table.clone(),
                        column: col.clone(),
                    });
                }
            }
            if let Some(raw) = &v.filter.default_sort {
                let col = raw.strip_prefix('-').unwrap_or(raw.as_str());
                if col.is_empty() || !known.contains(col) {
                    return Err(BuildError::UnknownColumn {
                        table: self.table.clone(),
                        column: col.to_string(),
                    });
                }
            }
            if let Auth::ScopedTo(col) = &v.auth {
                if !known.contains(col.as_str()) {
                    return Err(BuildError::UnknownColumn {
                        table: self.table.clone(),
                        column: col.clone(),
                    });
                }
            }
        }

        if let Some(ws) = &self.ws_events {
            for col in &ws.trigger_columns {
                if !known.contains(col.as_str()) {
                    return Err(BuildError::UnknownColumn {
                        table: self.table.clone(),
                        column: col.clone(),
                    });
                }
            }
            if let WsScope::TopicParam(col) = &ws.scope {
                if !known.contains(col.as_str()) {
                    return Err(BuildError::UnknownColumn {
                        table: self.table.clone(),
                        column: col.clone(),
                    });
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

/// Serializable Primer IR. Wraps a `serde_json::Value` so callers can either
/// inspect or write it directly.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IrJson {
    /// The JSON IR document.
    pub value: serde_json::Value,
}

impl IrJson {
    /// Render as a deterministic JSON string with sorted keys.
    pub fn to_pretty_json(&self) -> Result<String, BuildError> {
        // Re-serialize via BTreeMap to enforce key ordering at every object
        // level for byte-identical output across runs.
        let normalized = sort_value(self.value.clone());
        Ok(serde_json::to_string_pretty(&normalized)?)
    }
}

/// Recursively sort all object keys so JSON output is deterministic.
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

    fn snap() -> SchemaSnapshot {
        SchemaSnapshot(vec![TableSnap {
            name: "users".into(),
            columns: vec![
                ("id".into(), "Int4".into(), false),
                ("email".into(), "Text".into(), false),
                ("role".into(), "Text".into(), false),
                ("created_at".into(), "Timestamptz".into(), false),
            ],
        }])
    }

    #[test]
    fn happy_path_emits_ir() {
        let c = Contract::attach("users")
            .field(
                "id",
                Validation::default(),
                [Variant::DB, Variant::Public, Variant::Admin],
            )
            .field(
                "email",
                Validation::default().max_len(255).pattern(patterns::EMAIL),
                [Variant::DB, Variant::Insertable, Variant::Public],
            )
            .verb(
                VerbKind::List,
                Auth::AuthRequired,
                FilterSpec::paginated().filterable(["role", "created_at"]),
            )
            .verb(VerbKind::Update, Auth::ScopedTo("id".into()), FilterSpec::default());
        let ir = c.emit_ir(&snap()).expect("emit_ir ok");
        let s = ir.to_pretty_json().unwrap();
        assert!(s.contains("\"table\""));
    }

    #[test]
    fn unknown_table_errors() {
        let c = Contract::attach("nope");
        let err = c.emit_ir(&snap()).unwrap_err();
        assert!(matches!(err, BuildError::UnknownTable(_)));
    }

    #[test]
    fn unknown_column_errors() {
        let c = Contract::attach("users").field(
            "ghost",
            Validation::default(),
            [Variant::DB],
        );
        let err = c.emit_ir(&snap()).unwrap_err();
        assert!(matches!(err, BuildError::UnknownColumn { .. }));
    }

    #[test]
    fn empty_variants_errors() {
        let c = Contract::attach("users").field("email", Validation::default(), []);
        let err = c.emit_ir(&snap()).unwrap_err();
        assert!(matches!(err, BuildError::EmptyVariants(_)));
    }

    #[test]
    fn sortable_and_default_sort_serialize() {
        let c = Contract::attach("users")
            .field("id", Validation::default(), [Variant::DB])
            .verb(
                VerbKind::List,
                Auth::AuthRequired,
                FilterSpec::paginated()
                    .filtered_by(["role"])
                    .sortable_by(["created_at", "email"])
                    .default_sort("-created_at")
                    .max_page_size(100),
            );
        let s = c.emit_ir(&snap()).unwrap().to_pretty_json().unwrap();
        assert!(s.contains("\"sortable_columns\""));
        assert!(s.contains("\"default_sort\": \"-created_at\""));
        assert!(s.contains("\"max_page_size\": 100"));
    }

    #[test]
    fn unknown_sortable_column_errors() {
        let c = Contract::attach("users").verb(
            VerbKind::List,
            Auth::AuthRequired,
            FilterSpec::paginated().sortable_by(["ghost"]),
        );
        let err = c.emit_ir(&snap()).unwrap_err();
        assert!(matches!(err, BuildError::UnknownColumn { .. }));
    }

    #[test]
    fn unknown_default_sort_column_errors() {
        let c = Contract::attach("users").verb(
            VerbKind::List,
            Auth::AuthRequired,
            FilterSpec::paginated().default_sort("-ghost"),
        );
        let err = c.emit_ir(&snap()).unwrap_err();
        assert!(matches!(err, BuildError::UnknownColumn { .. }));
    }

    #[test]
    fn validators_serialize_into_ir() {
        let c = Contract::attach("users").field(
            "email",
            Validation::default()
                .validates(Validator::Required)
                .validates(Validator::Email)
                .validates(Validator::MaxLen(255)),
            [Variant::DB, Variant::Public],
        );
        let s = c.emit_ir(&snap()).unwrap().to_pretty_json().unwrap();
        assert!(s.contains("\"validators\""));
        assert!(s.contains("\"Email\""));
        assert!(s.contains("\"Required\""));
        assert!(s.contains("\"MaxLen\""));
    }

    #[test]
    fn validator_regex_compiles() {
        let c = Contract::attach("users").field(
            "email",
            Validation::default().validates(Validator::Regex("(".into())),
            [Variant::DB],
        );
        let err = c.emit_ir(&snap()).unwrap_err();
        assert!(matches!(err, BuildError::InvalidPattern { .. }));
    }

    #[test]
    fn bad_regex_errors() {
        let c = Contract::attach("users").field(
            "email",
            Validation::default().pattern("("),
            [Variant::DB],
        );
        let err = c.emit_ir(&snap()).unwrap_err();
        assert!(matches!(err, BuildError::InvalidPattern { .. }));
    }
}
