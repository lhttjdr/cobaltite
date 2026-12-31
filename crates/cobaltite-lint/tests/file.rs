//! Tests of the file rules of the linter (docs/using/lint.md).

mod common;
use common::*;
use cobaltite_lint::*;

/// The environment and data divisions of the tests: F has `FILE STATUS IS WS-FS`, G has none.
/// The procedure division starts at line 18.
const HEAD: &str = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO 'f' FILE STATUS IS WS-FS.\n    SELECT G ASSIGN TO 'g'.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 F-REC PIC X(10).\nFD G.\n01 G-REC PIC X(10).\nWORKING-STORAGE SECTION.\n01 WS-FS PIC X(2).\n01 WS-A PIC X(10).\nPROCEDURE DIVISION.\n";

/// `lint.file.status-unchecked`: ISO/IEC FCD 1989:2001 (COBOL 2002), 9.1.13 and 12.3.4.7: the
/// I-O status is set by CLOSE, DELETE, OPEN, READ, REWRITE, START, UNLOCK and WRITE, and FILE
/// STATUS has it. A reachable test of the status before the next input-output on the file is
/// enough, also inside a paragraph which a PERFORM runs; AT END is not a test; a MOVE to an
/// item which a condition tests is one; a file without
/// FILE STATUS is not reported; nor is a statement which only names a record.
#[test]
fn status_unchecked() {
    let ours = |body: &str| {
        let source = format!("{HEAD}{body}");
        lint(&source).into_iter().filter(|f| f.1 == STATUS_UNCHECKED).map(|f| (f.0, f.2)).collect::<Vec<_>>()
    };
    // Line 18: OPEN INPUT F.
    assert_eq!(ours("    OPEN INPUT F.\n    STOP RUN.\n"), [(18, Severity::Warning)]);
    // A test in a condition, or as the subject of EVALUATE.
    assert_eq!(ours("    OPEN INPUT F.\n    IF WS-FS NOT = '00' DISPLAY 'E' END-IF.\n    STOP RUN.\n"), []);
    assert_eq!(ours("    OPEN INPUT F.\n    EVALUATE WS-FS\n        WHEN '00' CONTINUE\n        WHEN OTHER DISPLAY 'E'\n    END-EVALUATE.\n    STOP RUN.\n"), []);
    // A condition name of the status item is a test too.
    let named = HEAD.replace("01 WS-FS PIC X(2).", "01 WS-FS PIC X(2).\n    88 WS-FS-OK VALUE '00'.");
    let found = lint(&format!("{named}    OPEN INPUT F.\n    IF WS-FS-OK DISPLAY 'OK' END-IF.\n    STOP RUN.\n"));
    assert_eq!(found.into_iter().filter(|f| f.1 == STATUS_UNCHECKED).count(), 0);
    // A test only counts when control reaches it before the next input-output of the file.
    assert_eq!(ours("    OPEN INPUT F.\n    READ F INTO WS-A AT END DISPLAY 'E' END-READ.\n    STOP RUN.\n"), [(18, Severity::Warning), (19, Severity::Warning)]);
    assert_eq!(ours("    OPEN INPUT F.\n    IF WS-FS NOT = '00' DISPLAY 'E' END-IF.\n    READ F INTO WS-A AT END DISPLAY 'E' END-READ.\n    STOP RUN.\n"), [(20, Severity::Warning)]);
    // AT END is not a test of FILE STATUS.
    assert_eq!(ours("    READ F INTO WS-A AT END DISPLAY 'E' END-READ.\n    STOP RUN.\n"), [(18, Severity::Warning)]);
    assert_eq!(ours("    OPEN INPUT F.\n    MOVE WS-FS TO WS-A.\n    IF WS-A = '00' DISPLAY 'OK' END-IF.\n    STOP RUN.\n"), []);
    // A copy counts when a condition tests it, also in a common paragraph; not one which nothing tests, nor a MOVE before.
    assert_eq!(ours("    OPEN INPUT F.\n    MOVE WS-FS TO WS-A.\n    PERFORM CHECK-P.\n    STOP RUN.\nCHECK-P.\n    IF WS-A NOT = '00' DISPLAY 'E' END-IF.\n"), []);
    assert_eq!(ours("    OPEN INPUT F.\n    MOVE WS-FS TO WS-A.\n    DISPLAY WS-A.\n    STOP RUN.\n"), [(18, Severity::Warning)]);
    assert_eq!(ours("    MOVE WS-FS TO WS-A.\n    OPEN INPUT F.\n    IF WS-A = '00' DISPLAY 'OK' END-IF.\n    STOP RUN.\n"), [(19, Severity::Warning)]);
    // MOVE to a record of an FD and DISPLAY of one are not input-output; WRITE of a record is.
    assert_eq!(ours("    MOVE SPACES TO F-REC.\n    DISPLAY F-REC.\n    STOP RUN.\n"), []);
    assert_eq!(ours("    OPEN OUTPUT F.\n    IF WS-FS NOT = '00' DISPLAY 'E' END-IF.\n    WRITE F-REC.\n    STOP RUN.\n"), [(20, Severity::Warning)]);
    // A test in a paragraph which a PERFORM runs is a test which control reaches.
    assert_eq!(
        ours("    OPEN INPUT F.\n    IF WS-FS NOT = '00' DISPLAY 'E' END-IF.\n    READ F INTO WS-A AT END DISPLAY 'E' END-READ.\n    PERFORM CHECK-STATUS.\n    STOP RUN.\nCHECK-STATUS.\n    IF WS-FS NOT = '00' DISPLAY 'E' END-IF.\n    EXIT.\n"),
        []
    );
    assert_eq!(
        ours("    OPEN INPUT F.\n    IF WS-FS NOT = '00' DISPLAY 'E' END-IF.\n    READ F INTO WS-A AT END DISPLAY 'E' END-READ.\n    PERFORM P1 THRU P2.\n    STOP RUN.\nP1.\n    DISPLAY 'X'.\nP2.\n    IF WS-FS NOT = '00' DISPLAY 'E' END-IF.\n    EXIT.\n"),
        []
    );
    // A PERFORM which does not test the status does not make it tested.
    assert_eq!(
        ours("    OPEN INPUT F.\n    IF WS-FS NOT = '00' DISPLAY 'E' END-IF.\n    READ F INTO WS-A AT END DISPLAY 'E' END-READ.\n    PERFORM NO-CHECK.\n    STOP RUN.\nNO-CHECK.\n    DISPLAY 'X'.\n    EXIT.\n"),
        [(20, Severity::Warning)]
    );
    // A qualified FILE STATUS item is found by its qualifier as well.
    let qualified = HEAD.replace("FILE STATUS IS WS-FS.", "FILE STATUS IS WS-FS OF WS-GROUP.").replace("01 WS-FS PIC X(2).", "01 WS-GROUP.\n    05 WS-FS PIC X(2).");
    let count = |source: &str| lint(source).into_iter().filter(|f| f.1 == STATUS_UNCHECKED).count();
    assert_eq!(count(&format!("{qualified}    OPEN INPUT F.\n    STOP RUN.\n")), 1);
    assert_eq!(count(&format!("{qualified}    OPEN INPUT F.\n    IF WS-FS NOT = '00' DISPLAY 'E' END-IF.\n    STOP RUN.\n")), 0);
    // FML-129: the group of a `::` comes first, and a test of another item of it is none of the status.
    let colons = qualified.replace("WS-FS OF WS-GROUP.", "WS-GROUP::WS-FS.").replace("    05 WS-FS PIC X(2).", "    05 WS-FS PIC X(2).\n    05 WS-K PIC 9.");
    for (tests, found) in [("WS-FS NOT = '00'", 0), ("WS-K = 1", 1)] {
        assert_eq!(count(&format!("{colons}    OPEN INPUT F.\n    IF {tests} DISPLAY 'E' END-IF.\n    STOP RUN.\n")), found, "{tests}");
    }
    // A file without FILE STATUS is not reported.
    assert_eq!(ours("    OPEN INPUT G.\n    CLOSE G.\n    STOP RUN.\n"), []);
    // A comment turns it off, and the rule can be off.
    let source = format!("{HEAD}    OPEN INPUT F. *> cobaltite-lint: allow lint.file.status-unchecked\n    STOP RUN.\n");
    assert_eq!(lint(&source).into_iter().filter(|f| f.1 == STATUS_UNCHECKED).count(), 0);
    let source = format!("{HEAD}    OPEN INPUT F.\n    STOP RUN.\n");
    assert_eq!(lint_with(&source, &[(STATUS_UNCHECKED, "off")]).into_iter().filter(|f| f.1 == STATUS_UNCHECKED).count(), 0);
}

/// FML-068: a test of a part of the status is one (its first character is a class of its own, 9.1.13), and so is one
/// which follows the PERFORM of the paragraph with the statement. A test of another item is none.
#[test]
fn status_checked_by_a_part_and_after_a_perform() {
    let group = HEAD.replace("01 WS-FS PIC X(2).", "01 WS-FS. 05 FS-1 PIC X. 05 FS-2 PIC X.");
    assert_eq!(lines(&format!("{group}    OPEN INPUT F.\n    IF FS-1 NOT = '0' DISPLAY 'E' END-IF.\n    STOP RUN.\n"), STATUS_UNCHECKED), [0; 0]);
    assert_eq!(lines(&format!("{group}    OPEN INPUT F.\n    IF WS-A NOT = '0' DISPLAY 'E' END-IF.\n    STOP RUN.\n"), STATUS_UNCHECKED), [18]);
    let performed = |test: &str| format!("{HEAD}    PERFORM READ-P.\n    {test}\n    STOP RUN.\nREAD-P.\n    READ F.\n");
    assert_eq!(lines(&performed("IF WS-FS NOT = '00' DISPLAY 'E' END-IF."), STATUS_UNCHECKED), [0; 0]);
    assert_eq!(lines(&performed("DISPLAY 'X'."), STATUS_UNCHECKED), [22]);
    // The condition of the PERFORM is evaluated after each READ.
    let until = format!("{HEAD}    PERFORM READ-P UNTIL WS-FS NOT = '00'.\n    STOP RUN.\nREAD-P.\n    READ F.\n");
    assert_eq!(lines(&until, STATUS_UNCHECKED), [0; 0]);
}

/// FML-103: WITH TEST AFTER the condition is tested behind the body, whose READ overwrites the status before.
#[test]
fn status_with_test_after() {
    let of = |body: &str| lines(&format!("{HEAD}    OPEN INPUT F.\n{body}"), STATUS_UNCHECKED);
    let until = "UNTIL WS-FS NOT = '00'";
    for (work, found) in [("    READ F", vec![18]), ("    CONTINUE", vec![])] {
        assert_eq!(of(&format!("    PERFORM WITH TEST AFTER {until}\n{work}\n    END-PERFORM.\n    STOP RUN.\n")), found, "{work}");
        assert_eq!(of(&format!("    PERFORM P1 WITH TEST AFTER {until}.\n    STOP RUN.\nP1.\n{work}.\n")), found, "{work}");
    }
    assert_eq!(of(&format!("    PERFORM {until}\n    READ F\n    END-PERFORM.\n    STOP RUN.\n")), [0; 0]);
}

/// FIL002: CLOSE WITH NO REWIND is there for record sequential files (HRLHLHPDF807), and for line sequential ones only with DIALECT"RM" (sjz1742952238557).
/// The directives which make a file line sequential count (HRCDRHCDIR5X), and so does a GLOBAL file of the program around.
#[test]
fn close_no_rewind_of_lines_hrlhlhpdf807_sjz1742952238557() {
    let of = |set: &str, organization: &str, body: &str| {
        let head = HEAD.replace("'f' FILE", &format!("'f' {organization} FILE"));
        lines_as("MF", &format!("{set}\n{head}{body}\n    STOP RUN.\n"), cobaltite_semantics::remarks::CLOSE_NO_REWIND)
    };
    let (line, none) = ("ORGANIZATION LINE SEQUENTIAL", [0; 0]);
    assert_eq!(of("", line, "    CLOSE F WITH NO REWIND."), [19]);
    assert_eq!(of("", line, "    CLOSE G\n        F NO REWIND."), [20]);
    assert_eq!(of("", line, "    CLOSE G WITH NO REWIND F."), none);
    assert_eq!(of("", line, "    CLOSE F WITH LOCK."), none);
    for organization in ["", "ORGANIZATION SEQUENTIAL", "ORGANIZATION RECORD SEQUENTIAL"] {
        assert_eq!(of("", organization, "    CLOSE F WITH NO REWIND."), none, "{organization}");
    }
    assert_eq!(of("$SET SEQUENTIAL\"LINE\"", "ORGANIZATION SEQUENTIAL", "    CLOSE F WITH NO REWIND."), [19]);
    assert_eq!(of("$SET SEQUENTIAL\"LINE\"", "ORGANIZATION RECORD SEQUENTIAL", "    CLOSE F WITH NO REWIND."), none);
    assert_eq!(of("$SET DIALECT\"RM\" SOURCEFORMAT\"FREE\"", line, "    CLOSE F WITH NO REWIND."), none);
    let around = HEAD.replace("'f' FILE", "'f' ORGANIZATION LINE SEQUENTIAL FILE").replace("FD F.", "FD F GLOBAL.");
    let within = "    CALL 'U'.\n    STOP RUN.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. U.\nPROCEDURE DIVISION.\n    CLOSE F WITH NO REWIND.\nEND PROGRAM U.\nEND PROGRAM T.\n";
    assert_eq!(lines_as("MF", &format!("{around}{within}"), cobaltite_semantics::remarks::CLOSE_NO_REWIND), [23]);
}
