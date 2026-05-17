use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::meltdown::{MeltDown, MeltKind, MeltType};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WireError {
    pub code: u16,
    pub kind: String,
    pub message: String,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub fields: BTreeMap<String, Vec<String>>,
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub retry_after_secs: u32,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub context: BTreeMap<String, String>,
}

fn is_zero_u32(n: &u32) -> bool {
    *n == 0
}

pub fn parse_kind(kind: &str) -> MeltType {
    let custom = kind.strip_prefix("Custom:");
    match custom {
        Some(inner) => {
            let owned = inner.to_string();
            let leaked: &'static str = Box::leak(owned.into_boxed_str());
            MeltType::Custom(MeltKind::declare(leaked))
        }
        None => match kind {
            "DatabaseConnection" => MeltType::DatabaseConnection,
            "DatabaseError" => MeltType::DatabaseError,
            "RecordNotFound" => MeltType::RecordNotFound,
            "UniqueViolation" => MeltType::UniqueViolation,
            "ForeignKeyViolation" => MeltType::ForeignKeyViolation,
            "CheckViolation" => MeltType::CheckViolation,
            "NotNullViolation" => MeltType::NotNullViolation,
            "AuthRejected" => MeltType::AuthRejected,
            "SessionExpired" => MeltType::SessionExpired,
            "SessionInvalid" => MeltType::SessionInvalid,
            "SessionMissing" => MeltType::SessionMissing,
            "InsufficientPermissions" => MeltType::InsufficientPermissions,
            "ValidationFailed" => MeltType::ValidationFailed { fields: BTreeMap::new() },
            "BadRequest" => MeltType::BadRequest,
            "Unauthorized" => MeltType::Unauthorized,
            "Forbidden" => MeltType::Forbidden,
            "NotFound" => MeltType::NotFound,
            "Conflict" => MeltType::Conflict,
            "UnprocessableEntity" => MeltType::UnprocessableEntity,
            "MethodNotAllowed" => MeltType::MethodNotAllowed,
            "TooManyRequests" => MeltType::TooManyRequests,
            "FileNotFound" => MeltType::FileNotFound,
            "FilePermissionDenied" => MeltType::FilePermissionDenied,
            "FileOperationFailed" => MeltType::FileOperationFailed,
            "SerializationFailed" => MeltType::SerializationFailed,
            "DeserializationFailed" => MeltType::DeserializationFailed,
            "ConfigurationError" => MeltType::ConfigurationError,
            "EnvironmentError" => MeltType::EnvironmentError,
            "ExternalServiceError" => MeltType::ExternalServiceError,
            _unknown => MeltType::ExternalServiceError,
        },
    }
}

impl WireError {
    pub fn into_meltdown(self) -> MeltDown {
        let WireError {
            code,
            kind,
            message,
            fields,
            retry_after_secs,
            context,
        } = self;

        let melt_type = parse_kind(&kind);
        let melt_type = match melt_type {
            MeltType::ValidationFailed { .. } => MeltType::ValidationFailed { fields },
            other => other,
        };

        let mut md = MeltDown::new(melt_type, "");
        if !message.is_empty() {
            md = md.with_inline_message(message);
        }
        if retry_after_secs > 0 {
            md = md.retry_after(std::time::Duration::from_secs(retry_after_secs as u64));
        }
        for (k, v) in context {
            md = md.with_context(k, v);
        }
        drop(code);
        md
    }
}
