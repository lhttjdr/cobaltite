//! Behaviour no manual settles in XML and JSON (docs/unspecified-behaviour.md, the area `UXJ` of
//! `crates/cobaltite-rules/unspecified/markup.toml`). Only UXJ029 has a value which the
//! statements could take; each other point is refused at every level, with its code and the pages searched,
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

/// UXJ029 at `unguaranteed` for a source in Shift_JIS, which has no code for the euro (rO5PKRtYxXpyRfrc_2cbqw of Visual
/// COBOL 11.0: the text is UTF-8): the run ends there. The two bytes of a kanji which are cut off after the first are
/// cut as any other text of an alphanumeric item, with JSON-STATUS 256.
#[test]
fn characters_of_json_parse_without_a_code_in_the_source_uxj029_ro5pkrtyxxpyrfrc_2cbqw() {
    let run = |hex: &str| {
        let data = "01 T.\n   05 A PIC X(3).\n01 D PIC X(40).\n01 I PIC 9(3).";
        let source = program("", "", data, &format!("MOVE X\"{hex}\" TO D\nJSON PARSE D INTO T\nMOVE JSON-STATUS TO I\nDISPLAY I\nIF A = X\"93FA96\" DISPLAY 'cut' END-IF"));
        cobaltite_core::util::set_thread_source_encoding(Some("Shift_JIS")).unwrap();
        let results = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap().parse_string(&source);
        assert!(results.valid, "{:?}", results.errors);
        let mut rules = (*Rules::of(MF)).clone();
        rules.unspecified = policy("UXJ029=unguaranteed");
        let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: std::sync::Arc::new(rules), ..Options::of(MF) });
        let lowered = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: false, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect::<Vec<_>>());
        cobaltite_core::util::set_thread_source_encoding(None).unwrap();
        ran(&source, &model, &lowered.unwrap())
    };
    let euro = "not supported: the character \u{20ac} (U+20AC) for A in JSON, which has no code of its own in Shift_JIS, the encoding of the source";
    assert_eq!(run("7B2254223A7B2241223A22E282AC227D7D"), (String::new(), Err(euro.to_string())));
    assert_eq!(run("7B2254223A7B2241223A22E697A5E69CAC227D7D"), ("256\ncut\n".to_string(), Ok(0)));
}

/// The values of UXJ029 say nothing for a program with CHARSET"EBCDIC", whose literals are EBCDIC: XML and JSON are not
/// executed there yet, at any level, also for a text of ASCII only, and nothing runs before the refusal.
#[test]
fn json_parse_with_charset_ebcdic_uxj029() {
    let data = "01 T.\n   05 A PIC X(3).\n01 D PIC X(40) VALUE '{\"T\":{\"A\":\"x\"}}'.";
    let source = program("CHARSET\"EBCDIC\"", "", data, "DISPLAY 'BEFORE'\nJSON PARSE D INTO T");
    let results = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap().parse_string(&source);
    assert!(results.valid, "{:?}", results.errors);
    for level in ["UXJ029=refuse", "UXJ029=measured", "UXJ029=unguaranteed"] {
        let mut rules = (*Rules::of(MF)).clone();
        rules.unspecified = policy(level);
        let model = cobaltite_semantics::analyze(results.tree.as_ref().unwrap(), Options { rules: std::sync::Arc::new(rules), ..Options::of(MF) });
        let errors = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map(|p| p[0].to_string()).unwrap_err();
        assert!(errors.len() == 1 && errors[0].text.starts_with("not supported: XML and JSON with CHARSET\"EBCDIC\""), "{level}: {errors:?}");
    }
}
