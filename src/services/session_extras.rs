use serde_json::json;

use crate::services::vendored::session_hooks::install_session_extras_builder;

pub fn install() {
    install_session_extras_builder(|user| {
        json!({
            "email": user.email,
            "first_name": user.first_name,
            "last_name": user.last_name,
        })
    });
}
