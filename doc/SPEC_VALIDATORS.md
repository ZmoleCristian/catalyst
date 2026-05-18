# SPEC_VALIDATORS

Single-source field validation. One `Validate` trait, one `Rule` enum. Codegen-driven resources and hand-written structs both implement the same trait so call sites are identical (`form.check()?`). The whole crate compiles to host (SSR) and `wasm32` (Leptos bundle) — there is exactly one validator per shape, never two. Impossible to drift by construction.

## Surface

`crate::structs::vendored::validators`:

```rust
pub trait Validate {
    fn check(&self) -> Result<(), MeltDown>;
    fn rules_for(field: &str) -> &'static [Rule];
}

pub enum Rule {
    Required,
    MinLen(usize), MaxLen(usize), ExactLen(usize),
    MinValue(f64), MaxValue(f64),
    Positive, NonNegative, Negative, MultipleOf(f64),
    Pattern(&'static str),
    OneOf(&'static [&'static str]),
    Email, Url, Uuid, Slug,
    Alpha, AlphaNumeric, Numeric, Integer, Decimal,
    Ipv4, Ipv6, IpAddr, Hostname, HexColor, PhoneE164,
    Trimmed, NoWhitespace, Lowercase, Uppercase, Ascii,
    Custom(fn(&str) -> Result<(), CheckFailure>),
}

pub struct CheckFailure(pub &'static str);
```

`Rule::check(field, value)` is the runtime checker. Each rule knows its own logic — string-length rules count `chars()`, numeric rules `parse::<f64>()`, regex rules compile via the `regex` crate (RE2). `Custom` is the escape hatch.

### Builtin rule families

- **Required** — `value.trim().is_empty()` fails.
- **Length** — `MinLen(n)`, `MaxLen(n)`, `ExactLen(n)` count `chars()`.
- **Numeric range** — `MinValue(f64)`, `MaxValue(f64)`, `Positive` (>0), `NonNegative` (≥0), `Negative` (<0), `MultipleOf(n)` (modulo within `f64::EPSILON`).
- **Regex (cached)** — `Email` (HTML5 willfully-simple), `Url` (http/https), `Slug` (kebab-case lowercase), `Hostname` (DNS labels), `HexColor` (3/4/6/8 hex digits + optional `#`), `PhoneE164` (`+\d{7,15}`), `Pattern(&'static str)`.
- **Parser-backed** — `Uuid`, `Integer` (i64), `Decimal` (f64), `Ipv4` / `Ipv6` / `IpAddr`.
- **Char class** — `Alpha`, `AlphaNumeric`, `Numeric` (ASCII digits), `Ascii`.
- **Shape** — `Trimmed`, `NoWhitespace`, `Lowercase`, `Uppercase`.
- **Set** — `OneOf(&[…])`.

**Regex caching:** all builtin patterns compile once via `OnceLock<Regex>`. User patterns supplied to `Rule::Pattern` go into a `Mutex<HashMap<&'static str, &'static Regex>>` cache (`Box::leak` on first compile — bounded by unique pattern literals in the binary). One compile per pattern, ever.

## Authoring — codegen path

Rules declared in the Primer:

```ron
FieldState(
    sql_type: "Varchar",
    variants: [Db, Insertable, Patch, Public, Admin],
    validators: [Required, Email, MaxLen(254)],
),
```

`validators: BTreeSet<ValidatorRule>` (in `blast/src/state/resource.rs`). Order doesn't matter at source — codegen emits checks in stable enum-discriminant order.

Codegen emits `src/structs/vendored/validators/<r>.rs`:

```rust
use crate::services::vendored::meltdown::MeltDown;
use crate::structs::vendored::posts::{PostInsertable, PostPatch};
use crate::structs::vendored::validators::{Rule, Validate};

const POSTS_INSERTABLE_TITLE_RULES: &[Rule] = &[Rule::Required, Rule::MaxLen(200)];
const POSTS_INSERTABLE_BODY_RULES: &[Rule] = &[Rule::Required];

impl Validate for PostInsertable {
    fn check(&self) -> Result<(), MeltDown> {
        for rule in POSTS_INSERTABLE_TITLE_RULES { rule.check("title", &self.title)?; }
        for rule in POSTS_INSERTABLE_BODY_RULES  { rule.check("body",  &self.body)?; }
        Ok(())
    }

    fn rules_for(field: &str) -> &'static [Rule] {
        match field {
            "title" => POSTS_INSERTABLE_TITLE_RULES,
            "body"  => POSTS_INSERTABLE_BODY_RULES,
            _ => &[],
        }
    }
}

impl Validate for PostPatch {
    fn check(&self) -> Result<(), MeltDown> {
        if let Some(v) = &self.title {
            for rule in POSTS_PATCH_TITLE_RULES { rule.check("title", v)?; }
        }
        // ...
        Ok(())
    }
    fn rules_for(field: &str) -> &'static [Rule] { /* ... */ }
}
```

Errors bubble as `MeltDown::ValidationFailed { fields: BTreeMap<String, Vec<String>> }` — Rule::check accumulates per-field failures into the map.

No `Lazy<Regex>` statics in generated code — `Rule::check` owns the cache.

**Type filtering at emit time:**

- **String-only rules** (apply to `Text`, `Varchar`, `Bpchar`, `Citext`, `Uuid`): `Required`, `MinLen`, `MaxLen`, `ExactLen`, `Pattern`, `OneOf`, `Email`, `Url`, `Uuid`, `Slug`, `Alpha`, `AlphaNumeric`, `Numeric`, `Integer`, `Decimal`, `Ipv4`, `Ipv6`, `IpAddr`, `Hostname`, `HexColor`, `PhoneE164`, `Trimmed`, `NoWhitespace`, `Lowercase`, `Uppercase`, `Ascii`.
- **Numeric-only rules** (apply to `Int2/4/8`, `Float4/8`, `Numeric`): `MinValue`, `MaxValue`, `Positive`, `NonNegative`, `Negative`, `MultipleOf`.

Mismatched rules are silently dropped at emit time.

## Authoring — hand-written path

For structs that aren't Primer-driven (custom forms, ad-hoc DTOs), use the `validate!` macro:

```rust
use crate::structs::vendored::validators::{CheckFailure, Rule};
use crate::validate;

pub struct ContactForm {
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
    ContactForm {
        email:    [Rule::Required, Rule::Email, Rule::MaxLen(254)],
        username: [Rule::Required, Rule::MinLen(3), Rule::MaxLen(20), Rule::Pattern("^[a-z0-9_]+$"), Rule::Custom(no_admin_in_username)],
        age:      [Rule::Required, Rule::MinValue(13.0), Rule::MaxValue(120.0)],
    }
}
```

Macro expands to the same shape codegen emits. The struct gets `impl Validate` with `check()` and `rules_for()`. All field types must implement `Display` — the macro stringifies via `format!("{}", &self.field)` so any `String`, numeric primitive, or custom `Display` type works.

## Wire-in points

### Backend (REST handlers)

Codegen-emitted route handler:

```rust
use crate::structs::vendored::validators::Validate;

pub async fn create(Extension(ctx): Extension<Ctx>, Json(input): Json<<R>Insertable>) -> Result<impl IntoResponse, MeltDown> {
    input.check()?;
    let result = crate::routines::<r>::create(&ctx, input).await?;
    Ok((StatusCode::CREATED, Json(result)))
}
```

`?` propagates `MeltDown::ValidationFailed { fields }` → 422 + JSON envelope. Hand-written handlers do the same: `input.check()?`.

### Frontend (Leptos forms — codegen)

`<R>CreateForm` runs `parsed.check()?` synchronously before dispatching the `spawn_local` data call. Same fn, just on the wasm side. Cuts a server roundtrip on locally-detectable bad input.

### Frontend (Leptos forms — hand-written, live per-field)

`<ValidatedInput>` widget at `views::vendored::components::validated_input`:

```rust
<ValidatedInput
    label="Email"
    field="email"
    rules=ContactForm::rules_for("email")
    value=email_signal/>
```

Behavior:

- First touch (`blur`) marks the field touched and runs rules against current value.
- After first touch, every `input` event re-runs and renders the first failing message.
- Pristine fields stay error-free until the user has blurred once — no error spam on focus-in.

Submit handler still calls `form.check()?` once on the whole struct so session-derived or non-widget fields get validated too.

## Cross-field validation

Per-rule covers single-field checks. For `password === confirm_password`, `start_date < end_date`, etc.:

- **Frontend**: form's submit closure adds the cross-field check after `form.check()?`. Or use a `Memo` reading both signals.
- **Backend**: the routine. Routines own business invariants beyond field shape.

Don't extend `ValidatorRule` with a `Cross(fn_name)` escape hatch.

## Regex compatibility

Rust's `regex` crate is RE2-based — linear time, no backtracking, no lookaround, no backreferences. Same regex on host and wasm — byte-identical behavior. `Rule::Email` uses the HTML5 willfully-simple regex (matches what `<input type="email">` validates in browsers). `Rule::Url` matches `^https?://...`. For RFC 5322 strict email, use `Rule::Custom` + the `email_address` crate.

## Pipeline placement

```
schema → enums → structs → validators → (codegen consumed by routes + forms)
```

`validators` runs after `structs` (which emits the projection types the trait impls reference) and BEFORE the consumers (route handlers, leptos forms).

`gen_level` filter: validators land as soon as types exist (`gen_level >= Struct`).

## Hand-written code (auth)

`auth` is hand-written (not Primer-driven) — no codegen'd validator. Login/Register pages perform minimal client-side checks (non-empty, password match) and rely on the BE auth routine for authoritative validation. BE returns the `MeltDown` envelope; FE renders `error.message` byte-for-byte.

If auth ever wants the full trait surface: write `impl Validate for LoginForm { ... }` by hand or use `validate! { ... }`.

## Anti-patterns

**Trusting client validation alone:**
```rust
pub async fn create(Json(input): Json<UserInsertable>) -> Result<..., MeltDown> {
    crate::routines::users::create(&ctx, input).await  // skipped check()
}
```
Banned. `curl` bypasses wasm; the BE handler MUST call `input.check()?`.

**Hand-rolling regex in pages:**
```rust
let email_re = regex::Regex::new(r"...").unwrap();
```
Banned. Use `Rule::Email` (or `Rule::Pattern("...")`).

**External validation libs (validator, garde, etc.):**
Banned. Catalyst philosophy: opinionated, codegen owns the shape, one trait covers all cases. Cross-field lives in routines + form `Memo`s.

**Two implementations of the same struct's validation:**
The type system rejects double `impl Validate for X`. Codegen-emitted `impl Validate for <R>Insertable` is the only impl for Primer-driven types; hand-written types pick `validate!` xor manual `impl`.

## Related specs

- `SPEC_PRIMER.md` — `FieldState.validators` shape
- `SPEC_LEPTOS.md` — `<ValidatedInput>`, form components, signal model
- `SPEC_MELTDOWN.md` — `ValidationFailed { fields }` payload, `WireError` envelope
