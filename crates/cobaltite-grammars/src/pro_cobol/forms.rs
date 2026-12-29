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
//! The features without a form here are in docs/using/input/README.md, with what was checked.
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
const IS_DISTINCT_FROM: Form = form("T151, T152", "IS [NOT] DISTINCT FROM", None, "no such condition in Table 6-1, page 3 of chapter 6 of the SQL Language Reference 26ai, or in the SQL References from 8.0 on, and neither feature in the appendix \"Oracle and Standard SQL\" of 9.0.1 to 26", false);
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
pub(super) const INSERT_ALIAS: Form = oracle("the alias of the table of INSERT", "8.1.5", "table_expression_clause::= of INSERT, 7-512, and t_alias, 7-517 of the SQL Reference 8.1.5; INSERT of the Oracle8 SQL Reference 8.0, 4-452, has none");
const INSERT_SET: Form = oracle("SET in INSERT", "23", "insert_set_clause::= of INSERT, page 70 of chapter 18 of the SQL Language Reference 23ai, which that of 21 has not");
const INSERT_BY_NAME: Form = oracle("BY NAME and BY POSITION before the query of INSERT", "23", "by_name_position_clause::= of INSERT, page 70 of chapter 18 of the SQL Language Reference 23ai, which that of 21 has not");
const INSERT_ROWS: Form = oracle("more than one row in VALUES of INSERT", "23", "insert_values_clause::= of INSERT, page 70 of chapter 18 of the SQL Language Reference 23ai; values_clause::= of 21 has one row");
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
const VALID_TIME: Form = oracle("PERIOD FOR in the flashback query (Temporal Validity)", "12.1", "flashback_query_clause::= of SELECT, 19-7 of the SQL Language Reference 12.1");
const PARTITION_FOR: Form = oracle("PARTITION FOR and SUBPARTITION FOR", "11.1", "partition_extension_clause::= of DELETE, 17-26 of the SQL Language Reference 11.1");
const TABLE_VALUES: Form = oracle("VALUES as a table (the table value constructor)", "23", "values_clause::= of SELECT, page 48 of chapter 19 of the SQL Language Reference 23ai");
const LIKEC: Form = oracle("LIKEC, LIKE2 and LIKE4", "9.0", "like_condition::=, \"LIKE Conditions\", 5-12 of the SQL Reference 9.0.1; the SQL References 8.1.5 and 8.1.7 have LIKE only");
const MULTISET: Form = oracle("MEMBER OF and SUBMULTISET OF", "10.1", "the new conditions of \"What's New\", p. xxxix, \"MEMBER\", 6-26, and \"SUBMULTISET\", 6-29 of the SQL Reference 10.1");
const COLLECTION: Form = oracle("IS A SET and IS EMPTY", "10.1", "the new conditions of \"What's New\", p. xxxix, \"IS A SET\", 6-17, and \"IS EMPTY\", 6-19 of the SQL Reference 10.1");
const FLOATING_POINT: Form = oracle("IS NAN and IS INFINITE", "10.1", "the new conditions of \"What's New\", p. xxxix, and \"Floating-Point Conditions\", 6-9 of the SQL Reference 10.1");
const IN_VALUES: Form = oracle("IN with VALUES", "23", "in_condition::=, page 39 of chapter 6 of the SQL Language Reference 23ai, which that of 21 has without values_clause");
const COLLATE: Form = oracle("the COLLATE operator", "12.2", "\"COLLATE Operator\", 4-3 of the SQL Language Reference 12.2");
pub(super) const TABLE_FUNCTION: Form = oracle("a table function in FROM without TABLE", "18", "\"The TABLE operator is optional\", 12-56 of the PL/SQL Language Reference 18");
const ROW_LIMITING: Form = oracle("OFFSET and FETCH FIRST or NEXT in a query", "12.1", "\"Changes in This Release\" and row_limiting_clause of SELECT, 19-41 of the SQL Language Reference 12.1");
const MATCH_RECOGNIZE: Form = oracle("MATCH_RECOGNIZE", "12.1", "\"Changes in This Release\" and row_pattern_clause of SELECT, 19-44 of the SQL Language Reference 12.1");
const WINDOW: Form = oracle("the WINDOW clause", "20", "\"What's New\", p. xxxii, of the SQL Language Reference 20c: window_clause of SELECT");
const GRAPH_TABLE: Form = oracle("GRAPH_TABLE", "23", "\"GRAPH_TABLE Operator\", page 18 of chapter 4 of the SQL Language Reference 23ai");
const NO_FROM: Form = oracle("SELECT without FROM", "23", "\"SELECT Without FROM Clause\", p. iii of \"Changes in This Release\" of the SQL Language Reference 23ai");
const DIRECT_JOIN: Form = oracle("FROM or USING of UPDATE and DELETE (direct joins)", "23", "from_using_clause::= of DELETE, page 221 of chapter 15, and of UPDATE, page 152 of chapter 19 of the SQL Language Reference 23ai");
const OLD_NEW: Form = oracle("OLD and NEW in RETURNING", "23", "returning_clause::= of UPDATE, page 154 of chapter 19 of the SQL Language Reference 23ai");
const GROUP_BY_ALL: Form = oracle("GROUP BY ALL", "23", "group_by_clause of SELECT, page 86 of chapter 19 of the SQL Language Reference 23ai");
const QUALIFY: Form = oracle("QUALIFY", "26", "qualify_clause::= of SELECT, page 58 of chapter 19 of the SQL Language Reference 26ai");
const JOIN_TO_ONE: Form = oracle("JOIN TO ONE", "26", "join_to_one_clause::= of SELECT, page 47 of chapter 19 of the SQL Language Reference 26ai");
const CONTAINERS: Form = oracle("CONTAINERS", "12.1", "\"Changes in This Release\" and containers_clause::= of table_reference of SELECT, 19-6 and 19-9 of the SQL Language Reference 12.1");
const SHARDS: Form = oracle("SHARDS", "18", "\"Changes in This Release\", p. xxxii, and shards_clause of SELECT, 19-47 of the SQL Language Reference 18");
const HIERARCHIES: Form = oracle("HIERARCHIES of an analytic view", "12.2", "query_table_expression::= of SELECT, 19-43 of the SQL Language Reference 12.2");
const ANALYTIC_VIEW: Form = oracle("ANALYTIC VIEW in FROM (inline analytic views)", "18", "inline_analytic_view of SELECT, 19-41 and 19-43 of the SQL Language Reference 18");
const OVER_HIERARCHY: Form = oracle("OVER (HIERARCHY ...) of the analytic views", "18", "\"Analytic View Expressions\", 5-4 of the SQL Language Reference 18");
const BOOLEAN: Form = oracle("TRUE, FALSE, a name or a host variable as a condition (BOOLEAN)", "23", "\"SQL Support for Boolean Data Type\", p. ii of \"Changes in This Release\", and page 34 of chapter 2 of the SQL Language Reference 23ai");
const LISTAGG: Form = oracle("LISTAGG ... WITHIN GROUP", "11.2", "\"LISTAGG\", 5-136 of the SQL Language Reference 11.2");
const ON_OVERFLOW: Form = oracle("ON OVERFLOW of LISTAGG", "12.2", "listagg_overflow_clause of \"LISTAGG\", 7-191 of the SQL Language Reference 12.2");
const DISTANCE: Form = oracle("the vector distance operators <->, <=> and <#>", "23", "\"VECTOR_DISTANCE\", page 485 of chapter 7, and page 2 of chapter 4 of the SQL Language Reference 23ai");
const KEEP: Form = oracle("KEEP (DENSE_RANK FIRST or LAST ...)", "9.0", "\"FIRST\", 6-59 of the SQL Reference 9.0.1");
const IGNORE_NULLS: Form = oracle("IGNORE NULLS in FIRST_VALUE and LAST_VALUE", "10.1", "\"FIRST_VALUE\", 7-79, and \"LAST_VALUE\" of the SQL Reference 10.1");
const NULLS_ORDER: Form = oracle("NULLS FIRST and NULLS LAST", "8.1.6", "order_by_clause of SELECT, 7-580 of the Oracle8i SQL Reference 8.1.6");
const RESPECT_NULLS: Form = oracle(
    "RESPECT NULLS and IGNORE NULLS after the arguments, in LAG and LEAD, and FROM FIRST or LAST of NTH_VALUE",
    "11.2",
    "\"FIRST_VALUE\", 5-103, \"LAG\", 5-124, and \"NTH_VALUE\", 5-167 of the SQL Language Reference 11.2",
);
const CONVERSION: Form = oracle(
    "DEFAULT ... ON CONVERSION ERROR, and a format in CAST",
    "12.2",
    "\"Changes in This Release\", p. xxxvi, and \"CAST\", 7-51 of the SQL Language Reference 12.2",
);
const MINING_OVER: Form = oracle(
    "the analytic syntax of the data mining functions (OVER)",
    "12.1",
    "\"Changes in This Release\", p. xxxiii, and \"CLUSTER_ID\", 7-50 of the SQL Language Reference 12.1",
);

/// The functions of data mining, whose analytic syntax (with OVER) came with 12.1 ("Changes in This
/// Release", p. xxxiii of the SQL Language Reference 12.1).
const MINING: &[&str] = &[
    "CLUSTER_DETAILS", "CLUSTER_DISTANCE", "CLUSTER_ID", "CLUSTER_PROBABILITY", "CLUSTER_SET", "FEATURE_DETAILS", "FEATURE_ID",
    "FEATURE_SET", "FEATURE_VALUE", "PREDICTION", "PREDICTION_COST", "PREDICTION_DETAILS", "PREDICTION_PROBABILITY", "PREDICTION_SET",
];

// JSON_VALUE, JSON_QUERY and JSON_EXISTS have rules of the grammar (jsonValue, jsonQuery and
// jsonExists of SQL.kg), which pro_cobol.rs reports with these, as the others of [`CONDITIONS`] and
// [`KEYWORDED`]: JSON_VALUE and JSON_QUERY with a clause, and JSON_EXISTS as a condition.
pub(super) const JSON_VALUE: Form = oracle("JSON_VALUE with its clauses", "12.1", "\"JSON_VALUE\", 7-162 of the SQL Language Reference 12.1");
pub(super) const JSON_QUERY: Form = oracle("JSON_QUERY with its clauses", "12.1", "\"JSON_QUERY\", 7-147 of the SQL Language Reference 12.1");
pub(super) const JSON_EXISTS: Form = oracle("JSON_EXISTS", "12.1", "\"JSON_EXISTS Condition\", 6-24 of the SQL Language Reference 12.1");
// The other SQL/JSON functions and conditions, which have rules of the grammar too (jsonTable, isJson,
// jsonTextcontains, jsonEqual, jsonArray, jsonArrayagg, jsonDataguide, jsonObject, jsonObjectagg,
// jsonMergepatch, jsonSerialize, jsonTransform and jsonScalar of SQL.kg): each from the release whose
// SQL Language Reference first has it ("Changes in This Release" of 12.1, pp. xxiv to xxv; the
// functions of 12.2 are on 7-153 to 7-159 of its book).
pub(super) const JSON_TABLE: Form = oracle("JSON_TABLE", "12.1", "\"Changes in This Release\" and \"JSON_TABLE\", 7-154 of the SQL Language Reference 12.1");
pub(super) const IS_JSON: Form = oracle("IS JSON", "12.1", "\"Changes in This Release\" and \"IS JSON Condition\", 6-21 of the SQL Language Reference 12.1");
pub(super) const JSON_TEXTCONTAINS: Form = oracle("JSON_TEXTCONTAINS", "12.1", "\"JSON_TEXTCONTAINS Condition\", 6-27 of the SQL Language Reference 12.1");
pub(super) const JSON_EQUAL: Form = oracle("JSON_EQUAL", "18", "\"JSON_EQUAL Condition\", 6-27 of the SQL Language Reference 18c");
pub(super) const JSON_ARRAY: Form = oracle("JSON_ARRAY with its clauses", "12.2", "\"JSON_ARRAY\", 7-153 of the SQL Language Reference 12.2");
pub(super) const JSON_ARRAYAGG: Form = oracle("JSON_ARRAYAGG with its clauses", "12.2", "\"JSON_ARRAYAGG\", 7-154 of the SQL Language Reference 12.2");
pub(super) const JSON_DATAGUIDE: Form = oracle("JSON_DATAGUIDE", "12.2", "\"JSON_DATAGUIDE\", 7-156 of the SQL Language Reference 12.2");
pub(super) const JSON_OBJECT: Form = oracle("JSON_OBJECT with its clauses", "12.2", "\"JSON_OBJECT\", 7-157 of the SQL Language Reference 12.2");
pub(super) const JSON_OBJECTAGG: Form = oracle("JSON_OBJECTAGG with its clauses", "12.2", "\"JSON_OBJECTAGG\", 7-159 of the SQL Language Reference 12.2");
pub(super) const JSON_MERGEPATCH: Form = oracle("JSON_MERGEPATCH with its clauses", "19", "\"JSON_MERGEPATCH\", page 151 of chapter 7 of the SQL Language Reference 19 (E96310-34)");
pub(super) const JSON_SERIALIZE: Form = oracle("JSON_SERIALIZE with its clauses", "19", "\"JSON_SERIALIZE\", page 165 of chapter 7 of the SQL Language Reference 19 (E96310-34)");
pub(super) const JSON_TRANSFORM: Form = oracle("JSON_TRANSFORM with its clauses", "19", "\"JSON_TRANSFORM\", page 177 of chapter 7 of the SQL Language Reference 19 (E96310-34)");
pub(super) const JSON_SCALAR: Form = oracle("JSON_SCALAR with its clauses", "20", "\"JSON_SCALAR\", 7-176 of the SQL Language Reference 20c");

/// The conditions of Oracle with the syntax of a call: before 23 no function of the user can be a
/// condition, as "Oracle SQL does not support calling of functions with boolean parameters or
/// returns" (6-222 of the SQL Reference 9.2).
const CONDITIONS: &[Form] = &[
    oracle("REGEXP_LIKE", "10.1", "\"What's New\", p. xxxix, and \"REGEXP_LIKE\", 6-27 of the SQL Reference 10.1"),
    oracle("XMLEXISTS", "11.1", "\"XMLEXISTS\", 5-344 of the SQL Language Reference 11.1"),
];

/// The functions of Oracle whose calls can have more than a list of expressions, as a word after a
/// value (`JSON_ARRAY(A NULL ON NULL)`), or a word before a string (`JSON_TRANSFORM(D, SET
/// '$.a' = 1)`), which a function of the user, `name ( [DISTINCT | ALL] expr, ... )`, cannot have
/// (user_defined_function::=, 6-222 of the SQL Reference 9.2). Called as such, they may be functions
/// of the user, so they are not reported then.
const KEYWORDED: &[Form] = &[
    oracle("VECTOR_EMBEDDING with USING", "23", "\"VECTOR_EMBEDDING\", page 490 of chapter 7 of the SQL Language Reference 23ai"),
    // The functions with clauses of their own in chapter 7 of the SQL Language
    // Reference 26, each by the first release whose SQL Reference has it with its clauses.
    oracle("TRANSLATE ... USING", "8.0.5", "\"TRANSLATE ... USING\", 3-48 of the Oracle8 SQL Reference 8.0"),
    oracle("CHR ... USING NCHAR_CS", "8.0.5", "\"CHR\", 3-25 of the Oracle8 SQL Reference 8.0"),
    oracle("EXTRACT (datetime) with its clauses", "9.0", "\"EXTRACT (datetime)\", 6-57 of the SQL Reference 9.0.1"),
    oracle("XMLAGG with its clauses", "9.2", "\"XMLAGG\", 6-210 of the SQL Reference 9.2"),
    oracle("XMLCOLATTVAL with its clauses", "9.2", "\"XMLCOLATTVAL\", 6-212 of the SQL Reference 9.2"),
    oracle("XMLELEMENT with its clauses", "9.2", "\"XMLELEMENT\", 6-214 of the SQL Reference 9.2"),
    oracle("XMLATTRIBUTES with its clauses", "9.2", "XML_attributes_clause of \"XMLELEMENT\", 6-214 of the SQL Reference 9.2"),
    oracle("XMLFOREST with its clauses", "9.2", "\"XMLFOREST\", 6-217 of the SQL Reference 9.2"),
    oracle("PREDICTION with its clauses", "10.2", "\"PREDICTION\", 5-120 of the SQL Reference 10.2"),
    oracle("PREDICTION_COST with its clauses", "10.2", "\"PREDICTION_COST\", 5-122 of the SQL Reference 10.2"),
    oracle("PREDICTION_DETAILS with its clauses", "10.2", "\"PREDICTION_DETAILS\", 5-123 of the SQL Reference 10.2"),
    oracle("PREDICTION_PROBABILITY with its clauses", "10.2", "\"PREDICTION_PROBABILITY\", 5-124 of the SQL Reference 10.2"),
    oracle("PREDICTION_SET with its clauses", "10.2", "\"PREDICTION_SET\", 5-126 of the SQL Reference 10.2"),
    oracle("CLUSTER_ID with its clauses", "10.2", "\"CLUSTER_ID\", 5-29 of the SQL Reference 10.2"),
    oracle("CLUSTER_PROBABILITY with its clauses", "10.2", "\"CLUSTER_PROBABILITY\", 5-30 of the SQL Reference 10.2"),
    oracle("CLUSTER_SET with its clauses", "10.2", "\"CLUSTER_SET\", 5-32 of the SQL Reference 10.2"),
    oracle("FEATURE_ID with its clauses", "10.2", "\"FEATURE_ID\", 5-63 of the SQL Reference 10.2"),
    oracle("FEATURE_SET with its clauses", "10.2", "\"FEATURE_SET\", 5-65 of the SQL Reference 10.2"),
    oracle("FEATURE_VALUE with its clauses", "10.2", "\"FEATURE_VALUE\", 5-67 of the SQL Reference 10.2"),
    oracle("XMLPARSE with its clauses", "10.2", "\"XMLPARSE\", 5-227 of the SQL Reference 10.2"),
    oracle("XMLPI with its clauses", "10.2", "\"XMLPI\", 5-228 of the SQL Reference 10.2"),
    oracle("XMLQUERY with its clauses", "10.2", "\"XMLQUERY\", 5-228 of the SQL Reference 10.2"),
    oracle("XMLROOT with its clauses", "10.2", "\"XMLROOT\", 5-230 of the SQL Reference 10.2"),
    oracle("XMLSERIALIZE with its clauses", "10.2", "\"XMLSERIALIZE\", 5-232 of the SQL Reference 10.2"),
    oracle("XMLTABLE with its clauses", "10.2", "\"XMLTABLE\", 5-232 of the SQL Reference 10.2"),
    oracle("COLLECT with its clauses", "11.1", "\"COLLECT\", 5-49 of the SQL Language Reference 11.1"),
    oracle("PREDICTION_BOUNDS with its clauses", "11.1", "\"PREDICTION_BOUNDS\", 5-179 of the SQL Language Reference 11.1"),
    oracle("XMLCAST with its clauses", "11.1", "\"XMLCAST\", 5-334 of the SQL Language Reference 11.1"),
    oracle("CLUSTER_DETAILS with its clauses", "12.1", "\"CLUSTER_DETAILS\", 7-44 of the SQL Language Reference 12.1"),
    oracle("CLUSTER_DISTANCE with its clauses", "12.1", "\"CLUSTER_DISTANCE\", 7-48 of the SQL Language Reference 12.1"),
    oracle("FEATURE_DETAILS with its clauses", "12.1", "\"FEATURE_DETAILS\", 7-111 of the SQL Language Reference 12.1"),
    oracle("APPROX_MEDIAN with its clauses", "12.2", "\"APPROX_MEDIAN\", 7-30 of the SQL Language Reference 12.2"),
    oracle("APPROX_PERCENTILE with its clauses", "12.2", "\"APPROX_PERCENTILE\", 7-33 of the SQL Language Reference 12.2"),
    oracle("FEATURE_COMPARE with its clauses", "12.2", "\"FEATURE_COMPARE\", 7-119 of the SQL Language Reference 12.2"),
    oracle("VALIDATE_CONVERSION with its clauses", "12.2", "\"VALIDATE_CONVERSION\", 7-395 of the SQL Language Reference 12.2"),
    oracle("APPROX_RANK with its clauses", "18", "\"APPROX_RANK\", 7-40 of the SQL Language Reference 18"),
    oracle("FROM_VECTOR with its clauses", "23", "\"FROM_VECTOR\", page 168 of chapter 7 of the SQL Language Reference 23ai"),
    oracle("TIME_BUCKET with its clauses", "23", "\"TIME_BUCKET (datetime)\", page 412 of chapter 7 of the SQL Language Reference 23ai"),
    oracle("VECTOR_CHUNKS with its clauses", "23", "\"VECTOR_CHUNKS\", page 477 of chapter 7 of the SQL Language Reference 23ai"),
    oracle("VECTOR_SERIALIZE with its clauses", "23", "\"VECTOR_SERIALIZE\", page 493 of chapter 7 of the SQL Language Reference 23ai"),
    oracle("GRAPHQL with its clauses", "26", "\"GRAPHQL Table Function\", page 194 of chapter 7 of the SQL Language Reference 26ai"),
];

/// The name of a form of [`CONDITIONS`] or [`KEYWORDED`]: its first word.
fn name_of(form: &Form) -> &'static str {
    form.what.split(' ').next().unwrap_or("")
}

/// Whether a lexeme is a name, qualified or not, or a host variable.
fn is_name(w: &str) -> bool {
    let w = w.strip_prefix(':').unwrap_or(w);
    w.split('.').all(|p| {
        let mut c = p.chars();
        c.next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_') && c.all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '$' | '#'))
    })
}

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

/// The form of 23ai which a node of an INSERT is.
pub(super) fn of_insert(node: &Rc<Tree>) -> Option<&'static Form> {
    match node.name()? {
        "insertSet" => Some(&INSERT_SET),
        "insertOrder" => Some(&INSERT_BY_NAME),
        "insertMoreRows" => Some(&INSERT_ROWS),
        _ => None,
    }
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
    // Whether the name at i is a table of FROM: after FROM or JOIN, or after a comma of the list of FROM.
    let in_from = |i: usize| {
        if i == 0 || !matches!(word(i - 1), "FROM" | "JOIN" | ",") {
            return false;
        }
        let mut depth = 0;
        for j in (0..i).rev() {
            match word(j) {
                ")" => depth += 1,
                "(" if depth == 0 => return false,
                "(" => depth -= 1,
                "FROM" | "JOIN" if depth == 0 => return true,
                "SELECT" | "WHERE" | "SET" | "VALUES" | "ON" | "GROUP" | "ORDER" | "HAVING" | "INTO" if depth == 0 => return false,
                _ => {}
            }
        }
        false
    };
    // Whether the parentheses at i, of a call, hold more than a list of expressions: a word right after
    // a value, or a word right before a string, out of deeper parentheses and of CASE ... END. A name in
    // double quotes is a word too, as that after NAME of XMLELEMENT and XMLPI.
    let quoted = |w: &str| w.len() > 1 && w.starts_with('"') && w.ends_with('"');
    let keyworded = |i: usize| {
        let mut depth = 0;
        let mut cases = 0;
        let r = inside(i);
        let start = r.start;
        r.into_iter().any(|j| {
            let w = word(j);
            match w {
                "(" => depth += 1,
                ")" => depth -= 1,
                "CASE" => cases += 1,
                "END" if cases > 0 => cases -= 1,
                _ if depth > 0 || cases > 0 || !(is_name(w) || quoted(w)) || w.starts_with(':') => {}
                _ => {
                    let before = if j > start { word(j - 1) } else { "(" };
                    let value = before == ")"
                        || before.starts_with('\'')
                        || quoted(before)
                        || before.starts_with(|c: char| c.is_ascii_digit())
                        || (is_name(before) && !matches!(before, "DISTINCT" | "ALL" | "UNIQUE" | "NOT" | "PRIOR" | "DATE" | "TIMESTAMP" | "INTERVAL"));
                    let interval = j >= start + 2 && word(j - 2) == "INTERVAL";
                    let string = word(j + 1).starts_with('\'') && !matches!(w, "DATE" | "TIMESTAMP" | "INTERVAL");
                    return (value && !interval) || string;
                }
            }
            false
        })
    };
    // The opening parenthesis of the one which closes at j.
    let opening = |j: usize| {
        let mut depth = 0;
        for k in (0..=j).rev() {
            match word(k) {
                ")" => depth += 1,
                "(" if depth == 1 => return Some(k),
                "(" => depth -= 1,
                _ => {}
            }
        }
        None
    };
    // The name of the call whose parentheses are around i, out of deeper ones.
    let call_around = |i: usize| {
        let mut depth = 0;
        for k in (0..i).rev() {
            match word(k) {
                ")" => depth += 1,
                "(" if depth == 0 => return if k > 0 { word(k - 1) } else { "" },
                "(" => depth -= 1,
                _ => {}
            }
        }
        ""
    };
    // The name of the call which ends with the parenthesis at j.
    let call_ending = |j: usize| opening(j).filter(|&k| k > 0).map_or("", |k| word(k - 1));
    // Whether the FROM at i is that of IS [NOT] DISTINCT FROM, not of a clause.
    let of_distinct = |i: usize| {
        i >= 2 && word(i) == "FROM" && word(i - 1) == "DISTINCT" && (word(i - 2) == "IS" || (i >= 3 && word(i - 2) == "NOT" && word(i - 3) == "IS"))
    };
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
                    x if depth == 0 && x == w && !of_distinct(j) => return true,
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
            // FROM FIRST or LAST of NTH_VALUE, not the FROM of the query.
            "FROM" if i > 0 && word(i - 1) == ")" && matches!(word(i + 1), "FIRST" | "LAST") && call_ending(i - 1) == "NTH_VALUE" => {
                out.push(here(&RESPECT_NULLS))
            }
            "FROM" | "INTO" if place == Place::SelectList && !of_distinct(i) => *places.last_mut().unwrap() = Place::Other,
            "(" => {
                // JSON_ARRAY ( SELECT ... ) is the query of JSON_ARRAY (23), whose own rule reports it,
                // not a scalar subquery.
                let of_json_array = i > 0 && word(i - 1) == "JSON_ARRAY";
                let subquery = matches!(word(i + 1), "SELECT" | "WITH") && !of_json_array;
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
                let to_built_in = r.clone().any(|j| {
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
                // A format after the type (12.2): a comma out of deeper parentheses after AS.
                let mut depth = 0;
                let mut after_as = false;
                let formatted = r.into_iter().any(|j| {
                    match word(j) {
                        "(" => depth += 1,
                        ")" => depth -= 1,
                        "AS" if depth == 0 => after_as = true,
                        "," if depth == 0 && after_as => return true,
                        _ => {}
                    }
                    false
                });
                if formatted {
                    out.push(here(&CONVERSION));
                }
            }
            "ON" if word(i + 1) == "CONVERSION" && word(i + 2) == "ERROR" => out.push(here(&CONVERSION)),
            "KEEP" if word(i + 1) == "(" && word(i + 2) == "DENSE_RANK" => out.push(here(&KEEP)),
            "IGNORE" if word(i + 1) == "NULLS" && matches!(call_around(i), "FIRST_VALUE" | "LAST_VALUE") => out.push(here(&IGNORE_NULLS)),
            "IGNORE" | "RESPECT" if word(i + 1) == "NULLS" => out.push(here(&RESPECT_NULLS)),
            "NULLS" if matches!(word(i + 1), "FIRST" | "LAST") && !matches!(word(i - 1), "IGNORE" | "RESPECT") => out.push(here(&NULLS_ORDER)),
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
            "IS" if of_distinct(i + 2) || of_distinct(i + 3) => out.push(here(&IS_DISTINCT_FROM)),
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
            "PERIOD" if word(i + 1) == "FOR" && i > 0 && matches!(word(i - 1), "OF" | "VERSIONS") => out.push(here(&VALID_TIME)),
            "PARTITION" | "SUBPARTITION" if word(i + 1) == "FOR" && word(i + 2) == "(" => out.push(here(&PARTITION_FOR)),
            "VALUES" if i > 1 && word(i - 1) == "(" && matches!(word(i - 2), "FROM" | "JOIN" | "APPLY" | "AS" | ",") => out.push(here(&TABLE_VALUES)),
            "MODEL" if (i + 1..l.len()).any(|j| word(j) == "DIMENSION" && word(j + 1) == "BY") => out.push(here(&MODEL)),
            "CONNECT" if word(i + 1) == "BY" && word(i + 2) == "NOCYCLE" => out.push(here(&NOCYCLE)),
            "CONNECT_BY_ROOT" => out.push(here(&CONNECT_BY_ROOT)),
            "LOG" if word(i + 1) == "ERRORS" => out.push(here(&LOG_ERRORS)),
            "PIVOT" if matches!(word(i + 1), "(" | "XML") => out.push(here(&PIVOT)),
            "UNPIVOT" if matches!(word(i + 1), "(" | "INCLUDE" | "EXCLUDE") => out.push(here(&PIVOT)),
            "SKIP" if word(i + 1) == "LOCKED" => out.push(here(&SKIP_LOCKED)),
            "JOIN" if word(i + 1) == "TO" && word(i + 2) == "ONE" && word(i + 3) == "(" => out.push(here(&JOIN_TO_ONE)),
            "LATERAL" if word(i + 1) == "(" => out.push(here(&LATERAL)),
            "CROSS" | "OUTER" if word(i + 1) == "APPLY" => out.push(here(&APPLY)),
            // Not the FETCH statement of the precompiler (FETCH NEXT C, FETCH NEXT ROWSET FROM C FOR n
            // ROWS): FETCH FIRST or NEXT [n [PERCENT]] ROW or ROWS.
            "FETCH" if i > start && matches!(word(i + 1), "FIRST" | "NEXT") && (i + 2..i + 5).any(|j| matches!(word(j), "ROW" | "ROWS")) => {
                out.push(here(&ROW_LIMITING))
            }
            "OFFSET" if matches!(word(i + 2), "ROW" | "ROWS") => out.push(here(&ROW_LIMITING)),
            "MATCH_RECOGNIZE" if word(i + 1) == "(" => out.push(here(&MATCH_RECOGNIZE)),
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
            "OVER" if word(i + 1) == "(" && word(i + 2) == "HIERARCHY" => {
                out.push(here(&OVER));
                out.push(here(&OVER_HIERARCHY));
            }
            "OVER" if word(i + 1) == "(" => {
                out.push(here(&OVER));
                if i > 0 && word(i - 1) == ")" && MINING.contains(&call_ending(i - 1)) {
                    out.push(here(&MINING_OVER));
                }
            }
            "WITHIN" if word(i + 1) == "GROUP" => out.push(here(&WITHIN_GROUP)),
            "WIDTH_BUCKET" if word(i + 1) == "(" => out.push(here(&WIDTH_BUCKET)),
            w if w.starts_with("N'") => out.push(here(&NATIONAL)),
            "CONTAINERS" if word(i + 1) == "(" && in_from(i) => out.push(here(&CONTAINERS)),
            "SHARDS" if word(i + 1) == "(" && in_from(i) => out.push(here(&SHARDS)),
            "HIERARCHIES" if word(i + 1) == "(" => out.push(here(&HIERARCHIES)),
            "ANALYTIC" if word(i + 1) == "VIEW" && word(i + 2) == "(" => out.push(here(&ANALYTIC_VIEW)),
            "LISTAGG" if word(i + 1) == "(" && after(i + 1) == "WITHIN" => out.push(here(&LISTAGG)),
            "ON" if word(i + 1) == "OVERFLOW" => out.push(here(&ON_OVERFLOW)),
            "<->" | "<=>" | "<#>" => out.push(here(&DISTANCE)),
            w if word(i + 1) == "(" && KEYWORDED.iter().any(|f| name_of(f) == w) && keyworded(i + 1) => {
                out.push(here(KEYWORDED.iter().find(|f| name_of(f) == w).expect("is one")))
            }
            _ => {}
        }
    }
    out.extend(conditions(&l));
    out
}

/// The calls of [`CONDITIONS`], and the names, `TRUE`, `FALSE` and host variables, which are a
/// condition by themselves: after WHERE, HAVING, AND, OR, NOT, WHEN, START WITH, CONNECT BY, the ON of
/// a join or an opening parenthesis of a condition, and before the end of the condition.
fn conditions(l: &[Lexeme]) -> Vec<(TokenRef, &'static Form)> {
    let word = |i: usize| l.get(i).map(|x| x.text.as_str()).unwrap_or("");
    let joins = (0..l.len()).any(|i| word(i) == "JOIN");
    // The end of the parentheses at i.
    let close = |i: usize| {
        let mut depth = 0;
        for j in i..l.len() {
            match word(j) {
                "(" => depth += 1,
                ")" if depth == 1 => return j,
                ")" => depth -= 1,
                _ => {}
            }
        }
        l.len()
    };
    // Whether the AND at i is that of BETWEEN.
    let of_between = |i: usize| {
        let mut depth = 0;
        for j in (0..i).rev() {
            match word(j) {
                ")" => depth += 1,
                "(" if depth == 0 => return false,
                "(" => depth -= 1,
                "BETWEEN" if depth == 0 => return true,
                "AND" | "OR" | "WHERE" | "HAVING" | "WHEN" | "ON" | "THEN" if depth == 0 => return false,
                _ => {}
            }
        }
        false
    };
    fn starts<'a>(word: &dyn Fn(usize) -> &'a str, i: usize, joins: bool, of_between: &dyn Fn(usize) -> bool) -> bool {
        match word(i) {
            "WHERE" | "HAVING" | "OR" | "NOT" => true,
            "AND" => !of_between(i),
            "WHEN" => !matches!(word(i + 1), "MATCHED" | "NOT"),
            "WITH" => i > 0 && word(i - 1) == "START",
            "BY" => i > 0 && word(i - 1) == "CONNECT",
            "NOCYCLE" => i > 1 && word(i - 1) == "BY" && word(i - 2) == "CONNECT",
            "ON" => joins && !matches!(word(i + 1), "ERROR" | "EMPTY" | "OVERFLOW" | "NULL" | "MISMATCH" | "CONVERSION"),
            "(" => i > 0 && starts(word, i - 1, joins, of_between),
            _ => false,
        }
    }
    let ends = |i: usize| {
        matches!(
            word(i),
            "" | ")" | ";" | "AND" | "OR" | "THEN" | "ORDER" | "GROUP" | "HAVING" | "CONNECT" | "START" | "UNION" | "INTERSECT" | "MINUS"
                | "EXCEPT" | "FOR" | "RETURNING" | "RETURN" | "LOG" | "WINDOW" | "QUALIFY" | "FETCH" | "OFFSET" | "MODEL" | "DELETE" | "WHEN"
        )
    };
    let mut out = Vec::new();
    for i in 1..l.len() {
        if !starts(&word, i - 1, joins, &of_between) {
            continue;
        }
        let w = word(i);
        // The word of a condition on what is before IS: IS NOT NAN, IS NOT INFINITE, IS NOT JSON.
        if i > 1 && word(i - 1) == "NOT" && word(i - 2) == "IS" && !matches!(w, "TRUE" | "FALSE") {
            continue;
        }
        if word(i + 1) == "(" {
            if let Some(form) = CONDITIONS.iter().find(|f| name_of(f) == w) {
                if ends(close(i + 1) + 1) {
                    out.push((l[i].token.clone(), form));
                }
            }
        } else if is_name(w) && !matches!(w, "NOT" | "EXISTS" | "PRIOR" | "CURRENT" | "NULL" | "MATCHED" | "NOCYCLE") && ends(i + 1) {
            out.push((l[i].token.clone(), &BOOLEAN));
        }
    }
    out
}

/// The words of an SQL statement which the grammar may take as names but are not: DATE, TIMESTAMP
/// and INTERVAL which begin a literal, DEFAULT as a value of INSERT and UPDATE, and AT TIME ZONE and
/// AT LOCAL; PRIOR of CONNECT BY, ALL of INSERT ALL and GROUP BY ALL, and FROM and USING of
/// UPDATE and DELETE which join (23ai), and VIEW of ANALYTIC VIEW (18); the field of EXTRACT (9.0),
/// ASC and DESC after ORDER BY in the parentheses of a call, and INTO of the data mining functions (12.1).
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
    // The field of EXTRACT (datetime) before FROM (6-57 of the SQL Reference 9.0.1).
    let field = |i: usize| {
        i >= 2
            && word(i - 2) == "EXTRACT"
            && word(i - 1) == "("
            && word(i + 1) == "FROM"
            && matches!(
                word(i),
                "YEAR" | "MONTH" | "DAY" | "HOUR" | "MINUTE" | "SECOND" | "TIMEZONE_HOUR" | "TIMEZONE_MINUTE" | "TIMEZONE_REGION" | "TIMEZONE_ABBR"
            )
    };
    // ASC and DESC after ORDER BY in the parentheses of a call, as of APPROX_RANK (18), not of a subquery.
    let order = |i: usize| {
        matches!(word(i), "ASC" | "DESC") && {
            let mut depth = 0;
            let mut ordered = false;
            for k in (0..i).rev() {
                match word(k) {
                    ")" => depth += 1,
                    "(" if depth == 0 => return ordered && k > 0 && is_name(word(k - 1)) && !matches!(word(k + 1), "SELECT" | "WITH"),
                    "(" => depth -= 1,
                    "ORDER" if depth == 0 => ordered = true,
                    _ => {}
                }
            }
            false
        }
    };
    // INTO n of the analytic syntax of the data mining functions (12.1).
    let mining_into = |i: usize| word(i) == "INTO" && i >= 2 && word(i - 1) == "(" && MINING.contains(&word(i - 2));
    let words = (0..l.len()).flat_map(|i| match () {
        _ if literal(i) => i..i + 1,
        _ if field(i) || order(i) || mining_into(i) => i..i + 1,
        _ if time_zone(i) && word(i + 1) == "LOCAL" => i..i + 2,
        _ if time_zone(i) => i..(i + 3).min(l.len()),
        _ if hierarchical && word(i) == "PRIOR" => i..i + 1,
        // VIEW of an inline analytic view (18).
        _ if word(i) == "VIEW" && i > 0 && word(i - 1) == "ANALYTIC" && word(i + 1) == "(" => i..i + 1,
        _ if all(i) || joining(i) => i..i + 1,
        _ => i..i,
    });
    let defaults = forms(statement).into_iter().filter(|(_, f)| f.id == DEFAULT.id).map(|(t, _)| t);
    words.map(|i| l[i].token.clone()).chain(defaults).collect()
}

/// The form of a condition or operator which a node of the grammar is, whose words are names elsewhere (LIKEC, MEMBER, SET,
/// EMPTY, NAN, COLLATE), and where it is.
pub(super) fn of_condition(node: &Rc<Tree>) -> Option<(TokenRef, &'static Form)> {
    // The words of the node itself, not those of its operands.
    let words = || -> String { node.child_tokens().iter().filter(|t| t.has_tag(Tag::PROGRAM_TEXT_AREA)).map(|t| t.text().trim().to_uppercase()).collect() };
    let form = match node.name()? {
        "collation" => &COLLATE,
        "multisetCondition" => &MULTISET,
        "collectionCondition" => &COLLECTION,
        "floatingPointCondition" => &FLOATING_POINT,
        "inPredicate" if node.has_child("valuesTable") => &IN_VALUES,
        "likePredicate" | "likeTail" if ["LIKEC", "LIKE2", "LIKE4"].iter().any(|w| words().ends_with(w)) => &LIKEC,
        _ => return None,
    };
    Some((node.start_token()?, form))
}

/// Whether a node is the alias of a table after AS: in FROM, and after the table of UPDATE, DELETE
/// and MERGE.
pub(super) fn is_table_as(node: &Rc<Tree>) -> bool {
    let named = ["tableReference", "updateStatement", "deleteStatement", "mergeTargetCorr"].iter().any(|n| node.is_node_named(n));
    named && node.child_tokens().iter().any(|t| t.text().eq_ignore_ascii_case("AS"))
}
