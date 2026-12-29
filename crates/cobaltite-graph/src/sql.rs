//! EXEC SQL: the tables and columns that an SQL statement reads and writes. The tables come from
//! `cobaltite_semantics::dataflow::sql_tables`; columns from the parsed SQL tree. Host variables
//! come from the uses of the statement.

use std::collections::HashMap;
use std::rc::Rc;

use cobaltite_core::data::{Tag, TokenRef};
use cobaltite_core::trees::Tree;
use cobaltite_semantics::dataflow::{changed_by, dynamic_literals, has_literal_text, is_applied, own_select, query_of_with, sql_tables, table_by_correlation_name, table_references};
use cobaltite_semantics::flow::StepKind;
use cobaltite_semantics::Program;

/// A table that an SQL statement uses: `verb` is `SELECT`, `INSERT`, `UPDATE`, `DELETE`, ...
#[derive(Clone, Debug)]
pub(crate) struct Table {
    pub name: String,
    pub verb: String,
    /// Columns named: (column, written). One which is both read and written is there twice.
    pub columns: Vec<(String, bool)>,
}

fn statements(exec: &Rc<Tree>) -> Vec<Rc<Tree>> {
    let Some(s) = exec.descendant(&["sqlStatement"]).and_then(|s| s.children().into_iter().find(|c| c.is_node() && !c.is_node_named("atDatabase"))) else {
        return Vec::new();
    };
    if s.is_node_named("plsqlBlockStatement") {
        fn collect(node: &Rc<Tree>, out: &mut Vec<Rc<Tree>>) {
            for c in node.children() {
                if c.is_node_named("plsqlSql") {
                    if let Some(st) = c.children().into_iter().find(|x| x.is_node()) {
                        out.push(st);
                    }
                } else {
                    collect(&c, out);
                }
            }
        }
        let mut out = Vec::new();
        collect(&s, &mut out);
        out
    } else {
        vec![s]
    }
}

fn all_text_upper(node: &Rc<Tree>) -> String {
    node.all_text().trim().to_uppercase()
}

/// The name of a table as `sql_tables` gives it, without white space: `S . T1` is `S.T1`.
fn table_text(name: &Rc<Tree>) -> String {
    name.all_text().split_whitespace().collect::<String>().to_uppercase()
}

/// The tables and columns of an EXEC SQL statement, and those of the literal SQL which its
/// PREPARE or EXECUTE IMMEDIATE names: that SQL is static for the tables and columns, although
/// it goes through dynamic SQL. A host variable or an expression there has no tables.
pub(crate) fn analyze(exec: &Rc<Tree>, parse_sql: &dyn Fn(&str) -> Option<Rc<Tree>>) -> Vec<Table> {
    let mut out = analyze_one(exec).0;
    for parsed in dynamic_literals(exec, parse_sql).into_iter().filter_map(|(_, parsed)| parsed) {
        for t in analyze_one(&parsed).0 {
            if let Some(e) = out.iter_mut().find(|x| x.name == t.name) {
                for (c, w) in t.columns {
                    if !e.columns.contains(&(c.clone(), w)) {
                        e.columns.push((c, w));
                    }
                }
            } else {
                out.push(t);
            }
        }
    }
    out
}

/// The functions of Oracle which are written without parentheses ("Functions", chapter 7 of the SQL Language
/// Reference 26: DBTIMEZONE, ITERATION_NUMBER, LOCALTIMESTAMP, ORA_INVOKING_USER, ORA_INVOKING_USERID,
/// SESSIONTIMEZONE, SYSTIMESTAMP). They are not reserved words, so the grammar takes them for names of columns;
/// CURRENT_DATE, CURRENT_TIMESTAMP, SYSDATE, UID and USER are nodes of their own.
const FUNCTIONS: &[&str] = &["DBTIMEZONE", "ITERATION_NUMBER", "LOCALTIMESTAMP", "ORA_INVOKING_USER", "ORA_INVOKING_USERID", "SESSIONTIMEZONE", "SYSTIMESTAMP"];

/// The pseudocolumns of Oracle which the grammar takes for names of columns ("Pseudocolumns", chapter 3 of the same).
/// Not COLUMN_VALUE, OBJECT_ID, OBJECT_VALUE and XMLDATA, which are plain names in other tables than those of objects.
const PSEUDOCOLUMNS: &[&str] = &[
    "CONNECT_BY_ISCYCLE", "CONNECT_BY_ISLEAF", "ORA_ROWSCN", "ORA_SHARDSPACE_NAME", "VERSIONS_ENDSCN", "VERSIONS_ENDTIME",
    "VERSIONS_OPERATION", "VERSIONS_STARTSCN", "VERSIONS_STARTTIME", "VERSIONS_XID",
];

/// Words which are reserved in SQL ("Oracle SQL Reserved Words", appendix E of the SQL Language Reference 26, and
/// "Reserved Keywords" of Transact-SQL), so never the name of a column without quotes. The grammar takes any word for
/// one: NULL and DEFAULT as values, DISTINCT in a function which it does not know.
const RESERVED: &[&str] = &[
    "ALL", "AND", "ANY", "AS", "BETWEEN", "BY", "CHECK", "COLUMN", "CREATE", "CURRENT", "DEFAULT", "DELETE", "DISTINCT", "DROP", "ELSE",
    "EXISTS", "FOR", "FROM", "GROUP", "HAVING", "IN", "INSERT", "INTERSECT", "INTO", "IS", "LIKE", "NOT", "NULL", "OF", "ON", "OR", "ORDER", "SELECT",
    "SET", "TABLE", "THEN", "TO", "UNION", "UNIQUE", "UPDATE", "VALUES", "WHERE", "WITH",
];

/// Reserved words of the databases of OpenESQL, among them functions without parentheses ("Reserved Keywords" of
/// Transact-SQL; "System Information Functions" and "Date/Time Functions" of PostgreSQL 17), but not of Oracle, where
/// a column can have the name: which it is the text does not tell. So for ASC and DESC, which are reserved in both of
/// these, but not in Db2 ("Reserved words" of the Db2 12 for z/OS SQL Reference, SC27-8859-02).
const RESERVED_ELSEWHERE: &[&str] = &[
    "ASC", "CASE", "CURRENT_CATALOG", "CURRENT_ROLE", "CURRENT_SCHEMA", "CURRENT_TIME", "CURRENT_USER", "DESC", "END", "ESCAPE", "LOCALTIME",
    "SESSION_USER", "SYSTEM_USER", "WHEN",
];

/// The functions of Transact-SQL whose first argument is a datepart, a word such as DAY ("Date and time data types and
/// functions" and "DATEADD" of Transact-SQL).
const WITH_DATEPART: &[&str] = &["DATEADD", "DATEDIFF", "DATEDIFF_BIG", "DATENAME", "DATEPART", "DATETRUNC", "DATE_BUCKET"];

/// The types without a length which CONVERT of Transact-SQL can have as its first argument ("CAST and CONVERT"). CONVERT
/// of Oracle has a value there, so that a column can have the name.
const TYPES: &[&str] = &[
    "BIGINT", "BINARY", "BIT", "CHAR", "DATE", "DATETIME", "DATETIME2", "DATETIMEOFFSET", "DECIMAL", "FLOAT", "IMAGE", "INT", "INTEGER", "MONEY", "NCHAR",
    "NTEXT", "NUMERIC", "NVARCHAR", "REAL", "SMALLDATETIME", "SMALLINT", "SMALLMONEY", "SQL_VARIANT", "TEXT", "TIME", "TINYINT", "UNIQUEIDENTIFIER",
    "VARBINARY", "VARCHAR", "XML",
];

/// What a name which the grammar takes for a column is.
#[derive(Clone, Debug, PartialEq)]
enum Owner {
    /// A column of this table.
    Table(String),
    /// Of no table: a function, a variable, or a column of a query, whose own columns are found in it.
    NoTable,
    /// The text does not tell.
    Unknown,
}

impl From<Option<String>> for Owner {
    fn from(table: Option<String>) -> Owner {
        table.map_or(Owner::Unknown, Owner::Table)
    }
}

/// The nearest node around a column with one of the names, inside the query or statement which the column is in.
fn within(column: &Rc<Tree>, names: &[&str]) -> Option<Rc<Tree>> {
    let mut around = column.parent();
    while let Some(node) = around.filter(|n| !n.is_node_named("selectStatement")) {
        if names.iter().any(|n| node.is_node_named(n)) {
            return Some(node);
        }
        around = node.parent();
    }
    None
}

/// The function whose whole first argument is the name of the column, as DATEADD of DAY in `DATEADD(DAY, 1, D)`.
fn function_of_first(column: &Rc<Tree>, name: &str) -> Option<String> {
    let argument = within(column, &["functionArgument"])?;
    let call = argument.parent().filter(|c| c.is_node_named("scalarFunctionCall"))?;
    let is_first = call.child_named("functionArgument").is_some_and(|first| Rc::ptr_eq(&first, &argument));
    (is_first && all_text_upper(&argument) == name).then(|| call.child_named("functionName").map(|f| table_text(&f)))?
}

/// Whether text which is not read goes on after a name with a word or a value, as in `TRIM(LEADING '0' FROM A)` or
/// `INTERVAL 1 DAY`: the name is then rather a word of that text. AT TIME ZONE follows a value. In a block of
/// PL/SQL, `%` makes the name that of a cursor.
fn is_word_of_unread(column: &Rc<Tree>) -> bool {
    let after = |node: &Rc<Tree>| {
        let parent = node.parent()?;
        parent.children().into_iter().skip_while(|c| !Rc::ptr_eq(c, node)).skip(1).find(|c| !c.all_text().trim().is_empty())
    };
    // The name can end an expression, after which the text goes on: `B + INTERVAL 1 DAY`.
    let expression = || column.parent().filter(|p| p.is_node_named("extendedValueExpression"));
    let Some(first) = after(column).or_else(|| after(&expression()?)).filter(is_unread).map(|unread| all_text_upper(&unread)) else {
        return false;
    };
    let word: String = first.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
    match word.as_str() {
        "AT" => false,
        "" => first.starts_with(['\'', '"', ':']) || first.starts_with('%') && column.ancestor("plsqlSql").is_some(),
        _ => true,
    }
}

/// The table which `node` (the table of INSERT, UPDATE or DELETE) names, or that of the subquery there. None for a
/// subquery which has several tables or gives its columns other names: whose they are is not known here.
fn base_table(node: &Rc<Tree>) -> Option<String> {
    if let Some(name) = node.child_named("tableName") {
        return Some(table_text(&name));
    }
    let subquery = node.child_named("subquery").filter(|q| below(q, "columnAlias").is_none())?;
    match table_references(&own_select(&subquery)?.child_named("from")?).as_slice() {
        [one] => one.child_named("tableName").filter(|t| query_of_with(t).is_none()).map(|t| table_text(&t)),
        _ => None,
    }
}

/// The table of an INSERT, with the name of its own which the statement gives it: the columns in its list
/// and in RETURNING are of this table, whatever the query calls its own.
struct InsertTable {
    table: Option<String>,
    alias: Option<String>,
}

impl InsertTable {
    /// Whether the qualifier of a column names it.
    fn is_named(&self, qualifier: &str) -> bool {
        self.alias.as_deref() == Some(qualifier) || self.table.as_ref().is_some_and(|t| t == qualifier || t.ends_with(&format!(".{qualifier}")))
    }
}

/// The table of the INSERT in whose list of columns, SET or RETURNING the column is; in a multitable INSERT that of its INTO.
fn insert_table(column: &Rc<Tree>) -> Option<InsertTable> {
    within(column, &["insertColumns", "returningClause", "insertSet"])?;
    let changed = within(column, &["multiInsertInto", "plsqlMultiInsertInto", "insertStatement", "plsqlInsertRecord", "updateStatement", "deleteStatement", "mergeStatement", "plsqlUpdateRow"])?;
    let alias = match changed.name().unwrap_or_default() {
        "insertStatement" => changed.child_named("correlationName"),
        "plsqlInsertRecord" => changed.child_named("identifier"),
        "multiInsertInto" | "plsqlMultiInsertInto" => None,
        _ => return None,
    };
    Some(InsertTable { table: base_table(&changed), alias: alias.map(|a| all_text_upper(&a)) })
}

/// The table which the UPDATE, MERGE or DELETE around a column changes: the columns which it sets are of this table.
fn changed_table(column: &Rc<Tree>) -> Option<String> {
    let node = within(column, &["updateStatement", "deleteStatement", "mergeStatement", "plsqlUpdateRow"])?;
    match table_by_correlation_name(&node) {
        Some(named) => named.map(|n| table_text(&n)),
        None => base_table(&node.child_named("targetTable").unwrap_or(node)),
    }
}

/// Where a query or statement takes columns from.
#[derive(Clone)]
enum Source {
    Table(String),
    /// A query in FROM, WITH or USING, or JSON_TABLE.
    Query(Rc<Tree>),
    /// The rows of VALUES, which are of no table.
    Values,
    /// What the grammar does not read.
    Unread,
}

/// So many queries in each other are followed: a query of WITH can name itself.
const DEPTH: usize = 16;

impl Source {
    /// Whose column `name` of this is. None if it surely has none of the name.
    fn column(&self, name: &str, depth: usize) -> Option<Owner> {
        match self {
            Source::Table(table) => Some(Owner::Table(table.clone())),
            Source::Query(query) => column_of_query(query, name, depth),
            Source::Values | Source::Unread => Some(Owner::Unknown),
        }
    }
}

/// What the list of a query gives.
#[derive(Default)]
struct Given {
    names: Vec<String>,
    /// For each `*` the name before it, if any.
    all: Vec<Option<String>>,
    /// Whether there is something without a name of its own, or which is not read.
    unnamed: bool,
}

fn given_by(list: &Rc<Tree>) -> Given {
    let mut given = Given::default();
    let children = list.children();
    for item in children.split(|c| c.token().is_some_and(|t| t.text().trim() == ",")) {
        let parts: Vec<&Rc<Tree>> = item.iter().filter(|c| !c.all_text().trim().is_empty()).collect();
        let identifier = |of: &Rc<Tree>| of.child_named("identifier").map(|i| all_text_upper(&i));
        if let Some(alias) = parts.iter().find_map(|p| p.child_named("columnAlias")) {
            given.names.push(all_text_upper(&alias));
        } else if let Some(all) = parts.iter().find(|p| p.is_node_named("allColumns") || p.is_node_named("tableColumns")) {
            given.all.push(identifier(all));
        } else {
            match parts.as_slice() {
                [one] if one.is_node_named("columnReference") => given.names.extend(identifier(one)),
                _ => given.unnamed = true,
            }
        }
    }
    given
}

/// Whether COLUMNS of JSON_TABLE has a column of this name, itself or in NESTED PATH. A name with a digit is several tokens.
fn has_json_column(columns: &Rc<Tree>, name: &str) -> bool {
    columns.children().iter().any(|c| match c.is_node_named("jsonColumnSpec") {
        true => c.child_named("identifier").is_some_and(|i| all_text_upper(&i) == name),
        false => has_json_column(c, name),
    })
}

/// Whose column `name` of a query is: of no table if its list names it, as the columns of the list are found in it; of a
/// table if `*` gives it from there. None if the query surely does not give it.
fn column_of_query(query: &Rc<Tree>, name: &str, depth: usize) -> Option<Owner> {
    if query.is_node_named("jsonTable") {
        let columns = below(query, "jsonColumnsClause")?;
        return has_json_column(&columns, name).then_some(Owner::NoTable);
    }
    let select = own_select(query).filter(|_| depth > 0);
    let Some((select, list)) = select.and_then(|s| s.child_named("selectList").map(|l| (s, l))) else {
        return Some(Owner::Unknown);
    };
    let given = given_by(&list);
    // WITH Q (A, B) AS (...) names them itself.
    let own = if query.is_node_named("commonTableExpression") { query.children_named("columnReference") } else { Vec::new() };
    if !own.is_empty() {
        let has = own.iter().any(|c| all_text_upper(c) == name);
        return has.then_some(if given.all.is_empty() { Owner::NoTable } else { Owner::Unknown });
    }
    if given.names.iter().any(|n| n == name) {
        return Some(Owner::NoTable);
    }
    // After UNION the column is of the tables of each query, by its place.
    if !given.all.is_empty() && select.has_child("setOperator") {
        return Some(Owner::Unknown);
    }
    let mut owner: Option<Owner> = None;
    if !given.all.is_empty() {
        let Some(scope) = Scope::of(&select) else {
            return Some(Owner::Unknown);
        };
        for all in &given.all {
            let sources: Vec<&Source> = match all {
                None => scope.sources.iter().collect(),
                Some(q) => vec![scope.names.get(q).unwrap_or(&Source::Unread)],
            };
            for found in sources.into_iter().filter_map(|s| s.column(name, depth - 1)) {
                if owner.as_ref().is_some_and(|o| *o != found) {
                    return Some(Owner::Unknown);
                }
                owner = Some(found);
            }
        }
    }
    owner.or(given.unnamed.then_some(Owner::Unknown))
}

/// The tables and queries which a query or statement gives to the names of columns in it.
#[derive(Default)]
struct Scope {
    /// By the name of the table, the last part of it, or the name of its own, which hides those.
    names: HashMap<String, Source>,
    sources: Vec<Source>,
}

impl Scope {
    /// `other`: what it is where there is no table.
    fn add(&mut self, table: Option<Rc<Tree>>, alias: Option<Rc<Tree>>, other: Source) {
        let name = table.as_ref().map(table_text);
        let source = match (&name, table.as_ref().and_then(query_of_with)) {
            (_, Some(query)) => Source::Query(query),
            (Some(t), None) => Source::Table(t.clone()),
            (None, None) => other,
        };
        if let Some(t) = name {
            if alias.is_none() {
                for name in shorter_names(&t) {
                    self.names.entry(name.to_string()).or_insert_with(|| source.clone());
                }
            }
            self.names.entry(t).or_insert_with(|| source.clone());
        }
        if let Some(a) = alias {
            self.names.insert(all_text_upper(&a), source.clone());
        }
        self.sources.push(source);
    }

    fn add_from(&mut self, from: &Rc<Tree>) {
        for reference in table_references(from) {
            let query = ["derivedTable", "lateralTable", "jsonTable"].iter().find_map(|n| reference.child_named(n));
            // PIVOT, UNPIVOT and MATCH_RECOGNIZE give columns of their own, and so do the hierarchies of an analytic view
            // and an alias with names for the columns.
            let own = ["pivotOrUnpivot", "rowPatternClause", "hierarchiesClause", "correlationColumns"].iter().any(|n| reference.has_child(n));
            // Db2: the rows which a statement changes are those of its table.
            let changed = reference.child_named("dataChangeTable").and_then(|c| changed_by(&c));
            let table = reference.child_named("tableName").or(changed).filter(|_| !own);
            let query = query.filter(|_| !own);
            self.add(table, reference.child_named("correlationName"), query.map_or(Source::Unread, Source::Query));
        }
    }

    /// The tables of `node`: of a query those of its FROM, not of the queries in it; of UPDATE and DELETE the table
    /// which they change and those of their FROM; of MERGE the table and what USING names. None for another node.
    fn of(node: &Rc<Tree>) -> Option<Scope> {
        let mut scope = Scope::default();
        match node.name().unwrap_or_default() {
            // MATCH_RECOGNIZE sees the table before it only; its variables are rows of that table (row_pattern_clause of
            // SELECT, SQL Language Reference 26, page 106 of chapter 19).
            "rowPatternClause" => {
                let reference = node.parent()?;
                let query = ["derivedTable", "jsonTable"].iter().find_map(|n| reference.child_named(n));
                let own = ["pivotOrUnpivot", "hierarchiesClause"].iter().any(|n| reference.has_child(n));
                let table = reference.child_named("tableName").filter(|_| !own);
                scope.add(table, None, query.filter(|_| !own).map_or(Source::Unread, Source::Query));
                let rows = scope.sources[0].clone();
                pattern_variables(node, &mut |variable| {
                    scope.names.insert(variable, rows.clone());
                });
            }
            "selectStatement" => scope.add_from(&node.child_named("from")?),
            "updateStatement" | "deleteStatement" => {
                if let Some(from) = node.child_named("fromUsingClause") {
                    scope.add_from(&from);
                }
                if table_by_correlation_name(node).is_none() {
                    // In a block of PL/SQL the name is an `identifier` (plsqlUpdate and plsqlDelete of SQL.kg).
                    let alias = node.child_named("correlationName").or_else(|| node.child_named("identifier"));
                    let target = node.child_named("targetTable")?;
                    let other = base_table(&target).map_or_else(|| Source::Query(target.clone()), Source::Table);
                    scope.add(target.child_named("tableName"), alias, other);
                }
            }
            "plsqlUpdateRow" => scope.add(node.child_named("tableName"), node.child_named("identifier"), Source::Unread),
            "mergeStatement" => {
                let alias = |of: &Rc<Tree>, name: &str| of.child_named(name).and_then(|a| a.child_named("identifier"));
                scope.add(node.child_named("tableName"), alias(node, "mergeTargetCorr"), Source::Unread);
                for source in node.child_named("mergeUsing")?.children().iter().filter(|c| c.is_node()) {
                    let other = source.child_named("subquery").map_or(Source::Values, Source::Query);
                    scope.add(source.child_named("tableName"), alias(source, "mergeAlias"), other);
                }
            }
            _ => return None,
        }
        if skips_tables(node) {
            scope.sources.push(Source::Unread);
        }
        Some(scope)
    }
}

/// The names of the variables in a MATCH_RECOGNIZE.
fn pattern_variables(node: &Rc<Tree>, found: &mut dyn FnMut(String)) {
    for c in node.children().iter().filter(|c| c.is_node()) {
        if c.is_node_named("patternVariable") {
            found(all_text_upper(c));
        } else {
            pattern_variables(c, found);
        }
    }
}

/// The scopes around a column, the nearest first, as far as it sees them: a query in FROM, WITH or USING does not see
/// the tables beside it, nor a query after UNION those of the one before, in whose node it is.
fn scopes(column: &Rc<Tree>) -> Vec<Scope> {
    let mut out = Vec::new();
    let mut inner = column.clone();
    while let Some(node) = inner.parent() {
        // Not a query which sees the tables beside it: one after APPLY, or a `lateralTable`.
        let applied = node.is_node_named("derivedTable") && node.parent().is_some_and(|r| is_applied(&r));
        // A query of WITH does: "You can nest correlated and non-correlated with_clause in SELECT" (SQL Language Reference 26,
        // page 64 of chapter 19). The query after the WITH is not around it.
        if !applied && ["derivedTable", "dataChangeTable", "mergeSourceValues", "targetTable", "sqlStatement"].iter().any(|n| node.is_node_named(n)) {
            break;
        }
        let beside = node.is_node_named("selectStatement") && (inner.is_node_named("selectStatement") || inner.is_node_named("subquery"));
        if !beside {
            out.extend(Scope::of(&node));
        }
        if node.is_node_named("rowPatternClause") {
            break;
        }
        inner = node;
    }
    out
}

/// Whether the grammar did not read this: a node `unknown`, or what it skipped without one, with text in it.
fn is_unread(node: &Rc<Tree>) -> bool {
    let text = |t: &TokenRef| t.has_tag(Tag::PROGRAM_TEXT_AREA) && !t.has_tag(Tag::COMMENT) && !matches!(t.text().trim(), "" | "," | ";" | ".");
    match node.token() {
        Some(t) => t.has_tag(Tag::WATER) && text(t),
        None => (node.is_node_named("unknown") || node.is_water()) && node.tokens().iter().any(text),
    }
}

/// Whether there is something in the statement which the grammar did not read, so that a table or column in it is not
/// known. Not in INTO, which has host variables and variables of PL/SQL only.
fn has_unread(node: &Rc<Tree>) -> bool {
    is_unread(node)
        || node.is_node()
            && !node.is_node_named("unknown")
            && !["into", "returningInto", "plsqlReturningInto"].iter().any(|n| node.is_node_named(n))
            && node.children().iter().any(has_unread)
}

/// Whether what the grammar did not read in a query or statement, outside of the queries in it, can name a table: a
/// column without a qualifier may then be of that one.
fn skips_tables(scope: &Rc<Tree>) -> bool {
    fn names_table(unread: &Rc<Tree>, of_scope: bool, in_call: bool) -> bool {
        let mut depth = 0;
        let mut after_distinct = false;
        for token in unread.tokens() {
            let word = token.text().trim().to_uppercase();
            match word.as_str() {
                // White space between two words.
                "" => continue,
                "(" => depth += 1,
                ")" => depth -= 1,
                "JOIN" | "APPLY" | "SELECT" => return true,
                // Not that of IS DISTINCT FROM, nor of EXTRACT(YEAR FROM D) or TRIM(LEADING '0' FROM A).
                "FROM" | "USING" if depth == 0 && !after_distinct && !in_call => return true,
                // One more table after what is not read: FROM T1 (INDEX(1)), T2.
                "," if depth == 0 && of_scope => return true,
                _ => {}
            }
            after_distinct = word == "DISTINCT";
        }
        false
    }
    fn walk(node: &Rc<Tree>, of_scope: bool, in_from: bool) -> bool {
        node.children().iter().any(|c| match c.name().unwrap_or_default() {
            _ if is_unread(c) => in_from || names_table(c, of_scope, node.is_node_named("functionArgument")),
            "selectStatement" | "subquery" | "into" => false,
            "from" | "fromUsingClause" => walk(c, false, true),
            // The condition of a join names no table.
            "searchCondition" => walk(c, false, false),
            _ => walk(c, false, in_from),
        })
    }
    walk(scope, true, false)
}

/// The names of the columns which a query gives with AS or without, not those of the queries in it.
fn column_aliases(node: &Rc<Tree>, out: &mut Vec<String>) {
    for c in node.children().iter().filter(|c| c.is_node() && !c.is_node_named("selectStatement")) {
        if c.is_node_named("columnAlias") {
            out.push(all_text_upper(c));
        } else {
            column_aliases(c, out);
        }
    }
}

/// Whether a name in ORDER BY is that of a column which the query gives: one which its list names so, or any after
/// UNION, where ORDER BY is of the rows of both queries.
fn is_output_name(column: &Rc<Tree>, name: &str) -> bool {
    let Some(query) = within(column, &["orderBy"]).and_then(|o| o.parent()) else {
        return false;
    };
    let mut names = Vec::new();
    query.children_named("selectList").iter().for_each(|l| column_aliases(l, &mut names));
    query.has_child("setOperator") || query.parent().is_some_and(|p| p.is_node_named("selectStatement")) || names.iter().any(|n| n == name)
}

/// What the block of PL/SQL around a column declares, as far as the column sees it: (name, whether it has a value).
/// Without a value are the names of blocks, loops, cursors and subprograms, which qualify what is in them.
fn declared_around(column: &Rc<Tree>) -> Vec<(String, bool)> {
    fn declared(node: &Rc<Tree>, out: &mut Vec<(String, bool)>) {
        for c in node.children().iter().filter(|c| c.is_node()) {
            match c.name().unwrap_or_default() {
                "plsqlItem" | "plsqlItemSelection" | "plsqlItemDeclaration" => declared(c, out),
                "plsqlConstantDeclaration" | "plsqlVariableDeclaration" => named(c, true, out),
                _ => {}
            }
        }
    }
    fn named(node: &Rc<Tree>, value: bool, out: &mut Vec<(String, bool)>) {
        out.extend(node.child_named("identifier").map(|i| (all_text_upper(&i), value)));
    }
    fn each(list: Option<Rc<Tree>>, name: &str, out: &mut Vec<(String, bool)>) {
        list.iter().flat_map(|l| l.children_named(name)).for_each(|p| named(&p, true, out));
    }
    let mut out = Vec::new();
    let mut around = column.parent();
    while let Some(node) = around.filter(|n| !n.is_node_named("sqlStatement")) {
        node.children_named("plsqlLabel").iter().for_each(|l| named(l, false, &mut out));
        match node.name().unwrap_or_default() {
            "plsqlBlock" | "plsqlSubprogramBody" => {
                if let Some(section) = node.child_named("plsqlDeclareSection") {
                    declared(&section, &mut out);
                }
            }
            "plsqlProcedureDefinition" => {
                named(&node, false, &mut out);
                each(node.child_named("plsqlParameters"), "plsqlParameter", &mut out);
            }
            "plsqlFunctionDefinition" => {
                if let Some(heading) = node.child_named("plsqlFunctionHeading") {
                    named(&heading, false, &mut out);
                    each(heading.child_named("plsqlParameters"), "plsqlParameter", &mut out);
                }
            }
            "plsqlCursorDefinition" => {
                named(&node, false, &mut out);
                each(node.child_named("plsqlCursorParameters"), "plsqlCursorParameter", &mut out);
            }
            "plsqlForLoop" => each(node.child_named("plsqlIterator"), "plsqlIterand", &mut out),
            "plsqlForall" => named(&node, true, &mut out),
            _ => {}
        }
        around = node.parent();
    }
    out
}

/// Whether a block of PL/SQL around a column declares a variable or parameter of the name.
fn is_variable(column: &Rc<Tree>, name: &str) -> bool {
    declared_around(column).iter().any(|(n, value)| *value && n == name)
}

/// Whether a node `pseudocolumn` can be a column: UID, and LEVEL where no query around it has CONNECT BY, are words of
/// Oracle ("Oracle SQL Reserved Words", appendix E, and "LEVEL Pseudocolumn", chapter 3 of the SQL Language Reference
/// 26), but not reserved in Transact-SQL, and the grammar takes them so for every database.
fn can_be_column(pseudocolumn: &Rc<Tree>) -> bool {
    let has_hierarchy = || {
        let mut around = pseudocolumn.ancestor("selectStatement");
        while let Some(query) = around {
            if query.has_child("hierarchy") {
                return true;
            }
            around = query.ancestor("selectStatement");
        }
        false
    };
    match all_text_upper(pseudocolumn).as_str() {
        "UID" => true,
        "LEVEL" => !has_hierarchy(),
        _ => false,
    }
}

/// The names which a table has without its database, and without its schema: S.T and T of DB.S.T.
fn shorter_names(table: &str) -> impl Iterator<Item = &str> {
    table.match_indices('.').map(|(at, _)| &table[at + 1..])
}

/// All names of the tables of a statement, for a column which no query or statement around it explains, as in a
/// multitable INSERT.
fn names_in_statement(node: &Rc<Tree>, names: &mut HashMap<String, String>) {
    if node.is_node_named("tableReference") || node.is_node_named("targetTable") {
        if let Some(t) = node.child_named("tableName").filter(|t| query_of_with(t).is_none()) {
            let table = table_text(&t);
            for name in shorter_names(&table) {
                names.entry(name.to_string()).or_insert_with(|| table.clone());
            }
            names.insert(table.clone(), table.clone());
            if let Some(a) = node.child_named("correlationName") {
                names.insert(all_text_upper(&a), table);
            }
        }
    }
    for c in node.children() {
        names_in_statement(&c, names);
    }
}

/// What a statement of SQL has for the names of its columns.
struct Names {
    /// Those of all its tables.
    tables: HashMap<String, String>,
}

impl Names {
    fn of(statement: &Rc<Tree>) -> Names {
        let mut names = Names { tables: HashMap::new() };
        // Those of this statement only: another one of a block can give the same name to another table.
        names_in_statement(statement, &mut names.tables);
        names
    }

    /// The name of a column and what qualifies it: `A` and `S.T` of S.T.A. With E a name of a table of its own, or what a
    /// block of PL/SQL declares, E.A.B is the attribute B of the column A of an object type (object_access_expression::=,
    /// chapter 5 of the SQL Language Reference 26). T of S.T.A can also be in FROM without its schema.
    fn parts(&self, column: &Rc<Tree>) -> Option<(String, Option<String>)> {
        let name = all_text_upper(&column.child_named("identifier")?);
        let before: Vec<String> = ["catalogQualifier", "schemaQualifier", "tableQualifier"].iter().filter_map(|n| column.child_named(n)).map(|q| all_text_upper(&q)).collect();
        let [first, second, ..] = before.as_slice() else {
            return Some((name, before.first().cloned()));
        };
        let table = before.join(".");
        let insert = insert_table(column);
        let scopes = scopes(column);
        let is_known = |q: &str| {
            insert.as_ref().is_some_and(|i| i.is_named(q)) || scopes.iter().any(|s| s.names.contains_key(q)) || self.tables.contains_key(q)
        };
        if is_known(&table) {
            return Some((name, Some(table)));
        }
        if is_known(first) || declared_around(column).iter().any(|(n, _)| n == first) {
            return Some((second.clone(), Some(first.clone())));
        }
        let without_schema = shorter_names(&table).find(|n| self.tables.get(*n).is_some_and(|t| t == n)).map(String::from);
        Some((name, Some(without_schema.unwrap_or(table))))
    }

    /// Whose column this is. `write`: in the list of INSERT or before `=` in SET.
    fn owner(&self, column: &Rc<Tree>, name: &str, qualifier: Option<&str>, write: bool) -> Owner {
        if PSEUDOCOLUMNS.contains(&name) {
            return Owner::NoTable;
        }
        let insert = insert_table(column);
        if let Some(qualifier) = qualifier {
            return self.owner_by(column, name, qualifier, insert);
        }
        // What is written is of the table which the statement changes.
        if write {
            return insert.map_or_else(|| changed_table(column), |i| i.table).into();
        }
        let function = function_of_first(column, name);
        let first_of = |functions: &[&str]| function.as_deref().is_some_and(|f| functions.contains(&f));
        if RESERVED.contains(&name) || FUNCTIONS.contains(&name) || first_of(WITH_DATEPART) || first_of(&["XMLELEMENT"]) {
            // XMLELEMENT(E, A) makes an element E ("XMLELEMENT", chapter 7 of the SQL Language Reference 26).
            return Owner::NoTable;
        }
        if RESERVED_ELSEWHERE.contains(&name) || TYPES.contains(&name) && first_of(&["CONVERT", "TRY_CONVERT"]) || is_word_of_unread(column) {
            return Owner::Unknown;
        }
        match insert {
            // RETURNING of INSERT. A variable of PL/SQL can have the name of a column.
            Some(_) if is_variable(column, name) => Owner::Unknown,
            Some(insert) => insert.table.into(),
            None => self.owner_of_read(column, name),
        }
    }

    fn owner_by(&self, column: &Rc<Tree>, name: &str, qualifier: &str, insert: Option<InsertTable>) -> Owner {
        if let Some(i) = insert.filter(|i| i.is_named(qualifier)) {
            return i.table.into();
        }
        // The nearest query or statement around the column which has the name.
        for scope in scopes(column) {
            match scope.names.get(qualifier) {
                Some(Source::Values) => return Owner::NoTable,
                Some(source) => return source.column(name, DEPTH).unwrap_or(Owner::Unknown),
                None => {}
            }
        }
        // A field of a record, or what a block or subprogram declares, by its name.
        if declared_around(column).iter().any(|(n, _)| n == qualifier) {
            return Owner::NoTable;
        }
        self.tables.get(qualifier).cloned().into()
    }

    /// Whose column a name without a qualifier is which the statement reads.
    fn owner_of_read(&self, column: &Rc<Tree>, name: &str) -> Owner {
        // The names of the columns of a query of WITH.
        if column.parent().is_some_and(|p| p.is_node_named("commonTableExpression")) || is_output_name(column, name) {
            return Owner::NoTable;
        }
        // The values and conditions of a multitable INSERT are of "columns returned by the select list of the subquery"
        // (conditional_insert_clause of INSERT, SQL Language Reference 26, chapter 18): what is in that list is found
        // there, what `*` gives is not.
        if let Some(insert) = within(column, &["multiTableInsert", "plsqlMultiTableInsert"]) {
            let query = ["selectStatement", "subquery", "withSelectStatement"].iter().find_map(|n| insert.child_named(n));
            return match query.map_or(Some(Owner::Unknown), |q| column_of_query(&q, name, DEPTH)) {
                Some(Owner::NoTable) => Owner::NoTable,
                None if is_variable(column, name) => Owner::NoTable,
                Some(owner) if !is_variable(column, name) => owner,
                _ => Owner::Unknown,
            };
        }
        // VALUES or the values after SET of another INSERT sees no column of a table; in MERGE it sees those of USING.
        if within(column, &["insertValues", "insertMoreRows", "insertSet"]).is_some() && within(column, &["mergeInsert"]).is_none() {
            return Owner::NoTable;
        }
        // "If a SQL statement references a name that belongs to both a column and either a local variable or formal
        // parameter, then the column name takes precedence" ("Column Name Precedence", appendix B of the PL/SQL
        // Language Reference 26): which it is depends on the columns of the tables.
        if is_variable(column, name) {
            return Owner::Unknown;
        }
        let mut owners: Vec<Owner> = Vec::new();
        for scope in scopes(column) {
            let is_first = owners.is_empty();
            for source in &scope.sources {
                match source.column(name, DEPTH) {
                    // The nearest which can have it is a query which names it.
                    Some(Owner::NoTable) if is_first => return Owner::NoTable,
                    Some(owner) if !owners.contains(&owner) => owners.push(owner),
                    _ => {}
                }
            }
        }
        match owners.as_slice() {
            [one] => one.clone(),
            _ => Owner::Unknown,
        }
    }
}

/// The statements of which it is said what is missing: those which read or change rows.
const WITH_TABLES: &[&str] = &[
    "declareCursorStatement", "deleteStatement", "insertStatement", "intoStatement", "mergeStatement", "plsqlBlockStatement", "selectStatement", "updateStatement",
    "withSelectStatement",
];

/// More statements which can have a query, or name a table which they change or lock.
const WITH_QUERIES: &[&str] = &["createStatement", "explainPlanStatement", "lockTableStatement", "truncateStatement", "valuesIntoStatement"];

/// The tables and columns of one SQL statement of an EXEC SQL statement, and why some of them may be missing: `sql-text`,
/// something in it is not read, `sql-name`, whose column a name is, or which table is changed, the text does not tell.
fn analyze_one(exec: &Rc<Tree>) -> (Vec<Table>, Vec<&'static str>) {
    let mut out: Vec<Table> = sql_tables(exec).into_iter().map(|(name, verb)| Table { name: name.to_uppercase(), verb, columns: Vec::new() }).collect();
    let mut names_unknown = false;
    for s in &statements(exec) {
        let names = Names::of(s);
        fn walk(node: &Rc<Tree>, write: bool, visit: &mut dyn FnMut(&Rc<Tree>, bool)) {
            let write = write || node.is_node_named("insertColumns") || node.is_node_named("assignmentTargets");
            if node.is_node_named("columnReference") {
                return visit(node, write);
            }
            if ["updateStatement", "deleteStatement", "pseudocolumn"].iter().any(|n| node.is_node_named(n)) {
                visit(node, write);
            }
            for c in node.children() {
                walk(&c, write, visit);
            }
        }
        walk(s, false, &mut |node, write| {
            if node.is_node_named("pseudocolumn") {
                names_unknown |= can_be_column(node);
                return;
            }
            if !node.is_node_named("columnReference") {
                // The name of the table to change is that of a query in FROM.
                names_unknown |= matches!(table_by_correlation_name(node), Some(None));
                return;
            }
            // By its parts: not the white space around the dot, nor the (+) of an outer join.
            let Some((name, qualifier)) = names.parts(node) else { return };
            match names.owner(node, &name, qualifier.as_deref(), write) {
                Owner::Table(table) => match out.iter_mut().find(|t| t.name == table) {
                    Some(t) => {
                        let column = (name, write);
                        if !t.columns.contains(&column) {
                            t.columns.push(column);
                        }
                    }
                    None => names_unknown = true,
                },
                Owner::NoTable => {}
                Owner::Unknown => names_unknown = true,
            }
        });
    }
    let statement = |kinds: &[&str]| exec.child_named("sqlStatement").and_then(|s| s.children().into_iter().find(|c| kinds.iter().any(|n| c.is_node_named(n))));
    let mut reasons = Vec::new();
    // Text outside of the statement: all of it where the grammar knows no such statement.
    let is_left = exec.children().iter().any(|c| !c.is_node_named("sqlStatement") && is_unread(c));
    if is_left || statement(WITH_TABLES).or_else(|| statement(WITH_QUERIES)).is_some_and(|s| has_unread(&s)) {
        reasons.push("sql-text");
    }
    if names_unknown && statement(WITH_TABLES).is_some() {
        reasons.push("sql-name");
    }
    (out, reasons)
}

/// The host variables of an EXEC SQL statement, by their item: (id, read, write), from the uses
/// of its step. Only those named with a host variable, not implicit ones.
pub(crate) fn hosts(p: &Program, step: usize, step_is_sql: bool, data_ids: &[String]) -> Vec<(String, bool, bool)> {
    if !step_is_sql {
        return Vec::new();
    }
    let mut out: Vec<(String, bool, bool)> = Vec::new();
    for u in p.uses.iter().filter(|u| u.step == Some(step) && !u.implicit) {
        let (read, write) = match u.access {
            cobaltite_semantics::Access::Read => (true, false),
            cobaltite_semantics::Access::Write => (false, true),
            cobaltite_semantics::Access::Update | cobaltite_semantics::Access::ReadWrite => (true, true),
            cobaltite_semantics::Access::Any if u.in_out => (true, true),
            _ => continue,
        };
        if let Some(id) = data_ids.get(u.item) {
            if let Some(e) = out.iter_mut().find(|e| e.0 == *id) {
                e.1 |= read;
                e.2 |= write;
            } else {
                out.push((id.clone(), read, write));
            }
        }
    }
    out.sort();
    out
}

/// The statement of a step if it is EXEC SQL.
pub(crate) fn below(node: &Rc<Tree>, name: &str) -> Option<Rc<Tree>> {
    if node.is_node_named(name) {
        return Some(node.clone());
    }
    for c in node.children() {
        if let Some(found) = below(&c, name) {
            return Some(found);
        }
    }
    None
}

pub(crate) fn exec_sql(kind: &StepKind) -> Option<Rc<Tree>> {
    match kind {
        StepKind::Statement(t) => below(t, "execSQLStatement"),
        _ => None,
    }
}

/// The tables of all EXEC SQL statements of a program, with their columns.
pub(crate) fn tables_of_program(p: &Program, parse_sql: &dyn Fn(&str) -> Option<Rc<Tree>>) -> Vec<Table> {
    let mut out: Vec<Table> = Vec::new();
    for s in &p.flow.steps {
        let Some(exec) = exec_sql(&s.kind) else { continue };
        for t in analyze(&exec, parse_sql) {
            // Each column once, also one which a statement reads and writes.
            let at = out.iter().position(|x| x.name == t.name).unwrap_or_else(|| {
                out.push(Table { name: t.name, verb: t.verb, columns: Vec::new() });
                out.len() - 1
            });
            for (c, w) in t.columns {
                if !out[at].columns.iter().any(|(x, _)| *x == c) {
                    out[at].columns.push((c, w));
                }
            }
        }
    }
    out
}

/// The reasons why the statements of a program can have more tables and columns than are exported, by
/// their node: `sql-dynamic`, EXEC SQL PREPARE or EXECUTE IMMEDIATE, whose SQL is known only when the
/// program runs: the text of a host variable or of an expression (one with a literal text is analyzed as
/// static SQL); `sql-text` and `sql-name` of [`analyze_one`].
pub(crate) fn unknowns(p: &Program, parse_sql: &dyn Fn(&str) -> Option<Rc<Tree>>) -> std::collections::HashMap<*const Tree, Vec<&'static str>> {
    let mut out: std::collections::HashMap<*const Tree, Vec<&'static str>> = std::collections::HashMap::new();
    for s in &p.flow.steps {
        let Some(exec) = exec_sql(&s.kind) else { continue };
        let mut reasons = analyze_one(&exec).1;
        for (dynamic, parsed) in dynamic_literals(&exec, parse_sql) {
            match parsed {
                Some(parsed) => reasons.extend(analyze_one(&parsed).1),
                None => reasons.push(if has_literal_text(&dynamic) { "sql-text" } else { "sql-dynamic" }),
            }
        }
        if let (StepKind::Statement(t), false) = (&s.kind, reasons.is_empty()) {
            let all = out.entry(Rc::as_ptr(t)).or_default();
            for reason in reasons {
                if !all.contains(&reason) {
                    all.push(reason);
                }
            }
        }
    }
    out
}
