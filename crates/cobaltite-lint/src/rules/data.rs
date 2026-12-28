//! Data items (group `lint.data`).

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_semantics::{share_storage, Definition, ItemId, Model, Outcome, Section};

use crate::Settings;

/// A data item which no statement, and no other item, refers to. Style. Items of a TYPEDEF, FILLER,
/// EXTERNAL and GLOBAL items, and items of program which has gaps in it, are not reported.
pub const UNREFERENCED: &str = "lint.data.unreferenced";

/// An item of the program which no use of it, and no reference resolved to it or to what shares
/// its storage, names.
fn unreferenced(model: &Model, found: &mut Vec<(&'static str, Rc<Tree>, String)>) {
    // The items which something names, by the program they belong to. A READ gives the records of its file a value, but
    // does not refer to them.
    let mut direct: Vec<Vec<ItemId>> = model.programs.iter().map(|p| p.uses.iter().filter(|u| !u.may_keep).map(|u| u.item).collect()).collect();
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

/// What the rules of this group find in the model.
pub(super) fn model_rules(model: &Model, _settings: &Settings, found: &mut Vec<(&'static str, Rc<Tree>, String)>) {
    unreferenced(model, found);
}
