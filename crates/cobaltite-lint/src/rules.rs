//! The rules of the linter which look at the syntax tree and the model (docs/lint.md, First rules).

use std::collections::HashMap;
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_semantics::flow::StepKind;
use cobaltite_semantics::{share_storage, Definition, ItemId, Model, Outcome, Section};

use crate::Settings;

/// `ALTER`. ANSI X3.23-1985 lists it among the obsolete elements (Appendix C), to be deleted from the
/// next standard, and ISO/IEC 1989:2002 has no `ALTER`: GnuCOBOL 3.2 has `alter-statement: obsolete` in
/// `config/cobol85.conf` and `unconformable` in `cobol2002.conf` and `cobol2014.conf`.
pub const ALTER: &str = "lint.flow.alter";
/// `GO TO`, a matter of style.
pub const GO_TO: &str = "lint.flow.go-to";
/// A paragraph which a `PERFORM` runs and which also falls through into the next one: the flow of
/// `check` says that control can go on from its end to what follows it (`Reach::falls_through`). Style.
pub const FALL_THROUGH: &str = "lint.flow.fall-through";
/// A data item which no statement, and no other item, refers to. Style. Items of a TYPEDEF, FILLER,
/// EXTERNAL and GLOBAL items, and items of program which has gaps in it, are not reported.
pub const UNREFERENCED: &str = "lint.data.unreferenced";
/// `IF`, `EVALUATE`, `READ` and the other statements which the standard of 1985 gives a scope
/// terminator, ended without it (by a period, or the end of the statement around it). Style.
pub const IMPLICIT_END: &str = "lint.scope.implicit-end";
/// `SELECT *` or `SELECT t.*` whose columns go into host variables: by `INTO`, or by `FETCH` of a cursor.
/// The host variables take the columns by their order, so they no longer match when the columns of the
/// table change. Style. Not in a subquery, as in `EXISTS (SELECT * ...)`, nor in `INSERT ... SELECT *`.
pub const SELECT_STAR: &str = "lint.sql.select-star";
/// `UPDATE` or `DELETE` without `WHERE`, which changes every row. `WHERE CURRENT OF` is a `WHERE`. Style.
pub const NO_WHERE: &str = "lint.sql.no-where";
/// A numeric literal in the procedure division other than 0 and 1, or the numbers `allowed` says. Style.
pub const MAGIC_NUMBER: &str = "lint.style.magic-number";
/// A statement nested deeper than `max-depth` statements one in another (`IF`, `EVALUATE`, inline
/// `PERFORM` and `SEARCH`). Style.
pub const NESTING: &str = "lint.size.nesting";
/// A paragraph with more lines than `max-lines`, from its header to its end. Style.
pub const PARAGRAPH: &str = "lint.size.paragraph";
/// Embedded SQL with no WHENEVER SQLERROR in effect which goes to a paragraph, performs one or stops, and with
/// no test of SQLCODE or SQLSTATE which control can reach before the next SQL statement. Style: the error
/// is not handled.
pub const UNCHECKED: &str = "lint.sql.unchecked";
/// A GO TO from a paragraph which an active PERFORM runs, to a procedure outside the range of that PERFORM.
/// Which PERFORM returns then differs between compilers and settings (docs/compatibility.md, PERFORM-TYPE), so it is
/// a matter of style to avoid it.
pub const GO_TO_OUT_OF_RANGE: &str = "lint.flow.go-to-out-of-range";
/// A name which COPY ... REPLACING makes the same as another name of the program. Style.
pub const COPY_REPLACING_CLASH: &str = "lint.copy.replacing-clash";

/// The statements with a scope terminator: the node, the statement and its terminator. Those of
/// ANSI X3.23-1985: not `END-ACCEPT`, `END-DISPLAY` and the like, which came later or are of one
/// compiler.
const TERMINATORS: &[(&str, &str, &str)] = &[
    ("addStatement", "ADD", "END-ADD"),
    ("callStatement", "CALL", "END-CALL"),
    ("computeStatement", "COMPUTE", "END-COMPUTE"),
    ("deleteStatement", "DELETE", "END-DELETE"),
    ("divideStatement", "DIVIDE", "END-DIVIDE"),
    ("evaluateStatement", "EVALUATE", "END-EVALUATE"),
    ("ifStatement", "IF", "END-IF"),
    ("multiplyStatement", "MULTIPLY", "END-MULTIPLY"),
    ("performStatement", "PERFORM", "END-PERFORM"),
    ("readStatement", "READ", "END-READ"),
    ("receiveStatement", "RECEIVE", "END-RECEIVE"),
    ("returnStatement", "RETURN", "END-RETURN"),
    ("rewriteStatement", "REWRITE", "END-REWRITE"),
    ("searchStatement", "SEARCH", "END-SEARCH"),
    ("startStatement", "START", "END-START"),
    ("stringStatement", "STRING", "END-STRING"),
    ("subtractStatement", "SUBTRACT", "END-SUBTRACT"),
    ("unstringStatement", "UNSTRING", "END-UNSTRING"),
    ("writeStatement", "WRITE", "END-WRITE"),
];

/// What the rules which look at the tree find in it: the rule, the node and the text, in the order
/// of the source.
pub fn find(tree: &Rc<Tree>, settings: &Settings) -> Vec<(&'static str, Rc<Tree>, String)> {
    let mut found = Vec::new();
    walk(tree, &mut found);
    magic_numbers(tree, settings, &mut found);
    nesting(tree, settings, &mut found);
    found
}

fn node_text(node: &Rc<Tree>) -> String {
    node.tokens().iter().map(|t| t.text()).collect::<String>().chars().filter(|c| !c.is_whitespace()).collect()
}

/// Numeric literals of the procedure division, but for those in SQL.
fn magic_numbers(tree: &Rc<Tree>, settings: &Settings, found: &mut Vec<(&'static str, Rc<Tree>, String)>) {
    let allowed = settings.ints(MAGIC_NUMBER, "allowed");
    fn walk_in(node: &Rc<Tree>, allowed: &[i64], found: &mut Vec<(&'static str, Rc<Tree>, String)>) {
        match node.name().unwrap_or_default() {
            "sqlStatement" | "execSQLStatement" | "execCICSStatement" => return,
            "procedureDivision" => {
                for c in node.children() {
                    walk_in(&c, allowed, found);
                }
                return;
            }
            "integerLiteral" | "decimal" | "floatingPoint" => {
                let text = node_text(node);
                let is_ok = match text.parse::<i64>() {
                    Ok(n) => n == 0 || n == 1 || allowed.contains(&n),
                    Err(_) => matches!(text.parse::<f64>(), Ok(f) if f == 0.0 || f == 1.0),
                };
                if !is_ok {
                    found.push((MAGIC_NUMBER, node.clone(), format!("numeric literal {text} is a magic number")));
                }
            }
            _ => {}
        }
        for c in node.children() {
            walk_in(&c, allowed, found);
        }
    }
    fn find_procedure(node: &Rc<Tree>, allowed: &[i64], found: &mut Vec<(&'static str, Rc<Tree>, String)>) {
        if node.is_node_named("procedureDivision") {
            walk_in(node, allowed, found);
            return;
        }
        for c in node.children() {
            find_procedure(&c, allowed, found);
        }
    }
    find_procedure(tree, &allowed, found);
}

/// Statements nested too deep.
fn nesting(tree: &Rc<Tree>, settings: &Settings, found: &mut Vec<(&'static str, Rc<Tree>, String)>) {
    let max = settings.int(NESTING, "max-depth");
    fn walk(node: &Rc<Tree>, depth: i64, max: i64, found: &mut Vec<(&'static str, Rc<Tree>, String)>) {
        let name = node.name().unwrap_or_default();
        if name == "sqlStatement" || name == "programDefinition" && depth > 0 {
            return;
        }
        let block = match name {
            "ifStatement" | "evaluateStatement" | "searchStatement" => true,
            "performStatement" => !node.has_child("procedureName"),
            _ => false,
        };
        let depth = if block { depth + 1 } else { depth };
        if block && depth == max + 1 {
            found.push((NESTING, node.clone(), format!("statement is nested {depth} deep, more than max-depth {max}")));
        }
        for c in node.children() {
            walk(&c, depth, max, found);
        }
    }
    walk(tree, 0, max, found);
}

fn walk(node: &Rc<Tree>, found: &mut Vec<(&'static str, Rc<Tree>, String)>) {
    let name = node.name().unwrap_or_default();
    match name {
        "alterStatement" => found.push((ALTER, node.clone(), "ALTER is obsolete in the standard of 1985 and not in that of 2002".into())),
        "goToStatement" => found.push((GO_TO, node.clone(), "GO TO".into())),
        // The statements inside are SQL, not COBOL: their names repeat those of COBOL.
        "sqlStatement" => return sql(node, found),
        _ => {
            if let Some(&(_, word, end)) = TERMINATORS.iter().find(|&&(n, _, _)| n == name) {
                // A PERFORM of a procedure has no END-PERFORM.
                let inline = name != "performStatement" || !node.has_child("procedureName");
                if inline && !node.has_child("end") {
                    found.push((IMPLICIT_END, node.clone(), format!("{word} is not ended by {end}")));
                }
            }
        }
    }
    for c in node.children() {
        walk(&c, found);
    }
}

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

/// What the rules which look at the model find in it: the rule, the node and the text.
pub fn model_rules(model: &Model, settings: &Settings) -> Vec<(&'static str, Rc<Tree>, String)> {
    let mut found = Vec::new();
    fall_through(model, &mut found);
    unreferenced(model, &mut found);
    long_paragraphs(model, settings, &mut found);
    unchecked_sql(model, &mut found);
    go_to_out_of_range(model, &mut found);
    copy_replacing_clash(model, &mut found);
    found
}

/// Paragraphs with more lines than `max-lines`.
fn long_paragraphs(model: &Model, settings: &Settings, found: &mut Vec<(&'static str, Rc<Tree>, String)>) {
    let max = settings.int(PARAGRAPH, "max-lines");
    for p in &model.programs {
        for proc in p.procedures.iter().filter(|proc| !proc.is_section) {
            let (Some(start), Some(end)) = (proc.node.raw_start(), proc.node.raw_end()) else { continue };
            if start.resource() != end.resource() {
                continue;
            }
            let lines = i64::from(end.linenumber - start.linenumber + 1);
            if lines > max {
                let text = format!("paragraph {} has {lines} lines, more than max-lines {max}", proc.name);
                found.push((PARAGRAPH, proc.name_node.clone(), text));
            }
        }
    }
}

/// A paragraph which a PERFORM which can be executed runs, and from whose end control can go on to
/// what follows it ([`cobaltite_semantics::flow::Reach::falls_through`]).
fn fall_through(model: &Model, found: &mut Vec<(&'static str, Rc<Tree>, String)>) {
    for p in &model.programs {
        let flow = &p.flow;
        // As for the remarks of `check`: with gaps, the flow is not known.
        if !flow.complete || flow.entries.is_empty() {
            continue;
        }
        let reach = flow.reach();
        let mut performed = vec![false; p.procedures.len()];
        for (s, step) in flow.steps.iter().enumerate() {
            if !reach.steps[s] {
                continue;
            }
            if let StepKind::Perform { first, last } = step.kind {
                for i in first..=last.min(p.procedures.len().saturating_sub(1)) {
                    performed[i] = true;
                }
            }
        }
        for (i, proc) in p.procedures.iter().enumerate() {
            if proc.is_section || flow.declaratives.contains(&i) {
                continue;
            }
            if performed[i] && reach.falls_through.get(i).copied().unwrap_or(false) {
                found.push((FALL_THROUGH, proc.name_node.clone(), format!("paragraph {} is performed, and also falls through to the next one", proc.name)));
            }
        }
    }
}

/// An item of the program which no use of it, and no reference resolved to it or to what shares
/// its storage, names.
fn unreferenced(model: &Model, found: &mut Vec<(&'static str, Rc<Tree>, String)>) {
    // The items which something names, by the program they belong to.
    let mut direct: Vec<Vec<ItemId>> = model.programs.iter().map(|p| p.uses.iter().map(|u| u.item).collect()).collect();
    for p in &model.programs {
        for r in &p.references {
            let mut mark = |t: &cobaltite_semantics::Target| {
                if let Definition::Item(j) = t.definition {
                    if let Some(items) = direct.get_mut(t.program) {
                        items.push(j);
                    }
                }
            };
            match &r.outcome {
                Outcome::Resolved(t) => mark(t),
                Outcome::Ambiguous(all) => all.iter().for_each(mark),
                _ => {}
            }
        }
    }
    for (id, p) in model.programs.iter().enumerate() {
        // As the remarks of `check`: with gaps, a use may be missing.
        if !p.flow.complete || !p.gaps.is_empty() {
            continue;
        }
        // The items which no use or reference names, nor any of what shares their storage.
        let unused: Vec<bool> = (0..p.items.len())
            .map(|i| {
                let item = &p.items[i];
                let named = item.name.is_some() && !item.is_type() && !p.is_in_type(i) && !item.is_varying_part() && !item.incomplete && !item.after_gap;
                let section = matches!(item.section, Section::File | Section::WorkingStorage | Section::LocalStorage | Section::Linkage | Section::Communication);
                let record = &p.items[p.record_of(i)];
                let shared = item.external || item.global || record.external || record.global;
                named && section && !shared && !direct[id].iter().any(|&j| share_storage(p, j, i))
            })
            .collect();
        for (i, item) in p.items.iter().enumerate() {
            if !unused[i] || item.parent.is_some_and(|par| unused[par]) {
                continue;
            }
            let Some(node) = &item.name_node else { continue };
            found.push((UNREFERENCED, node.clone(), format!("data item {} is never referenced", item.name.as_deref().unwrap_or_default())));
        }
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

/// A GO TO which leaves the range of a PERFORM which can be running it.
fn go_to_out_of_range(model: &Model, found: &mut Vec<(&'static str, Rc<Tree>, String)>) {
    use cobaltite_semantics::flow::Case;
    let mut reported: std::collections::HashSet<usize> = std::collections::HashSet::new();
    for p in &model.programs {
        let flow = &p.flow;
        if !flow.complete || flow.entries.is_empty() {
            continue;
        }
        let reach = flow.reach();
        let ranges: Vec<(usize, usize)> = flow
            .steps
            .iter()
            .enumerate()
            .filter(|(s, step)| reach.steps[*s] && matches!(step.kind, StepKind::Perform { .. }))
            .filter_map(|(_, step)| match step.kind {
                StepKind::Perform { first, last } => Some((first, last)),
                _ => None,
            })
            .collect();
        if ranges.is_empty() {
            continue;
        }
        for (s, step) in flow.steps.iter().enumerate() {
            if !reach.steps[s] {
                continue;
            }
            let Some(g) = step.procedure else { continue };
            let StepKind::Statement(node) = &step.kind else { continue };
            let go_node = if node.is_node_named("goToStatement") {
                Some(node.clone())
            } else {
                node.children().into_iter().find(|c| c.is_node_named("goToStatement"))
            };
            let Some(go_node) = go_node else { continue };
            // The procedures GO TO goes to: Case::GoToOther is what follows a DEPENDING ON out of range.
            let targets: Vec<usize> = step
                .next
                .iter()
                .filter(|n| step.cases.iter().any(|(t, c)| t == *n && matches!(c, Case::GoTo | Case::GoToN(_) | Case::Altered)))
                .filter_map(|n| match flow.steps[*n].kind {
                    StepKind::Start(t) => Some(t),
                    _ => None,
                })
                .collect();
            for &(first, last) in &ranges {
                if first <= g && g <= last {
                    if let Some(&t) = targets.iter().find(|&&t| t < first || t > last) {
                        if reported.insert(Rc::as_ptr(&go_node) as usize) {
                            let text = format!("GO TO to {} leaves the range of PERFORM {} THRU {}", p.procedures[t].name, p.procedures[first].name, p.procedures[last].name);
                            found.push((GO_TO_OUT_OF_RANGE, go_node.clone(), text));
                        }
                    }
                }
            }
        }
    }
}

/// Names which two definitions of a program have, when at least one of them came through a
/// COPY ... REPLACING (or COPY ... RENAMING, which is the same for this).
fn copy_replacing_clash(model: &Model, found: &mut Vec<(&'static str, Rc<Tree>, String)>) {
    for p in &model.programs {
        // Where the COPY ... REPLACING statements are, from their first to their last line: the text
        // which REPLACING makes has its place there (and loses the chain of COPY statements that
        // json.rs gives).
        let mut ranges: Vec<(Option<String>, i32, i32)> = Vec::new();
        fn find(node: &Rc<Tree>, out: &mut Vec<(Option<String>, i32, i32)>) {
            if node.is_node_named("copyStatement") && node.children().iter().any(|c| c.is_node_named("replacing")) {
                if let (Some(start), Some(end)) = (node.start_position(), node.end_position()) {
                    out.push((start.resource().map(|r| r.to_string()), start.linenumber, end.linenumber));
                }
            }
            for c in node.children() {
                find(&c, out);
            }
        }
        find(&p.node, &mut ranges);
        if ranges.is_empty() {
            continue;
        }
        // Whether the name came through one of them.
        let from_replacing = |node: &Rc<Tree>| -> bool {
            let Some(pos) = node.start_position() else { return false };
            let resource = pos.resource().map(|r| r.to_string());
            ranges.iter().any(|(r, first, last)| *r == resource && (*first..=*last).contains(&pos.linenumber))
        };
        // All named definitions of the program: items, conditions, indexes, constants, files, procedures.
        let mut names: std::collections::BTreeMap<String, Vec<Rc<Tree>>> = std::collections::BTreeMap::new();
        for item in &p.items {
            if let (Some(name), Some(node)) = (&item.name, &item.name_node) {
                names.entry(name.clone()).or_default().push(node.clone());
            }
        }
        for c in &p.conditions {
            names.entry(c.name.clone()).or_default().push(c.name_node.clone());
        }
        for i in &p.indexes {
            names.entry(i.name.clone()).or_default().push(i.name_node.clone());
        }
        for c in &p.constants {
            names.entry(c.name.clone()).or_default().push(c.name_node.clone());
        }
        for f in &p.files {
            names.entry(f.name.clone()).or_default().push(f.name_node.clone());
        }
        for proc in &p.procedures {
            names.entry(proc.name.clone()).or_default().push(proc.name_node.clone());
        }
        for (name, nodes) in names {
            if nodes.len() < 2 {
                continue;
            }
            // The first which comes through one of the COPY ... REPLACING statements.
            if let Some(node) = nodes.iter().find(|n| from_replacing(n)) {
                found.push((COPY_REPLACING_CLASH, node.clone(), format!("{name} is defined more than once after COPY ... REPLACING")));
            }
        }
    }
}
