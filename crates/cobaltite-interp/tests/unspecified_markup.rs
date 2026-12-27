//! Behaviour no manual settles in XML and JSON (docs/unspecified-behaviour.md, the area `UXJ` of
//! `crates/cobaltite-rules/unspecified/markup.toml`). No point of the area has a value which the
//! statements could take, so each is refused at every level, with its code and the pages searched,
//! whether it is found when the program is lowered or while it runs. The run-time points are decided
//! when the program is lowered and go with the statement, so that compiled programs refuse them with
//! the same text (`apps/cobaltite-cli/tests/compile/markup-unspecified-mf.cbl`), and Java too
//! (`crates/cobaltite-java/tests/markup.rs` runs these tests).

use cobaltite_interp::{run_in, Failure, World};

/// Runs the programs, those of `model`: what they display, and with what the run ends.
fn ran(_source: &str, _model: &cobaltite_semantics::Model, programs: &[cobaltite_ir::Program]) -> (String, Result<i32, String>) {
    let mut out = Vec::new();
    let world = World { input: &mut &b""[..], out: &mut out, errors: &mut Vec::new(), now: &cobaltite_interp::now, switches: Vec::new(), arguments: Vec::new(), debugging: false, mcs: None, described: None, terminal: None };
    let end = run_in(programs, world).map_err(|e| match e {
        Failure::Program { text, .. } => text,
        other => panic!("{other}"),
    });
    (String::from_utf8_lossy(&out).into_owned(), end)
}

include!("markup/unspecified.rs");
