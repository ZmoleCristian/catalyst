use regex::Regex;

use crate::meltdown::MeltDown;

#[derive(Debug, Clone, Copy)]
pub struct CheckFailure(pub &'static str);

impl From<&'static str> for CheckFailure {
    fn from(s: &'static str) -> Self {
        CheckFailure(s)
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Rule {
    Required,
    MinLen(usize),
    MaxLen(usize),
    MinValue(f64),
    MaxValue(f64),
    Pattern(&'static str),
    OneOf(&'static [&'static str]),
    Email,
    Url,
    Custom(fn(&str) -> Result<(), CheckFailure>),
}

const EMAIL_PATTERN: &str = r"^[a-zA-Z0-9.!#$%&'*+/=?^_`{|}~-]+@[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?(?:\.[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?)*$";
const URL_PATTERN: &str = r"^https?://[^\s/$.?#][^\s]*$";

fn compile_or_fail(field: &str, pattern: &str) -> Result<Regex, MeltDown> {
    Regex::new(pattern).map_err(|err| MeltDown::validation_failed_field(field, format!("invalid pattern: {}", err)))
}

impl Rule {
    pub fn check(&self, field: &str, value: &str) -> Result<(), MeltDown> {
        match self {
            Rule::Required => {
                if value.trim().is_empty() {
                    return Err(MeltDown::validation_failed_field(field, "is required"));
                }
            }
            Rule::MinLen(n) => {
                if value.chars().count() < *n {
                    return Err(MeltDown::validation_failed_field(field, format!("must be at least {} characters", n)));
                }
            }
            Rule::MaxLen(n) => {
                if value.chars().count() > *n {
                    return Err(MeltDown::validation_failed_field(field, format!("must be at most {} characters", n)));
                }
            }
            Rule::MinValue(n) => {
                let parsed = value
                    .parse::<f64>()
                    .map_err(|err| MeltDown::validation_failed_field(field, format!("must be a number ({})", err)))?;
                if parsed < *n {
                    return Err(MeltDown::validation_failed_field(field, format!("must be at least {}", n)));
                }
            }
            Rule::MaxValue(n) => {
                let parsed = value
                    .parse::<f64>()
                    .map_err(|err| MeltDown::validation_failed_field(field, format!("must be a number ({})", err)))?;
                if parsed > *n {
                    return Err(MeltDown::validation_failed_field(field, format!("must be at most {}", n)));
                }
            }
            Rule::Pattern(p) => {
                let re = compile_or_fail(field, p)?;
                if !re.is_match(value) {
                    return Err(MeltDown::validation_failed_field(field, "does not match required pattern"));
                }
            }
            Rule::OneOf(values) => {
                let mut matched = false;
                for candidate in *values {
                    if *candidate == value {
                        matched = true;
                        break;
                    }
                }
                if !matched {
                    return Err(MeltDown::validation_failed_field(field, format!("must be one of: {}", values.join(", "))));
                }
            }
            Rule::Email => {
                let re = compile_or_fail(field, EMAIL_PATTERN)?;
                if !re.is_match(value) {
                    return Err(MeltDown::validation_failed_field(field, "must be a valid email address"));
                }
            }
            Rule::Url => {
                let re = compile_or_fail(field, URL_PATTERN)?;
                if !re.is_match(value) {
                    return Err(MeltDown::validation_failed_field(field, "must be a valid URL"));
                }
            }
            Rule::Custom(f) => f(value).map_err(|err| MeltDown::validation_failed_field(field, err.0))?,
        }
        Ok(())
    }
}
