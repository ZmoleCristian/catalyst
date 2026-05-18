# SPEC_CSS

Monolithic SCSS design-token file + per-component scoped styles via `stylance`. Compiled by `cargo-leptos` (using `grass`). No node, no PostCSS, no Tailwind.

## Rules (Law)

1. **One monolithic `style/tokens.scss`** = single source of truth for all design values.
2. **Semantic token names.** `--app-color-brand`, `--app-color-danger`, `--app-fs-md`, `--app-space-lg`. NEVER `--blue`, `--red`, `--16px`.
3. **No inline colors** anywhere in Leptos components or scss. Use `var(--app-*)` or `var(--thaw-*)`.
4. **No `px` units** outside niches:
   - `0.0625rem` allowed for hairline borders (1px-equivalent in rem).
   - `@media` query breakpoints (viewport-pinned, not scaled).
   - Three exempt files: `style/tokens.scss`, `style/base.scss`, the thaw theme override file.
5. **`rem` + responsive** (`clamp()`, `vw`) for everything else. Root scales with viewport.
6. **Per-component styles via stylance** (`.module.scss` files with hashed classnames). No global styles outside `tokens.scss` / `base.scss`.
7. **OKLCH only** — modern browsers, no fallbacks.

## File layout

```
style/
├── main.scss        cargo-leptos entry; @use's tokens + base + generated
├── tokens.scss      design tokens (--app-*) — single source of truth
├── base.scss        reset + root font scaling + body defaults
└── generated/       stylance-cli output (gitignored; bootstrap stub created by build.rs)
    └── _index.scss  @use'd from main.scss
```

Per-component scoped styles live alongside their `.rs` files:

```
src/views/vendored/components/
├── page_shell.rs
├── page_shell.module.scss   <-- stylance hashes the classnames
├── error_banner.module.scss
└── toast_host.module.scss
```

App-owned per-component styles live alongside `src/views/custom/components/<name>.rs` with sibling `.module.scss`.

Most framework components now emit plain class hooks (`class="cata-card"`) consumed by an app-owned `style/cata.scss` — the per-component stylance pattern is reserved for components where the visual is genuinely encapsulated (PageShell, ToastHost, ErrorBanner, modals).

Stylance scans for `.module.scss` files at build time. The `import_crate_style!` proc-macro emits typed `&'static str` constants for each class (e.g. `style::shell` → `"shell-7d12abf"`), and the `stylance` CLI bundles transformed SCSS files into `style/generated/` where `_index.scss` `@use`s every module.

`style/generated/` is gitignored (build artifact). Run `stylance .` from project root before `cargo leptos build` to populate it; `build.rs` writes a no-op stub `_index.scss` on cold checkout so dart-sass can compile `main.scss` even before the first `stylance` run.

## Theme structure

`tokens.scss` is split into three sections:

1. **Palette knobs** (~9 vars) at the top of `:root`:
   - `--app-brand-hue`, `--app-brand-chroma`
   - `--app-neutral-hue`, `--app-neutral-chroma`
   - `--app-status-chroma`, `--app-info-hue`, `--app-success-hue`, `--app-warning-hue`, `--app-danger-hue`

2. **Light block** — `:root { ... }` declares every `--app-*` token. Color ramps via OKLCH.

3. **Dark block** — `@media (prefers-color-scheme: dark) { :root { ... } }` re-declares **every** token. Colors flip; spacing/radius/font/motion/z-index keep identical values.

4. **Manual override blocks** — `:root[data-theme="light"] { ... }` and `:root[data-theme="dark"] { ... }` mirror the same color overrides. Higher specificity than the bare `:root` and the `@media` `:root` blocks → manual toggle wins via cascade.

Default behavior is `data-theme="system"` which falls through to the bare `:root` (light) or the `@media` block (dark) based on OS preference. The `<DarkModeToggle/>` component cycles `Light → Dark → System` and persists the choice in a `theme` cookie. SSR reads the cookie and emits `<html data-theme=...>` directly — no light-flash. See `SPEC_LEPTOS.md` "Dark mode" for the full wire shape.

## Token categories

```scss
:root {
    // ── typography (rem-scaled) ──────────────────────
    --app-fs-2xs: 0.75rem;
    --app-fs-xs:  0.875rem;
    --app-fs-md:  1rem;
    --app-fs-lg:  1.125rem;
    --app-fs-xl:  1.25rem;

    // ── responsive headings ──────────────────────────
    --app-fs-h1-resp: clamp(1.5rem, 3vw, 2.25rem);
    --app-fs-h2-resp: clamp(1.25rem, 2.5vw, 1.875rem);

    // ── spacing ──────────────────────────────────────
    --app-space-xs: 0.25rem;
    --app-space-sm: 0.5rem;
    --app-space-md: 0.75rem;
    --app-space-lg: 1rem;
    --app-space-xl: 1.5rem;

    // ── radius ───────────────────────────────────────
    --app-radius-sm: 0.25rem;
    --app-radius-md: 0.5rem;

    // ── color (OKLCH) ────────────────────────────────
    --app-color-bg: oklch(0.98 0 0);
    --app-color-fg: oklch(0.18 0 0);
    --app-color-brand: oklch(0.55 var(--app-brand-chroma) var(--app-brand-hue));
    --app-color-danger: oklch(0.55 0.18 25);
    --app-color-success: oklch(0.55 0.16 145);

    // ── z-index ──────────────────────────────────────
    --app-z-modal: 80;
    --app-z-toast: 120;
}
```

## Root font scaling

```scss
html {
    font-size: clamp(14px, calc(100vw / 120), 32px);
}
```

Root font scales 14px → 32px based on viewport width. Everything downstream in `rem` auto-scales. No media queries needed for responsive typography.

## Per-component pattern (stylance) — live

`PageShell`, `ErrorBanner`, and `ToastHost` ship using `import_crate_style!`. The macro reads the SCSS module at compile time and exposes one `&'static str` per CSS class as a module-level identifier (lowercase, snake_case to match the CSS class name).

```rust
// src/views/vendored/components/page_shell.rs
use leptos::prelude::*;
use stylance::import_crate_style;

use crate::structs::vendored::leptos::PageLayout;

import_crate_style!(style, "src/views/vendored/components/page_shell.module.scss");

#[component]
pub fn PageShell(layout: PageLayout, children: Children) -> impl IntoView {
    view! {
        <main class=style::shell data-layout=layout.as_str()>
            {children()}
        </main>
    }
}
```

```scss
// src/views/vendored/components/page_shell.module.scss
.shell {
    display: flex;
    flex-direction: column;
    gap: var(--app-space-md);
    min-height: 100vh;
    padding: var(--app-space-xl);
    background: var(--app-color-bg);
    color: var(--app-color-fg);

    &[data-layout="cards"]  { padding: var(--app-space-xl); }
    &[data-layout="split"]  { padding: 0 var(--app-space-xl) 0 0; }
    &[data-layout="table"]  { padding: 0; }
    &[data-layout="bleed"]  { padding: 0; }
    &[data-layout="tabbed"] { padding: 0 var(--app-space-md); }
}
```

Stylance hashes `.shell` to `.shell-<hash>` so component-local class names never collide globally.

### Cargo.toml metadata

```toml
[package.metadata.stylance]
output_dir = "./style/generated/"
folders = ["./src/"]
extensions = [".module.scss"]
hash_len = 7
class_name_pattern = "[name]-[hash]"
```

### Combining multiple classes

For dynamic class composition (e.g. variant + base), build a string:

```rust
class=move || format!("{} {}", style::toast, style::success)
```

`stylance::classes!` is also available for cleaner composition.

### `import_crate_style!` vs `import_style!`

`import_style!` (relative path) requires a Rust nightly feature. `import_crate_style!` (path from crate root) works on stable. Catalyst uses `import_crate_style!`.

## Bare widget chrome via `[data-bare]`

Form widgets (`EnumSelect`, `EnumAutocomplete`, `YearSelect`, `EnumGroupTagPicker`, custom pickers like `ColorSwatchSelect`) ship with their own border + background + focus glow so they look right standalone. When wrapped in an `<IconField/>`, the IconField itself owns the chrome — the inner widget needs to go bare to avoid double-bordered nesting.

The plumbing is a single attribute selector. `IconField` sets `data-bare="true"` on its root `<label>`. Each widget's scss includes a `[data-bare]` block that strips the relevant chrome:

```scss
// e.g. enum_select.module.scss
.select {
    border: 0.0625rem solid var(--app-color-border-subtle);
    background: var(--app-color-input-bg);
    border-radius: var(--app-radius-sm);
    height: var(--app-form-control-min-height);
    padding: var(--app-form-control-padding);
    /* ... */

    &:focus { box-shadow: var(--app-shadow-inset), var(--app-shadow-glow); }
}

[data-bare] .select {
    height: 100%;
    border: 0;
    border-radius: 0;
    background: transparent;
    box-shadow: none;
    padding-left: var(--app-space-xs);

    &:focus {
        outline: none;
        border: 0;
        box-shadow: none;
    }
}
```

Why it works across stylance modules: `[data-bare]` is a regular attribute selector (no class hashing). `.select` IS hashed, but the override rule lives in the *same* scss file, so stylance hashes both `.select` instances identically. The compiled output becomes `[data-bare] .select-<hash> { ... }` and matches whenever any DOM ancestor has `data-bare`. The rule is invisible to widgets used standalone (no ancestor sets `data-bare`).

Apply the same pattern to any new widget that needs to live both standalone and inside `IconField`. Strip in priority: `border`, `border-radius`, `background`, `box-shadow`, `padding`, native placeholder text (`color: transparent`) so it doesn't fight the floating label.

For widgets containing a real `<input>` (text field, autocomplete, tag-picker query box), also strip browser-default text-input chrome inside `[data-bare]`:

```scss
[data-bare] .input {
    min-width: 0;
    padding: 0;
    appearance: none;
    -webkit-appearance: none;
    background: transparent;
    border: 0;
    border-radius: 0;
    box-shadow: none;
}
```

Without `appearance: none`, Firefox/WebKit render a subtle inner box on the input even when `border: 0` is set — looks like a nested rectangle inside the IconField. Killing `appearance` clears it.

**Growable widgets (multi-chip pickers).** `IconField .wrap` uses `min-height: var(--app-form-control-min-height)` (not fixed `height`) so a multi-chip picker can wrap chips vertically and grow the field. The picker's own `.field` should also use `min-height` and `flex-wrap: wrap` (drop `overflow-x: auto`). When this growable field shares a CSS Grid row with non-growable siblings (e.g. VIN + Features in the same row), set `align-items: start` on the row so the sibling cells don't stretch.

The user picks per-form which look they want:

- `<EnumSelect/>` — standalone, native chrome
- `<IconField icon=... label=... is_empty=...><EnumSelect/></IconField>` — fancy floating-label
- `<IconInput value=... icon=... label=.../>` — text input shortcut on top of IconField

See `SPEC_LEPTOS.md` "Modals + form widgets" for the IconField/IconInput component surface.

## Thaw integration

Thaw provides `--thaw-*` CSS custom properties (e.g. `--thaw-color-brand-foreground-1`). Catalyst's tokens map onto thaw's via the thaw `Theme` provider in `<App>`:

```rust
let theme = create_signal(Theme::dark());
view! {
    <ConfigProvider theme>
        <Routes ...>
    </ConfigProvider>
}
```

The thaw preset can be customized to remap `--thaw-*` → `var(--app-*)` so swapping the preset swaps the whole palette. Thaw components consume the remapped tokens transparently.

## Anti-patterns

**Inline `style=` attribute:**
```rust
<div style=format!("padding: 16px;")> // BANNED
```
Use a class + module scss with `var(--app-space-lg)`.

**Hex outside theme override:**
```scss
.button { background: #7c3aed; } // BANNED
```
Use a token.

**Px outside niches:**
```scss
.box { margin: 16px; } // BANNED
```
Use `var(--app-space-lg)`.

**Raw rem outside `tokens.scss`:**
```scss
.box { padding: 1rem; } // BANNED
```
Use `var(--app-space-lg)`.

**Tailwind / utility class sprinkling:**
```rust
<div class="p-4 m-2 text-sm"> // BANNED
```
Define a semantic class in `.module.scss` and style with tokens.

## Lint enforcement

The `LEPTOS:*` rule family in `build.rs` enforces (live):
- `LEPTOS:1` — no inline `style=` attributes in `view!` macros
- `LEPTOS:2` — no hex / rgb / hsl outside `style/` dir
- `LEPTOS:3` — no `px` outside niches (hairline borders, `@media` breakpoints, `style/tokens.scss`, `style/base.scss`)
- `LEPTOS:4` — every page component wraps top-level view in `<PageShell layout=...>`
- `LEPTOS:10` — form-control selectors (`input`/`select`/`textarea`/`button`) inside `.module.scss` must set `font-size` via `var(--app-fs-*)` or `inherit`. UA-default form fonts bypass the rem-scaled root and stay tiny at 4K; base.scss already pins them, per-component overrides must keep the contract.

Violations panic the build. There is no separate `blast check` pass — `cargo check` runs `build.rs`.

## Form controls and 4K scaling

Native HTML form controls (`<input>`, `<select>`, `<textarea>`, `<button>`) inherit user-agent default fonts (`-webkit-small-control`, `-apple-system`, hard-coded pixel `font-size`) that **bypass** the `clamp(...)` scaling on `<html>`. Without intervention they render correctly at 1080p and stay tiny at 4K.

`style/base.scss` ships explicit overrides for these elements:

```scss
input,
select,
textarea,
button {
    font: inherit;
    font-size: var(--app-fs-md);
    line-height: var(--app-line-height-base);
    padding: var(--app-space-sm) var(--app-space-md);
    border-radius: var(--app-radius-sm);
    border: 0.0625rem solid var(--app-color-border);
    background: var(--app-color-bg);
    color: var(--app-color-fg);
}
```

`font: inherit` re-attaches to the `<body>` font-family; the explicit `font-size: var(--app-fs-md)` pins to a rem-scaled token so the controls grow with viewport via the root `clamp(...)`. `--app-line-height-base`, `--app-color-border-subtle`, and `--app-color-border` are tokens defined in `tokens.scss` for this purpose.

Per-component `.module.scss` files may override `font-size` on form controls but only via `var(--app-fs-*)` or `inherit`. `LEPTOS:10` enforces this — a bare `font-size: 14px` or `font-size: 1rem` inside an `input`/`select`/`textarea`/`button` block panics the build.

## Related specs

- `SPEC_LEPTOS.md` — Leptos UI integration; lint family
- `SPEC_ARCHITECTURE.md` — `views/` layer rules; bucket split
