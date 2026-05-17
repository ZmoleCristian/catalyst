use std::collections::BTreeMap;

use serde::Deserialize;

use crate::meltdown::MeltType;

#[derive(Debug, Clone, Deserialize)]
pub struct ErrorEnvelope {
    pub error: ErrorBody,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ErrorBody {
    #[serde(rename = "type")]
    pub melt_type: String,
    pub message: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MeltDownEnvelope {
    #[serde(default)]
    pub melt_type: String,
    #[serde(default)]
    pub details: String,
    #[serde(default)]
    pub message: String,
}

impl MeltDownEnvelope {
    pub fn melt_type_to_meltdown(&self) -> MeltType {
        match self.melt_type.as_str() {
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
            _other => MeltType::ExternalServiceError,
        }
    }
}
