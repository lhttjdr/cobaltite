//! Tests of the scope rules of the linter (docs/using/lint.md).

mod common;
use common::*;
use cobaltite_lint::*;
use cobaltite_parser::SourceFormat;

/// `lint.scope.implicit-end`: a statement which ANSI X3.23-1985 gives a scope terminator, without it.
/// A PERFORM of a procedure has none; SQL DELETE is not COBOL DELETE.
#[test]
fn implicit_end() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC 9.\n01 B PIC X.\n01 F.\n   05 R PIC X.\nPROCEDURE DIVISION.\n    PERFORM P1.\n    IF A = 1\n        DISPLAY 'A'\n    END-IF.\n    IF A = 1\n        DISPLAY 'B'.\n    EVALUATE A\n        WHEN 1 DISPLAY 'C'\n    END-EVALUATE.\n    EVALUATE A\n        WHEN 1 DISPLAY 'D'.\n    ADD 1 TO A END-ADD.\n    ADD 1 TO A.\n    PERFORM VARYING A FROM 1 BY 1 UNTIL A > 3\n        DISPLAY A\n    END-PERFORM.\n    PERFORM VARYING A FROM 1 BY 1 UNTIL A > 3\n        DISPLAY A.\n    CALL 'SUB' END-CALL.\n    CALL 'SUB'.\n    READ F END-READ.\n    READ F.\n    STRING 'A' INTO B END-STRING.\n    STRING 'A' INTO B.\n    EXEC SQL DELETE FROM T WHERE X = 1 END-EXEC.\n    IF A = 1\n        IF A = 2\n            DISPLAY 'Z'\n    END-IF.\n    STOP RUN.\nP1.\n    EXIT.\n";
    let ours = |found: Vec<(i32, &'static str, Severity)>| found.into_iter().filter(|f| f.1 == IMPLICIT_END).collect::<Vec<_>>();
    let found = ours(lint(source));
    let lines: Vec<i32> = found.iter().map(|f| f.0).collect();
    assert!(found.iter().all(|f| f.2 == Severity::Info), "{found:?}");
    for line in [14, 19, 22, 26, 29, 31, 33, 35] {
        assert!(lines.contains(&line), "line {line} not in {lines:?}");
    }
    assert!(!lines.contains(&18) && !lines.contains(&16) && !lines.contains(&21) && !lines.contains(&23) && !lines.contains(&10) && !lines.contains(&36), "{lines:?}");
    assert_eq!(ours(lint_with(source, &[(IMPLICIT_END, "off")])), []);
    // A comment on the statement turns it off.
    let quiet = source.replace("    CALL 'SUB'.\n", "    CALL 'SUB'. *> cobaltite-lint: allow lint.scope.implicit-end\n");
    assert!(!ours(lint(&quiet)).iter().any(|f| f.0 == 28), "{:?}", ours(lint(&quiet)));
}

/// `lint.scope.missing-end-program`: Micro Focus Language Reference (HRLHLHPDF102 of Enterprise
/// Developer 10.0), "End markers", syntax rules: a source unit which contains or is contained in
/// another source unit, or precedes another, must have an end marker. A program alone needs none.
#[test]
fn missing_end_program() {
    let ours = |source: &str| {
        lint(source).into_iter().filter(|f| f.1 == MISSING_END_PROGRAM).map(|f| (f.0, f.2)).collect::<Vec<_>>()
    };
    // One program alone, with or without END PROGRAM.
    let alone = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\n    STOP RUN.\n";
    assert_eq!(ours(alone), []);
    assert_eq!(ours(&format!("{alone}END PROGRAM T.\n")), []);
    // A program which contains a nested program, and the nested program itself.
    let outer = "IDENTIFICATION DIVISION.\nPROGRAM-ID. OUTER.\nPROCEDURE DIVISION.\n    STOP RUN.\n";
    let inner = "IDENTIFICATION DIVISION.\nPROGRAM-ID. INNER.\nPROCEDURE DIVISION.\n    STOP RUN.\n";
    assert_eq!(ours(&format!("{outer}{inner}")), [(1, Severity::Warning), (5, Severity::Warning)]);
    assert_eq!(ours(&format!("{outer}{inner}END PROGRAM INNER.\nEND PROGRAM OUTER.\n")), []);
    // The inner one alone has its END PROGRAM; the outer one has none: the END PROGRAM goes to
    // the inner program, so the outer program has none.
    assert_eq!(ours(&format!("{outer}{inner}END PROGRAM INNER.\n")), [(1, Severity::Warning)]);
    // A program followed by another source unit needs its END PROGRAM: the END PROGRAM of the
    // second is the second's (which is also the last).
    let two = "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\n    STOP RUN.\nEND PROGRAM P.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. Q.\nPROCEDURE DIVISION.\n    STOP RUN.\n";
    assert_eq!(ours(two), []);
    let first_missing = "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\n    STOP RUN.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. Q.\nPROCEDURE DIVISION.\n    STOP RUN.\nEND PROGRAM Q.\n";
    assert_eq!(ours(first_missing), [(1, Severity::Warning)]);
    // A comment turns it off, and the rule can be off.
    let file = format!("{outer}{inner}*> cobaltite-lint: allow-file {MISSING_END_PROGRAM}\n");
    assert_eq!(ours(&file), []);
    assert_eq!(lint_with(&format!("{outer}{inner}"), &[(MISSING_END_PROGRAM, "off")]).into_iter().filter(|f| f.1 == MISSING_END_PROGRAM).count(), 0);
}



/// `lint.scope.exit-program-main`: EXIT PROGRAM in a program which was not called does nothing and
/// execution goes on. ISO/IEC FCD 1989:2001 (COBOL 2002), EXIT PROGRAM; style: it looks like the
/// end of the program. In a nested program it returns to the caller, and the rule does not report it.
#[test]
fn exit_program_main() {
    let ours = |source: &str| {
        lint(source).into_iter().filter(|f| f.1 == EXIT_PROGRAM_MAIN).map(|f| (f.0, f.2)).collect::<Vec<_>>()
    };
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nPROCEDURE DIVISION.\n    DISPLAY 'A'.\n    EXIT PROGRAM.\n    DISPLAY 'B'.\n    STOP RUN.\n";
    assert_eq!(ours(source), [(5, Severity::Warning)]);
    assert_eq!(ours(&source.replace("EXIT PROGRAM.", "GOBACK.")), []);
    assert_eq!(ours(&source.replace("EXIT PROGRAM.", "STOP RUN GIVING 0.")), []);
    let nested = "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nPROCEDURE DIVISION.\n    CALL 'SUB'.\n    STOP RUN.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nPROCEDURE DIVISION.\n    EXIT PROGRAM.\nEND PROGRAM SUB.\nEND PROGRAM MAIN.\n";
    assert_eq!(ours(nested), []);
    // A subprogram called by another program, or with LINKAGE SECTION and parameters, is not a main program.
    let called = "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nPROCEDURE DIVISION.\n    CALL 'SUB'.\n    STOP RUN.\nEND PROGRAM MAIN.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nPROCEDURE DIVISION.\n    EXIT PROGRAM.\nEND PROGRAM SUB.\n";
    assert_eq!(ours(called), []);
    let with_params = "IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nDATA DIVISION.\nLINKAGE SECTION.\n01 Y PIC 9(3).\nPROCEDURE DIVISION GIVING Y.\n    MOVE 7 TO Y.\n    EXIT PROGRAM.\nEND PROGRAM SUB.\n";
    assert_eq!(ours(with_params), []);
    let quiet = source.replace("    EXIT PROGRAM.", "    EXIT PROGRAM. *> cobaltite-lint: allow SCP003");
    assert_eq!(ours(&quiet), []);
    assert_eq!(lint_with(source, &[(EXIT_PROGRAM_MAIN, "off")]).into_iter().filter(|f| f.1 == EXIT_PROGRAM_MAIN).count(), 0);
}

/// `lint.scope.main-no-stop-run`: a main program with no STOP RUN and no GOBACK ends by reaching
/// the end of its procedure division. Style, info. A nested program is not a main program, and a
/// program with CICS commands ends with EXEC CICS RETURN.
#[test]
fn main_no_stop_run() {
    let ours = |source: &str| {
        lint(source).into_iter().filter(|f| f.1 == MAIN_NO_STOP_RUN).map(|f| (f.0, f.2)).collect::<Vec<_>>()
    };
    let plain = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\n    DISPLAY 'A'.\n";
    assert_eq!(ours(plain), [(1, Severity::Info)]);
    assert_eq!(ours(&format!("{plain}    STOP RUN.\n")), []);
    assert_eq!(ours(&format!("{plain}    GOBACK.\n")), []);
    // EXIT PROGRAM without STOP RUN is likely a subprogram: neither rule reports it.
    let exit_only = format!("{plain}    EXIT PROGRAM.\n");
    assert_eq!(ours(&exit_only), []);
    assert_eq!(lint(&exit_only).into_iter().filter(|f| f.1 == EXIT_PROGRAM_MAIN).count(), 0);
    // A program called by another, with LINKAGE SECTION, or with parameters, is a subprogram.
    let two = "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nPROCEDURE DIVISION.\n    CALL 'SUB'.\n    STOP RUN.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nPROCEDURE DIVISION.\n    DISPLAY 'X'.\nEND PROGRAM SUB.\nEND PROGRAM MAIN.\n";
    assert_eq!(ours(two), []);
    let linkage = "IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L PIC X.\nPROCEDURE DIVISION.\n    DISPLAY L.\nEND PROGRAM SUB.\n";
    assert_eq!(ours(linkage), []);
    let using = "IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L PIC X.\nPROCEDURE DIVISION USING L.\n    DISPLAY L.\nEND PROGRAM SUB.\n";
    assert_eq!(ours(using), []);
    // A nested program with its STOP RUN does not end the outer one.
    assert_eq!(ours(&format!("{plain}IDENTIFICATION DIVISION.\nPROGRAM-ID. INNER.\nPROCEDURE DIVISION.\n    STOP RUN.\nEND PROGRAM INNER.\nEND PROGRAM T.\n")), [(1, Severity::Info)]);
    // A nested program alone is not a main program.
    let outer = "IDENTIFICATION DIVISION.\nPROGRAM-ID. OUTER.\nPROCEDURE DIVISION.\n    CALL 'INNER'.\n    STOP RUN.\n";
    let inner_no_stop = "IDENTIFICATION DIVISION.\nPROGRAM-ID. INNER.\nPROCEDURE DIVISION.\n    DISPLAY 'X'.\nEND PROGRAM INNER.\n";
    assert_eq!(ours(&format!("{outer}{inner_no_stop}END PROGRAM OUTER.\n")), []);
    // A CICS program ends with EXEC CICS RETURN.
    let cics = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\n    EXEC CICS RETURN END-EXEC.\n";
    assert_eq!(ours(cics), []);
    // A comment turns it off, and the rule can be off.
    assert_eq!(ours(&format!("{plain}*> cobaltite-lint: allow-file SCP004\n")), []);
    assert_eq!(lint_with(plain, &[(MAIN_NO_STOP_RUN, "off")]).into_iter().filter(|f| f.1 == MAIN_NO_STOP_RUN).count(), 0);
}

/// FML-094: END PROGRAM and STOP RUN over two lines, with sequence numbers and a comment line between, in fixed format.
#[test]
fn words_over_lines() {
    let source = "000100 IDENTIFICATION DIVISION.\n000200 PROGRAM-ID. T.\n000300 PROCEDURE DIVISION.\n000400     STOP\n000500*    a comment\n000600     RUN.\n000700 END\n000750*    a comment\n000800     PROGRAM T.\n000900 IDENTIFICATION DIVISION.\n001000 PROGRAM-ID. U.\n001100 PROCEDURE DIVISION.\n001200     GOBACK.\n001300 END PROGRAM U.\n";
    let found = lint_in(source, SourceFormat::FIXED, &[]);
    assert_eq!(found.iter().filter(|f| [MISSING_END_PROGRAM, MAIN_NO_STOP_RUN].contains(&f.1)).count(), 0, "{found:?}");
    let without = source.replace("000700 END\n000750*    a comment\n000800     PROGRAM T.\n", "");
    assert_eq!(lint_in(&without, SourceFormat::FIXED, &[]).iter().filter(|f| f.1 == MISSING_END_PROGRAM).count(), 1);
}
