//! Tests of the name rules of the linter (docs/using/lint.md).

mod common;
use common::*;
use cobaltite_lint::*;

/// `lint.names.duplicate-procedure`: ISO/IEC FCD 1989:2001 (COBOL 2002), 8.4.1.1.2 rule 5: if
/// explicitly referenced, a paragraph-name shall not be duplicated within a section. A paragraph
/// of another section may have the same name; sections which have the same name are reported too.
#[test]
fn duplicate_procedure() {
    let ours = |source: &str| {
        lint(source).into_iter().filter(|f| f.1 == DUPLICATE_PROCEDURE).map(|f| (f.0, f.2)).collect::<Vec<_>>()
    };
    // P1 twice in the same section: the second one, on line 7.
    let section = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nS1 SECTION.\nP1.\n    DISPLAY 'A'.\nP1.\n    DISPLAY 'B'.\n    STOP RUN.\n";
    assert_eq!(ours(section), [(7, Severity::Warning)]);
    // Top-level paragraphs: P1 twice, on line 6.
    let top = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nP1.\n    DISPLAY 'A'.\nP1.\n    DISPLAY 'B'.\n    STOP RUN.\n";
    assert_eq!(ours(top), [(6, Severity::Warning)]);
    // Three paragraphs with the same name: the second and the third.
    let three = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nS1 SECTION.\nP1.\n    DISPLAY 'A'.\nP1.\n    DISPLAY 'B'.\nP1.\n    DISPLAY 'C'.\n";
    assert_eq!(ours(three), [(7, Severity::Warning), (9, Severity::Warning)]);
    // The same paragraph name in two sections is two procedures.
    let two_sections = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nS1 SECTION.\nP1.\n    DISPLAY 'A'.\nS2 SECTION.\nP1.\n    DISPLAY 'B'.\n";
    assert_eq!(ours(two_sections), []);
    // Two sections with the same name: the second one, on line 6.
    let sections = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nS1 SECTION.\n    DISPLAY 'A'.\nS1 SECTION.\n    DISPLAY 'B'.\n";
    assert_eq!(ours(sections), [(6, Severity::Warning)]);
    // A comment turns it off, and the rule can be off.
    let quiet = top.replace("P1.\n    DISPLAY 'B'.", "P1. *> cobaltite-lint: allow lint.names.duplicate-procedure\n    DISPLAY 'B'.");
    assert_eq!(ours(&quiet), []);
    assert_eq!(lint_with(top, &[(DUPLICATE_PROCEDURE, "off")]).into_iter().filter(|f| f.1 == DUPLICATE_PROCEDURE).count(), 0);
}
