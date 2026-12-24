//! Tests of the style rules of the linter (docs/using/lint.md).

mod common;
use common::*;
use cobaltite_lint::*;

/// `lint.style.magic-number` (off by default): numeric literals of the procedure division other
/// than 0 and 1 and those `allowed` names. Not those of SQL; all styles included.
#[test]
fn magic_number() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC 9.\n01 B PIC 9.\n01 ARR PIC X OCCURS 10.\nPROCEDURE DIVISION.\n    MOVE 0 TO A.\n    MOVE 1 TO B.\n    MOVE 5 TO A.\n    ADD 100 TO A.\n    COMPUTE B = A + 2.5.\n    MOVE ARR(3) TO A.\n    PERFORM 3 TIMES\n        DISPLAY 1\n    END-PERFORM.\n    EXEC SQL UPDATE T SET X = 9 WHERE Y = 1 END-EXEC.\n    STOP RUN.\n";
    let ours = |found: Vec<(i32, &'static str, Severity)>| found.into_iter().filter(|f| f.1 == MAGIC_NUMBER).map(|f| (f.0, f.2)).collect::<Vec<_>>();
    assert_eq!(ours(lint(source)), []);
    let w = Severity::Warning;
    assert_eq!(ours(lint_with(source, &[(MAGIC_NUMBER, "warning")])), [(11, w), (12, w), (13, w), (14, w), (15, w)]);
    let allowed = [(MAGIC_NUMBER, "allowed", Value::Ints(vec![100, 3]))];
    assert_eq!(ours(lint_options(source, &[(MAGIC_NUMBER, "warning")], &allowed)), [(11, w), (13, w)]);
}



/// `lint.style.evaluate-no-other`: an EVALUATE with no WHEN OTHER, where no statement runs when
/// none of its WHENs matches. Style, info. SQL and CICS are not EVALUATE.
#[test]
fn evaluate_no_other() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC 9.\nPROCEDURE DIVISION.\n    EVALUATE A\n        WHEN 1 DISPLAY 'A'\n    END-EVALUATE.\n    EVALUATE A\n        WHEN 1 DISPLAY 'A'\n        WHEN OTHER DISPLAY 'B'\n    END-EVALUATE.\n    STOP RUN.\n";
    let ours = |found: Vec<(i32, &'static str, Severity)>| found.into_iter().filter(|f| f.1 == EVALUATE_NO_OTHER).map(|f| (f.0, f.2)).collect::<Vec<_>>();
    assert_eq!(ours(lint(source)), [(7, Severity::Info)]);
    assert_eq!(ours(lint_with(source, &[(EVALUATE_NO_OTHER, "off")])), []);
    let quiet = source.replace("    EVALUATE A\n        WHEN 1 DISPLAY 'A'\n    END-EVALUATE.", "    EVALUATE A *> cobaltite-lint: allow STY002\n        WHEN 1 DISPLAY 'A'\n    END-EVALUATE.");
    assert_eq!(ours(lint(&quiet)), []);
}
