//! The other tables of UPDATE and DELETE, and IS DISTINCT FROM.
//!
//! OpenESQL passes UPDATE to the ODBC driver, whose documents have its syntax (HRDBRHESQL11 of Visual
//! COBOL 11.0): FROM after SET and OUTPUT in SQL Server ("UPDATE" of Transact-SQL, FROM table_source),
//! FROM in PostgreSQL 17, which has USING in DELETE. Oracle has FROM or USING in both from 23 on
//! (from_using_clause::= of UPDATE, page 152 of chapter 19, and of DELETE, page 221 of chapter 15 of the
//! SQL Language Reference 23ai).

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

fn source(sql: &str) -> String {
    format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC X(10).\nPROCEDURE DIVISION.\nP.\n    EXEC SQL {sql} END-EXEC.\n    STOP RUN.\n")
}

/// The texts of the nodes `name` of the statement, and what was skipped.
fn nodes(sql: &str, name: &str) -> (Vec<String>, Vec<String>) {
    fn walk(t: &Rc<Tree>, name: &str, out: &mut Vec<String>, skipped: &mut Vec<String>) {
        if (t.is_water() || t.is_node_named("unknown")) && !t.program_text().trim().is_empty() {
            skipped.push(words(&t.program_text()));
            return;
        }
        if t.is_node_named(name) {
            out.push(words(&t.program_text()));
        }
        t.children().iter().for_each(|c| walk(c, name, out, skipped));
    }
    let config = ParserConfig { format: SourceFormat::FREE, ..Default::default() };
    let r = GRAMMARS.with(|g| CobolParser::with_grammars(config, g.clone()).unwrap().parse_string(&source(sql)));
    assert!(r.valid && r.errors.is_empty() && r.warnings.is_empty(), "{sql}: {:?} {:?}", r.errors, r.warnings);
    let (mut out, mut skipped) = (Vec::new(), Vec::new());
    walk(r.tree.as_ref().unwrap(), name, &mut out, &mut skipped);
    (out, skipped)
}

/// The warnings of strict mode.
fn strict(dialect: Dialect, sql: &str) -> Vec<String> {
    let config = ParserConfig { format: SourceFormat::FREE, strict: Some(dialect), ..Default::default() };
    let r = CobolParser::new(config).unwrap().parse_string(&source(sql));
    assert!(r.valid, "{:?} in {sql}", r.errors);
    r.warnings.iter().map(|w| w.text.clone()).collect()
}

#[test]
fn the_other_tables_of_update_and_delete() {
    // The clause, the tables in it, and the node WHERE after it.
    let cases: &[(&str, &str, &[&str], usize)] = &[
        ("UPDATE T SET A = U.A FROM U WHERE T.K = U.K", "FROM U", &["U"], 1),
        ("UPDATE T SET A = U.A FROM U", "FROM U", &["U"], 0),
        ("UPDATE T SET A = U.A, B = 1 FROM U, V W WHERE T.K = U.K", "FROM U, V W", &["U", "V W"], 1),
        ("UPDATE E SET A = 1 FROM T AS E JOIN U ON E.K = U.K WHERE U.C = :X", "FROM T AS E JOIN U ON E.K = U.K", &["T AS E", "U"], 1),
        ("UPDATE T SET A = 1 OUTPUT INSERTED.A FROM U WHERE T.K = U.K", "FROM U", &["U"], 1),
        ("UPDATE T SET A = (SELECT B FROM V) FROM U WHERE T.K = U.K", "FROM U", &["V", "U"], 1),
        ("UPDATE T SET A = EXTRACT(YEAR FROM U.D) FROM U WHERE T.K = U.K", "FROM U", &["U"], 1),
        ("UPDATE T SET A = CASE WHEN B IS DISTINCT FROM C THEN 1 ELSE 2 END FROM U WHERE T.K = U.K", "FROM U", &["U"], 1),
        ("UPDATE T E SET A = U.A USING U WHERE E.K = U.K RETURNING E.A INTO :X", "USING U", &["U"], 1),
        ("UPDATE T SET A = U.A FROM U RETURNING T.A INTO :X", "FROM U", &["U"], 0),
        ("DELETE FROM T USING U WHERE T.K = U.K", "USING U", &["U"], 1),
        ("DELETE FROM T FROM U WHERE T.K = U.K", "FROM U", &["U"], 1),
        ("DELETE E FROM T E INNER JOIN U ON E.K = U.K WHERE U.C = 1", "FROM T E INNER JOIN U ON E.K = U.K", &["T E", "U"], 1),
    ];
    for (sql, clause, tables, wheres) in cases {
        assert_eq!(nodes(sql, "fromUsingClause"), (vec![clause.to_string()], vec![]), "{sql}");
        assert_eq!(nodes(sql, "tableReference").0, *tables, "{sql}");
        assert_eq!(nodes(sql, "where").0.len(), *wheres, "{sql}");
    }
    // The table in FROM is no name of its own of the table before.
    assert_eq!(nodes("DELETE FROM T FROM U WHERE T.K = U.K", "correlationName").0, Vec::<String>::new());
    // The same in a block of PL/SQL.
    for sql in ["EXECUTE BEGIN UPDATE T E SET A = U.A FROM U WHERE E.K = U.K; END;", "EXECUTE BEGIN DELETE FROM T E FROM U WHERE E.K = U.K; END;"] {
        assert_eq!(nodes(sql, "fromUsingClause"), (vec!["FROM U".to_string()], vec![]), "{sql}");
    }
}

/// Without FROM or USING nothing changes, and what is skipped in SET ends where it did.
#[test]
fn update_without_other_tables() {
    for sql in [
        "UPDATE T SET A = 1, B = (SELECT MAX(C) FROM U) WHERE K = 1",
        "UPDATE T SET (A, B) = (SELECT C, D FROM U)",
        "UPDATE T SET A = EXTRACT(YEAR FROM D) WHERE K = 1",
        "DELETE FROM T E WHERE E.K = 1",
        "MERGE INTO T USING U ON (T.K = U.K) WHEN MATCHED THEN UPDATE SET T.A = CASE WHEN U.A > 0 THEN 1 END, T.B = 2 WHEN NOT MATCHED THEN INSERT (K) VALUES (U.K)",
    ] {
        assert_eq!(nodes(sql, "fromUsingClause"), (vec![], vec![]), "{sql}");
    }
    assert_eq!(nodes("UPDATE T SET A += 1 WHERE K = 1", "where"), (vec!["WHERE K = 1".to_string()], vec!["A += 1".to_string()]));
    assert_eq!(nodes("UPDATE T SET A += 1 FROM U WHERE T.K = U.K", "fromUsingClause"), (vec!["FROM U".to_string()], vec!["A += 1".to_string()]));
}

/// The DISTINCT predicate of Db2 (SC27-8859-02, page 309), "IS [NOT] DISTINCT FROM" of Transact-SQL, also where a
/// condition ends at the next clause.
#[test]
fn is_distinct_from() {
    let cases: &[(&str, &[&str])] = &[
        ("SELECT A INTO :X FROM T WHERE B IS DISTINCT FROM C AND D = 1", &["B IS DISTINCT FROM C"]),
        ("SELECT A INTO :X FROM T WHERE B IS NOT DISTINCT FROM :X OR D = 1", &["B IS NOT DISTINCT FROM :X"]),
        ("SELECT A INTO :X FROM T WHERE (B, C) IS DISTINCT FROM (1, 2)", &["(B, C) IS DISTINCT FROM (1, 2)"]),
        ("SELECT A INTO :X FROM T WHERE B IS DISTINCT FROM (SELECT C FROM U WHERE D = 1)", &["B IS DISTINCT FROM (SELECT C FROM U WHERE D = 1)"]),
        ("SELECT A INTO :X FROM T JOIN U ON T.K IS DISTINCT FROM U.K WHERE T.B = 1", &["T.K IS DISTINCT FROM U.K"]),
        ("SELECT A, COUNT(*) INTO :X FROM T GROUP BY A HAVING COUNT(*) IS DISTINCT FROM 1 ORDER BY A", &["COUNT(*) IS DISTINCT FROM 1"]),
        ("UPDATE T SET A = 1 WHERE C = 1 AND B IS DISTINCT FROM 2", &["B IS DISTINCT FROM 2"]),
        ("DELETE FROM T WHERE B IS DISTINCT FROM 2 AND C = 1", &["B IS DISTINCT FROM 2"]),
    ];
    for (sql, predicates) in cases {
        assert_eq!(nodes(sql, "distinctPredicate"), (predicates.iter().map(|p| p.to_string()).collect(), vec![]), "{sql}");
    }
}

/// The table hints of SQL Server ("Table hints" of Transact-SQL), which OpenESQL passes on: after a table and its name in
/// FROM, where one can be without WITH, and after the table of UPDATE and DELETE. Another WITH stays what it was.
#[test]
fn table_hints() {
    let cases: &[(&str, &str, &[&str])] = &[
        ("UPDATE T WITH (ROWLOCK) SET A = 1 WHERE K = 1", "tableHints", &["WITH (ROWLOCK)"]),
        ("DELETE FROM T WITH (ROWLOCK, READPAST) WHERE K = 1", "tableHints", &["WITH (ROWLOCK, READPAST)"]),
        ("SELECT A INTO :X FROM T WITH (NOLOCK) WHERE K = 1", "tableHints", &["WITH (NOLOCK)"]),
        ("SELECT A INTO :X FROM T WITH (TABLOCK, INDEX(I1, 2)) WHERE K = 1", "tableHints", &["WITH (TABLOCK, INDEX(I1, 2))"]),
        ("SELECT A INTO :X FROM T WITH (FORCESEEK (I1 (A, B)) NOLOCK) WHERE K = 1", "tableHints", &["WITH (FORCESEEK (I1 (A, B)) NOLOCK)"]),
        ("SELECT A INTO :X FROM T WITH (INDEX = (I1)) WHERE K = 1", "tableHints", &["WITH (INDEX = (I1))"]),
        ("SELECT E.A INTO :X FROM T E WITH (NOLOCK) JOIN U WITH (NOLOCK) ON E.K = U.K WHERE E.B = 1", "tableHints", &["WITH (NOLOCK)", "WITH (NOLOCK)"]),
        ("SELECT E.A INTO :X FROM T E (NOLOCK), U (NOLOCK) WHERE E.K = U.K", "tableHintAlone", &["(NOLOCK)", "(NOLOCK)"]),
        ("SELECT A INTO :X FROM T WHERE K IN (SELECT K FROM U WITH (NOLOCK) WHERE B = 1)", "tableHints", &["WITH (NOLOCK)"]),
        ("SELECT A INTO :X FROM T JOIN V ON T.K IN (SELECT K FROM U WITH (NOLOCK)) WHERE B = 1", "tableHints", &["WITH (NOLOCK)"]),
        ("SELECT A INTO :X FROM T WHERE K IN (SELECT K FROM U) WITH UR", "isolation", &["WITH UR"]),
        ("SELECT A INTO :X FROM T WITH UR", "isolation", &["WITH UR"]),
        ("SELECT A INTO :X FROM T WITH UR", "tableHints", &[]),
    ];
    for (sql, node, expected) in cases {
        assert_eq!(nodes(sql, node), (expected.iter().map(|e| e.to_string()).collect(), vec![]), "{sql}");
    }
    let open_esql = Dialect::from_name("MF").unwrap().with_open_esql(true);
    assert_eq!(strict(open_esql, "UPDATE T WITH (ROWLOCK) SET A = 1 WHERE K = 1"), Vec::<String>::new());
}

/// A WITH inside the subquery of a condition of HAVING or CONNECT BY, a table hint or a query of its own (with_clause of SELECT, SQL
/// Language Reference 26, page 64 of chapter 19), is of that subquery and does not end the condition.
#[test]
fn with_in_having_and_connect_by() {
    let hint = "SELECT K FROM U WITH (NOLOCK)";
    let query = "WITH Q AS (SELECT K FROM U) SELECT K FROM Q";
    for inner in [hint, query] {
        let having = format!("SELECT A INTO :X FROM T GROUP BY A HAVING MAX(K) IN ({inner}) AND COUNT(*) > 1 ORDER BY A");
        assert_eq!(nodes(&having, "having"), (vec![format!("HAVING MAX(K) IN ({inner}) AND COUNT(*) > 1")], vec![]), "{having}");
        assert_eq!(nodes(&having, "orderBy").0, ["ORDER BY A"], "{having}");
        let connect = format!("CONNECT BY PRIOR K = P AND K IN ({inner}) AND A > 1");
        for (sql, start) in [
            (format!("SELECT A INTO :X FROM T {connect} START WITH P = 0"), "START WITH P = 0".to_string()),
            (format!("SELECT A INTO :X FROM T START WITH K IN ({inner}) {connect}"), format!("START WITH K IN ({inner})")),
        ] {
            assert_eq!(nodes(&sql, "connectBy"), (vec![connect.clone()], vec![]), "{sql}");
            assert_eq!(nodes(&sql, "startWith"), (vec![start], vec![]), "{sql}");
        }
        let hints: &[&str] = if inner == hint { &["WITH (NOLOCK)"] } else { &[] };
        assert_eq!(nodes(&having, "tableHints").0, hints, "{having}");
    }
}

/// Strict mode reports FROM and USING of UPDATE and DELETE for Pro*COBOL before 23, once, and not for OpenESQL, which
/// passes them on.
#[test]
fn other_tables_in_strict_mode() {
    let pro_cobol = |version: &str, sql: &str| strict(Dialect::from_name("MF").unwrap().with_pro_cobol(Some(version)).unwrap(), sql);
    let open_esql = |sql: &str| strict(Dialect::from_name("MF").unwrap().with_open_esql(true), sql);
    for sql in [
        "UPDATE T SET A = U.A FROM U WHERE T.K = U.K",
        "UPDATE T SET A = U.A USING U WHERE T.K = U.K",
        "DELETE FROM T FROM U WHERE T.K = U.K",
        "DELETE FROM T USING U WHERE T.K = U.K",
    ] {
        for version in ["19", "21"] {
            let found = pro_cobol(version, sql);
            assert!(found.len() == 1 && found[0].starts_with(&format!("Pro*COBOL {version} does not have FROM or USING of UPDATE and DELETE")), "{sql} at {version}: {found:?}");
        }
        for version in ["23", "26"] {
            assert_eq!(pro_cobol(version, sql), Vec::<String>::new(), "{sql} at {version}");
        }
        assert_eq!(open_esql(sql), Vec::<String>::new(), "{sql}");
    }
}

/// IS [NOT] DISTINCT FROM is in no SQL Language Reference of Oracle: not in Table 6-1, page 3 of chapter 6 of that of 26ai.
/// Strict mode reports it for every version of Pro*COBOL, once and by its own message; its FROM is neither a direct join nor
/// the FROM of a query. OpenESQL passes it on.
#[test]
fn is_distinct_from_in_strict_mode() {
    let pro_cobol = |version: &str, sql: &str| strict(Dialect::from_name("MF").unwrap().with_pro_cobol(Some(version)).unwrap(), sql);
    let count = |found: &[String], text: &str| found.iter().filter(|f| f.contains(text)).count();
    let predicate = "No SQL Language Reference of Oracle up to 26 has IS [NOT] DISTINCT FROM (T151, T152: ";
    let join = "does not have FROM or USING of UPDATE and DELETE";
    let no_from = "does not have SELECT without FROM";
    for sql in [
        "SELECT A INTO :X FROM T WHERE B IS DISTINCT FROM C",
        "SELECT A INTO :X FROM T WHERE B IS NOT DISTINCT FROM :X",
        "SELECT CASE WHEN B IS DISTINCT FROM C THEN 1 ELSE 2 END INTO :X FROM T",
        "DECLARE C CURSOR FOR SELECT A FROM T WHERE B IS DISTINCT FROM C",
        "SELECT T.A INTO :X FROM T JOIN U ON T.K IS NOT DISTINCT FROM U.K",
        "UPDATE T SET A = 1 WHERE B IS DISTINCT FROM C",
        "UPDATE T SET A = CASE WHEN B IS NOT DISTINCT FROM C THEN 1 ELSE 2 END WHERE K = 1",
        "DELETE FROM T WHERE K = 1 AND B IS NOT DISTINCT FROM C",
        "DELETE T WHERE B IS DISTINCT FROM (SELECT C FROM U)",
        "MERGE INTO T USING U ON (T.K IS NOT DISTINCT FROM U.K) WHEN MATCHED THEN UPDATE SET A = 1 WHEN NOT MATCHED THEN INSERT (K) VALUES (U.K)",
    ] {
        for version in ["8.0.5", "19", "21", "23", "26"] {
            let found = pro_cobol(version, sql);
            assert_eq!((count(&found, predicate), count(&found, join), count(&found, no_from)), (1, 0, 0), "{sql} at {version}: {found:?}");
        }
        let found = strict(Dialect::from_name("MF").unwrap().with_open_esql(true), sql);
        assert_eq!(count(&found, "DISTINCT FROM"), 0, "{sql}: {found:?}");
    }
    // A direct join beside it is still found, before 23.
    for sql in [
        "UPDATE T SET A = CASE WHEN B IS DISTINCT FROM C THEN 1 ELSE 2 END FROM U WHERE T.K = U.K",
        "UPDATE T SET A = U.A FROM U WHERE T.K IS NOT DISTINCT FROM U.K",
        "DELETE FROM T USING U WHERE T.K IS DISTINCT FROM U.K",
    ] {
        for (version, joins) in [("21", 1), ("23", 0)] {
            let found = pro_cobol(version, sql);
            assert_eq!((count(&found, predicate), count(&found, join)), (1, joins), "{sql} at {version}: {found:?}");
        }
    }
    // Its FROM is not that of the query: SELECT without FROM is found (23), and what follows is still in the select list (9.0).
    let found = pro_cobol("21", "SELECT CASE WHEN :X IS DISTINCT FROM 1 THEN 1 ELSE 2 END INTO :X");
    assert_eq!((count(&found, predicate), count(&found, no_from)), (1, 1), "{found:?}");
    let found = pro_cobol("8.1.7", "SELECT CASE WHEN B IS DISTINCT FROM 1 THEN 1 ELSE 2 END, (SELECT MAX(C) FROM U) INTO :X, :X FROM T");
    assert_eq!((count(&found, predicate), count(&found, "a scalar subquery as an expression")), (1, 1), "{found:?}");
}
