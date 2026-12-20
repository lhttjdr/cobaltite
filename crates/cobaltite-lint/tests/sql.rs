//! Tests of the SQL rules of the linter (docs/lint.md).

mod common;
use common::*;
use cobaltite_lint::*;

/// `lint.sql.select-star` where the columns go into host variables (INTO, a cursor), not in a
/// subquery nor in INSERT ... SELECT; `lint.sql.no-where` for UPDATE and DELETE without a WHERE of
/// their own, WHERE CURRENT OF being one. Style, both.
#[test]
fn sql_rules() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X(10).\nPROCEDURE DIVISION.\n\
                  \x20   EXEC SQL SELECT * INTO :A FROM T END-EXEC.\n\
                  \x20   EXEC SQL SELECT C.* INTO :A FROM T C END-EXEC.\n\
                  \x20   EXEC SQL SELECT COUNT(*) INTO :A FROM T WHERE EXISTS (SELECT * FROM U) END-EXEC.\n\
                  \x20   EXEC SQL DECLARE C1 CURSOR FOR SELECT * FROM T END-EXEC.\n\
                  \x20   EXEC SQL INSERT INTO T SELECT * FROM U END-EXEC.\n\
                  \x20   EXEC SQL UPDATE T SET X = 1 END-EXEC.\n\
                  \x20   EXEC SQL DELETE FROM T END-EXEC.\n\
                  \x20   EXEC SQL DELETE FROM T WHERE CURRENT OF C1 END-EXEC.\n\
                  \x20   EXEC SQL UPDATE T SET X = (SELECT MAX(Y) FROM U WHERE Z = 1) END-EXEC.\n\
                  \x20   EXEC SQL UPDATE T SET X = 1 WHERE Y = 2 END-EXEC. *> cobaltite-lint: allow lint.sql.no-where\n\
                  \x20   STOP RUN.\n";
    let ours = |found: Vec<(i32, &'static str, Severity)>| found.into_iter().filter(|f| [SELECT_STAR, NO_WHERE, UNUSED_ALLOW].contains(&f.1)).collect::<Vec<_>>();
    let w = Severity::Warning;
    assert_eq!(ours(lint(source)), [(7, SELECT_STAR, w), (8, SELECT_STAR, w), (10, SELECT_STAR, w), (12, NO_WHERE, w), (13, NO_WHERE, w), (15, NO_WHERE, w), (16, UNUSED_ALLOW, w)]);
    // Off, and turned off by a comment.
    let without = source.replace("SET X = 1 END-EXEC.", "SET X = 1 END-EXEC. *> cobaltite-lint: allow lint.sql.no-where");
    assert_eq!(ours(lint_with(&without, &[(SELECT_STAR, "off")])), [(13, NO_WHERE, w), (15, NO_WHERE, w), (16, UNUSED_ALLOW, w)]);
}


/// `lint.sql.unchecked`: embedded SQL with no WHENEVER SQLERROR in effect which branches, performs
/// or stops, and with no test of SQLCODE or SQLSTATE which control reaches before the next SQL.
/// WHENEVER SQLERROR CONTINUE is none; a test in the next statement, or by EVALUATE, is one.
#[test]
fn sql_unchecked() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X.\nPROCEDURE DIVISION.\n    EXEC SQL SELECT A INTO :A FROM T WHERE X = 1 END-EXEC.\n    EXEC SQL WHENEVER SQLERROR GOTO SQL-ERR END-EXEC.\n    EXEC SQL DELETE FROM T WHERE X = 1 END-EXEC.\n    EXEC SQL WHENEVER SQLERROR CONTINUE END-EXEC.\n    EXEC SQL DELETE FROM T WHERE X = 1 END-EXEC.\n    EXEC SQL DELETE FROM T WHERE X = 1 END-EXEC.\n    IF SQLCODE NOT = 0 DISPLAY 'ERR' END-IF.\n    EXEC SQL WHENEVER SQLERROR CONTINUE END-EXEC.\n    EXEC SQL DELETE FROM T WHERE X = 1 END-EXEC.\n    EVALUATE SQLCODE\n        WHEN 0 CONTINUE\n        WHEN OTHER DISPLAY 'E'\n    END-EVALUATE.\n    EXEC SQL WHENEVER SQLERROR STOP END-EXEC.\n    EXEC SQL DELETE FROM T WHERE X = 1 END-EXEC.\n    STOP RUN.\nSQL-ERR.\n    DISPLAY 'ERROR'.\n    STOP RUN.\n";
    let ours = |found: Vec<(i32, &'static str, Severity)>| found.into_iter().filter(|f| f.1 == UNCHECKED).map(|f| (f.0, f.2)).collect::<Vec<_>>();
    assert_eq!(ours(lint(source)), [(7, Severity::Warning), (11, Severity::Warning)]);
    assert_eq!(ours(lint_with(source, &[(UNCHECKED, "off")])), []);
    // An unchecked statement turns the rule off with a comment.
    let quiet = source.replace("    EXEC SQL WHENEVER SQLERROR CONTINUE END-EXEC.\n    EXEC SQL DELETE FROM T WHERE X = 1 END-EXEC.\n    EXEC SQL DELETE", "    EXEC SQL WHENEVER SQLERROR CONTINUE END-EXEC.\n    EXEC SQL DELETE FROM T WHERE X = 1 END-EXEC. *> cobaltite-lint: allow lint.sql.unchecked\n    EXEC SQL DELETE");
    assert_eq!(ours(lint(&quiet)), [(7, Severity::Warning)]);
}


