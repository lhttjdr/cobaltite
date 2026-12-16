//! What the options of Pro*COBOL ask of a program: where its host variables are declared.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_rules::oracle::OracleOptions;

use crate::{Definition, ItemId, Model, Outcome, Program};

/// The items of the program which are in a Declare Section: after `EXEC SQL BEGIN DECLARE
/// SECTION` and before `END DECLARE SECTION`, with the items in them.
pub fn in_declare_section(p: &Program) -> HashSet<ItemId> {
    let entries: HashMap<*const Tree, ItemId> =
        p.items.iter().enumerate().filter(|(_, i)| !i.is_varying_part()).map(|(id, i)| (Rc::as_ptr(&i.node), id)).collect();
    let mut found = HashSet::new();
    let mut inside = false;
    let mut stack = vec![p.node.clone()];
    while let Some(node) = stack.pop() {
        if node.is_node_named("declareSectionStatement") {
            inside = node.start_token().is_some_and(|t| t.text().eq_ignore_ascii_case("BEGIN"));
            continue;
        }
        if inside {
            if let Some(&id) = entries.get(&Rc::as_ptr(&node)) {
                found.insert(id);
            }
        }
        stack.extend(node.children().into_iter().rev());
    }
    // The items in those, and NAME-LEN and NAME-ARR of PIC X VARYING.
    for id in 0..p.items.len() {
        if !found.contains(&id) && std::iter::successors(p.items[id].parent, |&i| p.items[i].parent).any(|i| found.contains(&i)) {
            found.insert(id);
        }
    }
    found
}

/// With DECLARE_SECTION=YES, Pro*COBOL takes only items declared in a Declare Section as host
/// variables (Pro*COBOL Programmer's Guide 10.2, 2-15): the program is refused where it uses
/// another one in an SQL statement.
pub(crate) fn check_declare_sections(model: &mut Model, options: &OracleOptions) {
    if !options.declare_section {
        return;
    }
    let declared: Vec<HashSet<ItemId>> = model.programs.iter().map(in_declare_section).collect();
    for p in &mut model.programs {
        let mut wrong = Vec::new();
        for r in &p.references {
            let Outcome::Resolved(t) = &r.outcome else { continue };
            let Definition::Item(item) = t.definition else { continue };
            if r.node.ancestor("execSQLStatement").is_some() && !declared[t.program].contains(&item) {
                wrong.push((r.node.clone(), r.name.clone()));
            }
        }
        for (node, name) in wrong {
            let why = format!(
                "not supported: the host variable {name}, which is not declared in a Declare Section, while DECLARE_SECTION=YES \
                 (Pro*COBOL Programmer's Guide 10.2, 2-15)"
            );
            p.refused.push((node, why));
        }
        // "If DECLARE_SECTION=TRUE then you must have a Declare Section and you must place
        // EXEC SQL VAR statements in the Declare Section" (Pro*COBOL Programmer's Guide 10.2, 4-34).
        let mut inside = false;
        let mut stack = vec![p.node.clone()];
        while let Some(node) = stack.pop() {
            if node.is_node_named("declareSectionStatement") {
                inside = node.start_token().is_some_and(|t| t.text().eq_ignore_ascii_case("BEGIN"));
                continue;
            }
            if node.is_node_named("execSQLStatement") && !inside {
                if let Some(v) = crate::syntax::first_below(&node, "varStatement") {
                    let text = crate::syntax::text_of(&v);
                    let why = format!(
                        "not supported: {text}, as with DECLARE_SECTION=YES EXEC SQL VAR has to be in a Declare Section \
                         (Pro*COBOL Programmer's Guide 10.2, 4-34)"
                    );
                    p.refused.push((node.clone(), why));
                }
            }
            stack.extend(node.children().into_iter().rev());
        }
    }
}

/// The paragraphs which each SQL statement can go to after it because of a WHENEVER, by the
/// pointer of the statement, with whether it performs them (DO PERFORM). Pro*COBOL's WHENEVER
/// holds to the end of the source file, across program units (Pro*COBOL Programmer's Guide
/// 10.2, 8-15, E-69).
pub(crate) fn whenevers(tree: &Rc<Tree>) -> HashMap<*const Tree, Vec<(String, bool)>> {
    fn walk(node: &Rc<Tree>, now: &mut HashMap<String, Option<(String, bool)>>, out: &mut HashMap<*const Tree, Vec<(String, bool)>>) {
        for c in node.children() {
            if c.is_node_named("execSQLStatement") {
                let text = crate::syntax::text_of(&c).to_uppercase();
                let words: Vec<&str> = text.split(|c: char| c.is_whitespace() || c == ':').filter(|w| !w.is_empty()).collect();
                match words.get(2..).unwrap_or_default() {
                    ["WHENEVER", rest @ ..] => {
                        let is_action = |w: &&&str| matches!(**w, "GO" | "GOTO" | "CONTINUE" | "STOP" | "DO");
                        let condition = rest.iter().take_while(|w| !is_action(w)).copied().collect::<Vec<_>>().join(" ");
                        // NOTFOUND of Pro*COBOL (G E-68).
                        let condition = if condition == "NOTFOUND" { "NOT FOUND".to_string() } else { condition };
                        let action = rest.iter().find(is_action).copied();
                        let performs = action == Some("DO") && rest.contains(&"PERFORM");
                        // STOP and DO CALL go to no paragraph.
                        let label = c
                            .descendant(&["sqlStatement", "wheneverStatement"])
                            .and_then(|w| w.child_named("hostLabel"))
                            .map(|l| crate::syntax::text_of(&l).trim().to_uppercase());
                        let value = if matches!(action, Some("GO" | "GOTO")) || performs { label.map(|l| (l, performs)) } else { None };
                        now.insert(condition, value);
                    }
                    _ => {
                        let targets: Vec<(String, bool)> = now.values().flatten().cloned().collect();
                        out.insert(Rc::as_ptr(&c), targets);
                    }
                }
                continue;
            }
            walk(&c, now, out);
        }
    }
    let mut out = HashMap::new();
    walk(tree, &mut HashMap::new(), &mut out);
    out
}
