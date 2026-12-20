//! Tests of the flow rules of the linter (docs/lint.md).

mod common;
use common::*;
use cobaltite_lint::*;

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
/// control can go on to the next one. A PERFORM of one paragraph alone returns at its end; a range
/// PERFORM P1 THRU P2 falls through P1 into P2.
#[test]
fn fall_through() {
    let ours = |source: &str| lint(source).into_iter().filter(|f| f.1 == FALL_THROUGH).map(|f| (f.0, f.2)).collect::<Vec<_>>();
    let range = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nMAIN.\n    PERFORM P1 THRU P2.\n    STOP RUN.\nP1.\n    DISPLAY 'P1'.\nP2.\n    DISPLAY 'P2'.\n    EXIT.\n";
    assert_eq!(ours(range), [(7, Severity::Info)]);
    let alone = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nMAIN.\n    PERFORM P2.\n    STOP RUN.\nP1.\n    DISPLAY 'P1'.\nP2.\n    DISPLAY 'P2'.\n    EXIT.\n";
    assert_eq!(ours(alone), []);
    // Main line after PERFORM P1 falls into P1, which is also performed: its end goes on to P2.
    let mainline = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nMAIN.\n    PERFORM P1.\nP1.\n    DISPLAY 'P1'.\nP2.\n    DISPLAY 'P2'.\n    EXIT.\n";
    assert_eq!(ours(mainline), [(6, Severity::Info)]);
    assert_eq!(lint_with(range, &[(FALL_THROUGH, "off")]).into_iter().filter(|f| f.1 == FALL_THROUGH).count(), 0);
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

