//! The versions of Pro*COBOL, and what came with which, for strict mode: with `--sql oracle:8.0.5`
//! a statement, clause or pseudotype which came later is reported, as the syntax of a later
//! version of a dialect is. The statements are those which the appendix "Embedded SQL Statements
//! and Directives" of each Programmer's Guide describes (`reference/oracle`); the rest is from the
//! lists of new features of the guides.
//!
//! - 1.8 (Precompilers 1.8, appendix F) and 8.0.5 (appendix F, Table F-1 on F-2 and F-3) have the same
//!   23 statements, ALLOCATE of a cursor variable among them (Pro*COBOL 1.8 Supplement: cursor
//!   variables since 1.7).
//! - 8.1.5 adds CALL, the CONTEXT statements, the statements of ANSI dynamic SQL (ALLOCATE,
//!   DEALLOCATE, GET and SET DESCRIPTOR, and DESCRIBE, EXECUTE, FETCH and OPEN with a descriptor of
//!   it), FREE and the LOB statements (appendix F of the 8.1.5 guide, F-1 to F-4); with 8.1.3,
//!   which had no guide of its own, the LOB pseudotypes, SQL-ROWID, RETURNING of INSERT, UPDATE and
//!   DELETE, and `IN SYSDBA MODE` of CONNECT; with 8.1.5 itself `WHENEVER ... DO CALL` (9.2 guide,
//!   "What's New", pp. xxxix to xli). SQL-CONTEXT is in the 8.1.5 guide (4-35), although "What's New"
//!   of 8.1.6 says that it "can now be declared".
//! - 8.1.6 adds ENABLE THREADS (appendix F of the 8.1.6 guide; 9.2 guide, p. xxxviii).
//! - 11.1 adds scrollable cursors (`SCROLL`, and FETCH FIRST, PRIOR, NEXT, LAST, CURRENT, RELATIVE and
//!   ABSOLUTE, 5-14 of the 11.2 guide), the array syntax of Db2 (`FOR :n ROWS` of INSERT, and
//!   `ROWSET` and `FOR n ROWS` of FETCH, Table 7-3 on 7-19), 11.2 guide, pp. xxvii and xxviii, and
//!   the syntax of SQL99 in SELECT, INSERT, DELETE, UPDATE and DECLARE CURSOR, with COMMON_PARSER=YES
//!   ("SQL99 Syntax Support", 2-8, and 14-13 of the 11.1 guide), of which the guide names only the
//!   joins: a JOIN outside PL/SQL is reported before 11.1.
//! - 12.2 takes names of database objects of up to 128 bytes, before it 30 ("Changes in This
//!   Release" of the 12.2 guide, p. xxviii; Release Notes 12.2, p. 1). Host variables and the names
//!   of cursors and statements "can be any length", of which the first 30 (31 for cursors) count
//!   (2-5 and 6-22 of the 10.2 guide), so they are not reported.
//! - 23 adds BOOLEAN, which VAR can give (`EXEC SQL VAR V IS BOOLEAN`: "New Features in Pro*COBOL
//!   Release 23c", 1-2, and 5.4 of the 23 guide).
//! - 26 (23.26.1) adds SQL-VECTOR (4.1.4 and 4.1.4.11 of the 26 guide); REQUEST BEGIN and REQUEST
//!   END came with 23.6, after the guide 23 ("Changes in Pro*COBOL" and 5.10 of the 26 guide).
//!
//! The statements are the same in all the others (appendix E, 9.0 to 23). Not checked: what has no
//! syntax of the precompiler, but only of the SQL of the database (the datetime types of 9.0, A-2
//! of its guide, and JSON of 26, which "cannot" be used "directly", 4.1.3), the rest of the syntax
//! of SQL99, which the guide leaves to the database, COMMON_PARSER, which strict mode does not see,
//! and a BOOLEAN column of DECLARE TABLE, whose columns of the types of Oracle the grammar does not
//! take.
//!
//! The pseudotypes are reported whatever the version if the precompiler is not that of Oracle.

use std::rc::Rc;

use cobaltite_core::data::TokenRef;
use cobaltite_core::trees::Tree;

/// The versions, oldest first. 8.1.7, 12.1 and the others without a guide of their own here are
/// told apart only by what the guides say came with them.
pub const VERSIONS: &[&str] = &[
    "1.8", "8.0.5", "8.1.5", "8.1.6", "8.1.7", "9.0", "9.2", "10.1", "10.2", "11.1", "11.2", "12.1", "12.2", "18", "19", "20", "21",
    "23", "26",
];

/// The version which `--sql oracle` and `sql = "oracle"` stand for without one.
pub const LATEST: &str = "26";

/// The version of [`VERSIONS`] with this name.
pub fn version(name: &str) -> Option<&'static str> {
    VERSIONS.iter().copied().find(|v| *v == name)
}

fn index(version: &str) -> usize {
    VERSIONS.iter().position(|v| *v == version).expect("is a version of Pro*COBOL")
}

/// What came later than a version: what it is, the version, and where the manuals say so.
struct Later {
    what: &'static str,
    since: &'static str,
    page: &'static str,
}

const OF_8_1_5: &str = "appendix F of the Programmer's Guide 8.1.5, F-1 to F-4";
const OF_8_1_3: &str = "\"What's New\" of the Programmer's Guide 9.2, pp. xl and xli";
const OF_11_1: &str = "\"What's New\" of the Programmer's Guide 11.2, pp. xxvii and xxviii, and 5-14";

/// What a node of the SQL of a program is, if it came after 1.8.
fn later_sql(node: &Rc<Tree>) -> Option<Later> {
    let later = |what, since, page| Some(Later { what, since, page });
    match node.name()? {
        "lobStatement" => later("the LOB statements", "8.1.5", OF_8_1_5),
        "contextStatement" => later("CONTEXT ALLOCATE, FREE and USE", "8.1.5", OF_8_1_5),
        "callStatement" => later("CALL", "8.1.5", OF_8_1_5),
        "freeHostStatement" => later("FREE", "8.1.5", OF_8_1_5),
        "allocateDescriptorStatement" | "deallocateDescriptorStatement" | "getDescriptorStatement" | "setDescriptorStatement" => {
            later("the descriptors of ANSI dynamic SQL", "8.1.5", OF_8_1_5)
        }
        "descriptorName" if is_ansi_descriptor(node) => later("the descriptors of ANSI dynamic SQL", "8.1.5", OF_8_1_5),
        "returningClause" => later("RETURNING", "8.1.5", OF_8_1_3),
        "doCall" => later("WHENEVER ... DO CALL", "8.1.5", "\"What's New\" of the Programmer's Guide 9.2, p. xxxix"),
        "connectStatement" if has_word(node, &["SYSDBA", "SYSOPER"]) => later("IN SYSDBA MODE and IN SYSOPER MODE", "8.1.5", OF_8_1_3),
        "enableThreadsStatement" => later("ENABLE THREADS", "8.1.6", "\"What's New\" of the Programmer's Guide 9.2, p. xxxviii"),
        "externalDataType" if node.program_text().trim().eq_ignore_ascii_case("BOOLEAN") => {
            later("BOOLEAN of VAR", "23", "\"New Features in Pro*COBOL Release 23c\" (1-2) and 5.4 of the Programmer's Guide 23")
        }
        // The joins of SQL99, the one feature of its syntax which the guide names; not in PL/SQL.
        "tableReferenceList" if has_word(node, &["JOIN"]) && !in_plsql(node) => {
            later("the joins of SQL99", "11.1", "\"SQL99 Syntax Support\", 2-8 of the Programmer's Guide 11.1")
        }
        "requestStatement" => later("REQUEST BEGIN and REQUEST END", "26", "from 23.6: \"Changes in Pro*COBOL\" and 5.10 of the Programmer's Guide 26"),
        "scrollability" => later("scrollable cursors", "11.1", OF_11_1),
        "fetchOrientation" => later("FETCH FIRST, PRIOR, NEXT, LAST, CURRENT, RELATIVE and ABSOLUTE", "11.1", "5-14 of the Programmer's Guide 11.2"),
        "rowsetClause" | "fetchFor" | "insertRows" => later("the array syntax of Db2", "11.1", "Table 7-3 on 7-19 of the Programmer's Guide 11.2"),
        _ => None,
    }
}

/// A pseudotype of Pro*COBOL which came after 1.8.
fn later_usage(usage: &str) -> Option<Later> {
    let later = |what, since, page| Some(Later { what, since, page });
    match usage {
        "SQL-BLOB" | "SQL-CLOB" | "SQL-NCLOB" | "SQL-BFILE" => later("the LOB pseudotypes", "8.1.5", OF_8_1_3),
        "SQL-ROWID" => later("SQL-ROWID", "8.1.5", OF_8_1_3),
        "SQL-CONTEXT" => later("SQL-CONTEXT", "8.1.5", "4-35 of the Programmer's Guide 8.1.5"),
        "SQL-VECTOR" => later("SQL-VECTOR", "26", "4.1.4 and 4.1.4.11 of the Programmer's Guide 26"),
        _ => None,
    }
}

/// A descriptor of ANSI dynamic SQL, which is named by a literal or a host variable, or after SQL,
/// GLOBAL or LOCAL; those of Oracle dynamic SQL are COBOL items (`USING DESCRIPTOR BIND-DSC`, which
/// 8.0.5 has, 11-29 of its guide).
fn is_ansi_descriptor(node: &Rc<Tree>) -> bool {
    let named = node.children().into_iter().find(|c| c.is_node()).is_some_and(|c| !c.is_node_named("cobolWord"));
    let before = node.parent().map(|p| {
        let all = p.children();
        let at = all.iter().position(|c| Rc::ptr_eq(c, node)).unwrap_or(0);
        all[..at].iter().rev().take_while(|c| !c.is_node()).filter_map(|c| c.token().map(|t| t.text().to_uppercase())).collect::<Vec<_>>()
    });
    named || before.unwrap_or_default().iter().any(|w| matches!(w.as_str(), "SQL" | "GLOBAL" | "LOCAL"))
}

/// Whether one of these words is directly in the node.
fn has_word(node: &Rc<Tree>, words: &[&str]) -> bool {
    node.children().iter().filter_map(|c| c.token()).any(|t| words.iter().any(|w| t.text().eq_ignore_ascii_case(w)))
}

/// The names in SQL which are not of database objects: host variables, and the names of
/// cursors, statements, descriptors and databases, which are for the precompiler ("can be any
/// length", 2-5 and 6-22 of the Programmer's Guide 10.2).
const NOT_OF_OBJECTS: &[&str] =
    &["hostParameterName", "bareHostParameterName", "cursorName", "statementName", "descriptorName", "databaseName"];

/// The longest name of a database object, in bytes, and where the manuals say so: 30 before
/// 12.2, 128 from it.
fn longest_name(version: &str) -> (usize, &'static str) {
    let page = "\"Changes in This Release\" of the Programmer's Guide 12.2, p. xxviii; Release Notes 12.2, p. 1";
    if index(version) >= index("12.2") { (128, page) } else { (30, page) }
}

/// The text of a name, without the quotes or brackets of a delimited one.
fn name_text(identifier: &Rc<Tree>) -> String {
    let text = identifier.program_text();
    let text = text.trim();
    let delimited = identifier.children().iter().any(|c| c.is_node_named("delimitedIdentifier"));
    if delimited && text.len() >= 2 { text[1..text.len() - 1].to_string() } else { text.to_string() }
}

/// What the program has which came after `version`, or which is too long for it, with where it is.
pub fn objections(tree: &Rc<Tree>, version: &str) -> Vec<(TokenRef, String)> {
    let at = index(version);
    let (longest, of_longest) = longest_name(version);
    let mut out = Vec::new();
    let mut todo = vec![(tree.clone(), false, false)];
    while let Some((node, in_sql, not_of_objects)) = todo.pop() {
        let in_sql = in_sql || node.is_node_named("execSQLStatement");
        let not_of_objects = not_of_objects || NOT_OF_OBJECTS.iter().any(|n| node.is_node_named(n));
        if in_sql && !not_of_objects && node.is_node_named("identifier") {
            let name = name_text(&node);
            if let Some(token) = node.start_token().filter(|_| name.len() > longest) {
                let say = format!(
                    "Pro*COBOL {version} takes names of database objects of up to {longest} bytes, and {name} has {} ({of_longest}).",
                    name.len()
                );
                out.push((token, say));
            }
            continue;
        }
        let later = if in_sql { later_sql(&node) } else { None };
        let later = later.or_else(|| {
            node.is_node_named("usageOperand").then(|| later_usage(&node.program_text().trim().to_uppercase())).flatten()
        });
        if let Some(l) = later.filter(|l| index(l.since) > at) {
            if let Some(token) = node.start_token() {
                let text = format!(
                    "Pro*COBOL {version} does not have {}, which came with {} ({}).",
                    l.what, l.since, l.page
                );
                out.push((token, text));
            }
            // What is in it is not reported again.
            continue;
        }
        for c in node.children().into_iter().rev().filter(|c| c.is_node()) {
            todo.push((c, in_sql, not_of_objects));
        }
    }
    out
}

/// The pseudotypes of Pro*COBOL in a program whose precompiler is not that of Oracle: they are
/// not COBOL, but for its precompiler (Table 4-6 on 4-12 of the Programmer's Guide 10.2).
pub fn pseudotypes(tree: &Rc<Tree>) -> Vec<(TokenRef, String)> {
    let mut out = Vec::new();
    let mut todo = vec![tree.clone()];
    while let Some(node) = todo.pop() {
        if node.is_node_named("sqlPseudotype") {
            if let Some(token) = node.start_token() {
                let word = node.program_text().trim().to_uppercase();
                out.push((token, format!("{word}: a pseudotype of Pro*COBOL, only with its precompiler (--sql oracle).")));
            }
            continue;
        }
        todo.extend(node.children().into_iter().rev().filter(|c| c.is_node()));
    }
    out
}

/// Whether the node is in a block of PL/SQL, which the database parses.
fn in_plsql(node: &Rc<Tree>) -> bool {
    std::iter::successors(node.parent(), |t| t.parent()).any(|t| t.is_node_named("plsqlBlockStatement"))
}
