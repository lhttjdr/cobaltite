//! Embedded SQL (group `lint.sql`).

use std::collections::HashMap;
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_semantics::flow::StepKind;
use cobaltite_semantics::Model;

use crate::Settings;

/// `SELECT *` or `SELECT t.*` whose columns go into host variables: by `INTO`, or by `FETCH` of a cursor.
/// The host variables take the columns by their order, so they no longer match when the columns of the
/// table change. Style. Not in a subquery, as in `EXISTS (SELECT * ...)`, nor in `INSERT ... SELECT *`.
pub const SELECT_STAR: &str = "lint.sql.select-star";

/// `UPDATE` or `DELETE` without `WHERE`, which changes every row. `WHERE CURRENT OF` is a `WHERE`. Style.
pub const NO_WHERE: &str = "lint.sql.no-where";

/// Embedded SQL with no WHENEVER SQLERROR in effect which goes to a paragraph, performs one or stops, and with
/// no test of SQLCODE or SQLSTATE which control can reach before the next SQL statement. Style: the error
/// is not handled.
pub const UNCHECKED: &str = "lint.sql.unchecked";

/// The statement of `EXEC SQL`, but for its subqueries.
fn sql(node: &Rc<Tree>, found: &mut Vec<(&'static str, Rc<Tree>, String)>) {
    for c in node.children() {
        match c.name().unwrap_or_default() {
            // Their columns go to no host variable.
            "subquery" | "insertSource" => continue,
            "selectStatement" => {
                let all = c.children_named("selectList").iter().flat_map(|l| l.children()).find(|i| i.is_node_named("allColumns") || i.is_node_named("tableColumns"));
                if let Some(all) = all {
                    found.push((SELECT_STAR, all, "SELECT * into host variables, which no longer match when the columns of the table change".into()));
                }
            }
            "updateStatement" if !c.has_child("where") => found.push((NO_WHERE, c.clone(), "UPDATE without WHERE changes every row of the table".into())),
            "deleteStatement" if !c.has_child("where") => found.push((NO_WHERE, c.clone(), "DELETE without WHERE deletes every row of the table".into())),
            _ => {}
        }
        sql(&c, found);
    }
}

/// Embedded SQL statements which require no WHENEVER SQLERROR and whose SQLCODE or SQLSTATE is
/// not tested before the next SQL statement which control can reach.
fn unchecked_sql(model: &Model, found: &mut Vec<(&'static str, Rc<Tree>, String)>) {
    use std::collections::HashSet;
    use cobaltite_semantics::flow::StepId;
    let programs: HashSet<*const Tree> = model.programs.iter().map(|p| Rc::as_ptr(&p.node)).collect();
    for p in &model.programs {
        let flow = &p.flow;
        if !flow.complete || flow.entries.is_empty() {
            continue;
        }
        let reach = flow.reach();
        // Which step each EXEC SQL statement is.
        let mut steps: HashMap<*const Tree, StepId> = HashMap::new();
        for (s, step) in flow.steps.iter().enumerate() {
            let StepKind::Statement(n) = &step.kind else { continue };
            let mut stack = vec![n.clone()];
            while let Some(x) = stack.pop() {
                if x.is_node_named("execSQLStatement") {
                    steps.insert(Rc::as_ptr(&x), s);
                    continue;
                }
                stack.extend(x.children());
            }
        }
        // Whether control from `step` tests SQLCODE or SQLSTATE before the next SQL statement.
        let tested_after = |step: StepId| -> bool {
            let mut seen = HashSet::new();
            let mut todo = vec![step];
            while let Some(s) = todo.pop() {
                if !seen.insert(s) {
                    continue;
                }
                for &n in &flow.steps[s].next {
                    if !reach.steps[n] {
                        continue;
                    }
                    if let StepKind::Statement(node) = &flow.steps[n].kind {
                        if has_exec_sql(node) {
                            continue;
                        }
                        if tests_sqlcode(node) {
                            return true;
                        }
                    }
                    todo.push(n);
                }
            }
            false
        };
        // WHENEVER holds from where it is to the end of the program; the conditions and actions.
        fn walk(node: &Rc<Tree>, p: &cobaltite_semantics::Program, programs: &HashSet<*const Tree>, state: &mut std::collections::HashMap<String, String>, steps: &HashMap<*const Tree, StepId>, reach: &cobaltite_semantics::flow::Reach, tested_after: &dyn Fn(StepId) -> bool, found: &mut Vec<(&'static str, Rc<Tree>, String)>) {
            for c in node.children() {
                if c.is_node_named("execSQLStatement") {
                    let text = c.tokens().iter().map(|t| t.text()).collect::<String>().to_uppercase();
                    let words: Vec<&str> = text.split(|ch: char| ch.is_whitespace() || ch == ':' || ch == '.' || ch == '-').filter(|w| !w.is_empty()).collect();
                    match words.get(2..).unwrap_or_default() {
                        ["WHENEVER", rest @ ..] => {
                            let is_action = |w: &&&str| matches!(**w, "GO" | "GOTO" | "CONTINUE" | "STOP" | "DO" | "PERFORM");
                            let condition = rest.iter().take_while(|w| !is_action(w)).copied().collect::<Vec<_>>().join(" ");
                            let condition = if condition == "NOTFOUND" { "NOT FOUND".to_string() } else { condition };
                            let action = rest.iter().find(is_action).copied().unwrap_or("CONTINUE");
                            state.insert(condition, action.to_string());
                        }
                        [] => {}
                        // Declarations and includes are no statements which run.
                        [first, ..] if matches!(*first, "INCLUDE" | "DECLARE" | "BEGIN" | "END") => {}
                        _ => {
                            let by_whenever = matches!(state.get("SQLERROR").map(String::as_str), Some("GO" | "GOTO" | "DO" | "PERFORM" | "STOP"));
                            let by_test = steps.get(&Rc::as_ptr(&c)).is_some_and(|&s| reach.steps[s] && tested_after(s));
                            if !by_whenever && !by_test {
                                found.push((UNCHECKED, c.clone(), "EXEC SQL without WHENEVER SQLERROR, and SQLCODE or SQLSTATE is not tested after it".into()));
                            }
                        }
                    }
                    continue;
                }
                if !Rc::ptr_eq(&c, &p.node) && programs.contains(&Rc::as_ptr(&c)) {
                    continue;
                }
                walk(&c, p, programs, state, steps, reach, tested_after, found);
            }
        }
        walk(&p.node, p, &programs, &mut std::collections::HashMap::new(), &steps, &reach, &tested_after, found);
    }
}

fn has_exec_sql(node: &Rc<Tree>) -> bool {
    node.is_node_named("execSQLStatement") || node.children().iter().any(has_exec_sql)
}

/// Whether the statement tests SQLCODE or SQLSTATE: in a condition, or as the subject of EVALUATE.
fn tests_sqlcode(statement: &Rc<Tree>) -> bool {
    fn walk(node: &Rc<Tree>) -> bool {
        let name = node.name().unwrap_or_default();
        let text = || node.tokens().iter().map(|t| t.text()).collect::<String>().to_uppercase();
        if name == "condition" {
            let t = text();
            return t.contains("SQLCODE") || t.contains("SQLSTATE");
        }
        if name == "evaluateStatement" {
            let t = text();
            if t.contains("SQLCODE") || t.contains("SQLSTATE") {
                return true;
            }
        }
        node.children().iter().any(walk)
    }
    walk(statement)
}

/// What the rules of this group find in the tree.
pub(super) fn find(tree: &Rc<Tree>, _settings: &Settings, found: &mut Vec<(&'static str, Rc<Tree>, String)>) {
    fn walk(node: &Rc<Tree>, found: &mut Vec<(&'static str, Rc<Tree>, String)>) {
        if node.is_node_named("sqlStatement") {
            sql(node, found);
            return;
        }
        for c in node.children() {
            walk(&c, found);
        }
    }
    walk(tree, found);
}

/// What the rules of this group find in the model.
pub(super) fn model_rules(model: &Model, _settings: &Settings, found: &mut Vec<(&'static str, Rc<Tree>, String)>) {
    unchecked_sql(model, found);
}
