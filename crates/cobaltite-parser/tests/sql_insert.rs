//! INSERT with a name of its own for the table: `t_alias` of insert_into_clause::= (INSERT, SQL
//! Language Reference 26, chapter 18; the same in every one held from 9.0.1 on, 16-56, and in
//! table_expression_clause::= of the SQL Reference 8.1.5, 7-512; the Oracle8 SQL Reference 8.0 has
//! none, 4-452). Without AS, and not in a multitable INSERT: "You cannot specify t_alias during a
//! multi-table insert" (the same page; 18-69 of 12.2, 16-60 of 9.0.1).

use std::rc::Rc;
use std::sync::Arc;

use cobaltite_core::grammar::Grammars;
use cobaltite_core::trees::Tree;
use cobaltite_parser::{CobolParser, Dialect, ParserConfig, SourceFormat};

thread_local! {
    static GRAMMARS: Arc<Grammars> = Arc::new(cobaltite_grammars::build_grammars().0);
}

fn words(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn source(sql: &[&str]) -> String {
    let statements: String = sql.iter().map(|s| format!("    EXEC SQL {s} END-EXEC.\n")).collect();
    format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC X(10).\nPROCEDURE DIVISION.\nP.\n{statements}    STOP RUN.\n")
}

/// The texts of the nodes `name` of the statement, and what was skipped.
fn nodes(sql: &str, name: &str) -> (Vec<String>, Vec<String>) {
    fn walk(t: &Rc<Tree>, name: &str, out: &mut Vec<String>, skipped: &mut Vec<String>) {
        if (t.is_water() || t.is_node_named("unknown") || t.is_node_named("water")) && !t.program_text().trim().is_empty() {
            skipped.push(words(&t.program_text()));
            return;
        }
        if t.is_node_named(name) {
            out.push(words(&t.program_text()));
        }
        t.children().iter().for_each(|c| walk(c, name, out, skipped));
    }
    let config = ParserConfig { format: SourceFormat::FREE, ..Default::default() };
    let r = GRAMMARS.with(|g| CobolParser::with_grammars(config, g.clone()).unwrap().parse_string(&source(&[sql])));
    assert!(r.valid && r.errors.is_empty() && r.warnings.is_empty(), "{sql}: {:?} {:?}", r.errors, r.warnings);
    let (mut out, mut skipped) = (Vec::new(), Vec::new());
    walk(r.tree.as_ref().unwrap(), name, &mut out, &mut skipped);
    (out, skipped)
}

/// The warnings of strict mode.
fn strict(dialect: Dialect, sql: &[&str]) -> Vec<String> {
    let config = ParserConfig { format: SourceFormat::FREE, strict: Some(dialect), ..Default::default() };
    let r = CobolParser::new(config).unwrap().parse_string(&source(sql));
    assert!(r.valid, "{:?} in {sql:?}", r.errors);
    r.warnings.iter().map(|w| w.text.clone()).collect()
}

fn pro_cobol(version: &str, options: &[&str], sql: &[&str]) -> Vec<String> {
    let options: Vec<String> = options.iter().map(|o| o.to_string()).collect();
    let dialect = Dialect::from_name("MF").unwrap().with_pro_cobol(Some(version)).unwrap();
    strict(dialect.with_pro_cobol_options(&[options.as_slice()]).unwrap(), sql)
}

/// t_alias before the columns, VALUES and the query, after a table, a partition, a database link and
/// a subquery (dml_table_expression_clause::= of the page), and in a block of PL/SQL.
#[test]
fn a_name_for_the_table_of_insert() {
    for sql in [
        "INSERT INTO T E (A, B) VALUES (:X, 1)",
        "INSERT INTO T E (E.A, E.B) VALUES (:X, 1)",
        "INSERT INTO T E VALUES (:X, 1)",
        "INSERT INTO S.T@REMOTE E (A) VALUES (:X)",
        "INSERT INTO T PARTITION (P1) E (A) VALUES (:X)",
        "INSERT INTO (SELECT A FROM T) E (A) VALUES (:X)",
        "INSERT INTO (SELECT A FROM T WITH CHECK OPTION) E VALUES (:X)",
        "INSERT INTO T E SELECT A, B FROM U WHERE C = :X",
        "INSERT INTO T E (A, B) SELECT U.A, U.B FROM U",
        "INSERT INTO T E (A) (SELECT A FROM U)",
        "INSERT INTO T E (SELECT A FROM U)",
        "INSERT INTO T E (A) VALUES (1) RETURNING E.A INTO :X",
        "FOR :X INSERT INTO T E (A) VALUES (:X)",
        "EXPLAIN PLAN FOR INSERT INTO T E (A) VALUES (1)",
        "EXECUTE BEGIN INSERT INTO T E (A) VALUES (:X); END;",
        "EXECUTE BEGIN INSERT INTO T E (A) SELECT A FROM U; END;",
        "EXECUTE BEGIN INSERT INTO T E (A) VALUES (1) RETURNING E.A INTO :X; END;",
    ] {
        assert_eq!(nodes(sql, "correlationName"), (vec!["E".to_string()], vec![]), "{sql}");
        assert_eq!(nodes(sql, "insertStatement").0.len(), 1, "{sql}");
    }
    // Words of other clauses which are not reserved.
    for name in ["LOG", "RETURNING", "FIRST"] {
        assert_eq!(nodes(&format!("INSERT INTO T {name} (A) VALUES (1)"), "correlationName"), (vec![name.to_string()], vec![]));
    }
    assert_eq!(nodes("INSERT INTO T \"e 1\" (A) VALUES (1)", "correlationName").0, ["\"e 1\""]);
    assert_eq!(nodes("INSERT INTO T E (A, B) VALUES (:X, 1)", "tableName").0, ["T"]);
    assert_eq!(nodes("INSERT INTO T E (A, B) VALUES (:X, 1)", "insertColumns").0, ["(A, B)"]);
    assert_eq!(nodes("INSERT INTO T PARTITION (P1) E (A) VALUES (:X)", "targetPartition").0, ["PARTITION (P1)"]);
}

/// Without t_alias nothing changes, and the words of other clauses are not taken for one: those of
/// Oracle, of Db2 and of SQL Server are left as they were, and AS is not in the diagram.
#[test]
fn other_words_after_the_table_of_insert() {
    for sql in [
        "INSERT INTO T (A) VALUES (:X)",
        "INSERT INTO T VALUES (:X)",
        "INSERT T VALUES (:X)",
        "INSERT INTO T SELECT A FROM U",
        "INSERT INTO T (SELECT A FROM U)",
        "INSERT INTO T PARTITION (P1) VALUES (:X)",
        "INSERT INTO T (A) OUTPUT INSERTED.A VALUES (1)",
        "INSERT INTO T (A) VALUES (:X) FOR 2 ROWS",
    ] {
        assert_eq!(nodes(sql, "correlationName").0, Vec::<String>::new(), "{sql}");
        assert_eq!(nodes(sql, "insertStatement").1, Vec::<String>::new(), "{sql}");
    }
    for (sql, left) in [
        ("INSERT INTO T AS E (A) VALUES (:X)", "AS E (A) VALUES (:X)"),
        ("INSERT INTO T E F (A) VALUES (:X)", "E F (A) VALUES (:X)"),
        ("INSERT T E (A) VALUES (:X)", "E (A) VALUES (:X)"),
        ("INSERT INTO T E", "E"),
        ("INSERT INTO T DEFAULT VALUES", "DEFAULT VALUES"),
        ("INSERT INTO T SET (A) = (:X)", "SET (A) = (:X)"),
        ("INSERT INTO T WITH (TABLOCK) VALUES (:X)", "WITH (TABLOCK) VALUES (:X)"),
        ("INSERT INTO T EXECUTE (:X)", "EXECUTE (:X)"),
        ("INSERT INTO T OVERRIDING USER VALUE VALUES (:X)", "OVERRIDING USER VALUE VALUES (:X)"),
        ("INSERT INTO T INCLUDE (C INTEGER) VALUES (:X)", "INCLUDE (C INTEGER) VALUES (:X)"),
        ("INSERT INTO T PARTITION (P1, P2) VALUES (:X)", "PARTITION (P1, P2) VALUES (:X)"),
    ] {
        assert_eq!(nodes(sql, "correlationName"), (vec![], vec![left.to_string()]), "{sql}");
    }
}

/// "You cannot specify t_alias during a multi-table insert" (INSERT, SQL Language Reference 26,
/// "Restriction on Table Aliases"): it is not understood there, in SQL and in PL/SQL.
#[test]
fn no_name_for_the_tables_of_a_multitable_insert() {
    for sql in [
        "INSERT ALL INTO T E (A) VALUES (B) SELECT B FROM U",
        "INSERT ALL INTO T (A) VALUES (B) INTO V E (A) VALUES (B) SELECT B FROM U",
        "INSERT FIRST WHEN B > 1 THEN INTO T E (A) VALUES (B) SELECT B FROM U",
        "EXECUTE BEGIN INSERT ALL INTO T E (A) VALUES (B) SELECT B FROM U; END;",
    ] {
        let (names, skipped) = nodes(sql, "correlationName");
        assert_eq!(names, Vec::<String>::new(), "{sql}");
        assert!(skipped.iter().any(|s| s.contains("E (A)")), "{sql}: {skipped:?}");
    }
}

/// Strict mode reports it before 8.1.5, whose SQL Reference first has it, but not in a block of
/// PL/SQL, and a reserved word of PL/SQL as the name, as for the other tables.
#[test]
fn a_name_for_the_table_of_insert_by_version() {
    let sql = "INSERT INTO T E (A) VALUES (:X)";
    let found = pro_cobol("8.0.5", &[], &[sql]);
    assert!(found.len() == 1 && found[0].contains("the alias of the table of INSERT") && found[0].contains("8.1.5") && found[0].contains("7-512"), "{found:?}");
    for version in ["8.1.5", "8.1.7", "9.0", "10.2", "11.1", "19", "23", "26"] {
        assert_eq!(pro_cobol(version, &[], &[sql]), Vec::<String>::new(), "{version}");
    }
    assert_eq!(pro_cobol("8.0.5", &[], &["INSERT INTO T (A) VALUES (:X)"]), Vec::<String>::new());
    let found = pro_cobol("26", &[], &["INSERT INTO T MODE (A) VALUES (:X)"]);
    assert!(found.len() == 1 && found[0].starts_with("MODE: a reserved word of PL/SQL"), "{found:?}");
}

/// SQLCHECK=SEMANTICS checks the columns which the name qualifies against DECLARE TABLE
/// (Programmer's Guide 19c, 14.7.54, GUID-314BF652; D.3, GUID-A93A8256).
#[test]
fn columns_by_the_name_of_the_table_of_insert() {
    let emp = "DECLARE EMP TABLE (EMPNO NUMBER(4) NOT NULL, ENAME VARCHAR2(10))";
    let at = |sql: &str| pro_cobol("26", &["SQLCHECK=SEMANTICS"], &[emp, sql]);
    assert_eq!(at("INSERT INTO EMP E (E.EMPNO, E.ENAME) VALUES (1, :X)"), Vec::<String>::new());
    let found = at("INSERT INTO EMP E (E.EMPNO, E.JOB) VALUES (1, :X)");
    assert!(found.len() == 1 && found[0].starts_with("E.JOB: JOB is no column of the DECLARE TABLE of EMP"), "{found:?}");
}

/// insert_set_clause, by_name_position_clause and more than one row in VALUES (INSERT, SQL Language Reference 23ai, chapter 18, page 70; examples
/// on pages 78 and 79): read as a whole, in SQL, in a multitable INSERT and in a block of PL/SQL.
#[test]
fn set_by_name_and_rows_of_insert() {
    let one = |s: &str| (vec![s.to_string()], Vec::<String>::new());
    for (sql, node, text) in [
        ("INSERT INTO T SET A = :X, B = DEFAULT, C = NULL", "insertSet", "SET A = :X, B = DEFAULT, C = NULL"),
        ("INSERT INTO T SET (A = :X, B = SYSDATE)", "insertSet", "SET (A = :X, B = SYSDATE)"),
        ("INSERT INTO T SET (A = :X), (A = 2 + 1)", "insertSet", "SET (A = :X), (A = 2 + 1)"),
        ("INSERT INTO T E SET E.A = :X RETURNING E.A INTO :X", "insertSet", "SET E.A = :X"),
        ("FOR :X INSERT INTO T SET A = :X", "insertSet", "SET A = :X"),
        ("EXECUTE BEGIN INSERT INTO T SET A = :X RETURNING A INTO :X; END;", "insertSet", "SET A = :X"),
        ("INSERT ALL INTO T SET A = B SELECT B FROM U", "insertSet", "SET A = B"),
        ("INSERT INTO T BY NAME SELECT B AS A FROM U WHERE C = :X", "insertOrder", "BY NAME"),
        ("INSERT INTO T E (A) BY POSITION (SELECT B FROM U)", "insertOrder", "BY POSITION"),
        ("INSERT INTO T BY NAME WITH Q AS (SELECT A FROM U) SELECT A FROM Q", "insertOrder", "BY NAME"),
        ("EXECUTE BEGIN INSERT INTO T BY NAME SELECT A FROM U; END;", "insertOrder", "BY NAME"),
        ("INSERT INTO T (A, B) VALUES (:X, 1), (2, DEFAULT), (NULL, :X)", "insertMoreRows", ", (2, DEFAULT), (NULL, :X)"),
        ("EXECUTE BEGIN INSERT INTO T VALUES (1), (:X); END;", "insertMoreRows", ", (:X)"),
    ] {
        assert_eq!(nodes(sql, node), one(text), "{sql}");
    }
    assert_eq!(nodes("INSERT INTO T SET (A = 1), (A = 2)", "insertRow").0, ["(A = 1)", "(A = 2)"]);
    // Neither a column without a value nor another word after BY.
    assert_eq!(nodes("INSERT INTO T SET A", "insertSet"), (vec![], vec!["SET A".to_string()]));
    assert_eq!(nodes("INSERT INTO T BY VALUE SELECT A FROM U", "insertOrder").0, Vec::<String>::new());
}

/// Strict mode reports them before 23, whose SQL Language Reference first has them (that of 21, 18-62, has not), and for OpenESQL
/// (HRDBRHESQL0K of Visual COBOL 11.0).
#[test]
fn set_by_name_and_rows_of_insert_by_version() {
    for (sql, what, open_esql) in [
        ("INSERT INTO T SET A = :X", "SET in INSERT", "SET instead of VALUES"),
        ("INSERT INTO T BY NAME SELECT A FROM U", "BY NAME and BY POSITION before the query of INSERT", "BY NAME or BY POSITION"),
        ("INSERT INTO T (A) VALUES (:X), (2)", "more than one row in VALUES of INSERT", "more than one row in VALUES"),
    ] {
        for version in ["10.2", "19", "21"] {
            let found = pro_cobol(version, &[], &[sql]);
            assert!(found.len() == 1 && found[0].contains(what) && found[0].contains("23"), "{version} {sql}: {found:?}");
        }
        for version in ["23", "26"] {
            assert_eq!(pro_cobol(version, &[], &[sql]), Vec::<String>::new(), "{version} {sql}");
        }
        let found = strict(Dialect::from_name("MF").unwrap().with_open_esql(true), &[sql]);
        assert!(found.iter().any(|f| f.contains(open_esql) && f.contains("HRDBRHESQL0K")), "{sql}: {found:?}");
    }
}

/// The syntax of INSERT of OpenESQL has no name after `table_name` (HRDBRHESQL0K of Visual COBOL
/// 11.0): strict mode reports it.
#[test]
fn no_name_for_the_table_of_insert_in_open_esql() {
    let at = |sql: &str| strict(Dialect::from_name("MF").unwrap().with_open_esql(true), &[sql]);
    assert_eq!(at("INSERT INTO T E (A) VALUES (:X)"), ["a name of its own for the table: OpenESQL does not take this (HRDBRHESQL0K of Visual COBOL 11.0)."]);
    assert_eq!(at("INSERT INTO T (A) VALUES (:X)"), Vec::<String>::new());
}
