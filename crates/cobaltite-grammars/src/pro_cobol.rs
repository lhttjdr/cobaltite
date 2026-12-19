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
//! - 8.0.5 adds WITH HOLD of DECLARE CURSOR ("Starting with Pro*COBOL 8.0", 8-5 of its guide; the
//!   Precompilers 1.8 have no HOLD).
//! - 8.1.6 adds ENABLE THREADS (appendix F of the 8.1.6 guide; 9.2 guide, p. xxxviii).
//! - 11.1 adds scrollable cursors (`SCROLL`, and FETCH FIRST, PRIOR, NEXT, LAST, CURRENT, RELATIVE and
//!   ABSOLUTE, 5-14 of the 11.2 guide), the array syntax of Db2 (`FOR :n ROWS` of INSERT, and
//!   `ROWSET` and `FOR n ROWS` of FETCH, Table 7-3 on 7-19), 11.2 guide, pp. xxvii and xxviii, and
//!   the syntax of SQL99 in SELECT, INSERT, DELETE, UPDATE and DECLARE CURSOR, with COMMON_PARSER=YES
//!   ("SQL99 Syntax Support", 2-8, and 14-13 of the 11.1 guide), of which the guide names only the
//!   joins: a JOIN outside PL/SQL is reported before 11.1, and from it without COMMON_PARSER=YES,
//!   whose default is NO (see [`Options`]).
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
//! of its guide, and JSON of 26, which "cannot" be used "directly", 4.1.3), beyond the forms of
//! SQL99 which the guide leaves to the database and Oracle's own forms in the same statements (the
//! module `forms`), and a BOOLEAN column of DECLARE TABLE, whose columns of the types of Oracle the grammar does not
//! take.
//!
//! The pseudotypes are reported whatever the version if the precompiler is not that of Oracle.
//!
//! The reserved words of PL/SQL of the release of each version are reported where SQL names a
//! database object, as Pro*COBOL refuses them there, but not with SQLCHECK=NONE of 1.8 and 8.0.5
//! (see [`plsql_reserved`] and [`Options`]); its keywords of appendix
//! B (C before 10.1) are not, as its guides have host variables with these names (docs/input.md).

use std::rc::Rc;

use cobaltite_core::data::TokenRef;
use cobaltite_core::trees::Tree;

mod forms;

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

/// The options of Pro*COBOL which strict mode follows, from outside the sources: its configuration
/// file and command line, here `precompiler-options` of a cobaltite.toml and `--precompiler-option`.
/// SQLCHECK can also be in the program, with EXEC ORACLE OPTION, from there on (14-6 of the
/// Programmer's Guide 10.2); COMMON_PARSER only on the command line (14-13 of the guide 11.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Options {
    /// SQLCHECK, SYNTAX by default (7-35 of the Programmer's Guide 8.0.5; 14-28 of 10.2).
    pub sqlcheck: SqlCheck,
    /// COMMON_PARSER=YES; NO by default (14-13 of the Programmer's Guide 11.1).
    pub common_parser: bool,
}

/// The levels of SQLCHECK: SEMANTICS is FULL, and SYNTAX is LIMITED; NONE is only of 1.8 and 8.0.5
/// (7-35 of the Programmer's Guide 8.0.5: `SQLCHECK={SEMANTICS|FULL|SYNTAX|LIMITED|NONE}`; from 8.1.5
/// on `{SEMANTICS | FULL | SYNTAX | LIMITED}`, 14-28 of the guide 10.2, the same in 8.1.5, 9.0 and 26).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SqlCheck {
    None,
    Syntax,
    Semantics,
}

impl Options {
    /// Those of none given.
    pub const DEFAULT: Options = Options { sqlcheck: SqlCheck::Syntax, common_parser: false };

    /// Those of the options at each level, `NAME=VALUE`, the lowest level first, for a version.
    pub fn of(levels: &[&[String]], version: &str) -> Result<Options, String> {
        let mut options = Options::DEFAULT;
        for option in levels.iter().flat_map(|l| l.iter()) {
            let Some((name, value)) = option.split_once('=') else { continue };
            let value = value.trim().to_ascii_uppercase();
            match name.trim().to_ascii_uppercase().as_str() {
                "SQLCHECK" => options.sqlcheck = sqlcheck(&value, version)?,
                "COMMON_PARSER" if index(version) < index("11.1") => {
                    return Err(format!(
                        "Pro*COBOL {version} has no option COMMON_PARSER, which came with 11.1 (14-13 and \"SQL99 Syntax Support\", 2-8 of the Programmer's Guide 11.1)."
                    ))
                }
                "COMMON_PARSER" => {
                    options.common_parser = match value.as_str() {
                        "YES" => true,
                        "NO" => false,
                        _ => return Err(format!("COMMON_PARSER={value} is not YES or NO (14-13 of the Programmer's Guide 11.1).")),
                    }
                }
                _ => {}
            }
        }
        Ok(options)
    }
}

/// The level of a value of SQLCHECK in a version.
fn sqlcheck(value: &str, version: &str) -> Result<SqlCheck, String> {
    match value {
        "SEMANTICS" | "FULL" => Ok(SqlCheck::Semantics),
        "SYNTAX" | "LIMITED" => Ok(SqlCheck::Syntax),
        "NONE" if index(version) <= index("8.0.5") => Ok(SqlCheck::None),
        "NONE" => Err(format!(
            "SQLCHECK=NONE is not of Pro*COBOL {version}, whose SQLCHECK is SEMANTICS, FULL, SYNTAX or LIMITED from 8.1.5 on (14-28 of the Programmer's Guide 10.2); 1.8 and 8.0.5 had it (7-35 of the Programmer's Guide 8.0.5)."
        )),
        _ => Err(format!("SQLCHECK={value} is not SEMANTICS, FULL, SYNTAX or LIMITED (14-28 of the Programmer's Guide 10.2).")),
    }
}

/// `EXEC ORACLE OPTION (name=value) END-EXEC` (14-5 of the Programmer's Guide 10.2): the option and
/// its value, in upper case.
fn oracle_option(node: &Rc<Tree>) -> Option<(String, String)> {
    let name = node.child_named("textName").filter(|_| node.is_node_named("execTextDataStatement"))?;
    if !name.program_text().trim().eq_ignore_ascii_case("ORACLE") {
        return None;
    }
    let text: String = node.child_named("text")?.all_text().split_whitespace().collect::<String>().to_uppercase();
    let (name, value) = text.strip_prefix("OPTION(")?.strip_suffix(')')?.split_once('=')?;
    Some((name.to_string(), value.to_string()))
}

/// Whether the node is a join of SQL99 outside PL/SQL.
fn is_sql99_join(node: &Rc<Tree>) -> bool {
    node.is_node_named("tableReferenceList") && has_word(node, &["JOIN"]) && !in_plsql(node)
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
        // E121-17 of SQL:1999, but of the precompiler, before FOR and so not the body of the cursor
        // which COMMON_PARSER has (14-13 of the Programmer's Guide 11.1); not in the Precompilers 1.8.
        "holdability" if has_word(node, &["WITH"]) => later(
            "WITH HOLD of DECLARE CURSOR",
            "8.0.5",
            "\"Starting with Pro*COBOL 8.0\": \"WITH HOLD Clause in DECLARE CURSOR Statements\", 8-5 of the Programmer's Guide 8.0.5",
        ),
        "enableThreadsStatement" => later("ENABLE THREADS", "8.1.6", "\"What's New\" of the Programmer's Guide 9.2, p. xxxviii"),
        "externalDataType" if node.program_text().trim().eq_ignore_ascii_case("BOOLEAN") => {
            later("BOOLEAN of VAR", "23", "\"New Features in Pro*COBOL Release 23c\" (1-2) and 5.4 of the Programmer's Guide 23")
        }
        // The built-in data types of Oracle (oracleType of SQL.kg), by the SQL Reference of the
        // release which first has each.
        "nationalType" => later("NCHAR and NVARCHAR2", "8.0.5", "\"NCHAR Datatype\" and \"NVARCHAR2 Datatype\", 2-8 and 2-9 of the Oracle8 SQL Reference 8.0"),
        "lobType" => later("BLOB, CLOB, NCLOB and BFILE", "8.0.5", "\"BFILE Datatype\" to \"NCLOB Datatype\", 2-17 and 2-18 of the Oracle8 SQL Reference 8.0"),
        "urowidType" => later("UROWID", "8.1.5", "\"UROWID Datatype\", 2-23 of the Oracle8i SQL Reference 8.1.5"),
        "lengthSemantics" => later("BYTE and CHAR after the size of a column", "9.0", "character_datatypes::=, 2-3 of the Oracle9i SQL Reference 9.0.1"),
        "timestampType" => later("TIMESTAMP", "9.0", "datetime_datatypes::= and \"TIMESTAMP Datatype\", 2-3 and 2-20 of the Oracle9i SQL Reference 9.0.1"),
        "intervalType" => later("INTERVAL YEAR TO MONTH and INTERVAL DAY TO SECOND", "9.0", "\"INTERVAL YEAR TO MONTH Datatype\", 2-22 of the Oracle9i SQL Reference 9.0.1"),
        "binaryFloatingType" => later("BINARY_FLOAT and BINARY_DOUBLE", "10.1", "\"Floating-Point Numbers\", 2-14 of the SQL Reference 10g Release 1"),
        "jsonType" => later("the JSON data type", "20", "\"JSON Data Type\", 2-31 of the SQL Language Reference 20c"),
        "booleanType" => later("the BOOLEAN data type", "23", "\"Boolean Data Type\", page 34 of chapter 2 of the SQL Language Reference 23ai"),
        "vectorType" => later("the VECTOR data type", "23", "\"Vector Data Type\", page 39 of chapter 2 of the SQL Language Reference 23ai"),
        // The SQL/JSON functions JSON_VALUE, JSON_QUERY and JSON_EXISTS, and each part of them, as the
        // diagrams of the SQL Language Reference of each release have it (json_value::= and the pages
        // of its clauses 7-162 of 12.1 to 266 of 26; json_query::= 7-147 of 12.1 to 229 of 26;
        // json_exists_condition::= 6-24 of 12.1 to 34 of 26). In a block of PL/SQL they are of 12.2.
        "jsonValue" => later("JSON_VALUE", "12.1", "\"JSON_VALUE\", 7-162 of the SQL Language Reference 12.1"),
        "jsonQuery" => later("JSON_QUERY", "12.1", "\"JSON_QUERY\", 7-147 of the SQL Language Reference 12.1"),
        "jsonExists" => later("JSON_EXISTS", "12.1", "\"JSON_EXISTS Condition\", 6-24 of the SQL Language Reference 12.1"),
        "jsonValueOnEmpty" => later("ON EMPTY of JSON_VALUE", "12.2", "\"JSON_VALUE\", 7-176 of the SQL Language Reference 12.2"),
        "jsonQueryOnEmpty" => later("ON EMPTY of JSON_QUERY", "12.2", "\"JSON_QUERY\", 7-161 of the SQL Language Reference 12.2"),
        "jsonEmptyOf" => {
            later("EMPTY ARRAY and EMPTY OBJECT of JSON_QUERY", "12.2", "\"JSON_QUERY\", 7-161 of the SQL Language Reference 12.2")
        }
        "jsonPassing" if node.ancestor("jsonExists").is_some() => {
            later("PASSING of JSON_EXISTS", "12.2", "\"JSON_EXISTS Condition\", 6-33 of the SQL Language Reference 12.2")
        }
        "jsonPassing" if node.ancestor("jsonQuery").is_some() => {
            later("PASSING of JSON_QUERY", "23", "\"JSON_QUERY\", 195 of the SQL Language Reference 23ai")
        }
        "jsonValueType" if node.start_token().is_some_and(|t| t.text().eq_ignore_ascii_case("CLOB")) => {
            later("the CLOB return type of JSON_VALUE", "18", "\"JSON_VALUE\", 7-173 of the SQL Language Reference 18c")
        }
        "jsonObjectInstance" => {
            later("the return type of an object instance of JSON_VALUE", "19", "\"JSON_VALUE\", 180 of the SQL Language Reference 19c")
        }
        "jsonValueOnMismatch" => later("ON MISMATCH of JSON_VALUE", "19", "\"JSON_VALUE\", 180 of the SQL Language Reference 19c"),
        "jsonExistsOnEmpty" => later("ON EMPTY of JSON_EXISTS", "19", "\"JSON_EXISTS Condition\", 26 of the SQL Language Reference 19c"),
        "jsonQueryType" if node.start_token().is_some_and(|t| t.text().eq_ignore_ascii_case("CLOB") || t.text().eq_ignore_ascii_case("BLOB")) => {
            later("the CLOB and BLOB return types of JSON_QUERY", "18", "\"JSON_QUERY\", 7-158 of the SQL Language Reference 18c")
        }
        "jsonTruncateIn" => later("TRUNCATE in the size of VARCHAR2", "18", "\"JSON_VALUE\", 7-173 of the SQL Language Reference 18c"),
        "jsonScalars" => {
            later("ALLOW SCALARS and DISALLOW SCALARS of JSON_QUERY", "20", "\"JSON_QUERY\", 7-170 of the SQL Language Reference 20c")
        }
        "jsonTime" => {
            later("TRUNCATE TIME and PRESERVE TIME of the DATE return type of JSON_VALUE", "20", "\"JSON_VALUE\", 7-193 of the SQL Language Reference 20c")
        }
        "jsonToNumber" => {
            later("ALLOW BOOLEAN TO NUMBER and DISALLOW BOOLEAN TO NUMBER of JSON_VALUE", "21", "\"JSON_VALUE\", 7-190 of the SQL Language Reference 21c")
        }
        "jsonTruncate" => later("TRUNCATE after the size of VARCHAR2", "21", "\"JSON_VALUE\", 7-190 of the SQL Language Reference 21c"),
        "jsonQueryOnMismatch" => later("ON MISMATCH of JSON_QUERY", "21", "\"JSON_QUERY\", 7-167 of the SQL Language Reference 21c"),
        "jsonTypeMode" => later("TYPE ( STRICT | LAX )", "23", "\"JSON_VALUE\", 229 of the SQL Language Reference 23ai"),
        "jsonQuotes" => later("( KEEP | OMIT ) QUOTES", "23", "\"JSON_QUERY\", 195 of the SQL Language Reference 23ai"),
        "jsonValueType" if node.start_token().is_some_and(|t| t.text().eq_ignore_ascii_case("BOOLEAN")) => {
            later("the BOOLEAN return type of JSON_VALUE", "23", "\"JSON_VALUE\", 229 of the SQL Language Reference 23ai")
        }
        "jsonQueryType" if node.start_token().is_some_and(|t| t.text().eq_ignore_ascii_case("JSON") || t.text().eq_ignore_ascii_case("VECTOR")) => {
            later("the JSON and VECTOR return types of JSON_QUERY", "23", "\"JSON_QUERY\", 195 of the SQL Language Reference 23ai")
        }
        // SDO_GEOMETRY is three tokens of the source (SDO, _, GEOMETRY), one keyword of the grammar.
        "jsonValueType" if node.program_text().trim().to_uppercase().starts_with("SDO_GEOMETRY") => {
            later("the DATE, TIMESTAMP and SDO_GEOMETRY return types of JSON_VALUE", "12.2", "\"JSON_VALUE\", 7-176 of the SQL Language Reference 12.2")
        }
        "jsonValueType" if node.start_token().is_some_and(|t| ["DATE", "TIMESTAMP"].iter().any(|w| t.text().eq_ignore_ascii_case(w))) => {
            later("the DATE, TIMESTAMP and SDO_GEOMETRY return types of JSON_VALUE", "12.2", "\"JSON_VALUE\", 7-176 of the SQL Language Reference 12.2")
        }
        // The joins of SQL99, the one feature of its syntax which the guide names; not in PL/SQL.
        "tableReferenceList" if is_sql99_join(node) => {
            later("the joins of SQL99", "11.1", "\"SQL99 Syntax Support\", 2-8 of the Programmer's Guide 11.1")
        }
        "requestStatement" => later("REQUEST BEGIN and REQUEST END", "26", "from 23.6: \"Changes in Pro*COBOL\" and 5.10 of the Programmer's Guide 26"),
        "scrollability" => later("scrollable cursors", "11.1", OF_11_1),
        "fetchOrientation" => later("FETCH FIRST, PRIOR, NEXT, LAST, CURRENT, RELATIVE and ABSOLUTE", "11.1", "5-14 of the Programmer's Guide 11.2"),
        "rowsetClause" | "fetchFor" | "insertRows" => later("the array syntax of Db2", "11.1", "Table 7-3 on 7-19 of the Programmer's Guide 11.2"),
        _ => None,
    }
}

/// What a node of a block of PL/SQL is, if it came after `at`: of what it has, that which came
/// first after it. By the "What's New" of each book, and its first page in the book of its release:
/// the PL/SQL User's Guide and Reference to 10.2, the PL/SQL Language Reference from 11.1. What
/// cannot be told from what came before is not reported: `typemark(expr)` and `typemark()` of 21
/// are calls, a single expression after IN of 20 is a cursor or an expression.
fn later_plsql(node: &Rc<Tree>, at: usize) -> Option<Later> {
    let mut all: Vec<Later> = Vec::new();
    let mut add = |what, since, page| all.push(Later { what, since, page });
    let text = node.program_text().trim().to_uppercase();
    let first = text.split(|c: char| !(c.is_alphanumeric() || c == '_')).next().unwrap_or_default().to_string();
    match node.name()? {
        "plsqlExecuteImmediate" => {
            add("EXECUTE IMMEDIATE", "8.1.5", "11-58 of the PL/SQL User's Guide and Reference 8.1.5");
            if has_word(node, &["RETURNING", "RETURN"]) {
                add("RETURNING INTO of EXECUTE IMMEDIATE", "8.1.6", "11-61 of the PL/SQL User's Guide and Reference 8.1.6, not in the diagram on 11-58 of 8.1.5");
            }
            if has_descendant(node, &["bulkCollect"]) {
                add("BULK COLLECT of EXECUTE IMMEDIATE", "9.0", "\"Using Bulk Dynamic SQL\", 11-12 of the PL/SQL User's Guide and Reference 9.0.1");
            }
        }
        "plsqlOpenFor" if node.children().iter().any(|c| c.is_node_named("plsqlDynamicText")) => {
            add("OPEN ... FOR a dynamic string", "8.1.5", "10-5 and 11-119 of the PL/SQL User's Guide and Reference 8.1.5")
        }
        "plsqlForall" => {
            add("FORALL", "8.1.5", "4-32 of the PL/SQL User's Guide and Reference 8.1.5");
            if has_word(node, &["SAVE"]) {
                add("SAVE EXCEPTIONS", "9.0", "5-38 of the PL/SQL User's Guide and Reference 9.0.1");
            }
            if has_word(node, &["INDICES", "VALUES"]) {
                add("INDICES OF and VALUES OF of FORALL", "10.1", "11-8 of the PL/SQL User's Guide and Reference 10.1");
            }
        }
        "bulkCollect" => add("BULK COLLECT", "8.1.5", "4-34 of the PL/SQL User's Guide and Reference 8.1.5"),
        "bulkRowcount" => add("SQL%BULK_ROWCOUNT", "8.1.5", "4-36 of the PL/SQL User's Guide and Reference 8.1.5"),
        "plsqlParameter" if has_word(node, &["NOCOPY"]) => {
            add("NOCOPY", "8.1.5", "5-63 of the PL/SQL User's Guide and Reference 8.1.5")
        }
        "autonomousTransaction" => {
            add("PRAGMA AUTONOMOUS_TRANSACTION", "8.1.5", "5-53 of the PL/SQL User's Guide and Reference 8.1.5")
        }
        "plsqlFetch" if has_word(node, &["LIMIT"]) => add("LIMIT of FETCH", "8.1.6", "4-39 of the PL/SQL User's Guide and Reference 8.1.6"),
        "deterministic" => add("DETERMINISTIC", "8.1.6", "7-6 of the PL/SQL User's Guide and Reference 8.1.6"),
        "plsqlCase" | "plsqlCaseExpression" => {
            if node.is_node_named("plsqlCase") {
                add("the CASE statement", "9.0", "4-5 and 13-18 of the PL/SQL User's Guide and Reference 9.0.1");
            } else {
                add("CASE expressions", "9.0", "2-31 of the PL/SQL User's Guide and Reference 9.0.1");
            }
            let values = node.children().into_iter().filter(|c| c.is_node_named("plsqlSelectorValue")).collect::<Vec<_>>();
            let whens = node.children().iter().filter(|c| c.token().is_some_and(|t| t.text().eq_ignore_ascii_case("WHEN"))).count();
            if values.len() > whens || values.iter().any(|v| v.children().iter().any(|c| c.is_node_named("danglingPredicate"))) {
                add("lists of values and dangling predicates after WHEN", "23", "\"Extended CASE Controls\", 1-4, and 3-44 of the PL/SQL Language Reference 23");
            }
        }
        "plsqlDatatype" if first == "TIMESTAMP" || first == "INTERVAL" => {
            add("TIMESTAMP and INTERVAL", "9.0", "\"Datetime and Interval Types\", 3-15 of the PL/SQL User's Guide and Reference 9.0.1")
        }
        "plsqlDatatype" if first == "BINARY_FLOAT" || first == "BINARY_DOUBLE" => {
            add("BINARY_FLOAT and BINARY_DOUBLE", "10.1", "3-3 of the PL/SQL User's Guide and Reference 10.1")
        }
        "plsqlDatatype" if matches!(first.as_str(), "SIMPLE_INTEGER" | "SIMPLE_FLOAT" | "SIMPLE_DOUBLE") => {
            add("SIMPLE_INTEGER, SIMPLE_FLOAT and SIMPLE_DOUBLE", "11.1", "3-3 of the PL/SQL Language Reference 11.1")
        }
        "plsqlScalarType" if size_in_char_or_byte(&text) => {
            add("CHAR and BYTE after the size", "9.0", "3-5 and 3-9 of the PL/SQL User's Guide and Reference 9.0.1")
        }
        "plsqlLiteral" if matches!(first.as_str(), "DATE" | "TIMESTAMP" | "INTERVAL") && text.len() > first.len() => {
            add("the literals of dates, timestamps and intervals", "9.0", "\"Datetime Literals\", 2-9 of the PL/SQL User's Guide and Reference 9.0.1")
        }
        "plsqlNumber" if text.ends_with(['F', 'D']) => {
            add("the literals of BINARY_FLOAT and BINARY_DOUBLE, as 2.07f", "10.1", "3-3 of the PL/SQL User's Guide and Reference 10.1")
        }
        "plsqlSpecialFunction" if first == "EXTRACT" => add("EXTRACT", "9.0", "3-21 of the PL/SQL User's Guide and Reference 9.0.1"),
        "plsqlSpecialFunction" if first == "TREAT" => {
            add("TREAT", "9.2", "\"TREAT function for object types\", \"What's New\" of the PL/SQL User's Guide and Reference 9.2, p. xxxi")
        }
        "plsqlPipeRow" => add("PIPE ROW", "9.0", "8-35 of the PL/SQL User's Guide and Reference 9.0.1"),
        "bulkExceptions" => add("SQL%BULK_EXCEPTIONS", "9.0", "5-38 of the PL/SQL User's Guide and Reference 9.0.1"),
        "mergeStatement" => add("MERGE in a block of PL/SQL", "9.0", "\"MERGE Statement\", 13-117 of the PL/SQL User's Guide and Reference 9.0.1"),
        "plsqlAssocArrayType" => {
            let by = node.children().into_iter().filter(|c| c.is_node_named("plsqlDatatype")).last();
            if by.is_some_and(|b| !b.program_text().trim().eq_ignore_ascii_case("BINARY_INTEGER")) {
                add("INDEX BY PLS_INTEGER and VARCHAR2", "9.2", "5-4 and 5-8 of the PL/SQL User's Guide and Reference 9.2");
            }
        }
        "plsqlComparisonTail" if has_word(node, &["EMPTY", "SET", "MEMBER", "SUBMULTISET"]) => {
            add("IS EMPTY, IS A SET, MEMBER OF and SUBMULTISET", "10.1", "\"Comparing Collections\", 5-16 of the PL/SQL User's Guide and Reference 10.1")
        }
        "plsqlInsertRecord" | "plsqlUpdateRow" => add(
            "INSERT ... VALUES record and UPDATE ... SET ROW = record",
            "9.2",
            "\"Inserting PL/SQL Records into the Database\" and \"Updating the Database with PL/SQL Record Values\", 5-61 and 5-62 of the PL/SQL User's Guide and Reference 9.2",
        ),
        "multiset" => add("MULTISET UNION, INTERSECT and EXCEPT", "10.1", "\"Assigning Collections\", 5-13 of the PL/SQL User's Guide and Reference 10.1"),
        "plsqlSelection" | "plsqlItemSelection" | "plsqlErrorDirective" | "inquiryDirective" => add(
            "conditional compilation, $IF, $ERROR and $$name",
            "10.2",
            "\"Conditional Compilation\", 2-31 of the PL/SQL User's Guide and Reference 10.2",
        ),
        "staticExpression" => add(
            "static expressions as sizes, as VARCHAR2(n * 2)",
            "12.2",
            "\"Static Expressions\", 2-49, and \"PL/SQL Expressions Enhancements\", p. xxxix, of the PL/SQL Language Reference 12.2",
        ),
        "vector" => add("the VECTOR data type", "23", "\"VECTOR Data Type\", 4-15 of the PL/SQL Language Reference 23"),
        "plsqlDatatype" if first == "VECTOR" && text == "VECTOR" => {
            add("the VECTOR data type", "23", "\"VECTOR Data Type\", 4-15 of the PL/SQL Language Reference 23")
        }
        "plsqlContinue" => add("CONTINUE", "11.1", "13-31 of the PL/SQL Language Reference 11.1"),
        "inline" => add("PRAGMA INLINE", "11.1", "13-73 of the PL/SQL Language Reference 11.1"),
        "udf" => add("PRAGMA UDF", "12.1", "13-115 of the PL/SQL Language Reference 12.1"),
        "coverage" => add("PRAGMA COVERAGE", "12.2", "13-46 of the PL/SQL Language Reference 12.2"),
        "named" if !is_name(&node.children().into_iter().find(|c| c.is_node()).map(|c| c.program_text()).unwrap_or_default()) => {
            add("indexed choices of qualified expressions, as v(1 => x)", "18", "indexed_choice_list ::=, 5-18 of the PL/SQL Language Reference 18")
        }
        "iteratorChoice" => {
            add("iterator choices of qualified expressions", "20", "\"PL/SQL Qualified Expressions Enhancements\", 1.1.2 of the PL/SQL Language Reference 20")
        }
        "plsqlIterator" if extended_iterator(node) => add(
            "the extended iterators of FOR",
            "20",
            "\"PL/SQL Extended Iterators\", 1.1.1 of the PL/SQL Language Reference 20, p. 1-1; the same diagrams in 21",
        ),
        "others" => add("OTHERS => of qualified expressions", "21", "others_choice ::=, 6-18 and 14-144 of the PL/SQL Language Reference 21"),
        // The SQL/JSON functions are SQL operators in PL/SQL from 12.2, not 12.1 ("Support for SQL
        // JSON operators in PL/SQL", p. xxxix of the PL/SQL Language Reference 12.2). JSON_ARRAYAGG,
        // JSON_OBJECTAGG (JSON_OBJAGG in 12.2), JSON_TABLE and JSON_TEXTCONTAINS are not there (2-46).
        "jsonValue" | "jsonQuery" | "jsonExists" => add(
            match node.name().unwrap_or_default() {
                "jsonValue" => "JSON_VALUE",
                "jsonQuery" => "JSON_QUERY",
                _ => "JSON_EXISTS",
            },
            "12.2",
            "\"Support for SQL JSON operators in PL/SQL\", p. xxxix, and \"SQL Functions in PL/SQL Expressions\", 2-46, of the PL/SQL Language Reference 12.2",
        ),
        _ => {}
    }
    all.into_iter().find(|l| index(l.since) > at)
}

/// Whether one of the nodes is in the node.
fn has_descendant(node: &Rc<Tree>, names: &[&str]) -> bool {
    node.children().iter().any(|c| c.is_node() && (names.iter().any(|n| c.is_node_named(n)) || has_descendant(c, names)))
}

/// Whether the size of a type is in characters or bytes, as VARCHAR2(10 CHAR).
fn size_in_char_or_byte(text: &str) -> bool {
    text.split_once('(').is_some_and(|(_, size)| {
        let mut words = size.split_whitespace();
        words.next().is_some_and(|n| n == "*" || n.chars().all(|c| c.is_ascii_digit()))
            && words.next().is_some_and(|w| matches!(w.trim_end_matches([')', ',']), "CHAR" | "BYTE"))
    })
}

/// Whether a text is a name, which a named argument of a call has before =>.
fn is_name(text: &str) -> bool {
    let text = text.trim();
    (text.starts_with('"') && text.ends_with('"') && text.len() > 1)
        || text.chars().next().is_some_and(|c| c.is_alphabetic())
            && text.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '$' | '#'))
}

/// Whether FOR has what came with 20: two iterands, MUTABLE, IMMUTABLE or a type of an iterand,
/// more than one control, BY, REPEAT, VALUES OF, INDICES OF, PAIRS OF, a dynamic query, WHILE and WHEN.
fn extended_iterator(node: &Rc<Tree>) -> bool {
    let children = node.children();
    let iterands = children.iter().filter(|c| c.is_node_named("plsqlIterand")).collect::<Vec<_>>();
    let controls = children.iter().filter(|c| c.is_node_named("plsqlIterationControl")).collect::<Vec<_>>();
    iterands.len() > 1
        || iterands.iter().any(|i| i.children().iter().any(|c| c.is_node() && !c.is_node_named("identifier")))
        || controls.len() > 1
        || controls.iter().any(|c| {
            has_descendant(c, &["by", "repeat", "valuesOf", "indicesOf", "pairsOf", "whileClause", "whenClause", "plsqlDynamicSql"])
        })
}

/// What a node of the SQL of a program is, if a release before the latest was the last to have it:
/// what it is, that release, and where the manuals say so.
fn gone_sql(node: &Rc<Tree>) -> Option<Later> {
    match node.name()? {
        // Trusted Oracle: 2-20 of the SQL Reference 8.0 has it; from 8.1.5 on MLSLABEL is only a
        // reserved word (appendix of the reserved words of the SQL Reference 8.1.5).
        "mlslabelType" => Some(Later {
            what: "MLSLABEL",
            since: "8.0.5",
            page: "\"MLSLABEL Datatype\", 2-20 of the Oracle8 SQL Reference 8.0, and no datatype of the SQL Reference 8.1.5",
        }),
        // Also of Trusted Oracle, and not in the SQL Reference 8.1.5.
        "rowlabelPseudocolumn" => Some(Later {
            what: "the pseudocolumn ROWLABEL",
            since: "8.0.5",
            page: "Table 3-2 of the Precompilers 1.8 Programmer's Guide, expr_form_I on 3-79 of the Oracle8 SQL Reference 8.0, and not in the SQL Reference 8.1.5",
        }),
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

/// Where a name names a database object: a table, its schema and alias, a column of DECLARE
/// TABLE, of the list of INSERT or of SET, or of an expression, the alias of a column, and the
/// table before a pseudocolumn. The pseudocolumns and functions without arguments which are
/// reserved words, as SYSDATE and USER, are not names (pseudocolumn and specialRegister of SQL.kg).
const NAME_PLACES: &[&str] = &[
    "tableName", "schemaName", "catalogName", "correlationName", "columnAlias", "columnName", "insertColumns", "assignmentTargets",
    "columnReference", "pseudocolumn",
];

/// BULK COLLECT outside a block of PL/SQL, in any version.
const BULK_COLLECT: &str = "BULK COLLECT is of PL/SQL (\"BULK COLLECT Clause\" of the PL/SQL Language Reference 26); the embedded SELECT, FETCH and RETURNING of Pro*COBOL have INTO alone (E.54, E.26, E.18, E.30 and E.56 of the Programmer's Guide 26).";

/// The reserved words of PL/SQL of the release of a version, and where the list is. 20, which
/// has no PL/SQL Language Reference, has that of 19 and 21, which are the same.
fn plsql_reserved(version: &str) -> (&'static [&'static str], &'static str) {
    match version {
        "1.8" => (PLSQL_7_3, "appendix E of the PL/SQL User's Guide and Reference 2.3, of Oracle 7.3"),
        "8.0.5" => (PLSQL_8_0, "appendix F of the PL/SQL User's Guide and Reference 8.0"),
        "8.1.5" => (PLSQL_8_1_5, "appendix E of the PL/SQL User's Guide and Reference 8.1.5"),
        "8.1.6" | "8.1.7" => (PLSQL_8_1_6, "appendix F of the PL/SQL User's Guide and Reference 8.1.6"),
        // Its list breaks off after TYPE, and the rest is that of 8.1.6 and 9.2 (see PLSQL_9_0_1).
        "9.0" => (PLSQL_9_0_1, "appendix F of the PL/SQL User's Guide and Reference 9.0.1"),
        "9.2" | "10.1" => (PLSQL_9_2, "appendix F of the PL/SQL User's Guide and Reference 9.2 and 10.1"),
        "10.2" => (PLSQL_10_2, "Table D-1 of the PL/SQL User's Guide and Reference 10.2"),
        "11.1" => (PLSQL_11_1, "Table D-1 of the PL/SQL Language Reference 11.1"),
        _ => (PLSQL_11_2, "Table D-1 of the PL/SQL Language Reference 11.2 to 26"),
    }
}

/// What the program has which came after `version`, or which is too long for it or reserved in
/// it, with where it is.
pub fn objections(tree: &Rc<Tree>, version: &str, options: Options) -> Vec<(TokenRef, String)> {
    let at = index(version);
    let (longest, of_longest) = longest_name(version);
    let (reserved, of_reserved) = plsql_reserved(version);
    let of_sqlcheck = |level: SqlCheck| match level {
        _ if at > index("8.0.5") => "SQLCHECK, 14-28 of the Programmer's Guide 10.2",
        SqlCheck::Semantics => "with SQLCHECK=SEMANTICS: 7-35 of the Programmer's Guide 8.0.5, chapter 6 of the Precompilers 1.8 Programmer's Guide",
        _ => "with SQLCHECK=SYNTAX, its default: 7-35 of the Programmer's Guide 8.0.5, chapter 6 of the Precompilers 1.8 Programmer's Guide",
    };
    // SQLCHECK of EXEC ORACLE OPTION, from where it is on: no higher than that from outside (7-35
    // of the Programmer's Guide 8.0.5; 14-28 of 10.2). The nodes are taken in the order of the source.
    let mut sqlcheck_now = options.sqlcheck;
    // The words of the statement which the grammar may take as names but are not.
    let mut literal_words: Vec<TokenRef> = Vec::new();
    let mut out = Vec::new();
    // The node; whether it is in SQL, in a name which is not of an object, in a place of names
    // of objects, and in a block of PL/SQL.
    let mut todo = vec![(tree.clone(), false, false, false, false)];
    while let Some((node, in_sql, not_of_objects, in_place, in_plsql)) = todo.pop() {
        let in_sql = in_sql || node.is_node_named("execSQLStatement");
        let not_of_objects = not_of_objects || NOT_OF_OBJECTS.iter().any(|n| node.is_node_named(n));
        let in_place = in_place || NAME_PLACES.iter().any(|n| node.is_node_named(n));
        let in_plsql = in_plsql || node.is_node_named("plsqlBlockStatement");
        // The forms of SQL99 in the SQL of the database (see the module forms).
        if in_sql && node.is_node_named("sqlStatement") {
            literal_words = forms::not_names(&node);
            for (token, form) in forms::forms(&node) {
                out.extend(of_form(form, version, options).map(|say| (token, say)));
            }
        }
        if in_sql && !in_plsql && forms::is_table_as(&node) {
            out.extend(node.start_token().and_then(|t| of_form(&forms::TABLE_AS, version, options).map(|say| (t, say))));
        }
        if let Some((name, value)) = oracle_option(&node) {
            match (name.as_str(), sqlcheck(&value, version)) {
                ("SQLCHECK", Ok(level)) if level > options.sqlcheck => out.extend(node.start_token().map(|t| {
                    (t, format!("SQLCHECK={value} in the program cannot be higher than SQLCHECK from outside it, which is lower (7-35 of the Programmer's Guide 8.0.5; 14-28 of 10.2)."))
                })),
                ("SQLCHECK", Ok(level)) => sqlcheck_now = level,
                ("SQLCHECK", Err(why)) => out.extend(node.start_token().map(|t| (t, why))),
                _ => {}
            }
            continue;
        }
        if in_sql && !not_of_objects && node.is_node_named("identifier") {
            let name = name_text(&node);
            if let Some(token) = node.start_token().filter(|_| name.len() > longest) {
                let say = format!(
                    "Pro*COBOL {version} takes names of database objects of up to {longest} bytes, and {name} has {} ({of_longest}).",
                    name.len()
                );
                out.push((token, say));
            }
            let delimited = node.children().iter().any(|c| c.is_node_named("delimitedIdentifier"));
            let word = name.to_uppercase();
            // With SQLCHECK=NONE of 1.8 and 8.0.5 the precompiler checks no syntax (7-35 of the guide 8.0.5).
            if in_place && !in_plsql && !delimited && sqlcheck_now != SqlCheck::None && reserved.contains(&word.as_str())
                && !node.start_token().is_some_and(|t| literal_words.iter().any(|w| Rc::ptr_eq(w, &t))) {
                if let Some(token) = node.start_token() {
                    let say = format!(
                        "{word}: a reserved word of PL/SQL ({of_reserved}), which Pro*COBOL {version} does not take as a name in SQL unless it is in double quotes ({}).",
                        of_sqlcheck(sqlcheck_now)
                    );
                    out.push((token, say));
                }
            }
            continue;
        }
        // From 11.1 on the joins of SQL99 need COMMON_PARSER=YES, whose default is NO.
        if in_sql && at >= index("11.1") && !options.common_parser && is_sql99_join(&node) {
            if let Some(token) = node.start_token() {
                let say = format!(
                    "Pro*COBOL {version} takes the joins of SQL99 only with COMMON_PARSER=YES, whose default is NO (14-13 and \"SQL99 Syntax Support\", 2-8 of the Programmer's Guide 11.1)."
                );
                out.push((token, say));
            }
            continue;
        }
        // In SQL a text in quotation marks is a name, and one in apostrophes a string ("Delimiters", 2-10
        // of the Programmer's Guide 10.2): so one where the grammar has a string, as in the list of a
        // SELECT, has the length of a name. Not the subprogram of WHENEVER ... DO CALL (8-13).
        if in_sql && !not_of_objects && node.is_node_named("stringLiteral") && !in_do_call(&node) {
            let text = node.program_text();
            let text = text.trim();
            let name = text.strip_prefix('"').and_then(|t| t.strip_suffix('"')).unwrap_or_default();
            if let Some(token) = node.start_token().filter(|_| name.len() > longest) {
                let say = format!(
                    "Pro*COBOL {version} takes names of database objects of up to {longest} bytes, and {name} has {} ({of_longest}).",
                    name.len()
                );
                out.push((token, say));
            }
            continue;
        }
        if let Some(why) = if in_plsql { not_in_block(&node) } else { None } {
            if let Some(token) = node.start_token() {
                out.push((token, format!("A block of PL/SQL of Pro*COBOL is an anonymous block, and it cannot have {why}.")));
            }
            continue;
        }
        let later = if in_sql { later_sql(&node) } else { None };
        // In a block of PL/SQL the SQL/JSON functions are those of PL/SQL, from 12.2, not the SQL of 12.1.
        let later = if in_plsql && matches!(node.name(), Some("jsonValue" | "jsonQuery" | "jsonExists")) {
            later_plsql(&node, at)
        } else {
            later.or_else(|| if in_plsql { later_plsql(&node, at) } else { None })
        };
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
        if in_sql && !in_plsql && node.is_node_named("bulkCollect") {
            if let Some(token) = node.start_token() {
                out.push((token, BULK_COLLECT.to_string()));
            }
            continue;
        }
        let gone = if in_sql { gone_sql(&node) } else { None };
        if let Some(g) = gone.filter(|g| index(g.since) < at) {
            if let Some(token) = node.start_token() {
                let text =
                    format!("Pro*COBOL {version} does not have {}, which {} was the last to have ({}).", g.what, g.since, g.page);
                out.push((token, text));
            }
            continue;
        }
        for c in node.children().into_iter().rev().filter(|c| c.is_node()) {
            todo.push((c, in_sql, not_of_objects, in_place, in_plsql));
        }
    }
    out
}

/// What strict mode says of a form of SQL99 in a version, if anything: before the release whose
/// SQL Reference first has it, and from 11.1 on without COMMON_PARSER=YES if it is new in SQL99.
fn of_form(form: &forms::Form, version: &str, options: Options) -> Option<String> {
    let (what, id, page) = (form.what, form.id, form.page);
    // Oracle's own forms have no feature of the standard.
    let source = if id.is_empty() { page.to_string() } else { format!("{id}: {page}") };
    match form.since {
        None => Some(format!("Oracle does not take {what} in SQL ({source}).")),
        Some(since) if index(since) > index(version) => Some(format!(
            "Pro*COBOL {version} does not have {what}, which came with {since}, as the SQL of each version is that of the SQL Reference of its release ({source})."
        )),
        _ if form.sql99 && index(version) >= index("11.1") && !options.common_parser => Some(format!(
            "Pro*COBOL {version} takes {what}, which SQL99 added ({id}), only with COMMON_PARSER=YES, whose default is NO (14-13 and \"SQL99 Syntax Support\", 2-8 of the Programmer's Guide 11.1; Core SQL:1999 in Tables B-1 and B-2 of the SQL Reference 9.0.1, B-3 to B-7)."
        )),
        _ => None,
    }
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

/// What the PL/SQL Language Reference 26 says cannot be in an anonymous block, as the block of
/// EXEC SQL EXECUTE is ("Unlike anonymous blocks, PL/SQL subprograms ...", 6.8, and E.23 of the
/// Programmer's Guide 26), whose subprograms are all nested; reported in any version. The pages are
/// those of chapter 14 unless another is named. The rules of Pro*COBOL for such blocks (chapter 6 of its guide) are of
/// host and indicator variables only. UDF, INLINE, COVERAGE and EXCEPTION_INIT have no such rule.
fn not_in_block(node: &Rc<Tree>) -> Option<&'static str> {
    match node.name()? {
        "pipelined" => Some("PIPELINED (\"You cannot specify PIPELINED for a nested function or a SQL macro\", page 137)"),
        "parallelEnable" => Some(
            "PARALLEL_ENABLE (\"You cannot specify the parallel_enable_clause for a nested function or SQL macro\", page 134)",
        ),
        "resultCache" => Some("RESULT_CACHE (\"RESULT_CACHE is disallowed on function in an anonymous block\", page 153)"),
        "accessibleBy" | "defaultCollation" | "invokerRights" => Some(
            "ACCESSIBLE BY, DEFAULT COLLATION or AUTHID (\"The properties cannot appear in nested subprograms\", \"Subprogram Properties\", page 3 of chapter 9; page 141)",
        ),
        "plsqlCallSpecification" => Some(
            "a call specification, LANGUAGE, MLE or EXTERNAL (\"They cannot appear inside PL/SQL blocks\", page 26)",
        ),
        "deprecate" => Some(
            "PRAGMA DEPRECATE (it \"may only appear in the declaration sections of a package specification, an object specification, a top level procedure, or a top level function\", page 58)",
        ),
        "restrictReferences" => Some(
            "PRAGMA RESTRICT_REFERENCES (\"This pragma can appear only in a package specification or ADT specification\", page 151)",
        ),
        "seriallyReusable" => Some(
            "PRAGMA SERIALLY_REUSABLE (it \"can appear in the declare_section of the specification of a bodiless package, or in both the specification and body of a package\", page 164)",
        ),
        "suppressesWarning6009" => Some(
            "PRAGMA SUPPRESSES_WARNING_6009 (it \"applies to standalone subprograms, packaged subprograms and to the methods in an Abstract Data Type definition\", page 180)",
        ),
        "autonomousTransaction" if in_nested_block(node) => Some(
            "PRAGMA AUTONOMOUS_TRANSACTION in a block in it (\"A nested PL/SQL block cannot be autonomous\", Example 7-45, page 56 of chapter 7; page 11)",
        ),
        _ => None,
    }
}

/// Whether the declarations of the node are those of a block in another, not of the block of
/// EXEC SQL EXECUTE or of a subprogram.
fn in_nested_block(node: &Rc<Tree>) -> bool {
    std::iter::successors(node.parent(), |t| t.parent())
        .find(|t| t.is_node_named("plsqlBlock") || t.is_node_named("plsqlSubprogramBody"))
        .is_some_and(|t| t.is_node_named("plsqlBlock") && !t.parent().is_some_and(|p| p.is_node_named("plsqlBlockStatement")))
}

/// Whether the node is in WHENEVER ... DO CALL, whose subprogram may be in quotation marks.
fn in_do_call(node: &Rc<Tree>) -> bool {
    std::iter::successors(node.parent(), |t| t.parent()).any(|t| t.is_node_named("doCall"))
}

/// Whether the node is in a block of PL/SQL, which the database parses.
fn in_plsql(node: &Rc<Tree>) -> bool {
    std::iter::successors(node.parent(), |t| t.parent()).any(|t| t.is_node_named("plsqlBlockStatement"))
}

// The reserved words of PL/SQL, which Pro*COBOL refuses as names in SQL unless they are in double
// quotes: "Pro*COBOL generates an error when PL/SQL reserved words are used in SQL statements" (the
// option SQLCHECK: 14-28 of the Programmer's Guide 10.2, the same in 8.1.5 to 26; 7-35 of 8.0.5 and
// chapter 6 of the Precompilers 1.8 Programmer's Guide, "If SQLCHECK=SYNTAX|SEMANTICS", SYNTAX being
// its default). Each list is that of the PL/SQL User's Guide and Reference, or from 10.2 on of the
// table "PL/SQL Reserved Words" (D-1) of the PL/SQL Language Reference, of the same release. 8.0
// prints DEFINTION and SEPERATE, 8.1.5 SEPERATE, where 7.3 and 8.1.6 have DEFINITION and SEPARATE.

const PLSQL_7_3: &[&str] = &[
    "ABORT", "ACCEPT", "ACCESS", "ADD", "ALL", "ALTER", "AND", "ANY", "ARRAY", "ARRAYLEN",
    "AS", "ASC", "ASSERT", "ASSIGN", "AT", "AUDIT", "AUTHORIZATION", "AVG", "BASE_TABLE", "BEGIN",
    "BETWEEN", "BINARY_INTEGER", "BODY", "BOOLEAN", "BY", "CASE", "CHAR", "CHAR_BASE", "CHECK", "CLOSE",
    "CLUSTER", "CLUSTERS", "COLAUTH", "COLUMN", "COMMENT", "COMMIT", "COMPRESS", "CONNECT", "CONSTANT", "CRASH",
    "CREATE", "CURRENT", "CURRVAL", "CURSOR", "DATABASE", "DATA_BASE", "DATE", "DBA", "DEBUGOFF", "DEBUGON",
    "DECLARE", "DECIMAL", "DEFAULT", "DEFINITION", "DELAY", "DELETE", "DELTA", "DESC", "DIGITS", "DISPOSE",
    "DISTINCT", "DO", "DROP", "ELSE", "ELSIF", "END", "ENTRY", "EXCEPTION", "EXCEPTION_INIT", "EXCLUSIVE",
    "EXISTS", "EXIT", "FALSE", "FETCH", "FILE", "FLOAT", "FOR", "FORM", "FROM", "FUNCTION",
    "GENERIC", "GOTO", "GRANT", "GROUP", "HAVING", "IDENTIFIED", "IF", "IMMEDIATE", "IN", "INCREMENT",
    "INDEX", "INDEXES", "INDICATOR", "INITIAL", "INSERT", "INTEGER", "INTERFACE", "INTERSECT", "INTO", "IS",
    "LEVEL", "LIKE", "LIMITED", "LOCK", "LONG", "LOOP", "MAX", "MAXEXTENTS", "MIN", "MINUS",
    "MLSLABEL", "MOD", "MODE", "MODIFY", "NATURAL", "NATURALN", "NEW", "NEXTVAL", "NOAUDIT", "NOCOMPRESS",
    "NOT", "NOWAIT", "NULL", "NUMBER", "NUMBER_BASE", "OF", "OFFLINE", "ON", "ONLINE", "OPEN",
    "OPTION", "OR", "ORDER", "OTHERS", "OUT", "PACKAGE", "PARTITION", "PCTFREE", "PLS_INTEGER", "POSITIVE",
    "POSITIVEN", "PRAGMA", "PRIOR", "PRIVATE", "PRIVILEGES", "PROCEDURE", "PUBLIC", "RAISE", "RANGE", "RAW",
    "REAL", "RECORD", "REF", "RELEASE", "REMR", "RENAME", "RESOURCE", "RETURN", "REVERSE", "REVOKE",
    "ROLLBACK", "ROW", "ROWID", "ROWLABEL", "ROWNUM", "ROWS", "ROWTYPE", "RUN", "SAVEPOINT", "SCHEMA",
    "SELECT", "SEPARATE", "SESSION", "SET", "SHARE", "SIZE", "SMALLINT", "SPACE", "SQL", "SQLCODE",
    "SQLERRM", "START", "STATEMENT", "STDDEV", "SUBTYPE", "SUCCESSFUL", "SUM", "SYNONYM", "SYSDATE", "TABAUTH",
    "TABLE", "TABLES", "TASK", "TERMINATE", "THEN", "TO", "TRIGGER", "TRUE", "TYPE", "UID",
    "UNION", "UNIQUE", "UPDATE", "USE", "USER", "VALIDATE", "VALUES", "VARCHAR", "VARCHAR2", "VARIANCE",
    "VIEW", "VIEWS", "WHEN", "WHENEVER", "WHERE", "WHILE", "WITH", "WORK", "WRITE", "XOR",
];

const PLSQL_8_0: &[&str] = &[
    "ABORT", "ACCEPT", "ACCESS", "ADD", "ALL", "ALTER", "AND", "ANY", "ARRAY", "ARRAYLEN",
    "AS", "ASC", "ASSERT", "ASSIGN", "AT", "AUDIT", "AUTHORIZATION", "AVG", "BASE_TABLE", "BEGIN",
    "BETWEEN", "BINARY_INTEGER", "BODY", "BOOLEAN", "BY", "CASE", "CHAR", "CHAR_BASE", "CHECK", "CLOSE",
    "CLUSTER", "CLUSTERS", "COLAUTH", "COLUMN", "COMMENT", "COMMIT", "COMPRESS", "CONNECT", "CONSTANT", "CRASH",
    "CREATE", "CURRENT", "CURRVAL", "CURSOR", "DATABASE", "DATA_BASE", "DATE", "DBA", "DEBUGOFF", "DEBUGON",
    "DECLARE", "DECIMAL", "DEFAULT", "DEFINITION", "DELAY", "DELETE", "DESC", "DIGITS", "DISPOSE", "DISTINCT",
    "DO", "DROP", "ELSE", "ELSIF", "END", "ENTRY", "EXCEPTION", "EXCEPTION_INIT", "EXCLUSIVE", "EXISTS",
    "EXIT", "FALSE", "FETCH", "FILE", "FLOAT", "FOR", "FORM", "FROM", "FUNCTION", "GENERIC",
    "GOTO", "GRANT", "GROUP", "HAVING", "IDENTIFIED", "IF", "IMMEDIATE", "IN", "INCREMENT", "INDEX",
    "INDEXES", "INDICATOR", "INITIAL", "INSERT", "INTEGER", "INTERFACE", "INTERSECT", "INTO", "IS", "LEVEL",
    "LIKE", "LIMITED", "LOCK", "LONG", "LOOP", "MAX", "MAXEXTENTS", "MIN", "MINUS", "MLSLABEL",
    "MOD", "MODE", "NATURAL", "NATURALN", "NEW", "NEXTVAL", "NOAUDIT", "NOCOMPRESS", "NOT", "NOWAIT",
    "NULL", "NUMBER", "NUMBER_BASE", "OF", "OFFLINE", "ON", "ONLINE", "OPEN", "OPTION", "OR",
    "ORDER", "OTHERS", "OUT", "PACKAGE", "PARTITION", "PCTFREE", "PLS_INTEGER", "POSITIVE", "POSITIVEN", "PRAGMA",
    "PRIOR", "PRIVATE", "PRIVILEGES", "PROCEDURE", "PUBLIC", "RAISE", "RANGE", "RAW", "REAL", "RECORD",
    "REF", "RELEASE", "REMR", "RENAME", "RESOURCE", "RETURN", "REVERSE", "REVOKE", "ROLLBACK", "ROW",
    "ROWID", "ROWLABEL", "ROWNUM", "ROWS", "ROWTYPE", "RUN", "SAVEPOINT", "SCHEMA", "SELECT", "SEPARATE",
    "SESSION", "SET", "SHARE", "SIGNTYPE", "SMALLINT", "SPACE", "SQL", "SQLCODE", "SQLERRM", "START",
    "STATEMENT", "STDDEV", "SUBTYPE", "SUCCESSFUL", "SUM", "SYNONYM", "SYSDATE", "TABAUTH", "TABLE", "TABLES",
    "TASK", "TERMINATE", "THEN", "TO", "TRIGGER", "TRUE", "TYPE", "UID", "UNION", "UNIQUE",
    "UPDATE", "USE", "USER", "VALIDATE", "VALUES", "VARCHAR", "VARCHAR2", "VARIANCE", "VIEW", "VIEWS",
    "WHEN", "WHENEVER", "WHERE", "WHILE", "WITH", "WORK", "WRITE", "XOR",
];

const PLSQL_8_1_5: &[&str] = &[
    "ALL", "ALTER", "AND", "ANY", "ARRAY", "AS", "ASC", "AUTHID", "AVG", "BEGIN",
    "BETWEEN", "BINARY_INTEGER", "BODY", "BOOLEAN", "BULK", "BY", "CHAR", "CHAR_BASE", "CHECK", "CLOSE",
    "CLUSTER", "COLLECT", "COMMENT", "COMMIT", "COMPRESS", "CONNECT", "CONSTANT", "CREATE", "CURRENT", "CURRVAL",
    "CURSOR", "DATE", "DAY", "DECLARE", "DECIMAL", "DEFAULT", "DELETE", "DESC", "DISTINCT", "DO",
    "DROP", "ELSE", "ELSIF", "END", "EXCEPTION", "EXCLUSIVE", "EXECUTE", "EXISTS", "EXIT", "EXTENDS",
    "FALSE", "FETCH", "FLOAT", "FOR", "FORALL", "FROM", "FUNCTION", "GOTO", "GROUP", "HAVING",
    "HEAP", "HOUR", "IF", "IMMEDIATE", "IN", "INDEX", "INDICATOR", "INSERT", "INTEGER", "INTERFACE",
    "INTERSECT", "INTERVAL", "INTO", "IS", "ISOLATION", "JAVA", "LEVEL", "LIKE", "LIMITED", "LOCK",
    "LONG", "LOOP", "MAX", "MIN", "MINUS", "MINUTE", "MLSLABEL", "MOD", "MODE", "MONTH",
    "NATURAL", "NATURALN", "NEW", "NEXTVAL", "NOCOPY", "NOT", "NOWAIT", "NULL", "NUMBER", "NUMBER_BASE",
    "OCIROWID", "OF", "ON", "OPAQUE", "OPEN", "OPERATOR", "OPTION", "OR", "ORDER", "ORGANIZATION",
    "OTHERS", "OUT", "PACKAGE", "PARTITION", "PCTFREE", "PLS_INTEGER", "POSITIVE", "POSITIVEN", "PRAGMA", "PRIOR",
    "PRIVATE", "PROCEDURE", "PUBLIC", "RAISE", "RANGE", "RAW", "REAL", "RECORD", "REF", "RELEASE",
    "RETURN", "REVERSE", "ROLLBACK", "ROW", "ROWID", "ROWLABEL", "ROWNUM", "ROWTYPE", "SAVEPOINT", "SECOND",
    "SELECT", "SEPARATE", "SET", "SHARE", "SMALLINT", "SPACE", "SQL", "SQLCODE", "SQLERRM", "START",
    "STDDEV", "SUBTYPE", "SUCCESSFUL", "SUM", "SYNONYM", "SYSDATE", "TABLE", "THEN", "TIME", "TIMESTAMP",
    "TO", "TRIGGER", "TRUE", "TYPE", "UID", "UNION", "UNIQUE", "UPDATE", "USE", "USER",
    "VALIDATE", "VALUES", "VARCHAR", "VARCHAR2", "VARIANCE", "VIEW", "WHEN", "WHENEVER", "WHERE", "WHILE",
    "WITH", "WORK", "WRITE", "YEAR", "ZONE",
];

const PLSQL_8_1_6: &[&str] = &[
    "ALL", "ALTER", "AND", "ANY", "ARRAY", "AS", "ASC", "AT", "AUTHID", "AVG",
    "BEGIN", "BETWEEN", "BINARY_INTEGER", "BODY", "BOOLEAN", "BULK", "BY", "CHAR", "CHAR_BASE", "CHECK",
    "CLOSE", "CLUSTER", "COLLECT", "COMMENT", "COMMIT", "COMPRESS", "CONNECT", "CONSTANT", "CREATE", "CURRENT",
    "CURRVAL", "CURSOR", "DATE", "DAY", "DECLARE", "DECIMAL", "DEFAULT", "DELETE", "DESC", "DISTINCT",
    "DO", "DROP", "ELSE", "ELSIF", "END", "EXCEPTION", "EXCLUSIVE", "EXECUTE", "EXISTS", "EXIT",
    "EXTENDS", "FALSE", "FETCH", "FLOAT", "FOR", "FORALL", "FROM", "FUNCTION", "GOTO", "GROUP",
    "HAVING", "HEAP", "HOUR", "IF", "IMMEDIATE", "IN", "INDEX", "INDICATOR", "INSERT", "INTEGER",
    "INTERFACE", "INTERSECT", "INTERVAL", "INTO", "IS", "ISOLATION", "JAVA", "LEVEL", "LIKE", "LIMITED",
    "LOCK", "LONG", "LOOP", "MAX", "MIN", "MINUS", "MINUTE", "MLSLABEL", "MOD", "MODE",
    "MONTH", "NATURAL", "NATURALN", "NEW", "NEXTVAL", "NOCOPY", "NOT", "NOWAIT", "NULL", "NUMBER",
    "NUMBER_BASE", "OCIROWID", "OF", "ON", "OPAQUE", "OPEN", "OPERATOR", "OPTION", "OR", "ORDER",
    "ORGANIZATION", "OTHERS", "OUT", "PACKAGE", "PARTITION", "PCTFREE", "PLS_INTEGER", "POSITIVE", "POSITIVEN", "PRAGMA",
    "PRIOR", "PRIVATE", "PROCEDURE", "PUBLIC", "RAISE", "RANGE", "RAW", "REAL", "RECORD", "REF",
    "RELEASE", "RETURN", "REVERSE", "ROLLBACK", "ROW", "ROWID", "ROWNUM", "ROWTYPE", "SAVEPOINT", "SECOND",
    "SELECT", "SEPARATE", "SET", "SHARE", "SMALLINT", "SPACE", "SQL", "SQLCODE", "SQLERRM", "START",
    "STDDEV", "SUBTYPE", "SUCCESSFUL", "SUM", "SYNONYM", "SYSDATE", "TABLE", "THEN", "TIME", "TIMESTAMP",
    "TO", "TRIGGER", "TRUE", "TYPE", "UID", "UNION", "UNIQUE", "UPDATE", "USE", "USER",
    "VALIDATE", "VALUES", "VARCHAR", "VARCHAR2", "VARIANCE", "VIEW", "WHEN", "WHENEVER", "WHERE", "WHILE",
    "WITH", "WORK", "WRITE", "YEAR", "ZONE",
];

const PLSQL_9_0_1: &[&str] = &[
    "ALL", "ALTER", "AND", "ANY", "ARRAY", "AS", "ASC", "AT", "AUTHID", "AVG",
    "BEGIN", "BETWEEN", "BINARY_INTEGER", "BODY", "BOOLEAN", "BULK", "BY", "CASE", "CHAR", "CHAR_BASE",
    "CHECK", "CLOSE", "CLUSTER", "COALESCE", "COLLECT", "COMMENT", "COMMIT", "COMPRESS", "CONNECT", "CONSTANT",
    "CREATE", "CURRENT", "CURRVAL", "CURSOR", "DATE", "DAY", "DECLARE", "DECIMAL", "DEFAULT", "DELETE",
    "DESC", "DISTINCT", "DO", "DROP", "ELSE", "ELSIF", "END", "EXCEPTION", "EXCLUSIVE", "EXECUTE",
    "EXISTS", "EXIT", "EXTENDS", "EXTRACT", "FALSE", "FETCH", "FLOAT", "FOR", "FORALL", "FROM",
    "FUNCTION", "GOTO", "GROUP", "HAVING", "HEAP", "HOUR", "IF", "IMMEDIATE", "IN", "INDEX",
    "INDICATOR", "INSERT", "INTEGER", "INTERFACE", "INTERSECT", "INTERVAL", "INTO", "IS", "ISOLATION", "JAVA",
    "LEVEL", "LIKE", "LIMITED", "LOCK", "LONG", "LOOP", "MAX", "MIN", "MINUS", "MINUTE",
    "MLSLABEL", "MOD", "MODE", "MONTH", "NATURAL", "NATURALN", "NEW", "NEXTVAL", "NOCOPY", "NOT",
    "NOWAIT", "NULL", "NULLIF", "NUMBER", "NUMBER_BASE", "OCIROWID", "OF", "ON", "OPAQUE", "OPEN",
    "OPERATOR", "OPTION", "OR", "ORDER", "ORGANIZATION", "OTHERS", "OUT", "PACKAGE", "PARTITION", "PCTFREE",
    "PLS_INTEGER", "POSITIVE", "POSITIVEN", "PRAGMA", "PRIOR", "PRIVATE", "PROCEDURE", "PUBLIC", "RAISE", "RANGE",
    "RAW", "REAL", "RECORD", "REF", "RELEASE", "RETURN", "REVERSE", "ROLLBACK", "ROW", "ROWID",
    "ROWNUM", "ROWTYPE", "SAVEPOINT", "SECOND", "SELECT", "SEPARATE", "SET", "SHARE", "SMALLINT", "SPACE",
    "SQL", "SQLCODE", "SQLERRM", "START", "STDDEV", "SUBTYPE", "SUCCESSFUL", "SUM", "SYNONYM", "SYSDATE",
    "TABLE", "THEN", "TIME", "TIMESTAMP", "TIMEZONE_REGION", "TIMEZONE_ABBR", "TIMEZONE_MINUTE", "TIMEZONE_HOUR", "TO", "TRIGGER",
    "TRUE", "TYPE",
    // The list breaks off after TYPE, at "UI" (f_words.htm of A89856-01, its PDF, and the copy of the
    // Wayback Machine). Up to there it is the list of 9.2 word for word, and the 21 words of 9.2 after
    // TYPE are in the lists of 8.1.6 and 9.2 both: so they are taken here.
    "UID", "UNION", "UNIQUE", "UPDATE", "USE", "USER", "VALIDATE", "VALUES", "VARCHAR", "VARCHAR2",
    "VARIANCE", "VIEW", "WHEN", "WHENEVER", "WHERE", "WHILE", "WITH", "WORK", "WRITE", "YEAR",
    "ZONE",
];

const PLSQL_9_2: &[&str] = &[
    "ALL", "ALTER", "AND", "ANY", "ARRAY", "AS", "ASC", "AT", "AUTHID", "AVG",
    "BEGIN", "BETWEEN", "BINARY_INTEGER", "BODY", "BOOLEAN", "BULK", "BY", "CASE", "CHAR", "CHAR_BASE",
    "CHECK", "CLOSE", "CLUSTER", "COALESCE", "COLLECT", "COMMENT", "COMMIT", "COMPRESS", "CONNECT", "CONSTANT",
    "CREATE", "CURRENT", "CURRVAL", "CURSOR", "DATE", "DAY", "DECLARE", "DECIMAL", "DEFAULT", "DELETE",
    "DESC", "DISTINCT", "DO", "DROP", "ELSE", "ELSIF", "END", "EXCEPTION", "EXCLUSIVE", "EXECUTE",
    "EXISTS", "EXIT", "EXTENDS", "EXTRACT", "FALSE", "FETCH", "FLOAT", "FOR", "FORALL", "FROM",
    "FUNCTION", "GOTO", "GROUP", "HAVING", "HEAP", "HOUR", "IF", "IMMEDIATE", "IN", "INDEX",
    "INDICATOR", "INSERT", "INTEGER", "INTERFACE", "INTERSECT", "INTERVAL", "INTO", "IS", "ISOLATION", "JAVA",
    "LEVEL", "LIKE", "LIMITED", "LOCK", "LONG", "LOOP", "MAX", "MIN", "MINUS", "MINUTE",
    "MLSLABEL", "MOD", "MODE", "MONTH", "NATURAL", "NATURALN", "NEW", "NEXTVAL", "NOCOPY", "NOT",
    "NOWAIT", "NULL", "NULLIF", "NUMBER", "NUMBER_BASE", "OCIROWID", "OF", "ON", "OPAQUE", "OPEN",
    "OPERATOR", "OPTION", "OR", "ORDER", "ORGANIZATION", "OTHERS", "OUT", "PACKAGE", "PARTITION", "PCTFREE",
    "PLS_INTEGER", "POSITIVE", "POSITIVEN", "PRAGMA", "PRIOR", "PRIVATE", "PROCEDURE", "PUBLIC", "RAISE", "RANGE",
    "RAW", "REAL", "RECORD", "REF", "RELEASE", "RETURN", "REVERSE", "ROLLBACK", "ROW", "ROWID",
    "ROWNUM", "ROWTYPE", "SAVEPOINT", "SECOND", "SELECT", "SEPARATE", "SET", "SHARE", "SMALLINT", "SPACE",
    "SQL", "SQLCODE", "SQLERRM", "START", "STDDEV", "SUBTYPE", "SUCCESSFUL", "SUM", "SYNONYM", "SYSDATE",
    "TABLE", "THEN", "TIME", "TIMESTAMP", "TIMEZONE_REGION", "TIMEZONE_ABBR", "TIMEZONE_MINUTE", "TIMEZONE_HOUR", "TO", "TRIGGER",
    "TRUE", "TYPE", "UID", "UNION", "UNIQUE", "UPDATE", "USE", "USER", "VALIDATE", "VALUES",
    "VARCHAR", "VARCHAR2", "VARIANCE", "VIEW", "WHEN", "WHENEVER", "WHERE", "WHILE", "WITH", "WORK",
    "WRITE", "YEAR", "ZONE",
];

const PLSQL_10_2: &[&str] = &[
    "ALL", "ALTER", "AND", "ANY", "ARRAY", "ARROW", "AS", "ASC", "AT", "BEGIN",
    "BETWEEN", "BY", "CASE", "CHECK", "CLUSTERS", "CLUSTER", "COLAUTH", "COLUMNS", "COMPRESS", "CONNECT",
    "CRASH", "CREATE", "CURRENT", "DECIMAL", "DECLARE", "DEFAULT", "DELETE", "DESC", "DISTINCT", "DROP",
    "ELSE", "END", "EXCEPTION", "EXCLUSIVE", "EXISTS", "FETCH", "FORM", "FOR", "FROM", "GOTO",
    "GRANT", "GROUP", "HAVING", "IDENTIFIED", "IF", "IN", "INDEXES", "INDEX", "INSERT", "INTERSECT",
    "INTO", "IS", "LIKE", "LOCK", "MINUS", "MODE", "NOCOMPRESS", "NOT", "NOWAIT", "NULL",
    "OF", "ON", "OPTION", "OR", "ORDER", "OVERLAPS", "PRIOR", "PROCEDURE", "PUBLIC", "RANGE",
    "RECORD", "RESOURCE", "REVOKE", "SELECT", "SHARE", "SIZE", "SQL", "START", "SUBTYPE", "TABAUTH",
    "TABLE", "THEN", "TO", "TYPE", "UNION", "UNIQUE", "UPDATE", "USE", "VALUES", "VIEW",
    "VIEWS", "WHEN", "WHERE", "WITH",
];

const PLSQL_11_1: &[&str] = &[
    "ALL", "ALTER", "AND", "ANY", "AS", "ASC", "AT", "BEGIN", "BETWEEN", "BY",
    "CASE", "CHECK", "CLUSTER", "CLUSTERS", "COLAUTH", "COLUMNS", "COMPRESS", "CONNECT", "CRASH", "CREATE",
    "CURRENT", "DECLARE", "DEFAULT", "DELETE", "DESC", "DISTINCT", "DROP", "ELSE", "END", "EXCEPTION",
    "EXCLUSIVE", "EXISTS", "FETCH", "FOR", "FROM", "GOTO", "GRANT", "GROUP", "HAVING", "IDENTIFIED",
    "IF", "IN", "INDEX", "INDEXES", "INSERT", "INTERSECT", "INTO", "IS", "LIKE", "LOCK",
    "MINUS", "MODE", "NOCOMPRESS", "NOT", "NOWAIT", "NULL", "OF", "ON", "OPTION", "OR",
    "ORDER", "OVERLAPS", "PRIOR", "PROCEDURE", "PUBLIC", "RESOURCE", "REVOKE", "SELECT", "SHARE", "SIZE",
    "SQL", "START", "TABAUTH", "TABLE", "THEN", "TO", "UNION", "UNIQUE", "UPDATE", "VALUES",
    "VIEW", "VIEWS", "WHEN", "WHERE", "WITH",
];

const PLSQL_11_2: &[&str] = &[
    "ALL", "ALTER", "AND", "ANY", "AS", "ASC", "AT", "BEGIN", "BETWEEN", "BY",
    "CASE", "CHECK", "CLUSTERS", "CLUSTER", "COLAUTH", "COLUMNS", "COMPRESS", "CONNECT", "CRASH", "CREATE",
    "CURSOR", "DECLARE", "DEFAULT", "DESC", "DISTINCT", "DROP", "ELSE", "END", "EXCEPTION", "EXCLUSIVE",
    "FETCH", "FOR", "FROM", "FUNCTION", "GOTO", "GRANT", "GROUP", "HAVING", "IDENTIFIED", "IF",
    "IN", "INDEX", "INDEXES", "INSERT", "INTERSECT", "INTO", "IS", "LIKE", "LOCK", "MINUS",
    "MODE", "NOCOMPRESS", "NOT", "NOWAIT", "NULL", "OF", "ON", "OPTION", "OR", "ORDER",
    "OVERLAPS", "PROCEDURE", "PUBLIC", "RESOURCE", "REVOKE", "SELECT", "SHARE", "SIZE", "SQL", "START",
    "SUBTYPE", "TABAUTH", "TABLE", "THEN", "TO", "TYPE", "UNION", "UNIQUE", "UPDATE", "VALUES",
    "VIEW", "VIEWS", "WHEN", "WHERE", "WITH",
];
