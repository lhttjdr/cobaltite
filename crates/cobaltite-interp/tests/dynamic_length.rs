//! Items with DYNAMIC LENGTH are refused, with the page of each dialect: their length varies at run time,
//! from zero to their LIMIT, in storage which grows as they are given more (Enterprise COBOL 6.4 Language
//! Reference, pp. 195-196; a group which holds one is a dynamic-length group, p. 177; the DYNAMIC LENGTH
//! clause of Micro Focus, GUID-281996F7 of Visual COBOL 7.0 to 12.0; ISO/IEC 1989:2014, 13.18.19). Before
//! this they were laid out by their picture alone, `PIC X DYNAMIC LENGTH` as one byte, and executed so.
//! cobc 3.2 has no such clause: `-std=default`, `ibm`, `mf` and `cobol2014` all stop at "syntax error,
//! unexpected DYNAMIC" (measured), so GnuCOBOL refuses it as well, with the text of the standard.

use cobaltite_interp::{run, Failure};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::{Dialect, Rules};

fn source(data: &str, procedure: &str) -> String {
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\n\
         PROCEDURE DIVISION.\n{procedure}\n"
    )
}

fn lowered(dialect: Dialect, data: &str, procedure: &str) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    let source = source(data, procedure);
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    let results = parser.parse_string(&source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    // The rules of GnuCOBOL for executing programs where the dialect has none, so that the program comes to its data:
    // otherwise those of NetCOBOL and RM/COBOL are refused as a whole (FUJITSU-run.toml, RM-run.toml).
    let mut rules = (*Rules::of(dialect)).clone();
    rules.run = rules.run.or(&Rules::of(Dialect::GnuCobol).run);
    let options = cobaltite_semantics::Options { rules: rules.into(), ..cobaltite_semantics::Options::of(dialect) };
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), options);
    let options = cobaltite_ir::Options { utf8: true, coverage: false };
    cobaltite_ir::lower(&model, options).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

/// The program is refused before it runs, with all of `expected` in one of its errors.
#[track_caller]
fn refused(dialect: Dialect, data: &str, procedure: &str, expected: &[&str]) {
    let errors = match lowered(dialect, data, procedure) {
        Ok(p) => panic!("{dialect:?}: executed as\n{}", p[0]),
        Err(errors) => errors,
    };
    assert!(errors.iter().any(|t| expected.iter().all(|e| t.contains(e))), "{dialect:?} {expected:?}: {errors:?}");
}

const SHOWN: &str = "MOVE 'abc' TO D DISPLAY D.";

/// Enterprise COBOL 6.4 Language Reference, pp. 195-196: a dynamic-length elementary item, PIC X with or without
/// LIMIT, whose length varies at run time; LENGTH is optional.
#[test]
fn ibm_dynamic_length_items_are_refused_pp_195_196() {
    let reason = ["not supported: D has DYNAMIC LENGTH", "varies at run time", "Enterprise COBOL 6.4 Language Reference, pp. 195-196", "does not execute"];
    for data in ["01 D PIC X DYNAMIC LENGTH.", "01 D PIC X DYNAMIC.", "01 D PIC X DYNAMIC LENGTH LIMIT IS 5.", "01 D PIC X DYNAMIC LIMIT 100."] {
        refused(Dialect::Ibm, data, SHOWN, &reason);
    }
}

/// A group which holds a dynamic-length elementary item is a dynamic-length group (Enterprise COBOL 6.4 Language
/// Reference, p. 177; pp. 195-196), so its length is not that of its pictures either.
#[test]
fn ibm_dynamic_length_groups_are_refused_p_177() {
    let data = "01 G.\n 05 A PIC X(2).\n 05 D PIC X DYNAMIC LENGTH.\n 05 B PIC X(2).";
    refused(Dialect::Ibm, data, "MOVE 'xy' TO A DISPLAY G.", &["not supported: G, a dynamic-length group (p. 177), as D has DYNAMIC LENGTH", "pp. 195-196"]);
    // Also when the program uses only the fixed items around it.
    refused(Dialect::Ibm, data, "MOVE 'xy' TO A DISPLAY A.", &["dynamic-length group", "D has DYNAMIC LENGTH"]);
}

/// Micro Focus has the clause from Visual COBOL 7.0 (GUID-281996F7, DYNAMIC LENGTH 句, 7.0 to 12.0).
#[test]
fn micro_focus_dynamic_length_items_are_refused_guid_281996f7() {
    let reason = ["not supported: D has DYNAMIC LENGTH", "Visual COBOL 7.0 and later, GUID-281996F7"];
    for data in ["01 D PIC X DYNAMIC LENGTH.", "01 D PIC X DYNAMIC LENGTH LIMIT 10.", "01 D PIC X DYNAMIC LIMIT IS 10."] {
        refused(Dialect::MicroFocus, data, SHOWN, &reason);
    }
    let data = "01 G.\n 05 D PIC X(4) DYNAMIC.";
    refused(Dialect::MicroFocus, data, "DISPLAY G.", &["not supported: G, as D has DYNAMIC LENGTH", "GUID-281996F7"]);
}

/// The other dialects, GnuCOBOL among them, have the text of the standard (ISO/IEC 1989:2014, 13.18.19).
#[test]
fn other_dialects_refuse_dynamic_length_items_iso_2014_13_18_19() {
    for dialect in [Dialect::GnuCobol, Dialect::Iso1985] {
        refused(dialect, "01 D PIC X DYNAMIC LENGTH.", SHOWN, &["not supported: D has DYNAMIC LENGTH", "ISO/IEC 1989:2014, 13.18.19"]);
    }
}

/// The same items without the clause are executed as before, so the refusal is of DYNAMIC LENGTH alone.
#[test]
fn fixed_items_are_still_executed() {
    let programs = lowered(Dialect::Ibm, "01 D PIC X(3).", SHOWN).unwrap();
    let mut out = Vec::new();
    match run(&programs, &mut out, &mut Vec::new()) {
        Ok(_) => assert_eq!(String::from_utf8_lossy(&out), "abc\n"),
        Err(Failure::Program { text, .. }) => panic!("{text}"),
        Err(e) => panic!("{e}"),
    }
}

/// PIC U with DYNAMIC LENGTH, whose LIMIT counts bytes (Enterprise COBOL 6.4 Language Reference, pp. 195-196), is
/// refused for its DYNAMIC LENGTH, with that page, not only as an item of USAGE UTF-8.
#[test]
fn ibm_pic_u_dynamic_length_items_are_refused_pp_195_196() {
    for data in ["01 D PIC U DYNAMIC LENGTH.", "01 D PIC U DYNAMIC LENGTH LIMIT 8."] {
        refused(Dialect::Ibm, data, "DISPLAY 'a'.", &["not supported: D has DYNAMIC LENGTH", "Enterprise COBOL 6.4 Language Reference, pp. 195-196"]);
    }
}

/// Hitachi COBOL2002 has dynamic-length elementary items, with the DYNAMIC LENGTH clause (言語 拡張仕様編
/// 3021-3-605-60, chapter 22; 22.5.1, p. 435).
#[test]
fn hitachi_dynamic_length_items_are_refused_3021_3_605_60_22_5_1() {
    for dialect in [Dialect::Hitachi, Dialect::Hitachi64] {
        for data in ["01 D PIC X DYNAMIC LENGTH.", "01 D PIC X DYNAMIC LENGTH LIMIT 20."] {
            refused(dialect, data, SHOWN, &["not supported: D has DYNAMIC LENGTH", "3021-3-605-60, 22.5.1, p. 435"]);
        }
    }
}
