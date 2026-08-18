# Catalyst

An opinionated full-stack Rust monolith. Axum + Diesel/Postgres on the back,
Leptos 0.7 SSR with islands hydration on the front — one crate, compiled twice
(host and `wasm32-unknown-unknown`), split by `cfg(target_arch)` rather than
feature flags. Shared types are literally shared: the struct the handler returns
is the struct the browser deserializes.

The stack is fixed. There is no adapter layer and no plugin system — extending
Catalyst means forking it.

## The part that's actually interesting

`build.rs` is a 3300-line lint engine that runs on every `cargo check` and
**panics the build** on violation. 45 rules across 11 families.

The core rule is a one-directional dependency graph. Every `src/<x>/` is a layer,
and imports only ever point inward:

```
structs/    inert types — rows, DTOs, newtypes
services/   stateless adapters + framework plumbing
models/     persistence — the only layer allowed to touch the DB
routines/   business logic; composes models + services
routes/     thin entry points (http / ws / scheduled)
views/      Leptos UI
```

A route that reaches for `models::` doesn't fail review — it fails to compile.
`views/` cannot see `routines/`. `models/` is the only place Diesel appears.

The other families enforce the smaller stuff the same way: no `unwrap()`/`expect()`
in handlers, no inline `style=` in `view!`, no raw hex or `px` outside the token
files, no `#[allow(dead_code)]`, no `println!`.

If you dislike a rule, it's 3300 lines of ordinary Rust — go edit it.

## Running it

Needs Postgres and `cargo-leptos`. Developed on nightly (the `rustfmt.toml`
options are nightly-only).

```sh
cargo install cargo-leptos
echo 'DATABASE_URL=postgres://postgres@localhost/catalyst_dev' > .env
createdb catalyst_dev
cargo leptos serve
```

Then open `http://localhost:8000`.

Migrations are embedded in the binary and run at boot, so that's the whole
setup — no separate migrate step, and no extra tooling required to get a
running app.

The first boot seeds an admin account, `admin@admin.com` / `admin`. It exists so
a fresh clone has something to log in with. Change it before the app is reachable
by anyone but you.

Configuration lives in `catalyst.toml`; only secrets go in `.env`. The `[brand]`
block there is placeholder text and renders in the footer as-is until you edit it.

## What's in the box

- **Sessions** — opaque bearer tokens in a `sessions` table. Not JWT.
- **MeltDown** — one error type, per-variant HTTP status, one JSON envelope
  (`WireError`) that the wasm client parses with a single typed parser.
- **Crank** — a retry combinator, inlined at the call sites that want it.
- **Relay** — a WebSocket multiplexer: one socket per session, many topics.
  Off by default; set `[features] ws = true`.
- **Fuses** — DB-backed scheduler that dispatches into routines.
- **Files** — uploads with ACL, MIME sniffed from bytes rather than trusted
  from the header, served only through a gated endpoint.
- **Validators** — one rule set per field, enforced by the same `.check()` on
  both the REST handler and the form submit. The frontend cannot drift from
  the backend because there is only one definition.
- **CSS** — OKLCH color ramps and semantic tokens, no utility classes.
- ~57 Leptos components, plus table/form builders.

The governing idea is that the backend owns everything it can: error wording,
validation, authorization, formatting. The frontend renders what it is given
and decides nothing.

## `blast`

`blast` is a separate CLI that scaffolds and maintains Catalyst apps — codegen
from per-resource state files, migration wizard, dev dashboard. It lives at
<https://github.com/Arete-Innovations/blast>.

Catalyst does not depend on it. Everything above runs without it; `blast`
generates the boilerplate for *new* resources, which is a workflow tool, not a
runtime one.

## Docs

`doc/` holds specs for the subsystems whose design isn't obvious from the source:

| | |
|---|---|
| `SPEC_CRANK.md` | retry policy — when to wrap and when not to |
| `SPEC_RELAY.md` | WebSocket multiplexing, topics, reconnect-by-refetch |
| `SPEC_VALIDATORS.md` | single-source validation across BE and FE |

Everything else is meant to be read from the code. The layer graph in `build.rs`
is the architecture document.

## Status

Pre-1.0 and moving. No stability guarantees, no deprecation path, no migration
shims — breaking changes land as breaking changes.

## License

AGPL-3.0. See [LICENSE](LICENSE).
