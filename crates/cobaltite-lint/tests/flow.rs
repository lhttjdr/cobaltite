//! Tests of the flow rules of the linter (docs/using/lint.md).

mod common;
use common::*;
use cobaltite_lint::*;
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::{analyze, Options};

/// The messages of the findings of `rule` in a program in free form.
fn messages(source: &str, rule: &str) -> Vec<String> {
    let results = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap().parse_string(source);
    let tree = results.tree.unwrap();
    let model = analyze(&tree, Options::default());
    let found = model_rules(&model, &Settings::default(), &mut Suppressions::of(&tree, &model));
    found.into_iter().filter(|f| f.rule == rule).map(|f| f.text).collect()
}

/// `lint.flow.alter`: ANSI X3.23-1985 lists ALTER among the obsolete elements (Appendix C), and
/// ISO/IEC 1989:2002 has none; GnuCOBOL 3.2 says the same in config/cobol85.conf
/// (`alter-statement: obsolete`) and config/cobol2002.conf (`unconformable`). `lint.flow.go-to` is
/// style, and off unless the settings turn it on.
#[test]
fn alter_and_go_to() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nP0.\n    ALTER P1 TO PROCEED TO P2.\n    GO TO P1.\nP1.\n    GO TO.\nP2.\n    STOP RUN.\n";
    let ours = |found: Vec<(i32, &'static str, Severity)>| found.into_iter().filter(|f| [ALTER, GO_TO].contains(&f.1)).collect::<Vec<_>>();
    assert_eq!(ours(lint(source)), [(5, ALTER, Severity::Warning)]);
    assert_eq!(ours(lint_with(source, &[(GO_TO, "info")])), [(5, ALTER, Severity::Warning), (6, GO_TO, Severity::Info), (8, GO_TO, Severity::Info)]);
    assert_eq!(ours(lint_with(source, &[(ALTER, "off")])), []);
}


/// `lint.flow.fall-through`: a paragraph which a PERFORM which can run performs, and from whose end
/// control can go on to the next one. A PERFORM of one paragraph alone returns at its end; that P1
/// falls into P2 inside PERFORM P1 THRU P2 is what the PERFORM asks for.
#[test]
fn fall_through() {
    let ours = |source: &str| lint(source).into_iter().filter(|f| f.1 == FALL_THROUGH).map(|f| (f.0, f.2)).collect::<Vec<_>>();
    let range = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nMAIN.\n    PERFORM P1 THRU P2.\n    STOP RUN.\nP1.\n    DISPLAY 'P1'.\nP2.\n    DISPLAY 'P2'.\n    EXIT.\n";
    assert_eq!(ours(range), []);
    // Performed alone too, or reached from the main line as well: out of the range only the latter falls through.
    assert_eq!(ours(&range.replace("    STOP RUN.", "    PERFORM P1. STOP RUN.")), []);
    let both = format!("{}P3.\n    STOP RUN.\n", range.replace("    STOP RUN.\n", ""));
    assert_eq!(ours(&both), [(6, Severity::Info), (8, Severity::Info)]);
    // The last paragraph of the range, which falls into the next one from the main line only.
    let exits = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nMAIN.\n    PERFORM P1 THRU P1-EXIT.\n    GO TO P1-EXIT.\nP1.\n    DISPLAY 'P1'.\nP1-EXIT.\n    EXIT.\nP2.\n    STOP RUN.\n";
    assert_eq!(ours(exits), [(9, Severity::Info)]);
    let alone = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nMAIN.\n    PERFORM P2.\n    STOP RUN.\nP1.\n    DISPLAY 'P1'.\nP2.\n    DISPLAY 'P2'.\n    EXIT.\n";
    assert_eq!(ours(alone), []);
    // Main line after PERFORM P1 falls into P1, which is also performed: its end goes on to P2.
    let mainline = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nMAIN.\n    PERFORM P1.\nP1.\n    DISPLAY 'P1'.\nP2.\n    DISPLAY 'P2'.\n    EXIT.\n";
    assert_eq!(ours(mainline), [(6, Severity::Info)]);
    // The end of the procedure of XML PARSE goes back for the next event, not on to P2 (Enterprise COBOL 6.4 Language Reference
    // SC27-8713-03, pp. 491, 493); what goes on inside a range of XML PARSE is asked for, as in that of PERFORM.
    let xml = |procedure: &str| ours(&range.replace("PROCEDURE DIVISION.", "DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC X(9) VALUE '<a/>'.\nPROCEDURE DIVISION.").replace("PERFORM P1 THRU P2", &format!("XML PARSE X PROCESSING PROCEDURE {procedure}")));
    assert_eq!(xml("P1"), []);
    assert_eq!(xml("P1 THRU P2"), []);
    assert_eq!(lint_with(range, &[(FALL_THROUGH, "off")]).into_iter().filter(|f| f.1 == FALL_THROUGH).count(), 0);
    // FML-106: the last paragraph has no next one.
    let last = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nMAIN.\n    PERFORM P1.\nP1.\n    DISPLAY 'P1'.\n";
    assert_eq!(messages(last, FALL_THROUGH), ["paragraph P1 is performed, and also falls through to the end of the program"]);
    assert_eq!(messages(mainline, FALL_THROUGH), ["paragraph P1 is performed, and also falls through to the next one"]);
    assert_eq!(lint_with(mainline, &[(FALL_THROUGH, "off")]).into_iter().filter(|f| f.1 == FALL_THROUGH).count(), 0);
}


/// `lint.flow.go-to-out-of-range`: a GO TO from a paragraph inside the range of a PERFORM which
/// can run, to a procedure outside the range. Inside the range, or outside any PERFORM, is fine.
#[test]
fn go_to_out_of_range() {
    let ours = |source: &str| {
        lint(source).into_iter().filter(|f| f.1 == GO_TO_OUT_OF_RANGE).map(|f| (f.0, f.2)).collect::<Vec<_>>()
    };
    let out = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nMAIN.\n    PERFORM P1 THRU P2.\n    STOP RUN.\nP1.\n    GO TO P3.\nP2.\n    EXIT.\nP3.\n    EXIT.\n";
    assert_eq!(ours(out), [(8, Severity::Warning)]);
    let inside = out.replace("GO TO P3.", "GO TO P2.").replace("P2.\n    EXIT.", "P2.\n    EXIT.");
    assert_eq!(ours(&inside), []);
    let mainline = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nMAIN.\n    PERFORM P1.\n    GO TO P2.\nP1.\n    EXIT.\nP2.\n    EXIT.\n";
    assert_eq!(ours(mainline), []);
    let depending = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC 9.\nPROCEDURE DIVISION.\nMAIN.\n    PERFORM P1 THRU P2.\n    STOP RUN.\nP1.\n    GO TO P2 P3 DEPENDING ON X.\nP2.\n    EXIT.\nP3.\n    EXIT.\n";
    assert_eq!(ours(depending), [(11, Severity::Warning)]);
    assert_eq!(ours(&out.replace("    GO TO P3.", "    GO TO P3. *> cobaltite-lint: allow lint.flow.go-to-out-of-range")), []);
}


/// `lint.flow.repeated-when`: a WHEN of an EVALUATE which repeats the values of an earlier WHEN of
/// the same statement, which is chosen first. Comparing literals which differ only in case, or
/// WHENs which call a function, is not reported.
#[test]
fn repeated_when() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC 9.\n01 B PIC X.\nPROCEDURE DIVISION.\n    EVALUATE A\n        WHEN 1 DISPLAY 'A'\n        WHEN 1 DISPLAY 'B'\n        WHEN OTHER DISPLAY 'C'\n    END-EVALUATE.\n    EVALUATE A ALSO A\n        WHEN 1 ALSO 2 DISPLAY 'A'\n        WHEN 1 ALSO 2 DISPLAY 'B'\n        WHEN OTHER DISPLAY 'C'\n    END-EVALUATE.\n    EVALUATE TRUE\n        WHEN A = 1 DISPLAY 'X'\n        WHEN a = 1 DISPLAY 'Y'\n        WHEN OTHER DISPLAY 'Z'\n    END-EVALUATE.\n    EVALUATE A\n        WHEN 1 DISPLAY 'P'\n        WHEN 2 DISPLAY 'Q'\n        WHEN OTHER DISPLAY 'R'\n    END-EVALUATE.\n    EVALUATE B\n        WHEN 'a' DISPLAY 'a'\n        WHEN 'A' DISPLAY 'A'\n        WHEN OTHER DISPLAY 'C'\n    END-EVALUATE.\n    EVALUATE A\n        WHEN FUNCTION RANDOM > 0.5 DISPLAY 'A'\n        WHEN FUNCTION RANDOM > 0.5 DISPLAY 'B'\n        WHEN OTHER DISPLAY 'C'\n    END-EVALUATE.\n    STOP RUN.\n";
    let ours = |found: Vec<(i32, &'static str, Severity)>| found.into_iter().filter(|f| f.1 == REPEATED_WHEN).map(|f| (f.0, f.2)).collect::<Vec<_>>();
    assert_eq!(ours(lint(source)), [(10, Severity::Warning), (15, Severity::Warning), (20, Severity::Warning)]);
    assert_eq!(ours(lint_with(source, &[(REPEATED_WHEN, "off")])), []);
    let quiet = source.replace("        WHEN 1 DISPLAY 'B'", "        WHEN 1 DISPLAY 'B' *> cobaltite-lint: allow FLW006");
    assert_eq!(ours(lint(&quiet)), [(15, Severity::Warning), (20, Severity::Warning)]);
}

/// FML-043 and FML-044: literals which differ in their spaces, and a name and an expression, are two values; the same
/// expression with more spaces is one.
#[test]
fn repeated_when_with_spaces() {
    let evaluate = |a: &str, b: &str| {
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X(3).\n01 N PIC 9.\n01 N-1 PIC 9.\nPROCEDURE DIVISION.\n    EVALUATE A\n        WHEN {a} DISPLAY 'A'\n        WHEN {b} DISPLAY 'B'\n    END-EVALUATE.\n    STOP RUN.\n")
    };
    for (a, b) in [("'a b'", "'ab'"), ("N-1", "N - 1")] {
        assert_eq!(lines(&evaluate(a, b), REPEATED_WHEN), [0; 0], "{a} {b}");
    }
    for (a, b) in [("'a b'", "'a b'"), ("N - 1", "N  -   1"), ("n-1", "N-1"), ("1 THRU 3", "1  thru 3")] {
        assert_eq!(lines(&evaluate(a, b), REPEATED_WHEN), [11], "{a} {b}");
    }
}

/// `lint.flow.never-executed`: a paragraph and a statement which no path reaches, behind GO TO and STOP RUN.
#[test]
fn never_executed_behind_go_to_and_stop_run() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\n    DISPLAY 'a'.\n    GO TO FIN.\nNX.\n    DISPLAY 'never'.\nFIN.\n    STOP RUN.\n    DISPLAY 'b'.\n";
    assert_eq!(lines(source, "lint.flow.never-executed"), [6, 10]);
}

/// FML-093: a paragraph of a section which falls into the next one while one PERFORM executes both: the section alone, or as the
/// last one of a THRU. The end of the section, and the fall from the main line, are others.
#[test]
fn fall_through_in_a_section_which_a_perform_executes() {
    let of = |main: &str| {
        lines(&format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nMAIN-S SECTION.\nM1.\n    {main}\nA-S SECTION.\nA1.\n    DISPLAY 'A'.\nB-S SECTION.\nP1.\n    DISPLAY 'B'.\nP2.\n    DISPLAY 'C'.\nC-S SECTION.\nC1.\n    STOP RUN.\n"), FALL_THROUGH)
    };
    assert_eq!(of("PERFORM P1. PERFORM A-S THRU B-S. STOP RUN."), [0; 0]);
    assert_eq!(of("PERFORM P1. PERFORM B-S. STOP RUN."), [0; 0]);
    assert_eq!(of("PERFORM P2. PERFORM B-S. STOP RUN."), [0; 0]);
    // The main line goes through P1 and P2 too, out of the range of any PERFORM.
    assert_eq!(of("PERFORM P1. PERFORM P2. PERFORM B-S. GO TO P1."), [11, 13]);
    // Of A-S THRU P1 the end is that of P1, and its GO TO brings control to P2 in no range which has it.
    assert_eq!(of("PERFORM P2. PERFORM A-S THRU P1. GO TO P2."), [13]);
}

/// FML-044: the values of a WHEN over several lines, with sequence numbers and a comment line in it, in fixed format.
#[test]
fn repeated_when_over_lines() {
    let source = "000100 IDENTIFICATION DIVISION.\n000200 PROGRAM-ID. T.\n000300 DATA DIVISION.\n000400 WORKING-STORAGE SECTION.\n000500 01 N PIC 99 VALUE 1.\n000600 PROCEDURE DIVISION.\n000700     EVALUATE TRUE\n000800         WHEN N = 1 DISPLAY 'A'\n000900         WHEN N =\n001000*    a comment\n001100             1 DISPLAY 'B'\n001200     END-EVALUATE.\n001300     STOP RUN.\n";
    let found = lint_in(source, SourceFormat::FIXED, &[]);
    assert_eq!(found.iter().filter(|f| f.1 == REPEATED_WHEN).map(|f| f.0).collect::<Vec<_>>(), [9]);
}

/// FML-036: paragraphs and statements which only end or leave something are left out where no path reaches them, as docs/using/lint.md
/// says of FLW001; one with anything else is reported.
#[test]
fn never_executed_leaves_out_what_only_ends() {
    let of = |statement: &str| {
        let source = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nMAIN.\n    GOBACK.\n    {statement}.\nP1.\n    {statement}.\n");
        let mut found = lines(&source, "lint.flow.never-executed");
        // The paragraphs are told first.
        found.sort_unstable();
        found
    };
    for statement in ["EXIT", "GO TO MAIN", "STOP RUN", "GOBACK", "EXIT PROGRAM", "CONTINUE", "NEXT SENTENCE", "EXEC CICS RETURN END-EXEC", "EXEC CICS XCTL PROGRAM('P') END-EXEC", "EXEC CICS ABEND END-EXEC"] {
        assert_eq!(of(statement), [0; 0], "{statement}");
    }
    // With RESP or NOHANDLE such a command comes back when it fails.
    // STOP with a literal shows it and goes on.
    for statement in ["DISPLAY 'A'", "STOP 'WAIT FOR TAPE'", "STOP 1", "EXEC CICS SYNCPOINT END-EXEC", "EXEC CICS RETURN NOHANDLE END-EXEC", "EXEC CICS RETURN RESP(R) END-EXEC", "EXEC CICS XCTL PROGRAM('P') RESP(R) RESP2(S) END-EXEC", "EXEC CICS XCTL PROGRAM('P') NOHANDLE END-EXEC", "EXEC CICS ABEND NOHANDLE END-EXEC"] {
        assert_eq!(of(statement), [6, 7], "{statement}");
    }
}

/// FML-037, 124, 125: a section with RETURNING is a function (GUID-5F718DAC, GUID-7241BE36 of Enterprise Developer 9.0): it is
/// executed where a statement which can be reached uses it, and what follows it in the text is not.
#[test]
fn a_section_used_as_a_function_is_executed_guid_5f718dac_guid_7241be36() {
    let of = |statement: &str| {
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X BINARY-LONG.\n01 S PIC X(9).\nPROCEDURE DIVISION.\nMAIN SECTION.\n    {statement}\n    STOP RUN.\n\
             PLUS1 SECTION (A AS BINARY-LONG) RETURNING B AS BINARY-LONG.\n    COMPUTE B = A + 1.\nLAST-ONE SECTION.\n    DISPLAY 'L'.\n"
        );
        let mut found = lines_as("MF", &source, "lint.flow.never-executed");
        found.sort_unstable();
        found
    };
    for statement in [
        "DECLARE D1 AS BINARY-LONG = PLUS1(3)",
        "COMPUTE X = 1 + PLUS1(3)",
        "MOVE PLUS1(3) TO X",
        "DISPLAY PLUS1(PLUS1(3))",
        "ADD PLUS1(3) TO X",
        "IF PLUS1(3) = 4 DISPLAY 'Y' END-IF",
        "PERFORM UNTIL PLUS1(3) = 4 CONTINUE END-PERFORM",
        "IF X = 1 MOVE PLUS1(3) TO X END-IF",
        "PERFORM PLUS1(3) RETURNING X",
    ] {
        assert_eq!(of(statement), [13], "{statement}");
    }
    // Not used, or only where nothing goes.
    assert_eq!(of("CONTINUE"), [11, 13]);
    assert_eq!(of("GOBACK.\n    MOVE PLUS1(3) TO X"), [10, 12, 14]);
}
