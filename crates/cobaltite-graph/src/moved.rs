//! `REACHES` in a storage with items which the number of occurrences of a table moves (design/dataflow.md, "An item which the count moves"): "its
//! location is affected by the value of the OCCURS DEPENDING ON object" (Enterprise COBOL 6.4 Language Reference SC27-8713-03, p. 206; HRLHLHPDF40F for
//! ODOSLIDE). After a change of the count such an item shows what was written there by another name.
//!
//! For each write the data flow keeps in planes of bits whether it is there, whether it can still be seen by its own name, and for each count whether
//! that has changed since. For each item which is read it keeps marks: it was surely written whole on every way, and the count has not changed since.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_semantics::flow::{Step, StepKind};
use cobaltite_semantics::{lowest_place, share_storage, Access, Model, Moved, Program, Use, ANYWHERE};

use crate::data::{Def, Read};
use crate::pieces::{meet, Bytes, Cuts};

/// When a statement does something, among what else it does.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(crate) enum When {
    /// Before anything changes: what is sent and evaluated once.
    First,
    /// In the order of the source, by the place in the statement. What is read of a receiver comes before that is written.
    At(u32),
    /// No order is known.
    Free,
}

/// The order within the statements of a program. Without an item which moves nobody asks for it, and all is [`When::Free`].
pub(crate) struct Order {
    is_asked: bool,
    /// By the statement, the numbers of its nodes in the order of the source.
    places: HashMap<*const Tree, HashMap<*const Tree, u32>>,
}

/// The statements whose receivers get their values one after the other, "in the same left-to-right order in which the multiple results are listed" (SC27-8713-03, p. 298).
const IN_ORDER: [&str; 8] = ["moveStatement", "computeStatement", "addStatement", "subtractStatement", "multiplyStatement", "divideStatement", "setStatement", "initializeStatement"];

impl Order {
    pub fn new(is_asked: bool) -> Order {
        Order { is_asked, places: HashMap::new() }
    }

    /// When a use in a step happens: as a read, and as a write. `written`: the names which the statement writes.
    pub fn of(&mut self, step: &Step, u: &Use, written: &dyn Fn() -> Vec<Rc<Tree>>) -> (When, When) {
        let free = (When::Free, When::Free);
        let StepKind::Statement(statement) = &step.kind else { return free };
        // What no name in the statement tells.
        if !self.is_asked || u.implicit {
            return free;
        }
        let Some(kind) = statement.children().into_iter().find(|c| c.is_node()) else { return free };
        let path: Vec<Rc<Tree>> = std::iter::successors(Some(u.node.clone()), |n| n.parent()).take_while(|n| !Rc::ptr_eq(n, &kind)).collect();
        // A name of another place, as one in the data division.
        if !path.last().and_then(|n| n.parent()).is_some_and(|n| Rc::ptr_eq(&n, &kind)) {
            return free;
        }
        let top = &path[path.len() - 1];
        let name = kind.name().unwrap_or_default();
        let is_before = |word: &str| last_word_before(&kind, top).is_some_and(|w| w == word);
        let is_sent = match name {
            "callStatement" | "invokeStatement" => top.is_node_named("using"),
            "writeStatement" | "rewriteStatement" | "releaseStatement" | "xmlGenerateStatement" | "jsonGenerateStatement" => is_before("FROM"),
            "execSQLStatement" | "execCICSStatement" | "execDLIStatement" => true,
            _ => false,
        };
        if is_sent {
            return (When::First, When::Free);
        }
        // Each pair of CORRESPONDING is a statement of its own, and the names do not tell their order (p. 401).
        if !IN_ORDER.contains(&name) || kind.has_child("corresponding") || kind.has_child("conversion") || kind.has_child("setSizes") {
            return free;
        }
        let writes = !matches!(u.access, Access::Read | Access::Length);
        // A name in a subscript or a reference modifier is of the operand which has that.
        let operand = path.iter().rposition(|n| n.is_node_named("subscript") || n.is_node_named("referenceModifier")).and_then(|i| path[i].parent());
        if let Some(operand) = operand {
            let is_in = |n: &Rc<Tree>| std::iter::successors(Some(n.clone()), |n| n.parent()).take_while(|n| !Rc::ptr_eq(n, &kind)).any(|n| Rc::ptr_eq(&n, &operand));
            if let Some(receiver) = written().iter().find(|n| is_in(n) && !Rc::ptr_eq(n, &u.node)) {
                // "Evaluated immediately before the data is moved" (HRLHLHPDFA02).
                let at = self.place(statement, receiver);
                return (at, at);
            }
        }
        if writes {
            let at = self.place(statement, &u.node);
            // `MOVE T(1) TO T(2)` is one use, which reads another place than it writes: when is not told.
            return (if name == "moveStatement" { When::Free } else { at }, at);
        }
        match name {
            // The value of REPLACING is moved to each receiver in turn.
            "initializeStatement" => free,
            // [RM] Each group has a value of its own, which is read when its turn comes (Language Reference 12, pp. 405, 406).
            "setStatement" => (self.group(statement, &kind, top), When::Free),
            _ => (When::First, When::Free),
        }
    }

    fn place(&mut self, statement: &Rc<Tree>, node: &Rc<Tree>) -> When {
        let places = self.places.entry(Rc::as_ptr(statement)).or_insert_with(|| {
            let mut out = HashMap::new();
            let mut todo = vec![statement.clone()];
            while let Some(n) = todo.pop() {
                out.insert(Rc::as_ptr(&n), out.len() as u32);
                todo.extend(n.children().into_iter().filter(|c| c.is_node()).rev());
            }
            out
        });
        places.get(&Rc::as_ptr(node)).map_or(When::Free, |&n| When::At(n))
    }

    /// When the value of a group of SET is read: before its first receiver.
    fn group(&mut self, statement: &Rc<Tree>, kind: &Rc<Tree>, value: &Rc<Tree>) -> When {
        let mut first = None;
        for c in kind.children().into_iter().filter(|c| c.is_node()) {
            if Rc::ptr_eq(&c, value) {
                return first.map_or(When::First, |n| self.place(statement, &n));
            }
            match ["to", "up", "down"].iter().any(|n| c.is_node_named(n)) {
                true => first = None,
                false => first = first.or(Some(c)),
            }
        }
        When::Free
    }
}

/// The last word of a statement before one of its parts, in capitals.
fn last_word_before(statement: &Rc<Tree>, part: &Rc<Tree>) -> Option<String> {
    let children = statement.children();
    let at = children.iter().position(|c| Rc::ptr_eq(c, part))?;
    children[..at].iter().rev().map(|c| c.all_text().trim().to_uppercase()).find(|w| !w.is_empty())
}

/// A count which moves an item: its program and the item.
pub(crate) type Count = (usize, usize);

/// Where the count of a table changes: the nodes, each with when.
pub(crate) type Changes = HashMap<Count, BTreeSet<(usize, When)>>;

/// What is known of the place of a write or a read.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Spot {
    pub owner: usize,
    pub item: usize,
    /// The counts by which it moves.
    pub counts: Vec<Count>,
    /// The bytes by the layout, that of the greatest counts.
    pub at: Option<Bytes>,
    /// The bytes which it can be in.
    pub room: Bytes,
    /// By the name of an item of the linkage section which stands for the storage.
    pub is_other: bool,
    /// The tables in it which an item outside of it counts.
    pub counted: Vec<usize>,
}

impl Spot {
    pub fn new(model: &Model, moved: &[HashMap<usize, Moved>], (owner, item): (usize, usize), at: Option<Bytes>, by: Option<(usize, usize)>) -> Spot {
        let own = moved[owner].get(&item);
        let mut counts: Vec<Count> = own.into_iter().chain(by.and_then(|(o, i)| moved[o].get(&i))).flat_map(|m| m.counts.iter().copied()).collect();
        counts.sort_unstable();
        counts.dedup();
        let room = match own {
            _ if by.is_some() => ANYWHERE,
            Some(m) => element(&model.programs[owner], item, at).map_or(m.room, |(from, to)| (from.max(m.room.0), to.min(m.room.1))),
            None => at.unwrap_or(ANYWHERE),
        };
        Spot { owner, item, counts, at, room, is_other: by.is_some(), counted: own.map_or_else(Vec::new, |m| m.counted.clone()) }
    }

    /// Whether two items have storage in common by their names.
    pub fn shares(&self, model: &Model, read: &Spot) -> bool {
        self.is_other || read.is_other || self.owner != read.owner || shares(&model.programs[self.owner], self.item, read.item)
    }

    /// Whether a piece of a write and a read which share storage can have bytes in common while no count changes: by the bytes where both are moved alike,
    /// else by their rooms.
    pub fn is_still_in(&self, bytes: Option<Bytes>, read: &Spot) -> bool {
        match self.counts == read.counts {
            true => !matches!((bytes, read.at), (Some(a), Some(b)) if !meet(a, b)),
            false => meet(self.room_of(bytes), read.room),
        }
    }

    /// The room of a piece of a write.
    pub fn room_of(&self, bytes: Option<Bytes>) -> Bytes {
        if self.counts.is_empty() { bytes.unwrap_or(self.room) } else { self.room }
    }
}

/// The room of an element of a table which literals tell, `at` its bytes with the greatest counts.
fn element(p: &Program, item: usize, at: Option<Bytes>) -> Option<Bytes> {
    let (from, to) = at?;
    let mut tables: Vec<usize> = std::iter::successors(Some(item), |&i| p.items[i].parent).filter(|&i| p.items[i].occurs.is_some()).collect();
    tables.reverse();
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

/// The items which a name stands for: those which one of level 66 renames, but for what is in another one of them, or itself.
fn parts(p: &Program, item: usize) -> Vec<usize> {
    let Some((a, b)) = p.items[item].renames else { return vec![item] };
    let (first, last) = (a.min(b), a.max(b));
    (first..=last).filter(|&i| p.items[i].level != 66 && p.items[i].parent.is_none_or(|up| up < first || up > last)).collect()
}

/// Whether two items have storage in common, by their names. One of level 66 has that of the items which it renames.
fn shares(p: &Program, a: usize, b: usize) -> bool {
    if p.items[a].renames.is_none() && p.items[b].renames.is_none() {
        return share_storage(p, a, b);
    }
    parts(p, a).iter().any(|&x| parts(p, b).iter().any(|&y| share_storage(p, x, y)))
}

/// The numbers of the first item of each item in a walk of the records, as `data::spans` gives them.
pub(crate) type Spans = [(usize, usize)];

/// Whether `inner` is the item `outer`, or in it.
fn is_inside(p: &Program, spans: &Spans, inner: usize, outer: usize) -> bool {
    if p.items[inner].renames.is_none() && p.items[outer].renames.is_none() {
        return (spans[outer].0..spans[outer].1).contains(&spans[inner].0);
    }
    let outer = parts(p, outer);
    parts(p, inner).iter().all(|&i| outer.iter().any(|&o| (spans[o].0..spans[o].1).contains(&spans[i].0)))
}

/// Whether a write surely covers a piece of another one, or an item, while no count changes by which it moves (design, "What a write surely covers").
pub(crate) fn covers(model: &Model, spans: &Spans, def: &Def, by: &Spot, bytes: Option<Bytes>, other: &Spot) -> bool {
    let has_bytes = |of: Bytes| def.sets && def.at.is_some_and(|(from, to)| from <= of.0 && of.1 <= to);
    if by.is_other || by.owner != other.owner {
        return false;
    }
    // What is written by the name of an item of the linkage section: only by the bytes, as in the other storages.
    if other.is_other {
        return by.counts.is_empty() && other.counts.is_empty() && bytes.is_some_and(has_bytes);
    }
    let is_in = is_inside(&model.programs[by.owner], spans, other.item, by.item);
    if by.counts.is_empty() {
        return def.kills && is_in || other.room_of(bytes) != ANYWHERE && has_bytes(other.room_of(bytes));
    }
    // What a table in it does not count stays, and so does what is behind that: only what is before the table is surely given a value.
    let is_before = || {
        let ends = parts(&model.programs[by.owner], other.item).iter().map(|&i| spans[i].1).max().unwrap_or(usize::MAX);
        by.counted.iter().all(|&t| ends <= spans[t].0)
    };
    is_in && (def.kills && is_before() || bytes.is_some_and(has_bytes))
}

/// What a node does with the storage, in its order.
#[derive(Default, Clone)]
struct Work {
    once: Vec<usize>,
    /// By the place: what is read, then what is written, then the counts which change.
    ordered: Vec<(u32, Op)>,
    free_reads: Vec<usize>,
    free_writes: Vec<usize>,
    free_changes: Vec<usize>,
    /// The storage is another one behind this node.
    renews: Option<Renewed>,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Op {
    Read(usize),
    Write(usize),
    Change(usize),
}

/// What is left where a storage gets another address, or is new.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Renewed {
    /// Nothing: it is new in the next call.
    All,
    /// What was written by the names of other items, whose storage it stood for.
    OwnNames,
}

/// A read with its spot, and the index in the list of the reads.
pub(crate) struct Reader {
    pub node: usize,
    pub spot: Spot,
    pub when: When,
    /// The program and the number of the item read, as the pairs have it.
    pub of: (usize, usize),
}

/// One storage of a program.
pub(crate) struct Storage<'a> {
    pub model: &'a Model,
    pub moved: &'a [HashMap<usize, Moved>],
    pub spans: &'a Spans,
    pub defs: Vec<Def>,
    pub reads: Vec<Reader>,
    /// Of the counts by which something moves in this storage, those which change.
    pub changes: Vec<(Count, Vec<(usize, When)>)>,
    /// The nodes behind which the storage is another one, or new.
    pub renewed: Vec<(usize, Renewed)>,
}

/// The flow of the program: the nodes before and behind each, in which order to go, and the nodes which control comes to from outside.
pub(crate) struct Ways<'a> {
    pub preds: &'a [Vec<usize>],
    pub succs: &'a [Vec<usize>],
    pub order: &'a [usize],
    pub entries: &'a HashSet<usize>,
}

type Bits = Vec<u64>;

fn has(bits: &[u64], i: usize) -> bool {
    bits[i / 64] & (1 << (i % 64)) != 0
}

fn put(bits: &mut [u64], i: usize) {
    bits[i / 64] |= 1 << (i % 64);
}

/// Sets `len` bits from `at`, for the consecutive marks of one reader in all counts.
fn put_range(bits: &mut [u64], at: usize, len: usize) {
    let end = at + len;
    let mut i = at;
    while i < end {
        let word = i / 64;
        let bit = i % 64;
        let n = (64 - bit).min(end - i);
        bits[word] |= if n == 64 { u64::MAX } else { ((1u64 << n) - 1) << bit };
        i += n;
    }
}

fn add(to: &mut [u64], from: &[u64]) {
    to.iter_mut().zip(from).for_each(|(a, b)| *a |= b);
}

fn without(from: &mut [u64], these: &[u64]) {
    from.iter_mut().zip(these).for_each(|(a, b)| *a &= !b);
}

/// The planes at one place of the flow, one behind the other: the write is there; it can still be seen by its own name; each count has changed since.
#[derive(Clone, PartialEq, Eq)]
struct Planes {
    words: usize,
    bits: Bits,
}

impl Planes {
    fn new(words: usize, counts: usize) -> Planes {
        Planes { words, bits: vec![0; words * (2 + counts)] }
    }

    fn plane(&self, i: usize) -> &[u64] {
        &self.bits[i * self.words..(i + 1) * self.words]
    }

    fn plane_mut(&mut self, i: usize) -> &mut [u64] {
        &mut self.bits[i * self.words..(i + 1) * self.words]
    }

    /// The count changes: `moves`, the writes of the items which it moves.
    fn change(&mut self, count: usize, moves: &[u64]) {
        let there = self.plane(0).to_vec();
        add(self.plane_mut(2 + count), &there);
        let again: Bits = there.iter().zip(moves).map(|(a, b)| a & b).collect();
        add(self.plane_mut(1), &again);
    }

    /// A write which surely covers `covered`, unless one of `counts` has changed since. `same`: those of them by their names.
    fn end(&mut self, covered: &[u64], same: &[u64], counts: &[usize]) {
        let mut changed = vec![0u64; self.words];
        counts.iter().for_each(|&c| add(&mut changed, self.plane(2 + c)));
        let ended: Bits = covered.iter().zip(&changed).map(|(a, b)| a & !b).collect();
        for i in 0..self.bits.len() / self.words.max(1) {
            without(self.plane_mut(i), &ended);
        }
        without(self.plane_mut(1), same);
    }

    fn write(&mut self, bits: &[usize]) {
        for &b in bits {
            put(self.plane_mut(0), b);
            put(self.plane_mut(1), b);
        }
    }
}

/// The nodes of the writes which reach each read: `(write, read, program, item)`.
pub(crate) fn reaches(storage: &Storage, ways: &Ways, most_words: usize) -> BTreeSet<(usize, usize, usize, usize)> {
    let n = ways.preds.len();
    let mut out = BTreeSet::new();
    if storage.defs.is_empty() || storage.reads.is_empty() {
        return out;
    }
    let model = storage.model;
    let spots: Vec<Spot> = storage.defs.iter().map(|d| Spot::new(model, storage.moved, (d.owner, d.item), d.at, d.by.map(|b| (b.0, b.1)))).collect();
    // One bit for each piece of a write, as in the other storages.
    let cuts = Cuts::new(storage.defs.iter().filter(|d| d.sets).filter_map(|d| d.at));
    let mut pieces: Vec<(usize, Option<Bytes>)> = Vec::new();
    let mut bits_of: Vec<Vec<usize>> = Vec::with_capacity(storage.defs.len());
    for (d, def) in storage.defs.iter().enumerate() {
        let first = pieces.len();
        match def.at {
            Some(at) => pieces.extend((cuts.sections(at).0..cuts.sections(at).1).map(|section| (d, Some(cuts.within(section, at))))),
            None => pieces.push((d, None)),
        }
        bits_of.push((first..pieces.len()).collect());
    }
    let count_of: HashMap<Count, usize> = storage.changes.iter().enumerate().map(|(i, (c, _))| (*c, i)).collect();
    let counts = |spot: &Spot| spot.counts.iter().filter_map(|c| count_of.get(c).copied()).collect::<Vec<usize>>();
    let counts_of: Vec<Vec<usize>> = spots.iter().map(&counts).collect();
    // The same question for all writes and reads of one place.
    let mut kinds: HashMap<&Spot, usize> = HashMap::new();
    let mut readers: Vec<&Spot> = Vec::new();
    let kind_of: Vec<usize> = storage.reads.iter().map(|r| *kinds.entry(&r.spot).or_insert_with(|| { readers.push(&r.spot); readers.len() - 1 })).collect();
    let mut def_kinds: HashMap<&Spot, usize> = HashMap::new();
    let def_kind: Vec<usize> = spots.iter().map(|s| { let next = def_kinds.len(); *def_kinds.entry(s).or_insert(next) }).collect();
    let mut works = vec![Work::default(); n];
    for (r, reader) in storage.reads.iter().enumerate() {
        let work = &mut works[reader.node];
        match reader.when {
            When::First => work.once.push(r),
            When::At(at) => work.ordered.push((at, Op::Read(r))),
            When::Free => work.free_reads.push(r),
        }
    }
    for (d, def) in storage.defs.iter().enumerate() {
        match def.when {
            When::At(at) => works[def.node].ordered.push((at, Op::Write(d))),
            When::First | When::Free => works[def.node].free_writes.push(d),
        }
    }
    for (c, (_, nodes)) in storage.changes.iter().enumerate() {
        for &(node, when) in nodes {
            match when {
                When::At(at) => works[node].ordered.push((at, Op::Change(c))),
                When::First | When::Free => works[node].free_changes.push(c),
            }
        }
    }
    storage.renewed.iter().for_each(|&(node, how)| works[node].renews = Some(how));
    for work in &mut works {
        work.ordered.sort_unstable();
        work.ordered.dedup();
        // One part without an order leaves none for the others, but for what is only read.
        if !work.free_changes.is_empty() || !work.free_writes.is_empty() {
            for (_, op) in std::mem::take(&mut work.ordered) {
                match op {
                    Op::Read(r) => work.free_reads.push(r),
                    Op::Write(d) => work.free_writes.push(d),
                    Op::Change(c) => work.free_changes.push(c),
                }
            }
        }
    }
    let is_changed = |work: &Work| !work.free_changes.is_empty() || work.ordered.iter().any(|(_, op)| matches!(op, Op::Change(_)));

    // The marks. What a write surely covers of the items which are read, kept for each kind of write.
    let marks = readers.len() * storage.changes.len();
    let mark = |reader: usize, count: usize| reader * storage.changes.len() + count;
    let mark_words = marks.div_ceil(64);
    let of_count: Vec<Bits> = (0..storage.changes.len())
        .map(|c| {
            let mut bits = vec![0; mark_words];
            (0..readers.len()).for_each(|r| put(&mut bits, mark(r, c)));
            bits
        })
        .collect();
    let sets_marks: Vec<Bits> = storage
        .defs
        .iter()
        .zip(&spots)
        .map(|(def, spot)| {
            let mut bits = vec![0; mark_words];
            if marks > 0 && (def.kills || def.sets) {
                let p = &model.programs[def.owner];
                let plain = p.items[spot.item].renames.is_none();
                for (r, _reader) in readers.iter().enumerate().filter(|(_, reader)| {
                    if plain && p.items[reader.item].renames.is_none() {
                        let (a, b) = storage.spans[spot.item];
                        let (c, d) = storage.spans[reader.item];
                        if b <= c || d <= a {
                            return false;
                        }
                    }
                    covers(model, storage.spans, def, spot, reader.at, reader)
                }) {
                    put_range(&mut bits, mark(r, 0), storage.changes.len());
                }
            }
            bits
        })
        .collect();
    // The marks behind a node, from those before it.
    let mark_node = |x: usize, before: &Bits| -> Bits {
        let work = &works[x];
        if work.renews.is_some() {
            return vec![0; mark_words];
        }
        let mut now = before.clone();
        for (_, op) in &work.ordered {
            match *op {
                Op::Read(_) => {}
                Op::Write(d) => add(&mut now, &sets_marks[d]),
                Op::Change(c) => without(&mut now, &of_count[c]),
            }
        }
        // Several without an order: which of them is the last one is not known.
        if work.free_changes.is_empty() || one_write(storage, work).is_some() {
            work.free_writes.iter().for_each(|&d| add(&mut now, &sets_marks[d]));
        }
        work.free_changes.iter().for_each(|&c| without(&mut now, &of_count[c]));
        now
    };
    let mut is_reached: Vec<bool> = (0..n).map(|x| ways.preds[x].is_empty() || ways.entries.contains(&x)).collect();
    let mut todo: Vec<usize> = (0..n).filter(|&x| is_reached[x]).collect();
    while let Some(x) = todo.pop() {
        todo.extend(ways.succs[x].iter().copied().filter(|&s| !std::mem::replace(&mut is_reached[s], true)));
    }
    // They hold only if they do on every way, so it begins with all of them where no way has come to yet, and with none where control comes from outside.
    let marks_before = |x: usize, after: &[Option<Bits>]| -> Bits {
        if ways.preds[x].is_empty() || ways.entries.contains(&x) || !is_reached[x] {
            return vec![0; mark_words];
        }
        let mut now = vec![u64::MAX; mark_words];
        ways.preds[x].iter().filter_map(|&p| after[p].as_ref()).for_each(|bits| now.iter_mut().zip(bits).for_each(|(a, b)| *a &= b));
        now
    };
    let mut marked: Vec<Option<Bits>> = vec![None; n];
    let mut changes = marks > 0;
    while std::mem::take(&mut changes) {
        for &x in ways.order {
            let next = mark_node(x, &marks_before(x, &marked));
            if marked[x].as_ref() != Some(&next) {
                marked[x] = Some(next);
                changes = true;
            }
        }
    }

    let planes = 2 + storage.changes.len();
    let all_words = pieces.len().div_ceil(64);
    let most = (most_words / n.max(1) / planes).max(1);
    for chunk in (0..all_words).step_by(most) {
        let words = most.min(all_words - chunk);
        let (first, last) = (chunk * 64, ((chunk + words) * 64).min(pieces.len()));
        let local = |bits: &[usize]| bits.iter().filter(|&&b| (first..last).contains(&b)).map(|b| b - first).collect::<Vec<usize>>();
        let own: Vec<Vec<usize>> = bits_of.iter().map(|b| local(b)).collect();
        let mut own_names: Bits = vec![0; words];
        (first..last).filter(|&b| !spots[pieces[b].0].is_other).for_each(|b| put(&mut own_names, b - first));
        // The writes of the items which each count moves.
        let moves: Vec<Bits> = (0..storage.changes.len())
            .map(|c| {
                let mut bits = vec![0; words];
                (first..last).filter(|&b| counts_of[pieces[b].0].contains(&c)).for_each(|b| put(&mut bits, b - first));
                bits
            })
            .collect();
        // What each sure write covers, and what of that by the names.
        let mut covered: HashMap<(usize, Option<Bytes>, bool, bool), Rc<(Bits, Bits)>> = HashMap::new();
        let covers_of: Vec<Option<Rc<(Bits, Bits)>>> = storage
            .defs
            .iter()
            .zip(&spots)
            .map(|(def, spot)| {
                (def.kills || def.sets).then(|| {
                    let of = || {
                        let (mut all, mut same) = (vec![0; words], vec![0; words]);
                        for b in first..last {
                            let (d, bytes) = pieces[b];
                            if covers(model, storage.spans, def, spot, bytes, &spots[d]) {
                                put(&mut all, b - first);
                                if !spots[d].is_other && is_inside(&model.programs[spot.owner], storage.spans, spots[d].item, spot.item) {
                                    put(&mut same, b - first);
                                }
                            }
                        }
                        Rc::new((all, same))
                    };
                    covered.entry((def.item, def.at, def.kills, def.sets)).or_insert_with(of).clone()
                })
            })
            .collect();
        let end = |now: &mut Planes, d: usize| {
            if let Some(covered) = &covers_of[d] {
                now.end(&covered.0, &covered.1, &counts_of[d]);
            }
        };
        let changed_all = |now: &mut Planes, work: &Work| work.free_changes.iter().for_each(|&c| now.change(c, &moves[c]));
        let free_writes = |now: &mut Planes, work: &Work| {
            // Without a change among them their order does not matter: each ends what was there before the statement.
            if work.free_changes.is_empty() || one_write(storage, work).is_some() {
                work.free_writes.iter().for_each(|&d| end(now, d));
            }
            work.free_writes.iter().for_each(|&d| now.write(&own[d]));
        };
        let node = |x: usize, before: &Planes| -> Planes {
            let work = &works[x];
            let mut now = before.clone();
            match work.renews {
                Some(Renewed::All) => now.bits.fill(0),
                Some(Renewed::OwnNames) => (0..planes).for_each(|i| without(now.plane_mut(i), &own_names)),
                None => {}
            }
            if is_changed(work) && work.free_changes.is_empty() {
                for (_, op) in &work.ordered {
                    match *op {
                        Op::Read(_) => {}
                        Op::Write(d) => {
                            end(&mut now, d);
                            now.write(&own[d]);
                        }
                        Op::Change(c) => now.change(c, &moves[c]),
                    }
                }
                return now;
            }
            let ordered = || work.ordered.iter().filter_map(|(_, op)| if let Op::Write(d) = op { Some(*d) } else { None });
            ordered().for_each(|d| end(&mut now, d));
            ordered().for_each(|d| now.write(&own[d]));
            changed_all(&mut now, work);
            free_writes(&mut now, work);
            changed_all(&mut now, work);
            now
        };
        let before = |x: usize, after: &[Planes]| {
            let mut now = Planes::new(words, storage.changes.len());
            ways.preds[x].iter().for_each(|&p| add(&mut now.bits, &after[p].bits));
            now
        };
        let mut after: Vec<Planes> = vec![Planes::new(words, storage.changes.len()); n];
        let mut queued = vec![true; n];
        let mut again = true;
        while std::mem::take(&mut again) {
            for &x in ways.order {
                if !std::mem::take(&mut queued[x]) {
                    continue;
                }
                let next = node(x, &before(x, &after));
                if next != after[x] {
                    after[x] = next;
                    for &s in &ways.succs[x] {
                        queued[s] = true;
                        again = true;
                    }
                }
            }
        }
        // For each place which is read, the pieces with bytes in common by the names, those whose rooms meet, and those of the same item: asked once for all reads of it.
        let mut relations: Vec<Option<[Bits; 3]>> = vec![None; readers.len()];
        let mut look = |r: usize, now: &Planes, marks_now: &Bits, before: &Planes, x: usize| {
            let (reader, spot) = (&storage.reads[r], &storage.reads[r].spot);
            let [still, meets, of_item] = relations[kind_of[r]].get_or_insert_with(|| {
                let mut out = [vec![0; words], vec![0; words], vec![0; words]];
                let mut alike: Vec<Option<bool>> = vec![None; def_kinds.len()];
                for b in first..last {
                    let (d, bytes) = pieces[b];
                    let of = &spots[d];
                    let shares = *alike[def_kind[d]].get_or_insert_with(|| of.shares(model, spot));
                    let is_named = !of.is_other && !spot.is_other && of.owner == spot.owner && is_inside(&model.programs[of.owner], storage.spans, spot.item, of.item);
                    let is_there = of.at.is_none() || of.counts.is_empty() || matches!((of.at, spot.at), (Some(a), Some(b)) if a.0 <= b.0 && b.1 <= a.1);
                    let is = [shares && of.is_still_in(bytes, spot), meet(of.room_of(bytes), spot.room), is_named && is_there];
                    out.iter_mut().zip(is).filter(|(_, is)| *is).for_each(|(bits, _)| put(bits, b - first));
                }
                out
            });
            let asked = reader_counts(&count_of, spot);
            let is_covered = |c: usize| !spot.is_other && has(marks_now, mark(kind_of[r], c));
            for w in 0..words {
                let there = now.plane(0)[w];
                if there == 0 {
                    continue;
                }
                // A later write has taken the place of one which cannot be seen by its own name.
                let hidden = of_item[w] & !now.plane(1)[w];
                let by_room = there & meets[w] & !still[w] & !hidden;
                let mut seen = there & still[w] & !hidden;
                // What this statement writes itself is seen by the room only.
                let new = seen & !before.plane(0)[w];
                let mut rest = new;
                while rest != 0 {
                    let bit = rest.trailing_zeros() as usize;
                    rest &= rest - 1;
                    if storage.defs[pieces[first + w * 64 + bit].0].node == x {
                        seen &= !(1 << bit);
                    }
                }
                // By the room, if a count has changed since by which one of the two moves, and it is not written over by another name.
                let mut rest = by_room & (0..storage.changes.len()).fold(0, |all, c| all | now.plane(2 + c)[w]);
                while rest != 0 {
                    let bit = rest.trailing_zeros() as usize;
                    rest &= rest - 1;
                    let i = w * 64 + bit;
                    let counts = || counts_of[pieces[first + i].0].iter().chain(&asked);
                    if counts().any(|&c| has(now.plane(2 + c), i)) && !counts().all(|&c| is_covered(c)) {
                        seen |= 1 << bit;
                    }
                }
                while seen != 0 {
                    let bit = seen.trailing_zeros() as usize;
                    seen &= seen - 1;
                    out.insert((storage.defs[pieces[first + w * 64 + bit].0].node, x, reader.of.0, reader.of.1));
                }
            }
        };
        for (x, work) in works.iter().enumerate() {
            let has_reads = !work.once.is_empty() || !work.free_reads.is_empty() || work.ordered.iter().any(|(_, op)| matches!(op, Op::Read(_)));
            if !has_reads {
                continue;
            }
            let start = before(x, &after);
            let marks_start = marks_before(x, &marked);
            work.once.iter().for_each(|&r| look(r, &start, &marks_start, &start, x));
            let (mut now, mut marks_now) = (start.clone(), marks_start.clone());
            // Without a change each name is read as before the statement.
            if !is_changed(work) {
                work.ordered.iter().filter_map(|(_, op)| if let Op::Read(r) = op { Some(*r) } else { None }).chain(work.free_reads.iter().copied()).for_each(|r| look(r, &start, &marks_start, &start, x));
                continue;
            }
            for (_, op) in &work.ordered {
                match *op {
                    Op::Read(r) => look(r, &now, &marks_now, &start, x),
                    Op::Write(d) => {
                        end(&mut now, d);
                        now.write(&own[d]);
                        add(&mut marks_now, &sets_marks[d]);
                    }
                    Op::Change(c) => {
                        now.change(c, &moves[c]);
                        without(&mut marks_now, &of_count[c]);
                    }
                }
            }
            if work.free_reads.is_empty() {
                continue;
            }
            // No order: what was there before the statement and what is behind it, with all counts changed.
            let mut all = start.clone();
            let mut marks_all = marks_start.clone();
            add(&mut all.bits, &after[x].bits);
            let behind = mark_node(x, &marks_start);
            marks_all.iter_mut().zip(&behind).for_each(|(a, b)| *a &= b);
            for c in 0..storage.changes.len() {
                if work.free_changes.contains(&c) || work.ordered.iter().any(|(_, op)| *op == Op::Change(c)) {
                    all.change(c, &moves[c]);
                    without(&mut marks_all, &of_count[c]);
                }
            }
            work.free_reads.iter().for_each(|&r| look(r, &all, &marks_all, &start, x));
        }
    }
    out
}

/// The counts by which an item moves, of those which change.
fn reader_counts(count_of: &HashMap<Count, usize>, spot: &Spot) -> Vec<usize> {
    spot.counts.iter().filter_map(|c| count_of.get(c).copied()).collect()
}

/// The only write of a node whose parts have no order, if there is one.
fn one_write(storage: &Storage, work: &Work) -> Option<usize> {
    let mut items = work.free_writes.iter().map(|&d| (storage.defs[d].item, storage.defs[d].by.is_some()));
    let first = items.next()?;
    items.all(|x| x == first).then(|| work.free_writes[0])
}

/// The reads of a storage with their spots.
pub(crate) fn reader(model: &Model, moved: &[HashMap<usize, Moved>], read: Read, at: Option<Bytes>, place: Option<(usize, usize)>) -> Reader {
    let (node, owner, item, _, when) = read;
    // By the name of an item of the linkage section it can be anywhere in the storage.
    let spot = Spot::new(model, moved, place.unwrap_or((owner, item)), at, place.map(|_| (owner, item)));
    Reader { node, spot, when, of: (owner, item) }
}
