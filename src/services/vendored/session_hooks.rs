use std::sync::OnceLock;

use serde_json::Value;

use crate::{
    cata_log,
    structs::{vendored::auth::SessionContext, User},
};

type Validator = Box<dyn Fn(&SessionContext) -> bool + Send + Sync + 'static>;
type ExtrasBuilder = Box<dyn Fn(&User) -> Value + Send + Sync + 'static>;

static VALIDATOR: OnceLock<Validator> = OnceLock::new();
static EXTRAS_BUILDER: OnceLock<ExtrasBuilder> = OnceLock::new();

pub fn install_session_validator<F>(f: F)
where
    F: Fn(&SessionContext) -> bool + Send + Sync + 'static,
{
    match VALIDATOR.set(Box::new(f)) {
        Ok(()) => {}
        Err(returned) => {
            drop(returned);
            cata_log!(Warning, "session_validator already installed; second install ignored");
        }
    }
}

pub fn install_session_extras_builder<F>(f: F)
where
    F: Fn(&User) -> Value + Send + Sync + 'static,
{
    match EXTRAS_BUILDER.set(Box::new(f)) {
        Ok(()) => {}
        Err(returned) => {
            drop(returned);
            cata_log!(Warning, "session_extras_builder already installed; second install ignored");
        }
    }
}

pub fn validate_session(session: &SessionContext) -> bool {
    match VALIDATOR.get() {
        Some(f) => f(session),
        None => true,
    }
}

pub fn build_session_extras(user: &User) -> Value {
    match EXTRAS_BUILDER.get() {
        Some(f) => f(user),
        None => Value::Null,
    }
}
