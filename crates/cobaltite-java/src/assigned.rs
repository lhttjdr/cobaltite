//! Numbers without a VALUE whose bytes at the start are not a number, as by the rule
//! `data-without-value = "low-values"`, and as in the records of files. A field of Java
//! cannot have those bytes, only a `Cobol.Area` can, so such a number is in an area if the
//! program can use it before it sets it.
//!
//! A forward analysis over the blocks of the program finds that, the same as Java finds
//! whether a variable is definitely assigned: a number may be unset after the start, and
//! is set by an operation which stores a number into all of it. Each use while it may be
//! unset needs the area. A PERFORM goes to its first block, and after it a number may be
//! unset if it may be unset before it and at an end of the procedure. That is so as a
//! number which is set stays set: each write which can put other bytes into it takes it
//! out of the analysis. Paths are more than there can be, never fewer.
//!
//! Each occurrence of a table with at most 64 of them is followed alone: a number stored
//! with subscripts which are all numbers sets that one, with others it sets none and reads
//! none of them, and a use with others uses all.
//!
//! Where the analysis cannot tell, the number is in an area: in a larger table, with REDEFINES,
//! GLOBAL or EXTERNAL, used by programs in this one, given to a CALL, changed by ACCEPT
//! of a line, STRING, UNSTRING, INSPECT REPLACING or CONVERTING or a file, and in programs
//! with pointers, ALTER or ends which go elsewhere than the blocks say. INSPECT TALLYING
//! adds to its counters, so it uses them; ACCEPT of a date or a time sets a number.

use std::collections::{HashMap, HashSet};
use std::ops::Range;

use cobaltite_ir::{Area, End, Operand, Operation, Place};
use cobaltite_rules::SignOfZero;
use cobaltite_runtime::{Figurative, Repr};
use cobaltite_semantics::assigned::{parts, Part};
use cobaltite_semantics::{DataItem, ItemId};

use crate::data::{expression, operand, place, places, places_of_file, size_of};
use crate::numbers::{field_type, Type};
use crate::places::number_of;
use crate::stored::Format;
use crate::Translator;

/// The most occurrences of a table whose items are followed each alone.
const MAX_OCCURRENCES: usize = 64;

/// Why a number is in an area.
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

/// Whether a VALUE gives each occurrence of an item its bytes. [MF] One with FROM leaves out those which no part of it reaches (HRLHLHPDF40R).
pub(crate) fn has_value_everywhere(item: &DataItem) -> bool {
    let has_from = |clause: &std::rc::Rc<cobaltite_core::trees::Tree>| parts(clause).iter().any(|p| matches!(p, Part::Word(w) if w == "FROM"));
    item.value.is_some() && !item.value_clause.as_ref().is_some_and(has_from)
}

/// Whether these are the bytes of a number, as it would put them there itself.
pub(crate) fn is_number(format: Format, bytes: &[u8]) -> bool {
    match format {
        Format::Fixed(n, _) => n.get(bytes).ok().is_some_and(|d| {
            let mut again = vec![0; bytes.len()];
            _ = n.put(&mut again, d, false, false);
            again == bytes
        }),
        // All zeros are 0.
        Format::Floating(_) => true,
        // Characters of an external floating-point item (HRLHLHPDF40G).
        Format::ExternalFloat(_) => false,
    }
}

impl Translator<'_> {
    /// The numbers in records which are used, without a VALUE, whose bytes at the start are
    /// not a number, with why they have to be in an area, and those which are fields anyway as
    /// they are only used by their values (`only_by_value`), whose bytes are read as a number.
    /// A binary number can be in both: its field then has room for all its bytes.
    /// `bases` are the addresses of records.
    pub fn unset_numbers(&self, bases: &HashMap<ItemId, Option<usize>>) -> (Vec<(ItemId, Unset)>, Vec<ItemId>) {
        let p = self.program;
        let mut candidates: Vec<(ItemId, Range<usize>)> = Vec::new();
        let mut out: Vec<(ItemId, Unset)> = Vec::new();
        let mut by_value = Vec::new();
        for i in 0..p.items.len() {
            let item = &p.items[i];
            if item.is_group() || item.renames.is_some() || has_value_everywhere(item) || !p.has(i) {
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
            let bytes = |s: &usize| self.ir.memory.get(*s..*s + size);
            if starts.iter().all(|s| bytes(s).is_some_and(|b| is_number(format, b))) {
                continue;
            }
            // Where the rules keep the minus sign of a zero (HRLHLHDPF60RS005), a field cannot have such a zero, in no occurrence.
            let keeps_sign = self.ir.rules.sign_of_zero != SignOfZero::Dropped;
            let is_signed_zero = |s: &usize| matches!(format, Format::Fixed(n, _) if bytes(s).is_some_and(|b| n.is_zero_with_minus(b)));
            let is_more = keeps_sign && starts.iter().any(is_signed_zero);
            // What it has at first is read as the interpreter reads it: the field has that.
            if !is_more && starts.iter().all(|s| bytes(s).is_some_and(|b| format.constant(b).is_some())) && self.only_by_value(i) {
                by_value.push(i);
                // A binary one can have more than its PICTURE until it is set.
                let Format::Fixed(n, _) = format else { continue };
                if n.repr != Repr::Binary {
                    continue;
                }
                let Some((kind, _)) = field_type(&n, size, false) else { continue };
                let has_room = |b: &[u8]| n.get(b).is_ok_and(|d| Type::holding(d.value.unsigned_abs()) <= kind);
                if !starts.iter().all(|s| bytes(s).is_some_and(has_room)) {
                    out.push((i, Unset::Unknown));
                    continue;
                }
            }
            let is_redefined = |g: ItemId| p.items[g].redefines.is_some() || p.items.iter().any(|x| x.redefines == Some(g));
            let is_shared = |g: ItemId| p.items[g].global || p.items[g].external;
            // Each occurrence of a small table is a candidate of its own (`Analysis::exact`).
            let is_tracked = starts.len() <= MAX_OCCURRENCES && !chain.iter().any(|&g| is_redefined(g) || is_shared(g));
            match is_tracked {
                true => candidates.extend(starts.iter().map(|&s| (i, s..s + size))),
                false => out.push((i, Unset::Unknown)),
            }
        }
        if candidates.is_empty() {
            return (out, by_value);
        }
        let unknown = |candidates: &[(ItemId, Range<usize>)], out: &mut Vec<(ItemId, Unset)>| {
            let mut items: Vec<ItemId> = candidates.iter().map(|c| c.0).collect();
            items.dedup();
            out.extend(items.into_iter().map(|i| (i, Unset::Unknown)));
        };
        let is_followed = self.ir.blocks.iter().all(|b| {
            !matches!(b.end, End::Altered { .. } | End::XmlEvent(_) | End::Invoke(_) | End::Cics { .. } | End::Dli { .. } | End::Debug { .. })
        });
        if self.ir.uses_pointers || self.world.holds_host_variables() || !is_followed {
            unknown(&candidates, &mut out);
            return (out, by_value);
        }
        let analysis = Analysis { area: Area::Own, memory: self.ir.memory.len(), records: &self.ir.records, candidates: &candidates, ends_read: false };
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
        // The analysis needs that a number which is set stays set: each write which can put
        // bytes into it which are not a number takes it out of the analysis. That is a write
        // which is not a number stored into all of it: one into its group, a part of it or
        // another item over its bytes, and READ or RETURN into its record.
        for b in &self.ir.blocks {
            let mut roles = Vec::new();
            for (o, _) in &b.operations {
                operation_roles(o, &mut roles);
                if let Operation::Read { file, .. } | Operation::Return { file } = o {
                    not_known.extend(analysis.touched(&self.ir.files[*file].record));
                }
            }
            end_roles(&b.end, &mut roles);
            for (q, role) in roles {
                match role {
                    Role::Unknown => not_known.extend(analysis.touched(q)),
                    Role::Set | Role::Changed => {
                        let all = analysis.set(q);
                        let others = analysis.touched(q).into_iter().filter(|&n| Some(n) != all && !analysis.stores_into(q, n));
                        not_known.extend(others);
                    }
                    Role::Used => {}
                }
            }
        }
        let maybe = analysis.used_before_set(self.ir);
        // An item is in an area if one of its occurrences has to be; not known comes first.
        let mut why: Vec<(ItemId, Unset)> = Vec::new();
        for (n, (i, _)) in candidates.iter().enumerate() {
            let this = match () {
                _ if not_known.contains(&n) => Unset::Unknown,
                _ if maybe.contains(&n) => Unset::UsedBefore,
                _ => continue,
            };
            match why.iter_mut().find(|w| w.0 == *i) {
                Some(w) if this == Unset::Unknown => w.1 = this,
                Some(_) => {}
                None => why.push((*i, this)),
            }
        }
        out.extend(why);
        (out, by_value)
    }

    /// Whether the program stores a number into all of its parameter `n` before it can read it
    /// and before it can end, on each path: a number, or a group of numbers which are all its
    /// bytes, into each of them. Then it does not use what it is called with, which need not
    /// be numbers, as those of items without a VALUE given to the CALL
    /// (`run.data-without-value`), and what it gives back are numbers. The same analysis as for
    /// [`Translator::unset_numbers`], with the end of the program as a read.
    pub fn sets_parameter_first(&self, n: usize) -> bool {
        if crate::sharing::is_copied(self.ir, n) {
            return false;
        }
        let p = self.program;
        let Some(item) = crate::sharing::parameter_of(p, self.ir, n) else { return false };
        let size = size_of(&p.items[item]);
        let is_redefined = (0..p.items.len()).any(|x| p.items[x].redefines.is_some() && self.fields.chain(p, x).contains(&item));
        if is_redefined || p.items.iter().any(|x| x.renames.is_some()) {
            return false;
        }
        let parts: Vec<ItemId> = p.own_items.clone().filter(|&j| !p.items[j].is_group() && self.fields.chain(p, j).contains(&item)).collect();
        let mut candidates = Vec::new();
        for &j in &parts {
            let in_table = self.fields.chain(p, j).iter().any(|&g| p.items[g].occurs.is_some());
            let (Some(l), Some(_), false) = (p.items[j].layout, self.format(j), in_table) else { return false };
            candidates.push((j, l.offset as usize..(l.offset + l.size) as usize));
        }
        if candidates.iter().map(|c| c.1.len()).sum::<usize>() != size {
            return false;
        }
        let is_followed = self.ir.blocks.iter().all(|b| {
            !matches!(b.end, End::Altered { .. } | End::XmlEvent(_) | End::Invoke(_) | End::Cics { .. } | End::Dli { .. } | End::Debug { .. })
        });
        // ENTRY points start elsewhere; programs in this one can use it.
        let has_others = self.programs_below().into_iter().any(|(id, _)| id != self.id);
        if self.ir.uses_pointers || self.world.holds_host_variables() || !is_followed || !self.ir.entries.is_empty() || has_others || !self.ir.files.is_empty() {
            return false;
        }
        let records = [0..size];
        let analysis = Analysis { area: Area::Parameter(n), memory: size, records: &records, candidates: &candidates, ends_read: true };
        for b in &self.ir.blocks {
            let mut roles = Vec::new();
            for (o, _) in &b.operations {
                operation_roles(o, &mut roles);
            }
            end_roles(&b.end, &mut roles);
            for (q, role) in roles {
                let is_known = match role {
                    Role::Used => true,
                    Role::Unknown => analysis.touched(q).is_empty(),
                    Role::Set | Role::Changed => analysis.set(q).is_some() || analysis.touched(q).iter().all(|&c| analysis.stores_into(q, c)),
                };
                if !is_known {
                    return false;
                }
            }
        }
        analysis.used_before_set(self.ir).is_empty()
    }
}

struct Analysis<'a> {
    /// Where the candidates are.
    area: Area,
    memory: usize,
    records: &'a [Range<usize>],
    candidates: &'a [(ItemId, Range<usize>)],
    /// The end of the program reads them: what it gives back has to be set.
    ends_read: bool,
}

impl Analysis<'_> {
    /// Where a place is if its subscripts are all numbers: one occurrence. Subscripts are
    /// checked when the program is executed, so they are from 1 to their `max`.
    fn exact(&self, q: &Place) -> Option<Range<usize>> {
        if q.slides.is_some() || q.cut.is_some() || q.part.is_some() {
            return None;
        }
        let mut address = q.address;
        for s in &q.subscripts {
            let cobaltite_ir::Expression::Number(n) = &s.value else { return None };
            let n = u64::try_from(n.to_integer()?).ok().filter(|n| (1..=s.max).contains(n))?;
            address += (n - 1) as usize * s.stride;
        }
        Some(address..address + q.size)
    }

    /// The bytes which a place can be: where its subscripts, reference modification or
    /// OCCURS DEPENDING ON can move it, all of its record.
    fn range(&self, q: &Place) -> Range<usize> {
        match self.exact(q) {
            Some(r) => r,
            None => self.records.iter().find(|r| r.contains(&q.address)).cloned().unwrap_or(0..self.memory),
        }
    }

    /// The candidates whose bytes a place can have.
    fn touched(&self, q: &Place) -> Vec<usize> {
        if q.area != self.area {
            return Vec::new();
        }
        let r = self.range(q);
        let overlaps = |c: &Range<usize>| c.start < r.end && r.start < c.end;
        self.candidates.iter().enumerate().filter(|(_, c)| overlaps(&c.1)).map(|(n, _)| n).collect()
    }

    /// The candidate which a number is stored into, all of it.
    fn set(&self, q: &Place) -> Option<usize> {
        let r = self.exact(q).filter(|_| q.area == self.area && number_of(q).is_some())?;
        self.candidates.iter().position(|c| Some(c.0) == q.item && c.1 == r)
    }

    /// Whether a number stored there is stored into all of one occurrence of the candidate
    /// `n`: then, whichever it is, that is a number, and the candidate is not read.
    fn stores_into(&self, q: &Place, n: usize) -> bool {
        let is_whole = q.part.is_none() && q.cut.is_none() && q.slides.is_none();
        q.area == self.area && is_whole && number_of(q).is_some() && q.item == Some(self.candidates[n].0)
    }

    /// Those which can be used while they may not be set yet.
    ///
    /// After a PERFORM a number may be unset only if it may be unset before the PERFORM and
    /// may be unset at an end of the procedure. That needs that what is set stays set (see
    /// [`Translator::unset_numbers`]): then those which are unset when this PERFORM comes
    /// back are fewer than those before it, and among those at the end, which has what
    /// comes from all PERFORMs of it. Otherwise each PERFORM would get what is unset after
    /// all of them, also after one at the start of the program, before anything was set.
    fn used_before_set(&self, program: &cobaltite_ir::Program) -> HashSet<usize> {
        let blocks = &program.blocks;
        // Where the end of each declarative can go back to, and the PERFORMs of each procedure.
        let mut declared: HashMap<usize, Vec<usize>> = HashMap::new();
        let mut performs: HashMap<usize, Vec<usize>> = HashMap::new();
        for (n, b) in blocks.iter().enumerate() {
            match &b.end {
                End::Perform { last, .. } => performs.entry(*last).or_default().push(n),
                End::Declare { file, then, .. } => {
                    for d in &program.files[*file].declaratives {
                        declared.entry(d.last).or_default().push(*then);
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
                // After the PERFORM, see below.
                End::Perform { first, .. } => vec![*first],
                End::Return { procedure, next } => std::iter::once(*next).chain(declared.get(procedure).into_iter().flatten().copied()).collect(),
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
        // What may be unset at the ends of each procedure.
        let mut ended: HashMap<usize, Vec<bool>> = HashMap::new();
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
                // The numbers of LINAGE are read by the statements for its file.
                if let Operation::Open { file, .. } | Operation::Write { file, .. } = o {
                    if let Some(l) = &program.files[*file].linage {
                        let mut all = Vec::new();
                        [&l.lines, &l.top, &l.bottom].into_iter().chain(&l.footing).for_each(|e| expression(e, &mut all));
                        roles.extend(all.into_iter().map(|q| (q, Role::Used)));
                    }
                }
                // What it reads comes first.
                for (q, role) in &roles {
                    let reads = |n: usize| match role {
                        Role::Used | Role::Changed | Role::Unknown => true,
                        // A number stored into one occurrence, if it is not known which, does
                        // not read the others.
                        Role::Set => self.set(q).is_none() && !self.stores_into(q, n),
                    };
                    maybe.extend(self.touched(q).into_iter().filter(|&n| unset[n] && reads(n)));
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
            // What the program returns is read where it goes back.
            if let (End::Leave { .. }, Some(returned)) = (&blocks[b].end, &program.returning) {
                maybe.extend(self.touched(returned).into_iter().filter(|&n| unset[n]));
            }
            if self.ends_read && matches!(blocks[b].end, End::Leave { .. } | End::Stop { .. }) {
                maybe.extend((0..unset.len()).filter(|&n| unset[n]));
            }
            let mut edges: Vec<(usize, Vec<bool>)> = successors(&blocks[b].end).into_iter().map(|n| (n, unset.clone())).collect();
            match &blocks[b].end {
                End::Perform { then, last, .. } => {
                    if let Some(at_end) = ended.get(last) {
                        edges.push((*then, unset.iter().zip(at_end).map(|(u, e)| *u && *e).collect()));
                    }
                }
                End::Return { procedure, .. } => {
                    // The first time the PERFORMs which were there before now go on.
                    let mut changed = !ended.contains_key(procedure);
                    let at_end = ended.entry(*procedure).or_insert_with(|| vec![false; unset.len()]);
                    for (e, u) in at_end.iter_mut().zip(&unset) {
                        if *u && !*e {
                            *e = true;
                            changed = true;
                        }
                    }
                    if changed {
                        work.extend(performs.get(procedure).into_iter().flatten().copied().filter(|&p| state[p].is_some()));
                    }
                }
                _ => {}
            }
            for (next, unset) in edges {
                let changed = match &mut state[next] {
                    None => {
                        state[next] = Some(unset);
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
        Operation::Compute { value, stores, checked, continues, .. } => {
            add(places_of(&|all| expression(value, all)), Role::Used, out);
            // On a size error a target keeps its value.
            let role = if *checked || *continues { Role::Changed } else { Role::Set };
            for s in stores {
                let role = if s.with.is_some() { Role::Changed } else { role };
                target(&s.to, role, out);
                s.with.iter().for_each(|e| add(places_of(&|all| expression(e, all)), Role::Used, out));
            }
        }
        Operation::Divide { dividend, divisor, quotient, remainder, checked, .. } => {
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

/// The places which an operation reads only as values, and those it writes a number into,
/// all of them: what a number which is only used by its value can be in.
fn by_value<'p>(o: &'p Operation, reads: &mut Vec<&'p Place>, writes: &mut Vec<&'p Place>) {
    let is_number = |q: &Place| matches!(&*q.kind, cobaltite_runtime::Kind::Number(_) | cobaltite_runtime::Kind::Floating(_));
    let is_whole = |q: &Place| q.part.is_none() && q.cut.is_none();
    match o {
        Operation::Move { from, to } => {
            let numeric = |q: &Place| match &*q.kind {
                cobaltite_runtime::Kind::Number(_) | cobaltite_runtime::Kind::Floating(_) => true,
                cobaltite_runtime::Kind::Edited(e) | cobaltite_runtime::Kind::NationalEdited(e) => e.is_numeric,
                _ => false,
            };
            if let Operand::Item(p) = from {
                if is_whole(p) && is_number(p) && to.iter().all(numeric) {
                    value_place(p, reads);
                }
            }
            for t in to {
                if is_numeric(from) && is_whole(t) && is_number(t) {
                    writes.push(t);
                }
                subscripts_by_value(t, reads);
            }
        }
        Operation::Compute { value, stores, .. } => {
            value_expression(value, reads);
            for s in stores {
                if is_whole(&s.to) && is_number(&s.to) {
                    writes.push(&s.to);
                }
                subscripts_by_value(&s.to, reads);
                s.with.iter().for_each(|e| value_expression(e, reads));
            }
        }
        Operation::Divide { dividend, divisor, quotient, remainder, .. } => {
            value_expression(dividend, reads);
            value_expression(divisor, reads);
            for t in [&quotient.to, remainder] {
                if is_whole(t) && is_number(t) {
                    writes.push(t);
                }
                subscripts_by_value(t, reads);
            }
            quotient.with.iter().for_each(|e| value_expression(e, reads));
        }
        Operation::Tally { phrases, .. } => {
            for (_, counter) in phrases {
                if is_whole(counter) && is_number(counter) {
                    writes.push(counter);
                }
                subscripts_by_value(counter, reads);
            }
        }
        Operation::Fill { to, pieces } => {
            let is_all = pieces.len() == 1 && pieces[0].0 == 0 && pieces[0].1.len() == to.size;
            if is_all && is_whole(to) && is_number(to) && Format::of(to).is_some_and(|f| crate::assigned::is_number(f, &pieces[0].1)) {
                writes.push(to);
            }
            subscripts_by_value(to, reads);
        }
        Operation::CheckOccurrences { cut, .. } => value_expression(&cut.count, reads),
        Operation::Accept { to, from } if from.clock().is_some() => {
            if is_whole(to) && is_number(to) {
                writes.push(to);
            }
            subscripts_by_value(to, reads);
        }
        _ => {}
    }
}

fn value_place<'p>(p: &'p Place, reads: &mut Vec<&'p Place>) {
    reads.push(p);
    subscripts_by_value(p, reads);
}

fn subscripts_by_value<'p>(p: &'p Place, reads: &mut Vec<&'p Place>) {
    p.subscripts.iter().for_each(|s| value_expression(&s.value, reads));
}

fn value_expression<'p>(e: &'p cobaltite_ir::Expression, reads: &mut Vec<&'p Place>) {
    use cobaltite_ir::Expression;
    match e {
        Expression::Item(p) => value_place(p, reads),
        Expression::Negate(e) => value_expression(e, reads),
        Expression::Binary { left, right, .. } => {
            value_expression(left, reads);
            value_expression(right, reads);
        }
        // A function can look at the characters.
        _ => {}
    }
}

fn value_condition<'p>(c: &'p cobaltite_ir::Condition, reads: &mut Vec<&'p Place>) {
    use cobaltite_ir::Condition;
    match c {
        Condition::Not(c) => value_condition(c, reads),
        Condition::And(a, b) | Condition::Or(a, b) => {
            value_condition(a, reads);
            value_condition(b, reads);
        }
        Condition::Numbers(a, _, b) => {
            value_expression(a, reads);
            value_expression(b, reads);
        }
        _ => {}
    }
}

impl Translator<'_> {
    /// Whether the program uses an item only by its value. Then the bytes it has at the start
    /// are only ever read by `Number::get`, as the interpreter reads them, and a field with
    /// what that gives is the same (`initial_values` in `data.rs`). This is the one place
    /// which decides it.
    ///
    /// By its value are: arithmetic (not the arguments of a function), both sides of a
    /// comparison of numbers, a MOVE of all of it to numbers, numeric-edited or floating-point
    /// items, and subscripts. Into all of it a number may be stored: by MOVE of a number,
    /// COMPUTE and the like, a counter of INSPECT TALLYING, ACCEPT of a date or a time, and
    /// INITIALIZE with a number.
    ///
    /// Each other use looks at its bytes, and so does anything which is not known here, such
    /// as a statement which is added later: DISPLAY, a MOVE to characters, a comparison of
    /// characters, a class condition, INSPECT, STRING, UNSTRING, ACCEPT of a line, a part of it,
    /// its group or a REDEFINES or RENAMES over it, GLOBAL or EXTERNAL, a record of a file, a
    /// CALL, GIVING of GOBACK, and a program in this one.
    pub(crate) fn only_by_value(&self, item: ItemId) -> bool {
        self.not_by_value(item).is_none()
    }

    /// Why it is not only used by its value, if it is not.
    pub(crate) fn not_by_value(&self, item: ItemId) -> Option<&'static str> {
        let p = self.program;
        let chain = self.fields.chain(p, item);
        let is_redefined = |g: ItemId| p.items[g].redefines.is_some() || p.items.iter().any(|x| x.redefines == Some(g));
        if chain.iter().any(|&g| is_redefined(g) || p.items[g].global || p.items[g].external) {
            return Some("REDEFINES, GLOBAL or EXTERNAL");
        }
        if p.items.iter().any(|x| x.renames.is_some()) || p.files.iter().any(|f| f.records.iter().any(|r| chain.contains(r))) {
            return Some("RENAMES, or a record of a file");
        }
        let touches = |q: &Place| q.item.is_some_and(|i| chain.contains(&i));
        let is_below = self.programs_below().into_iter().any(|(id, l)| id != self.id && places(l).iter().any(|q| q.area != Area::Own && touches(q)));
        if is_below {
            return Some("a program in this one");
        }
        for f in &self.ir.files {
            let mut all = Vec::new();
            places_of_file(f).for_each(|s| place(s, &mut all));
            operand(&f.assigned, &mut all);
            if let Some(l) = &f.linage {
                [&l.lines, &l.top, &l.bottom].into_iter().chain(&l.footing).for_each(|e| expression(e, &mut all));
            }
            if all.iter().any(|q| touches(q)) {
                return Some("a file");
            }
        }
        for b in &self.ir.blocks {
            for (o, _) in &b.operations {
                // It asks where the operands are, and not what is in them.
                if matches!(o, Operation::Shares { .. }) {
                    continue;
                }
                let (mut reads, mut writes, mut all) = (Vec::new(), Vec::new(), Vec::new());
                by_value(o, &mut reads, &mut writes);
                data_places(o, &mut all);
                let fine = |q: &&Place| q.item == Some(item) && (reads.iter().chain(&writes).any(|r| std::ptr::eq(*r, *q)));
                if all.iter().any(|q| touches(q) && !fine(q)) {
                    return Some(operation_name(o));
                }
                if !matches!(o, Operation::Move { .. } | Operation::Compute { .. } | Operation::Divide { .. } | Operation::Tally { .. } | Operation::Accept { .. } | Operation::Display { .. } | Operation::Fill { .. } | Operation::String { .. } | Operation::Unstring { .. } | Operation::Replace { .. } | Operation::Convert { .. } | Operation::Write { .. } | Operation::Rewrite { .. } | Operation::Release { .. } | Operation::Open { .. } | Operation::Close { .. } | Operation::DeleteFile { .. } | Operation::Read { .. } | Operation::Return { .. } | Operation::Delete { .. } | Operation::Start { .. } | Operation::Pause { .. } | Operation::CheckOccurrences { .. } | Operation::Unlock { .. } | Operation::FreeRecordLocks | Operation::ForgetException | Operation::Switch { .. } | Operation::Alter { .. } | Operation::SortBegin { .. } | Operation::SortUsing { .. } | Operation::SortRecords { .. } | Operation::SortGiving { .. } | Operation::SortDeclared { .. } | Operation::SortEnd { .. } | Operation::Cancel { .. } | Operation::Print { .. } | Operation::PrintPage { .. }) {
                    // Places which `operation_places` does not list.
                    return Some("a statement which is not followed");
                }
            }
            // Ends which have places that `end_places` does not list.
            let is_known = matches!(&b.end, End::Jump(_) | End::Branch { .. } | End::Altered { .. } | End::Switch { .. } | End::Perform { .. } | End::Return { .. } | End::Declare { .. } | End::StopSort { .. } | End::Call { .. } | End::Leave { given: None, .. } | End::Stop { given: None });
            if !is_known {
                return Some("a statement which is not followed");
            }
            let (mut reads, mut all) = (Vec::new(), Vec::new());
            if let End::Branch { condition, .. } = &b.end {
                value_condition(condition, &mut reads);
            }
            if let End::Switch { on, .. } = &b.end {
                value_expression(on, &mut reads);
            }
            crate::data::end_places(&b.end, &mut all);
            if all.iter().any(|q| touches(q) && !(q.item == Some(item) && reads.iter().any(|r| std::ptr::eq(*r, *q)))) {
                return Some("a condition or a CALL");
            }
        }
        None
    }
}

/// What an operation does with an item which is not only its value.
fn operation_name(o: &Operation) -> &'static str {
    match o {
        Operation::Move { .. } => "a MOVE of its characters, or into its group or a part of it",
        Operation::Display { .. } => "DISPLAY",
        Operation::Fill { .. } => "INITIALIZE",
        Operation::Accept { .. } => "ACCEPT",
        Operation::String { .. } | Operation::Unstring { .. } => "STRING or UNSTRING",
        Operation::Tally { .. } | Operation::Replace { .. } | Operation::Convert { .. } => "INSPECT",
        Operation::Write { .. } | Operation::Rewrite { .. } | Operation::Release { .. } => "WRITE, REWRITE or RELEASE",
        Operation::Compute { .. } | Operation::Divide { .. } => "arithmetic with a function or a part of it",
        _ => "another statement",
    }
}
