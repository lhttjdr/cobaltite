//! The items of OCCURS DEPENDING ON in the data flow. The occurrences of the table which an operation takes are those of the item "at
//! the start of the operation" (HRLHLHPDF40F), so a statement which uses a group with the table reads the item too, without naming it.
//! `check` and `lint` do not look at such implicit uses.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use cobaltite_core::data::Access;
use cobaltite_core::trees::Tree;

use crate::flow::StepId;
use crate::uses::{path, Use};
use crate::*;

/// An item of DEPENDING ON: that of which table, in which program, and its name in the clause.
struct Counter {
    program: ProgramId,
    table: ItemId,
    target: Target,
    item: ItemId,
    node: Rc<Tree>,
}

fn counters(model: &Model) -> Vec<Counter> {
    let mut out = Vec::new();
    for (program, p) in model.programs.iter().enumerate() {
        let mut tables: HashMap<*const Tree, Vec<ItemId>> = HashMap::new();
        for (i, item) in p.items.iter().enumerate().filter(|(_, i)| i.occurs.is_some_and(|o| o.variable)) {
            tables.entry(Rc::as_ptr(&item.node)).or_default().push(i);
        }
        if tables.is_empty() {
            continue;
        }
        for r in model.programs.iter().flat_map(|q| &q.references) {
            let Outcome::Resolved(t) = r.outcome else { continue };
            let Definition::Item(counter) = t.definition else { continue };
            if r.node.ancestor("dependingOn").is_none() || r.node.ancestor("occursClause").is_none() || r.node.ancestor("qualifier").is_some() {
                continue;
            }
            let entry = std::iter::successors(r.node.parent(), |n| n.parent()).find_map(|n| tables.get(&Rc::as_ptr(&n)));
            for &table in entry.into_iter().flatten() {
                // The table in a copy of the record has the item there, if that was copied as well.
                let record = p.record_of(table);
                let copy = (0..p.items.len()).find(|&i| p.items[table].copy_of.is_some() && p.items[i].copy_of == Some((t.program, counter)) && p.record_of(i) == record);
                let (owner, item) = copy.map_or((t.program, counter), |i| (program, i));
                out.push(Counter { program, table, target: Target { program: owner, definition: Definition::Item(item) }, item, node: r.node.clone() });
            }
        }
    }
    out
}

/// Whether the item is in the group, or is it.
fn is_in(p: &Program, item: ItemId, group: ItemId) -> bool {
    std::iter::successors(Some(item), |&i| p.items[i].parent).any(|i| i == group)
}

/// The groups with a table whose item of DEPENDING ON is outside of the group, by the program and the group, with these tables. A
/// statement which gives such a group a value leaves the occurrences which the item does not count; with the item in the group
/// "the maximum length of the group is used" (HRLHLHPDF40F).
pub fn counted_from_outside(model: &Model) -> HashMap<(ProgramId, ItemId), Vec<ItemId>> {
    let mut out: HashMap<(ProgramId, ItemId), Vec<ItemId>> = HashMap::new();
    for c in counters(model) {
        let p = &model.programs[c.program];
        for group in std::iter::successors(p.items[c.table].parent, |&up| p.items[up].parent) {
            if c.target.program != c.program || !is_in(p, c.item, group) {
                out.entry((c.program, group)).or_default().push(c.table);
            }
        }
    }
    out
}

/// Adds the reads of these items to the uses.
///
/// - Of a group which a statement uses, as the page has it for each operation: MOVE, DISPLAY, WRITE, JSON GENERATE and the others,
///   and for its length.
/// - Not where the item is in the group and that only gets a value: "the maximum length of the group is used".
/// - Not for a group passed BY REFERENCE: the statement gives its address, and the called program has a description of its own.
/// - Of the table itself in SEARCH and SORT, which go through its occurrences (HRLHLHPDFC01, HRLHLHPDFC04).
pub(crate) fn add_counts(model: &Model, found: &mut [Vec<Use>]) {
    // By the program and the group: the item of DEPENDING ON, and its name in the clause.
    let mut counts: HashMap<(ProgramId, ItemId), Vec<(Target, ItemId, Rc<Tree>)>> = HashMap::new();
    for c in counters(model) {
        let p = &model.programs[c.program];
        for group in std::iter::successors(Some(c.table), |&up| p.items[up].parent) {
            let all = counts.entry((c.program, group)).or_default();
            if !all.iter().any(|(x, ..)| *x == c.target) {
                all.push((c.target, c.item, c.node.clone()));
            }
        }
    }
    if counts.is_empty() {
        return;
    }
    let mut added: Vec<(ProgramId, Use)> = Vec::new();
    let mut seen: HashSet<(ProgramId, ItemId, ProgramId, Option<StepId>)> = HashSet::new();
    for (owner, uses) in found.iter().enumerate() {
        for u in uses.iter().filter(|u| u.step.is_some() && !u.implicit && u.access != Access::Any) {
            // Of the table itself only SEARCH and SORT go through the elements; others name one of them.
            if model.programs[owner].items[u.item].occurs.is_some_and(|o| o.variable) && !goes_through(&u.node) {
                continue;
            }
            for (t, counter, node) in counts.get(&(owner, u.item)).into_iter().flatten() {
                let is_inside = t.program == owner && is_in(&model.programs[owner], *counter, u.item);
                if u.access == Access::Write && is_inside || !seen.insert((t.program, *counter, u.program, u.step)) {
                    continue;
                }
                let read = Use { item: *counter, access: Access::Read, node: node.clone(), implicit: true, may_keep: false, argument: None, in_out: false, new_address: None, ..u.clone() };
                added.push((t.program, read));
            }
        }
    }
    for (owner, u) in added {
        found[owner].push(u);
    }
}

/// Whether the statement goes through the occurrences of the table which it names here. What it is sorted by and compared with are
/// elements.
fn goes_through(node: &Rc<Tree>) -> bool {
    let path = path(node);
    let is_statement = path.first().is_some_and(|s| s.is_node_named("searchStatement") || s.is_node_named("sortStatement"));
    is_statement && !path.iter().any(|n| ["subscript", "referenceModifier", "key", "when", "searchWhen", "condition"].iter().any(|k| n.is_node_named(k)))
}
