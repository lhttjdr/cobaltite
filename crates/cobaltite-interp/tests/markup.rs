//! JSON GENERATE, JSON PARSE, XML GENERATE and XML PARSE. What is here for IBM is from
//! the examples and tables of its manuals, and what is in `markup/cobc.txt` is what
//! cobc 3.2 makes of the same statements.
//!
//! `SUPPRESS … WHEN` together with `TYPE … ATTRIBUTE` must never be given to cobc 3.2:
//! it writes one file until the disk is full.

use cobaltite_interp::{run_in, Failure, World};

thread_local! {
    /// What the last run of [`ran`] wrote to the error output.
    static ERRORS: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

/// The messages of JSON PARSE WITH DETAIL which the last run wrote.
fn details() -> String {
    ERRORS.with_borrow(|e| e.lines().filter(|l| l.starts_with("JSON PARSE on line ")).map(|l| format!("{l}\n")).collect())
}

/// Runs the programs, those of `model`: what they display, and with what the run ends.
fn ran(_source: &str, _model: &cobaltite_semantics::Model, programs: &[cobaltite_ir::Program]) -> (String, Result<i32, String>) {
    let (mut out, mut errors) = (Vec::new(), Vec::new());
    let world = World { input: &mut &b""[..], out: &mut out, errors: &mut errors, now: &cobaltite_interp::now, switches: Vec::new(), arguments: Vec::new(), debugging: false, mcs: None, described: None, terminal: None };
    let end = run_in(programs, world).map_err(|e| match e {
        Failure::Program { text, .. } => text,
        other => panic!("{other}"),
    });
    ERRORS.set(String::from_utf8_lossy(&errors).into_owned());
    (String::from_utf8_lossy(&out).into_owned(), end)
}

include!("markup/cases.rs");

mod micro_focus {
    use super::{details, ran};

    include!("markup/micro_focus.rs");
}

mod json_null {
    use super::{details, ran};

    include!("markup/json_null.rs");
}

/// Rules which do not tell whose JSON and XML these are (`run.json-and-xml`) refuse each of the four statements.
#[test]
fn without_a_rule_for_json_and_xml() {
    let data = "01 G.\n 05 A PIC X.\n01 D PIC X(80).";
    for statement in ["JSON GENERATE D FROM G", "JSON PARSE D INTO G", "XML GENERATE D FROM G", "XML PARSE D PROCESSING PROCEDURE P"] {
        let mut model = model_of(&program(data, &format!("{statement}\nGOBACK.\nP. CONTINUE.")), Dialect::Ibm).unwrap();
        assert!(lowered_from(&model).is_ok(), "{statement}");
        for p in &mut model.programs {
            std::sync::Arc::make_mut(&mut std::sync::Arc::make_mut(&mut p.settings).rules).run.markup_is_gnucobol = None;
        }
        let text = lowered_from(&model).unwrap_err();
        assert!(text.contains("there is no rule for run.json-and-xml"), "{statement}: {text}");
        // Those of cobc 3.2, whatever the arithmetic is: it has no PARSE.
        for p in &mut model.programs {
            std::sync::Arc::make_mut(&mut std::sync::Arc::make_mut(&mut p.settings).rules).run.markup_is_gnucobol = Some(true);
        }
        let refusal = lowered_from(&model).err();
        assert_eq!(refusal.is_some_and(|e| e.contains("which cobc 3.2 does not execute")), statement.contains("PARSE"), "{statement}");
    }
}

/// Rules which do not tell what is written when SUPPRESS leaves nothing (`run.json-all-suppressed`) refuse JSON GENERATE with SUPPRESS,
/// and nothing else (GUID-EA039140 of Visual COBOL 3.0 and 4.0 differ in it).
#[test]
fn without_a_rule_for_json_all_suppressed() {
    let data = "01 G.\n 05 A PIC X.\n 05 B PIC X.\n01 D PIC X(80).";
    for dialect in [Dialect::Ibm, Dialect::MicroFocus] {
        for (statement, is_refused) in [("JSON GENERATE D FROM G SUPPRESS A", true), ("JSON GENERATE D FROM G", false), ("XML GENERATE D FROM G SUPPRESS A", false)] {
            let mut model = model_of(&program(data, &format!("{statement}\nGOBACK.")), dialect).unwrap();
            assert!(lowered_from(&model).is_ok(), "{statement}");
            for p in &mut model.programs {
                std::sync::Arc::make_mut(&mut std::sync::Arc::make_mut(&mut p.settings).rules).run.all_suppressed_is_null = None;
            }
            let refusal = lowered_from(&model).err();
            assert_eq!(refusal.is_some_and(|e| e.contains("there is no rule for run.json-all-suppressed")), is_refused, "{statement}");
        }
    }
}
