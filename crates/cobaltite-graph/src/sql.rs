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
    /// Columns named: (column, written).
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

/// The tables and columns of an EXEC SQL statement, and those of the literal SQL which its
/// PREPARE or EXECUTE IMMEDIATE names: that SQL is static for the tables and columns, although
/// it goes through dynamic SQL. A host variable or an expression there has no tables.
pub(crate) fn analyze(exec: &Rc<Tree>, parse_sql: &dyn Fn(&str) -> Option<Rc<Tree>>) -> Vec<Table> {
    let mut out = analyze_one(exec);
    for parsed in dynamic_literals(exec, parse_sql).into_iter().filter_map(|(_, parsed)| parsed) {
        for t in analyze_one(&parsed) {
            if let Some(e) = out.iter_mut().find(|x| x.name == t.name) {
                for (c, w) in t.columns {
                    if !e.columns.iter().any(|(x, _)| *x == c) {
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

/// The tables and columns of one SQL statement of an EXEC SQL statement.
fn analyze_one(exec: &Rc<Tree>) -> Vec<Table> {
    let mut out: Vec<Table> = sql_tables(exec).into_iter().map(|(name, verb)| Table { name: name.to_uppercase(), verb, columns: Vec::new() }).collect();
    let stmts = statements(exec);
    // Aliases and table names of the statement.
    let mut aliases: HashMap<String, String> = HashMap::new();
    fn aliases_in(node: &Rc<Tree>, aliases: &mut HashMap<String, String>) {
        if node.is_node_named("tableReference") || node.is_node_named("targetTable") || node.is_node_named("mergeSourceTable") {
            if let Some(t) = node.child_named("tableName") {
                let table = all_text_upper(&t);
                aliases.insert(table.clone(), table.clone());
                if let Some(a) = node.child_named("correlationName") {
                    aliases.insert(all_text_upper(&a), table);
                }
            }
        }
        for c in node.children() {
            aliases_in(&c, aliases);
        }
    }
    for s in &stmts {
        aliases_in(s, &mut aliases);
    }
    let tables: Vec<String> = out.iter().map(|t| t.name.clone()).collect();
    let resolve = |text: &str| -> Option<String> {
        let parts: Vec<&str> = text.split('.').collect();
        match parts.as_slice() {
            [table, _col] => aliases.get(*table).cloned().or_else(|| {
                if tables.iter().any(|t| t == table || t.ends_with(&format!(".{table}"))) {
                    tables.iter().find(|t| t == table || t.ends_with(&format!(".{table}"))).cloned()
                } else { None }
            }),
            [schema, table, _col] => {
                let full = format!("{schema}.{table}");
                aliases.get(&full).cloned().or_else(|| tables.iter().find(|t| *t == &full).cloned())
            }
            [_col] => if tables.len() == 1 { Some(tables[0].clone()) } else { None },
            _ => None,
        }
    };
    for s in &stmts {
        // Which of the columns are written: those of insertColumns and assignmentTargets.
        let mut found: Vec<(String, String, bool)> = Vec::new();
        fn walk(node: &Rc<Tree>, write: bool, resolve: &dyn Fn(&str) -> Option<String>, out: &mut Vec<(String, String, bool)>) {
            let write = write || node.is_node_named("insertColumns") || node.is_node_named("assignmentTargets");
            if node.is_node_named("columnReference") {
                let text = all_text_upper(node);
                let col = text.rsplit('.').next().unwrap_or_default().to_string();
                if !col.is_empty() && col != "*" {
                    if let Some(table) = resolve(&text) {
                        out.push((table, col, write));
                    }
                }
                return;
            }
            for c in node.children() {
                walk(&c, write, resolve, out);
            }
        }
        walk(s, false, &resolve, &mut found);
        for (table, col, write) in found {
            if let Some(t) = out.iter_mut().find(|t| t.name == table) {
                if !t.columns.iter().any(|(c, _)| *c == col) {
                    t.columns.push((col, write));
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
            if let Some(e) = out.iter_mut().find(|x| x.name == t.name) {
                for (c, w) in t.columns {
                    if !e.columns.iter().any(|(x, _)| *x == c) {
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
