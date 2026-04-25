//! Sample Blueprint IR emitter binary.
//!
//! User Catablast apps replace this with their own
//! `blueprint/src/bin/emit_ir.rs` that aggregates `manifest.rs`, `fe_lint.rs`,
//! etc. and writes JSON to `target/blueprint/`. Blast invokes this during
//! `blast gen blueprint`.
//!
//! This stub demonstrates the call shape so `cargo run --bin emit_ir`
//! succeeds out of the box.

use catalyst_blueprint::prelude::*;

fn main() {
    let bp = Blueprint::new()
        .with_manifest(
            Manifest::new("demo")
                .env(EnvSpec::required("DATABASE_URL", EnvKind::PgUrl))
                .env(EnvSpec::optional("PORT", EnvKind::Port).default("8000"))
                .struct_derive_defaults(["Debug", "Clone", "Serialize", "Deserialize"]),
        )
        .with_fe_lint(
            FeLintConfig::default()
                .max_lines_per_sfc(600)
                .max_lines_per_fn(120)
                .deny_rule(Rule::ConsoleLog)
                .deny_rule(Rule::InlineStyle)
                .deny_rule(Rule::TypeAny),
        );

    match bp.emit_ir() {
        Ok(ir) => {
            println!(
                "{}",
                ir.to_pretty_json()
                    .expect("blueprint IR pretty-print succeeds")
            );
        }
        Err(e) => {
            eprintln!("blueprint IR emission failed: {e}");
            std::process::exit(1);
        }
    }
}
