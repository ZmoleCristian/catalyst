use std::collections::HashMap;

use leptos::prelude::*;

use crate::meltdown::{MeltDown, MeltType};

pub fn dispatch_form_error(err: MeltDown, field_errors: RwSignal<HashMap<String, String>>, last_error: RwSignal<Option<MeltDown>>) {
    let snapshot = match &err.melt_type {
        MeltType::ValidationFailed { fields } if !fields.is_empty() => fields.clone(),
        MeltType::ValidationFailed { .. } => {
            last_error.set(Some(err));
            return;
        }
        MeltType::DatabaseConnection
        | MeltType::DatabaseError
        | MeltType::RecordNotFound
        | MeltType::UniqueViolation
        | MeltType::ForeignKeyViolation
        | MeltType::CheckViolation
        | MeltType::NotNullViolation
        | MeltType::AuthRejected
        | MeltType::SessionExpired
        | MeltType::SessionInvalid
        | MeltType::SessionMissing
        | MeltType::InsufficientPermissions
        | MeltType::BadRequest
        | MeltType::Unauthorized
        | MeltType::Forbidden
        | MeltType::NotFound
        | MeltType::Conflict
        | MeltType::UnprocessableEntity
        | MeltType::MethodNotAllowed
        | MeltType::TooManyRequests
        | MeltType::FileNotFound
        | MeltType::FilePermissionDenied
        | MeltType::FileOperationFailed
        | MeltType::SerializationFailed
        | MeltType::DeserializationFailed
        | MeltType::ConfigurationError
        | MeltType::EnvironmentError
        | MeltType::ExternalServiceError
        | MeltType::Custom(_) => {
            last_error.set(Some(err));
            return;
        }
    };
    field_errors.update(|m| {
        for (k, msgs) in snapshot {
            let joined = msgs.join(", ");
            m.insert(k, joined);
        }
    });
}
