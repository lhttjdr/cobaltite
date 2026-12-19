//! The forms of SQL99 in the SQL of the database which strict mode reports for a version of
//! Pro*COBOL: the features of the appendix "Oracle and Standard SQL" of the SQL Language Reference
//! 11.1 (Core SQL:2003 and the optional features of SQL/Foundation:2003) whose syntax is in SELECT,
//! INSERT, UPDATE, DELETE, MERGE or the query of a cursor, as COMMON_PARSER has them (14-13 of the
//! Programmer's Guide 11.1). The SQL of a version is that of the SQL Reference of the same release.
//! A form is reported
//!
//! - before the first release whose SQL Reference has it, or in all if none has it;
//! - from 11.1 on without COMMON_PARSER=YES ("SQL99 Syntax Support", 2-8 of the Programmer's Guide
//!   11.1) if it is new in SQL99: in Table B-1 or B-2 of the SQL Reference 9.0.1 (Core SQL:1999,
//!   B-3 to B-7) and not in what the SQL Reference 8.0 and 8.1.5 say of SQL92 (Entry SQL, and Table
//!   B-1 of 8.1.5 on B-2), and with a syntax of its own, not the call of a function.
//!
//! The features without a form here are in docs/input.md, with what was checked.
//!
//! Then Oracle's own SQL in the same statements, with no feature of the standard: each form is
//! reported before the first release whose SQL Reference has it, by its "What's New" (or "Changes
//! in This Release") and the syntax diagram of the statement.

use std::rc::Rc;

use cobaltite_core::data::{Tag, TokenRef};
use cobaltite_core::trees::Tree;

/// A form of the SQL of the database: its feature, what it is, the first release whose SQL
/// Reference has it (none: no release), where, and whether it is new in SQL99.
pub(super) struct Form {
    pub id: &'static str,
    pub what: &'static str,
    pub since: Option<&'static str>,
    pub page: &'static str,
    pub sql99: bool,
}

const fn form(id: &'static str, what: &'static str, since: Option<&'static str>, page: &'static str, sql99: bool) -> Form {
    Form { id, what, since, page, sql99 }
}

const NEVER_AS: &str = "E051-08 in Table B-2 of the SQL Language Reference 11.1, B-5, the same in the appendix \"Oracle and Standard SQL\" of 9.0.1 to 26, and no AS before t_alias in table_reference::= of SELECT from 8.0 to 26";

pub(super) const SUBSTRING: Form = form("E021-06", "SUBSTRING (only SUBSTR)", None, "E021-06 in Table B-2 of the SQL Language Reference 11.1, B-5, the same in the appendix \"Oracle and Standard SQL\" of 9.0.1 to 26", false);
pub(super) const POSITION: Form = form("E021-11", "POSITION (only INSTR)", None, "E021-11 in Table B-2 of the SQL Language Reference 11.1, B-5, the same in the appendix \"Oracle and Standard SQL\" of 9.0.1 to 26", false);
pub(super) const TABLE_AS: Form = form("E051-08", "AS before the alias of a table", None, NEVER_AS, false);
const TRIM: Form = form("E021-09", "TRIM", Some("8.1.5"), "\"TRIM\", 4-49 of the SQL Reference 8.1.5", false);
const EXCEPT: Form = form("E071-03, F302", "EXCEPT, INTERSECT ALL and MINUS ALL", Some("20"), "Table 4-5 on 4-6 of the SQL Language Reference 20c", false);
const DATETIME_LITERAL: Form = form("F051", "DATE and TIMESTAMP literals", Some("9.0"), "\"DATE Datatype\" and \"TIMESTAMP Datatype\", 2-18 and 2-21 of the SQL Reference 9.0.1", true);
const CURRENT_DATE: Form = form("F051", "CURRENT_DATE, CURRENT_TIMESTAMP and LOCALTIMESTAMP", Some("9.0"), "6-45, 6-46 and 6-82 of the SQL Reference 9.0.1", true);
const INTERVAL_LITERAL: Form = form("F052", "interval literals", Some("8.1.6"), "\"Interval\" of \"Literals\", 2-5 of the SQL Reference 8.1.6", false);
const CAST: Form = form("F201", "CAST to a built-in type", Some("8.1.5"), "CAST expressions, 5-7 of the SQL Reference 8.1.5; that of 8.0, 3-84, casts only to a collection type", true);
const DEFAULT: Form = form("F221", "DEFAULT as a value of INSERT and UPDATE", Some("9.0"), "values_clause::= of INSERT, 16-56, and DEFAULT of UPDATE, 17-70 of the SQL Reference 9.0.1", true);
const SEARCHED_CASE: Form = form("F261", "CASE", Some("8.1.6"), "\"CASE Expressions\", 5-13 of the SQL Reference 8.1.6", true);
const SIMPLE_CASE: Form = form("F261", "the simple CASE, with an operand", Some("9.0"), "simple_case_expression::=, 4-6 of the SQL Reference 9.0.1", true);
const NULLIF: Form = form("F261", "NULLIF and COALESCE", Some("9.0"), "\"NULLIF\" and \"COALESCE\", 6-102 and 6-29 of the SQL Reference 9.0.1", false);
const TIME_ZONE: Form = form("F411", "AT TIME ZONE and AT LOCAL", Some("9.0"), "\"Datetime Expressions\", 4-9 of the SQL Reference 9.0.1", false);
const SCALAR_IN_VALUES: Form = form("F471", "a scalar subquery in VALUES", Some("8.1.7"), "5-27 of the SQL Reference 8.1.7", true);
const SCALAR: Form = form("F471", "a scalar subquery as an expression", Some("9.0"), "\"Scalar Subquery Expressions\", 4-13 of the SQL Reference 9.0.1", true);
const MERGE: Form = form("F312", "MERGE", Some("9.0"), "\"MERGE\", 16-75 of the SQL Reference 9.0.1", false);
const MERGE_10_1: Form = form("F312", "MERGE with only one of WHEN MATCHED and WHEN NOT MATCHED, or with DELETE", Some("10.1"), "\"What's New\", p. xxxvi, and \"MERGE\", 18-89 of the SQL Reference 10.1", false);
const IS_TRUE: Form = form("F571", "IS TRUE and IS FALSE", Some("23"), "\"Boolean Operator IS\", page 38 of chapter 2 of the SQL Language Reference 23ai", false);
const ONLY: Form = form("S111", "ONLY", Some("9.0"), "table_reference::= of SELECT, 17-6, and 15-49 and 17-63 of the SQL Reference 9.0.1", false);
const IS_OF: Form = form("S151", "IS OF", Some("9.0"), "\"IS OF type Conditions\", 5-16 of the SQL Reference 9.0.1", false);
const TREAT: Form = form("S161", "TREAT", Some("9.0"), "\"TREAT\", 6-182 of the SQL Reference 9.0.1", false);
const WITH: Form = form("T121, T122", "WITH", Some("9.0"), "subquery_factoring_clause::= of SELECT, 17-5 of the SQL Reference 9.0.1", false);
const ROLLUP: Form = form("T431", "ROLLUP and CUBE", Some("8.1.5"), "group_by_clause of SELECT, 7-543 of the SQL Reference 8.1.5", true);
const GROUPING_SETS: Form = form("T431, T432", "GROUPING SETS", Some("9.0"), "group_by_clause of SELECT, 17-9 of the SQL Reference 9.0.1", true);
const OVER: Form = form("T611", "the analytic functions (OVER)", Some("8.1.6"), "\"Analytic Functions\", 4-8 of the SQL Reference 8.1.6", true);
const WITHIN_GROUP: Form = form("T612", "WITHIN GROUP", Some("9.0"), "CUME_DIST, 6-43 of the SQL Reference 9.0.1", true);
const NATIONAL: Form = form("F421", "national character literals (N'text')", Some("8.0.5"), "\"Text\", 2-3 of the Oracle8 SQL Reference 8.0", false);
const WIDTH_BUCKET: Form = form("T612", "WIDTH_BUCKET", Some("9.0"), "\"WIDTH_BUCKET\", 6-198 of the SQL Reference 9.0.1", false);

/// Oracle's own SQL.
const fn oracle(what: &'static str, since: &'static str, page: &'static str) -> Form {
    form("", what, Some(since), page, false)
}
const SAMPLE: Form = oracle("SAMPLE", "8.1.5", "sample_clause::= of SELECT, 7-542 of the SQL Reference 8.1.5");
const SIBLINGS: Form = oracle("ORDER SIBLINGS BY", "9.0", "order_by_clause::= of SELECT, 17-10, and 17-22 of the SQL Reference 9.0.1");
const INSERT_ALL: Form = oracle("the multitable INSERT (INSERT ALL and INSERT FIRST)", "9.0", "multi_table_insert::= of INSERT, 16-56 of the SQL Reference 9.0.1");
const FLASHBACK: Form = oracle("the flashback query (AS OF SCN and AS OF TIMESTAMP)", "9.2", "\"What's New\" and flashback_clause::= of SELECT, 18-4 and 18-6 of the SQL Reference 9.2");
const VERSIONS: Form = oracle("the versions query (VERSIONS BETWEEN)", "10.1", "\"What's New\", p. xxxvi, and flashback_query_clause::= of SELECT, 19-6 of the SQL Reference 10.1");
const MODEL: Form = oracle("MODEL", "10.1", "\"What's New\", p. xxxvi, and model_clause::= of SELECT, 19-10 of the SQL Reference 10.1");
const NOCYCLE: Form = oracle("CONNECT BY NOCYCLE", "10.1", "hierarchical_query_clause::=, 9-3 of the SQL Reference 10.1");
const CONNECT_BY_ROOT: Form = oracle("CONNECT_BY_ROOT", "10.1", "\"Hierarchical Operators\", 4-6 of the SQL Reference 10.1");
const LOG_ERRORS: Form = oracle("LOG ERRORS", "10.2", "\"What's New\" and error_logging_clause::= of INSERT, 17-44 of the SQL Reference 10.2");
const PIVOT: Form = oracle("PIVOT and UNPIVOT", "11.1", "\"What's New\" and pivot_clause::= and unpivot_clause::= of SELECT, 19-7 of the SQL Language Reference 11.1");
const SKIP_LOCKED: Form = oracle("SKIP LOCKED", "11.1", "for_update_clause of SELECT, 19-13 of the SQL Language Reference 11.1");
const RECURSIVE_WITH: Form = oracle("the recursive WITH (a list of columns after the name of a query)", "11.2", "\"What's New\" and subquery_factoring_clause::= of SELECT, 19-5 of the SQL Language Reference 11.2");
const WITH_FUNCTION: Form = oracle("FUNCTION and PROCEDURE in WITH", "12.1", "\"Changes in This Release\" and plsql_declarations of SELECT, 19-17 of the SQL Language Reference 12.1");
const LATERAL: Form = oracle("LATERAL", "12.1", "\"Changes in This Release\" and LATERAL of SELECT, 19-22 of the SQL Language Reference 12.1");
const APPLY: Form = oracle("CROSS APPLY and OUTER APPLY", "12.1", "\"Changes in This Release\" and cross_outer_apply_clause of SELECT, 19-32 of the SQL Language Reference 12.1");
const ROW_LIMITING: Form = oracle("OFFSET and FETCH FIRST or NEXT in a query", "12.1", "\"Changes in This Release\" and row_limiting_clause of SELECT, 19-41 of the SQL Language Reference 12.1");
const MATCH_RECOGNIZE: Form = oracle("MATCH_RECOGNIZE", "12.1", "\"Changes in This Release\" and row_pattern_clause of SELECT, 19-44 of the SQL Language Reference 12.1");
const IS_JSON: Form = oracle("IS JSON", "12.1", "\"Changes in This Release\" and \"IS JSON Condition\", 6-21 of the SQL Language Reference 12.1");
const JSON_TABLE: Form = oracle("JSON_TABLE", "12.1", "\"Changes in This Release\" and \"JSON_TABLE\", 7-154 of the SQL Language Reference 12.1");
const WINDOW: Form = oracle("the WINDOW clause", "20", "\"What's New\", p. xxxii, of the SQL Language Reference 20c: window_clause of SELECT");
const GRAPH_TABLE: Form = oracle("GRAPH_TABLE", "23", "\"GRAPH_TABLE Operator\", page 18 of chapter 4 of the SQL Language Reference 23ai");
const NO_FROM: Form = oracle("SELECT without FROM", "23", "\"SELECT Without FROM Clause\", p. iii of \"Changes in This Release\" of the SQL Language Reference 23ai");
const DIRECT_JOIN: Form = oracle("FROM or USING of UPDATE and DELETE (direct joins)", "23", "from_using_clause::= of DELETE, page 221 of chapter 15, and of UPDATE, page 152 of chapter 19 of the SQL Language Reference 23ai");
const OLD_NEW: Form = oracle("OLD and NEW in RETURNING", "23", "returning_clause::= of UPDATE, page 154 of chapter 19 of the SQL Language Reference 23ai");
const GROUP_BY_ALL: Form = oracle("GROUP BY ALL", "23", "group_by_clause of SELECT, page 86 of chapter 19 of the SQL Language Reference 23ai");
const QUALIFY: Form = oracle("QUALIFY", "26", "qualify_clause::= of SELECT, page 58 of chapter 19 of the SQL Language Reference 26ai");

/// The built-in types of Oracle, after AS of CAST.
const BUILT_IN: &[&str] = &[
    "CHAR", "CHARACTER", "VARCHAR", "VARCHAR2", "NCHAR", "NVARCHAR2", "NUMBER", "NUMERIC", "DECIMAL", "DEC", "INTEGER", "INT",
    "SMALLINT", "FLOAT", "REAL", "DOUBLE", "DATE", "RAW", "ROWID", "UROWID", "TIMESTAMP", "INTERVAL", "BINARY_FLOAT",
    "BINARY_DOUBLE", "LONG", "CLOB", "BLOB", "NCLOB", "NATIONAL",
];

/// A word, string or sign of a statement, in upper case, and its first token.
struct Lexeme {
    text: String,
    token: TokenRef,
}

/// The lexemes of an SQL statement, without the blocks of PL/SQL in it, which the database
/// parses: the tokens between spaces, with each parenthesis, comma, equals sign and semicolon apart.
fn lexemes(statement: &Rc<Tree>) -> Vec<Lexeme> {
    fn collect(tree: &Rc<Tree>, out: &mut Vec<Option<TokenRef>>) {
        if tree.is_node_named("plsqlBlockStatement") {
            out.push(None);
            return;
        }
        if let Some(t) = tree.token() {
            let blank = t.has_tag(Tag::WHITESPACE) || t.has_tag(Tag::END_OF_LINE) || t.has_tag(Tag::COMMENT);
            out.push((!blank && t.has_tag(Tag::PROGRAM_TEXT_AREA)).then(|| t.clone()));
        }
        for c in tree.children() {
            collect(&c, out);
        }
    }
    let mut tokens = Vec::new();
    collect(statement, &mut tokens);
    let mut out: Vec<Lexeme> = Vec::new();
    let mut joined = false;
    for token in tokens {
        let Some(token) = token else {
            joined = false;
            continue;
        };
        let text = token.text().to_uppercase();
        let sign = matches!(text.as_str(), "(" | ")" | "," | "=" | ";");
        match out.last_mut() {
            Some(last) if joined && !sign => last.text.push_str(&text),
            _ => out.push(Lexeme { text, token }),
        }
        joined = !sign;
    }
    out
}

/// Where a parenthesis of a statement is: in the list of a SELECT, in VALUES, or elsewhere.
#[derive(Clone, Copy, PartialEq)]
enum Place {
    SelectList,
    Values,
    Other,
}

/// The forms of an SQL statement, with where each is.
pub(super) fn forms(statement: &Rc<Tree>) -> Vec<(TokenRef, &'static Form)> {
    let l = lexemes(statement);
    let mut out = Vec::new();
    let word = |i: usize| l.get(i).map(|x| x.text.as_str()).unwrap_or("");
    let string = |i: usize| word(i).starts_with('\'');
    // The lexemes up to the parenthesis which closes the one at i.
    let inside = |i: usize| {
        let mut depth = 0;
        let mut end = i;
        for (j, x) in l.iter().enumerate().skip(i) {
            match x.text.as_str() {
                "(" => depth += 1,
                ")" => depth -= 1,
                _ => {}
            }
            end = j;
            if depth == 0 {
                break;
            }
        }
        i + 1..end
    };
    // Whether a word is in the parentheses at i, not in deeper ones.
    let at_top = |i: usize, w: &str| {
        let mut depth = 0;
        inside(i).any(|j| {
            match word(j) {
                "(" => depth += 1,
                ")" => depth -= 1,
                x => return depth == 0 && x == w,
            }
            false
        })
    };
    // The statement after AT and the name of a database.
    let first = if word(0) == "AT" { word(2) } else { word(0) };
    let start = if word(0) == "AT" { 2 } else { 0 };
    let mut places = vec![Place::Other];
    for i in 0..l.len() {
        let here = |f: &'static Form| (l[i].token.clone(), f);
        let place = *places.last().unwrap_or(&Place::Other);
        // The word after the parenthesis which closes the one at j.
        let after = |j: usize| word(inside(j).end + 1);
        // Whether a word is in the statement after i, out of parentheses, before the end of the
        // query (a closing parenthesis, or a set operator for a SELECT).
        let ahead = |i: usize, w: &str, query: bool| {
            let mut depth = 0;
            for j in i + 1..l.len() {
                match word(j) {
                    "(" => depth += 1,
                    ")" if depth == 0 => return false,
                    ")" => depth -= 1,
                    "UNION" | "INTERSECT" | "MINUS" | "EXCEPT" if query && depth == 0 => return false,
                    x if depth == 0 && x == w => return true,
                    _ => {}
                }
            }
            false
        };
        match word(i) {
            "SELECT" => {
                *places.last_mut().unwrap() = Place::SelectList;
                if !ahead(i, "FROM", true) {
                    out.push(here(&NO_FROM));
                }
            }
            "FROM" | "INTO" if place == Place::SelectList => *places.last_mut().unwrap() = Place::Other,
            "(" => {
                let subquery = matches!(word(i + 1), "SELECT" | "WITH");
                if subquery && place == Place::SelectList {
                    out.push(here(&SCALAR));
                } else if subquery && place == Place::Values {
                    out.push(here(&SCALAR_IN_VALUES));
                }
                let values = i > 0 && word(i - 1) == "VALUES";
                places.push(if subquery { Place::Other } else if values { Place::Values } else { place });
            }
            ")" if places.len() > 1 => {
                places.pop();
            }
            "SUBSTRING" if word(i + 1) == "(" && at_top(i + 1, "FROM") => out.push(here(&SUBSTRING)),
            "POSITION" if word(i + 1) == "(" && at_top(i + 1, "IN") => out.push(here(&POSITION)),
            "TRIM" if word(i + 1) == "(" => out.push(here(&TRIM)),
            "EXCEPT" => out.push(here(&EXCEPT)),
            "INTERSECT" | "MINUS" if word(i + 1) == "ALL" => out.push(here(&EXCEPT)),
            "DATE" | "TIMESTAMP" if string(i + 1) => out.push(here(&DATETIME_LITERAL)),
            "CURRENT_DATE" | "CURRENT_TIMESTAMP" | "LOCALTIMESTAMP" => out.push(here(&CURRENT_DATE)),
            "INTERVAL" if string(i + 1) => out.push(here(&INTERVAL_LITERAL)),
            "CAST" if word(i + 1) == "(" => {
                let r = inside(i + 1);
                let mut depth = 0;
                let to_built_in = r.into_iter().any(|j| {
                    match word(j) {
                        "(" => depth += 1,
                        ")" => depth -= 1,
                        "AS" if depth == 0 => return BUILT_IN.contains(&word(j + 1)),
                        _ => {}
                    }
                    false
                });
                if to_built_in {
                    out.push(here(&CAST));
                }
            }
            "DEFAULT"
                if matches!(first, "INSERT" | "UPDATE" | "MERGE")
                    && i > 0
                    && matches!(word(i - 1), "(" | "," | "=")
                    && matches!(word(i + 1), "" | ")" | "," | "WHERE" | "RETURNING" | "RETURN" | "WHEN" | "DELETE") =>
            {
                out.push(here(&DEFAULT))
            }
            "CASE" if i > 0 && word(i - 1) == "END" => {}
            "CASE" if word(i + 1) == "WHEN" => out.push(here(&SEARCHED_CASE)),
            "CASE" => out.push(here(&SIMPLE_CASE)),
            "NULLIF" | "COALESCE" if word(i + 1) == "(" => out.push(here(&NULLIF)),
            "AT" if (word(i + 1) == "TIME" && word(i + 2) == "ZONE") || word(i + 1) == "LOCAL" => out.push(here(&TIME_ZONE)),
            "MERGE" if i == start => {
                out.push(here(&MERGE));
                let matched = (0..l.len()).any(|j| word(j) == "WHEN" && word(j + 1) == "MATCHED");
                let not_matched = (0..l.len()).any(|j| word(j) == "WHEN" && word(j + 1) == "NOT" && word(j + 2) == "MATCHED");
                let delete = (0..l.len()).any(|j| word(j) == "DELETE");
                if !matched || !not_matched || delete {
                    out.push(here(&MERGE_10_1));
                }
            }
            "IS" if matches!(word(i + 1), "TRUE" | "FALSE") || (word(i + 1) == "NOT" && matches!(word(i + 2), "TRUE" | "FALSE")) => {
                out.push(here(&IS_TRUE))
            }
            "IS" if word(i + 1) == "OF" || (word(i + 1) == "NOT" && word(i + 2) == "OF") => out.push(here(&IS_OF)),
            "ONLY" if word(i + 1) == "(" => out.push(here(&ONLY)),
            "TREAT" if word(i + 1) == "(" => out.push(here(&TREAT)),
            "WITH" if word(i + 2) == "AS" && word(i + 3) == "(" => out.push(here(&WITH)),
            "WITH" if word(i + 2) == "(" && after(i + 2) == "AS" => {
                out.push(here(&WITH));
                out.push(here(&RECURSIVE_WITH));
            }
            // The other queries of WITH, after a comma.
            "," if word(i + 2) == "(" && after(i + 2) == "AS" && word(inside(i + 2).end + 2) == "(" => out.push(here(&RECURSIVE_WITH)),
            "WITH" if matches!(word(i + 1), "FUNCTION" | "PROCEDURE") => out.push(here(&WITH_FUNCTION)),
            "SAMPLE" if matches!(word(i + 1), "(" | "BLOCK") => out.push(here(&SAMPLE)),
            "ORDER" if word(i + 1) == "SIBLINGS" => out.push(here(&SIBLINGS)),
            "INSERT" if i == start && matches!(word(i + 1), "ALL" | "FIRST") => out.push(here(&INSERT_ALL)),
            "AS" if word(i + 1) == "OF" && matches!(word(i + 2), "SCN" | "TIMESTAMP") => out.push(here(&FLASHBACK)),
            "VERSIONS" if word(i + 1) == "BETWEEN" => out.push(here(&VERSIONS)),
            "MODEL" if (i + 1..l.len()).any(|j| word(j) == "DIMENSION" && word(j + 1) == "BY") => out.push(here(&MODEL)),
            "CONNECT" if word(i + 1) == "BY" && word(i + 2) == "NOCYCLE" => out.push(here(&NOCYCLE)),
            "CONNECT_BY_ROOT" => out.push(here(&CONNECT_BY_ROOT)),
            "LOG" if word(i + 1) == "ERRORS" => out.push(here(&LOG_ERRORS)),
            "PIVOT" if matches!(word(i + 1), "(" | "XML") => out.push(here(&PIVOT)),
            "UNPIVOT" if matches!(word(i + 1), "(" | "INCLUDE" | "EXCLUDE") => out.push(here(&PIVOT)),
            "SKIP" if word(i + 1) == "LOCKED" => out.push(here(&SKIP_LOCKED)),
            "LATERAL" if word(i + 1) == "(" => out.push(here(&LATERAL)),
            "CROSS" | "OUTER" if word(i + 1) == "APPLY" => out.push(here(&APPLY)),
            // Not the FETCH statement of the precompiler (FETCH NEXT C, FETCH NEXT ROWSET FROM C FOR n
            // ROWS): FETCH FIRST or NEXT [n [PERCENT]] ROW or ROWS.
            "FETCH" if i > start && matches!(word(i + 1), "FIRST" | "NEXT") && (i + 2..i + 5).any(|j| matches!(word(j), "ROW" | "ROWS")) => {
                out.push(here(&ROW_LIMITING))
            }
            "OFFSET" if matches!(word(i + 2), "ROW" | "ROWS") => out.push(here(&ROW_LIMITING)),
            "MATCH_RECOGNIZE" if word(i + 1) == "(" => out.push(here(&MATCH_RECOGNIZE)),
            "IS" if word(i + 1) == "JSON" || (word(i + 1) == "NOT" && word(i + 2) == "JSON") => out.push(here(&IS_JSON)),
            "JSON_TABLE" if word(i + 1) == "(" => out.push(here(&JSON_TABLE)),
            "WINDOW" if word(i + 2) == "AS" && word(i + 3) == "(" => out.push(here(&WINDOW)),
            "GRAPH_TABLE" if word(i + 1) == "(" => out.push(here(&GRAPH_TABLE)),
            "UPDATE" | "DELETE" if i == start => {
                // DELETE [FROM] table: a FROM or USING after it joins (23ai).
                let from = if word(i + 1) == "FROM" { i + 1 } else { i };
                if ahead(from, "FROM", false) || ahead(from, "USING", false) {
                    out.push(here(&DIRECT_JOIN));
                }
            }
            "OLD" | "NEW"
                if i > 0
                    && matches!(word(i - 1), "RETURNING" | "RETURN" | ",")
                    && (0..i).any(|j| matches!(word(j), "RETURNING" | "RETURN"))
                    && !matches!(word(i + 1), "INTO" | "," | "") =>
            {
                out.push(here(&OLD_NEW))
            }
            "GROUP" if word(i + 1) == "BY" && word(i + 2) == "ALL" => out.push(here(&GROUP_BY_ALL)),
            // Not the QUALIFY function of the analytic views (12.2).
            "QUALIFY" if word(i + 1) != "(" => out.push(here(&QUALIFY)),
            "ROLLUP" | "CUBE" if word(i + 1) == "(" => out.push(here(&ROLLUP)),
            "GROUPING" if word(i + 1) == "SETS" => out.push(here(&GROUPING_SETS)),
            "OVER" if word(i + 1) == "(" => out.push(here(&OVER)),
            "WITHIN" if word(i + 1) == "GROUP" => out.push(here(&WITHIN_GROUP)),
            "WIDTH_BUCKET" if word(i + 1) == "(" => out.push(here(&WIDTH_BUCKET)),
            w if w.starts_with("N'") => out.push(here(&NATIONAL)),
            _ => {}
        }
    }
    out
}

/// The words of an SQL statement which the grammar may take as names but are not: DATE, TIMESTAMP
/// and INTERVAL which begin a literal, DEFAULT as a value of INSERT and UPDATE, and AT TIME ZONE and
/// AT LOCAL; PRIOR of CONNECT BY, ALL of INSERT ALL and GROUP BY ALL, and FROM and USING of
/// UPDATE and DELETE which join (23ai).
pub(super) fn not_names(statement: &Rc<Tree>) -> Vec<TokenRef> {
    let l = lexemes(statement);
    let word = |i: usize| l.get(i).map(|x| x.text.as_str()).unwrap_or("");
    let start = if word(0) == "AT" { 2 } else { 0 };
    let literal = |i: usize| matches!(word(i), "DATE" | "TIMESTAMP" | "INTERVAL") && word(i + 1).starts_with('\'');
    let time_zone = |i: usize| word(i) == "AT" && matches!(word(i + 1), "TIME" | "LOCAL");
    let hierarchical = (0..l.len()).any(|i| word(i) == "CONNECT" && word(i + 1) == "BY");
    let all = |i: usize| {
        word(i) == "ALL" && ((i == start + 1 && word(start) == "INSERT") || (i >= 2 && word(i - 2) == "GROUP" && word(i - 1) == "BY"))
    };
    // FROM and USING out of parentheses after the table of UPDATE and DELETE.
    let joining = |i: usize| {
        let target = if word(start + 1) == "FROM" { start + 1 } else { start };
        matches!(word(start), "UPDATE" | "DELETE") && i > target && matches!(word(i), "FROM" | "USING") && {
            let depth: i32 = (target..i).map(|j| match word(j) { "(" => 1, ")" => -1, _ => 0 }).sum();
            depth == 0
        }
    };
    let words = (0..l.len()).flat_map(|i| match () {
        _ if literal(i) => i..i + 1,
        _ if time_zone(i) && word(i + 1) == "LOCAL" => i..i + 2,
        _ if time_zone(i) => i..(i + 3).min(l.len()),
        _ if hierarchical && word(i) == "PRIOR" => i..i + 1,
        _ if all(i) || joining(i) => i..i + 1,
        _ => i..i,
    });
    let defaults = forms(statement).into_iter().filter(|(_, f)| f.id == DEFAULT.id).map(|(t, _)| t);
    words.map(|i| l[i].token.clone()).chain(defaults).collect()
}

/// Whether a node is the alias of a table after AS: in FROM, and after the table of UPDATE, DELETE
/// and MERGE.
pub(super) fn is_table_as(node: &Rc<Tree>) -> bool {
    let named = ["tableReference", "updateStatement", "deleteStatement", "mergeTargetCorr"].iter().any(|n| node.is_node_named(n));
    named && node.child_tokens().iter().any(|t| t.text().eq_ignore_ascii_case("AS"))
}
