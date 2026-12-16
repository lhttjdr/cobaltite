//! Which parameters have to be the storage they are called with, and not a
//! copy of it.
//!
//! A copy is as good as long as nothing else can see the storage while the
//! program is executed. Something else can if it is passed twice, or if it is
//! GLOBAL and used by the program which is called, or by one which that calls.
//! If one of them changes it, the parameter becomes a `Cobol.Area` which is at
//! the place of the item, and that is in one too.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::ops::Range;

use cobaltite_ir as ir;
use cobaltite_ir::{Area, End, Operation, Place};
use cobaltite_semantics::{DataItem, ItemId};

use crate::areas::first_of;
use crate::calls::{changed_places, World};
use crate::nest::Program;
use crate::places::literal;
use crate::statements::overlaps;

/// Storage which has a name in a source unit.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Root {
    /// The first record with it.
    Record(ItemId),
    /// Of which program, and its name.
    Index(usize, String),
}

/// How a program uses some storage.
#[derive(Clone)]
struct Access {
    root: Root,
    addresses: Range<usize>,
    changes: bool,
}

#[derive(Default)]
pub(crate) struct Sharing {
    /// The outermost program around each.
    units: Vec<usize>,
    /// For each program and those in it: whether they use or change each
    /// parameter.
    pub parameters: Vec<Vec<(bool, bool)>>,
    /// The numbers of the parameters of each program which are shared.
    pub shared: Vec<HashSet<usize>>,
    /// The records which have to be areas for that, by the program which has
    /// them.
    pub areas: Vec<HashSet<ItemId>>,
    /// The numbers of the parameters of each program whose address is used: by ADDRESS OF,
    /// or as they are passed on to one whose address the program called uses. They are the
    /// storage of the argument, which has the address.
    pub addressed: Vec<HashSet<usize>>,
    /// The numbers of the parameters of each program which are where a pointer says, as the
    /// program gets the address of the argument.
    pub based: Vec<HashSet<usize>>,
    /// By the outermost program: records which can be the same storage.
    aliases: HashSet<(usize, ItemId, ItemId)>,
    /// What each program uses, also through those which it calls.
    accesses: Vec<Vec<Access>>,
    /// For records of files and those with REDEFINES.
    firsts: Vec<HashMap<ItemId, ItemId>>,
}

/// All which a place can be, whatever its subscripts are: the whole table if
/// they are not constants.
pub(crate) fn extent(items: &[DataItem], p: &Place) -> Place {
    let mut out = Place { subscripts: Vec::new(), ..p.clone() };
    let Some(item) = p.item.filter(|_| !p.subscripts.is_empty()) else { return out };
    let offsets = p.subscripts.iter().map(|s| Some((literal(&s.value)? - 1) as usize * s.stride));
    if let Some(offset) = offsets.sum::<Option<usize>>() {
        out.address += offset;
        return out;
    }
    let around: Vec<ItemId> = std::iter::successors(Some(item), |&i| items[i].parent).collect();
    let table = around.into_iter().rev().find(|&i| items[i].occurs.is_some());
    if let (Some(table), Some(inner)) = (table.and_then(|t| items[t].layout), items[item].layout) {
        out.address = p.address + table.offset as usize - inner.offset as usize;
        out.size = (table.size * table.occurrences) as usize;
    }
    out
}

fn record_of(items: &[DataItem], item: ItemId) -> ItemId {
    std::iter::successors(Some(item), |&i| items[i].parent).last().expect("at least itself")
}

fn touch(a: &Range<usize>, b: &Range<usize>) -> bool {
    a.start < b.end && b.start < a.end
}

impl World<'_> {
    /// Which program has a place which is used in another one.
    pub fn owner(&self, program: usize, area: Area) -> usize {
        let up = match area {
            Area::Outer(up) | Area::OuterParameter(up, _) => up,
            _ => 0,
        };
        (0..up).fold(program, |i, _| self.parents[i].expect("there are as many"))
    }

    fn root(&self, program: usize, p: &Place) -> Option<Root> {
        let owner = self.owner(program, p.area);
        let all = &self.all;
        match p.item {
            Some(i) => {
                let record = record_of(&all[owner].0.items, i);
                let firsts = &self.sharing.firsts[self.sharing.units[owner]];
                Some(Root::Record(firsts.get(&record).copied().unwrap_or(record)))
            }
            None => {
                let mut own = all[owner].0.own_indexes.clone();
                own.any(|i| all[owner].0.indexes[i].name == p.name).then(|| Root::Index(owner, p.name.clone()))
            }
        }
    }

    fn accesses_of(&self, program: usize) -> Vec<Access> {
        let (p, lowered) = self.all[program];
        let access = |place: &Place, changes: bool| {
            let x = extent(&p.items, place);
            let root = self.root(program, place)?;
            Some(Access { root, addresses: x.address..x.address + x.size, changes })
        };
        let used = crate::data::places(lowered).into_iter().filter_map(|p| access(p, false));
        let changed = changed_places(lowered).into_iter().filter_map(|p| access(p, true));
        let mut out: Vec<Access> = used.chain(changed).collect();
        // What is read goes to the records without a name in the statement.
        for (o, _) in lowered.blocks.iter().flat_map(|b| &b.operations) {
            let (Operation::Read { file, .. } | Operation::Return { file }) = o else { continue };
            let record = &lowered.files[*file].record;
            let first = Place { item: p.files[*file].records.first().copied(), ..record.clone() };
            out.extend(access(&first, true));
        }
        out
    }

    /// Finds what is shared. `calls` has what each program calls directly.
    pub fn find_sharing(&mut self, calls: &[BTreeSet<usize>]) {
        let all = self.all.clone();
        let count = all.len();
        let outermost = |i: usize| std::iter::successors(Some(i), |&i| self.parents[i]).last().expect("at least itself");
        let units: Vec<usize> = (0..count).map(outermost).collect();
        let mut firsts = vec![HashMap::new(); count];
        for (i, (p, lowered)) in all.iter().enumerate() {
            let records = p.own_items.clone().filter(|&r| p.items[r].parent.is_none());
            firsts[units[i]].extend(records.map(|r| (r, first_of(p, r))).filter(|(r, first)| r != first));
            for (f, _) in p.files.iter().zip(&lowered.files).filter(|(_, l)| l.outer.is_none()) {
                firsts[units[i]].extend(f.records.iter().map(|&r| (r, f.records[0])));
            }
        }
        self.sharing = Sharing { units, firsts, shared: vec![HashSet::new(); count], areas: vec![HashSet::new(); count], ..Default::default() };
        let direct: Vec<Vec<Access>> = (0..count).map(|i| self.accesses_of(i)).collect();
        let below: Vec<Vec<usize>> = (0..count).map(|i| (0..count).filter(|&j| self.is_in(j, i)).collect()).collect();
        for (i, (p, lowered)) in all.iter().enumerate() {
            let of = |n: usize| {
                let Some(item) = parameter_of(p, lowered, n) else { return (false, false) };
                let first = Root::Record(first_of(p, item));
                let mut all = below[i].iter().flat_map(|&j| &direct[j]).filter(|a| a.root == first).peekable();
                (all.peek().is_some(), all.any(|a| a.changes))
            };
            let found = (0..lowered.parameters.len()).map(of).collect();
            self.sharing.parameters.push(found);
        }
        let reached = |i: usize| self.reached[i].iter().copied().chain([i]).flat_map(|j| direct[j].clone()).collect();
        self.sharing.accesses = (0..count).map(reached).collect();
        self.find_addressed();

        // Those which call others before these, as a parameter can be passed on.
        let mut left: Vec<usize> = (0..count).collect();
        while let Some(at) = left.iter().position(|&i| !left.iter().any(|&j| j != i && calls[j].contains(&i))) {
            let program = left.remove(at);
            for b in &all[program].1.blocks {
                if let End::Call { program: name, arguments, .. } = &b.end {
                    for id in self.programs_called(program, name) {
                        self.find_shared(program, id, arguments);
                    }
                }
            }
        }
    }

    /// The parameters whose address is used, see [`Sharing::addressed`].
    fn find_addressed(&mut self) {
        let all = self.all.clone();
        let mut addressed = vec![HashSet::new(); all.len()];
        for (i, (_, lowered)) in all.iter().enumerate() {
            for (o, _) in lowered.blocks.iter().flat_map(|b| &b.operations) {
                if let Operation::Point { at: ir::Address::Of(Place { area: Area::Parameter(n), .. }), .. } = o {
                    addressed[i].insert(*n);
                }
            }
        }
        loop {
            let mut more = Vec::new();
            for (caller, (_, lowered)) in all.iter().enumerate() {
                for b in &lowered.blocks {
                    let End::Call { program: name, arguments, .. } = &b.end else { continue };
                    for id in self.programs_called(caller, name) {
                        for (n, a) in arguments.iter().enumerate() {
                            let is_addressed = all[id].1.based.iter().any(|b| b.parameter == Some(n)) || addressed[id].contains(&n);
                            if let (true, Area::Parameter(m)) = (is_addressed, a.place.area) {
                                if !addressed[caller].contains(&m) {
                                    more.push((caller, m));
                                }
                            }
                        }
                    }
                }
            }
            if more.is_empty() {
                break;
            }
            more.into_iter().for_each(|(i, n)| {
                addressed[i].insert(n);
            });
        }
        self.sharing.addressed = addressed;
        self.sharing.based = all.iter().map(|(_, lowered)| lowered.based.iter().filter_map(|b| b.parameter).collect()).collect();
    }

    /// Whether a program is another one, or in it.
    pub fn is_in(&self, program: usize, other: usize) -> bool {
        std::iter::successors(Some(program), |&i| self.parents[i]).any(|i| i == other)
    }

    fn find_shared(&mut self, caller: usize, id: usize, arguments: &[ir::Argument]) {
        let all = self.all.clone();
        let (there, lowered) = all[id];
        let unit = self.sharing.units[id];
        let parameters = self.sharing.parameters[id].clone();
        // A parameter whose address the program uses is at the place of the argument, which
        // so has an address: its record is in an area.
        for (n, a) in arguments.iter().enumerate() {
            let is_based = lowered.based.iter().any(|b| b.parameter == Some(n));
            if let (true, Some(Root::Record(root))) = (is_based, self.root(caller, &a.place)) {
                let owner = self.owner(caller, a.place.area);
                self.sharing.areas[owner].insert(root);
            }
        }
        let items = &all[caller].0.items;
        let known = |(n, a): (usize, &ir::Argument)| {
            let (is_used, changes) = *parameters.get(n)?;
            let Some(Root::Record(root)) = self.root(caller, &a.place).filter(|_| is_used) else { return None };
            let x = extent(items, &a.place);
            let own = first_of(there, parameter_of(there, lowered, n)?);
            Some((n, root, own, x.address..x.address + x.size, changes, self.owner(caller, a.place.area)))
        };
        let passed: Vec<_> = arguments.iter().enumerate().filter_map(known).collect();
        let is_near = self.sharing.units[caller] == unit;
        let (mut shared, mut aliases) = (HashSet::new(), HashSet::new());
        for (i, (_, root, own, addresses, changes, _)) in passed.iter().enumerate() {
            for (j, (_, root2, own2, addresses2, changes2, _)) in passed.iter().enumerate().skip(i + 1) {
                let same = if root == root2 { touch(addresses, addresses2) } else { self.can_be_same(caller, *root, *root2) };
                if same && (*changes || *changes2) {
                    shared.extend([i, j]);
                    aliases.insert((unit, *own, *own2));
                }
            }
            for a in self.sharing.accesses[id].iter().filter(|a| is_near && (*changes || a.changes)) {
                let Root::Record(other) = a.root else { continue };
                // Its own are not those of the caller.
                let is_own = (0..all.len()).any(|j| self.is_in(j, id) && all[j].0.has(other));
                let same = if *root == other { touch(addresses, &a.addresses) } else { self.can_be_same(caller, *root, other) };
                if !is_own && same {
                    shared.insert(i);
                    aliases.insert((unit, *own, other));
                }
            }
        }
        // A parameter whose address is used is the storage of the argument.
        let addressed = self.sharing.addressed[id].clone();
        for (n, a) in arguments.iter().enumerate().filter(|(n, _)| addressed.contains(n)) {
            let Some(own) = parameter_of(there, lowered, n) else { continue };
            self.sharing.shared[id].insert(n);
            self.sharing.areas[id].insert(first_of(there, own));
            if let Some(Root::Record(root)) = self.root(caller, &a.place) {
                let owner = self.owner(caller, a.place.area);
                self.sharing.areas[owner].insert(root);
            }
        }
        // Storage where a pointer says can be freed, or be somewhere else, during the call: the
        // parameter is that storage.
        for (i, (_, root, _, _, _, owner)) in passed.iter().enumerate() {
            if all[*owner].1.based.iter().any(|b| b.record == *root) {
                shared.insert(i);
            }
        }
        for i in shared {
            let (n, root, own, _, _, owner) = &passed[i];
            self.sharing.shared[id].insert(*n);
            self.sharing.areas[id].insert(*own);
            self.sharing.areas[*owner].insert(*root);
            if is_near {
                aliases.insert((unit, *own, *root));
            }
        }
        self.sharing.aliases.extend(aliases);
    }

    /// Whether two records of the unit of a program can be the same storage,
    /// as one of them is a parameter.
    fn can_be_same(&self, program: usize, a: ItemId, b: ItemId) -> bool {
        let unit = self.sharing.units[program];
        self.sharing.aliases.contains(&(unit, a, b)) || self.sharing.aliases.contains(&(unit, b, a))
    }

    /// Whether two places in a program can be the same storage.
    pub fn can_overlap(&self, program: usize, a: &Place, b: &Place) -> bool {
        let items = &self.all[program].0.items;
        if a.area == b.area && overlaps(&extent(items, a), &extent(items, b)) {
            return true;
        }
        match (self.root(program, a), self.root(program, b)) {
            (Some(Root::Record(x)), Some(Root::Record(y))) => self.can_be_same(program, x, y),
            _ => false,
        }
    }

    /// Whether another program which this one calls can change an item which
    /// is not passed to it, or it has several names.
    pub fn is_changed_by_call(&self, program: usize, called: &ir::Operand, p: &Place) -> bool {
        let Some(root) = self.root(program, p) else { return false };
        let x = extent(&self.all[program].0.items, p);
        self.programs_called(program, called).into_iter().filter(|&id| self.sharing.units[id] == self.sharing.units[program]).any(|id| {
            let mut changes = self.sharing.accesses[id].iter().filter(|a| a.changes);
            changes.any(|a| a.root == root && touch(&a.addresses, &(x.address..x.address + x.size)))
        }) || self.has_aliases(program, p)
    }

    pub fn has_aliases(&self, program: usize, p: &Place) -> bool {
        let unit = self.sharing.units[program];
        let Some(Root::Record(root)) = self.root(program, p) else { return false };
        self.sharing.aliases.iter().any(|&(u, a, b)| u == unit && (a == root || b == root))
    }
}

/// The item of a parameter.
pub(crate) fn parameter_of(p: &Program, lowered: &ir::Program, n: usize) -> Option<ItemId> {
    let name = &lowered.parameters[n];
    p.own_items.clone().find(|&i| {
        let item = &p.items[i];
        item.section == cobaltite_semantics::Section::Linkage
            && item.parent.is_none()
            && item.name.as_ref().is_some_and(|x| x.eq_ignore_ascii_case(name))
    })
}
