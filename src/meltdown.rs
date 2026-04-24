use std::{collections::HashMap, io::Error as IoError, time::Duration};

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use diesel::result::{DatabaseErrorKind, Error as DieselError};
use serde_json::json;
use thiserror::Error;

/// Broad bucket a `MeltDown` falls into, used by middleware and retry layers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeltCategory {
    /// Caller's fault (4xx). Not retryable without a changed input.
    Client,
    /// Server's fault, non-retryable (5xx).
    Server,
    /// Transient / worth retrying (DB connection, external svc, 429).
    Transient,
}

#[derive(Debug, Clone, PartialEq)]
pub enum MeltType {
    // Database
    DatabaseConnection,
    DatabaseError,
    RecordNotFound,
    UniqueViolation,
    ForeignKeyViolation,
    CheckViolation,
    NotNullViolation,

    // Auth (opaque bearer tokens, NOT JWT)
    AuthRejected,
    SessionExpired,
    SessionInvalid,
    SessionMissing,
    InsufficientPermissions,

    // Validation / request shape
    ValidationFailed,
    BadRequest,

    // Transport
    Unauthorized,
    Forbidden,
    NotFound,
    MethodNotAllowed,
    TooManyRequests,

    // Storage / files
    FileNotFound,
    FilePermissionDenied,
    FileOperationFailed,

    // Serde / config
    SerializationFailed,
    DeserializationFailed,
    ConfigurationError,
    EnvironmentError,

    // External
    ExternalServiceError,

    // Catastrophic fallback — every occurrence is a TODO for a proper variant.
    Unexpected(String),
}

#[derive(Debug, Error)]
#[error("{details}")]
pub struct MeltDown {
    pub melt_type: MeltType,
    pub details: String,
    pub user_message: Option<String>,
    pub context: Option<HashMap<String, String>>,
    pub retry_after: Option<Duration>,
    pub transient: bool,
    #[source]
    pub source: Option<Box<dyn std::error::Error + Send + Sync>>,
}

impl MeltDown {
    pub fn new(melt_type: MeltType, details: impl Into<String>) -> Self {
        let transient = default_transient(&melt_type);
        Self {
            melt_type,
            details: details.into(),
            user_message: None,
            context: None,
            retry_after: None,
            transient,
            source: None,
        }
    }

    pub fn with_source(mut self, source: impl std::error::Error + Send + Sync + 'static) -> Self {
        self.source = Some(Box::new(source));
        self
    }

    pub fn with_user_message(mut self, message: impl Into<String>) -> Self {
        self.user_message = Some(message.into());
        self
    }

    pub fn with_context(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        if self.context.is_none() {
            self.context = Some(HashMap::new());
        }

        if let Some(context) = &mut self.context {
            context.insert(key.into(), value.into());
        }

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
        if let Some(msg) = &self.user_message {
            return msg.clone();
        }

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

            MeltType::ValidationFailed => {
                if self.details.is_empty() {
                    "Validation failed".to_string()
                } else {
                    format!("Validation failed: {}", self.details)
                }
            }
            MeltType::BadRequest => format!("Bad request: {}", self.details),

            MeltType::Unauthorized => format!("Unauthorized: {}", self.details),
            MeltType::Forbidden => format!("Forbidden: {}", self.details),
            MeltType::NotFound => format!("{} not found.", self.details),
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

            MeltType::Unexpected(_) => "An unexpected error occurred.".to_string(),
        }
    }

    pub fn log_message(&self) -> String {
        let mut message = format!("[{}] {}", self.melt_type_str(), self.details);

        if let Some(context) = &self.context {
            for (key, value) in context {
                message.push_str(&format!(" | {}={}", key, value));
            }
        }

        if let Some(source) = &self.source {
            message.push_str(&format!(" | source: {}", source));
        }

        message
    }

    pub fn melt_type_str(&self) -> &'static str {
        match self.melt_type {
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
            MeltType::ValidationFailed => "ValidationFailed",
            MeltType::BadRequest => "BadRequest",
            MeltType::Unauthorized => "Unauthorized",
            MeltType::Forbidden => "Forbidden",
            MeltType::NotFound => "NotFound",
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
            MeltType::Unexpected(_) => "Unexpected",
        }
    }

    pub fn status_code(&self) -> StatusCode {
        match self.melt_type {
            // 401
            MeltType::AuthRejected
            | MeltType::SessionExpired
            | MeltType::SessionInvalid
            | MeltType::SessionMissing
            | MeltType::Unauthorized => StatusCode::UNAUTHORIZED,

            // 403
            MeltType::InsufficientPermissions
            | MeltType::Forbidden
            | MeltType::FilePermissionDenied => StatusCode::FORBIDDEN,

            // 422
            MeltType::ValidationFailed => StatusCode::UNPROCESSABLE_ENTITY,

            // 400
            MeltType::BadRequest
            | MeltType::CheckViolation
            | MeltType::NotNullViolation => StatusCode::BAD_REQUEST,

            // 404
            MeltType::NotFound
            | MeltType::RecordNotFound
            | MeltType::FileNotFound => StatusCode::NOT_FOUND,

            // 405
            MeltType::MethodNotAllowed => StatusCode::METHOD_NOT_ALLOWED,

            // 409
            MeltType::UniqueViolation
            | MeltType::ForeignKeyViolation => StatusCode::CONFLICT,

            // 429
            MeltType::TooManyRequests => StatusCode::TOO_MANY_REQUESTS,

            // 503
            MeltType::ExternalServiceError => StatusCode::SERVICE_UNAVAILABLE,

            // 500 — everything else
            MeltType::DatabaseConnection
            | MeltType::DatabaseError
            | MeltType::FileOperationFailed
            | MeltType::SerializationFailed
            | MeltType::DeserializationFailed
            | MeltType::ConfigurationError
            | MeltType::EnvironmentError
            | MeltType::Unexpected(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

/// Default transient classification keyed off the variant alone.
fn default_transient(melt_type: &MeltType) -> bool {
    matches!(
        melt_type,
        MeltType::DatabaseConnection
            | MeltType::ExternalServiceError
            | MeltType::TooManyRequests
    )
}

impl MeltDown {
    /// True if this error is a transient failure worth retrying. Derived from
    /// `melt_type` at construction; overridable via [`MeltDown::mark_transient`].
    ///
    /// Used by the `Crank` retry combinator: `Crank::new(policy).classify(MeltDown::is_transient)`.
    pub fn is_transient(&self) -> bool {
        self.transient
    }

    /// Broad category of the error. `Transient` takes priority over HTTP-bucket:
    /// a 503 from an external service returns `Transient`, not `Server`.
    pub fn category(&self) -> MeltCategory {
        if self.transient {
            return MeltCategory::Transient;
        }

        let code = self.status_code().as_u16();
        if (400..500).contains(&code) {
            MeltCategory::Client
        } else {
            MeltCategory::Server
        }
    }

    /// Ergonomic variant test. Handles `Unexpected(..)` by matching the discriminant only.
    pub fn is(&self, t: MeltType) -> bool {
        match (&self.melt_type, &t) {
            (MeltType::Unexpected(_), MeltType::Unexpected(_)) => true,
            _ => self.melt_type == t,
        }
    }
}

impl From<bcrypt::BcryptError> for MeltDown {
    fn from(err: bcrypt::BcryptError) -> Self {
        MeltDown::new(MeltType::ConfigurationError, "Password hashing error")
            .with_source(err)
    }
}

impl From<std::env::VarError> for MeltDown {
    fn from(err: std::env::VarError) -> Self {
        MeltDown::new(MeltType::EnvironmentError, "Environment variable error")
            .with_source(err)
    }
}

impl From<DieselError> for MeltDown {
    fn from(err: DieselError) -> Self {
        match err {
            DieselError::DatabaseError(kind, ref info) => match kind {
                DatabaseErrorKind::UniqueViolation => {
                    let field = if let Some(constraint) = info.constraint_name() {
                        if constraint.contains("username") || constraint.contains("users_username_key") {
                            "Username"
                        } else if constraint.contains("email") || constraint.contains("users_email_key") {
                            "Email"
                        } else if constraint.contains("api_key") || constraint.contains("api_keys_key_key") {
                            "API Key"
                        } else {
                            "This value"
                        }
                    } else {
                        "This value"
                    };

                    let mut error = MeltDown::new(MeltType::UniqueViolation, field)
                        .with_context("error_type", "database_unique_violation");
                    if let Some(constraint) = info.constraint_name() {
                        error = error.with_context("constraint", constraint);
                    }
                    error
                }
                DatabaseErrorKind::ForeignKeyViolation => {
                    let mut error = MeltDown::new(MeltType::ForeignKeyViolation, "Related record not found")
                        .with_context("error_type", "database_foreign_key_violation");
                    if let Some(constraint) = info.constraint_name() {
                        error = error.with_context("constraint", constraint);
                    }
                    error
                }
                DatabaseErrorKind::CheckViolation => {
                    let mut error = MeltDown::new(MeltType::CheckViolation, "Check constraint failed");
                    if let Some(constraint) = info.constraint_name() {
                        error = error.with_context("constraint", constraint);
                    }
                    error
                }
                DatabaseErrorKind::NotNullViolation => {
                    let column = info.column_name().unwrap_or("Unknown field").to_string();
                    let mut error = MeltDown::new(MeltType::NotNullViolation, column);
                    if let Some(table) = info.table_name() {
                        error = error.with_context("table", table);
                    }
                    error
                }
                _ => MeltDown::new(MeltType::DatabaseError, format!("Database error: {:?}", err)),
            },
            DieselError::NotFound => MeltDown::new(MeltType::RecordNotFound, "Record"),
            DieselError::RollbackTransaction => MeltDown::new(MeltType::DatabaseError, "Transaction rolled back"),
            DieselError::AlreadyInTransaction => MeltDown::new(MeltType::DatabaseError, "Already in transaction"),
            DieselError::QueryBuilderError(e) => MeltDown::new(MeltType::DatabaseError, format!("Query builder error: {}", e)),
            DieselError::DeserializationError(e) => MeltDown::new(MeltType::DeserializationFailed, format!("Failed to deserialize result: {}", e)),
            DieselError::SerializationError(e) => MeltDown::new(MeltType::SerializationFailed, format!("Failed to serialize data: {}", e)),
            _ => MeltDown::new(MeltType::DatabaseError, format!("Database error: {:?}", err)),
        }
    }
}

impl From<IoError> for MeltDown {
    fn from(err: IoError) -> Self {
        use std::io::ErrorKind;

        let (melt_type, message) = match err.kind() {
            ErrorKind::NotFound => (MeltType::FileNotFound, "File not found"),
            ErrorKind::PermissionDenied => (MeltType::FilePermissionDenied, "File permission denied"),
            _ => (MeltType::FileOperationFailed, "File operation failed"),
        };

        MeltDown::new(melt_type, message).with_source(err)
    }
}

impl IntoResponse for MeltDown {
    fn into_response(self) -> Response {
        // NOTE: do NOT log here. Logging is a middleware concern
        // (tower middleware in `transport/http/` — see SPEC_MELTDOWN.md).
        // This keeps the emission point single; otherwise a manually-logged
        // error converted via `?` would double-log.
        let status = self.status_code();
        let body = json!({
            "error": {
                "code": status.as_u16(),
                "type": self.melt_type_str(),
                "message": self.user_message(),
                "context": self.context,
            }
        });

        let mut response = (status, Json(body)).into_response();

        if let Some(retry) = self.retry_after {
            if let Ok(value) = retry.as_secs().to_string().parse() {
                response.headers_mut().insert("Retry-After", value);
            }
        }

        response
    }
}

impl MeltDown {
    pub fn log(&self) {
        use crate::cata_log;

        match self.status_code().as_u16() {
            400..=499 => cata_log!(Warning, self.log_message()),
            _ => cata_log!(Error, self.log_message()),
        }
    }
}

/// Named constructors — use these instead of `MeltDown::new(MeltType::X, ...)` for common cases.
impl MeltDown {
    pub fn db_connection(details: impl Into<String>) -> Self {
        Self::new(MeltType::DatabaseConnection, details)
    }

    pub fn record_not_found(entity: impl Into<String>) -> Self {
        Self::new(MeltType::RecordNotFound, entity)
    }

    pub fn unique_violation(field: impl Into<String>) -> Self {
        Self::new(MeltType::UniqueViolation, field)
    }

    pub fn auth_rejected() -> Self {
        Self::new(MeltType::AuthRejected, "Invalid username or password")
    }

    pub fn session_expired() -> Self {
        Self::new(MeltType::SessionExpired, "Session has expired")
    }

    pub fn session_invalid(details: impl Into<String>) -> Self {
        Self::new(MeltType::SessionInvalid, details)
    }

    pub fn session_missing() -> Self {
        Self::new(MeltType::SessionMissing, "Authentication session is missing")
    }

    pub fn insufficient_permissions() -> Self {
        Self::new(MeltType::InsufficientPermissions, "Insufficient permissions for this action")
    }

    pub fn validation_failed(details: impl Into<String>) -> Self {
        Self::new(MeltType::ValidationFailed, details)
    }

    pub fn bad_request(details: impl Into<String>) -> Self {
        Self::new(MeltType::BadRequest, details)
    }

    pub fn too_many_requests(retry_after: Duration) -> Self {
        Self::new(MeltType::TooManyRequests, "Too many requests").retry_after(retry_after)
    }
}
