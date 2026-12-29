//! What Pro*COBOL checks with SQLCHECK=SEMANTICS (or FULL) of the names of a data manipulation
//! statement: "Pro*COBOL gets the information for a semantic check from embedded DECLARE TABLE
//! statements or, if you specify the option USERID, by connecting to Oracle and accessing the data
//! dictionary"; "every table referenced in a data manipulation statement or PL/SQL block must be
//! defined in a DECLARE TABLE statement" where it does not connect, and "a DECLARE TABLE definition
//! overrides a data dictionary definition if they conflict" (Programmer's Guide 19c, 14.7.54,
//! GUID-314BF652; D.3, GUID-A93A8256; D.3.1.2, GUID-5667B44F; the same in 8.0.5, 7-35, 10.2, 14-28,
//! and 26, 14.8). Strict mode does not read the data dictionary, so it reports:
//!
//! - a table of SELECT, INSERT, UPDATE, DELETE or the query of DECLARE CURSOR (those which 14.7.54
//!   names) which no DECLARE TABLE declares, where USERID is not given;
//! - a column which is not one of the DECLARE TABLE of its table: qualified by the table or its alias,
//!   or unqualified where every table of the statement is declared with its columns. A name before a
//!   column is that of the nearest query around it which has it in its FROM: a subquery can use an
//!   alias again ("looking in the tables named in the subquery and then in the tables named in the
//!   parent statement", "Using Subqueries" of the SQL Language Reference 19, page 16 of chapter 9). A name of
//!   three parts is schema.table.column, or alias.column.attribute of an object type ("Simple Expressions" and
//!   "Object Access Expressions", chapter 5 of it): which one, the tables tell.
//!
//! Not checked: the statements with AT (of which "Pro*COBOL checks only the syntax"), tables of a
//! database link (`@`, remote too), blocks of PL/SQL (whose names may be of the block itself), MERGE
//! and the other statements; unqualified columns where the statement has a table which no DECLARE
//! TABLE lists with its columns, a common table expression, a derived table or JSON_TABLE; columns, also
//! qualified ones, of a table with PIVOT, UNPIVOT, MATCH_RECOGNIZE, HIERARCHIES or a list of names
//! for its columns, whose alias is that of the result ("PIVOT", "MATCH_RECOGNIZE" and "HIERARCHIES" in
//! table_reference::= and query_table_expression::= of SELECT, SQL Language Reference 26); the
//! pseudocolumns and functions without arguments of the SQL Language Reference 19 (chapter 3
//! "Pseudocolumns", and CURRENT_DATE, SYSTIMESTAMP and the others), and NULL, which are no columns.

use std::collections::HashMap;
use std::rc::Rc;

use cobaltite_core::data::TokenRef;
use cobaltite_core::trees::Tree;

/// The statements whose names are checked (14.7.54 of the Programmer's Guide 19c: "SELECT", "INSERT",
/// "DELETE", "UPDATE", "Body of the cursor in a DECLARE CURSOR statement").
const CHECKED: &[&str] = &["selectStatement", "withSelectStatement", "intoStatement", "insertStatement", "updateStatement", "deleteStatement", "declareCursorStatement"];

/// What gives a query columns which are not those of the tables that DECLARE TABLE declares.
const OTHER_SOURCES: &[&str] = &[
    "dataChangeTable", "derivedTable", "lateralTable", "valuesTable", "jsonTable", "xmlTable", "tableCollection", "containersTable", "graphTable", "tableFunction",
    "hierarchiesClause", "pivotOrUnpivot", "rowPatternClause", "correlationColumns",
];

/// Those of them which stand after the table in its `tableReference`: what its alias names has other columns than the table.
const OWN_COLUMNS: &[&str] = &["hierarchiesClause", "pivotOrUnpivot", "rowPatternClause", "correlationColumns"];

/// What has tables of its own: a name before a column is looked for in these, from the column outwards.
const SCOPES: &[&str] = &["selectStatement", "insertStatement", "updateStatement", "deleteStatement"];

/// Where `tableName` names a table of the statement, as its parent.
const TABLE_PLACES: &[&str] = &["tableReference", "targetTable", "insertStatement", "multiTableInsert", "multiInsertInto"];

/// The pseudocolumns ("Pseudocolumns", chapter 3 of the SQL Language Reference 19) and the functions
/// without arguments (CURRENT_DATE, CURRENT_TIMESTAMP, DBTIMEZONE, LOCALTIMESTAMP, SESSIONTIMEZONE,
/// SYSDATE, SYSTIMESTAMP, UID, USER, ORA_INVOKING_USER and ORA_INVOKING_USERID in chapter 7 of it),
/// which the grammar may take as columns; NULL ("Nulls", chapter 2 of it); TRUE and FALSE are the literals of 23.
const NOT_COLUMNS: &[&str] = &[
    "CONNECT_BY_ISCYCLE", "CONNECT_BY_ISLEAF", "LEVEL", "CURRVAL", "NEXTVAL", "VERSIONS_STARTSCN", "VERSIONS_STARTTIME",
    "VERSIONS_ENDSCN", "VERSIONS_ENDTIME", "VERSIONS_XID", "VERSIONS_OPERATION", "COLUMN_VALUE", "OBJECT_ID", "OBJECT_VALUE",
    "ORA_ROWSCN", "ROWID", "ROWNUM", "XMLDATA", "CURRENT_DATE", "CURRENT_TIMESTAMP", "DBTIMEZONE", "LOCALTIMESTAMP",
    "SESSIONTIMEZONE", "SYSDATE", "SYSTIMESTAMP", "UID", "USER", "ORA_INVOKING_USER", "ORA_INVOKING_USERID", "NULL", "TRUE", "FALSE",
];

/// The pages, as the messages give them.
const PAGES: &str = "Programmer's Guide 19c, 14.7.54, GUID-314BF652; D.3, GUID-A93A8256; D.3.1.2, GUID-5667B44F";

/// The tables of DECLARE TABLE, by name: their columns, `None` where the list of columns is not read.
pub(super) type Declared = HashMap<String, Option<Vec<String>>>;

/// A name as Pro*COBOL compares it: in upper case unless it is in double quotes.
fn key(identifier: &Rc<Tree>) -> String {
    let delimited = identifier.children().iter().any(|c| c.is_node_named("delimitedIdentifier"));
    let text = super::name_text(identifier);
    if delimited { text } else { text.to_uppercase() }
}

/// The name of the table of `tableName`, without its schema; `None` for one of a database link.
fn table_key(table: &Rc<Tree>) -> Option<String> {
    if table.program_text().contains('@') {
        return None;
    }
    table.child_named("identifier").map(|i| key(&i))
}

/// The name before the `@` of a table of a database link, without its schema: it names the table before a column where the
/// table has no alias. The grammar has the `@` in the word, and the domains of the link as more parts of the name.
fn remote_key(table: &Rc<Tree>) -> Option<String> {
    let text = table.program_text();
    let name = text.split_once('@')?.0.rsplit('.').next()?.trim();
    Some(match name.strip_prefix('"').and_then(|n| n.strip_suffix('"')) {
        Some(delimited) => delimited.to_string(),
        None => name.to_uppercase(),
    })
}

fn all_named(node: &Rc<Tree>, names: &[&str], out: &mut Vec<Rc<Tree>>) {
    for c in node.children().into_iter().filter(|c| c.is_node()) {
        if names.iter().any(|n| c.is_node_named(n)) {
            out.push(c.clone());
        }
        all_named(&c, names, out);
    }
}

fn below(node: &Rc<Tree>, name: &str) -> Vec<Rc<Tree>> {
    let mut out = Vec::new();
    all_named(node, &[name], &mut out);
    out
}

/// The DECLARE TABLE statements of the program, wherever they are.
pub(super) fn declared(tree: &Rc<Tree>) -> Declared {
    let mut out = Declared::new();
    for statement in below(tree, "declareTableStatement") {
        let Some(table) = statement.child_named("tableName").and_then(|t| table_key(&t)) else { continue };
        let columns = statement.child_named("columnDefinitions").map(|list| {
            below(&list, "columnDefinition").iter().filter_map(|d| d.child_named("columnName")?.child_named("identifier")).map(|i| key(&i)).collect()
        });
        out.insert(table, columns);
    }
    out
}

/// A table of the statement: its schema, if it has one, its name, its alias, its columns if DECLARE TABLE lists them, and the query it is in.
struct Source {
    schema: Option<String>,
    table: String,
    alias: Option<String>,
    columns: Option<Vec<String>>,
    scope: Option<Rc<Tree>>,
}

impl Source {
    /// Whether `qualifier` before a column names it: by its alias, or by its name if it has none, which only can have a schema.
    fn is_named(&self, schema: Option<&str>, qualifier: &str) -> bool {
        match schema {
            None => self.alias.as_deref().unwrap_or(&self.table) == qualifier,
            Some(schema) => self.alias.is_none() && self.table == qualifier && self.schema.as_deref().is_none_or(|own| own == schema),
        }
    }
}

/// The next query or statement outwards from the query or statement `scope` whose tables a column in `scope` can name. The
/// table which an INSERT changes is not one for its query: a subquery sees the tables of its parent statement ("Using
/// Subqueries"), and the query of INSERT is its source of rows, not a condition on the table.
fn scope_around(scope: &Rc<Tree>) -> Option<Rc<Tree>> {
    scope_of(scope).filter(|s| !(scope.is_node_named("selectStatement") && s.is_node_named("insertStatement")))
}

/// The nearest query or statement around `node` which has tables of its own.
fn scope_of(node: &Rc<Tree>) -> Option<Rc<Tree>> {
    let mut up = node.parent();
    while let Some(t) = up {
        if SCOPES.iter().any(|n| t.is_node_named(n)) {
            return Some(t);
        }
        up = t.parent();
    }
    None
}

fn same_scope(a: &Option<Rc<Tree>>, b: &Rc<Tree>) -> bool {
    a.as_ref().is_some_and(|a| Rc::ptr_eq(a, b))
}

/// What strict mode reports of the names of `statement` (an `sqlStatement`), see the module.
pub(super) fn objections(statement: &Rc<Tree>, declared: &Declared, userid: bool) -> Vec<(TokenRef, String)> {
    let mut out = Vec::new();
    if statement.has_child("atDatabase") {
        return out;
    }
    let Some(kind) = statement.children().into_iter().find(|c| c.is_node()) else { return out };
    if !CHECKED.iter().any(|n| kind.is_node_named(n)) {
        return out;
    }
    let ctes: Vec<String> = below(statement, "cteName").iter().filter_map(|n| n.child_named("identifier")).map(|i| key(&i)).collect();
    // Unqualified columns only where every table is known by its columns.
    let mut all_known = ctes.is_empty() && OTHER_SOURCES.iter().all(|n| below(statement, n).is_empty());
    let mut sources: Vec<Source> = Vec::new();
    // The names of what has columns which are not known here: queries, those of WITH, remote tables.
    let mut others: Vec<(String, Option<Rc<Tree>>)> = Vec::new();
    for alias in below(statement, "correlationName") {
        let of_table = alias.parent().is_some_and(|p| p.has_child("tableName") || p.child_named("targetTable").is_some_and(|t| t.has_child("tableName")));
        if !of_table {
            others.extend(alias.child_named("identifier").map(|i| (key(&i), scope_of(&alias))));
        }
    }
    for table in below(statement, "tableName") {
        if !table.parent().is_some_and(|p| TABLE_PLACES.iter().any(|n| p.is_node_named(n))) {
            continue;
        }
        let alias = table.parent().and_then(|p| match p.name() {
            Some("tableReference" | "insertStatement") => p.child_named("correlationName"),
            Some("targetTable") => p.parent().and_then(|s| s.child_named("correlationName")),
            _ => None,
        });
        let alias = alias.and_then(|a| a.child_named("identifier")).map(|i| key(&i));
        let scope = scope_of(&table);
        let Some(name) = table_key(&table) else {
            all_known = false;
            others.extend(alias.or_else(|| remote_key(&table)).map(|a| (a, scope)));
            continue;
        };
        if ctes.contains(&name) {
            others.push((alias.unwrap_or(name), scope));
            continue;
        }
        let columns = match declared.get(&name) {
            Some(columns) => columns.clone(),
            None if userid => None,
            None => {
                if let Some(token) = table.start_token() {
                    out.push((token, format!("{name}: no DECLARE TABLE declares it, and with SQLCHECK=SEMANTICS and without USERID Pro*COBOL takes the tables of a data manipulation statement from DECLARE TABLE only ({PAGES}).")));
                }
                None
            }
        };
        let columns = columns.filter(|_| !table.parent().is_some_and(|p| OWN_COLUMNS.iter().any(|n| p.has_child(n))));
        all_known &= columns.is_some();
        let schema = table.child_named("schemaName").and_then(|s| s.child_named("identifier")).map(|i| key(&i));
        sources.push(Source { schema, table: name, alias, columns, scope });
    }
    let aliases: Vec<String> = below(statement, "columnAlias").iter().filter_map(|a| a.child_named("identifier")).map(|i| key(&i)).collect();
    for column in below(statement, "columnReference") {
        // The columns of a common table expression are its own.
        if column.ancestor("commonTableExpression").is_some() {
            continue;
        }
        let Some(identifier) = column.child_named("identifier") else { continue };
        let before: Vec<Rc<Tree>> = ["catalogQualifier", "schemaQualifier", "tableQualifier"]
            .iter()
            .filter_map(|n| column.child_named(n)?.child_named("identifier"))
            .collect();
        // What the parts can be, as (schema, table, column).
        let mut readings: Vec<(Option<String>, String, Rc<Tree>)> = match before.as_slice() {
            [] => Vec::new(),
            [table] => vec![(None, key(table), identifier.clone())],
            [schema, table] => vec![(Some(key(schema)), key(table), identifier.clone()), (None, key(schema), table.clone())],
            [table, of_table, ..] => vec![(None, key(table), of_table.clone())],
        };
        if let [schema, table] = before.as_slice() {
            // A name of a query around the column before two others is alias.column.attribute, unless it is also the schema of the table:
            // then nothing is reported.
            let (schema, table) = (key(schema), key(table));
            let mut around = scope_of(&column);
            let mut is_name = false;
            while let Some(s) = around {
                is_name |= others.iter().any(|(name, of)| *name == schema && same_scope(of, &s))
                    || sources.iter().any(|t| t.is_named(None, &schema) && same_scope(&t.scope, &s));
                around = scope_around(&s);
            }
            if is_name && sources.iter().any(|t| t.table == table && t.schema.as_ref() == Some(&schema)) {
                continue;
            }
            if is_name {
                readings.remove(0);
            }
        }
        if !before.is_empty() {
            // The nearest query which has the name, if it is that of one table only.
            let mut found: Option<(&Source, &(Option<String>, String, Rc<Tree>))> = None;
            let mut scope = scope_of(&column);
            'scopes: while let Some(s) = scope {
                for reading in &readings {
                    let (schema, qualifier, _) = reading;
                    if others.iter().any(|(name, of)| name == qualifier && same_scope(of, &s)) {
                        break 'scopes;
                    }
                    let named: Vec<&Source> = sources.iter().filter(|t| t.is_named(schema.as_deref(), qualifier) && same_scope(&t.scope, &s)).collect();
                    if !named.is_empty() {
                        found = if let [one] = named.as_slice() { Some((*one, reading)) } else { None };
                        break 'scopes;
                    }
                }
                scope = scope_around(&s);
            }
            if let Some((source, (schema, table, part))) = found {
                let name = key(part);
                let Some(token) = part.start_token() else { continue };
                let qualifier = schema.as_ref().map_or_else(|| table.clone(), |s| format!("{s}.{table}"));
                let missing = source.columns.as_ref().is_some_and(|c| !c.contains(&name));
                if missing && !NOT_COLUMNS.contains(&name.as_str()) {
                    out.push((token, format!("{qualifier}.{name}: {name} is no column of the DECLARE TABLE of {}, which Pro*COBOL takes with SQLCHECK=SEMANTICS over the data dictionary ({PAGES}).", source.table)));
                }
            }
        } else if all_known && !sources.is_empty() {
            let name = key(&identifier);
            let Some(token) = identifier.start_token() else { continue };
            let known = sources.iter().any(|s| s.columns.as_ref().is_some_and(|c| c.contains(&name)));
            if !known && !aliases.contains(&name) && !NOT_COLUMNS.contains(&name.as_str()) {
                let tables: Vec<&str> = sources.iter().map(|s| s.table.as_str()).collect();
                out.push((token, format!("{name}: no column of the DECLARE TABLE of {}, which Pro*COBOL takes with SQLCHECK=SEMANTICS over the data dictionary ({PAGES}).", tables.join(", "))));
            }
        }
    }
    out
}
