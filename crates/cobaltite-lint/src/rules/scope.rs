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
        definition.child_tokens().iter().filter(|t| super::is_code(t)).map(|t| t.text().trim().to_uppercase()).filter(|t| !t.is_empty()).collect();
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

/// `EXIT PROGRAM` in a main program: in a program which was not called it does nothing, and
/// execution goes on with the next statement. ISO/IEC FCD 1989:2001 (COBOL 2002), EXIT PROGRAM:
/// in a program which was not called, no action is taken; style: it looks like the end of the
/// program, but is not.
pub const EXIT_PROGRAM_MAIN: &str = "lint.scope.exit-program-main";

/// A main program with no `STOP RUN` and no `GOBACK`: it ends by reaching the end of its
/// procedure division. Style: make the end of the program explicit.
pub const MAIN_NO_STOP_RUN: &str = "lint.scope.main-no-stop-run";

/// Whether a node is a source unit of its own: a nested program, function, class or method.
fn is_unit(node: &Rc<Tree>) -> bool {
    const UNITS: [&str; 9] = [
        "sourceUnit",
        "factoryDefinition",
        "classObjectDefinition",
        "instanceDefinition",
        "methodDefinition",
        "iteratorDefinition",
        "propertyDefinition",
        "operatorDefinition",
        cobaltite_semantics::class_body::INITIALIZATION,
    ];
    UNITS.iter().any(|u| node.is_node_named(u))
}

/// The nodes below `root`, without those in the source units nested in it.
fn own_nodes(root: &Rc<Tree>) -> Vec<Rc<Tree>> {
    fn walk(node: &Rc<Tree>, out: &mut Vec<Rc<Tree>>) {
        for c in node.children() {
            if is_unit(&c) {
                continue;
            }
            out.push(c.clone());
            walk(&c, out);
        }
    }
    let mut out = Vec::new();
    walk(root, &mut out);
    out
}

/// The `programDefinition` of a main program, if it is one: not a function, class or method.
fn main_program(p: &cobaltite_semantics::Program) -> Option<Rc<Tree>> {
    if p.parent.is_some() || p.is_object {
        return None;
    }
    if p.node.is_node_named("programDefinition") {
        return Some(p.node.clone());
    }
    p.node.child_named("programDefinition")
}

fn words(node: &Rc<Tree>) -> Vec<String> {
    node.tokens().iter().filter(|t| super::is_code(t)).map(|t| t.text().trim().to_uppercase()).filter(|t| !t.is_empty()).collect()
}

/// Whether a program looks like a subprogram: another program calls it, or it has a `LINKAGE
/// SECTION` or parameters in the header of its procedure division. Which of the programs of a
/// run unit is the main one is not told by a file alone.
fn subprogram_like(model: &Model, p: &cobaltite_semantics::Program) -> bool {
    let name = p.name.to_uppercase();
    let called = model.programs.iter().any(|q| {
        q.calls.iter().any(|c| c.to.iter().chain(c.candidates.iter()).any(|n| n.eq_ignore_ascii_case(&name)))
    });
    if called {
        return true;
    }
    let own = own_nodes(&p.node);
    if own.iter().any(|n| n.is_node_named("linkageSection")) {
        return true;
    }
    if let Some(division) = own.iter().find(|n| n.is_node_named("procedureDivision")) {
        if division.has_child("using") || division.has_child("returning") {
            return true;
        }
        if let Some(header) = division.child_named("header") {
            if header.has_child("using") || header.has_child("returning") {
                return true;
            }
        }
    }
    false
}

/// Whether a node is `STOP RUN` or `STOP ERROR`.
fn is_stop_run(node: &Rc<Tree>) -> bool {
    node.is_node_named("stopStatement") && (node.has_child("endpoint") || words(node).get(1).is_some_and(|w| w == "RUN" || w == "ERROR"))
}

/// Whether a node is `EXIT PROGRAM`.
fn is_exit_program(node: &Rc<Tree>) -> bool {
    node.is_node_named("exitStatement")
        && node.child_named("endpoint").is_some_and(|e| {
            let w = words(&e);
            w.len() == 1 && w[0] == "PROGRAM"
        })
}

/// `EXIT PROGRAM` in a main program: one with `STOP RUN`, which a subprogram does not have.
fn exit_program_main(model: &Model, found: &mut Vec<(&'static str, Rc<Tree>, String)>) {
    for p in &model.programs {
        if main_program(p).is_none() || subprogram_like(model, p) {
            continue;
        }
        let own = own_nodes(&p.node);
        if !own.iter().any(is_stop_run) {
            continue;
        }
        for node in &own {
            if is_exit_program(node) {
                found.push((EXIT_PROGRAM_MAIN, node.clone(), format!("EXIT PROGRAM in main program {} does nothing: execution goes on", p.name)));
            }
        }
    }
}

/// A main program which has neither `STOP RUN` nor `GOBACK`. Programs with CICS commands are left
/// out: they end with `EXEC CICS RETURN`. Subprograms are left out too, and programs with `EXIT
/// PROGRAM`, which are likely to be called from elsewhere.
fn main_no_stop_run(model: &Model, found: &mut Vec<(&'static str, Rc<Tree>, String)>) {
    for p in &model.programs {
        let Some(definition) = main_program(p) else { continue };
        if subprogram_like(model, p) {
            continue;
        }
        let own = own_nodes(&p.node);
        if own.iter().any(|n| n.is_node_named("execCICSStatement") || is_exit_program(n)) {
            continue;
        }
        let Some(division) = own.iter().find(|n| n.is_node_named("procedureDivision")).cloned() else { continue };
        let in_division = own_nodes(&division);
        if !in_division.iter().any(|n| n.is_node_named("statement")) {
            continue;
        }
        let ends = in_division.iter().any(|n| n.is_node_named("gobackStatement") || is_stop_run(n));
        if !ends {
            found.push((MAIN_NO_STOP_RUN, definition, format!("main program {} has no STOP RUN and no GOBACK", p.name)));
        }
    }
}

/// What the rules of this group find in the model.
pub(super) fn model_rules(model: &Model, _settings: &Settings, found: &mut Vec<(&'static str, Rc<Tree>, String)>) {
    missing_end_program(model, found);
    exit_program_main(model, found);
    main_no_stop_run(model, found);
}
