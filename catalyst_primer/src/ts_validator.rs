//! TS validator string emission.
//!
//! Pure-data helper consumed by Blast's frontend codegen pass. Given a
//! [`FieldSpec`], [`emit_ts`] produces the body of a TypeScript validator
//! function — one entry per [`Validator`] declared via
//! [`Validation::validates`](crate::Validation::validates).
//!
//! No filesystem, no env, no I/O. Same input → same output.
//!
//! The emitted shape is intentionally framework-agnostic: each validator
//! becomes a `(v) => boolean | string` predicate (Vuelidate / VeeValidate /
//! plain custom rules can all consume this). Adapters for Zod or other
//! schema libraries can be layered on top by Blast if/when needed.

use crate::{FieldSpec, Validator};

/// Emit the TS validator source for one field.
///
/// Returns a string of the form:
///
/// ```ts
/// export const validate_email = [
///   (v: unknown) => (v !== undefined && v !== null && v !== '') || 'required',
///   (v: string) => /^[A-Za-z0-9._%+-]+@.../.test(v) || 'invalid email',
///   (v: string) => v.length <= 255 || 'max length 255',
/// ];
/// ```
///
/// The export name is `validate_{field}`. Authors can compose these into
/// PrimeVue / VeeValidate / plain form handlers.
pub fn emit_ts(field: &FieldSpec) -> String {
    let mut out = String::new();
    out.push_str(&format!("export const validate_{} = [\n", field.name));
    for v in &field.validation.validators {
        out.push_str("  ");
        out.push_str(&emit_one(v));
        out.push_str(",\n");
    }
    out.push_str("];\n");
    out
}

/// Emit the TS source for a single [`Validator`]. Public so Blast can compose
/// validators outside the per-field wrapper if it ever needs to.
pub fn emit_one(v: &Validator) -> String {
    match v {
        Validator::MinLen(n) => format!(
            "(v: string) => (v?.length ?? 0) >= {n} || 'min length {n}'"
        ),
        Validator::MaxLen(n) => format!(
            "(v: string) => (v?.length ?? 0) <= {n} || 'max length {n}'"
        ),
        Validator::MinValue(n) => format!(
            "(v: number) => v >= {n} || 'must be >= {n}'"
        ),
        Validator::MaxValue(n) => format!(
            "(v: number) => v <= {n} || 'must be <= {n}'"
        ),
        Validator::Regex(pat) => {
            // Single-quoted string with backslashes / single-quotes escaped so
            // the emitted TS compiles even when the regex contains tricky
            // characters. We wrap as `new RegExp('...')` to dodge JS regex
            // literal escaping rules entirely.
            let escaped = pat.replace('\\', "\\\\").replace('\'', "\\'");
            format!(
                "(v: string) => new RegExp('{escaped}').test(v) || 'invalid format'"
            )
        }
        Validator::Email => {
            "(v: string) => /^[^\\s@]+@[^\\s@]+\\.[^\\s@]+$/.test(v) || 'invalid email'"
                .to_string()
        }
        Validator::Url => {
            "(v: string) => { try { new URL(v); return true; } catch { return 'invalid url'; } }"
                .to_string()
        }
        Validator::OneOf(values) => {
            let arr = values
                .iter()
                .map(|s| format!("'{}'", s.replace('\\', "\\\\").replace('\'', "\\'")))
                .collect::<Vec<_>>()
                .join(", ");
            format!(
                "(v: string) => [{arr}].includes(v) || 'must be one of: {}'",
                values.join(", ").replace('\'', "\\'")
            )
        }
        Validator::Required => {
            "(v: unknown) => (v !== undefined && v !== null && v !== '') || 'required'"
                .to_string()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Validation, Variant};

    fn field_with(validators: Vec<Validator>) -> FieldSpec {
        FieldSpec {
            name: "email".into(),
            variants: vec![Variant::DB, Variant::Public],
            validation: Validation {
                validators,
                ..Validation::default()
            },
        }
    }

    #[test]
    fn deterministic_output_for_same_input() {
        let f = field_with(vec![Validator::MinLen(3), Validator::MaxLen(10)]);
        assert_eq!(emit_ts(&f), emit_ts(&f));
    }

    #[test]
    fn min_len_emits_length_check() {
        let s = emit_one(&Validator::MinLen(3));
        assert!(s.contains(">= 3"));
        assert!(s.contains("min length 3"));
    }

    #[test]
    fn max_len_emits_length_check() {
        let s = emit_one(&Validator::MaxLen(10));
        assert!(s.contains("<= 10"));
        assert!(s.contains("max length 10"));
    }

    #[test]
    fn email_emits_regex() {
        let s = emit_one(&Validator::Email);
        assert!(s.contains("test(v)"));
        assert!(s.contains("invalid email"));
    }

    #[test]
    fn url_uses_url_constructor() {
        let s = emit_one(&Validator::Url);
        assert!(s.contains("new URL(v)"));
    }

    #[test]
    fn one_of_lists_values() {
        let s = emit_one(&Validator::OneOf(vec!["a".into(), "b".into()]));
        assert!(s.contains("'a'"));
        assert!(s.contains("'b'"));
        assert!(s.contains("includes(v)"));
    }

    #[test]
    fn required_checks_presence() {
        let s = emit_one(&Validator::Required);
        assert!(s.contains("required"));
        assert!(s.contains("undefined"));
    }

    #[test]
    fn regex_escapes_quotes_and_backslashes() {
        let s = emit_one(&Validator::Regex(r"a\b'c".into()));
        assert!(s.contains(r"a\\b\'c"));
    }

    #[test]
    fn full_field_wraps_in_export() {
        let f = field_with(vec![Validator::Required, Validator::Email]);
        let s = emit_ts(&f);
        assert!(s.starts_with("export const validate_email = ["));
        assert!(s.trim_end().ends_with("];"));
        assert!(s.contains("required"));
        assert!(s.contains("invalid email"));
    }

    #[test]
    fn empty_validators_emits_empty_array() {
        let f = field_with(vec![]);
        let s = emit_ts(&f);
        assert_eq!(s, "export const validate_email = [\n];\n");
    }
}
