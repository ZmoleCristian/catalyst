# SPEC_VALIDATORS

Single-source field validation. One `Validate` trait, one `Rule` enum. Codegen-driven resources and hand-written structs both implement the same trait so call sites are identical (`form.check()?`). Both the BE handler and the FE form widget consume the same impl — the whole crate compiles to host (SSR binary) and wasm32 (Leptos bundle), so there is exactly one validator function per shape, never two.

## Why one trait

The pre-Leptos design emitted paired Rust + TS validators with byte-identical regex strings. Drift was a constant threat. With Leptos compiling to wasm and a single `Validate` trait everyone implements, the FE form widget and the BE handler call the same Rust method through the same vtable. **Impossible to drift by construction.**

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

`Rule::check(field, value)` is the runtime checker. Each rule knows its own logic — string-length rules count `chars()`, numeric rules `parse::<f64>()`, regex rules compile via the `regex` crate (RE2). `Custom` is the escape hatch — any `fn(&str) -> Result<(), CheckFailure>` plugs in.

**Builtin rule families:**
- **Required** — `value.trim().is_empty()` fails.
- **Length** — `MinLen(n)`, `MaxLen(n)`, `ExactLen(n)` count `chars()`.
- **Numeric range** — `MinValue(f64)`, `MaxValue(f64)`, `Positive` (>0), `NonNegative` (≥0), `Negative` (<0), `MultipleOf(n)` (modulo within `f64::EPSILON`).
- **Regex (cached)** — `Email` (HTML5 willfully-simple), `Url` (http/https), `Slug` (kebab-case lowercase), `Hostname` (DNS labels, ≤253 chars), `HexColor` (3/4/6/8 hex digits, optional leading hash), `PhoneE164` (`+\d{7,15}`), `Pattern(&'static str)` (user-supplied).
- **Parser-backed** — `Uuid` (uuid::Uuid::parse_str), `Integer` (i64), `Decimal` (f64), `Ipv4` / `Ipv6` / `IpAddr` (std::net parsers).
- **Char-class** — `Alpha`, `AlphaNumeric`, `Numeric` (ASCII digits), `Ascii`.
- **Shape** — `Trimmed` (no leading/trailing whitespace), `NoWhitespace`, `Lowercase`, `Uppercase`.
- **Set** — `OneOf(&[…])`.

**Regex caching:** all builtin patterns compile once via `OnceLock<Regex>`. User patterns supplied to `Rule::Pattern` go into a `Mutex<HashMap<&'static str, &'static Regex>>` cache (Box::leak on first compile — bounded by the number of unique pattern literals in the binary). One compile per pattern, ever.

## Authoring — codegen path

Rules declared in the Primer:

```ron
FieldState(
    sql_type: "Varchar",
    variants: [Db, Insertable, Patch, Public, Admin],
    validators: [Required, Email, MaxLen(254)],
),
```

`validators` is `BTreeSet<ValidatorRule>` (in `blast/src/state/resource.rs`). Order doesn't matter at the source — codegen emits checks in stable enum-discriminant order.

Codegen emits `src/structs/generated/validators/<r>.rs`:

```rust
use crate::meltdown::MeltDown;
use crate::structs::generated::posts::{PostInsertable, PostPatch};
use crate::structs::vendored::validators::{Rule, Validate};

const POSTS_INSERTABLE_TITLE_RULES: &[Rule] = &[Rule::Required, Rule::MaxLen(200)];
const POSTS_INSERTABLE_BODY_RULES: &[Rule] = &[Rule::Required];

impl Validate for PostInsertable {
    fn check(&self) -> ::std::result::Result<(), MeltDown> {
        for rule in POSTS_INSERTABLE_TITLE_RULES { rule.check("title", &self.title)?; }
        for rule in POSTS_INSERTABLE_BODY_RULES { rule.check("body", &self.body)?; }
        Ok(())
    }

    fn rules_for(field: &str) -> &'static [Rule] {
        if field == "title" { POSTS_INSERTABLE_TITLE_RULES }
        else if field == "body" { POSTS_INSERTABLE_BODY_RULES }
        else { &[] }
    }
}

impl Validate for PostPatch {
    fn check(&self) -> ::std::result::Result<(), MeltDown> {
        match self.title.as_ref() {
            Some(v) => { for rule in POSTS_PATCH_TITLE_RULES { rule.check("title", v)?; } }
            None => {}
        }
        // ...
        Ok(())
    }
    fn rules_for(field: &str) -> &'static [Rule] { /* ... */ }
}
```

No `Lazy<Regex>` statics in generated code — `Rule::check` owns the cache (OnceLock for builtins, Mutex<HashMap> for user `Pattern`s).

**Type filtering at emit time:**
- **String-only rules** (apply to `Text`, `Varchar`, `Bpchar`, `Char`, `Citext`, `Uuid`): `Required`, `MinLen`, `MaxLen`, `ExactLen`, `Pattern`, `OneOf`, `Email`, `Url`, `Uuid`, `Slug`, `Alpha`, `AlphaNumeric`, `Numeric`, `Integer`, `Decimal`, `Ipv4`, `Ipv6`, `IpAddr`, `Hostname`, `HexColor`, `PhoneE164`, `Trimmed`, `NoWhitespace`, `Lowercase`, `Uppercase`, `Ascii`.
- **Numeric-only rules** (apply to `Int2/4/8`, `Float4/8`, `Numeric`, `Decimal`): `MinValue`, `MaxValue`, `Positive`, `NonNegative`, `Negative`, `MultipleOf`.

Mismatched rules are silently dropped — they never enter the const slice.

## Authoring — hand-written path

For structs that aren't primer-driven (custom forms, ad-hoc DTOs), use the `validate!` macro:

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

Macro expands to the same shape codegen emits. The struct gets `impl Validate` with `check()` and `rules_for()`. All field types must implement `Display` — the macro stringifies via `format!("{}", &self.field)` so any `String`, numeric primitive, or custom type with `Display` is fair game.

## Wire-in points

### Backend (REST handlers)

Codegen-emitted `transport/http/generated/<r>.rs`:

```rust
use crate::structs::vendored::validators::Validate;

pub async fn create(Extension(ctx): Extension<Ctx>, Json(input): Json<<R>Insertable>) -> ... {
    input.check()?;
    let result = flow::create::run(&ctx, input).await?;
    Ok((StatusCode::CREATED, Json(result)))
}
```

`?` propagates `MeltDown::ValidationFailed` → 422 + JSON envelope. Hand-written handlers do exactly the same: `input.check()?`.

### Frontend (Leptos forms — codegen)

`<R>CreateForm` runs `parsed.check()?` synchronously before dispatching the `spawn_local` data call. Same fn, just on the wasm side. Cuts a server roundtrip on locally-detectable bad input.

### Frontend (Leptos forms — hand-written, live per-field)

`<ValidatedInput>` widget at `views::components::vendored::ValidatedInput`:

```rust
<ValidatedInput
    label="Email"
    field="email"
    rules=ContactForm::rules_for("email")
    value=email_signal/>
```

Behavior:
- First touch (`blur`) marks the field as touched and runs `rules` against the current value.
- After first touch, every `input` event re-runs the rules and renders the first failing message.
- Pristine fields stay error-free until the user has at least blurred once — no error spam on focus-in.

Submit handler still calls `form.check()?` once on the whole struct so any field the widget didn't drive (e.g. session-derived) gets validated too.

## Cross-field validation

Per-rule covers single-field checks. For `password === confirm_password`, `start_date < end_date`, etc.:

- **Frontend**: form's submit closure adds the cross-field check after `form.check()?`. Or use a `Memo` reading both signals.
- **Backend**: the routine (`routines/<resource>/<verb>.rs`). Routines own business invariants beyond field shape.

Don't extend `ValidatorRule` with a `Cross(fn_name)` escape hatch.

## Regex compatibility

Rust's `regex` crate is RE2-based — linear time, no backtracking, no lookaround, no backreferences. Same regex on host and wasm — byte-identical behavior. `Rule::Email` uses the HTML5 willfully-simple regex (matches what `<input type="email">` validates against in browsers). `Rule::Url` matches `^https?://...`. For RFC 5322 strict email validation, reach for `Rule::Custom` + the `email_address` crate.

## Pipeline placement

```
schema → enums → structs → validators → models → routines → flows → http_routes
       → leptos_pages → leptos_forms → leptos_tables → app_routes → env_example
```

`validators` runs after `structs` (which emits the projection types the trait impls reference) and BEFORE the consumers (REST handlers in `http_routes`, forms in `leptos_forms`).

`gen_level` filter: `r.gen_level >= GenLevel::Types`. Validators land as soon as types exist.

## Hand-written code (auth)

`auth` is hand-written canonical (not Primer-driven) — no codegen'd validator. The Login/Register pages perform minimal client-side checks (non-empty, password match) and rely on the BE auth flow for authoritative validation. The BE returns the `MeltDown` envelope; the FE renders `error.message` byte-for-byte.

If `auth` ever wants the full trait surface, write `impl Validate for LoginForm { ... }` by hand or use `validate! { ... }`.

## Anti-patterns

**Trusting client validation alone:**
```rust
pub async fn create(Json(input): Json<UserInsertable>) -> ... {
    flow::create::run(&ctx, input).await  // skipped check()
}
```
Banned. `curl` bypasses the wasm; the BE handler MUST call `input.check()?`.

**Hand-rolling regex in pages:**
```rust
let email_re = regex::Regex::new(r"...").unwrap();
```
Banned. Use `Rule::Email` (or `Rule::Pattern("...")` for arbitrary patterns).

**External validation libs (validator, garde, anything similar):**
Banned. Catalyst philosophy: opinionated, codegen owns the shape, one trait covers all cases. Cross-field lives in routines + form `Memo`s.

**Two implementations of the same struct's validation:**
Banned by the type system — `impl Validate for X` collides if you write it twice. Codegen-emitted `impl Validate for <R>Insertable` is the only impl for primer-driven types; hand-written types pick `validate!` xor manual `impl`.

## Related specs

- `blast/doc/SPEC_STATE.md` — `FieldState.validators: BTreeSet<ValidatorRule>` schema location
- `blast/doc/SPEC_CODEGEN.md` — pipeline order, hash markers
- `SPEC_LEPTOS.md` — `<ValidatedInput>`, form components, signal model
- `SPEC_MELTDOWN.md` — `MeltDown::ValidationFailed` variant shape + IntoResponse mapping
