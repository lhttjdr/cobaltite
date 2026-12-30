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
/// - With the subscript ALL, which stands for the occurrences of a table: "the range of values is determined by the object of the
///   OCCURS DEPENDING ON clause" (Enterprise COBOL 6.4 Language Reference SC27-8713-03, p. 503; HRLHLHPDF791). See [`all_of`].
/// - Of a table which tells where the item is, whatever is done with it but for its length: "its location is affected by the value of
///   the OCCURS DEPENDING ON object" (the same, p. 206; HRLHLHPDF40F for ODOSLIDE). See [`placing`].
pub(crate) fn add_counts(model: &Model, found: &mut [Vec<Use>]) {
    // The items of DEPENDING ON by the program and the table, each with its name in the clause, and the tables which have one by the
    // program and each group around them, the table itself too.
    let mut counts: HashMap<(ProgramId, ItemId), Vec<(Target, ItemId, Rc<Tree>)>> = HashMap::new();
    let mut within: HashMap<(ProgramId, ItemId), Vec<ItemId>> = HashMap::new();
    for c in counters(model) {
        let of_table = counts.entry((c.program, c.table)).or_default();
        if of_table.is_empty() {
            for group in std::iter::successors(Some(c.table), |&up| model.programs[c.program].items[up].parent) {
                within.entry((c.program, group)).or_default().push(c.table);
            }
        }
        if !of_table.iter().any(|(x, ..)| *x == c.target) {
            of_table.push((c.target, c.item, c.node));
        }
    }
    if counts.is_empty() {
        return;
    }
    let mut added: Vec<(ProgramId, Use)> = Vec::new();
    let mut seen: HashSet<(ProgramId, ItemId, ProgramId, Option<StepId>)> = HashSet::new();
    for (owner, uses) in found.iter().enumerate() {
        let p = &model.programs[owner];
        let is_placed = crate::layout::moves_what_follows(&p.settings.rules);
        for u in uses.iter().filter(|u| u.step.is_some()) {
            let mut read = |table: ItemId| {
                for (t, counter, node) in counts.get(&(owner, table)).into_iter().flatten() {
                    let is_inside = t.program == owner && is_in(p, *counter, u.item);
                    if u.access == Access::Write && is_inside || !seen.insert((t.program, *counter, u.program, u.step)) {
                        continue;
                    }
                    let read = Use { item: *counter, access: Access::Read, node: node.clone(), implicit: true, may_keep: false, argument: None, in_out: false, new_address: None, ..u.clone() };
                    added.push((t.program, read));
                }
            };
            if is_placed && u.access != Access::Length {
                placing(p, u.item, &|i| within.get(&(owner, i)).map_or(&[], |t| &t[..])).into_iter().for_each(&mut read);
            }
            // The rest is of the names in the statement.
            if u.implicit {
                continue;
            }
            if u.access != Access::Any {
                // Of the table itself only SEARCH and SORT go through the elements; others name one of them.
                let is_taken = |&&table: &&ItemId| table != u.item || goes_through(&u.node);
                within.get(&(owner, u.item)).into_iter().flatten().filter(is_taken).for_each(|&table| read(table));
            }
            all_of(p, u).into_iter().for_each(&mut read);
        }
    }
    for (owner, u) in added {
        found[owner].push(u);
    }
}

/// The tables with DEPENDING ON which tell where an item is: those before it in its record, and those in the elements of a table around it, or
/// of itself, which say how far these are from each other. `within`: the tables in an item, itself too.
fn placing<'a>(p: &Program, item: ItemId, within: &impl Fn(ItemId) -> &'a [ItemId]) -> Vec<ItemId> {
    let items = &p.items;
    let mut out = Vec::new();
    for at in std::iter::successors(Some(item), |&i| items[i].parent) {
        if items[at].occurs.is_some() {
            out.extend(within(at).iter().filter(|&&t| t != at));
        }
        let Some(parent) = items[at].parent else { break };
        // A redefinition begins where the item begins which it redefines, whatever is in that one.
        let first = std::iter::successors(Some(at), |&i| items[i].redefines).last();
        out.extend(items[parent].children.iter().take_while(|&&c| Some(c) != first).flat_map(|&c| within(c)));
    }
    out
}

/// The tables whose occurrences a name stands for, all of them: those at the place of a subscript ALL. In JSON GENERATE and JSON PARSE
/// of Micro Focus the last subscript can be left out for that (c5hUvFM3~REdTprn24lLIg, rO5PKRtYxXpyRfrc_2cbqw).
fn all_of(p: &Program, u: &Use) -> Vec<ItemId> {
    // Not beyond a subscript: there is another name around it.
    let own = std::iter::successors(Some(u.node.clone()), |n| n.parent()).take_while(|n| !n.is_node_named("statement") && !n.is_node_named("subscript"));
    let Some(name) = own.into_iter().find(|n| n.is_node_named("identifier_format2")).and_then(|n| n.child_named("qualifiedDataName")) else { return Vec::new() };
    let subscripts = name.children_named("subscript");
    let mut tables: Vec<ItemId> = std::iter::successors(Some(u.item), |&i| p.items[i].parent).filter(|&i| p.items[i].occurs.is_some()).collect();
    tables.reverse();
    let is_json = || path(&u.node).first().is_some_and(|s| s.is_node_named("jsonGenerateStatement") || s.is_node_named("jsonParseStatement"));
    if tables.last() == Some(&u.item) && subscripts.len() + 1 == tables.len() && is_json() {
        return vec![u.item];
    }
    let is_all = |s: &Rc<Tree>| text_of(s).eq_ignore_ascii_case("ALL");
    if subscripts.len() == tables.len() { tables.into_iter().zip(&subscripts).filter(|(_, s)| is_all(s)).map(|(t, _)| t).collect() } else { Vec::new() }
}

/// Whether the statement goes through the occurrences of the table which it names here. What it is sorted by and compared with are
/// elements.
fn goes_through(node: &Rc<Tree>) -> bool {
    let path = path(node);
    let is_statement = path.first().is_some_and(|s| s.is_node_named("searchStatement") || s.is_node_named("sortStatement"));
    is_statement && !path.iter().any(|n| ["subscript", "referenceModifier", "key", "when", "searchWhen", "condition"].iter().any(|k| n.is_node_named(k)))
}
