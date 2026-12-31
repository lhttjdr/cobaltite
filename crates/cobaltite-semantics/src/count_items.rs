//! [MF] Where the item of OCCURS DEPENDING ON stands (HRLHLHPDF40F of Enterprise Developer 2.1, umc1742952254256 of Visual COBOL
//! 12.0):
//! - it "must not occupy a character position within the range" from the first position of its table to the last of the record;
//! - it "must have a fixed location, and must not follow an item that contains an OCCURS DEPENDING ON clause" (general rule 3).
//!
//! With NOODOSLIDE the places after a table stay, so `run` goes on and this is a warning. With ODOSLIDE they move with the count, and
//! the program is refused.

use std::rc::Rc;

use cobaltite_core::trees::Tree;

use crate::syntax::own_name;
use crate::{ids, Certainty, Definition, ItemId, Model, Outcome, Program, ProgramId, Target};

const PAGE: &str = "HRLHLHPDF40F";

pub(crate) fn check(model: &mut Model) {
    for id in 0..model.programs.len() {
        let p = &model.programs[id];
        let certainty = match p.settings.rules.refuses_count_after_table() {
            Some(true) => Certainty::Sure,
            Some(false) => Certainty::Unsure,
            None => continue,
        };
        // A copy of what is in a TYPEDEF is told where it is written.
        let tables = (0..p.items.len()).filter(|&i| p.items[i].copy_of.is_none() && p.items[i].occurs.is_some_and(|o| o.variable));
        let found: Vec<(Rc<Tree>, String)> = tables.filter_map(|table| problem(model, id, table)).collect();
        for (node, text) in found {
            model.programs[id].issue(certainty, ids::LAYOUT_COUNT_ITEM, &node, text);
        }
    }
}

/// What is wrong with the place of the count item of `table`, and the name after DEPENDING ON.
fn problem(model: &Model, id: ProgramId, table: ItemId) -> Option<(Rc<Tree>, String)> {
    let p = &model.programs[id];
    let on = p.items[table].node.descendant(&["occursClause", "dependingOn", "qualifiedDataName"])?;
    let Target { program, definition: Definition::Item(count) } = resolved(p, &on)? else { return None };
    let owner = &model.programs[program];
    let name = |p: &Program, i: ItemId| p.items[i].name.clone().unwrap_or_else(|| "FILLER".into());
    if program == id && is_in_range(p, count, table) {
        let (count, table) = (name(p, count), name(p, table));
        return Some((on, format!("{count}, the number of occurrences of {table}, must not be between the start of {table} and the end of its record ({PAGE}, data-name-1 of OCCURS)")));
    }
    let before = variable_before(owner, count)?;
    let (count, before) = (name(owner, count), name(owner, before));
    Some((on, format!("{count}, a number of occurrences, must not follow {before}, which has an OCCURS DEPENDING ON itself ({PAGE}, general rule 3)")))
}

/// What the name in `on` stands for.
fn resolved(p: &Program, on: &Rc<Tree>) -> Option<Target> {
    // The groups which qualify it have references of their own.
    let name = own_name(on)?;
    p.references.iter().find(|r| Rc::ptr_eq(&r.node, &name)).and_then(|r| match r.outcome {
        Outcome::Resolved(target) => Some(target),
        _ => None,
    })
}

/// What an item redefines at last, or itself.
fn base(p: &Program, item: ItemId) -> ItemId {
    std::iter::successors(Some(item), |&i| p.items[i].redefines).last().unwrap_or(item)
}

/// Whether `count` has a byte from the first one of `table` on, in the same record or one which redefines it.
fn is_in_range(p: &Program, count: ItemId, table: ItemId) -> bool {
    let is_same_record = base(p, p.record_of(count)) == base(p, p.record_of(table));
    let (Some(own), Some(of_table)) = (p.items[count].layout, p.items[table].layout) else { return false };
    is_same_record && own.offset + own.size > of_table.offset
}

/// The last variable table which comes before an item in its record, without what the item or a group around it redefines.
fn variable_before(p: &Program, item: ItemId) -> Option<ItemId> {
    let mut at = item;
    while let Some(parent) = p.items[at].parent {
        // Not those which redefine the same item, as they are at its place.
        let siblings: Vec<ItemId> = p.items[parent].children.iter().copied().take_while(|&c| c != at).filter(|&c| base(p, c) != base(p, at)).collect();
        if let Some(table) = siblings.into_iter().rev().find_map(|c| variable_in(p, c)) {
            return Some(table);
        }
        at = parent;
    }
    None
}

fn variable_in(p: &Program, item: ItemId) -> Option<ItemId> {
    let of = &p.items[item];
    if of.occurs.is_some_and(|o| o.variable) { Some(item) } else { of.children.iter().find_map(|&c| variable_in(p, c)) }
}
