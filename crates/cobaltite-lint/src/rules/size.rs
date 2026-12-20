//! Size of statements and paragraphs (group `lint.size`).

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_semantics::Model;

use crate::Settings;

/// A statement nested deeper than `max-depth` statements one in another (`IF`, `EVALUATE`, inline
/// `PERFORM` and `SEARCH`). Style.
pub const NESTING: &str = "lint.size.nesting";

/// A paragraph with more lines than `max-lines`, from its header to its end. Style.
pub const PARAGRAPH: &str = "lint.size.paragraph";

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

/// What the rules of this group find in the tree.
pub(super) fn find(tree: &Rc<Tree>, settings: &Settings, found: &mut Vec<(&'static str, Rc<Tree>, String)>) {
    nesting(tree, settings, found);
}

/// What the rules of this group find in the model.
pub(super) fn model_rules(model: &Model, settings: &Settings, found: &mut Vec<(&'static str, Rc<Tree>, String)>) {
    long_paragraphs(model, settings, found);
}
