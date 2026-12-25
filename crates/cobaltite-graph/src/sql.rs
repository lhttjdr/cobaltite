//! EXEC SQL: the tables and columns that an SQL statement reads and writes. The tables come from
//! `cobaltite_semantics::dataflow::sql_tables`; columns from the parsed SQL tree. Host variables
//! come from the uses of the statement.

use std::collections::HashMap;
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_semantics::dataflow::{dynamic_literals, sql_tables};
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
    let mut out = analyze_one(exec);
    for parsed in dynamic_literals(exec, parse_sql).into_iter().filter_map(|(_, parsed)| parsed) {
        for t in analyze_one(&parsed) {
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

/// The table of an INSERT, with the name of its own which the statement gives it: the columns in its list
/// and in RETURNING are of this table, whatever the query calls its own.
struct InsertTable {
    table: String,
    alias: Option<String>,
}

/// The table of the INSERT in `statement`. None for the tables of a multitable INSERT, nor for a subquery which
/// has several tables or gives its columns other names: whose they are is not known here.
fn insert_table(statement: &Rc<Tree>) -> Option<InsertTable> {
    let insert = below(statement, "insertStatement")?;
    let alias = insert.child_named("correlationName").map(|a| all_text_upper(&a));
    if let Some(name) = insert.child_named("tableName") {
        return Some(InsertTable { table: table_text(&name), alias });
    }
    let subquery = insert.child_named("subquery").filter(|q| below(q, "columnAlias").is_none())?;
    let list = subquery.descendant(&["selectStatement", "from", "tableReferenceList"])?;
    match list.children_named("tableReference").as_slice() {
        [one] => Some(InsertTable { table: table_text(&one.child_named("tableName")?), alias }),
        _ => None,
    }
}

impl InsertTable {
    /// Whether the qualifier of a column names it.
    fn is_named(&self, qualifier: &str) -> bool {
        self.alias.as_deref() == Some(qualifier) || self.table == qualifier || self.table.ends_with(&format!(".{qualifier}"))
    }
}

/// Records a table by its name, and by the last part of it, or by the name of its own, which hides those.
/// The name of a query (no `table`) hides them as well, but is of no table.
fn name_table(table: Option<Rc<Tree>>, alias: Option<Rc<Tree>>, names: &mut HashMap<String, Option<String>>) {
    let table = table.map(|t| table_text(&t));
    if let Some(t) = &table {
        names.entry(t.clone()).or_insert_with(|| table.clone());
        if alias.is_none() {
            let last = t.rsplit('.').next().unwrap_or_default().to_string();
            names.entry(last).or_insert_with(|| table.clone());
        }
    }
    if let Some(a) = alias {
        names.insert(all_text_upper(&a), table);
    }
}

/// The names which the tables have in `node`: of a query those of its FROM, not of the queries in it; of UPDATE and
/// DELETE that of the table which they change; of MERGE those of the table and of what USING names. None for
/// another node.
fn names_in_scope(node: &Rc<Tree>) -> Option<HashMap<String, Option<String>>> {
    fn of_from(node: &Rc<Tree>, names: &mut HashMap<String, Option<String>>) {
        for c in node.children().iter().filter(|c| c.is_node() && !c.is_node_named("selectStatement")) {
            if c.is_node_named("tableReference") {
                name_table(c.child_named("tableName"), c.child_named("correlationName"), names);
            }
            of_from(c, names);
        }
    }
    let mut names = HashMap::new();
    if node.is_node_named("selectStatement") {
        of_from(&node.child_named("from")?, &mut names);
    } else if node.is_node_named("updateStatement") || node.is_node_named("deleteStatement") {
        // In a block of PL/SQL the name is an `identifier` (plsqlUpdate and plsqlDelete of SQL.kg).
        let alias = node.child_named("correlationName").or_else(|| node.child_named("identifier"));
        name_table(node.child_named("targetTable")?.child_named("tableName"), alias, &mut names);
    } else if node.is_node_named("mergeStatement") {
        let alias = |of: &Rc<Tree>, name: &str| of.child_named(name).and_then(|a| a.child_named("identifier"));
        name_table(node.child_named("tableName"), alias(node, "mergeTargetCorr"), &mut names);
        if let Some(using) = node.child_named("mergeUsing") {
            for source in using.children().iter().filter(|c| c.is_node()) {
                name_table(source.child_named("tableName"), alias(source, "mergeAlias"), &mut names);
            }
        }
    } else {
        return None;
    }
    Some(names)
}

/// All names of the tables of a statement, for a column which no query or statement around it explains, as in a
/// multitable INSERT.
fn names_in_statement(node: &Rc<Tree>, names: &mut HashMap<String, String>) {
    if node.is_node_named("tableReference") || node.is_node_named("targetTable") {
        if let Some(t) = node.child_named("tableName") {
            let table = table_text(&t);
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

/// The table which the nearest UPDATE or MERGE around a column changes: the columns which it sets are of this table.
fn changed_table(column: &Rc<Tree>) -> Option<String> {
    let mut around = column.parent();
    while let Some(node) = around {
        if node.is_node_named("updateStatement") {
            return Some(table_text(&node.child_named("targetTable")?.child_named("tableName")?));
        }
        if node.is_node_named("mergeStatement") {
            return Some(table_text(&node.child_named("tableName")?));
        }
        around = node.parent();
    }
    None
}

/// Whether the column is in an UPDATE with a FROM of its own (OpenESQL). The grammar skips that FROM, so its tables
/// are not known, and a column without a qualifier can be of one of them. The FROM of IS DISTINCT FROM is none.
fn has_skipped_from(column: &Rc<Tree>) -> bool {
    let Some(update) = column.ancestor("updateStatement") else {
        return false;
    };
    let mut depth = 0;
    let mut after_distinct = false;
    for token in update.tokens() {
        let word = token.text().trim();
        match word {
            // White space between two words.
            "" => continue,
            "(" => depth += 1,
            ")" => depth -= 1,
            _ if depth == 0 && !after_distinct && word.eq_ignore_ascii_case("FROM") => return true,
            _ => {}
        }
        after_distinct = word.eq_ignore_ascii_case("DISTINCT");
    }
    false
}

/// The tables and columns of one SQL statement of an EXEC SQL statement.
fn analyze_one(exec: &Rc<Tree>) -> Vec<Table> {
    let mut out: Vec<Table> = sql_tables(exec).into_iter().map(|(name, verb)| Table { name: name.to_uppercase(), verb, columns: Vec::new() }).collect();
    let stmts = statements(exec);
    let tables: Vec<String> = out.iter().map(|t| t.name.clone()).collect();
    for s in &stmts {
        // Which of the columns are written: those of insertColumns and assignmentTargets.
        let mut found: Vec<(String, String, bool)> = Vec::new();
        let insert = insert_table(s);
        // Those of this statement only: another one of a block can give the same name to another table.
        let mut names: HashMap<String, String> = HashMap::new();
        names_in_statement(s, &mut names);
        // The table of a column, by its qualifier. `of_insert`: in the list of columns of INSERT or in RETURNING; `write`: not RETURNING.
        let resolve = |column: &Rc<Tree>, qualifier: Option<&str>, of_insert: bool, write: bool| -> Option<String> {
            let of_insert = insert.as_ref().filter(|_| of_insert);
            let Some(qualifier) = qualifier else {
                // Without a qualifier: what is written is of the table which the statement changes, or of none known
                // here, as in a multitable INSERT; what is read has a table only if there is one in all.
                if write {
                    return of_insert.map(|i| i.table.clone()).or_else(|| changed_table(column));
                }
                return match tables.as_slice() {
                    [one] if !has_skipped_from(column) => Some(one.clone()),
                    _ => None,
                };
            };
            if let Some(i) = of_insert.filter(|i| i.is_named(qualifier)) {
                return Some(i.table.clone());
            }
            // The nearest query or statement around the column which has the name.
            let mut around = column.parent();
            while let Some(node) = around {
                if let Some(table) = names_in_scope(&node).and_then(|n| n.get(qualifier).cloned()) {
                    return table;
                }
                around = node.parent();
            }
            let last = format!(".{qualifier}");
            names.get(qualifier).cloned().or_else(|| tables.iter().find(|t| *t == qualifier || t.ends_with(&last)).cloned())
        };
        fn walk(node: &Rc<Tree>, write: bool, of_insert: bool, resolve: &dyn Fn(&Rc<Tree>, Option<&str>, bool, bool) -> Option<String>, out: &mut Vec<(String, String, bool)>) {
            let of_insert = of_insert || node.is_node_named("insertColumns") || node.is_node_named("returningClause");
            let write = write || node.is_node_named("insertColumns") || node.is_node_named("assignmentTargets");
            if node.is_node_named("columnReference") {
                // By its parts: not the white space around the dot, nor the (+) of an outer join.
                if let Some(col) = node.child_named("identifier").map(|c| all_text_upper(&c)) {
                    let qualifier = node.child_named("tableQualifier").map(|q| all_text_upper(&q));
                    if let Some(table) = resolve(node, qualifier.as_deref(), of_insert, write) {
                        out.push((table, col, write));
                    }
                }
                return;
            }
            for c in node.children() {
                walk(&c, write, of_insert, resolve, out);
            }
        }
        walk(s, false, false, &resolve, &mut found);
        for (table, col, write) in found {
            if let Some(t) = out.iter_mut().find(|t| t.name == table) {
                let column = (col, write);
                if !t.columns.contains(&column) {
                    t.columns.push(column);
                }
            }
        }
    }
    out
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

/// The reasons `sql-dynamic` of the statements of a program, by their node: EXEC SQL PREPARE or
/// EXECUTE IMMEDIATE, whose SQL is known only when the program runs: the text of a host variable,
/// of an expression or one not understood. One with a literal text is analyzed as static SQL.
pub(crate) fn unknowns(p: &Program, parse_sql: &dyn Fn(&str) -> Option<Rc<Tree>>) -> std::collections::HashMap<*const Tree, Vec<&'static str>> {
    let mut out: std::collections::HashMap<*const Tree, Vec<&'static str>> = std::collections::HashMap::new();
    for s in &p.flow.steps {
        let Some(exec) = exec_sql(&s.kind) else { continue };
        let dynamic = dynamic_literals(&exec, parse_sql).iter().any(|(_, parsed)| parsed.is_none());
        if dynamic {
            if let StepKind::Statement(t) = &s.kind {
                out.entry(Rc::as_ptr(t)).or_default().push("sql-dynamic");
            }
        }
    }
    out
}
