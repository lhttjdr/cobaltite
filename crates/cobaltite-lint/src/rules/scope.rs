//! Statements with a scope terminator, ended without it (group `lint.scope`).

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_semantics::Model;

use crate::Settings;

/// `IF`, `EVALUATE`, `READ` and the other statements which the standard of 1985 gives a scope
/// terminator, ended without it (by a period, or the end of the statement around it). Style.
pub const IMPLICIT_END: &str = "lint.scope.implicit-end";

/// A program which contains or is contained in another source unit, or precedes another source
/// unit, without its `END PROGRAM` marker. Micro Focus Language Reference (HRLHLHPDF102 of
/// Enterprise Developer 10.0), "End markers", syntax rules: a source unit which contains other
/// source units, is contained in other source units, or precedes other source units, must have an
/// end marker.
pub const MISSING_END_PROGRAM: &str = "lint.scope.missing-end-program";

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

/// What the rules of this group find in the tree.
pub(super) fn find(tree: &Rc<Tree>, _settings: &Settings, found: &mut Vec<(&'static str, Rc<Tree>, String)>) {
    fn walk(node: &Rc<Tree>, found: &mut Vec<(&'static str, Rc<Tree>, String)>) {
        let name = node.name().unwrap_or_default();
        // The statements inside SQL are SQL, not COBOL: their names repeat those of COBOL.
        if name == "sqlStatement" {
            return;
        }
        if let Some(&(_, word, end)) = TERMINATORS.iter().find(|&&(n, _, _)| n == name) {
            // A PERFORM of a procedure has no END-PERFORM.
            let inline = name != "performStatement" || !node.has_child("procedureName");
            if inline && !node.has_child("end") {
                found.push((IMPLICIT_END, node.clone(), format!("{word} is not ended by {end}")));
            }
        }
        for c in node.children() {
            walk(&c, found);
        }
    }
    walk(tree, found);
}

/// Whether a program definition has its `END PROGRAM` marker: the words in its own tokens, not
/// those of the programs in it.
fn has_end_program(definition: &Rc<Tree>) -> bool {
    let words: Vec<String> =
        definition.child_tokens().iter().map(|t| t.text().trim().to_uppercase()).filter(|t| !t.is_empty()).collect();
    words.windows(2).any(|w| w[0] == "END" && w[1] == "PROGRAM")
}

/// Programs which need an `END PROGRAM` marker and have none.
fn missing_end_program(model: &Model, found: &mut Vec<(&'static str, Rc<Tree>, String)>) {
    for (id, p) in model.programs.iter().enumerate() {
        // Functions, classes and methods have end markers of their own.
        let definition = match p.node.child_named("programDefinition") {
            Some(d) => d,
            None if p.node.is_node_named("programDefinition") => p.node.clone(),
            None => continue,
        };
        let nested = p.parent.is_some();
        let contains = model.programs.iter().any(|q| q.parent == Some(id));
        let precedes = model.programs.iter().enumerate().any(|(j, q)| j > id && q.parent == p.parent);
        if !(nested || contains || precedes) || has_end_program(&definition) {
            continue;
        }
        found.push((MISSING_END_PROGRAM, p.node.clone(), format!("program {} has no END PROGRAM", p.name)));
    }
}

/// What the rules of this group find in the model.
pub(super) fn model_rules(model: &Model, _settings: &Settings, found: &mut Vec<(&'static str, Rc<Tree>, String)>) {
    missing_end_program(model, found);
}
