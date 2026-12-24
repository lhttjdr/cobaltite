//! Tests of the size rules of the linter (docs/using/lint.md).

mod common;
use common::*;
use cobaltite_lint::*;

/// `lint.size.nesting`: statements nested deeper than `max-depth`, which is 5 unless set. IF,
/// EVALUATE, inline PERFORM and SEARCH nest; a PERFORM of a procedure does not.
#[test]
fn nesting() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC 9.\nPROCEDURE DIVISION.\n    IF A = 1\n        IF A = 2\n            IF A = 3\n                IF A = 4\n                    DISPLAY 'X'\n                END-IF\n            END-IF\n        END-IF\n    END-IF.\n    EVALUATE A\n        WHEN 1\n            PERFORM VARYING A FROM 1 BY 1 UNTIL A > 2\n                DISPLAY A\n            END-PERFORM\n    END-EVALUATE.\n    PERFORM P1.\n    STOP RUN.\nP1.\n    EXIT.\n";
    let ours = |found: Vec<(i32, &'static str, Severity)>| found.into_iter().filter(|f| f.1 == NESTING).map(|f| (f.0, f.2)).collect::<Vec<_>>();
    assert_eq!(ours(lint(source)), []);
    assert_eq!(ours(lint_options(source, &[], &[(NESTING, "max-depth", Value::Int(3))])), [(10, Severity::Warning)]);
    assert_eq!(ours(lint_options(source, &[(NESTING, "error")], &[(NESTING, "max-depth", Value::Int(2))])), [(9, Severity::Error)]);
    // EVALUATE (1) and the inline PERFORM (2) are deeper than 1.
    assert_eq!(ours(lint_options(source, &[], &[(NESTING, "max-depth", Value::Int(1))])), [(8, Severity::Warning), (18, Severity::Warning)]);
}

/// `lint.size.paragraph`: a paragraph with more lines than `max-lines`, 100 unless set. The lines
/// are from its header to its last token, as in the source.
#[test]
fn long_paragraph() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nMAIN.\n    DISPLAY 'A'.\n    DISPLAY 'B'.\n    DISPLAY 'C'.\n    DISPLAY 'D'.\n    DISPLAY 'E'.\n    STOP RUN.\n";
    let ours = |found: Vec<(i32, &'static str, Severity)>| found.into_iter().filter(|f| f.1 == PARAGRAPH).map(|f| (f.0, f.2)).collect::<Vec<_>>();
    assert_eq!(ours(lint(source)), []);
    assert_eq!(ours(lint_options(source, &[], &[(PARAGRAPH, "max-lines", Value::Int(5))])), [(4, Severity::Warning)]);
    assert_eq!(ours(lint_options(source, &[(PARAGRAPH, "info")], &[(PARAGRAPH, "max-lines", Value::Int(3))])), [(4, Severity::Info)]);
}


