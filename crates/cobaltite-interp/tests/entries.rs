//! [MF] The ENTRY statement of Micro Focus (HRLHLHPDF902, HRPGRHPROG03 of Visual COBOL 11.0), and
//! what `cobaltite test` needs for the Micro Focus Unit Testing Framework: calls of entry points by
//! the runner, and the unit test routines (GUID-D6AC86CD). All of it is from the manuals, not
//! compared with a compiler.

use cobaltite_interp::{run, run_entries, Came, Called, Failure, World};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::{Dialect, Options, Rules};

fn lowered_in(source: &str, dialect: Dialect) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    lowered_as(source, dialect, SourceFormat::FREE)
}

fn lowered_as(source: &str, dialect: Dialect, format: SourceFormat) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    lowered_by(source, dialect, format, cobaltite_ir::lower_debugging)
}

type Lower = fn(&cobaltite_semantics::Model, cobaltite_ir::Options, bool) -> Result<Vec<cobaltite_ir::Program>, Vec<cobaltite_ir::Error>>;

fn lowered_by(source: &str, dialect: Dialect, format: SourceFormat, lower: Lower) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    let parser = CobolParser::new(ParserConfig { format, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: Rules::of(dialect), ..Options::of(dialect) });
    lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }, true).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

fn lowered(source: &str) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    lowered_in(source, Dialect::MicroFocus)
}

/// What the programs show, or how they fail.
fn shown(source: &str) -> String {
    let mut out = Vec::new();
    match run(&lowered(source).unwrap(), &mut out, &mut Vec::new()) {
        Err(Failure::Program { text, .. }) => out.extend(text.bytes()),
        other => other.map(|_| ()).unwrap(),
    }
    String::from_utf8(out).unwrap()
}

#[track_caller]
fn refused(source: &str, expected: &str) {
    let errors = lowered(source).map(|p| p[0].to_string()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains(expected)), "{errors:?}");
}

/// As the runner calls them: what is shown, and what came of the calls.
fn called(source: &str, entries: &[&str]) -> (String, Called) {
    let programs = lowered_by(source, Dialect::MicroFocus, SourceFormat::FREE, cobaltite_ir::lower_suite).unwrap();
    let mut out = Vec::new();
    let called = {
        let world = World { input: &mut std::io::empty(), out: &mut out, errors: &mut Vec::new(), now: &cobaltite_interp::now, switches: Vec::new(), arguments: Vec::new(), debugging: false, mcs: None, described: None, terminal: None };
        run_entries(&programs, world, entries)
    };
    (String::from_utf8(out).unwrap(), called)
}

fn failure(called: &Called) -> String {
    match &called.failure {
        Some(Failure::Program { text, .. }) => text.clone(),
        other => panic!("{other:?}"),
    }
}

/// A program whose main entry point does nothing, then the procedure.
fn suite(data: &str, procedure: &str) -> String {
    format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. SUITE.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n    GOBACK.\n{procedure}\nEND PROGRAM SUITE.\n")
}

/// HRLHLHPDF902: a CALL of the name of an entry point goes on at the next executable statement
/// after the ENTRY statement; HRPGRHPROG03: only after the program itself was called.
#[test]
fn calls_of_entry_points() {
    let caller = "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nPROCEDURE DIVISION.\n    CALL \"P\"\n    CALL \"E1\"\n    CALL \"E2\"\n    CALL \"E1\"\n    STOP RUN.\nEND PROGRAM MAIN.\n";
    let p = "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC 9 VALUE 0.\nPROCEDURE DIVISION.\n    DISPLAY \"P\"\n    GOBACK.\n\
             ENTRY \"E1\".\n    ADD 1 TO N\n    DISPLAY \"E1 \" N\n    GOBACK.\nENTRY \"E2\".\n    DISPLAY \"E2\"\n    GOBACK.\nEND PROGRAM P.\n";
    assert_eq!(shown(&format!("{caller}{p}")), "P\nE1 1\nE2\nE1 2\n");
    // Before the program itself was called, and again after a CANCEL.
    let before = "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nPROCEDURE DIVISION.\n    CALL \"E1\"\n    STOP RUN.\nEND PROGRAM MAIN.\n";
    assert!(shown(&format!("{before}{p}")).contains("CALL of the entry point E1 before P itself was called, which an entry point can only be after (HRPGRHPROG03)"));
    let cancelled = "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nPROCEDURE DIVISION.\n    CALL \"P\"\n    CANCEL \"P\"\n    CALL \"E1\"\n    STOP RUN.\nEND PROGRAM MAIN.\n";
    assert_eq!(shown(&format!("{cancelled}{p}")), "P\nCALL of the entry point E1 before P itself was called, which an entry point can only be after (HRPGRHPROG03)");
}

/// MAPNAME (HRCDRHCDIR8X) changes the names of ENTRY in the outermost programs as those of CALL with
/// a literal: cut to 8 characters, each hyphen 0.
#[test]
fn entry_names_with_mapname() {
    let lines = |text: &str| text.lines().map(|l| format!("       {l}\n")).collect::<String>();
    let source = "      $SET MAPNAME\n".to_string()
        + &lines("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\n    CALL \"P\"\n    CALL \"ENTRY0PO\"\n    STOP RUN.\nEND PROGRAM T.\n\
                    IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\n    GOBACK.\nENTRY \"ENTRY-POINT-ONE\".\n    DISPLAY \"ONE\"\n    GOBACK.\nEND PROGRAM P.");
    let mut out = Vec::new();
    run(&lowered_as(&source, Dialect::MicroFocus, SourceFormat::FIXED).unwrap(), &mut out, &mut Vec::new()).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "ONE\n");
}

/// HRLHLHPDF902 does not tell what happens when control reaches the ENTRY statement from the
/// statement before it, nor do the other pages which were read: that is refused when it happens.
#[test]
fn falling_into_an_entry_point() {
    let p = "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\n    DISPLAY \"P\"\nENTRY \"E1\".\n    DISPLAY \"E1\"\n    STOP RUN.\nEND PROGRAM P.\n";
    assert_eq!(shown(p), "P\nnot supported: control reaches ENTRY E1 from the statement before it, which none of the pages which were read tells of (HRLHLHPDF902, HRPGRHPROG03)");
}

/// HRLHLHPDF902, HRPGRHPROG03: no ENTRY in a program which is in another; names are cut to 127
/// bytes; and what is not executed yet.
#[test]
fn entry_statements_which_are_refused() {
    let nested = "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\n    GOBACK.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. Q.\nPROCEDURE DIVISION.\n    GOBACK.\nENTRY \"E1\".\n    GOBACK.\nEND PROGRAM Q.\nEND PROGRAM P.\n";
    refused(nested, "ENTRY in a program which is in another program, which the ENTRY statement does not allow (HRLHLHPDF902)");
    let long = "E".repeat(128);
    refused(&suite("", &format!("ENTRY \"{long}\".\n    GOBACK.")), "a name of more than 127 bytes, which is cut to 127 bytes (HRPGRHPROG03)");
    assert!(lowered(&suite("", &format!("ENTRY \"{}\".\n    GOBACK.", "E".repeat(127)))).is_ok());
    refused(&suite("01 A PIC X.", "ENTRY \"E1\" USING A.\n    GOBACK."), "not supported: ENTRY with a calling convention, USING, or RETURNING");
    refused(&suite("", "ENTRY \"E1\".\n    GOBACK.\nENTRY \"E1\".\n    GOBACK."), "ENTRY E1 twice in the program");
}

/// The names of the templates: a level-78 constant of mfunit.cpy joined to a literal (GUID-E6B7EBE0,
/// the concatenation expression of HRLHLHCLANU014F006).
#[test]
fn entry_names_of_constants() {
    let (out, c) = called(&suite("78 MFU-TC-PREFIX VALUE \"MFUT_\".", "ENTRY MFU-TC-PREFIX & \"ONE\".\n    DISPLAY \"ONE\"\n    GOBACK."), &["MFUT_ONE"]);
    assert_eq!((out.as_str(), c.came, c.failure.is_none()), ("ONE\n", vec![Came::Back(0), Came::Back(0)], true));
}

/// What the runner does: the program, and then its entry points, set-up, test case and teardown
/// (GUID-E6B7EBE0). WORKING-STORAGE stays as the calls before left it, and so does RETURN-CODE, which
/// is set to zero only when the program first starts (HRLHLHCLANU020): the teardown gives the 3 of
/// the test case.
#[test]
fn entry_points_called_by_the_runner() {
    let source = suite(
        "01 N PIC 9 VALUE 0.",
        "ENTRY \"MFUS_A\".\n    MOVE 5 TO N\n    GOBACK.\nENTRY \"MFUT_A\".\n    DISPLAY N\n    MOVE 3 TO RETURN-CODE\n    GOBACK.\nENTRY \"MFUE_A\".\n    DISPLAY \"END\"\n    GOBACK.",
    );
    let (out, c) = called(&source, &["MFUS_A", "MFUT_A", "MFUE_A"]);
    assert_eq!(out, "5\nEND\n");
    assert_eq!(c.came, vec![Came::Back(0), Came::Back(0), Came::Back(3), Came::Back(3)]);
    assert!(c.failure.is_none() && c.asserted.is_empty());
    // STOP RUN ends the run, and nothing more is called.
    let (out, c) = called(&suite("", "ENTRY \"MFUT_A\".\n    MOVE 2 TO RETURN-CODE\n    STOP RUN.\nENTRY \"MFUE_A\".\n    DISPLAY \"END\"\n    GOBACK."), &["MFUT_A", "MFUE_A"]);
    assert_eq!((out.as_str(), c.came), ("", vec![Came::Back(0), Came::Stopped(2)]));
    // What fails ends it too.
    let (_, c) = called(&suite("", "ENTRY \"MFUT_A\".\n    GOBACK."), &["MFUT_B"]);
    assert_eq!(failure(&c), "SUITE has no entry point MFUT_B");
}

/// MFU_ASSERT_FAIL (GUID-4F11D926) and MFUFMSG (GUID-7412461D): the message by reference and its
/// length by value; MFU_ASSERT_FAIL_Z (GUID-E42A30E9) and MFUFMSGZ (GUID-655B7E7E): a message which
/// ends with a null. The calls are those of the examples of the pages.
#[test]
fn unit_test_routines() {
    let source = suite(
        "01 MSG PIC X(10) VALUE \"Too short.\".\n01 LEN BINARY-LONG VALUE 3.",
        "ENTRY \"MFUT_A\".\n\
         call \"MFU_ASSERT_FAIL\" using\n    by reference \"Condition 4 has failed.\"\n    by value 23\nend-call\n\
         call \"MFU_ASSERT_FAIL_Z\" using\n    by reference z\"Condition 6 has failed.\"\nend-call\n\
         CALL \"MFUFMSG\" USING BY REFERENCE MSG BY VALUE LEN\n\
         CALL \"MFUFMSGZ\" USING BY REFERENCE z\"Z\"\n    GOBACK.",
    );
    let (_, c) = called(&source, &["MFUT_A"]);
    assert!(c.failure.is_none(), "{:?}", c.failure);
    let asserted: Vec<(usize, String)> = c.asserted.into_iter().map(|(i, m)| (i, String::from_utf8(m).unwrap())).collect();
    let expected = ["Condition 4 has failed.", "Condition 6 has failed.", "Too", "Z"];
    assert_eq!(asserted, expected.map(|m| (1, m.to_string())));
}

/// What the routines cannot do with what they are given, and what `cobaltite test` does not do.
#[test]
fn unit_test_routines_refused() {
    let fails = |data: &str, call: &str| failure(&called(&suite(data, &format!("ENTRY \"MFUT_A\".\n    {call}\n    GOBACK.")), &["MFUT_A"]).1);
    assert_eq!(fails("01 MSG PIC X(4).", "CALL \"MFU_ASSERT_FAIL\" USING BY REFERENCE MSG BY VALUE 5"), "CALL \"MFU_ASSERT_FAIL\": the length 5 is more than the 4 bytes of MSG");
    assert_eq!(fails("01 MSG PIC X(4).", "CALL \"MFU_ASSERT_FAIL_Z\" USING BY REFERENCE MSG"), "CALL \"MFU_ASSERT_FAIL_Z\": MSG has no null, which ends the message");
    assert_eq!(fails("01 MSG PIC X(4).", "CALL \"MFU_ASSERT_FAIL\" USING BY REFERENCE MSG"), "CALL \"MFU_ASSERT_FAIL\" needs 2 arguments, not 1");
    assert!(fails("01 F PIC X(8).", "CALL \"MFU_GET_FILE\" USING BY REFERENCE F").starts_with("not supported: CALL \"MFU_GET_FILE\", which loads a file for data-driven tests"));
    // Outside a test case which the runner calls (GUID-D6AC86CD).
    let alone = "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\n    CALL \"MFU_ASSERT_FAIL_Z\" USING BY REFERENCE z\"X\"\n    STOP RUN.\nEND PROGRAM P.\n";
    assert_eq!(shown(alone), "not supported: CALL \"MFU_ASSERT_FAIL_Z\" outside `cobaltite test`, as the pages tell only what it does in a test case which the Micro Focus Unit Testing Framework runs (GUID-D6AC86CD)");
}

/// PROGRAM-ID and ENTRY with a literal with a prefix (HRLHLHPDFX02, HRLHLHPDF902, HRLHLHCLANU014F001): what is no name is refused,
/// `Z"E1"` is the name E1, and with CASE (HRCDRHCDIR1R) the name keeps its upper and lower case.
#[test]
fn names_in_literals_with_a_prefix_hrlhlhpdfx02_hrlhlhpdf902() {
    let named = |name: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nPROCEDURE DIVISION.\n    DISPLAY \"S\"\n    GOBACK.\nEND PROGRAM {name}.\n");
    refused(&named("x\"00\""), "PROGRAM-ID x\"00\": the literal has no character of a name (HRLHLHPDFX02)");
    refused(&named("c\"SUB\\n\""), "PROGRAM-ID c\"SUB\\n\": a name cannot have the character X\"0A\" (HRLHLHPDFX02)");
    refused(&suite("", "ENTRY x\"2000\".\n    GOBACK."), "ENTRY x\"2000\": the literal has no character of a name (HRLHLHPDF902, HRLHLHPDFX02)");
    refused(&suite("", "ENTRY \"E1\".\n    GOBACK.\nENTRY z\"E1\".\n    GOBACK."), "ENTRY E1 twice in the program");
    let calls = |name: &str| format!("$SET CASE\nIDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nPROCEDURE DIVISION.\n    CALL \"{name}\" ON EXCEPTION DISPLAY \"none\" END-CALL\n    STOP RUN.\nEND PROGRAM MAIN.\n");
    for sub in ["c\"Sub\"", "z\"Sub\"", "x\"537562\""] {
        assert_eq!(shown(&(calls("Sub") + &named(sub))), "S\n", "{sub}");
        assert_eq!(shown(&(calls("SUB") + &named(sub))), "none\n", "{sub}");
    }
}
