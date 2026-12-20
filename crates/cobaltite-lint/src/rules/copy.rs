//! COPY ... REPLACING (group `lint.copy`).

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_semantics::Model;

use crate::Settings;

/// A name which COPY ... REPLACING makes the same as another name of the program. Style.
pub const COPY_REPLACING_CLASH: &str = "lint.copy.replacing-clash";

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

/// What the rules of this group find in the model.
pub(super) fn model_rules(model: &Model, _settings: &Settings, found: &mut Vec<(&'static str, Rc<Tree>, String)>) {
    copy_replacing_clash(model, found);
}
