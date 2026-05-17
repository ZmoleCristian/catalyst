use std::collections::HashMap;

use leptos::prelude::*;

use crate::meltdown::{MeltDown, MeltType};

pub fn dispatch_form_error(err: MeltDown, field_errors: RwSignal<HashMap<String, String>>, last_error: RwSignal<Option<MeltDown>>) {
    let is_validation = matches!(err.melt_type, MeltType::ValidationFailed);
    let field = match err.context.as_ref() {
        Some(ctx) => ctx.get("field").cloned(),
        None => None,
    };
    match (is_validation, field) {
        (true, Some(name)) => {
            let msg = err.user_message();
            field_errors.update(|m| {
                m.insert(name, msg);
            });
        }
        (_, _) => last_error.set(Some(err)),
    }
}
