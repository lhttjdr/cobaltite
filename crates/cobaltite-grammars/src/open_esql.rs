//! OpenESQL, the SQL precompiler of Micro Focus, for strict mode (`--sql openesql`), by the pages
//! of Visual COBOL 11.0 (Japanese, `reference/micro-focus/visual-cobol-11.0-ja`, and amc VC110).
//!
//! - Its keywords "cannot be used in the program for other purposes" (BKDBDBESQLS010:
//!   "これらのキーワードはプログラム内で他の用途に使用することはできません"). The list is that of
//!   HRDBRHESQL14: the words OpenESQL recognizes, and those which the ODBC specification reserves
//!   for ODBC function calls. The page is the same in Visual COBOL 6.0, 10.0 and 11.0, in Japanese,
//!   and in English (the topic "Keywords" of Visual COBOL 11.0 for Eclipse, docs.rocketsoftware.com).
//!   They are reported as names in SQL: of cursors, statements and databases, and of database
//!   objects. Not as host variables, as the pages themselves have `PREPARE stmt1 FROM :statement`
//!   (HRDBRHESQL0M), `DESCRIBE stmt1 INTO :sqlda` (HRDBRHESQL0C) and `GET HENV INTO :HENV`
//!   (HRDBRHESQL27); nor in double quotes, where a name is no word.
//! - Other SQL is not checked: INSERT and UPDATE go to the ODBC driver as they are, whose
//!   documents give their syntax (HRDBRHESQL0K, HRDBRHESQL11), and only with the directive
//!   SQL(CHECK) is each statement sent to the database when compiling (HRDBRHSQLO09; NOCHECK is
//!   the default).

use std::rc::Rc;

use cobaltite_core::data::TokenRef;
use cobaltite_core::trees::Tree;

/// Where the pages are.
const PAGES: &str = "HRDBRHESQL14 and BKDBDBESQLS010 of Visual COBOL 11.0";

/// Host variables, which may have the names of keywords.
const HOST_VARIABLES: &[&str] = &["hostParameterName", "bareHostParameterName"];

/// The names in SQL which the keywords cannot be: of cursors, statements, descriptors and
/// databases, which are for the precompiler, and of database objects (a table, its schema and
/// alias, a column of DECLARE TABLE, of the list of INSERT or of SET, and the alias of a column).
const NAME_PLACES: &[&str] = &[
    "cursorName", "statementName", "descriptorName", "databaseName", "tableName", "schemaName", "catalogName", "correlationName",
    "columnAlias", "columnName", "insertColumns", "assignmentTargets",
];

/// The statements whose own identifier is the name of a prepared statement: PREPARE s FROM
/// and EXECUTE s.
const NAMING_STATEMENTS: &[&str] = &["prepareStatement", "executeStatement"];

/// The text of a name, and whether it is delimited (in double quotes or brackets).
fn name_of(identifier: &Rc<Tree>) -> (String, bool) {
    let delimited = identifier.children().iter().any(|c| c.is_node_named("delimitedIdentifier"));
    (identifier.program_text().trim().to_uppercase(), delimited)
}

/// Why OpenESQL does not take the word as a name, if it is one of its keywords.
fn said(word: &str) -> Option<String> {
    if OPENESQL.contains(&word) {
        Some(format!("{word}: a keyword of OpenESQL, which it does not take as a name in SQL ({PAGES})."))
    } else if ODBC.contains(&word) {
        Some(format!("{word}: reserved for ODBC function calls by the ODBC specification, so OpenESQL does not take it as a name in SQL ({PAGES})."))
    } else {
        None
    }
}

/// The keywords of OpenESQL which the program has as names in SQL, with where they are.
pub fn objections(tree: &Rc<Tree>) -> Vec<(TokenRef, String)> {
    let mut out = Vec::new();
    // The node; whether it is in SQL, in a host variable, and in a place of names.
    let mut todo = vec![(tree.clone(), false, false, false)];
    while let Some((node, in_sql, in_host, in_place)) = todo.pop() {
        let in_sql = in_sql || node.is_node_named("execSQLStatement");
        let in_host = in_host || HOST_VARIABLES.iter().any(|n| node.is_node_named(n));
        let in_place = in_place || NAME_PLACES.iter().any(|n| node.is_node_named(n));
        if in_sql && node.is_node_named("identifier") {
            let (word, delimited) = name_of(&node);
            if in_place && !in_host && !delimited {
                if let (Some(say), Some(token)) = (said(&word), node.start_token()) {
                    out.push((token, say));
                }
            }
            continue;
        }
        let naming = NAMING_STATEMENTS.iter().any(|n| node.is_node_named(n));
        for c in node.children().into_iter().rev().filter(|c| c.is_node()) {
            let names = naming && c.is_node_named("identifier");
            todo.push((c, in_sql, in_host, in_place || names));
        }
    }
    out
}

/// The words which OpenESQL recognizes, "reserved for future enhancements, or for compatibility
/// with other Embedded SQL implementations" in part (HRDBRHESQL14), as the page has them:
/// COMMITED and UNCOMMITED so spelt.
pub const OPENESQL: &[&str] = &[
    "ALL", "APPLICATION", "ANSI", "AS", "AT", "AUTOCOMMIT", "BEGIN", "BIND", "BROWSE", "BY", "CALL", "CLOSE",
    "COMMIT", "COMMITED", "CONCURRENCY", "CONNECT", "CONNECTION", "CONTINUE", "CUR_BROWSE", "CUR_STANDARD",
    "CURRENT", "CURSOR", "CURSORTYPE", "DATABASE", "DATE", "DBLIBVER", "DECLARE", "DEFAULT", "DELETE", "DESCRIBE",
    "DESCRIPTOR", "DISCONNECT", "DO", "DSN", "DYNAMIC", "END", "EXEC", "EXECSP", "EXECUTE", "ESQL_VERSION",
    "FETCH", "FETCHBUFFER", "FIRST", "FOR", "FORWARD", "FOUND", "FROM", "GET", "GO", "GOTO", "HDBC", "HENV",
    "HOLD", "HOST", "IDENTIFIED", "IMMEDIATE", "IN", "INCLUDE", "INDICATOR", "INOUT", "INPUT", "INSENSITIVE",
    "INTO", "ISARRAY", "ISOLATION", "KEYSET", "LAST", "LIST", "LOCK", "LOCKCC", "LOGINTIME", "MIXED", "NEXT", "NO",
    "NOT", "OF", "OFF", "ON", "ONLY", "OPEN", "OPTCC", "OPTCCVAL", "OPTIMISTIC", "OPTION", "OUT", "OUTPUT",
    "PERFORM", "PREPARE", "PREVIOUS", "PRIOR", "PROMPT", "QUERY", "QUERYTIME", "READ", "READONLY", "RECOMPILE",
    "RELEASE", "REPEATABLE", "RESET", "RETURNING", "ROLLBACK", "SAVE", "SCROLL", "SCROLLOPTION", "SECTION",
    "SELECT", "SENSITIVE", "SERIALIZABLE", "SET", "SQLCA", "SQLERROR", "SQLDA", "SQLSERVER95", "SQLWARNING",
    "STANDARD", "STATEMENT", "STATIC", "TIME", "TIMESTAMP", "TO", "TRAN", "TRANSACTION", "UPDATE", "USER", "USING",
    "UNCOMMITED", "VARIABLES", "WHENEVER", "WITH", "WORK",
];

/// The words which the ODBC specification reserves for ODBC function calls (HRDBRHESQL14).
pub const ODBC: &[&str] = &[
    "ABSOLUTE", "ACTION", "ADA", "ADD", "ALL", "ALLOCATE", "ALTER", "AND", "ANY", "ARE", "AS", "ASC", "ASSERTION",
    "AT", "AUTHORIZATION", "AVG", "BEGIN", "BETWEEN", "BIT", "BIT_LENGTH", "BOTH", "BY", "CASCADE", "CASCADED",
    "CASE", "CAST", "CATALOG", "CHAR", "CHAR_LENGTH", "CHARACTER", "CHARACTER_LENGTH", "CHECK", "CLOSE",
    "COALESCE", "COBOL", "COLLATE", "COLLATION", "COLUMN", "COMMIT", "CONNECT", "CONNECTION", "CONSTRAINT",
    "CONSTRAINTS", "CONTINUE", "CONVERT", "CORRESPONDING", "COUNT", "CREATE", "CROSS", "CURRENT", "CURRENT_DATE",
    "CURRENT_TIME", "CURRENT_TIMESTAMP", "CURRENT_USER", "CURSOR", "DATE", "DAY", "DEALLOCATE", "DEC", "DECIMAL",
    "DECLARE", "DEFAULT", "DEFERRABLE", "DEFERRED", "DELETE", "DESC", "DESCRIBE", "DESCRIPTOR", "DIAGNOSTICS",
    "DISCONNECT", "DISTINCT", "DOMAIN", "DOUBLE", "DROP", "ELSE", "END", "END-EXEC", "ESCAPE", "EXCEPT",
    "EXCEPTION", "EXEC", "EXECUTE", "EXISTS", "EXTERNAL", "EXTRACT", "FALSE", "FETCH", "FIRST", "FLOAT", "FOR",
    "FOREIGN", "FORTRAN", "FOUND", "FROM", "FULL", "GET", "GLOBAL", "GO", "GOTO", "GRANT", "GROUP", "HAVING",
    "HOUR", "IDENTITY", "IMMEDIATE", "IN", "INCLUDE", "INDEX", "INDICATOR", "INITIALLY", "INNER", "INPUT",
    "INSENSITIVE", "INSERT", "INT", "INTEGER", "INTERSECT", "INTERVAL", "INTO", "IS", "ISOLATION", "JOIN", "KEY",
    "LANGUAGE", "LAST", "LEADING", "LEFT", "LEVEL", "LIKE", "LOCAL", "LOWER", "MATCH", "MAX", "MIN", "MINUTE",
    "MODULE", "MONTH", "MUMPS", "NAMES", "NATIONAL", "NATURAL", "NCHAR", "NEXT", "NO", "NONE", "NOT", "NULL",
    "NULLIF", "NUMERIC", "OCTET_LENGTH", "OF", "ON", "ONLY", "OPEN", "OPTION", "OR", "ORDER", "OUTER", "OUTPUT",
    "OVERLAPS", "PAD", "PARTIAL", "PASCAL", "PLI", "POSITION", "PRECISION", "PREPARE", "PRESERVE", "PRIMARY",
    "PRIOR", "PRIVILEGES", "PROCEDURE", "PUBLIC", "READ", "REAL", "REFERENCES", "RELATIVE", "RESTRICT", "REVOKE",
    "RIGHT", "ROLLBACK", "ROWS", "SCHEMA", "SCROLL", "SECOND", "SECTION", "SELECT", "SEQUENCE", "SESSION",
    "SESSION_USER", "SET", "SIZE", "SMALLINT", "SOME", "SPACE", "SQL", "SQLCA", "SQLCODE", "SQLERROR", "SQLSTATE",
    "SQLWARNING", "SUBSTRING", "SUM", "SYSTEM_USER", "TABLE", "TEMPORARY", "THEN", "TIME", "TIMESTAMP",
    "TIMEZONE_HOUR", "TIMEZONE_MINUTE", "TO", "TRAILING", "TRANSACTION", "TRANSLATE", "TRANSLATION", "TRIM",
    "TRUE", "UNION", "UNIQUE", "UNKNOWN", "UPDATE", "UPPER", "USAGE", "USER", "USING", "VALUE", "VALUES",
    "VARCHAR", "VARYING", "VIEW", "WHEN", "WHENEVER", "WHERE", "WITH", "WORK", "WRITE", "YEAR", "ZONE",
];
