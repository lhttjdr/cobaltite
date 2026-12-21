//! Numeric literals of the procedure division (group `lint.style`).

use std::rc::Rc;

use cobaltite_core::trees::Tree;

use crate::Settings;

/// A numeric literal in the procedure division other than 0 and 1, or the numbers `allowed` says. Style.
pub const MAGIC_NUMBER: &str = "lint.style.magic-number";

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


/// An `EVALUATE` with no `WHEN OTHER`. When none of its `WHEN`s matches, no statement of it runs and
/// control goes on after `END-EVALUATE`. Style: a branch for the values which were not thought of.
pub const EVALUATE_NO_OTHER: &str = "lint.style.evaluate-no-other";

/// `EVALUATE` statements without `WHEN OTHER`, not those in SQL or CICS.
fn evaluate_no_other(node: &Rc<Tree>, found: &mut Vec<(&'static str, Rc<Tree>, String)>) {
    match node.name().unwrap_or_default() {
        "sqlStatement" | "execSQLStatement" | "execCICSStatement" => return,
        "evaluateStatement" if !node.has_child("whenOther") => {
            found.push((EVALUATE_NO_OTHER, node.clone(), "EVALUATE has no WHEN OTHER".into()));
        }
        _ => {}
    }
    for c in node.children() {
        evaluate_no_other(&c, found);
    }
}

/// What the rules of this group find in the tree.
pub(super) fn find(tree: &Rc<Tree>, settings: &Settings, found: &mut Vec<(&'static str, Rc<Tree>, String)>) {
    magic_numbers(tree, settings, found);
    evaluate_no_other(tree, found);
}
