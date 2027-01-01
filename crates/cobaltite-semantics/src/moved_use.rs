//! What `check` and `lint` ask of an item which a count moves: a write of one item is a source of
//! the read of another item of the record which can show its bytes after the count changes
//! (design/dataflow.md, "What check and lint say about an item a count moves"; DFL-1011; SC27-8713-03, p. 206;
//! HRLHLHPDF40F). The graph has its own walk of the same question; `cobaltite-graph` cannot be called from here, so the
//! places of the bytes are told here as there.

use crate::flow::{Flow, StepId};
use crate::picture::Category;
use crate::syntax::first_below;
use crate::uses::{first_there, following, is_of_old_contents, share_storage, Access, Use};
use crate::{lowest_place, ItemId, Moved, Program, ProgramId, Usage, ANYWHERE};
use cobaltite_core::trees::Tree;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

type Bytes = (u64, u64);

/// What is known of a use of an item which takes part.
struct Spot<'a> {
    of: &'a Use,
    step: StepId,
    /// The bytes of its record which it can be in: those which literals tell of an item which does not move, else
    /// its room.
    room: Bytes,
    /// The counts which move its item and which this program changes, one bit each.
    changed: u64,
}

/// The pairs of a write and a read of one program which a count makes.
#[derive(Default)]
pub(crate) struct MovedUses<'a> {
    sources: HashMap<ItemId, Vec<&'a Use>>,
    used: HashSet<ItemId>,
}

/// The flow of a program, as [`following`] asks for it.
pub(crate) struct Ways<'f> {
    pub returns: &'f HashMap<usize, Vec<StepId>>,
    pub leaves: &'f HashSet<StepId>,
}

impl<'a> MovedUses<'a> {
    /// The pairs of the items of one program for which `is_own` holds.
    pub(crate) fn new(p: &'a Program, id: ProgramId, moved: &HashMap<ItemId, Moved>, is_own: &dyn Fn(ItemId) -> bool, ways: &Ways) -> MovedUses<'a> {
        let mut out = MovedUses::default();
        // Only the counts which this program owns take part; a count owned by another program (a GLOBAL or EXTERNAL item
        // of an outer program, even where this program writes it directly) is S2 and not followed (row DFL-1099).
        let counts_here = |m: &Moved| m.counts.iter().filter(|c| c.0 == id).map(|c| c.1).collect::<Vec<_>>();
        // The counts of the items which move, which this program changes, and at which steps.
        let mut changes: HashMap<ItemId, Vec<StepId>> = HashMap::new();
        for (_, m) in moved.iter().filter(|(&item, _)| is_own(item)) {
            for count in counts_here(m) {
                changes.entry(count).or_insert_with(|| change_steps(p, id, count));
            }
        }
        changes.retain(|_, steps| !steps.is_empty());
        if changes.is_empty() {
            return out;
        }
        let root = |item: ItemId| first_there(p, p.record_of(item));
        // The bit of each changed count in the records which it moves something of.
        let mut records: HashMap<ItemId, Vec<ItemId>> = HashMap::new();
        for (&item, m) in moved.iter().filter(|(&item, _)| is_own(item)) {
            for count in counts_here(m).into_iter().filter(|c| changes.contains_key(c)) {
                let counts = records.entry(root(item)).or_default();
                if !counts.contains(&count) {
                    counts.push(count);
                }
            }
        }
        let spans = spans(p);
        let mut uses: HashMap<ItemId, Vec<&Use>> = HashMap::new();
        for u in &p.uses {
            if u.program == id && u.step.is_some() && !u.implicit && is_own(u.item) {
                uses.entry(root(u.item)).or_default().push(u);
            }
        }
        for (record, counts) in records {
            let Some(uses) = uses.get(&record) else { continue };
            // More than a mask holds: the remarks stay as without this.
            if counts.len() > 64 {
                continue;
            }
            let bit = |count: ItemId| counts.iter().position(|&c| c == count).map_or(0, |i| 1u64 << i);
            let mut at_step: HashMap<StepId, u64> = HashMap::new();
            for &count in &counts {
                for &step in &changes[&count] {
                    *at_step.entry(step).or_default() |= bit(count);
                }
            }
            let spot = |of: &'a Use| {
                let at = named(p, of);
                let (room, changed) = match moved.get(&of.item) {
                    Some(m) => {
                        let room = element(p, of.item, at).map_or(m.room, |(from, to)| (from.max(m.room.0), to.min(m.room.1)));
                        (room, counts_here(m).into_iter().fold(0, |mask, c| mask | bit(c)))
                    }
                    None => (at.unwrap_or(ANYWHERE), 0),
                };
                Spot { of, step: of.step.unwrap_or_default(), room, changed }
            };
            let spots: Vec<Spot> = uses.iter().map(|&u| spot(u)).collect();
            let mut covering: HashMap<StepId, Vec<&Spot>> = HashMap::new();
            for s in spots.iter().filter(|s| s.of.access == Access::Write && is_move(&s.of.node) && whole(p, s.of)) {
                covering.entry(s.step).or_default().push(s);
            }
            let is_read = |s: &&Spot| matches!(s.of.access, Access::Read | Access::Update | Access::ReadWrite);
            for w in spots.iter().filter(|s| matches!(s.of.access, Access::Write | Access::Update | Access::ReadWrite)) {
                // The reads which the write can be the source of, by their step.
                let mut wanted: HashMap<StepId, Vec<&Spot>> = HashMap::new();
                for r in spots.iter().filter(is_read) {
                    if w.changed | r.changed != 0 && meet(w.room, r.room) && !share_storage(p, w.of.item, r.of.item) {
                        wanted.entry(r.step).or_default().push(r);
                    }
                }
                if wanted.is_empty() {
                    continue;
                }
                let ends = |step: StepId, mask: u64| {
                    let surely = |u: &&Spot| u.changed & mask == 0 && covers(p, moved, &spans, u.of.item, w.of.item);
                    covering.get(&step).is_some_and(|all| all.iter().any(surely))
                };
                for r in reached(&p.flow, ways, w.step, &at_step, &ends, &wanted, w.changed) {
                    let sources = out.sources.entry(r.of.item).or_default();
                    if !sources.iter().any(|s| std::ptr::eq(*s, w.of)) {
                        sources.push(w.of);
                    }
                    out.used.insert(w.of.item);
                }
            }
        }
        out
    }

    /// The writes of other items whose bytes a read of the item can show.
    pub(crate) fn sources_of(&self, item: ItemId) -> &[&'a Use] {
        self.sources.get(&item).map_or(&[], Vec::as_slice)
    }

    /// Whether a read of another item can show what a write of the item gives.
    pub(crate) fn used_by_read(&self, item: ItemId) -> bool {
        self.used.contains(&item)
    }
}

/// The reads of `wanted` which the write at the step `from` reaches with a count changed on the way which moves the
/// write (`of_write`) or the read, and without a write which surely ends it. A statement is one step: what it changes
/// counts after it for the write in it, and before it for a read in it; a write and a read in it are no pair.
fn reached<'s, 'a>(
    flow: &Flow,
    ways: &Ways,
    from: StepId,
    changes: &HashMap<StepId, u64>,
    ends: &dyn Fn(StepId, u64) -> bool,
    wanted: &HashMap<StepId, Vec<&'s Spot<'a>>>,
    of_write: u64,
) -> Vec<&'s Spot<'a>> {
    let changed = |step: StepId| changes.get(&step).copied().unwrap_or(0);
    let next = |step: StepId| following(flow, ways.returns, ways.leaves, false, step);
    let mut found: Vec<&Spot> = Vec::new();
    let mut seen: HashSet<(StepId, u64)> = HashSet::new();
    let mut todo: Vec<(StepId, u64)> = next(from).into_iter().map(|s| (s, changed(from))).collect();
    while let Some((step, before)) = todo.pop() {
        // Also the statement of the write again: a MOVE of all of the item writes it anew.
        if !seen.insert((step, before)) || ends(step, before) {
            continue;
        }
        let mask = before | changed(step);
        if step != from {
            for &r in wanted.get(&step).into_iter().flatten() {
                if mask & (of_write | r.changed) != 0 && !found.iter().any(|f| std::ptr::eq(*f, r)) {
                    found.push(r);
                }
            }
        }
        todo.extend(next(step).into_iter().map(|s| (s, mask)));
    }
    found
}

/// The steps at which the program may change a count, also by a write which is implicit or may keep the value.
fn change_steps(p: &Program, id: ProgramId, count: ItemId) -> Vec<StepId> {
    let of_count = range(p, count);
    let may_change = |u: &&Use| {
        u.program == id
            && matches!(u.access, Access::Write | Access::Update | Access::ReadWrite)
            && share_storage(p, u.item, count)
            && named(p, u).zip(of_count).is_none_or(|(a, b)| meet(a, b))
    };
    p.uses.iter().filter(may_change).filter_map(|u| u.step).collect()
}

fn meet(a: Bytes, b: Bytes) -> bool {
    a.0 < b.1 && b.0 < a.1
}

/// The bytes of what a use names: those which literals tell for one element of a table or a part of an item, else
/// those of the item, or of its outermost table. `None` where they are not known.
fn named(p: &Program, u: &Use) -> Option<Bytes> {
    // A command of CICS can write more than the item, as its LENGTH says.
    let exact = if u.implicit && !is_of_old_contents(u) || u.node.ancestor("cicsStatement").is_some() { None } else { part(p, u) };
    exact.or_else(|| range(p, u.item)).filter(|(from, to)| from < to)
}

/// The first byte of what a use names and the one after its last, in its record, if literals say which: with a
/// subscript for each OCCURS, and with the part by a reference modifier.
fn part(p: &Program, u: &Use) -> Option<Bytes> {
    let number = |n: &Rc<Tree>| n.all_text().trim().parse::<u64>().ok().filter(|&k| k > 0);
    let mut name = u.node.clone();
    while !name.is_node_named("identifier_format2") {
        name = name.parent().filter(|n| !n.is_node_named("statement") && !n.is_node_named("managedExpression"))?;
    }
    let own = p.items[u.item].layout.filter(|l| !l.moves && !l.assumed && l.bits.is_none())?;
    let tables = tables_around(p, u.item);
    let subscripts: Vec<u64> = name.child_named("qualifiedDataName")?.children_named("subscript").iter().map(number).collect::<Option<_>>()?;
    if subscripts.len() != tables.len() {
        return None;
    }
    let mut from = own.offset;
    for (&table, &k) in tables.iter().zip(&subscripts) {
        let entry = p.items[table].layout?;
        // Without a check of its range a subscript past the table names something after it.
        if k > entry.occurrences {
            return None;
        }
        from = (k - 1).checked_mul(entry.size)?.checked_add(from)?;
    }
    let to = from.checked_add(own.size)?;
    let Some(modifier) = name.child_named("referenceModifier") else { return Some((from, to)) };
    // Only there a character is a byte.
    let item = &p.items[u.item];
    if item.usage != Usage::Display || !item.picture.as_ref().is_none_or(|x| matches!(x.category, Category::Alphabetic | Category::Alphanumeric)) {
        return None;
    }
    let numbers = modifier.children_named("arithmeticExpression");
    let first = from.checked_add(number(numbers.first()?)? - 1)?;
    match numbers.get(1) {
        Some(length) => Some((first, first.checked_add(number(length)?)?)),
        None => Some((first, to)).filter(|_| first < to),
    }
}

/// The tables which the item is in or is, from the outermost.
fn tables_around(p: &Program, item: ItemId) -> Vec<ItemId> {
    let mut tables: Vec<ItemId> = std::iter::successors(Some(item), |&i| p.items[i].parent).filter(|&i| p.items[i].occurs.is_some()).collect();
    tables.reverse();
    tables
}

/// The first byte of an item and the one after its last, in its record, if they are known: of an item in a table
/// those of the whole table. Not where they depend on a rule which is only assumed.
fn range(p: &Program, item: ItemId) -> Option<Bytes> {
    let of = tables_around(p, item).first().copied().unwrap_or(item);
    let l = p.items[of].layout?;
    (!l.moves && !l.assumed && l.bits.is_none()).then(|| (l.offset, l.offset + l.total()))
}

/// The room of an element of a table which literals tell, `at` its bytes with the greatest counts.
fn element(p: &Program, item: ItemId, at: Option<Bytes>) -> Option<Bytes> {
    let (from, to) = at?;
    let tables = tables_around(p, item);
    let own = p.items[item].layout?;
    // Not for all of the table.
    if to - from > own.size || tables.is_empty() {
        return None;
    }
    let mut rest = from.checked_sub(own.offset)?;
    let mut subscripts = Vec::new();
    for t in tables {
        let size = p.items[t].layout?.size.max(1);
        subscripts.push(rest / size + 1);
        rest %= size;
    }
    Some((lowest_place(p, item, &subscripts)?, to))
}

/// Whether the name is in a MOVE without CORRESPONDING.
fn is_move(node: &Rc<Tree>) -> bool {
    node.ancestor("moveStatement").is_some_and(|m| !m.has_child("corresponding"))
}

/// Whether a write gives the whole item a value: not one element of a table, nor a part by reference modification.
fn whole(p: &Program, u: &Use) -> bool {
    if !tables_around(p, u.item).is_empty() {
        return false;
    }
    std::iter::successors(u.node.parent(), |n| n.parent())
        .take_while(|n| !n.is_node_named("statement"))
        .all(|n| !(n.is_node_named("identifier") || n.is_node_named("identifier_format2")) || first_below(&n, "referenceModifier").is_none())
}

/// Whether a whole MOVE to `by` surely ends what was written of `of`: it contains it, and, where `by` itself moves,
/// all of `of` is before the tables of it which are counted from outside and whose end the MOVE does not reach.
fn covers(p: &Program, moved: &HashMap<ItemId, Moved>, spans: &[(usize, usize)], by: ItemId, of: ItemId) -> bool {
    let is_in = std::iter::successors(Some(of), |&i| p.items[i].parent).any(|i| i == by);
    is_in && moved.get(&by).is_none_or(|m| m.counted.iter().all(|&t| spans[of].1 <= spans[t].0))
}

/// Where each item of a program is in a walk of its records from the top: `(first, end)`, so that the items inside
/// an item and the item itself are those whose `first` is in `first..end`.
fn spans(p: &Program) -> Vec<(usize, usize)> {
    let mut below: Vec<Vec<usize>> = vec![Vec::new(); p.items.len()];
    let mut tops = Vec::new();
    for (i, item) in p.items.iter().enumerate() {
        match item.parent {
            Some(up) => below[up].push(i),
            None => tops.push(i),
        }
    }
    let mut out = vec![(0, 0); p.items.len()];
    let mut at = 0;
    // (item, whether its insides are done)
    let mut todo: Vec<(usize, bool)> = tops.iter().rev().map(|&i| (i, false)).collect();
    while let Some((i, done)) = todo.pop() {
        if done {
            out[i].1 = at;
            continue;
        }
        out[i].0 = at;
        at += 1;
        todo.push((i, true));
        todo.extend(below[i].iter().rev().map(|&c| (c, false)));
    }
    out
}
