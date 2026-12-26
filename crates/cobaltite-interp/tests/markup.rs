//! JSON GENERATE, JSON PARSE, XML GENERATE and XML PARSE. What is here for IBM is from
//! the examples and tables of its manuals, and what is in `markup/cobc.txt` is what
//! cobc 3.2 makes of the same statements.
//!
//! `SUPPRESS … WHEN` together with `TYPE … ATTRIBUTE` must never be given to cobc 3.2:
//! it writes one file until the disk is full.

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

include!("markup/cases.rs");

mod micro_focus {
    use super::ran;

    include!("markup/micro_focus.rs");
}
