use crate::{
    structs::vendored::validators::{CheckFailure, Rule},
    validate,
};

#[derive(Debug, Clone, Default)]
pub struct ContactFormDemo {
    pub email: String,
    pub username: String,
    pub age: String,
}

fn no_admin_in_username(value: &str) -> Result<(), CheckFailure> {
    if value.to_lowercase().contains("admin") {
        Err(CheckFailure("cannot contain the word 'admin'"))
    } else {
        Ok(())
    }
}

validate! {
    ContactFormDemo {
        email:    [Rule::Required, Rule::Email, Rule::MaxLen(254)],
        username: [Rule::Required, Rule::MinLen(3), Rule::MaxLen(20), Rule::Pattern("^[a-z0-9_]+$"), Rule::Custom(no_admin_in_username)],
        age:      [Rule::Required, Rule::MinValue(13.0), Rule::MaxValue(120.0)],
    }
}
