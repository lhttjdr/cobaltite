//! Tests of the SQL rules of the linter (docs/using/lint.md).

mod common;
use common::*;
use cobaltite_lint::*;
use cobaltite_parser::SourceFormat;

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



/// The columns which the rules see as the database: a table or none, and an error if it is asked one.
struct Fake {
    tables: std::collections::HashMap<String, Vec<DbColumn>>,
    asked: Vec<String>,
    fail: Option<String>,
}

impl Fake {
    fn new(tables: &[(&str, &[(&str, &str, u64, u64)])]) -> Fake {
        let tables = tables
            .iter()
            .map(|(t, cols)| (t.to_uppercase(), cols.iter().map(|(n, ty, c, d)| DbColumn { name: n.to_string(), data_type: ty.to_string(), char_length: *c, data_length: *d }).collect()))
            .collect();
        Fake { tables, asked: Vec::new(), fail: None }
    }
}

impl Schema for Fake {
    fn columns(&mut self, owner: Option<&str>, table: &str) -> Result<Vec<DbColumn>, String> {
        let table = &owner.map_or(table.to_string(), |o| format!("{o}.{table}"));
        self.asked.push(table.to_string());
        if let Some(e) = &self.fail {
            return Err(e.clone());
        }
        Ok(self.tables.get(&table.to_uppercase()).cloned().unwrap_or_default())
    }
}

/// `lint.sql.host-length`: a character host variable of fewer characters than the CHAR_LENGTH of a
/// VARCHAR2 or CHAR column which it gets in SELECT ... INTO or FETCH INTO. NUMBER columns, numeric
/// host variables and longer host variables are not reported; unqualified columns find their table.
#[test]
fn host_length() {
    let mut schema = Fake::new(&[
        ("EMP", &[("NAME", "VARCHAR2", 20, 20), ("CODE", "CHAR", 5, 5), ("AMOUNT", "NUMBER", 22, 22)]),
        ("DEPT", &[("NOTE", "CLOB", 4000, 4000), ("TITLE", "VARCHAR2", 30, 120)]),
    ]);
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X(10).\n01 B PIC X(5).\n01 N PIC 9(5).\nPROCEDURE DIVISION.\n    EXEC SQL DECLARE CUR1 CURSOR FOR SELECT NAME, CODE FROM EMP END-EXEC.\n    EXEC SQL SELECT T.NAME, T.CODE, T.AMOUNT INTO :A, :B, :N FROM EMP T END-EXEC.\n    EXEC SQL FETCH CUR1 INTO :A, :B END-EXEC.\n    STOP RUN.\n";
    let ours = |found: Vec<(i32, &'static str, Severity)>| found.into_iter().filter(|f| f.1 == HOST_LENGTH).map(|f| (f.0, f.2)).collect::<Vec<_>>();
    assert_eq!(ours(lint_schema(source, &[], &[], &mut schema).unwrap()), [(10, Severity::Warning), (11, Severity::Warning)]);
    // Unqualified columns of two tables: the table which has it. TITLE (30 characters, 120 bytes)
    // is longer than D PIC X(10); C PIC X(30) is not shorter.
    let joined = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 C PIC X(30).\n01 D PIC X(10).\nPROCEDURE DIVISION.\n    EXEC SQL SELECT TITLE, TITLE INTO :C, :D FROM EMP, DEPT END-EXEC.\n    STOP RUN.\n";
    assert_eq!(ours(lint_schema(joined, &[], &[], &mut schema).unwrap()), [(8, Severity::Warning)]);
    // A numeric host variable is not compared with a character column; NUMBER is not a character column.
    let numeric = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC 9(2).\nPROCEDURE DIVISION.\n    EXEC SQL SELECT NAME, AMOUNT INTO :N, :N FROM EMP END-EXEC.\n    STOP RUN.\n";
    assert_eq!(ours(lint_schema(numeric, &[], &[], &mut schema).unwrap()), []);
    // Off: the database is not asked.
    let mut off = Fake::new(&[]);
    assert_eq!(ours(lint_schema(source, &[(HOST_LENGTH, "off")], &[], &mut off).unwrap()), []);
    assert!(off.asked.is_empty(), "{:?}", off.asked);
    // A mistake of the database is returned.
    let mut failing = Fake::new(&[]);
    failing.fail = Some("ORA-00942: table or view does not exist".into());
    let e = lint_schema(source, &[], &[], &mut failing).unwrap_err();
    assert_eq!(e, "ORA-00942: table or view does not exist");
    // A comment on the statement turns it off.
    let quiet = source.replace("FROM EMP T END-EXEC.", "FROM EMP T END-EXEC. *> cobaltite-lint: allow lint.sql.host-length");
    assert_eq!(ours(lint_schema(&quiet, &[], &[], &mut schema).unwrap()), [(11, Severity::Warning)]);
}

/// `lint.sql.host-length` after WITH (subquery_factoring_clause of SELECT, SQL Language Reference 26, page 65 of chapter 19): the
/// columns which FETCH gets are those of the query after the WITH, not of a query in it, and a name of WITH is no table of the database.
#[test]
fn host_length_of_a_query_with_with() {
    let tables: &[(&str, &[(&str, &str, u64, u64)])] =
        &[("EMP", &[("NAME", "VARCHAR2", 20, 20), ("CODE", "CHAR", 5, 5)]), ("DEPT", &[("TITLE", "VARCHAR2", 30, 120)]), ("Q", &[("CODE", "CHAR", 40, 40)])];
    let found = |sql: &str| {
        let source = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X(10).\nPROCEDURE DIVISION.\n{sql}\n    STOP RUN.\n");
        let mut schema = Fake::new(tables);
        let found: Vec<i32> = lint_schema(&source, &[], &[], &mut schema).unwrap().into_iter().filter(|f| f.1 == HOST_LENGTH).map(|f| f.0).collect();
        (found, schema.asked)
    };
    let cursor = |query: &str| found(&format!("    EXEC SQL DECLARE C1 CURSOR FOR {query} END-EXEC.\n    EXEC SQL FETCH C1 INTO :A END-EXEC."));
    // The query in the WITH has a short column, the cursor's own a long one; and the other way round.
    assert_eq!(cursor("WITH W AS (SELECT CODE FROM EMP) SELECT TITLE FROM DEPT WHERE TITLE IN (SELECT CODE FROM W)"), (vec![8], vec!["DEPT".to_string()]));
    assert_eq!(cursor("WITH W AS (SELECT TITLE FROM DEPT) SELECT CODE FROM EMP WHERE CODE IN (SELECT TITLE FROM W)"), (vec![], vec!["EMP".to_string()]));
    // Q is the query of the WITH, not the table Q of the schema, which is not asked for.
    assert_eq!(cursor("WITH Q AS (SELECT CODE FROM EMP) SELECT CODE FROM Q"), (vec![], vec![]));
    assert_eq!(found("    EXEC SQL WITH Q AS (SELECT CODE FROM EMP) SELECT CODE INTO :A FROM Q END-EXEC."), (vec![], vec![]));
    assert_eq!(cursor("SELECT CODE FROM Q"), (vec![8], vec!["Q".to_string()]));
}

/// `lint.sql.host-length` and the table which a column is of: `SCOTT.EMP` is EMP of the schema SCOTT; a table of a database link
/// is not in this database; the measures of MATCH_RECOGNIZE, the columns of PIVOT and UNPIVOT, those of HIERARCHIES and the names after an
/// alias are no columns of the table (table_reference::= and query_table_expression::= of SELECT, SQL Language Reference 26,
/// chapter 19); an alias hides the name of its table; a subquery in ON has its own tables.
#[test]
fn host_length_and_the_table_of_a_column() {
    let long: &[(&str, &str, u64, u64)] = &[("NAME", "VARCHAR2", 20, 20), ("DEPTNO", "NUMBER", 22, 22)];
    let short: &[(&str, &str, u64, u64)] = &[("NAME", "VARCHAR2", 5, 5)];
    let found = |query: &str| {
        let source = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X(10).\nPROCEDURE DIVISION.\n    EXEC SQL {query} END-EXEC.\n    STOP RUN.\n");
        let mut schema = Fake::new(&[("EMP", long), ("SCOTT.EMP", long), ("SCOTT.BONUS", short), ("BONUS", long), ("SCOTT", long), ("DEPT", short)]);
        let found = lint_schema(&source, &[], &[], &mut schema).unwrap().into_iter().filter(|f| f.1 == HOST_LENGTH).count();
        (found, schema.asked.join(" "))
    };
    let is = |query: &str, count: usize, asked: &str| assert_eq!(found(query), (count, asked.to_string()), "{query}");
    is("SELECT NAME INTO :A FROM SCOTT.EMP", 1, "SCOTT.EMP");
    is("SELECT E.NAME INTO :A FROM SCOTT.EMP E", 1, "SCOTT.EMP");
    is("SELECT EMP.NAME INTO :A FROM SCOTT.EMP", 1, "SCOTT.EMP");
    is("SELECT NAME INTO :A FROM SCOTT.BONUS", 0, "SCOTT.BONUS");
    // [schema.]table.column ("Simple Expressions", page 3 of chapter 5); an attribute of an object is no column of a table.
    is("SELECT SCOTT.EMP.NAME INTO :A FROM SCOTT.EMP", 1, "SCOTT.EMP");
    is("SELECT SCOTT.EMP.NAME INTO :A FROM SCOTT.EMP, EMP E", 1, "SCOTT.EMP");
    is("SELECT HR.EMP.NAME INTO :A FROM SCOTT.EMP, HR.EMP", 0, "HR.EMP");
    is("SELECT E.EMP.NAME INTO :A FROM DEPT E, EMP", 0, "");
    is("SELECT NAME INTO :A FROM BONUS", 1, "BONUS");
    is("SELECT NAME INTO :A FROM EMP@FAR", 0, "");
    is("SELECT NAME INTO :A FROM SCOTT.EMP@FAR", 0, "");
    is("SELECT NAME INTO :A FROM EMP MATCH_RECOGNIZE (ORDER BY DEPTNO MEASURES MAX(B.DEPTNO) AS NAME PATTERN (B) DEFINE B AS B.DEPTNO > 1)", 0, "");
    is("SELECT P.NAME INTO :A FROM EMP PIVOT (MAX(DEPTNO) FOR DEPTNO IN (10 AS NAME)) P", 0, "");
    is("SELECT U.NAME INTO :A FROM EMP UNPIVOT (NAME FOR N IN (DEPTNO)) U", 0, "");
    is("SELECT H.NAME INTO :A FROM EMP HIERARCHIES (NAME_HIER) H", 0, "");
    is("SELECT V.NAME INTO :A FROM EMP V (NAME, N)", 0, "");
    is("SELECT EMP.NAME INTO :A FROM EMP E, DEPT EMP", 0, "DEPT");
    is("SELECT NAME INTO :A FROM DEPT D JOIN DUAL X ON D.NAME IN (SELECT NAME FROM EMP)", 0, "DEPT DUAL");
    is("SELECT E.NAME INTO :A FROM (EMP E JOIN DEPT D ON E.NAME = D.NAME)", 1, "EMP");
}

/// `lint.sql.no-where`: Oracle changes the rows of an inline view; a WHERE inside the view of
/// `DELETE FROM (SELECT ... WHERE ...)` selects those rows, so the statement does not change
/// every row; one without a WHERE in the view does.
#[test]
fn sql_no_where_inline_view() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X.\nPROCEDURE DIVISION.\n    EXEC SQL DELETE FROM (SELECT A FROM T WHERE A = '1' FOR UPDATE) END-EXEC.\n    EXEC SQL DELETE FROM (SELECT A FROM T) END-EXEC.\n    EXEC SQL UPDATE (SELECT A FROM T WHERE A = '1') SET A = '2' END-EXEC.\n    EXEC SQL UPDATE (SELECT A FROM T) SET A = '2' END-EXEC.\n    STOP RUN.\n";
    let ours = |found: Vec<(i32, &'static str, Severity)>| found.into_iter().filter(|f| f.1 == NO_WHERE).map(|f| (f.0, f.2)).collect::<Vec<_>>();
    assert_eq!(ours(lint(source)), [(8, Severity::Warning), (10, Severity::Warning)]);
}

/// A line of fixed format: `text` from column 1, padded to column 72, then `id` in columns 73 to 80.
fn fixed_line(text: &str, id: &str) -> String {
    assert!(text.len() <= 72, "{text}");
    format!("{text:<72}{id}").trim_end().to_string() + "\n"
}

/// The findings of `lint.sql.identification-area` in a program of fixed format: line, column, severity, text.
fn identification_findings(source: &str, set: &[(&str, &str)]) -> Vec<(i32, i32, Severity, String)> {
    use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
    let results = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap().parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let tree = results.tree.unwrap();
    let model = cobaltite_semantics::analyze(&tree, cobaltite_semantics::Options::default());
    let mut settings = Settings::default();
    for (id, severity) in set {
        settings.set(id, severity).unwrap();
    }
    let mut suppressions = Suppressions::of(&tree, &model);
    let found = syntax(&tree, &settings, &mut suppressions);
    let mut out: Vec<_> = found.into_iter().filter(|f| f.rule == IDENTIFICATION_AREA).map(|f| {
        let p = f.place.expect("a place");
        (p.line, p.column, f.severity, f.text)
    }).collect();
    out.extend(suppressions.findings(&settings).into_iter().filter(|f| f.rule == UNUSED_ALLOW).map(|f| (f.place.map_or(0, |p| p.line), 0, f.severity, f.text)));
    out
}

/// `lint.sql.identification-area` (SQL008, source Oracle, info): text in columns 73 to 80 of a line of
/// program text of a block of EXEC SQL in fixed format, which is FORMAT=ANSI: "You must code EXEC SQL and
/// EXEC ORACLE statements in columns 12 through 72 (columns 73 through 80 are ignored)" (Pro*COBOL
/// Programmer's Guide 8.0.5, 3-2). Not a comment line of the block, whose text is all comment, nor a line
/// outside a block; a word which reaches column 72 is named as possibly cut. By code, name and prefix.
#[test]
fn sql_identification_area_by_programmers_guide_805_page_3_2() {
    let source = [
        fixed_line("       IDENTIFICATION DIVISION.", ""),
        fixed_line("       PROGRAM-ID. T.", ""),
        fixed_line("       DATA DIVISION.", ""),
        fixed_line("       WORKING-STORAGE SECTION.", ""),
        fixed_line("       01 A PIC X(10).", "OUTSIDE1"),
        fixed_line("       PROCEDURE DIVISION.", ""),
        fixed_line("           EXEC SQL SELECT C INTO :A FROM T", "CHG00001"),
        fixed_line("      *    A COMMENT LINE OF THE BLOCK", "COMMENT1"),
        fixed_line("               WHERE X = 1 AND ZCOL = ABC", ""),
        fixed_line("               AND YCOL = 2 AND WCOL = 1 AND VCOL = ABCDEFGHIJKLMNOPQABC", "DEF"),
        fixed_line("           END-EXEC.", ""),
        fixed_line("           STOP RUN.", "STOPRUN1"),
    ]
    .concat();
    assert_eq!(&source.lines().nth(9).unwrap()[69..], "ABCDEF");
    let found = identification_findings(&source, &[]);
    let lines: Vec<(i32, i32, Severity)> = found.iter().map(|f| (f.0, f.1, f.2)).collect();
    assert_eq!(lines, [(7, 73, Severity::Info), (10, 73, Severity::Info)]);
    assert!(found[0].3.starts_with("`CHG00001` in the identification area of a line of EXEC SQL or EXEC ORACLE, which Pro*COBOL ignores with FORMAT=ANSI (\"columns 73 through 80 are ignored\", Programmer's Guide 8.0.5, 3-2)"), "{}", found[0].3);
    assert!(!found[0].3.contains("cut"), "{}", found[0].3);
    assert!(found[1].3.starts_with("`DEF` in the identification area") && found[1].3.ends_with("so a word may be cut there"), "{}", found[1].3);
    // Its severity by code, by name and by a prefix of codes; off.
    for (id, severity) in [("SQL008", "warning"), (IDENTIFICATION_AREA, "error"), ("SQL0", "warning"), ("sql", "warning")] {
        let want = Severity::parse(severity).unwrap();
        let lines: Vec<(i32, i32, Severity)> = identification_findings(&source, &[(id, severity)]).iter().map(|f| (f.0, f.1, f.2)).collect();
        assert_eq!(lines, [(7, 73, want), (10, 73, want)], "{id}");
    }
    assert_eq!(identification_findings(&source, &[("SQL008", "off")]), []);
    // Turned off for a line by a comment line before it, by code or by name; one which turns off nothing is reported.
    let allowed = source.replace("           EXEC SQL", "      * cobaltite-lint: allow-next SQL008\n           EXEC SQL");
    assert_eq!(identification_findings(&allowed, &[]).iter().map(|f| f.0).collect::<Vec<_>>(), [11]);
    let by_name = allowed.replace("allow-next SQL008", &format!("allow-next {IDENTIFICATION_AREA}"));
    assert_eq!(identification_findings(&by_name, &[]).iter().map(|f| f.0).collect::<Vec<_>>(), [11]);
    let stale = source.replace("           STOP RUN.", "      * cobaltite-lint: allow-next SQL008\n           STOP RUN.");
    assert_eq!(identification_findings(&stale, &[]).iter().map(|f| (f.0, f.2)).collect::<Vec<_>>(), [(7, Severity::Info), (10, Severity::Info), (12, Severity::Warning)]);
}

/// What is in columns 73 to 80 (Programmer's Guide 8.0.5, 3-2) can be the end of a password, which is not shown; another text there is.
#[test]
fn sql_identification_area_with_a_password_3_2() {
    let source = [
        fixed_line("       IDENTIFICATION DIVISION.", ""),
        fixed_line("       PROGRAM-ID. T.", ""),
        fixed_line("       PROCEDURE DIVISION.", ""),
        fixed_line("           EXEC SQL ALTER USER A_USER_WITH_LONG_NAM IDENTIFIED BY ABCDEF", "Secret9"),
        fixed_line("           END-EXEC.", ""),
        fixed_line("           EXEC SQL ALTER USER A_USER IDENTIFIED BY ABCDEF PROFILE P", "CHG00001"),
        fixed_line("           END-EXEC.", ""),
        // The end of a comment, whose statement makes it a password.
        fixed_line("           EXEC SQL SET ENCRYPTION PASSWORD = *> was 'ABCDEFGHIJKLMNOPQR", "Secret9"),
        fixed_line("             'x' END-EXEC.", ""),
        fixed_line("           STOP RUN.", ""),
    ]
    .concat();
    assert!(source.contains("ABCDEFSecret9"));
    let found = identification_findings(&source, &[]);
    assert_eq!(found.iter().map(|f| f.0).collect::<Vec<_>>(), [4, 6, 8], "{found:?}");
    assert!(found[2].3.starts_with("`***` in the identification area"), "{found:?}");
    assert!(found[0].3.starts_with("`***` in the identification area") && found[1].3.starts_with("`CHG00001` in the identification area"), "{found:?}");
}

/// `lint.sql.identification-area` on EXEC ORACLE too, which the same sentence names: "You must code EXEC SQL
/// and EXEC ORACLE statements in columns 12 through 72 (columns 73 through 80 are ignored)" (Pro*COBOL
/// Programmer's Guide 8.0.5, page 3-2): EXEC ORACLE OPTION over two lines, and IFDEF and ENDIF on one line each.
#[test]
fn sql_identification_area_of_exec_oracle_by_programmers_guide_805_page_3_2() {
    let source = [
        fixed_line("       IDENTIFICATION DIVISION.", ""),
        fixed_line("       PROGRAM-ID. T.", ""),
        fixed_line("       PROCEDURE DIVISION.", ""),
        fixed_line("           EXEC ORACLE OPTION (ORACA=YES)", "ORA00004"),
        fixed_line("           END-EXEC.", ""),
        fixed_line("           EXEC ORACLE IFDEF XYZ END-EXEC.", "ORA00006"),
        fixed_line("           EXEC ORACLE ENDIF END-EXEC.", ""),
        fixed_line("           STOP RUN.", "STOPRUN1"),
    ]
    .concat();
    let found = identification_findings(&source, &[]);
    let lines: Vec<(i32, i32, Severity)> = found.iter().map(|f| (f.0, f.1, f.2)).collect();
    // The directive takes the rest of its line, from column 43, as a comment: the finding is at the directive.
    assert_eq!(lines, [(4, 73, Severity::Info), (6, 12, Severity::Info)], "{found:?}");
    assert!(found[1].3.starts_with("`ORA00006` in the identification area"), "{}", found[1].3);
    assert!(found[0].3.starts_with("`ORA00004` in the identification area of a line of EXEC SQL or EXEC ORACLE"), "{}", found[0].3);
}

/// A program with `body` from line 6 on.
fn sql_program(body: &str) -> String {
    format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\nPROCEDURE DIVISION.\n{body}")
}

/// `lint.sql.unchecked`, FML-073: a test in a paragraph which a PERFORM executes after the statement, and one which
/// follows the PERFORM of the paragraph with the statement, come before the next SQL statement.
#[test]
fn sql_checked_through_performs() {
    let source = sql_program(
        "    EXEC SQL DELETE FROM T WHERE X = 1 END-EXEC.\n    PERFORM CHECK-SQL.\n    EXEC SQL DELETE FROM T WHERE X = 2 END-EXEC.\n    PERFORM NO-CHECK.\n    PERFORM DEL-P.\n    IF SQLCODE NOT = 0 DISPLAY 'E' END-IF.\n    STOP RUN.\nCHECK-SQL.\n    IF SQLCODE NOT = 0 DISPLAY 'E' END-IF.\nNO-CHECK.\n    DISPLAY 'N'.\nDEL-P.\n    EXEC SQL DELETE FROM T WHERE X = 3 END-EXEC.\n",
    );
    assert_eq!(lines(&source, UNCHECKED), [8]);
    // Two PERFORMs of the paragraph with the statement: a test after one of them is reached.
    let twice = sql_program("    PERFORM DEL-P.\n    PERFORM DEL-P.\n    IF SQLCODE NOT = 0 DISPLAY 'E' END-IF.\n    STOP RUN.\nDEL-P.\n    EXEC SQL DELETE FROM T WHERE X = 3 END-EXEC.\n");
    assert_eq!(lines(&twice, UNCHECKED), [0; 0]);
    // A paragraph which performs itself comes to an end, and is reported.
    let itself = sql_program("    PERFORM P.\n    STOP RUN.\nP.\n    EXEC SQL DELETE FROM T WHERE X = 3 END-EXEC.\n    PERFORM P.\n");
    assert_eq!(lines(&itself, UNCHECKED), [9]);
}

/// FML-074: the condition of PERFORM UNTIL is evaluated after each round, in line and out of line, also when the
/// loop is in an IF. A loop which tests nothing is reported.
#[test]
fn sql_checked_by_perform_until() {
    let loops = sql_program(
        "    PERFORM UNTIL SQLCODE NOT = 0\n        EXEC SQL DELETE FROM T WHERE X = 1 END-EXEC\n    END-PERFORM.\n    PERFORM P UNTIL SQLSTATE NOT = '00000'.\n    PERFORM 3 TIMES\n        EXEC SQL DELETE FROM T WHERE X = 2 END-EXEC\n    END-PERFORM.\n    STOP RUN.\nP.\n    EXEC SQL DELETE FROM T WHERE X = 3 END-EXEC.\n",
    );
    assert_eq!(lines(&loops, UNCHECKED), [11]);
}

/// A statement with SQL in one of its branches tests SQLCODE all the same: IF SQLCODE = 0 with a COMMIT in it.
#[test]
fn sql_checked_by_an_if_with_sql_in_it() {
    let source = sql_program("    EXEC SQL DELETE FROM T WHERE X = 1 END-EXEC.\n    IF SQLCODE = 0\n        EXEC SQL COMMIT END-EXEC\n    END-IF.\n    STOP RUN.\n");
    assert_eq!(lines(&source, UNCHECKED), [8]);
}

/// FML-075: WHENEVER SQLERROR "tests all executable SQL statements that follow it in the source file" (Pro*COBOL
/// Programmer's Guide 10.2, 8-15), also in the next program of the source and in a contained one.
#[test]
fn sql_whenever_holds_in_the_source_file_pro_cobol_8_15() {
    let del = "    EXEC SQL DELETE FROM T WHERE X = 1 END-EXEC.\n    STOP RUN.\n";
    let next = |action: &str| {
        let first = sql_program(&format!("    EXEC SQL WHENEVER SQLERROR {action} END-EXEC.\n{del}"));
        format!("{first}END PROGRAM T.\n{}END PROGRAM U.\n", sql_program(del).replace("PROGRAM-ID. T.", "PROGRAM-ID. U."))
    };
    assert_eq!(lines(&next("STOP"), UNCHECKED), [0; 0]);
    // The first program has lines 1 to 9; the DELETE of the second is on its line 6.
    assert_eq!(lines(&next("CONTINUE"), UNCHECKED), [7, 15]);
    let contained = |action: &str| {
        let outer = sql_program(&format!("    EXEC SQL WHENEVER SQLERROR {action} END-EXEC.\n    CALL 'U'.\n    STOP RUN.\n"));
        format!("{outer}{}END PROGRAM U.\nEND PROGRAM T.\n", sql_program(del).replace("PROGRAM-ID. T.", "PROGRAM-ID. U."))
    };
    assert_eq!(lines(&contained("STOP"), UNCHECKED), [0; 0]);
    assert_eq!(lines(&contained("CONTINUE"), UNCHECKED), [14]);
}

/// FML-076: declarations are no "executable SQL statements" (8-15): not reported, and a test behind them is reached.
#[test]
fn sql_declarations_are_not_executed_pro_cobol_8_15() {
    let source = sql_program(
        "    EXEC SQL AT DB-1 DECLARE C1 CURSOR FOR SELECT A FROM T END-EXEC.\n    EXEC SQL DELETE FROM T WHERE X = 1 END-EXEC.\n    EXEC SQL DECLARE C2 CURSOR FOR SELECT A FROM T END-EXEC.\n    IF SQLCODE NOT = 0 DISPLAY 'E' END-IF.\n    STOP RUN.\n",
    )
    .replace("WORKING-STORAGE SECTION.", "WORKING-STORAGE SECTION. 01 S PIC X(5). EXEC SQL VAR S IS VARCHAR2(5) END-EXEC.");
    assert_eq!(lines(&source, UNCHECKED), [0; 0]);
}

/// `lint.sql.no-where` in a block of PL/SQL, and not for MERGE, whose UPDATE has the ON of the MERGE.
#[test]
fn sql_no_where_in_plsql_and_merge() {
    let source = sql_program(
        "    EXEC SQL EXECUTE\n    BEGIN\n    UPDATE T SET N = 1;\n    DELETE FROM T;\n    DELETE FROM T WHERE N = 1;\n    END;\n    END-EXEC.\n    EXEC SQL MERGE INTO T USING U ON (T.A = U.A)\n    WHEN MATCHED THEN UPDATE SET T.B = U.B END-EXEC.\n    STOP RUN.\n",
    );
    assert_eq!(lines(&source, NO_WHERE), [8, 9]);
}

/// FML-090: a MOVE of SQLCODE or SQLSTATE to an item which a condition of the program tests counts as a test, as for FILE STATUS
/// (`lint.file.status-unchecked`). Not one which nothing tests, one before the statement, one behind the next SQL statement, a
/// literal with that text, or another item.
#[test]
fn sql_checked_by_a_copy_of_sqlcode() {
    let of = |before: &str, after: &str| {
        let body = format!("    {before}\n    EXEC SQL DELETE FROM T WHERE X = 1 END-EXEC.\n    {after}\n    STOP RUN.\nCHECK-P.\n    IF WS-C NOT = 0 DISPLAY 'E' END-IF.\n    EVALUATE WS-S WHEN '00000' CONTINUE END-EVALUATE.\n");
        let items = "WORKING-STORAGE SECTION. 01 WS-C PIC S9(9). 01 WS-S PIC X(5). 01 WS-N PIC S9(9). 01 WS-X PIC X(9).";
        lines(&sql_program(&body).replace("WORKING-STORAGE SECTION.", items), UNCHECKED)
    };
    for after in ["MOVE SQLCODE TO WS-C. PERFORM CHECK-P.", "MOVE SQLCODE OF SQLCA TO WS-C.", "MOVE sqlcode TO WS-N WS-C.", "MOVE SQLSTATE TO WS-S.", "PERFORM CHECK-P. MOVE SQLCODE TO WS-C."] {
        assert_eq!(of("CONTINUE.", after), [0; 0], "{after}");
    }
    for after in ["MOVE SQLCODE TO WS-N. DISPLAY WS-N.", "MOVE WS-N TO WS-C.", "MOVE 'SQLCODE' TO WS-S.", "DISPLAY SQLCODE."] {
        assert_eq!(of("CONTINUE.", after), [7], "{after}");
    }
    assert_eq!(of("MOVE SQLCODE TO WS-C.", "CONTINUE."), [7]);
    assert_eq!(of("CONTINUE.", "EXEC SQL COMMIT END-EXEC. MOVE SQLCODE TO WS-C."), [7]);
}

/// FML-091: WHENEVER over two lines with sequence numbers, or with a comment line between them, has its action, and SQLCODE in a
/// comment inside a condition is no test. Fixed format (Pro*COBOL Programmer's Guide 10.2, 8-15).
#[test]
fn sql_whenever_and_conditions_over_lines_pro_cobol_8_15() {
    let of = |whenever: &str, after: &str| {
        let source = format!("000100 IDENTIFICATION DIVISION.\n000200 PROGRAM-ID. T.\n000300 DATA DIVISION.\n000400 WORKING-STORAGE SECTION.\n000500 01 N PIC 9 VALUE 1.\n000600 PROCEDURE DIVISION.\n{whenever}000900     EXEC SQL DELETE FROM T WHERE X = 1 END-EXEC.\n{after}001200     STOP RUN.\n001300 ERR.\n001400     STOP RUN.\n");
        lint_in(&source, SourceFormat::FIXED, &[]).into_iter().filter(|f| f.1 == UNCHECKED).count()
    };
    assert_eq!(of("000700     EXEC SQL WHENEVER SQLERROR\n000800         GOTO ERR END-EXEC.\n", ""), 0);
    assert_eq!(of("000700     EXEC SQL WHENEVER SQLERROR\n000750*    to the error paragraph\n000800         GOTO ERR END-EXEC.\n", ""), 0);
    assert_eq!(of("000700     EXEC SQL WHENEVER\n000800         SQLERROR CONTINUE END-EXEC.\n", ""), 1);
    assert_eq!(of("", "001000     IF N =\n001050*    not SQLCODE\n001100         1 DISPLAY 'A' END-IF.\n"), 1);
    assert_eq!(of("", "001000     IF\n001050*    a comment\n001100         SQLCODE = 1 DISPLAY 'A' END-IF.\n"), 0);
    assert_eq!(of("", "001000     MOVE\n001050*    a comment\n001100         SQLCODE TO N. IF N = 1 DISPLAY 'A' END-IF.\n"), 0);
}

/// FML-092: a condition-name of SQLCODE or SQLSTATE is a test of it, in IF, UNTIL and EVALUATE TRUE, and in a program inside the
/// one with the item; one of another item is none.
#[test]
fn sql_checked_by_a_condition_name() {
    let items = "WORKING-STORAGE SECTION. 01 SQLCODE GLOBAL PIC S9(9) COMP-5. 88 SQL-OK VALUE 0. 01 SQLSTATE PIC X(5). 88 STATE-OK VALUE '00000'. 01 N PIC 9 VALUE 1. 88 N-OK VALUE 1.";
    let of = |after: &str| lines(&sql_program(&format!("    EXEC SQL DELETE FROM T WHERE X = 1 END-EXEC.\n    {after}\n    STOP RUN.\n")).replace("WORKING-STORAGE SECTION.", items), UNCHECKED);
    for after in ["IF NOT SQL-OK DISPLAY 'E' END-IF.", "IF STATE-OK CONTINUE END-IF.", "EVALUATE TRUE WHEN SQL-OK CONTINUE WHEN OTHER DISPLAY 'E' END-EVALUATE.", "PERFORM UNTIL SQL-OK CONTINUE END-PERFORM."] {
        assert_eq!(of(after), [0; 0], "{after}");
    }
    for after in ["IF N-OK DISPLAY 'E' END-IF.", "SET SQL-OK TO TRUE."] {
        assert_eq!(of(after), [6], "{after}");
    }
    let inner = "PROGRAM-ID. U.\nPROCEDURE DIVISION.\n    EXEC SQL DELETE FROM T WHERE X = 1 END-EXEC.\n    IF NOT SQL-OK DISPLAY 'E' END-IF.\n    GOBACK.\nEND PROGRAM U.\nEND PROGRAM T.\n";
    let nested = sql_program(&format!("    CALL 'U'.\n    STOP RUN.\nIDENTIFICATION DIVISION.\n{inner}")).replace("WORKING-STORAGE SECTION.", items);
    assert_eq!(lines(&nested, UNCHECKED), [0; 0]);
}

/// FML-102: WITH TEST AFTER the condition is tested behind the body, whose EXEC SQL overwrites SQLCODE before.
#[test]
fn sql_with_test_after() {
    let of = |body: &str| lines(&sql_program(&format!("    EXEC SQL DELETE FROM T WHERE X = 1 END-EXEC.\n{body}")), UNCHECKED);
    let until = "UNTIL SQLCODE NOT = 0";
    let commit = "    EXEC SQL COMMIT END-EXEC";
    for test in ["WITH TEST AFTER", "TEST AFTER"] {
        assert_eq!(of(&format!("    PERFORM {test} {until}\n{commit}\n    END-PERFORM.\n    STOP RUN.\n")), [6], "{test}");
        assert_eq!(of(&format!("    PERFORM P1 {test} {until}.\n    STOP RUN.\nP1.\n{commit}.\n")), [6], "{test}");
        assert_eq!(of(&format!("    PERFORM {test} {until}\n    CONTINUE\n    END-PERFORM.\n    STOP RUN.\n")), [0; 0], "{test}");
        assert_eq!(of(&format!("    PERFORM P1 {test} {until}.\n    STOP RUN.\nP1.\n    CONTINUE.\n")), [0; 0], "{test}");
    }
    assert_eq!(of(&format!("    PERFORM WITH TEST BEFORE {until}\n{commit}\n    END-PERFORM.\n    STOP RUN.\n")), [0; 0]);
}

/// FML-104: another item with SQLCODE in its name, or a literal, is no test of it.
#[test]
fn sql_checked_by_whole_names() {
    let of = |condition: &str| lines(&sql_program(&format!("    EXEC SQL DELETE FROM T WHERE X = 1 END-EXEC.\n    IF {condition} DISPLAY 'E' END-IF.\n    STOP RUN.\n")), UNCHECKED);
    for other in ["WS-SQLCODE NOT = 0", "SQLCODE-OLD NOT = 0", "WS-X = 'SQLCODE'", "WS-X = \"IT'S SQLSTATE \""] {
        assert_eq!(of(other), [6], "{other}");
    }
    for own in ["SQLCODE NOT = 0", "sqlcode= 0", "SQLCODE OF SQLCA < 0", "(SQLSTATE = '00000')", "WS-X = 'A' AND SQLCODE = 0"] {
        assert_eq!(of(own), [0; 0], "{own}");
    }
}
