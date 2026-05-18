use std::{
    collections::{BTreeMap, HashMap},
    io::Error as IoError,
    panic::Location,
    sync::OnceLock,
    time::Duration,
};

#[cfg(not(target_arch = "wasm32"))]
use axum::{
    extract::rejection::JsonRejection,
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
#[cfg(not(target_arch = "wasm32"))]
use diesel::result::{DatabaseErrorKind, Error as DieselError};
use thiserror::Error;

#[cfg(not(target_arch = "wasm32"))]
use crate::cata_log;
use crate::structs::vendored::leptos::WireError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeltCategory {
    Client,
    Server,
    Transient,
}

#[derive(Debug, Clone, Copy, Eq)]
pub struct MeltKind(&'static str);

impl MeltKind {
    pub const fn declare(s: &'static str) -> Self {
        Self(s)
    }
    pub const fn as_str(self) -> &'static str {
        self.0
    }
}

impl PartialEq for MeltKind {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

pub trait MeltMessageProvider: Send + Sync {
    fn user_message(&self, m: &MeltDown) -> Option<String>;
}

static PROVIDER: OnceLock<Box<dyn MeltMessageProvider>> = OnceLock::new();

pub fn register_provider(p: Box<dyn MeltMessageProvider>) {
    if PROVIDER.set(p).is_err() {
        panic!("meltdown provider already registered");
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum MeltType {
    DatabaseConnection,
    DatabaseError,
    RecordNotFound,
    UniqueViolation,
    ForeignKeyViolation,
    CheckViolation,
    NotNullViolation,

    AuthRejected,
    SessionExpired,
    SessionInvalid,
    SessionMissing,
    InsufficientPermissions,

    ValidationFailed { fields: BTreeMap<String, Vec<String>> },
    BadRequest,

    Unauthorized,
    Forbidden,
    NotFound,
    Conflict,
    UnprocessableEntity,
    MethodNotAllowed,
    TooManyRequests,

    FileNotFound,
    FilePermissionDenied,
    FileOperationFailed,

    SerializationFailed,
    DeserializationFailed,
    ConfigurationError,
    EnvironmentError,

    ExternalServiceError,

    Custom(MeltKind),
}

#[derive(Debug, Error, Clone)]
#[error("{details}")]
pub struct MeltDown {
    pub melt_type: MeltType,
    pub details: String,
    pub inline_message: Option<String>,
    pub context: Option<HashMap<String, String>>,
    pub retry_after: Option<Duration>,
    pub transient: bool,
    pub origin: String,
    pub chain: Vec<String>,
    #[source]
    pub source: Option<std::sync::Arc<dyn std::error::Error + Send + Sync>>,
}

impl MeltDown {
    #[track_caller]
    pub fn new(melt_type: MeltType, details: impl Into<String>) -> Self {
        let loc = Location::caller();
        let transient = default_transient(&melt_type);
        Self {
            melt_type,
            details: details.into(),
            inline_message: None,
            context: None,
            retry_after: None,
            transient,
            origin: format!("{}:{}", loc.file(), loc.line()),
            chain: Vec::new(),
            source: None,
        }
    }

    #[track_caller]
    pub fn context(mut self, msg: impl Into<String>) -> Self {
        let loc = Location::caller();
        self.chain.push(format!("{}:{} {}", loc.file(), loc.line(), msg.into()));
        self
    }

    pub fn with_source(mut self, source: impl std::error::Error + Send + Sync + 'static) -> Self {
        self.source = Some(std::sync::Arc::new(source));
        self
    }

    pub fn with_inline_message(mut self, message: impl Into<String>) -> Self {
        self.inline_message = Some(message.into());
        self
    }

    pub fn with_context(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.context.get_or_insert_with(HashMap::new).insert(key.into(), value.into());
        self
    }

    pub fn retry_after(mut self, after: Duration) -> Self {
        self.retry_after = Some(after);
        self
    }

    pub fn mark_transient(mut self, transient: bool) -> Self {
        self.transient = transient;
        self
    }

    pub fn user_message(&self) -> String {
        match &self.inline_message {
            Some(msg) => return msg.clone(),
            None => {}
        }
        let from_provider = match PROVIDER.get() {
            Some(p) => p.user_message(self),
            None => None,
        };
        match from_provider {
            Some(s) => s,
            None => self.default_user_message(),
        }
    }

    fn default_user_message(&self) -> String {
        match &self.melt_type {
            MeltType::DatabaseConnection => "Unable to connect to database. Please try again later.".to_string(),
            MeltType::DatabaseError => "A database error occurred. Please try again later.".to_string(),
            MeltType::RecordNotFound => format!("{} not found.", self.details),
            MeltType::UniqueViolation => format!("{} already exists.", self.details),
            MeltType::ForeignKeyViolation => "Referenced data does not exist.".to_string(),
            MeltType::CheckViolation => "Data validation constraints were not met.".to_string(),
            MeltType::NotNullViolation => format!("{} is required.", self.details),

            MeltType::AuthRejected => "Invalid username or password.".to_string(),
            MeltType::SessionExpired => "Your session has expired. Please log in again.".to_string(),
            MeltType::SessionInvalid => "Invalid session. Please log in again.".to_string(),
            MeltType::SessionMissing => "Authentication required.".to_string(),
            MeltType::InsufficientPermissions => "You don't have permission to perform this action.".to_string(),

            MeltType::ValidationFailed { fields } => {
                if fields.is_empty() {
                    "Validation failed".to_string()
                } else {
                    let mut parts: Vec<String> = Vec::new();
                    for (k, msgs) in fields {
                        parts.push(format!("{}: {}", k, msgs.join(", ")));
                    }
                    format!("Validation failed: {}", parts.join("; "))
                }
            }
            MeltType::BadRequest => format!("Bad request: {}", self.details),

            MeltType::Unauthorized => format!("Unauthorized: {}", self.details),
            MeltType::Forbidden => format!("Forbidden: {}", self.details),
            MeltType::NotFound => format!("{} not found.", self.details),
            MeltType::Conflict => {
                if self.details.is_empty() {
                    "A conflict occurred.".to_string()
                } else {
                    format!("Conflict: {}", self.details)
                }
            }
            MeltType::UnprocessableEntity => {
                if self.details.is_empty() {
                    "The request could not be processed.".to_string()
                } else {
                    format!("Unprocessable: {}", self.details)
                }
            }
            MeltType::MethodNotAllowed => format!("Method {} not allowed.", self.details),
            MeltType::TooManyRequests => "Too many requests. Please slow down.".to_string(),

            MeltType::FileNotFound => format!("File not found: {}", self.details),
            MeltType::FilePermissionDenied => "Permission denied accessing file.".to_string(),
            MeltType::FileOperationFailed => "File operation failed.".to_string(),

            MeltType::SerializationFailed => "Data processing error.".to_string(),
            MeltType::DeserializationFailed => "Data processing error.".to_string(),
            MeltType::ConfigurationError => "Application configuration error.".to_string(),
            MeltType::EnvironmentError => "Environment setup error.".to_string(),

            MeltType::ExternalServiceError => "External service error.".to_string(),

            MeltType::Custom(kind) => format!("error: {}", kind.as_str()),
        }
    }

    pub fn log_message(&self) -> String {
        let mut message = format!("[{}] {} [origin={}]", self.melt_type_str(), self.details, self.origin);

        for breadcrumb in &self.chain {
            message.push_str(&format!("\n    via={}", breadcrumb));
        }

        self.context.as_ref().map(|context| {
            for (key, value) in context {
                message.push_str(&format!(" | {}={}", key, value));
            }
        });

        self.source.as_ref().map(|source| {
            message.push_str(&format!(" | source: {}", source));
        });

        message
    }

    pub fn wire_kind(&self) -> String {
        match &self.melt_type {
            MeltType::Custom(kind) => format!("Custom:{}", kind.as_str()),
            _other => self.melt_type_str().to_string(),
        }
    }

    pub fn wire_fields(&self) -> BTreeMap<String, Vec<String>> {
        match &self.melt_type {
            MeltType::ValidationFailed { fields } => fields.clone(),
            _other => BTreeMap::new(),
        }
    }

    pub fn melt_type_str(&self) -> &'static str {
        match &self.melt_type {
            MeltType::DatabaseConnection => "DatabaseConnection",
            MeltType::DatabaseError => "DatabaseError",
            MeltType::RecordNotFound => "RecordNotFound",
            MeltType::UniqueViolation => "UniqueViolation",
            MeltType::ForeignKeyViolation => "ForeignKeyViolation",
            MeltType::CheckViolation => "CheckViolation",
            MeltType::NotNullViolation => "NotNullViolation",
            MeltType::AuthRejected => "AuthRejected",
            MeltType::SessionExpired => "SessionExpired",
            MeltType::SessionInvalid => "SessionInvalid",
            MeltType::SessionMissing => "SessionMissing",
            MeltType::InsufficientPermissions => "InsufficientPermissions",
            MeltType::ValidationFailed { .. } => "ValidationFailed",
            MeltType::BadRequest => "BadRequest",
            MeltType::Unauthorized => "Unauthorized",
            MeltType::Forbidden => "Forbidden",
            MeltType::NotFound => "NotFound",
            MeltType::Conflict => "Conflict",
            MeltType::UnprocessableEntity => "UnprocessableEntity",
            MeltType::MethodNotAllowed => "MethodNotAllowed",
            MeltType::TooManyRequests => "TooManyRequests",
            MeltType::FileNotFound => "FileNotFound",
            MeltType::FilePermissionDenied => "FilePermissionDenied",
            MeltType::FileOperationFailed => "FileOperationFailed",
            MeltType::SerializationFailed => "SerializationFailed",
            MeltType::DeserializationFailed => "DeserializationFailed",
            MeltType::ConfigurationError => "ConfigurationError",
            MeltType::EnvironmentError => "EnvironmentError",
            MeltType::ExternalServiceError => "ExternalServiceError",
            MeltType::Custom(_) => "Custom",
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn status_code(&self) -> StatusCode {
        match &self.melt_type {
            MeltType::AuthRejected | MeltType::SessionExpired | MeltType::SessionInvalid | MeltType::SessionMissing | MeltType::Unauthorized => StatusCode::UNAUTHORIZED,

            MeltType::InsufficientPermissions | MeltType::Forbidden | MeltType::FilePermissionDenied => StatusCode::FORBIDDEN,

            MeltType::ValidationFailed { .. } | MeltType::UnprocessableEntity => StatusCode::UNPROCESSABLE_ENTITY,

            MeltType::BadRequest | MeltType::CheckViolation | MeltType::NotNullViolation => StatusCode::BAD_REQUEST,

            MeltType::NotFound | MeltType::RecordNotFound | MeltType::FileNotFound => StatusCode::NOT_FOUND,

            MeltType::MethodNotAllowed => StatusCode::METHOD_NOT_ALLOWED,

            MeltType::UniqueViolation | MeltType::ForeignKeyViolation | MeltType::Conflict => StatusCode::CONFLICT,

            MeltType::TooManyRequests => StatusCode::TOO_MANY_REQUESTS,

            MeltType::ExternalServiceError => StatusCode::SERVICE_UNAVAILABLE,

            MeltType::DatabaseConnection
            | MeltType::DatabaseError
            | MeltType::FileOperationFailed
            | MeltType::SerializationFailed
            | MeltType::DeserializationFailed
            | MeltType::ConfigurationError
            | MeltType::EnvironmentError
            | MeltType::Custom(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

fn pick_unique_field(constraint: Option<&str>) -> &'static str {
    let Some(c) = constraint else {
        return "This value";
    };
    if c.contains("email") || c.contains("users_email_key") {
        "Email"
    } else if c.contains("token") || c.contains("sessions_token_key") {
        "Session token"
    } else {
        "This value"
    }
}

fn column_name_or_unknown(name: Option<&str>) -> String {
    let Some(c) = name else {
        return "Unknown field".to_string();
    };
    c.to_string()
}

fn default_transient(melt_type: &MeltType) -> bool {
    matches!(melt_type, MeltType::DatabaseConnection | MeltType::ExternalServiceError | MeltType::TooManyRequests)
}

impl MeltDown {
    pub fn is_transient(&self) -> bool {
        self.transient
    }

    pub fn is_permanent(&self) -> bool {
        matches!(
            self.melt_type,
            MeltType::ValidationFailed { .. }
                | MeltType::BadRequest
                | MeltType::UnprocessableEntity
                | MeltType::MethodNotAllowed
                | MeltType::AuthRejected
                | MeltType::Unauthorized
                | MeltType::Forbidden
                | MeltType::InsufficientPermissions
                | MeltType::SessionMissing
                | MeltType::SessionInvalid
                | MeltType::SessionExpired
                | MeltType::NotFound
                | MeltType::RecordNotFound
                | MeltType::FileNotFound
                | MeltType::FilePermissionDenied
                | MeltType::Conflict
                | MeltType::UniqueViolation
                | MeltType::ForeignKeyViolation
                | MeltType::CheckViolation
                | MeltType::NotNullViolation
                | MeltType::SerializationFailed
                | MeltType::DeserializationFailed
                | MeltType::ConfigurationError
                | MeltType::EnvironmentError
        )
    }

    pub fn category(&self) -> MeltCategory {
        if self.transient {
            return MeltCategory::Transient;
        }

        #[cfg(not(target_arch = "wasm32"))]
        {
            let code = self.status_code().as_u16();
            if (400..500).contains(&code) {
                return MeltCategory::Client;
            }
            return MeltCategory::Server;
        }

        #[cfg(target_arch = "wasm32")]
        {
            match &self.melt_type {
                MeltType::AuthRejected
                | MeltType::SessionExpired
                | MeltType::SessionInvalid
                | MeltType::SessionMissing
                | MeltType::Unauthorized
                | MeltType::InsufficientPermissions
                | MeltType::Forbidden
                | MeltType::FilePermissionDenied
                | MeltType::ValidationFailed { .. }
                | MeltType::UnprocessableEntity
                | MeltType::BadRequest
                | MeltType::CheckViolation
                | MeltType::NotNullViolation
                | MeltType::NotFound
                | MeltType::RecordNotFound
                | MeltType::FileNotFound
                | MeltType::MethodNotAllowed
                | MeltType::UniqueViolation
                | MeltType::ForeignKeyViolation
                | MeltType::Conflict
                | MeltType::TooManyRequests => MeltCategory::Client,
                _other => MeltCategory::Server,
            }
        }
    }

    pub fn is(&self, t: MeltType) -> bool {
        match (&self.melt_type, &t) {
            (MeltType::Custom(a), MeltType::Custom(b)) => a == b,
            (melt_a, melt_b) => melt_a == melt_b,
        }
    }
}

impl From<std::env::VarError> for MeltDown {
    #[track_caller]
    fn from(err: std::env::VarError) -> Self {
        MeltDown::new(MeltType::EnvironmentError, "Environment variable error").with_source(err)
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl From<JsonRejection> for MeltDown {
    #[track_caller]
    fn from(rej: JsonRejection) -> Self {
        MeltDown::bad_request(rej.body_text()).with_inline_message("Invalid request body.")
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl From<DieselError> for MeltDown {
    #[track_caller]
    fn from(err: DieselError) -> Self {
        match err {
            DieselError::DatabaseError(kind, ref info) => match kind {
                DatabaseErrorKind::UniqueViolation => {
                    let field = pick_unique_field(info.constraint_name());
                    let error = MeltDown::new(MeltType::UniqueViolation, field).with_context("error_type", "database_unique_violation");
                    let Some(constraint) = info.constraint_name() else {
                        return error;
                    };
                    error.with_context("constraint", constraint)
                }
                DatabaseErrorKind::ForeignKeyViolation => {
                    let error = MeltDown::new(MeltType::ForeignKeyViolation, "Related record not found").with_context("error_type", "database_foreign_key_violation");
                    let Some(constraint) = info.constraint_name() else {
                        return error;
                    };
                    error.with_context("constraint", constraint)
                }
                DatabaseErrorKind::CheckViolation => {
                    let error = MeltDown::new(MeltType::CheckViolation, "Check constraint failed");
                    let Some(constraint) = info.constraint_name() else {
                        return error;
                    };
                    error.with_context("constraint", constraint)
                }
                DatabaseErrorKind::NotNullViolation => {
                    let column = column_name_or_unknown(info.column_name());
                    let error = MeltDown::new(MeltType::NotNullViolation, column);
                    let Some(table) = info.table_name() else {
                        return error;
                    };
                    error.with_context("table", table)
                }
                other_kind => MeltDown::new(MeltType::DatabaseError, format!("Database error: {:?}", other_kind)),
            },
            DieselError::NotFound => MeltDown::new(MeltType::RecordNotFound, "Record"),
            DieselError::RollbackTransaction => MeltDown::new(MeltType::DatabaseError, "Transaction rolled back"),
            DieselError::AlreadyInTransaction => MeltDown::new(MeltType::DatabaseError, "Already in transaction"),
            DieselError::QueryBuilderError(e) => MeltDown::new(MeltType::DatabaseError, format!("Query builder error: {}", e)),
            DieselError::DeserializationError(e) => MeltDown::new(MeltType::DeserializationFailed, format!("Failed to deserialize result: {}", e)),
            DieselError::SerializationError(e) => MeltDown::new(MeltType::SerializationFailed, format!("Failed to serialize data: {}", e)),
            other_err => MeltDown::new(MeltType::DatabaseError, format!("Database error: {:?}", other_err)),
        }
    }
}

impl From<IoError> for MeltDown {
    #[track_caller]
    fn from(err: IoError) -> Self {
        use std::io::ErrorKind;

        let (melt_type, message) = match err.kind() {
            ErrorKind::NotFound => (MeltType::FileNotFound, "File not found"),
            ErrorKind::PermissionDenied => (MeltType::FilePermissionDenied, "File permission denied"),
            other_kind => (MeltType::FileOperationFailed, "File operation failed"),
        };

        MeltDown::new(melt_type, message).with_source(err)
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl IntoResponse for MeltDown {
    fn into_response(self) -> Response {
        self.log();
        let status = self.status_code();
        let retry_after_secs: u32 = match self.retry_after {
            Some(d) => {
                let secs = d.as_secs();
                if secs > u32::MAX as u64 {
                    u32::MAX
                } else {
                    secs as u32
                }
            }
            None => 0,
        };
        let mut context_map: BTreeMap<String, String> = BTreeMap::new();
        match &self.context {
            Some(m) => {
                for (k, v) in m {
                    context_map.insert(k.clone(), v.clone());
                }
            }
            None => {}
        }
        let body = WireError {
            code: status.as_u16(),
            kind: self.wire_kind(),
            message: self.user_message(),
            fields: self.wire_fields(),
            retry_after_secs,
            context: context_map,
        };

        let mut response = (status, Json(body)).into_response();

        match self.retry_after {
            Some(retry) => match retry.as_secs().to_string().parse() {
                Ok(value) => {
                    response.headers_mut().insert("Retry-After", value);
                }
                Err(e) => {
                    cata_log!(Warning, format!("Retry-After header parse failed: {}", e));
                }
            },
            None => {}
        }

        response
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl MeltDown {
    pub fn log(&self) {
        match self.status_code().as_u16() {
            400..=499 => cata_log!(Warning, self.log_message()),
            code => cata_log!(Error, format!("status={} {}", code, self.log_message())),
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl MeltDown {
    pub fn log(&self) {
        let msg: String = self.log_message();
        web_sys::console::warn_1(&msg.into());
    }
}

impl MeltDown {
    #[track_caller]
    pub fn db_connection(details: impl Into<String>) -> Self {
        Self::new(MeltType::DatabaseConnection, details)
    }

    #[track_caller]
    pub fn record_not_found(entity: impl Into<String>) -> Self {
        Self::new(MeltType::RecordNotFound, entity)
    }

    #[track_caller]
    pub fn unique_violation(field: impl Into<String>) -> Self {
        Self::new(MeltType::UniqueViolation, field)
    }

    #[track_caller]
    pub fn auth_rejected() -> Self {
        Self::new(MeltType::AuthRejected, "Invalid username or password")
    }

    #[track_caller]
    pub fn session_expired() -> Self {
        Self::new(MeltType::SessionExpired, "Session has expired")
    }

    #[track_caller]
    pub fn session_invalid(details: impl Into<String>) -> Self {
        Self::new(MeltType::SessionInvalid, details)
    }

    #[track_caller]
    pub fn session_missing() -> Self {
        Self::new(MeltType::SessionMissing, "Authentication session is missing")
    }

    #[track_caller]
    pub fn insufficient_permissions() -> Self {
        Self::new(MeltType::InsufficientPermissions, "Insufficient permissions for this action")
    }

    #[track_caller]
    pub fn validation_failed(fields: BTreeMap<String, Vec<String>>) -> Self {
        Self::new(MeltType::ValidationFailed { fields }, "")
    }

    #[track_caller]
    pub fn validation_failed_field(field: impl Into<String>, message: impl Into<String>) -> Self {
        let mut fields: BTreeMap<String, Vec<String>> = BTreeMap::new();
        fields.insert(field.into(), vec![message.into()]);
        Self::new(MeltType::ValidationFailed { fields }, "")
    }

    #[track_caller]
    pub fn bad_request(details: impl Into<String>) -> Self {
        Self::new(MeltType::BadRequest, details)
    }

    #[track_caller]
    pub fn too_many_requests(retry_after: Duration) -> Self {
        Self::new(MeltType::TooManyRequests, "Too many requests").retry_after(retry_after)
    }

    #[track_caller]
    pub fn conflict(details: impl Into<String>) -> Self {
        Self::new(MeltType::Conflict, details)
    }

    #[track_caller]
    pub fn unprocessable_entity(details: impl Into<String>) -> Self {
        Self::new(MeltType::UnprocessableEntity, details)
    }

    #[track_caller]
    pub fn not_found(resource: impl Into<String>, id: impl Into<String>) -> Self {
        let resource = resource.into();
        let id = id.into();
        Self::new(MeltType::RecordNotFound, format!("{} not found: {}", resource, id))
            .with_context("resource", resource)
            .with_context("id", id)
    }
}
