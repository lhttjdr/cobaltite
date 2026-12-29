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
    // USING an item of WORKING-STORAGE is a copy (HRLHLHPDF902); RETURNING is only in format 2.
    assert!(lowered(&suite("01 A PIC X.", "ENTRY \"E1\" USING A.\n    GOBACK.")).is_ok());
    refused(&suite("01 A PIC X.\n01 B PIC X.", "ENTRY \"E1\" USING A RETURNING B.\n    GOBACK."), "ENTRY with RETURNING, which only format 2 of call prototypes has (HRLHLHPDF902)");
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

/// What `main` and `S` show with `point` accepted, and the codes of the warnings. `S` has `linkage` and shows it by `procedure`.
fn accepted(point: &str, main: &str, linkage: &str, using: &str, procedure: &str) -> (String, Vec<String>) {
    accepted_with(point, main, "", &format!("LINKAGE SECTION.\n{linkage}"), using, procedure)
}

/// The same, where `S` has these sections, and before them `environment`.
fn accepted_with(point: &str, main: &str, environment: &str, sections: &str, using: &str, procedure: &str) -> (String, Vec<String>) {
    let source = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC X(3) VALUE \"abc\".\n01 Y PIC X(3) VALUE \"123\".\nPROCEDURE DIVISION.\n    {main}\n    GOBACK.\nEND PROGRAM MAIN.\n\
         IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\n{environment}DATA DIVISION.\n{sections}\nPROCEDURE DIVISION USING {using}.\n    {procedure}\n    GOBACK.\nEND PROGRAM S.\n"
    );
    let results = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap().parse_string(&source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let mut rules = (*Rules::of(Dialect::MicroFocus)).clone();
    rules.unspecified.take(&format!("{point}=unguaranteed")).unwrap();
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: rules.into(), ..Options::of(Dialect::MicroFocus) });
    let programs = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).unwrap_or_else(|e| panic!("{:?}\n{source}", e.iter().map(|e| &e.text).collect::<Vec<_>>()));
    let mut out = Vec::new();
    run(&programs, &mut out, &mut Vec::new()).unwrap_or_else(|_| panic!("{source}"));
    // The point is decided at the CALL, while the program runs.
    let codes = cobaltite_interp::reached().reached.into_iter().map(|r| r.notice.code).collect();
    (String::from_utf8(out).unwrap(), codes)
}

/// HRLHLHDPF602: a name can be in the header twice, and no page tells which argument it has then (UCA066). Accepted, it has the last
/// one, as for IBM (Enterprise COBOL 6.4 Language Reference, p. 261), and a change goes there. calls-900.
#[test]
fn a_parameter_named_twice_has_the_last_argument_where_it_is_accepted_hrlhlhdpf602() {
    let (out, codes) = accepted("UCA066", "CALL \"S\" USING X Y\n    DISPLAY X Y", "01 A PIC X(3).", "A A", "DISPLAY A\n    MOVE \"new\" TO A");
    assert_eq!((out.as_str(), codes), ("123\nabcnew\n", vec!["UCA066".to_string()]));
    // The same storage twice leaves nothing open, and gives no warning.
    let (out, codes) = accepted("UCA066", "CALL \"S\" USING X X\n    DISPLAY X", "01 A PIC X(3).", "A A", "DISPLAY A\n    MOVE \"new\" TO A");
    assert_eq!((out.as_str(), codes), ("abc\nnew\n", Vec::new()));
}

/// HRLHLHDPF602: an item can be in the header beside the one it redefines, and no page tells whether they are then one storage
/// (UCA067). Accepted, each has its own argument, and a change of one is not seen in the other. calls-934.
#[test]
fn a_parameter_beside_the_one_it_redefines_has_its_own_argument_where_it_is_accepted_hrlhlhdpf602() {
    let (out, codes) = accepted("UCA067", "CALL \"S\" USING X Y\n    DISPLAY X Y", "01 A PIC X(3).\n01 B REDEFINES A PIC X(3).", "A B", "DISPLAY A B\n    MOVE \"xyz\" TO A\n    DISPLAY A B");
    assert_eq!((out.as_str(), codes), ("abc123\nxyz123\nxyz123\n", vec!["UCA067".to_string()]));
}

/// HRLHLHPDFB02: the records of a file are one storage, and parameters there are copies (HRLHLHDPF602). So two of them as parameters are
/// one storage for two arguments (UCA067). Accepted, it has the argument which is moved last. calls-1046.
#[test]
fn records_of_one_area_have_the_last_argument_where_it_is_accepted_hrlhlhdpf602_hrlhlhpdfb02() {
    let environment = "ENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO \"f.dat\".\n";
    let (out, codes) = accepted_with("UCA067", "CALL \"S\" USING X Y", environment, "FILE SECTION.\nFD F.\n01 R1 PIC X(3).\n01 R2 PIC X(3).", "R1 R2", "DISPLAY R1 R2");
    assert_eq!((out.as_str(), codes), ("123123\n", vec!["UCA067".to_string()]));
    let (out, codes) = accepted_with("UCA067", "CALL \"S\" USING X X", environment, "FILE SECTION.\nFD F.\n01 R1 PIC X(3).\n01 R2 PIC X(3).", "R1 R2", "DISPLAY R1 R2");
    assert_eq!((out.as_str(), codes), ("abcabc\n", Vec::new()));
}

/// What stays refused of names after USING, before anything runs: twice in a method (HRLHLHDPF602), also of
/// IBM (Enterprise COBOL 6.4 Language Reference, p. 261), and by the rules of RM/COBOL, more than 62 (HRLHLHDPF602, HRLHLHPDF902); and ENTRY with an item of a lower level, one after RETURNING of the header,
/// one outside the program's storage for parameters, or in a program for CICS (HRLHLHPDF902).
#[test]
fn names_after_using_which_are_refused_hrlhlhdpf602_hrlhlhpdf902() {
    let program = |linkage: &str, using: &str, procedure: &str| {
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nLINKAGE SECTION.\n{linkage}\nPROCEDURE DIVISION{using}.\n    DISPLAY \"NOT HERE\"\n    GOBACK.\n{procedure}\nEND PROGRAM S.\n")
    };
    let method = "IDENTIFICATION DIVISION.\nCLASS-ID. C.\nOBJECT.\nMETHOD-ID. \"m\".\nLINKAGE SECTION.\n01 A PIC X.\nPROCEDURE DIVISION USING A A.\n    EXIT METHOD.\nEND METHOD \"m\".\nEND OBJECT.\nEND CLASS C.\n";
    refused(method, "not supported: A more than once after USING of a method, which is only executed for programs");
    let of_class = "IDENTIFICATION DIVISION.\nCLASS-ID. C INHERITS Base.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY. CLASS Base IS \"java.lang.Object\".\nIDENTIFICATION DIVISION.\nOBJECT.\nPROCEDURE DIVISION.\n\
        IDENTIFICATION DIVISION.\nMETHOD-ID. \"m\".\nDATA DIVISION.\nLINKAGE SECTION.\n01 A PIC S9(9) BINARY.\nPROCEDURE DIVISION USING BY VALUE A A.\n    EXIT METHOD.\nEND METHOD \"m\".\nEND OBJECT.\nEND CLASS C.\n";
    let errors = lowered_in(of_class, Dialect::Ibm).map(|p| p[0].to_string()).unwrap_err();
    assert!(errors.iter().any(|e| e == "not supported: A more than once after USING of a method, which is only executed for programs"), "{errors:?}");
    // A function is not executed at all, whatever is after its USING. CALLS-929.
    let function = "IDENTIFICATION DIVISION.\nFUNCTION-ID. F.\nDATA DIVISION.\nLINKAGE SECTION.\n01 A PIC S9(9) BINARY.\n01 R PIC S9(9) BINARY.\nPROCEDURE DIVISION USING A A RETURNING R.\n    MOVE A TO R\n    GOBACK.\nEND FUNCTION F.\n";
    for source in [function.to_string(), function.replace("USING A A", "USING A")] {
        let errors = lowered_in(&source, Dialect::Ibm).map(|p| p[0].to_string()).unwrap_err();
        assert_eq!(errors, ["not supported: F is not a program"]);
    }
    let twice = program("01 A PIC X.", " USING A A", "");
    let beside = program("01 A PIC X.\n01 B REDEFINES A PIC 9.", " USING A B", "");
    for (source, expected) in [(&twice, "not supported: A more than once after USING by the rules of RM"), (&beside, "not supported: B beside A, which has the same storage, after USING by the rules of RM")] {
        let errors = lowered_in(source, Dialect::Rm).map(|p| p[0].to_string()).unwrap_err();
        assert!(errors.iter().any(|e| e.starts_with(expected)), "{errors:?}");
        // No program of Fujitsu is executed.
        let errors = lowered_in(source, Dialect::Fujitsu).map(|p| p[0].to_string()).unwrap_err();
        assert!(errors.len() == 1 && errors[0].starts_with("it is not known how FUJITSU executes programs: "), "{errors:?}");
    }
    let items = |n: usize| (1..=n).map(|i| format!("01 A{i} PIC X.\n")).collect::<String>();
    let names = |n: usize| (1..=n).map(|i| format!(" A{i}")).collect::<String>();
    let too_many = "63 names after USING, of which there can be at most 62 (HRLHLHDPF602, HRLHLHPDF902)";
    assert!(lowered(&program(&items(62), &format!(" USING{}", names(62)), "")).is_ok());
    refused(&program(&items(63), &format!(" USING{}", names(63)), ""), too_many);
    let entry = |using: &str| format!("ENTRY \"E\" USING{using}.\n    GOBACK.");
    assert!(lowered(&program(&items(62), "", &entry(&names(62)))).is_ok());
    refused(&program(&items(63), "", &entry(&names(63))), too_many);
    refused(&program("01 G.\n   05 A PIC X.", "", &entry(" A")), "the parameter A must have level 01 or 77 (HRLHLHPDF902)");
    refused(&program("01 A PIC X.\n01 R PIC X.", " USING A RETURNING R", &entry(" R")), "not supported: R after USING of ENTRY, which is after RETURNING of the header");
    let cics = program("01 DFHCOMMAREA PIC X.\n01 A PIC X.", "", &entry(" A")).replace("    DISPLAY", "    EXEC CICS RETURN END-EXEC\n    DISPLAY");
    refused(&cics, "not supported: ENTRY with a calling convention or USING in a program for CICS or IMS");
    let twice = program("01 DFHCOMMAREA PIC X.\n01 A PIC X.", " USING DFHCOMMAREA A A", "").replace("    DISPLAY", "    EXEC CICS RETURN END-EXEC\n    DISPLAY");
    refused(&twice, "not supported: a name more than once after USING, or beside the item which it redefines, in a program for CICS");
    // The translator puts DFHCOMMAREA before the names of the header, also where that names only an item which redefines it
    // (CICS TS 5.3 Application Programming Guide SC34-7401-00, p. 89). With DFHCOMMAREA, or without USING, it is one parameter.
    for dialect in [Dialect::Ibm, Dialect::MicroFocus] {
        let using = |using: &str| program("01 DFHCOMMAREA PIC X.\n01 A REDEFINES DFHCOMMAREA PIC X.", using, "").replace("    DISPLAY", "    EXEC CICS RETURN END-EXEC\n    DISPLAY");
        let errors = lowered_in(&using(" USING A"), dialect).map(|p| p[0].to_string()).unwrap_err();
        let expected = "not supported: a name more than once after USING, or beside the item which it redefines, in a program for CICS";
        assert!(errors.iter().any(|e| e == expected), "{errors:?}");
        for valid in [" USING DFHCOMMAREA", ""] {
            assert!(lowered_in(&using(valid), dialect).is_ok(), "{valid}");
        }
    }
}
