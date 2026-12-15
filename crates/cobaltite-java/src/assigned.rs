//! Numbers without a VALUE whose bytes at the start are not a number, as by the rule
//! `data-without-value = "low-values"`, and as in the records of files. A field of Java
//! cannot have those bytes, only a `Cobol.Area` can, so such a number is in an area if the
//! program can use it before it sets it.
//!
//! A forward analysis over the blocks of the program finds that, the same as Java finds
//! whether a variable is definitely assigned: a number may be unset after the start, and
//! is set by an operation which stores a number into all of it. Each use while it may be
//! unset needs the area. A PERFORM goes to its first block, and the end of a procedure to
//! after each PERFORM of it, whatever performed it: that are more paths than there can
//! be, never fewer.
//!
//! Where the analysis cannot tell, the number is in an area: in a table, with REDEFINES,
//! GLOBAL or EXTERNAL, used by programs in this one, given to a CALL, changed by ACCEPT
//! of a line, STRING, UNSTRING, INSPECT REPLACING or CONVERTING or a file, and in programs
//! with pointers, ALTER or ends which go elsewhere than the blocks say. INSPECT TALLYING
//! adds to its counters, so it uses them; ACCEPT of a date or a time sets a number.

use std::collections::{HashMap, HashSet};
use std::ops::Range;

use cobaltite_ir::{Area, End, Operand, Operation, Place};
use cobaltite_runtime::Figurative;
use cobaltite_semantics::ItemId;

use crate::data::{expression, operand, place, places, places_of_file};
use crate::places::number_of;
use crate::stored::Format;
use crate::Translator;

/// Why a number which is alone is in an area.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Unset {
    /// The program can use it before it sets it.
    UsedBefore,
    /// It is not known whether it can.
    Unknown,
}

impl Unset {
    pub fn text(self) -> &'static str {
        match self {
            Unset::UsedBefore => "Its bytes at the start are not a number, and it can be used before it is set on some path.",
            Unset::Unknown => "Its bytes at the start are not a number, and it is not known whether it is set before it is used.",
        }
    }
}

/// What a place is in an operation.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Role {
    /// Only read.
    Used,
    /// A number is stored into all of it, if it is all of the number.
    Set,
    /// Read, and then a number is stored into it.
    Changed,
    /// Its bytes are changed or handed on in ways which are not followed.
    Unknown,
}

/// Whether these are the bytes of a number, as it would put them there itself.
pub(crate) fn is_number(format: Format, bytes: &[u8]) -> bool {
    match format {
        Format::Fixed(n) => n.get(bytes).ok().is_some_and(|d| {
            let mut again = vec![0; bytes.len()];
            _ = n.put(&mut again, d, false, false);
            again == bytes
        }),
        // All zeros are 0.
        Format::Floating(_) => true,
    }
}

impl Translator<'_> {
    /// The numbers in records which are used, without a VALUE, whose bytes at the start are
    /// not a number, with why they have to be in an area. `bases` are the addresses of records.
    pub fn unset_numbers(&self, bases: &HashMap<ItemId, Option<usize>>) -> Vec<(ItemId, Unset)> {
        let p = self.program;
        let mut candidates: Vec<(ItemId, Range<usize>)> = Vec::new();
        let mut out: Vec<(ItemId, Unset)> = Vec::new();
        for i in 0..p.items.len() {
            let item = &p.items[i];
            if item.is_group() || item.renames.is_some() || item.value.is_some() || !p.has(i) {
                continue;
            }
            let (Some(format), Some(l)) = (self.format(i), item.layout) else { continue };
            let chain = self.fields.chain(p, i);
            let Some(&Some(base)) = bases.get(&chain[0]) else { continue };
            // All occurrences, of the tables around it too.
            let mut starts = vec![base + l.offset as usize];
            for &g in &chain {
                let Some(gl) = p.items[g].layout.filter(|_| p.items[g].occurs.is_some()) else { continue };
                starts = starts.iter().flat_map(|s| (0..gl.occurrences as usize).map(move |n| s + n * gl.size as usize)).collect();
            }
            let size = l.size as usize;
            if starts.iter().all(|&s| self.ir.memory.get(s..s + size).is_some_and(|b| is_number(format, b))) {
                continue;
            }
            let is_redefined = |g: ItemId| p.items[g].redefines.is_some() || p.items.iter().any(|x| x.redefines == Some(g));
            let is_shared = |g: ItemId| p.items[g].global || p.items[g].external;
            let is_alone = starts.len() == 1 && !chain.iter().any(|&g| is_redefined(g) || is_shared(g));
            match is_alone {
                true => candidates.push((i, starts[0]..starts[0] + size)),
                false => out.push((i, Unset::Unknown)),
            }
        }
        if candidates.is_empty() {
            return out;
        }
        let unknown = |candidates: &[(ItemId, Range<usize>)], out: &mut Vec<(ItemId, Unset)>| {
            out.extend(candidates.iter().map(|c| (c.0, Unset::Unknown)));
        };
        let is_followed = self.ir.blocks.iter().all(|b| {
            !matches!(b.end, End::Altered { .. } | End::XmlEvent(_) | End::Invoke(_) | End::Cics { .. } | End::Dli { .. } | End::Debug { .. })
        });
        if self.ir.uses_pointers || !is_followed {
            unknown(&candidates, &mut out);
            return out;
        }
        let analysis = Analysis { memory: self.ir.memory.len(), records: &self.ir.records, candidates: &candidates };
        // What others change or hand on.
        let mut not_known: HashSet<usize> = HashSet::new();
        let mut outside = Vec::new();
        for (id, l) in self.programs_below().into_iter().filter(|(id, _)| *id != self.id) {
            outside.extend(places(l).into_iter().filter(|q| q.area != Area::Own && self.world.owner(id, q.area) == self.id));
        }
        for q in outside {
            // Their places are in this program's memory as well.
            not_known.extend(analysis.touched(&Place { area: Area::Own, ..q.clone() }));
        }
        for f in &self.ir.files {
            let mut all = Vec::new();
            places_of_file(f).for_each(|s| place(s, &mut all));
            operand(&f.assigned, &mut all);
            all.iter().for_each(|q| not_known.extend(analysis.touched(q)));
        }
        for b in &self.ir.blocks {
            let mut roles = Vec::new();
            b.operations.iter().for_each(|(o, _)| operation_roles(o, &mut roles));
            end_roles(&b.end, &mut roles);
            for (q, role) in roles {
                if role == Role::Unknown {
                    not_known.extend(analysis.touched(q));
                }
            }
        }
        let maybe = analysis.used_before_set(self.ir);
        for (n, (i, _)) in candidates.iter().enumerate() {
            match () {
                _ if not_known.contains(&n) => out.push((*i, Unset::Unknown)),
                _ if maybe.contains(&n) => out.push((*i, Unset::UsedBefore)),
                _ => {}
            }
        }
        out
    }
}

struct Analysis<'a> {
    memory: usize,
    records: &'a [Range<usize>],
    candidates: &'a [(ItemId, Range<usize>)],
}

impl Analysis<'_> {
    /// The bytes which a place can be: where its subscripts, reference modification or
    /// OCCURS DEPENDING ON can move it, all of its record.
    fn range(&self, q: &Place) -> Range<usize> {
        if q.subscripts.is_empty() && q.slides.is_none() && q.cut.is_none() && q.part.is_none() {
            return q.address..q.address + q.size;
        }
        self.records.iter().find(|r| r.contains(&q.address)).cloned().unwrap_or(0..self.memory)
    }

    /// The candidates whose bytes a place can have.
    fn touched(&self, q: &Place) -> Vec<usize> {
        if q.area != Area::Own {
            return Vec::new();
        }
        let r = self.range(q);
        let overlaps = |c: &Range<usize>| c.start < r.end && r.start < c.end;
        self.candidates.iter().enumerate().filter(|(_, c)| overlaps(&c.1)).map(|(n, _)| n).collect()
    }

    /// The candidate which a number is stored into, all of it.
    fn set(&self, q: &Place) -> Option<usize> {
        let is_whole = q.area == Area::Own && q.subscripts.is_empty() && q.slides.is_none() && q.cut.is_none() && q.part.is_none();
        let n = self.candidates.iter().position(|c| Some(c.0) == q.item && c.1 == (q.address..q.address + q.size))?;
        (is_whole && number_of(q).is_some()).then_some(n)
    }

    /// Those which can be used while they may not be set yet.
    fn used_before_set(&self, program: &cobaltite_ir::Program) -> HashSet<usize> {
        let blocks = &program.blocks;
        // Where the end of each procedure can go back to.
        let mut returns: HashMap<usize, Vec<usize>> = HashMap::new();
        for b in blocks {
            match &b.end {
                End::Perform { last, then, .. } => returns.entry(*last).or_default().push(*then),
                End::Declare { file, then, .. } => {
                    for d in &program.files[*file].declaratives {
                        returns.entry(d.last).or_default().push(*then);
                    }
                }
                _ => {}
            }
        }
        let all: Vec<usize> = (0..blocks.len()).collect();
        let successors = |end: &End| -> Vec<usize> {
            match end {
                End::Jump(b) => vec![*b],
                End::Branch { yes, no, .. } => vec![*yes, *no],
                End::Switch { targets, otherwise, .. } => targets.iter().copied().chain([*otherwise]).collect(),
                End::Perform { first, .. } => vec![*first],
                End::Return { procedure, next } => std::iter::once(*next).chain(returns.get(procedure).into_iter().flatten().copied()).collect(),
                End::Declare { file, otherwise, .. } => {
                    std::iter::once(*otherwise).chain(program.files[*file].declaratives.iter().map(|d| d.first)).collect()
                }
                // It can end the SORT, and go on after it.
                End::StopSort { .. } => all.clone(),
                End::Call { then, otherwise, .. } => std::iter::once(*then).chain(*otherwise).collect(),
                End::Leave { or, .. } => or.iter().copied().collect(),
                _ => Vec::new(),
            }
        };
        let mut state: Vec<Option<Vec<bool>>> = vec![None; blocks.len()];
        state[program.entry] = Some(vec![true; self.candidates.len()]);
        let mut maybe = HashSet::new();
        let mut work = vec![program.entry];
        while let Some(b) = work.pop() {
            let mut unset = state[b].clone().expect("reached");
            let mut roles = Vec::new();
            for (o, _) in &blocks[b].operations {
                roles.clear();
                operation_roles(o, &mut roles);
                // What it reads comes first.
                for (q, role) in &roles {
                    if matches!(role, Role::Used | Role::Changed | Role::Unknown) || self.set(q).is_none() {
                        maybe.extend(self.touched(q).into_iter().filter(|&n| unset[n]));
                    }
                }
                for (q, role) in &roles {
                    if let (Role::Set | Role::Changed, Some(n)) = (role, self.set(q)) {
                        unset[n] = false;
                    }
                }
            }
            roles.clear();
            end_roles(&blocks[b].end, &mut roles);
            for (q, _) in &roles {
                maybe.extend(self.touched(q).into_iter().filter(|&n| unset[n]));
            }
            for next in successors(&blocks[b].end) {
                let changed = match &mut state[next] {
                    None => {
                        state[next] = Some(unset.clone());
                        true
                    }
                    Some(there) => {
                        let mut changed = false;
                        for (t, u) in there.iter_mut().zip(&unset) {
                            if *u && !*t {
                                *t = true;
                                changed = true;
                            }
                        }
                        changed
                    }
                };
                if changed {
                    work.push(next);
                }
            }
        }
        maybe
    }
}

/// Whether a MOVE from this stores a number.
fn is_numeric(from: &Operand) -> bool {
    match from {
        Operand::Number(..) => true,
        Operand::Item(q) => number_of(q).is_some(),
        Operand::Figurative(f) => *f == Figurative::Zero,
        _ => false,
    }
}

/// The places of an operation with what it does with them, as `data::places` has them.
fn operation_roles<'p>(o: &'p Operation, out: &mut Vec<(&'p Place, Role)>) {
    let add = |all: Vec<&'p Place>, role: Role, out: &mut Vec<(&'p Place, Role)>| out.extend(all.into_iter().map(|q| (q, role)));
    let places_of = |f: &dyn Fn(&mut Vec<&'p Place>)| {
        let mut all = Vec::new();
        f(&mut all);
        all
    };
    // The place itself in its role, and what its subscripts and the like read.
    let target = |q: &'p Place, role: Role, out: &mut Vec<(&'p Place, Role)>| {
        let mut all = Vec::new();
        place(q, &mut all);
        out.extend(all.into_iter().map(|x| (x, if std::ptr::eq(x, q) { role } else { Role::Used })));
    };
    match o {
        Operation::Move { from, to } => {
            add(places_of(&|all| operand(from, all)), Role::Used, out);
            let role = if is_numeric(from) { Role::Set } else { Role::Unknown };
            to.iter().for_each(|t| target(t, role, out));
        }
        Operation::Compute { value, stores, checked, continues } => {
            add(places_of(&|all| expression(value, all)), Role::Used, out);
            // On a size error a target keeps its value.
            let role = if *checked || *continues { Role::Changed } else { Role::Set };
            for s in stores {
                let role = if s.with.is_some() { Role::Changed } else { role };
                target(&s.to, role, out);
                s.with.iter().for_each(|e| add(places_of(&|all| expression(e, all)), Role::Used, out));
            }
        }
        Operation::Divide { dividend, divisor, quotient, remainder, checked } => {
            add(places_of(&|all| expression(dividend, all)), Role::Used, out);
            add(places_of(&|all| expression(divisor, all)), Role::Used, out);
            let role = if *checked || quotient.with.is_some() { Role::Changed } else { Role::Set };
            target(&quotient.to, role, out);
            quotient.with.iter().for_each(|e| add(places_of(&|all| expression(e, all)), Role::Used, out));
            target(remainder, if *checked { Role::Changed } else { Role::Set }, out);
        }
        Operation::Display { items, .. } => items.iter().for_each(|i| add(places_of(&|all| operand(i, all)), Role::Used, out)),
        Operation::Fill { to, pieces } => {
            // INITIALIZE, if it puts a number into all of it.
            let is_all = pieces.len() == 1 && pieces[0].0 == 0 && pieces[0].1.len() == to.size;
            let is_number = Format::of(to).is_some_and(|f| is_all && is_number(f, &pieces[0].1));
            target(to, if is_number { Role::Set } else { Role::Unknown }, out);
        }
        // A date or a time is stored as a number; a line can be any characters.
        Operation::Accept { to, from } => target(to, if from.clock().is_some() { Role::Set } else { Role::Unknown }, out),
        Operation::Tally { phrases, .. } => {
            // INSPECT TALLYING adds to its counters, and reads the rest.
            let mut all = Vec::new();
            data_places(o, &mut all);
            let is_counter = |x: &Place| phrases.iter().any(|(_, c)| std::ptr::eq(c, x));
            out.extend(all.into_iter().map(|x| (x, if is_counter(x) { Role::Changed } else { Role::Used })));
        }
        Operation::Write { .. } | Operation::Rewrite { .. } | Operation::Release { .. } => {
            let mut all = Vec::new();
            data_places(o, &mut all);
            add(all, Role::Used, out);
        }
        _ => {
            let mut all = Vec::new();
            data_places(o, &mut all);
            add(all, Role::Unknown, out);
        }
    }
}

/// The places of an operation, as `data::places` has them.
fn data_places<'p>(o: &'p Operation, out: &mut Vec<&'p Place>) {
    crate::data::operation_places(o, out);
}

/// The places which the end of a block uses: a CALL hands its arguments on.
fn end_roles<'p>(end: &'p End, out: &mut Vec<(&'p Place, Role)>) {
    let mut all = Vec::new();
    crate::data::end_places(end, &mut all);
    let role = if matches!(end, End::Call { .. }) { Role::Unknown } else { Role::Used };
    out.extend(all.into_iter().map(|q| (q, role)));
}
