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

/// An item which the number of occurrences of a table moves: see [`moved`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Moved {
    /// The items of DEPENDING ON of the tables which tell where it is, each with its program.
    pub counts: Vec<(ProgramId, ItemId)>,
    /// The bytes of its record which it can be in, from its lowest place to its highest one, that of the greatest counts.
    pub room: (u64, u64),
    /// The tables in it which an item outside of it counts, so that a statement which gives it a value leaves what they do not count
    /// ([`counted_from_outside`]).
    pub counted: Vec<ItemId>,
}

/// Every byte of a record: the room of an item whose place is not known.
pub const ANYWHERE: (u64, u64) = (0, u64::MAX);

/// For each program the items which a count moves: "its location is affected by the value of the OCCURS DEPENDING ON object" (Enterprise COBOL 6.4
/// Language Reference SC27-8713-03, p. 206; HRLHLHPDF40F for ODOSLIDE). [`placing`] tells them, which has more than `Layout::moves` marks: the
/// elements of a table with a table in them are not at one distance from each other (design/dataflow.md).
pub fn moved(model: &Model) -> Vec<HashMap<ItemId, Moved>> {
    let mut out: Vec<HashMap<ItemId, Moved>> = model.programs.iter().map(|_| HashMap::new()).collect();
    let mut counts: HashMap<(ProgramId, ItemId), Vec<(ProgramId, ItemId)>> = HashMap::new();
    let mut within: HashMap<(ProgramId, ItemId), Vec<ItemId>> = HashMap::new();
    for c in counters(model) {
        let of_table = counts.entry((c.program, c.table)).or_default();
        if of_table.is_empty() {
            for group in std::iter::successors(Some(c.table), |&up| model.programs[c.program].items[up].parent) {
                within.entry((c.program, group)).or_default().push(c.table);
            }
        }
        if !of_table.contains(&(c.target.program, c.item)) {
            of_table.push((c.target.program, c.item));
        }
    }
    let outside = if counts.is_empty() { HashMap::new() } else { counted_from_outside(model) };
    let programs: HashSet<ProgramId> = counts.keys().map(|k| k.0).collect();
    for program in programs {
        let p = &model.programs[program];
        if !crate::layout::moves_what_follows(&p.settings.rules) {
            continue;
        }
        let tables_of = all_placing(p, &|i| within.get(&(program, i)).map_or(&[], |t| &t[..]));
        let offsets = least_offsets(p);
        for item in 0..p.items.len() {
            // Level 66 is where the first item is which it renames.
            let first = p.items[item].renames.map_or(item, |(a, b)| a.min(b));
            let tables = &tables_of[first];
            let mut all: Vec<(ProgramId, ItemId)> = tables.iter().filter_map(|t| counts.get(&(program, *t))).flatten().copied().collect();
            all.sort_unstable();
            all.dedup();
            if !all.is_empty() {
                out[program].insert(item, Moved { counts: all, room: room(p, item, &offsets), counted: outside.get(&(program, item)).cloned().unwrap_or_default() });
            }
        }
    }
    out
}

/// [`placing`] for all items of a program: what is before an item is looked for once for all in its group.
fn all_placing<'a>(p: &Program, within: &impl Fn(ItemId) -> &'a [ItemId]) -> Vec<Vec<ItemId>> {
    let items = &p.items;
    let own = |i: ItemId, mut before: Vec<ItemId>| {
        if items[i].occurs.is_some() {
            before.extend(within(i).iter().filter(|&&t| t != i));
        }
        before
    };
    let mut out: Vec<Vec<ItemId>> = vec![Vec::new(); items.len()];
    let mut todo: Vec<ItemId> = (0..items.len()).filter(|&i| items[i].parent.is_none()).collect();
    todo.iter().for_each(|&i| out[i] = own(i, Vec::new()));
    while let Some(group) = todo.pop() {
        let mut before = out[group].clone();
        let mut starts: HashMap<ItemId, Vec<ItemId>> = HashMap::new();
        for &c in &items[group].children {
            // A redefinition begins where the item begins which it redefines.
            let first = std::iter::successors(Some(c), |&i| items[i].redefines).last().unwrap_or(c);
            let start = if first == c { before.clone() } else { starts.get(&first).cloned().unwrap_or_default() };
            // Only an item which another one can redefine is asked for again.
            if first == c && !start.is_empty() {
                starts.insert(c, start.clone());
            }
            out[c] = own(c, start);
            before.extend(within(c));
            todo.push(c);
        }
    }
    out
}

/// The outermost table around an item, or itself.
fn outermost(p: &Program, item: ItemId) -> Option<ItemId> {
    std::iter::successors(Some(item), |&i| p.items[i].parent).filter(|&i| p.items[i].occurs.is_some()).last()
}

/// The least total length of an item, with every table around it and in it at its least number of occurrences. `None` where
/// the layout is not known, or an item in it is SYNCHRONIZED, whose padding depends on the place.
fn least_total(p: &Program, item: ItemId) -> Option<u64> {
    let l = p.items[item].layout?;
    if l.assumed || l.bits.is_some() {
        return None;
    }
    let x = &p.items[item];
    if x.synchronized || x.synchronized_itself {
        return None;
    }
    let size = if x.children.is_empty() {
        l.size
    } else {
        let mut at = 0u64;
        let mut starts: Vec<(ItemId, u64)> = Vec::new();
        for &c in &x.children {
            let total = least_total(p, c)?;
            let start = match p.items[c].redefines {
                Some(t) => starts.iter().find(|&&(i, _)| i == t)?.1,
                None => at,
            };
            starts.push((c, start));
            let end = start.checked_add(total)?;
            at = if p.items[c].redefines.is_some() { at.max(end) } else { end };
        }
        at
    };
    let occ = match x.occurs {
        Some(o) if o.variable => o.min?,
        Some(o) => o.max?,
        None => 1,
    };
    occ.checked_mul(size)
}

/// The least place of each item, with every table before it at its least number of occurrences: the least place of its group
/// and the least totals of the items before it there. A redefinition starts at the place of the item it redefines; if it is
/// longer, what follows starts at the greater end (as the layout gives). A SYNCHRONIZED item and its group have no least
/// place (`None`, so the room stays what it was).
fn least_offsets(p: &Program) -> Vec<Option<u64>> {
    fn walk(p: &Program, item: ItemId, out: &mut [Option<u64>]) {
        let x = &p.items[item];
        if x.synchronized || x.synchronized_itself {
            out[item] = None;
            return;
        }
        if x.children.is_empty() {
            return;
        }
        let mut at = out[item];
        for &c in &x.children {
            if let Some(target) = p.items[c].redefines {
                out[c] = out[target];
                walk(p, c, out);
                let end = out[c].zip(least_total(p, c)).and_then(|(a, b)| a.checked_add(b));
                at = match (at, end) {
                    (Some(a), Some(e)) => Some(a.max(e)),
                    _ => None,
                };
                continue;
            }
            out[c] = at;
            walk(p, c, out);
            at = match (at, least_total(p, c)) {
                (Some(a), Some(b)) => a.checked_add(b),
                _ => None,
            };
        }
    }
    let layout = |i: ItemId| p.items[i].layout.filter(|l| !l.assumed && l.bits.is_none());
    let mut out = vec![None; p.items.len()];
    for root in (0..p.items.len()).filter(|&i| p.items[i].parent.is_none()) {
        out[root] = layout(root).map(|l| l.offset);
        walk(p, root, &mut out);
    }
    for i in 0..p.items.len() {
        if let Some((first, _)) = p.items[i].renames {
            out[i] = out[first];
        }
    }
    out
}

/// See [`Moved::room`]. `offsets`: the least places of the items. The room goes from the item's least place to its end with
/// every count at its greatest. An item in a table has that of the whole outermost table from its least place; one occurrence
/// with literal subscripts has that from its lowest to its highest place.
fn room(p: &Program, item: ItemId, offsets: &[Option<u64>]) -> (u64, u64) {
    let layout = |i: ItemId| p.items[i].layout.filter(|l| !l.assumed && l.bits.is_none());
    let in_table = std::iter::successors(Some(item), |&i| p.items[i].parent).any(|i| p.items[i].occurs.is_some());
    let result = if in_table {
        outermost(p, item).and_then(|outer| {
            let l = layout(outer)?;
            Some((offsets[outer]?, l.offset.checked_add(l.total())?))
        })
    } else {
        (|| {
            let l = layout(item)?;
            let end = match p.items[item].renames {
                Some((_, last)) => {
                    let b = layout(last)?;
                    b.offset.checked_add(b.total())?
                }
                None => l.offset.checked_add(l.total())?,
            };
            Some((offsets[item]?, end))
        })()
    };
    result.unwrap_or(ANYWHERE)
}

/// How many bytes one occurrence of an item has at least: with the least number of occurrences of each table in it.
fn least(p: &Program, item: ItemId) -> Option<u64> {
    let size = p.items[item].layout?.size;
    let lost: Option<Vec<u64>> = p.items[item].children.iter().filter(|&&c| p.items[c].redefines.is_none() && p.items[c].level != 66).map(|&c| shrinks(p, c)).collect();
    size.checked_sub(lost?.into_iter().sum())
}

/// How many bytes all occurrences of an item have less with the least counts than with the greatest.
fn shrinks(p: &Program, item: ItemId) -> Option<u64> {
    let l = p.items[item].layout?;
    let occurrences = p.items[item].occurs.filter(|o| o.variable).map_or(l.occurrences, |o| o.min.unwrap_or(0));
    l.total().checked_sub(least(p, item)?.checked_mul(occurrences)?)
}

/// The first byte of an element of a table, or of an item in one, by its subscripts, where all counts are the least ones. None where it is not known, and with
/// SYNCHRONIZED in the record, whose slack bytes depend on the counts too.
pub fn lowest_place(p: &Program, item: ItemId, subscripts: &[u64]) -> Option<u64> {
    let record = p.record_of(item);
    if p.items.iter().enumerate().any(|(i, x)| x.synchronized && p.record_of(i) == record) {
        return None;
    }
    let mut subscripts = subscripts.iter().rev();
    let mut from = 0u64;
    for at in std::iter::successors(Some(item), |&i| p.items[i].parent) {
        if p.items[at].occurs.is_some() {
            from = from.checked_add((subscripts.next()? - 1).checked_mul(least(p, at)?)?)?;
        }
        let Some(parent) = p.items[at].parent else { break };
        let first = std::iter::successors(Some(at), |&i| p.items[i].redefines).last();
        let before = p.items[parent].children.iter().take_while(|&&c| Some(c) != first).filter(|&&c| p.items[c].redefines.is_none());
        let lost: Option<Vec<u64>> = before.map(|&c| shrinks(p, c)).collect();
        let distance = p.items[at].layout?.offset.checked_sub(p.items[parent].layout?.offset)?;
        from = from.checked_add(distance.checked_sub(lost?.into_iter().sum())?)?;
    }
    Some(from)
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
