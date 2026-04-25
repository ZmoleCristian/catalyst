//! Sample IR emitter binary.
//!
//! User Catablast apps replace this with their own `primer/src/bin/emit_ir.rs`
//! that aggregates all per-resource contracts (one per `primer/src/{name}.rs`)
//! and writes JSON to `target/primer/{name}.json`. Blast invokes this binary
//! during `blast gen primer` / `blast gen all`.
//!
//! This stub demonstrates the call shape with an empty schema snapshot so
//! `cargo run --bin emit_ir` succeeds out of the box.

use catalyst_primer::prelude::*;

fn main() {
    let schema = SchemaSnapshot(vec![TableSnap {
        name: "demo".into(),
        columns: vec![("id".into(), "Int4".into(), false)],
    }]);

    let contract = Contract::attach("demo").field(
        "id",
        Validation::default(),
        [Variant::DB, Variant::Public],
    );

    match contract.emit_ir(&schema) {
        Ok(ir) => {
            println!(
                "{}",
                ir.to_pretty_json()
                    .expect("primer IR pretty-print succeeds")
            );
        }
        Err(e) => {
            eprintln!("primer IR emission failed: {e}");
            std::process::exit(1);
        }
    }
}
