//! EXEC SQL in the interpreter. The tests are in `sql/cases.rs`, which the translation to Java
//! runs as well (crates/cobaltite-java/tests/sql.rs).

/// Runs the programs of `models` together, with the description of the input if there is one,
/// as `cobaltite run` does: what they display, and why the run ended early, with what the
/// description recorded of the statements. Every program of `sql/cases.rs` is run by it.
fn ran(models: &[cobaltite_semantics::Model], utf8: bool, description: Option<&cobaltite_interp::description::Description>) -> (String, Result<i32, String>, Option<cobaltite_interp::Described>) {
    use cobaltite_interp::{run_in, Described, Failure, World};
    let lowered = models.iter().map(|m| cobaltite_ir::lower(m, cobaltite_ir::Options { utf8 }).unwrap_or_else(|e| panic!("{:?}", e.iter().map(|e| &e.text).collect::<Vec<_>>())));
    let programs = cobaltite_ir::join(lowered.collect());
    let mut d = description.map(|d| Described::recording(d.clone()));
    let mut out = Vec::new();
    let now = || panic!("the time of the computer is not asked for");
    let world = World { input: &mut &b""[..], out: &mut out, errors: &mut Vec::new(), now: &now, switches: Vec::new(), arguments: Vec::new(), debugging: false, mcs: None, described: d.as_mut(), terminal: None };
    let result = run_in(&programs, world).map_err(|e| match e {
        Failure::Program { text, .. } | Failure::Input(text) => text,
        e => panic!("{e}"),
    });
    (String::from_utf8(out).unwrap(), result, d)
}

include!("sql/cases.rs");
