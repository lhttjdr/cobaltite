//! Which parameters have to be the storage they are called with, and not a
//! copy of it.
//!
//! A copy is as good as long as nothing else can see the storage while the
//! program is executed. Something else can if it is passed twice, or if it has
//! a name in the program or method which is called, or in one which that calls:
//! GLOBAL, EXTERNAL, data of the object, or WORKING-STORAGE of a program which
//! is called again. If one of them changes it, the parameter becomes a
//! `Cobol.Area` which is at the place of the item, and that is in one too.
//!
//! A record which is where a pointer says can be any storage whose address some program takes, and any other such record:
//! what a pointer has is not followed (`by_pointer`).

use std::collections::{BTreeSet, HashMap, HashSet};
use std::ops::Range;

use cobaltite_ir as ir;
use cobaltite_ir::{Area, End, Operand, Operation, Passing, Place};
use cobaltite_runtime::Kind;
use cobaltite_semantics::{DataItem, ItemId};

use crate::areas::first_of;
use crate::calls::{changed_in, World};
use crate::executed::{Piece, Running};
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

/// The same for all programs of the run: an EXTERNAL record, or that of an EXTERNAL file, is one storage in all of them.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Storage {
    /// The outermost program, and the first record with it.
    Record(usize, ItemId),
    /// Of which program, and its name.
    Index(usize, String),
    /// Whether it is of a file, and its name.
    External(String),
}

/// Which bytes of a storage something can be.
type Held = (Storage, Range<usize>);

/// How a program uses some storage.
#[derive(Clone)]
struct Access {
    /// Which program.
    program: usize,
    root: Root,
    storage: Storage,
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
    /// [MF] The same for the item of RETURNING of each program, whose number is the one after those (`parameter_of`).
    returning: Vec<(bool, bool)>,
    /// [MF] The numbers of the parameters of each program with a table whose subscripts can lead to what is behind it, so that they have
    /// to be the storage which the program is called with (`places::reaches_record`).
    pub reaching: Vec<HashSet<usize>>,
    /// The numbers of the parameters of each program which are shared.
    pub shared: Vec<HashSet<usize>>,
    /// The records which have to be areas for that, by the program which has
    /// them.
    pub areas: Vec<HashSet<ItemId>>,
    /// The numbers of the parameters of each program whose address is used: by ADDRESS OF,
    /// or as they are passed on to one whose address the program called uses. They are the
    /// storage of the argument, which has the address. Also those with OCCURS UNBOUNDED, and those which get such a group.
    pub addressed: Vec<HashSet<usize>>,
    /// [MF] The numbers of the parameters of each program of which a part can go beyond the end, there or in a program to
    /// which they are passed on (`cobaltite_ir::Part::can_leave_item`): they are the storage of the argument, and know where
    /// the piece which that is in ends.
    pub behind: Vec<HashSet<usize>>,
    /// The numbers of the parameters of each program which are where a pointer says, as the
    /// program gets the address of the argument.
    pub based: Vec<HashSet<usize>>,
    /// By the outermost program: the records with an SQLCA which its program moves or passes as a whole, or whose SQLWARN it reads, and those
    /// which get its characters from them, by MOVE or as parameters, or whose storage a program called has as its SQLCA.
    /// What EXEC SQL leaves not known in it goes with the characters, which only areas know (`unknown.rs`).
    sqlca: HashSet<(usize, ItemId)>,
    /// The storage which each parameter can be, but for that of the program itself, with the item of RETURNING after them.
    held: Vec<Vec<Vec<Held>>>,
    /// The storage into which each program puts characters, and not numbers (`areas::set_as_characters`), with that program.
    characters: Vec<(usize, Held)>,
    /// The records which are where a pointer says, but for the parameters of sections.
    pointed: HashSet<Storage>,
    /// The storage whose address some program takes, or a parameter gets which is where its argument is.
    with_address: HashSet<Storage>,
    /// The calls which give an object reference to a parameter which would have to be shared: caller, program or method, and
    /// the number of the parameter. An object reference is no `Cobol.Area`, so they are refused.
    objects: HashSet<(usize, usize, usize)>,
    /// The programs and methods, and the GLOBAL declaratives which programs in others perform (`executed.rs`).
    pieces: Vec<Piece>,
    /// The pieces which each can execute, also through others, but for what the class library calls.
    reached: Vec<BTreeSet<usize>>,
    /// By the outermost program: records which can be the same storage.
    aliases: HashSet<(usize, ItemId, ItemId)>,
    /// What can be called or cancelled while it is running.
    pub running: Running,
    /// What each piece uses itself.
    accesses: Vec<Vec<Access>>,
    /// It, and all which it reaches, also through what the class library calls back: whose accesses count for a call of it.
    executed: Vec<BTreeSet<usize>>,
    /// For records of files and those with REDEFINES.
    firsts: Vec<HashMap<ItemId, ItemId>>,
}

impl Sharing {
    /// [MF] Whether a program or method, or one in it, can change its item of RETURNING.
    pub fn sets_returning(&self, id: usize) -> bool {
        self.returning[id].1
    }

    pub fn piece(&self, i: usize) -> &Piece {
        &self.pieces[i]
    }

    /// The pieces which a program or method can execute, also through others: by CALL, by INVOKE with its name, and the
    /// GLOBAL declaratives which are performed for its files.
    pub fn reached(&self, id: usize) -> &BTreeSet<usize> {
        &self.reached[id]
    }
}

/// Where bytes end whose end only the run knows: further than any storage.
const OPEN: usize = 1 << 40;

/// All which a place can be, whatever its subscripts are: the whole table if
/// they are not constants. [MF] With NOBOUND and NOBOUNDOPT that is the whole record, and a part which can go beyond its item
/// is all from there on.
pub(crate) fn extent(items: &[DataItem], p: &Place) -> Place {
    let out = extent_of_item(items, p);
    match p.part.as_ref().is_some_and(|part| part.can_leave_item) {
        true => Place { size: OPEN, ..out },
        false => out,
    }
}

fn extent_of_item(items: &[DataItem], p: &Place) -> Place {
    let mut out = Place { subscripts: Vec::new(), ..p.clone() };
    if let Some(within) = p.subscripts.iter().find_map(|s| s.within).filter(|_| crate::places::reaches_record(p)) {
        out.address = within.from;
        // Of a parameter it is not known how long it is.
        out.size = (within.to - within.from).min(OPEN);
        return out;
    }
    let Some(item) = p.item.filter(|_| !p.subscripts.is_empty()) else { return out };
    let offsets = p.subscripts.iter().map(|s| isize::try_from(literal(&s.value)? - 1).ok()?.checked_mul(s.stride as isize));
    if let Some(offset) = offsets.sum::<Option<isize>>() {
        // [MF] An occurrence 0 is before the table: with RDW, T(0) is the length of the record (HRCDRHCDIR95).
        out.address = p.address.saturating_add_signed(offset);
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
            Area::Outer(up) | Area::OuterParameter(up, _) | Area::OuterBased(up, _) => up,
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

    fn storage(&self, program: usize, p: &Place) -> Option<Storage> {
        if let Area::External(n) = p.area {
            let (lowered, e) = (self.all[program].1, self.all[program].1.externals.get(n.own)?);
            return Some(Storage::External(cobaltite_ir::externals::key(self.all.iter().map(|a| a.1), lowered, e)));
        }
        Some(match self.root(program, p)? {
            Root::Record(record) => Storage::Record(self.sharing.units[program], record),
            Root::Index(owner, name) => Storage::Index(owner, name),
        })
    }

    /// The storage which a place can be: that which has its name, and if it is of a parameter also that of each argument.
    fn held_by(&self, program: usize, p: &Place) -> Vec<Held> {
        let x = extent(&self.all[program].0.items, p);
        let own = self.storage(program, p).map(|s| (s, x.address..x.address + x.size));
        let given = match p.area {
            Area::Parameter(n) | Area::OuterParameter(_, n) => self.sharing.held[self.owner(program, p.area)].get(n).cloned().unwrap_or_default(),
            _ => Vec::new(),
        };
        let part = given.into_iter().map(|(s, r)| {
            let start = r.start + x.address;
            (s, start..r.end.min(start + x.size))
        });
        own.into_iter().chain(part.filter(|(_, r)| !r.is_empty())).collect()
    }

    /// What each CALL and INVOKE of a program gives to the programs and methods which it can be for: their numbers, and the
    /// arguments with the numbers of the parameters. [MF] The item of RETURNING of the header is one more.
    fn given_by(&self, program: usize) -> Vec<(usize, Vec<(usize, &Place)>)> {
        let mut out = Vec::new();
        for b in &self.all[program].1.blocks {
            let (called, arguments, returning) = match &b.end {
                End::Call { program: name, arguments, returning, .. } => (self.programs_called(program, name), arguments, returning.as_ref()),
                End::Invoke(i) => match &i.cobol {
                    Some(arguments) => (self.methods_invoked(program, i), arguments, Some(&i.returning)),
                    None => continue,
                },
                _ => continue,
            };
            let returned = if let Some(ir::Returning::Item(to)) = returning { Some(to) } else { None };
            // An object reference after RETURNING is always copied (`give_returning`).
            let returned = returned.filter(|to| !matches!(&*to.kind, Kind::Object));
            for id in called {
                let to = self.all[id].1;
                let mut given: Vec<(usize, &Place)> = arguments.iter().take(to.parameters.len()).map(|a| &a.place).enumerate().collect();
                given.extend(returned.filter(|_| to.returning_storage.is_some()).map(|r| (to.parameters.len(), r)));
                out.push((id, given));
            }
        }
        out
    }

    /// Finds [`Sharing::held`]: what is given to the parameters, also when they are passed on.
    fn find_held(&mut self) {
        let count = self.all.len();
        self.sharing.held = self.all.iter().map(|(_, l)| vec![Vec::new(); l.parameters.len() + 1]).collect();
        loop {
            let mut more = false;
            for caller in 0..count {
                let found: Vec<(usize, usize, Vec<Held>)> = {
                    let given = self.given_by(caller).into_iter();
                    given.flat_map(|(id, all)| all.into_iter().map(move |(n, a)| (id, n, a))).map(|(id, n, a)| (id, n, self.held_by(caller, a))).collect()
                };
                for (id, n, all) in found {
                    let is_open = self.sharing.behind[id].contains(&n);
                    let held = &mut self.sharing.held[id][n];
                    for mut h in all {
                        // A part goes beyond the argument there (`find_behind`).
                        if is_open {
                            h.1.end = OPEN;
                        }
                        // One in another says nothing more. A program which passes on a later part of what it gets would else find
                        // new ones without end.
                        if !held.iter().any(|(s, r)| *s == h.0 && r.start <= h.1.start && h.1.end <= r.end) {
                            held.push(h);
                            more = true;
                        }
                    }
                }
            }
            if !more {
                return;
            }
        }
    }

    /// Finds [`Sharing::characters`]: those of parameters are also in the storage of the arguments.
    fn find_characters(&mut self) {
        let mut out: Vec<(usize, Held)> = Vec::new();
        for (i, (p, lowered)) in self.all.iter().enumerate() {
            let places = lowered.blocks.iter().flat_map(|b| &b.operations).flat_map(|(o, _)| crate::areas::set_as_characters(p, o));
            out.extend(places.filter(|q| q.item.is_some()).flat_map(|q| self.held_by(i, q)).map(|h| (i, h)));
        }
        self.sharing.characters = out;
    }

    /// Whether another program, not one in it, puts characters into these bytes of a record of a program.
    pub fn gets_characters(&self, program: usize, record: ItemId, bytes: &Range<usize>) -> bool {
        let unit = self.sharing.units[program];
        let first = self.sharing.firsts[unit].get(&record).copied().unwrap_or(record);
        let storage = Storage::Record(unit, first);
        self.sharing.characters.iter().any(|(by, (s, r))| *s == storage && touch(r, bytes) && !self.is_in(*by, program))
    }

    /// Finds [`Sharing::pointed`] and [`Sharing::with_address`]. That of a record counts for all of it, as a pointer can be
    /// moved in it, and what is described where it says can be longer.
    fn find_pointed(&mut self) {
        let all = self.all.clone();
        let (mut pointed, mut with_address) = (HashSet::new(), HashSet::new());
        for (i, (p, lowered)) in all.iter().enumerate() {
            for b in lowered.based.iter().filter(|b| !crate::pointers::is_parameter_of_section(p, b.records[0])) {
                let firsts = &self.sharing.firsts[self.sharing.units[i]];
                pointed.insert(Storage::Record(self.sharing.units[i], firsts.get(&b.records[0]).copied().unwrap_or(b.records[0])));
            }
            let mut add = |place: &Place| with_address.extend(self.held_by(i, place).into_iter().map(|(s, _)| s));
            crate::pointers::addressed_places(p, lowered).iter().for_each(&mut add);
            for (id, given) in self.given_by(i) {
                given.into_iter().filter(|(n, _)| all[id].1.based.iter().any(|b| b.parameter == Some(*n))).for_each(|(_, a)| add(a));
            }
        }
        self.sharing.pointed = pointed;
        self.sharing.with_address = with_address;
    }

    /// Whether two storages with different names can be the same, as one of them is where a pointer says.
    fn by_pointer(&self, a: &Storage, b: &Storage) -> bool {
        let is_pointed = |s: &Storage| self.sharing.pointed.contains(s);
        let is_there = |s: &Storage| is_pointed(s) || self.sharing.with_address.contains(s);
        a != b && (is_pointed(a) && is_there(b) || is_pointed(b) && is_there(a))
    }

    /// Whether a record of a program can be changed through a pointer: it is where one says, or has an address while there
    /// are such records.
    pub fn is_at_address(&self, program: usize, record: ItemId) -> bool {
        let unit = self.sharing.units[program];
        let first = self.sharing.firsts[unit].get(&record).copied().unwrap_or(record);
        let storage = Storage::Record(unit, first);
        self.sharing.pointed.contains(&storage) || !self.sharing.pointed.is_empty() && self.sharing.with_address.contains(&storage)
    }

    /// Whether two places of a program can be the same storage because of a pointer.
    pub fn can_overlap_by_pointer(&self, program: usize, a: &Place, b: &Place) -> bool {
        self.held_by(program, a).iter().any(|(x, _)| self.held_by(program, b).iter().any(|(y, _)| self.by_pointer(x, y)))
    }

    /// Whether a place which is one of `held` can be what an access is for.
    fn is_held(held: &[Held], a: &Access) -> bool {
        held.iter().any(|(s, r)| *s == a.storage && touch(r, &a.addresses))
    }

    fn accesses_of(&self, piece: &Piece) -> Vec<Access> {
        let (program, blocks) = (piece.program, self.blocks_of(piece));
        let (p, lowered) = self.all[program];
        let access = |place: &Place, changes: bool| {
            let x = extent(&p.items, place);
            let (root, storage) = (self.root(program, place)?, self.storage(program, place)?);
            Some(Access { program, root, storage, addresses: x.address..x.address + x.size, changes })
        };
        let used = crate::data::places_in(lowered, &blocks).into_iter().filter_map(|p| access(p, false));
        let changed = changed_in(lowered, &blocks).into_iter().filter_map(|p| access(p, true));
        let mut out: Vec<Access> = Vec::new();
        let mut known = HashSet::new();
        // One for each place, and one more if it is changed, however often the program names it.
        out.extend(used.chain(changed).filter(|a| known.insert((a.storage.clone(), a.root.clone(), a.addresses.clone(), a.changes))));
        // What is read goes to the records without a name in the statement.
        for (o, _) in blocks.iter().flat_map(|b| &b.operations) {
            let (Operation::Read { file, .. } | Operation::Return { file }) = o else { continue };
            let record = &lowered.files[*file].record;
            let first = Place { item: p.files[*file].records.first().copied(), ..record.clone() };
            out.extend(access(&first, true));
        }
        out
    }

    /// What is used while a program or method is executed, with the piece which does it.
    fn accesses(&self, id: usize) -> impl Iterator<Item = (usize, &Access)> {
        self.sharing.executed[id].iter().flat_map(|&j| self.sharing.accesses[j].iter().map(move |a| (j, a)))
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
            // SAME RECORD AREA: the records of all of these files are one area, that of the one which is described first.
            let shares = |l: &ir::File| l.outer.is_none() && l.shares_record;
            for (_, l) in p.files.iter().zip(&lowered.files).filter(|(_, l)| shares(l)) {
                let at = (&l.record.area, l.record.address);
                let together = || p.files.iter().zip(&lowered.files).filter(|(_, x)| shares(x) && (&x.record.area, x.record.address) == at).map(|(g, _)| g);
                if let Some(first) = together().filter_map(|g| g.records.first().copied()).min() {
                    firsts[units[i]].extend(together().flat_map(|g| g.records.iter().map(|&r| (r, first))));
                }
            }
        }
        self.sharing = Sharing { units, firsts, shared: vec![HashSet::new(); count], areas: vec![HashSet::new(); count], ..Default::default() };
        let (pieces, mut next) = self.find_pieces(calls);
        let direct: Vec<Vec<Access>> = pieces.iter().map(|p| self.accesses_of(p)).collect();
        let below: Vec<Vec<usize>> = (0..count).map(|i| (0..count).filter(|&j| self.is_in(j, i)).collect()).collect();
        for (i, (p, lowered)) in all.iter().enumerate() {
            let of = |n: usize| {
                // [MF] It gets what the argument has when the program starts, and nothing goes back.
                if is_copied(lowered, n) {
                    return (false, false);
                }
                let Some(item) = parameter_of(p, lowered, n) else { return (false, false) };
                let first = Root::Record(first_of(p, item));
                let mut all = below[i].iter().flat_map(|&j| &direct[j]).filter(|a| a.root == first).peekable();
                (all.peek().is_some(), all.any(|a| a.changes))
            };
            let found = (0..lowered.parameters.len()).map(of).collect();
            self.sharing.parameters.push(found);
            self.sharing.returning.push(of(lowered.parameters.len()));
        }
        self.sharing.reached = (0..pieces.len()).map(|i| crate::calls::reached_from(i, &next)).collect();
        // The class library can call any method or program of the run back.
        let written = next.clone();
        next.iter_mut().zip(&pieces).filter(|(_, p)| self.is_library_calling(p)).for_each(|(n, _)| n.extend(0..count));
        let mut executed: Vec<BTreeSet<usize>> = (0..pieces.len()).map(|i| crate::calls::reached_from(i, &next)).collect();
        self.sharing.running = self.find_running(&pieces, &written, &executed);
        executed.iter_mut().enumerate().for_each(|(i, all)| {
            all.insert(i);
        });
        self.sharing.executed = executed;
        self.sharing.pieces = pieces;
        self.sharing.accesses = direct;
        self.find_behind();
        self.find_held();
        self.find_characters();
        self.find_pointed();
        self.find_addressed();
        self.find_reaching();
        self.find_sqlca();

        // What is found for one call can count for another one, as a parameter can be passed on.
        loop {
            let size = |s: &Sharing| {
                let shared = s.shared.iter().map(HashSet::len).sum::<usize>() + s.areas.iter().map(HashSet::len).sum::<usize>();
                shared + s.aliases.len() + s.objects.len()
            };
            let before = size(&self.sharing);
            for program in 0..count {
                let given: Vec<(usize, Vec<(usize, Place)>)> = self.given_by(program).into_iter().map(|(id, g)| (id, g.into_iter().map(|(n, p)| (n, p.clone())).collect())).collect();
                for (id, given) in given {
                    self.find_shared(program, id, &given);
                }
            }
            if size(&self.sharing) == before {
                break;
            }
        }
        self.share_passed_on();
    }

    /// A recursive program has one object, whose own storage for a parameter is given back after a call of it (`recursion.rs`),
    /// with what it had before. So a parameter which it passes on to one which is shared is shared as well: then each call
    /// has storage of its own for it, if not that of an argument.
    fn share_passed_on(&mut self) {
        let all = self.all.clone();
        loop {
            let mut more = Vec::new();
            for (caller, (there, lowered)) in all.iter().enumerate().filter(|(_, (_, l))| l.is_recursive) {
                for b in &lowered.blocks {
                    let End::Call { program: name, arguments, returning, .. } = &b.end else { continue };
                    for id in self.programs_called(caller, name) {
                        let mut given: Vec<(usize, &Place)> = arguments.iter().take(all[id].1.parameters.len()).map(|a| &a.place).enumerate().collect();
                        if let Some(ir::Returning::Item(to)) = returning {
                            given.push((all[id].1.parameters.len(), to));
                        }
                        for (n, a) in given {
                            let Area::Parameter(m) = a.area else { continue };
                            if self.sharing.shared[id].contains(&n) && !self.sharing.shared[caller].contains(&m) {
                                more.extend(parameter_of(there, lowered, m).map(|own| (caller, m, first_of(there, own))));
                            }
                        }
                    }
                }
            }
            if more.is_empty() {
                break;
            }
            for (caller, m, own) in more {
                self.sharing.shared[caller].insert(m);
                self.sharing.areas[caller].insert(own);
            }
        }
    }

    /// The methods written in COBOL which an INVOKE can be for: all with its name, as in `Translator::invoke`.
    pub(crate) fn methods_invoked(&self, program: usize, invoke: &ir::Invoke) -> Vec<usize> {
        let name = match &invoke.method {
            Some(ir::Operand::Text(name)) => crate::encoded::literal_name(self.all[program].1, name).ok(),
            _ => None,
        };
        let is_it = |id: &usize| match self.unit(*id) {
            ir::Unit::Method(m) => name.as_ref().is_none_or(|n| m.name.eq_ignore_ascii_case(n.as_str())),
            _ => false,
        };
        (0..self.all.len()).filter(is_it).collect()
    }

    /// Finds [`Sharing::reaching`].
    fn find_reaching(&mut self) {
        let all = self.all.clone();
        let mut reaching = vec![HashSet::new(); all.len()];
        for (i, (_, lowered)) in all.iter().enumerate() {
            for p in crate::data::places(lowered).into_iter().filter(|p| crate::places::reaches_record(p)) {
                if let Area::Parameter(n) | Area::OuterParameter(_, n) = p.area {
                    reaching[self.owner(i, p.area)].insert(n);
                }
            }
        }
        self.sharing.reaching = reaching;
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
                // REF of SET DESCRIPTOR keeps the address of the argument (`CobolSql.Memory.kept`).
                if let Operation::Sql(s) = o {
                    addressed[i].extend(crate::sql::held_places(s, lowered).into_iter().filter_map(|p| match p.area {
                        Area::Parameter(n) => Some(n),
                        _ => None,
                    }));
                }
            }
        }
        // One with OCCURS UNBOUNDED has no size of its own: it is the storage of its argument, with the size of that. So is
        // one which gets such a group.
        for (i, (p, lowered)) in all.iter().enumerate() {
            let is_unbounded = |n: &usize| parameter_of(p, lowered, *n).is_some_and(|r| p.is_unbounded_group(r));
            addressed[i].extend((0..lowered.parameters.len()).filter(is_unbounded));
            for b in &lowered.blocks {
                let End::Call { program: name, arguments, .. } = &b.end else { continue };
                let given: Vec<usize> = arguments.iter().enumerate().filter(|(_, a)| a.place.item.is_some_and(|i| p.is_unbounded_group(i))).map(|(n, _)| n).collect();
                for id in self.programs_called(i, name) {
                    addressed[id].extend(given.iter().copied().filter(|&n| n < all[id].1.parameters.len()));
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

    /// The parameters which a part goes beyond, see [`Sharing::behind`].
    fn find_behind(&mut self) {
        let all = self.all.clone();
        let mut behind = vec![HashSet::new(); all.len()];
        let of = |world: &Self, i: usize, p: &Place| match p.area {
            Area::Parameter(n) | Area::OuterParameter(_, n) => Some((world.owner(i, p.area), n)),
            _ => None,
        };
        let is_pointed = |p: &Place| matches!(p.area, Area::Based(_) | Area::OuterBased(..));
        // Those whose address a program puts into a pointer, as PERFORM does for a section with parameters: what is there can be
        // passed to a program of which a part goes beyond it.
        let mut pointed = vec![Vec::new(); all.len()];
        let mut passes_pointed = vec![false; all.len()];
        for (i, (_, lowered)) in all.iter().enumerate() {
            let blocks: Vec<_> = lowered.blocks.iter().collect();
            let places = crate::data::places_in(lowered, &blocks).into_iter().chain(changed_in(lowered, &blocks));
            for p in places.filter(|p| p.part.as_ref().is_some_and(|part| part.can_leave_item)) {
                if let Some((owner, n)) = of(self, i, p) {
                    behind[owner].insert(n);
                }
            }
            for (o, _) in lowered.blocks.iter().flat_map(|b| &b.operations) {
                if let Operation::Point { at: ir::Address::Of(p), .. } = o {
                    pointed[i].extend(of(self, i, p));
                }
            }
        }
        loop {
            let mut more = Vec::new();
            for caller in 0..all.len() {
                for (id, given) in self.given_by(caller) {
                    for (_, a) in given.into_iter().filter(|(n, _)| behind[id].contains(n)) {
                        passes_pointed[caller] |= is_pointed(a);
                        more.extend(of(self, caller, a));
                    }
                }
                if passes_pointed[caller] {
                    more.extend(pointed[caller].iter().copied());
                }
            }
            more.retain(|(owner, m)| !behind[*owner].contains(m));
            if more.is_empty() {
                break;
            }
            more.into_iter().for_each(|(i, n)| {
                behind[i].insert(n);
            });
        }
        self.sharing.behind = behind;
    }

    /// The record which a place of a program is in, with the outermost program around it.
    fn record_with(&self, program: usize, p: &Place) -> Option<(usize, ItemId)> {
        match self.root(program, p)? {
            Root::Record(record) => Some((self.sharing.units[program], record)),
            Root::Index(..) => None,
        }
    }

    /// Whether a place can have characters of an SQLCA which are not known, see [`Sharing::sqlca`].
    pub fn has_sqlca(&self, program: usize, p: &Place) -> bool {
        self.record_with(program, p).is_some_and(|r| self.sharing.sqlca.contains(&r))
    }

    /// Finds the records of [`Sharing::sqlca`]. The copies are areas, and a parameter which is passed BY REFERENCE is
    /// the storage of its argument, so that a CALL does not read it.
    fn find_sqlca(&mut self) {
        let all = self.all.clone();
        for (i, (_, lowered)) in all.iter().enumerate().filter(|(_, (_, l))| l.sql_area.passes_sqlca || l.sql_area.reads_warnings) {
            let record = lowered.sql_area.code.as_ref().and_then(|c| self.record_with(i, c));
            self.sharing.sqlca.extend(record);
        }
        // A MOVE of a number of it alone, as SQLERRD(3), to an item of the program moves it on too (`moves_number`).
        for (i, (_, lowered)) in all.iter().enumerate() {
            for (o, _) in lowered.blocks.iter().flat_map(|b| &b.operations) {
                if let Operation::Move { from: Operand::Item(from), to } = o {
                    if to.iter().any(|t| ir::unknown::moves_number(lowered, from, t)) {
                        self.sharing.sqlca.extend(self.record_with(i, from));
                    }
                }
            }
        }
        loop {
            let before = self.sharing.sqlca.len();
            for (i, (_, lowered)) in all.iter().enumerate() {
                for b in &lowered.blocks {
                    for (o, _) in &b.operations {
                        let Operation::Move { from: Operand::Item(from), to } = o else { continue };
                        if ir::unknown::moved(o, lowered).is_none() || !self.has_sqlca(i, from) {
                            continue;
                        }
                        for t in to {
                            let Some(copy) = self.record_with(i, t) else { continue };
                            if self.sharing.sqlca.insert(copy) {
                                let owner = self.owner(i, t.area);
                                self.sharing.areas[owner].insert(copy.1);
                            }
                        }
                    }
                    let End::Call { program: name, arguments, .. } = &b.end else { continue };
                    for id in self.programs_called(i, name) {
                        let (there, called) = all[id];
                        for (n, a) in arguments.iter().enumerate().take(called.parameters.len()) {
                            // BY CONTENT passes a copy, which an operation of the block made.
                            let content = b.operations.iter().find_map(|(o, _)| match o {
                                Operation::Move { from: Operand::Item(from), to } if a.place.item.is_none() && to.first().is_some_and(|t| t.address == a.place.address) => Some(from),
                                _ => None,
                            });
                            let from = content.unwrap_or(&a.place);
                            let is_text = matches!(a.passing, Passing::Reference) && matches!(*from.kind, Kind::Text);
                            if !is_text || !self.sharing.parameters[id][n].0 {
                                continue;
                            }
                            let Some(own) = parameter_of(there, called, n) else { continue };
                            let own = first_of(there, own);
                            // The SQLCA of the program called is the storage of the argument: what is not known there is so here.
                            if let (None, Some(record)) = (content, self.record_with(i, from).filter(|_| self.sharing.sqlca.contains(&(self.sharing.units[id], own)))) {
                                let owner = self.owner(i, from.area);
                                self.sharing.sqlca.insert(record);
                                self.sharing.areas[owner].insert(record.1);
                            }
                            if !self.has_sqlca(i, from) {
                                continue;
                            }
                            self.sharing.sqlca.insert((self.sharing.units[id], own));
                            self.sharing.areas[id].insert(own);
                            if content.is_none() {
                                self.sharing.shared[id].insert(n);
                            }
                        }
                    }
                }
            }
            if self.sharing.sqlca.len() == before {
                return;
            }
        }
    }

    /// Whether a program is another one, or in it.
    pub fn is_in(&self, program: usize, other: usize) -> bool {
        std::iter::successors(Some(program), |&i| self.parents[i]).any(|i| i == other)
    }

    fn find_shared(&mut self, caller: usize, id: usize, given: &[(usize, Place)]) {
        let all = self.all.clone();
        let (there, lowered) = all[id];
        let unit = self.sharing.units[id];
        let mut parameters = self.sharing.parameters[id].clone();
        parameters.push(self.sharing.returning[id]);
        // A parameter whose address the program uses is at the place of the argument, which
        // so has an address: its record is in an area.
        for (n, a) in given {
            let is_based = lowered.based.iter().any(|b| b.parameter == Some(*n));
            if let (true, Some(Root::Record(root))) = (is_based, self.root(caller, a)) {
                let owner = self.owner(caller, a.area);
                self.sharing.areas[owner].insert(root);
            }
        }
        let known = |(n, a): &(usize, Place)| {
            let (is_used, changes) = *parameters.get(*n)?;
            let Some(Root::Record(root)) = self.root(caller, a).filter(|_| is_used) else { return None };
            // One which a part goes beyond can be all which stands behind the argument.
            let mut held = self.held_by(caller, a);
            if self.sharing.behind[id].contains(n) {
                held.iter_mut().for_each(|(_, r)| r.end = OPEN);
            }
            let own = first_of(there, parameter_of(there, lowered, *n)?);
            Some((*n, root, own, held, changes, self.owner(caller, a.area)))
        };
        let passed: Vec<_> = given.iter().filter_map(known).collect();
        let is_near = self.sharing.units[caller] == unit;
        let (mut shared, mut aliases) = (HashSet::new(), HashSet::new());
        let is_object = |n: usize| given.iter().any(|(m, a)| *m == n && matches!(&*a.kind, Kind::Object));
        for (i, (n, root, own, held, changes, _)) in passed.iter().enumerate() {
            for (j, (_, root2, own2, held2, changes2, _)) in passed.iter().enumerate().skip(i + 1) {
                let same = held.iter().any(|(s, r)| held2.iter().any(|(s2, r2)| s == s2 && touch(r, r2))) || root != root2 && self.can_be_same(caller, *root, *root2);
                let is_pointed = held.iter().any(|(s, _)| held2.iter().any(|(s2, _)| self.by_pointer(s, s2)));
                if !same && is_pointed && (*changes || *changes2) {
                    shared.extend([i, j].into_iter().filter(|&k| !is_object(passed[k].0)));
                }
                if same && (*changes || *changes2) {
                    shared.extend([i, j]);
                    aliases.insert((unit, *own, *own2));
                }
            }
            for (piece, a) in self.accesses(id).filter(|(_, a)| *changes || a.changes) {
                let Root::Record(other) = a.root else { continue };
                // What a call has anew is not that of the caller: its own parameters and LOCAL-STORAGE.
                let is_near = self.sharing.units[a.program] == unit;
                // Where a pointer says is no storage which a call has anew. The names are not kept as aliases: what refuses
                // those which can overlap would refuse programs whose pointers never say so.
                if !is_object(*n) && held.iter().any(|(s, _)| self.by_pointer(s, &a.storage)) {
                    shared.insert(i);
                }
                // An object reference is refused then: not for what the class library only might call.
                if is_object(*n) && !self.is_in(a.program, id) && !self.sharing.reached[id].contains(&piece) {
                    continue;
                }
                let is_anew = (0..all.len()).any(|j| self.is_in(j, id) && all[j].0.has(other) && is_new_for_a_call(&all[j].0.items[other]));
                let same = Self::is_held(held, a) || is_near && self.sharing.units[caller] == unit && *root != other && self.can_be_same(caller, *root, other);
                if !(is_near && is_anew) && same {
                    shared.insert(i);
                    if is_near && *own != other {
                        aliases.insert((unit, *own, other));
                    }
                }
            }
        }
        // A parameter whose address is used is the storage of the argument, and one whose subscripts reach what is behind it, or
        // which a part goes beyond. So is one which gets such a part, as only the run knows how long that is and where it is.
        let is_beyond = |a: &Place| a.part.as_ref().is_some_and(|part| part.can_leave_item);
        let whole: HashSet<usize> = [&self.sharing.addressed[id], &self.sharing.reaching[id], &self.sharing.behind[id]].into_iter().flatten().copied().collect();
        for (n, a) in given.iter().filter(|(n, a)| whole.contains(n) || is_beyond(a)) {
            let Some(own) = parameter_of(there, lowered, *n) else { continue };
            // One which the program never names has no field there which could be that storage.
            if parameters.get(*n).is_some_and(|(is_used, _)| *is_used) {
                self.sharing.shared[id].insert(*n);
                self.sharing.areas[id].insert(first_of(there, own));
            }
            if let Some(Root::Record(root)) = self.root(caller, a) {
                let owner = self.owner(caller, a.area);
                self.sharing.areas[owner].insert(root);
            }
        }
        // Storage where a pointer says can be freed, or be somewhere else, during the call: the
        // parameter is that storage. [MF] So is the item of RETURNING where others than the program or method which
        // calls can use it by its name: EXTERNAL, or data of an object or of a program around it.
        let is_external = given.iter().any(|(n, to)| *n == lowered.parameters.len() && matches!(to.area, Area::External(_)));
        for (i, (n, root, _, _, _, owner)) in passed.iter().enumerate() {
            let is_named_elsewhere = *n == lowered.parameters.len() && (is_external || *owner != caller);
            if is_named_elsewhere || all[*owner].1.based.iter().any(|b| b.has(*root)) {
                shared.insert(i);
            }
        }
        for i in shared {
            let (n, root, own, _, _, owner) = &passed[i];
            if is_object(*n) {
                self.sharing.objects.insert((caller, id, *n));
                continue;
            }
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
        self.is_changed_in(program, &self.programs_called(program, called), p) || self.has_aliases(program, p)
    }

    /// The same for the methods which an INVOKE can be for, and for what the class library can call.
    pub fn is_changed_by_invoke(&self, program: usize, invoke: &ir::Invoke, p: &Place) -> bool {
        let all = if self.calls_back { (0..self.all.len()).collect() } else { self.methods_invoked(program, invoke) };
        self.is_changed_in(program, &all, p) || self.has_aliases(program, p)
    }

    /// Whether one of these programs and methods, or what they call, can change a place of `program`.
    pub fn is_changed_in(&self, program: usize, called: &[usize], p: &Place) -> bool {
        let held = self.held_by(program, p);
        called.iter().any(|&id| self.accesses(id).any(|(_, a)| a.changes && (Self::is_held(&held, a) || held.iter().any(|(s, _)| self.by_pointer(s, &a.storage)))))
    }

    /// Whether a call gives a parameter an object reference which it would have to share, see [`Sharing::objects`].
    pub fn cannot_share(&self, caller: usize, id: usize, n: usize) -> bool {
        self.sharing.objects.contains(&(caller, id, n))
    }

    pub fn has_aliases(&self, program: usize, p: &Place) -> bool {
        let unit = self.sharing.units[program];
        let Some(Root::Record(root)) = self.root(program, p) else { return false };
        let is_pointed = |(s, _): &Held| self.sharing.pointed.contains(s) || !self.sharing.pointed.is_empty() && self.sharing.with_address.contains(s);
        if self.held_by(program, p).iter().any(is_pointed) {
            return true;
        }
        self.sharing.aliases.iter().any(|&(u, a, b)| u == unit && (a == root || b == root))
    }
}

/// Whether each call of a program has the storage of a record anew.
fn is_new_for_a_call(item: &DataItem) -> bool {
    use cobaltite_semantics::Section;
    matches!(item.section, Section::Linkage | Section::LocalStorage | Section::Block)
}

/// Whether the item of a parameter is not in the LINKAGE SECTION, see `cobaltite_ir::CopiedParameter`.
pub(crate) fn is_copied(lowered: &ir::Program, n: usize) -> bool {
    lowered.copied_parameters.iter().any(|c| c.number == n)
}

/// The item of a parameter. One more is the item of RETURNING, see `cobaltite_ir::Program::returning_storage`.
pub(crate) fn parameter_of(p: &Program, lowered: &ir::Program, n: usize) -> Option<ItemId> {
    if let Some(c) = lowered.copied_parameters.iter().find(|c| c.number == n) {
        return Some(c.item);
    }
    let Some(name) = lowered.parameters.get(n) else {
        return lowered.returning.as_ref().filter(|r| r.area == ir::Area::Parameter(n)).and_then(|r| r.item);
    };
    p.own_items.clone().find(|&i| {
        let item = &p.items[i];
        item.section == cobaltite_semantics::Section::Linkage
            && item.parent.is_none()
            && item.name.as_ref().is_some_and(|x| x.eq_ignore_ascii_case(name))
    })
}

/// The item of a parameter which [`parameter_of`] does not have, as it is no record: R of `01 G. 05 R` in USING R.
pub(crate) fn item_of_no_record(p: &Program, lowered: &ir::Program, n: usize) -> Option<ItemId> {
    let name = lowered.parameters.get(n)?;
    p.own_items.clone().find(|&i| {
        let item = &p.items[i];
        item.section == cobaltite_semantics::Section::Linkage && item.name.as_ref().is_some_and(|x| x.eq_ignore_ascii_case(name))
    })
}
