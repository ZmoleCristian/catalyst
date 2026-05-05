use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::str::FromStr;
use std::sync::{Mutex, OnceLock};

use regex::Regex;
use uuid::Uuid;

use crate::cata_log;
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
    ExactLen(usize),
    MinValue(f64),
    MaxValue(f64),
    Positive,
    NonNegative,
    Negative,
    MultipleOf(f64),
    Pattern(&'static str),
    OneOf(&'static [&'static str]),
    Email,
    Url,
    Uuid,
    Slug,
    Alpha,
    AlphaNumeric,
    Numeric,
    Integer,
    Decimal,
    Ipv4,
    Ipv6,
    IpAddr,
    Hostname,
    HexColor,
    PhoneE164,
    Trimmed,
    NoWhitespace,
    Lowercase,
    Uppercase,
    Ascii,
    Custom(fn(&str) -> Result<(), CheckFailure>),
}

const EMAIL_PATTERN: &str = r"^[a-zA-Z0-9.!#$%&'*+/=?^_`{|}~-]+@[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?(?:\.[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?)*$";
const URL_PATTERN: &str = r"^https?://[^\s/$.?#][^\s]*$";
const SLUG_PATTERN: &str = r"^[a-z0-9]+(?:-[a-z0-9]+)*$";
const HOSTNAME_PATTERN: &str = r"^[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?(?:\.[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?)*$";
const HEX_COLOR_PATTERN: &str = r"^#?(?:[0-9a-fA-F]{3}|[0-9a-fA-F]{4}|[0-9a-fA-F]{6}|[0-9a-fA-F]{8})$";
const PHONE_E164_PATTERN: &str = r"^\+[1-9]\d{6,14}$";
const NEVER_MATCH_PATTERN: &str = r"a^";

fn compile_builtin(pattern: &'static str) -> Regex {
    match Regex::new(pattern) {
        Ok(re) => re,
        Err(err) => {
            cata_log!(Error, format!("validators: builtin regex failed to compile (pattern={}, err={})", pattern, err));
            match Regex::new(NEVER_MATCH_PATTERN) {
                Ok(fallback) => fallback,
                Err(fallback_err) => {
                    cata_log!(Error, format!("validators: trivial never-match regex failed to compile: {}", fallback_err));
                    panic!("regex crate is unusable: cannot compile {}", NEVER_MATCH_PATTERN);
                }
            }
        }
    }
}

fn email_re() -> &'static Regex {
    static SLOT: OnceLock<Regex> = OnceLock::new();
    SLOT.get_or_init(|| compile_builtin(EMAIL_PATTERN))
}

fn url_re() -> &'static Regex {
    static SLOT: OnceLock<Regex> = OnceLock::new();
    SLOT.get_or_init(|| compile_builtin(URL_PATTERN))
}

fn slug_re() -> &'static Regex {
    static SLOT: OnceLock<Regex> = OnceLock::new();
    SLOT.get_or_init(|| compile_builtin(SLUG_PATTERN))
}

fn hostname_re() -> &'static Regex {
    static SLOT: OnceLock<Regex> = OnceLock::new();
    SLOT.get_or_init(|| compile_builtin(HOSTNAME_PATTERN))
}

fn hex_color_re() -> &'static Regex {
    static SLOT: OnceLock<Regex> = OnceLock::new();
    SLOT.get_or_init(|| compile_builtin(HEX_COLOR_PATTERN))
}

fn phone_re() -> &'static Regex {
    static SLOT: OnceLock<Regex> = OnceLock::new();
    SLOT.get_or_init(|| compile_builtin(PHONE_E164_PATTERN))
}

fn user_pattern_cache() -> &'static Mutex<HashMap<&'static str, &'static Regex>> {
    static CACHE: OnceLock<Mutex<HashMap<&'static str, &'static Regex>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn user_pattern_re(field: &str, pattern: &'static str) -> Result<&'static Regex, MeltDown> {
    let cache = user_pattern_cache();
    let cached = match cache.lock() {
        Ok(map) => map.get(pattern).copied(),
        Err(err) => {
            cata_log!(Warning, format!("validators: user-pattern cache mutex poisoned: {}", err));
            None
        }
    };
    match cached {
        Some(re) => Ok(re),
        None => {
            let compiled: &'static Regex = match Regex::new(pattern) {
                Ok(re) => Box::leak(Box::new(re)),
                Err(err) => return Err(MeltDown::validation_failed_field(field, format!("invalid pattern: {}", err))),
            };
            match cache.lock() {
                Ok(mut map) => {
                    map.insert(pattern, compiled);
                }
                Err(err) => {
                    cata_log!(Warning, format!("validators: user-pattern cache mutex poisoned on insert: {}", err));
                }
            }
            Ok(compiled)
        }
    }
}

fn parse_number(field: &str, value: &str) -> Result<f64, MeltDown> {
    match value.parse::<f64>() {
        Ok(parsed) => Ok(parsed),
        Err(err) => Err(MeltDown::validation_failed_field(field, format!("must be a number ({})", err))),
    }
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
            Rule::ExactLen(n) => {
                if value.chars().count() != *n {
                    return Err(MeltDown::validation_failed_field(field, format!("must be exactly {} characters", n)));
                }
            }
            Rule::MinValue(n) => {
                let parsed = parse_number(field, value)?;
                if parsed < *n {
                    return Err(MeltDown::validation_failed_field(field, format!("must be at least {}", n)));
                }
            }
            Rule::MaxValue(n) => {
                let parsed = parse_number(field, value)?;
                if parsed > *n {
                    return Err(MeltDown::validation_failed_field(field, format!("must be at most {}", n)));
                }
            }
            Rule::Positive => {
                let parsed = parse_number(field, value)?;
                if parsed <= 0.0 {
                    return Err(MeltDown::validation_failed_field(field, "must be greater than 0"));
                }
            }
            Rule::NonNegative => {
                let parsed = parse_number(field, value)?;
                if parsed < 0.0 {
                    return Err(MeltDown::validation_failed_field(field, "must be 0 or greater"));
                }
            }
            Rule::Negative => {
                let parsed = parse_number(field, value)?;
                if parsed >= 0.0 {
                    return Err(MeltDown::validation_failed_field(field, "must be less than 0"));
                }
            }
            Rule::MultipleOf(n) => {
                let parsed = parse_number(field, value)?;
                if *n == 0.0 {
                    return Err(MeltDown::validation_failed_field(field, "multiple-of divisor cannot be 0"));
                }
                let quotient = parsed / *n;
                let rounded = quotient.round();
                if (quotient - rounded).abs() > f64::EPSILON {
                    return Err(MeltDown::validation_failed_field(field, format!("must be a multiple of {}", n)));
                }
            }
            Rule::Pattern(p) => {
                let re = user_pattern_re(field, p)?;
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
                if !email_re().is_match(value) {
                    return Err(MeltDown::validation_failed_field(field, "must be a valid email address"));
                }
            }
            Rule::Url => {
                if !url_re().is_match(value) {
                    return Err(MeltDown::validation_failed_field(field, "must be a valid URL"));
                }
            }
            Rule::Uuid => {
                Uuid::parse_str(value).map_err(|err| MeltDown::validation_failed_field(field, format!("must be a valid UUID ({})", err)))?;
            }
            Rule::Slug => {
                if !slug_re().is_match(value) {
                    return Err(MeltDown::validation_failed_field(field, "must be a slug (lowercase letters, digits, single hyphens)"));
                }
            }
            Rule::Alpha => {
                if value.is_empty() || !value.chars().all(|c| c.is_alphabetic()) {
                    return Err(MeltDown::validation_failed_field(field, "must contain only letters"));
                }
            }
            Rule::AlphaNumeric => {
                if value.is_empty() || !value.chars().all(|c| c.is_alphanumeric()) {
                    return Err(MeltDown::validation_failed_field(field, "must contain only letters and digits"));
                }
            }
            Rule::Numeric => {
                if value.is_empty() || !value.chars().all(|c| c.is_ascii_digit()) {
                    return Err(MeltDown::validation_failed_field(field, "must contain only digits"));
                }
            }
            Rule::Integer => {
                i64::from_str(value).map_err(|err| MeltDown::validation_failed_field(field, format!("must be a whole number ({})", err)))?;
            }
            Rule::Decimal => {
                f64::from_str(value).map_err(|err| MeltDown::validation_failed_field(field, format!("must be a decimal number ({})", err)))?;
            }
            Rule::Ipv4 => {
                Ipv4Addr::from_str(value).map_err(|err| MeltDown::validation_failed_field(field, format!("must be a valid IPv4 address ({})", err)))?;
            }
            Rule::Ipv6 => {
                Ipv6Addr::from_str(value).map_err(|err| MeltDown::validation_failed_field(field, format!("must be a valid IPv6 address ({})", err)))?;
            }
            Rule::IpAddr => {
                IpAddr::from_str(value).map_err(|err| MeltDown::validation_failed_field(field, format!("must be a valid IP address ({})", err)))?;
            }
            Rule::Hostname => {
                if value.len() > 253 || !hostname_re().is_match(value) {
                    return Err(MeltDown::validation_failed_field(field, "must be a valid hostname"));
                }
            }
            Rule::HexColor => {
                if !hex_color_re().is_match(value) {
                    return Err(MeltDown::validation_failed_field(field, "must be a hex color (3, 4, 6, or 8 hex digits, optional leading hash)"));
                }
            }
            Rule::PhoneE164 => {
                if !phone_re().is_match(value) {
                    return Err(MeltDown::validation_failed_field(field, "must be an E.164 phone number (e.g. +14155552671)"));
                }
            }
            Rule::Trimmed => {
                if value != value.trim() {
                    return Err(MeltDown::validation_failed_field(field, "must not have leading or trailing whitespace"));
                }
            }
            Rule::NoWhitespace => {
                if value.chars().any(char::is_whitespace) {
                    return Err(MeltDown::validation_failed_field(field, "must not contain whitespace"));
                }
            }
            Rule::Lowercase => {
                if value != value.to_lowercase() {
                    return Err(MeltDown::validation_failed_field(field, "must be lowercase"));
                }
            }
            Rule::Uppercase => {
                if value != value.to_uppercase() {
                    return Err(MeltDown::validation_failed_field(field, "must be uppercase"));
                }
            }
            Rule::Ascii => {
                if !value.is_ascii() {
                    return Err(MeltDown::validation_failed_field(field, "must contain only ASCII characters"));
                }
            }
            Rule::Custom(f) => match f(value) {
                Ok(()) => {}
                Err(failure) => return Err(MeltDown::validation_failed_field(field, failure.0)),
            },
        }
        Ok(())
    }
}
