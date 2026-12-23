//! [MF] The restrictions of the XML preprocessor, PREPROCESS(PREXML), on a source with the XML syntax of
//! Micro Focus ("XML Preprocessor Restrictions", HRLHLHXMLS16 of Enterprise Developer 2.1 to 11.0 and Visual
//! COBOL 3.0 to 11.0; the same three rules in every version):
//!
//! - A level 78 used in an XD is described in that XD; a level 78 of an XD is used only in that XD and in the
//!   procedure division, not in another section of the data division.
//! - READ and WRITE have no AT END or INVALID KEY phrase for an XML file; the program uses the status of the
//!   file instead. That files of other organizations keep these phrases is a reading of "Use the XML FILE status
//!   variable instead", not words of the page. The page does not name NOT AT END or NOT INVALID KEY, so what they
//!   do is not told: they are refused.
//! - Names beginning `PREXML--` are kept for the preprocessor.
//!
//! A program uses the preprocessor when PREPROCESS(PREXML) is set for it, or when its source has an XD or
//! `ORGANIZATION IS XML`, which only PREXML gives
//! (BKDIDIXMLOS002): without it strict mode reports the syntax.

use std::collections::HashMap;
use std::rc::Rc;

use cobaltite_core::trees::Tree;

use crate::syntax::{all_below, first_below, is_word, says};
use crate::{ids, Certainty, Constant, Definition, Model, Outcome, Program};

const PAGE: &str = "HRLHLHXMLS16";

pub(crate) fn check(model: &mut Model, tree: &Rc<Tree>) {
    let has_xml = uses_xml(tree);
    if !has_xml && !model.programs.iter().any(|p| p.settings.prexml) {
        return;
    }
    let mut scopes = HashMap::new();
    xd_scopes(tree, &mut None, &mut scopes);
    for id in 0..model.programs.len() {
        if !has_xml && !model.programs[id].settings.prexml {
            continue;
        }
        let issues = constants(model, id, &scopes);
        let statements = xml_statements(model, id);
        let p = &mut model.programs[id];
        for (node, text) in issues {
            p.issue(Certainty::Sure, ids::DATA_XD_CONSTANT, &node, text);
        }
        phrases(p, statements);
        names(p);
    }
}

/// Whether the source has the XML syntax.
fn uses_xml(tree: &Rc<Tree>) -> bool {
    first_below(tree, "xdFileDescriptionEntry").is_some() || all_below(tree, "organizationClause").iter().any(|c| says(c, "XML"))
}

/// The entries of the data division (by their node) which are in an XD, with the node of that XD. The
/// entries of an XD follow it, up to the next file description or section.
fn xd_scopes(node: &Rc<Tree>, xd: &mut Option<*const Tree>, scopes: &mut HashMap<*const Tree, *const Tree>) {
    for c in node.children() {
        match c.name().unwrap_or_default() {
            "xdFileDescriptionEntry" => *xd = Some(Rc::as_ptr(&c)),
            "fdFileDescriptionEntry" | "sdFileDescriptionEntry" => *xd = None,
            name if name.ends_with("Section") || name.ends_with("Division") => {
                *xd = None;
                xd_scopes(&c, xd, scopes);
                *xd = None;
            }
            "dataDescriptionEntry" | "constantEntry" => {
                if let Some(x) = *xd {
                    scopes.insert(Rc::as_ptr(&c), x);
                }
            }
            _ => xd_scopes(&c, xd, scopes),
        }
    }
}

/// The entry of the data division which a name is in, and whether it is in the data division at all.
fn data_entry(node: &Rc<Tree>) -> Option<Rc<Tree>> {
    let mut entry = None;
    let mut up = Some(node.clone());
    while let Some(n) = up {
        match n.name().unwrap_or_default() {
            "dataDescriptionEntry" | "constantEntry" if entry.is_none() => entry = Some(n.clone()),
            "dataDivision" => return entry,
            "procedureDivision" | "environmentDivision" => return None,
            _ => {}
        }
        up = n.parent();
    }
    None
}

/// The uses of level 78 items in the data division which are outside the scope that HRLHLHXMLS16 gives them: as
/// names in clauses, and in the values of other level 78 items.
fn constants(model: &Model, id: usize, scopes: &HashMap<*const Tree, *const Tree>) -> Vec<(Rc<Tree>, String)> {
    let mut issues = Vec::new();
    let mut take = |node: &Rc<Tree>, entry: &Rc<Tree>, constant: &Constant| {
        if constant.by_directive {
            return;
        }
        let used_in = scopes.get(&Rc::as_ptr(entry));
        let described_in = scopes.get(&Rc::as_ptr(&constant.node));
        if used_in == described_in {
            return;
        }
        let text = match used_in {
            Some(_) => format!("the level 78 {} is used in an XD, so it has to be described in that XD ({PAGE})", constant.name),
            None => format!("the level 78 {} of an XD is only for that XD and the procedure division, not for another section of the data division ({PAGE})", constant.name),
        };
        issues.push((node.clone(), text));
    };
    let p = &model.programs[id];
    for r in &p.references {
        let Outcome::Resolved(t) = &r.outcome else { continue };
        let Definition::Constant(c) = t.definition else { continue };
        let Some(constant) = model.programs.get(t.program).and_then(|p| p.constants.get(c)) else { continue };
        let Some(entry) = data_entry(&r.node) else { continue };
        take(&r.node, &entry, constant);
    }
    // The resolver does not go into level 78 entries: their values name others of the program (the model works out
    // the value with earlier ones, `crate::build`), or GLOBAL ones of a program which contains it.
    for (i, c) in p.constants.iter().enumerate().filter(|(_, c)| !c.by_directive) {
        for word in value_words(&c.node) {
            let name = word.text().to_uppercase();
            // As in clauses, where the resolver takes a level 78 described further on too.
            let own = p.constants[..i].iter().rev().find(|e| e.name == name).or_else(|| p.constants[i + 1..].iter().find(|e| e.name == name));
            let outer = || {
                let mut up = p.parent;
                while let Some(o) = up {
                    if let Some(e) = model.programs[o].constants.iter().rev().find(|e| e.name == name && e.global) {
                        return Some(e);
                    }
                    up = model.programs[o].parent;
                }
                None
            };
            if let Some(constant) = own.or_else(outer) {
                take(&word, &c.node, constant);
            }
        }
    }
    issues
}

/// The words in the value of a level 78 entry, but for those in literals.
fn value_words(entry: &Rc<Tree>) -> Vec<Rc<Tree>> {
    fn walk(node: &Rc<Tree>, out: &mut Vec<Rc<Tree>>) {
        for c in node.children() {
            if c.is_token() {
                if !c.is_water() && is_word(c.text().trim()) {
                    out.push(c);
                }
            } else if !(c.is_node_named("entryName") || c.is_node_named("levelNumber") || c.is_node_named("literal")) {
                walk(&c, out);
            }
        }
    }
    let mut out = Vec::new();
    walk(entry, &mut out);
    out
}

/// Whether a file is one of the XML syntax: described by an XD, or `ORGANIZATION IS XML`.
fn is_xml_file(p: &Program, f: usize) -> bool {
    let file = &p.files[f];
    file.description.as_ref().is_some_and(|d| d.is_node_named("xdFileDescriptionEntry"))
        || file.select.as_ref().and_then(|s| first_below(s, "organizationClause")).is_some_and(|c| says(&c, "XML"))
}

/// A phrase of the statement itself, not of a statement in one of its phrases.
fn phrase(node: &Rc<Tree>, name: &str) -> Option<Rc<Tree>> {
    node.children().into_iter().find_map(|c| {
        if c.is_node_named(name) {
            Some(c)
        } else if c.name().is_some_and(|n| n.ends_with("Statement") || n.ends_with("Statements")) {
            None
        } else {
            phrase(&c, name)
        }
    })
}

/// The READ and WRITE statements of a program for an XML file: the file of a READ, or the record of a WRITE,
/// in this program or, as GLOBAL, in one which contains it.
fn xml_statements(model: &Model, id: usize) -> Vec<(Rc<Tree>, &'static str)> {
    let mut found = Vec::new();
    for r in &model.programs[id].references {
        let Outcome::Resolved(t) = &r.outcome else { continue };
        let Some(owner) = model.programs.get(t.program) else { continue };
        let file = match t.definition {
            Definition::File(f) => Some(f),
            Definition::Item(i) => owner.items.get(i).and_then(|i| i.file),
            _ => None,
        };
        if !file.is_some_and(|f| is_xml_file(owner, f)) {
            continue;
        }
        // Up from the name to its statement, through the operand of the verb.
        let (mut operand, mut up) = (false, Some(r.node.clone()));
        while let Some(n) = up {
            if n.is_node_named("fileName") || n.is_node_named("recordName") {
                operand = true;
            } else if n.name().is_some_and(|name| name.ends_with("Statement")) {
                let verb = match n.name() {
                    Some("readStatement") => "READ",
                    Some("writeStatement") => "WRITE",
                    _ => break,
                };
                if operand && !found.iter().any(|(s, _): &(Rc<Tree>, &str)| Rc::ptr_eq(s, &n)) {
                    found.push((n, verb));
                }
                break;
            }
            up = n.parent();
        }
    }
    found
}

/// AT END and INVALID KEY of READ and WRITE for an XML file.
fn phrases(p: &mut Program, statements: Vec<(Rc<Tree>, &'static str)>) {
    for (statement, verb) in statements {
        for (name, words) in [("atEnd", "AT END"), ("invalidKey", "INVALID KEY")] {
            if let Some(at) = phrase(&statement, name) {
                let text = format!("{verb} of an XML file has no {words} phrase: the status of the file tells how it ended ({PAGE})");
                p.issue(Certainty::Sure, ids::FILES_XML_PHRASE, &at, text);
            }
        }
        for (name, words) in [("notAtEnd", "NOT AT END"), ("notInvalidKey", "NOT INVALID KEY")] {
            if let Some(at) = phrase(&statement, name) {
                let why = format!("not supported: {words} in a {verb} of an XML file, as the page of its restrictions takes away AT END and INVALID KEY and does not tell what {words} does ({PAGE})");
                p.refused.push((at, why));
            }
        }
    }
}

/// The names of the data division which begin `PREXML--`.
fn names(p: &mut Program) {
    let items = p.items.iter().filter(|i| i.copy_of.is_none()).filter_map(|i| Some((i.name.as_deref()?, i.name_node.clone()?)));
    let conditions = p.conditions.iter().map(|c| (c.name.as_str(), c.name_node.clone()));
    let indexes = p.indexes.iter().map(|i| (i.name.as_str(), i.name_node.clone()));
    let constants = p.constants.iter().filter(|c| !c.by_directive).map(|c| (c.name.as_str(), c.name_node.clone()));
    let kept: Vec<(String, Rc<Tree>)> = items
        .chain(conditions)
        .chain(indexes)
        .chain(constants)
        .filter(|(name, _)| name.to_ascii_uppercase().starts_with("PREXML--"))
        .map(|(name, node)| (name.to_string(), node))
        .collect();
    for (name, node) in kept {
        p.issue(Certainty::Sure, ids::NAMES_PREXML, &node, format!("{name}: names beginning PREXML-- are kept for the XML preprocessor ({PAGE})"));
    }
}
