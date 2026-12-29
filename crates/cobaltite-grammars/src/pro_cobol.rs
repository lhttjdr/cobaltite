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
//! (see [`plsql_reserved`](cobaltite_plsql_base::reserved::plsql_reserved) and [`Options`]); its
//! keywords of appendix B (C before 10.1) are not, as its guides have host variables with these
//! names (docs/using/input/README.md).
//!
//! SQLCHECK: with SYNTAX, the default, and NONE a block of PL/SQL is reported, as "PL/SQL blocks are
//! not allowed"; with SEMANTICS the names of the data manipulation statements are checked against
//! DECLARE TABLE (the module `semantics`; Programmer's Guide 19c, 14.7.54, GUID-314BF652). MAXLITERAL
//! in the program after the first EXEC SQL statement, or a second time, is reported, as Pro*COBOL
//! ignores it with a warning (14.7.31, GUID-EF5CB1FC).

use std::rc::Rc;

use cobaltite_core::data::TokenRef;
use cobaltite_core::trees::Tree;
use cobaltite_plsql_base::reserved::plsql_reserved;

mod forms;
mod semantics;

/// Why a block of PL/SQL is not taken with this SQLCHECK, which is lower than SEMANTICS.
fn plsql_needs_semantics(level: SqlCheck) -> String {
    let given = if level == SqlCheck::None { "NONE" } else { "SYNTAX, the default" };
    format!(
        "A block of PL/SQL needs SQLCHECK=SEMANTICS or FULL: with SQLCHECK={given}, \"PL/SQL blocks are not allowed\" (Programmer's Guide 19c, 14.7.54, GUID-314BF652, and 6.1.4, GUID-10E4FE55; 10.2, 14-28; 8.0.5, 7-35; chapter 6 of the Precompilers 1.8 Programmer's Guide)."
    )
}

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
    /// How the lines are read: FORMAT and IRECLEN, see [`cobaltite_rules::oracle::input_lines`].
    pub input: cobaltite_rules::oracle::InputLines,
    /// USERID is given: with SQLCHECK=SEMANTICS Pro*COBOL then takes what no DECLARE TABLE has from
    /// the data dictionary (Programmer's Guide 19c, 14.7.54, GUID-314BF652; D.3.1.1, GUID-3F8083C1),
    /// which strict mode does not read.
    pub userid: bool,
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
    pub const DEFAULT: Options = Options { sqlcheck: SqlCheck::Syntax, common_parser: false, input: cobaltite_rules::oracle::InputLines { variable: false, ireclen: 80, ascii_only: true, tabs: cobaltite_rules::unspecified::Level::Refuse, compiler_tab_stops: false }, userid: false };

    /// Those of the options at each level, `NAME=VALUE`, the lowest level first, for a version. A
    /// name may be an abbreviation (Programmer's Guide 26, 14.3; [`cobaltite_rules::oracle::full_names`]).
    pub fn of(levels: &[&[String]], version: &str) -> Result<Options, String> {
        let mut options = Options::DEFAULT;
        for option in cobaltite_rules::oracle::full_names(levels).iter().flatten() {
            let Some((name, value)) = option.split_once('=') else { continue };
            let value = value.trim().to_ascii_uppercase();
            match name.trim().to_ascii_uppercase().as_str() {
                "SQLCHECK" => options.sqlcheck = sqlcheck(&value, version)?,
                "USERID" => options.userid = !value.is_empty(),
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
        let release = cobaltite_rules::oracle::release_of(version);
        options.input = cobaltite_rules::oracle::input_lines(levels, release)?;
        Ok(options)
    }
}

/// Whether the options at each level give FORMAT=VARIABLE, the format VARIABLE where a project gives
/// none (Programmer's Guide 26, GUID-B054DAC4). Wrong options say nothing here; they are refused where
/// they are taken.
pub fn format_is_variable(levels: &[&[String]]) -> bool {
    cobaltite_rules::oracle::input_lines(levels, None).is_ok_and(|l| l.variable)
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
    // An abbreviation is the option it stands for, and TRUE, FALSE, 1, 0 of YES or NO are YES and NO (26, 14.3).
    Some(cobaltite_rules::oracle::inline_option(name, value))
}

/// Whether the node is a join of SQL99 outside PL/SQL.
fn is_sql99_join(node: &Rc<Tree>) -> bool {
    node.is_node_named("tableReferenceList") && has_word(node, &["JOIN"]) && !in_plsql(node)
}

/// Whether a node is what CROSS APPLY or OUTER APPLY is with: a child of the `tableReference` after an `applyOperator`.
fn is_applied(node: &Rc<Tree>) -> bool {
    let Some(reference) = node.parent() else { return false };
    let Some(list) = reference.parent() else { return false };
    let nodes: Vec<Rc<Tree>> = list.children().into_iter().filter(|c| c.is_node()).collect();
    nodes.windows(2).any(|w| Rc::ptr_eq(&w[1], &reference) && w[0].is_node_named("applyOperator"))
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
        "returningClause" | "plsqlReturningClause" => later("RETURNING", "8.1.5", OF_8_1_3),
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
        // json_exists_condition::= 6-24 of 12.1 to 34 of 26). The functions themselves, of 12.1, are
        // reported as forms of SQL (json_form); in a block of PL/SQL they are of 12.2 (later_plsql).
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
        // The clauses of the other SQL/JSON functions, by the diagrams of the SQL Language Reference of
        // each release (reference/oracle/sql-img-text-12.1 to 26, and the books). The functions
        // themselves are reported as forms of SQL (json_form), in PL/SQL by later_plsql.
        "jsonStrict" | "jsonUniqueKeys" => later(
            "STRICT and WITH UNIQUE KEYS of JSON_ARRAY, JSON_ARRAYAGG, JSON_OBJECT and JSON_OBJECTAGG",
            "18",
            "\"JSON_ARRAY\", 7-147, to \"JSON_OBJECTAGG\", 7-156 of the SQL Language Reference 18c",
        ),
        "jsonReturningClob" if node.ancestor("jsonArray").is_some() || node.ancestor("jsonObject").is_some() => later(
            "the CLOB return type of JSON_ARRAY and JSON_OBJECT",
            "18",
            "JSON_returning_clause of \"JSON_ARRAY\", 7-147 of the SQL Language Reference 18c",
        ),
        "jsonReturningBlob" => later("the BLOB return type of the functions which make JSON", "18", "JSON_returning_clause and JSON_agg_returning_clause, 7-147 to 7-156 of the SQL Language Reference 18c"),
        "jsonReturningJson" => later("the JSON return type of the functions which make JSON", "20", "JSON_returning_clause of \"JSON_ARRAY\", 7-154 of the SQL Language Reference 20c"),
        "jsonWithTypename" => later("WITH TYPENAME of the return type", "20", "JSON_returning_clause of \"JSON_ARRAY\", 7-154 of the SQL Language Reference 20c"),
        "jsonReturningBoolean" | "jsonReturningVector" => {
            later("the BOOLEAN and VECTOR return types of JSON_TRANSFORM", "23", "\"JSON_TRANSFORM\", page 216 of the SQL Language Reference 23ai")
        }
        "jsonFilter" => later("FILTER (WHERE ...) of JSON_ARRAYAGG and JSON_OBJECTAGG", "23", "\"JSON_ARRAYAGG\", page 182, and \"JSON_OBJECTAGG\", page 193 of the SQL Language Reference 23ai"),
        "jsonObjectStar" | "jsonObjectWildcard" | "jsonObjectColon" => {
            later("*, the columns of a table and key : value in JSON_OBJECT", "19", "json_object_content::=, \"JSON_OBJECT\", page 152 of the SQL Language Reference 19c")
        }
        "jsonObjectBraces" => {
            later("JSON { JSON_OBJECT_content }", "19", "json_object::=, \"JSON_OBJECT\", page 152 of the SQL Language Reference 19c")
        }
        "jsonArrayBrackets" => {
            later("JSON [ JSON_ARRAY_content ]", "20", "json_array::=, \"JSON_ARRAY\", 7-154 of the SQL Language Reference 20c")
        }
        "jsonArrayQuery" => {
            later("a query in JSON_ARRAY", "23", "JSON_ARRAY_query_content::=, \"JSON_ARRAY\", page 179 of the SQL Language Reference 23ai")
        }
        "jsonTable" if node.child_named("jsonPath").is_none() => {
            later("JSON_TABLE without a path", "19", "\"JSON_TABLE\", page 166 of the SQL Language Reference 19c")
        }
        "jsonColumnSpec" | "jsonNestedPath" => json_column_later(node),
        "jsonTableOnEmpty" => later("ON EMPTY of JSON_TABLE", "19", "\"JSON_TABLE\", page 166 of the SQL Language Reference 19c"),
        "jsonDataguideOptions" => later("the format and flag of JSON_DATAGUIDE", "19", "\"JSON_DATAGUIDE\", page 149 of the SQL Language Reference 19c"),
        "jsonPassing" if node.ancestor("jsonTransform").is_some() => {
            later("PASSING of JSON_TRANSFORM", "20", "\"JSON_TRANSFORM\", 7-190 of the SQL Language Reference 20c")
        }
        // REMOVE, INSERT, REPLACE, APPEND, SET, RENAME and KEEP are those of 19 to 21 (operation::=, page 177
        // of 19c, 7-187 of 21c); the others came with 23 (operation::=, page 217 of 23ai).
        "jsonOperationName" if !matches!(
            node.program_text().trim().to_uppercase().as_str(),
            "REMOVE" | "INSERT" | "REPLACE" | "APPEND" | "SET" | "RENAME" | "KEEP"
        ) =>
        {
            later(
                "the operations ADD_SET, CASE, COPY, INTERSECT, MERGE, MINUS, NESTED PATH, PREPEND, REMOVE_SET, SORT and UNION of JSON_TRANSFORM",
                "23",
                "operation::= of \"JSON_TRANSFORM\", page 217 of the SQL Language Reference 23ai",
            )
        }
        "jsonOrdered" => later("ORDERED of JSON_SERIALIZE", "23", "\"JSON_SERIALIZE\", page 203 of the SQL Language Reference 23ai"),
        "jsonScalarError" | "jsonScalarEmpty" => {
            later("ON ERROR and EMPTY STRING ON NULL of JSON_SCALAR", "23", "\"JSON_SCALAR\", page 202 of the SQL Language Reference 23ai")
        }
        "jsonIsScalars" => later("ALLOW SCALARS and DISALLOW SCALARS of IS JSON", "21", "\"IS JSON Condition\", 6-26 of the SQL Language Reference 21c"),
        "jsonIsModifierList" | "jsonIsParens" | "jsonIsValidate" => later(
            "the modifiers of IS JSON, its arguments in parentheses and VALIDATE",
            "23",
            "IS_JSON_condition::=, \"IS JSON Condition\", page 30 of the SQL Language Reference 23ai",
        ),
        // The joins of SQL99, the one feature of its syntax which the guide names; not in PL/SQL.
        "tableReferenceList" if is_sql99_join(node) => {
            later("the joins of SQL99", "11.1", "\"SQL99 Syntax Support\", 2-8 of the Programmer's Guide 11.1")
        }
        // A program can embed CREATE FUNCTION ("Creating Stored Subprograms", 6-16 of the Programmer's
        // Guide 19, and the same in 8.0.5 to 26), whose sql_macro_clause makes a SQL macro: SQL_MACRO
        // from 19, with (SCALAR) or (TABLE) from 21. The grammar takes the rest of CREATE as it is.
        "createStatement" if sql_macro(node).is_some() => match sql_macro(node) {
            Some(true) => later(
                "SQL_MACRO (SCALAR) and SQL_MACRO (TABLE) of CREATE FUNCTION",
                "21",
                "\"SQL_MACRO Clause\", 14-166 of the PL/SQL Language Reference 21c",
            ),
            _ => later(
                "SQL_MACRO of CREATE FUNCTION (SQL macros)",
                "19",
                "\"SQL_MACRO Clause\", page 154 of chapter 13 of the PL/SQL Language Reference 19 (E96448-09)",
            ),
        },
        // Oracle: what came with a later release than Oracle8.0, by the SQL Reference of the first
        // release which has it.
        "forUpdateWait" if has_word(node, &["WAIT"]) => {
            later("WAIT n in FOR UPDATE", "9.0", "for_update_clause of SELECT, 17-11 of the Oracle9i SQL Reference 9.0.1")
        }
        "materializedView" => later("MATERIALIZED VIEW", "8.1.5", "CREATE MATERIALIZED VIEW / SNAPSHOT, 7-300 of the Oracle8i SQL Reference 8.1.5"),
        "globalTempTable" => later("GLOBAL TEMPORARY TABLE", "8.1.5", "CREATE TABLE, 7-359 of the Oracle8i SQL Reference 8.1.5"),
        "onCommit" => later("ON COMMIT of a temporary table", "8.1.5", "CREATE TABLE, 7-359 of the Oracle8i SQL Reference 8.1.5"),
        "virtualColumn" => later("a virtual column, GENERATED ALWAYS AS (...)", "11.1", "virtual_column_definition::=, 12-9 of the SQL Language Reference 11.1"),
        "identityColumn" => later("GENERATED ... AS IDENTITY", "12.1", "identity_clause::=, 12-13 of the SQL Language Reference 12.1"),
        "partitionByHash" => later("PARTITION BY HASH", "8.1.5", "hash_partitioning::=, 7-365 of the Oracle8i SQL Reference 8.1.5"),
        "partitionByList" => later("PARTITION BY LIST", "9.0", "list_partitioning::=, 14-15 of the Oracle9i SQL Reference 9.0.1"),
        "indexKeyColumn" if node.program_text().contains('(') => {
            later("an index on an expression (a function-based index)", "8.1.5", "CREATE INDEX, 7-273 of the Oracle8i SQL Reference 8.1.5")
        }
        // Oracle: WITH READ ONLY and WITH CHECK OPTION of a view, from 8.0 (CREATE VIEW, 4-364 of
        // the Oracle8 SQL Reference 8.0.5); of the subquery of DELETE, INSERT and UPDATE, from 8.1.5
        // (DELETE, dml_table_expression_clause::=, 7-438 of the Oracle8i SQL Reference 8.1.5; the same
        // in UPDATE). ORGANIZATION HEAP and INDEX of CREATE TABLE, from 8.0 (CREATE TABLE, 4-308 of
        // the Oracle8 SQL Reference 8.0.5).
        "subqueryRestriction" if node.ancestor("viewDefinition").is_some() => {
            later("WITH READ ONLY and WITH CHECK OPTION of a view", "8.0.5", "CREATE VIEW, 4-364 of the Oracle8 SQL Reference 8.0.5")
        }
        "subqueryRestriction" => {
            later("WITH READ ONLY and WITH CHECK OPTION of a subquery", "8.1.5", "DELETE, dml_table_expression_clause::=, 7-438 of the Oracle8i SQL Reference 8.1.5")
        }
        "organization" => later("ORGANIZATION HEAP and INDEX of CREATE TABLE", "8.0.5", "CREATE TABLE, 4-308 of the Oracle8 SQL Reference 8.0.5"),
        // CREATE SEQUENCE: KEEP, NOKEEP, SESSION and GLOBAL of 12.1; SHARING of 12.2; SCALE, EXTEND and
        // NOSCALE of 18; SHARD, NOSHARD and IF NOT EXISTS of 19.
        "sequenceDefinition" if has_word(node, &["SHARING"]) => {
            later("SHARING of CREATE SEQUENCE", "12.2", "create_sequence::=, 15-3 of the SQL Language Reference 12.2")
        }
        "sequenceDefinition" if has_word(node, &["IF"]) => later("IF NOT EXISTS of CREATE SEQUENCE", "19", "create_sequence::=, page 3 of the SQL Language Reference 19c"),
        "sequenceOption" => match node.program_text().trim().to_uppercase().as_str() {
            "KEEP" | "NOKEEP" | "SESSION" | "GLOBAL" => {
                later("KEEP, NOKEEP, SESSION and GLOBAL of CREATE SEQUENCE", "12.1", "create_sequence::=, 15-97 of the SQL Language Reference 12.1")
            }
            text if text.starts_with("SHARD") || text == "NOSHARD" => {
                later("SHARD and NOSHARD of CREATE SEQUENCE", "19", "create_sequence::=, page 3 of the SQL Language Reference 19c")
            }
            text if text.starts_with("SCALE") || text.starts_with("EXTEND") || text.starts_with("NOEXTEND") || text == "NOSCALE" => {
                later("SCALE, EXTEND and NOSCALE of CREATE SEQUENCE", "18", "create_sequence::=, 15-3 of the SQL Language Reference 18c")
            }
            _ => None,
        },
        "requestStatement" => later("REQUEST BEGIN and REQUEST END", "26","from 23.6: \"Changes in Pro*COBOL\" and 5.10 of the Programmer's Guide 26"),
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
/// are calls, a single expression after IN of 20 is a cursor or an expression, and the methods
/// EXTEND, TRIM and LIMIT of 8.0 may be fields of a record (the tables of PL/SQL 2.3, of Pro*COBOL
/// 1.8, have EXISTS, COUNT, FIRST, LAST, PRIOR, NEXT and DELETE: "Using PL/SQL Table Attributes" of
/// chapter 4 of its User's Guide and Reference; a nested table or VARRAY of a block is declared, and
/// so reported, in it).
fn later_plsql(node: &Rc<Tree>, at: usize) -> Option<Later> {
    let mut all: Vec<Later> = Vec::new();
    let mut add = |what, since, page| all.push(Later { what, since, page });
    let text = node.program_text().trim().to_uppercase();
    let first = text.split(|c: char| !(c.is_alphanumeric() || c == '_')).next().unwrap_or_default().to_string();
    let word = node.start_token().map(|t| t.text().to_uppercase()).unwrap_or_default();
    match node.name()? {
        // 8.0 (appendix A, "New Features", of the PL/SQL User's Guide and Reference 8.0): nested tables
        // and VARRAYs (4-5), the LOB types (2-19), NCHAR and NVARCHAR2 (2-17). PL/SQL 2.3, of Pro*COBOL
        // 1.8, has only the tables INDEX BY BINARY_INTEGER ("PL/SQL Tables", chapter 4 of its guide).
        "plsqlNestedTableType" | "plsqlVarrayType" => {
            add("nested tables and VARRAYs", "8.0.5", "\"Defining and Declaring Collections\", 4-5 of the PL/SQL User's Guide and Reference 8.0")
        }
        "plsqlDatatype" if text == word && matches!(word.as_str(), "BLOB" | "CLOB" | "NCLOB" | "BFILE") => {
            add("the LOB types", "8.0.5", "\"LOB Types\", 2-19 of the PL/SQL User's Guide and Reference 8.0")
        }
        "plsqlDatatype" if matches!(first.as_str(), "NCHAR" | "NVARCHAR2" | "NATIONAL") => {
            add("NCHAR and NVARCHAR2", "8.0.5", "\"NLS Character Types\", 2-17 of the PL/SQL User's Guide and Reference 8.0")
        }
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
        // Only with a clause: called as a list of expressions each may be a function of the user,
        // which in PL/SQL may also give a BOOLEAN.
        "jsonValue" | "jsonQuery" | "jsonExists" if has_json_clause(node) => add(
            match node.name().unwrap_or_default() {
                "jsonValue" => "JSON_VALUE",
                "jsonQuery" => "JSON_QUERY",
                _ => "JSON_EXISTS",
            },
            "12.2",
            JSON_IN_PLSQL,
        ),
        // The other SQL/JSON functions and IS JSON, from 12.2 in PL/SQL, or from their own release if
        // later; JSON_TABLE and JSON_TEXTCONTAINS, which PL/SQL never takes, are reported by
        // json_not_in_plsql from 12.2 on.
        "isJsonTail" => add("IS JSON", "12.2", JSON_IN_PLSQL),
        _ => {
            if let Some(form) = json_function(node).filter(|_| has_json_clause(node)) {
                let since = form.since.unwrap_or("12.2");
                match index(since) > index("12.2") {
                    true => add(form.what, since, form.page),
                    false => add(form.what, "12.2", JSON_IN_PLSQL),
                }
            }
        }
    }
    all.into_iter().find(|l| index(l.since) > at)
}

/// What a column of JSON_TABLE has which came later than 12.1, the latest of it, by the diagrams of
/// JSON_column_definition (JSON_exists_column, JSON_query_column, JSON_value_column, JSON_nested_path)
/// of each release: 12.1 and 12.2 have a type before EXISTS, FORMAT JSON or PATH, a path in quotes,
/// NESTED PATH and ON ERROR (7-154 of 12.1, 7-168 of 12.2); 18 has the type optional, TRUNCATE, ON
/// EMPTY of the query and value columns, NESTED without PATH and a path of dots (7-164 and 7-165 of
/// 18c); 19 ON EMPTY of the exists column (page 166 of 19c); 20 ALLOW and DISALLOW SCALARS of the
/// query column (7-179 of 20c); 21 ON MISMATCH of the value column (7-176 of 21c).
fn json_column_later(node: &Rc<Tree>) -> Option<Later> {
    // The words of the column, without its strings.
    let text = node.program_text().to_uppercase();
    let mut words: Vec<String> = Vec::new();
    let mut quoted = false;
    let mut word = String::new();
    for c in text.chars() {
        match c {
            '\'' => {
                quoted = !quoted;
                if !quoted {
                    words.push("'".into());
                }
            }
            _ if quoted => {}
            c if c.is_alphanumeric() || c == '_' || c == '$' || c == '#' => word.push(c),
            c => {
                if !word.is_empty() {
                    words.push(std::mem::take(&mut word));
                }
                if !c.is_whitespace() {
                    words.push(c.to_string());
                }
            }
        }
    }
    if !word.is_empty() {
        words.push(word);
    }
    let has = |w: &str| words.iter().any(|x| x == w);
    let pair = |a: &str, b: &str| words.windows(2).any(|p| p[0] == a && p[1] == b);
    let path_of_dots = words.windows(2).any(|p| p[0] == "PATH" && p[1] != "'");
    let mut found: Vec<Later> = Vec::new();
    let mut add = |what, since, page| found.push(Later { what, since, page });
    if node.is_node_named("jsonNestedPath") {
        // Only the words before its own COLUMNS.
        let head: Vec<&String> = words.iter().take_while(|w| *w != "COLUMNS").collect();
        if head.get(1).is_some_and(|w| *w != "PATH") || head.windows(2).any(|p| p[0] == "PATH" && p[1] != "'") {
            add("NESTED without PATH and a path of dots in JSON_TABLE", "18", "JSON_nested_path::= and JSON_path::=, 7-165 of the SQL Language Reference 18c");
        }
    } else {
        if words.get(1).is_some_and(|w| matches!(w.as_str(), "EXISTS" | "FORMAT" | "PATH")) {
            add("a column of JSON_TABLE without a type", "18", "JSON_exists_column::= to JSON_value_column::=, 7-164 of the SQL Language Reference 18c");
        }
        if has("TRUNCATE") || path_of_dots || (pair("ON", "EMPTY") && !has("EXISTS")) {
            add(
                "TRUNCATE, ON EMPTY and a path of dots in a column of JSON_TABLE",
                "18",
                "JSON_query_column::= and JSON_value_column::=, 7-164 of the SQL Language Reference 18c",
            );
        }
        if pair("ON", "EMPTY") && has("EXISTS") {
            add("ON EMPTY of an EXISTS column of JSON_TABLE", "19", "JSON_exists_column::=, \"JSON_TABLE\", page 166 of the SQL Language Reference 19c");
        }
        if pair("ALLOW", "SCALARS") || pair("DISALLOW", "SCALARS") {
            add("ALLOW SCALARS and DISALLOW SCALARS of a column of JSON_TABLE", "20", "JSON_query_column::=, 7-179 of the SQL Language Reference 20c");
        }
        if pair("ON", "MISMATCH") {
            add("ON MISMATCH of a column of JSON_TABLE", "21", "JSON_value_column::=, 7-176 of the SQL Language Reference 21c");
        }
    }
    found.into_iter().max_by_key(|l| index(l.since))
}

const JSON_IN_PLSQL: &str =
    "\"Support for SQL JSON operators in PL/SQL\", p. xxxix, and \"SQL Functions in PL/SQL Expressions\", 2-46, of the PL/SQL Language Reference 12.2";

/// The SQL/JSON functions and conditions which have rules of the grammar, other than JSON_VALUE,
/// JSON_QUERY and JSON_EXISTS, with their forms (see forms.rs).
fn json_function(node: &Rc<Tree>) -> Option<&'static forms::Form> {
    match node.name()? {
        "jsonTable" => Some(&forms::JSON_TABLE),
        "isJsonTail" => Some(&forms::IS_JSON),
        "jsonTextcontains" => Some(&forms::JSON_TEXTCONTAINS),
        "jsonEqual" => Some(&forms::JSON_EQUAL),
        "jsonArray" => Some(&forms::JSON_ARRAY),
        "jsonArrayagg" => Some(&forms::JSON_ARRAYAGG),
        "jsonDataguide" => Some(&forms::JSON_DATAGUIDE),
        "jsonObject" => Some(&forms::JSON_OBJECT),
        "jsonObjectagg" => Some(&forms::JSON_OBJECTAGG),
        "jsonMergepatch" => Some(&forms::JSON_MERGEPATCH),
        "jsonSerialize" => Some(&forms::JSON_SERIALIZE),
        "jsonTransform" => Some(&forms::JSON_TRANSFORM),
        "jsonScalar" => Some(&forms::JSON_SCALAR),
        _ => None,
    }
}

/// The nodes of the SQL/JSON functions, which a search for the clauses of one does not go into.
const JSON_FUNCTIONS: &[&str] = &[
    "jsonValue", "jsonQuery", "jsonExists", "jsonTable", "isJson", "isJsonTail", "jsonTextcontains", "jsonEqual", "jsonArray",
    "jsonArrayagg", "jsonDataguide", "jsonObject", "jsonObjectagg", "jsonMergepatch", "jsonSerialize", "jsonTransform", "jsonScalar", "jsonConstructor",
    "subquery",
];

/// What makes a call of an SQL/JSON function more than a list of expressions.
const JSON_CLAUSES: &[&str] = &[
    "jsonFormat", "jsonOnNull", "jsonReturning", "jsonStrict", "jsonUniqueKeys", "jsonObjectKeyValue", "jsonObjectColon",
    "jsonObjectStar", "jsonObjectWildcard", "jsonAggOrder", "jsonFilter", "jsonPretty", "jsonAscii", "jsonOrdered",
    "jsonSerializeTruncate", "jsonSerializeOnError", "jsonMergepatchTruncate", "jsonOnError", "jsonScalarSql", "jsonScalarJson",
    "jsonScalarNull", "jsonScalarError", "jsonScalarEmpty", "jsonTransformOperations",
];

/// Whether a call of an SQL/JSON function has more than a list of expressions: FORMAT JSON or a clause,
/// which a function of the user cannot have (user_defined_function::=, 6-222 of the SQL Reference 9.2).
/// JSON_TABLE always has COLUMNS, JSON_OBJECTAGG always VALUE, and IS JSON is no call.
fn has_json_clause(node: &Rc<Tree>) -> bool {
    match node.name() {
        Some("jsonValue" | "jsonQuery" | "jsonExists") => node.children().iter().filter(|c| c.is_node()).any(|c| match c.name() {
            Some("jsonInput") => c.child_named("jsonFormat").is_some(),
            Some("jsonPath") => false,
            _ => true,
        }),
        Some("jsonTable" | "jsonObjectagg" | "isJsonTail") => true,
        _ => {
            fn find(node: &Rc<Tree>) -> bool {
                node.children().iter().filter(|c| c.is_node()).any(|c| {
                    let name = c.name().unwrap_or_default();
                    JSON_CLAUSES.contains(&name) || (!JSON_FUNCTIONS.contains(&name) && find(c))
                })
            }
            find(node)
        }
    }
}

/// The form of SQL of a call of an SQL/JSON function outside PL/SQL: with a clause, as a function of
/// the user may have the name; JSON_EXISTS, JSON_EQUAL and JSON_TEXTCONTAINS as conditions, where no
/// function of the user can be before 23 (forms::CONDITIONS); JSON_TABLE in FROM, and IS JSON.
fn json_form(node: &Rc<Tree>) -> Option<&'static forms::Form> {
    match node.name()? {
        "jsonValue" if has_json_clause(node) => Some(&forms::JSON_VALUE),
        "jsonQuery" if has_json_clause(node) => Some(&forms::JSON_QUERY),
        "jsonExists" => Some(&forms::JSON_EXISTS),
        "jsonEqual" | "jsonTextcontains" => json_function(node),
        _ => json_function(node).filter(|_| has_json_clause(node)),
    }
}

/// What a block of PL/SQL cannot have in an expression of PL/SQL, only in its statements of SQL: "In
/// PL/SQL expressions, you can use all SQL functions except" ("SQL Functions in PL/SQL Expressions",
/// 2-46 of the PL/SQL Language Reference 12.2, 2-47 of 18, the same in 19; 3-47 of 20, 3-46 of 21,
/// the same in 23 and 26): JSON_ARRAYAGG, JSON_OBJECTAGG (JSON_OBJAGG in 12.2), JSON_TABLE and
/// JSON_TEXTCONTAINS from 12.2; JSON_EQUAL in 18 and 19 only; JSON_DATAGUIDE, JSON_MERGEPATCH and
/// JSON_TRANSFORM from 20. Only where the call is that of the function of SQL: JSON_TEXTCONTAINS,
/// JSON_EQUAL and JSON_DATAGUIDE have only expressions, so they may be functions of the user, which in
/// PL/SQL may also give a BOOLEAN.
fn json_not_in_plsql(node: &Rc<Tree>, version: &str) -> Option<String> {
    let at = index(version);
    let (what, from) = match node.name()? {
        "jsonArrayagg" => ("JSON_ARRAYAGG", "12.2"),
        "jsonObjectagg" => ("JSON_OBJECTAGG", "12.2"),
        "jsonTable" => ("JSON_TABLE", "12.2"),
        "jsonMergepatch" => ("JSON_MERGEPATCH", "20"),
        "jsonTransform" => ("JSON_TRANSFORM", "20"),
        _ => return None,
    };
    if at < index(from) || !has_json_clause(node) {
        return None;
    }
    let page = match at {
        _ if at < index("18") => "2-46 of the PL/SQL Language Reference 12.2",
        _ if at < index("20") => "2-47 of the PL/SQL Language Reference 18c, the same in 19c",
        _ if at < index("21") => "3-47 of the PL/SQL Language Reference 20c",
        _ => "3-46 of the PL/SQL Language Reference 21c, the same in 23ai and 26ai",
    };
    Some(format!(
        "Pro*COBOL {version} takes {what} in a block of PL/SQL only in a statement of SQL, not in an expression of PL/SQL (\"SQL Functions in PL/SQL Expressions\", {page})."
    ))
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

/// Of CREATE [OR REPLACE] FUNCTION with SQL_MACRO: whether a parenthesis follows SQL_MACRO (the
/// SCALAR or TABLE of 21); `None` without it.
fn sql_macro(node: &Rc<Tree>) -> Option<bool> {
    let text = node.program_text().to_uppercase();
    let words: Vec<&str> = text.split(|c: char| !(c.is_alphanumeric() || c == '_')).filter(|w| !w.is_empty()).collect();
    let function = matches!(words.as_slice(), ["CREATE", "FUNCTION", ..] | ["CREATE", "OR", "REPLACE", "FUNCTION", ..]);
    let at = text.find("SQL_MACRO").filter(|&i| {
        let before = text[..i].chars().next_back();
        let after = text[i + "SQL_MACRO".len()..].chars().next();
        !before.is_some_and(|c| c.is_alphanumeric() || c == '_') && !after.is_some_and(|c| c.is_alphanumeric() || c == '_')
    })?;
    function.then(|| text[at + "SQL_MACRO".len()..].trim_start().starts_with('('))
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

/// The nodes of SQL.kg right around a `columnReference` which names a column and is no expression, so that NULL there is no value.
const COLUMNS_NAMED: &[&str] = &[
    "insertColumns", "columnList", "tableElement", "assignmentTargets", "commonTableExpression", "viewDefinition", "updatability", "columnModification",
    "alterAction", "triggerEvent", "lobStorage", "analyzeFor", "privilege", "unpivotInValue",
];

/// BULK COLLECT outside a block of PL/SQL, in any version.
const BULK_COLLECT: &str = "BULK COLLECT is of PL/SQL (\"BULK COLLECT Clause\" of the PL/SQL Language Reference 26); the embedded SELECT, FETCH and RETURNING of Pro*COBOL have INTO alone (E.54, E.26, E.18, E.30 and E.56 of the Programmer's Guide 26).";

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
    // DECLARE TABLE, for SQLCHECK=SEMANTICS, which SQLCHECK in the program cannot raise.
    let declared = if options.sqlcheck == SqlCheck::Semantics { semantics::declared(tree) } else { semantics::Declared::new() };
    // Whether an EXEC SQL statement was before, and MAXLITERAL in the program (14.7.31 of the guide 19c).
    let (mut seen_sql, mut maxliteral) = (false, false);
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
        // A block of PL/SQL needs SQLCHECK=SEMANTICS: with SYNTAX, and NONE of 1.8 and 8.0.5, "PL/SQL
        // blocks are not allowed".
        if in_sql && !in_plsql && node.is_node_named("plsqlBlockStatement") && sqlcheck_now != SqlCheck::Semantics {
            out.extend(node.start_token().map(|t| (t, plsql_needs_semantics(sqlcheck_now))));
        }
        let in_plsql = in_plsql || node.is_node_named("plsqlBlockStatement");
        seen_sql |= node.is_node_named("execSQLStatement");
        // The forms of SQL99 in the SQL of the database (see the module forms).
        if in_sql && node.is_node_named("sqlStatement") {
            literal_words = forms::not_names(&node);
            for (token, form) in forms::forms(&node) {
                out.extend(of_form(form, version, options).map(|say| (token, say)));
            }
            // The names against DECLARE TABLE with SQLCHECK=SEMANTICS (see the module semantics).
            if !in_plsql && sqlcheck_now == SqlCheck::Semantics {
                out.extend(semantics::objections(&node, &declared, options.userid));
            }
        }
        if in_sql && !in_plsql && forms::is_table_as(&node) {
            out.extend(node.start_token().and_then(|t| of_form(&forms::TABLE_AS, version, options).map(|say| (t, say))));
        }
        // Of 12.1 after APPLY, which is reported itself.
        if in_sql && !in_plsql && node.is_node_named("tableFunction") && !is_applied(&node) {
            out.extend(node.start_token().and_then(|t| of_form(&forms::TABLE_FUNCTION, version, options).map(|say| (t, say))));
        }
        if in_sql && !in_plsql {
            out.extend(forms::of_condition(&node).and_then(|(t, form)| of_form(form, version, options).map(|say| (t, say))));
        }
        if let Some(alias) = node.child_named("correlationName").filter(|_| in_sql && !in_plsql && node.is_node_named("insertStatement")) {
            out.extend(alias.start_token().and_then(|t| of_form(&forms::INSERT_ALIAS, version, options).map(|say| (t, say))));
        }
        if let Some(form) = forms::of_insert(&node).filter(|_| in_sql && !in_plsql) {
            out.extend(node.start_token().and_then(|t| of_form(form, version, options).map(|say| (t, say))));
        }
        // What is in a function which the version does not have is not reported again.
        if let Some(form) = json_form(&node).filter(|_| in_sql && !in_plsql) {
            if let Some(say) = of_form(form, version, options) {
                out.extend(node.start_token().map(|t| (t, say)));
                continue;
            }
        }
        if let Some((name, value)) = oracle_option(&node) {
            match (name.as_str(), sqlcheck(&value, version)) {
                ("SQLCHECK", Ok(level)) if level > options.sqlcheck => out.extend(node.start_token().map(|t| {
                    (t, format!("SQLCHECK={value} in the program cannot be higher than SQLCHECK from outside it, which is lower (7-35 of the Programmer's Guide 8.0.5; 14-28 of 10.2)."))
                })),
                ("SQLCHECK", Ok(level)) => sqlcheck_now = level,
                ("SQLCHECK", Err(why)) => out.extend(node.start_token().map(|t| (t, why))),
                // "You can enter MAXLITERAL inline but your program can set its value just once, and the
                // EXEC ORACLE statement must precede the first EXEC SQL statement. Otherwise, Pro*COBOL
                // issues a warning message, ignores the extra or misplaced EXEC ORACLE statement".
                ("MAXLITERAL", _) if seen_sql || maxliteral => out.extend(node.start_token().map(|t| {
                    (t, format!("MAXLITERAL={value}: Pro*COBOL ignores it with a warning, as a program sets MAXLITERAL inline just once, before its first EXEC SQL statement (Programmer's Guide 19c, 14.7.31, GUID-EF5CB1FC)."))
                })),
                ("MAXLITERAL", _) => maxliteral = true,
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
            // NULL as a value ("Nulls", chapter 2 of the SQL Language Reference 19), which the grammar takes for a column.
            let is_null = word == "NULL"
                && node.parent().is_some_and(|p| {
                    p.is_node_named("columnReference")
                        && !p.has_child("tableQualifier")
                        && !p.parent().is_some_and(|around| COLUMNS_NAMED.iter().any(|n| around.is_node_named(n)))
                });
            // With SQLCHECK=NONE of 1.8 and 8.0.5 the precompiler checks no syntax (7-35 of the guide 8.0.5).
            if in_place && !in_plsql && !delimited && !is_null && sqlcheck_now != SqlCheck::None && reserved.contains(&word.as_str())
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
        // What PL/SQL takes only in its statements of SQL, not in its expressions.
        if in_plsql && node.ancestor("plsqlSql").is_none() {
            if let Some(say) = json_not_in_plsql(&node, version) {
                out.extend(node.start_token().map(|t| (t, say)));
                continue;
            }
        }
        if let Some(why) = if in_plsql { not_in_block(&node) } else { None } {
            if let Some(token) = node.start_token() {
                out.push((token, format!("A block of PL/SQL of Pro*COBOL is an anonymous block, and it cannot have {why}.")));
            }
            continue;
        }
        let later = if in_sql { later_sql(&node) } else { None };
        // In a block of PL/SQL the SQL/JSON functions are those of PL/SQL, from 12.2, not the SQL of 12.1.
        let later = if in_plsql && (matches!(node.name(), Some("jsonValue" | "jsonQuery" | "jsonExists")) || json_function(&node).is_some()) {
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
        None => Some(format!("No SQL Language Reference of Oracle up to 26 has {what} ({source}).")),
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

#[cfg(test)]
mod tests {
    use cobaltite_rules::oracle::{input_line_problems, InputLine, InputLineProblem, InputLines};

    /// The lines which Pro*COBOL reads, by the columns in which Cobaltite reads them: Pro*COBOL counts
    /// bytes of the encoding (the user's decision of 2026-12-22; docs/evidence/sql.md, procobol-multibyte-columns),
    /// and so does Cobaltite in Shift_JIS or EUC (MF HRCDRHCDIRCH, HRLHLHINTR01U999; IBM SC27-8713-03, p. 809);
    /// § and × have two bytes there, and U+FFE8 none (Coding Areas, GUID-776F3ADD; IRECLEN, GUID-251BA944).
    #[test]
    fn input_lines_by_the_columns_of_cobaltite() {
        let check = |text: &str, encoding: Option<&str>, in_block: bool| -> Vec<InputLineProblem> {
            let text: Vec<char> = text.chars().collect();
            input_line_problems(InputLines::default(), &InputLine { format: "FIXED", text: &text, columns: &[], in_block, tabs: &[], encoding, in_comment: false, in_copybook: false })
        };
        let sjis = Some("Shift_JIS");
        let sql = "           EXEC SQL SELECT A FROM T WHERE B =";
        assert!(check(&format!("{sql:<60}'テスト'    00000010"), sjis, true).is_empty());
        let across = check(&format!("{sql:<71}テ"), sjis, true);
        assert!(across.len() == 1 && across[0].1.contains("in columns 72 to 73 counted in bytes of Shift_JIS"), "{across:?}");
        // § and ×: two bytes, so two columns, as Cobaltite reads a source in Shift_JIS too (docs/evidence/micro-focus.md,
        // euc-halfwidth-kana-columns).
        assert!(check(&format!("{sql:<60}'§×'"), sjis, true).is_empty());
        let moved = check(&format!("{sql:<70}'§'"), sjis, true);
        assert!(moved.len() == 1 && moved[0].1.contains("in columns 72 to 73 counted in bytes of Shift_JIS, across the end of an area"), "{moved:?}");
        let ireclen = check(&format!("{:<70}{}", "           DISPLAY 'A'.", "§".repeat(6)), sjis, false);
        assert!(ireclen.len() == 1 && ireclen[0].1.contains("text in column 82 of a line of Pro*COBOL, beyond IRECLEN=80"), "{ireclen:?}");
        let unknown = check("           DISPLAY '\u{FFE8}'.", sjis, false);
        assert!(unknown.len() == 1 && unknown[0].0 == "bytes" && unknown[0].1.contains("U+FFE8"), "{unknown:?}");
    }
}
