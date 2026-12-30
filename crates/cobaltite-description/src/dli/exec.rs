//! What the interpreter and compiled programs share of DL/I of IMS: EXEC DLI, and CALL 'CBLTDLI'
//! and 'AIBTDLI'. There is no IMS: the table `ims` of a [`Description`](crate::Description) of the
//! input has the PSB with its PCBs, the databases with their segments, and the input messages.
//! What goes out is told on the output.
//!
//! What calls and commands do is after IMS Application Programming APIs, and IMS Application
//! Programming. There is one program, so nothing is ever locked by another.
//!
//! What executes the program reaches its storage through [`Executes`], with the places of a
//! command as [`Parts`] have them, as for `crate::cics::exec`.

mod call;
mod command;
mod store;

use std::io::Write;
use std::ops::Range;
use std::rc::Rc;

use cobaltite_runtime::dli::Parts;
use cobaltite_runtime::functions::Now;
use cobaltite_runtime::Decimal;

use crate::cics::exec::{decide, quoted, unsettled};
use crate::dli::{fits, Database, Ims, PcbKind};
use crate::executing::Problem;
use crate::{fits as fits_words, words, Description};
use store::{rule_after, satisfies, Cursor, Here, Level, Position, Search, Tree};

pub use call::{asks_itself, is_dli_call, is_executed, Calls, Given};
pub use command::Commands;
pub use store::Status;

const BLANK: Status = *b"  ";

type Done<T> = Result<T, Problem>;

fn wrong<T>(text: impl Into<String>) -> Done<T> {
    Err(Problem::Text(text.into()))
}

/// How much of the description the program used: how many of the messages it got, and how
/// often each status happened.
#[derive(Clone, Debug, Default)]
pub struct Counts {
    pub messages: usize,
    pub forced: Vec<usize>,
}

impl Counts {
    pub fn new(description: &Description) -> Counts {
        Counts { messages: 0, forced: vec![0; description.ims.as_ref().map_or(0, |i| i.status.len())] }
    }

    /// What is in the description, but was not needed.
    pub fn unused(&self, description: &Description) -> Vec<String> {
        let mut out = Vec::new();
        if let Some(ims) = &description.ims {
            out.extend(ims.messages.iter().flatten().skip(self.messages).map(|m| format!("the message in line {}", m.line)));
            for (s, _) in ims.status.iter().zip(&self.forced).filter(|(_, n)| **n == 0) {
                out.push(format!("the status in line {}", s.line));
            }
        }
        out
    }
}

/// What executes the program, for DL/I: where the places of a command are, and the storage. A
/// place is where it starts, as a number which [`Executes::bytes`] takes.
pub trait Executes {
    type Parts: Parts;

    fn dli(&self) -> &Session;
    fn dli_mut(&mut self) -> &mut Session;
    /// The characters of a name, as many as there are up to `length`.
    fn characters(&self, name: &<Self::Parts as Parts>::Name, length: usize) -> Done<Vec<u8>>;
    fn number(&self, n: &<Self::Parts as Parts>::Number) -> Done<Decimal>;
    /// Where an area is, up to the end of its record.
    fn area(&self, a: &<Self::Parts as Parts>::Area) -> Done<Range<usize>>;
    /// The length which the area has now: of a group with OCCURS DEPENDING ON that by the number of its occurrences, of a part by
    /// reference modification that of the part.
    fn area_length(&self, a: &<Self::Parts as Parts>::Area) -> Done<usize>;
    /// Where the DL/I interface block is.
    fn block(&self, t: &<Self::Parts as Parts>::Target) -> Done<Range<usize>>;
    fn bytes(&self, r: Range<usize>) -> &[u8];
    fn bytes_mut(&mut self, r: Range<usize>) -> &mut [u8];
    /// Checks the bytes which a command sends from an area: those whose values are not
    /// defined, as the rest of a record after a short READ, are refused.
    fn sent(&self, a: &<Self::Parts as Parts>::Area, r: Range<usize>) -> Done<()> {
        let _ = (a, r);
        Ok(())
    }
    /// The bytes of an argument of a CALL which it uses, those at `range` of the item `name`: the only way in which a CALL reads
    /// them. They have to be known and not undefined (design/dli.md, "The accessor").
    fn argument_bytes(&self, range: Range<usize>, name: &str) -> Done<Vec<u8>>;
    /// Those up to the first which is not known or undefined, to look at the start of a name.
    fn known_argument_bytes(&self, range: Range<usize>) -> Vec<u8>;
    fn out(&mut self) -> &mut dyn Write;
    fn time_now(&self) -> Done<Now>;
    /// How much of the description was used, if there is one.
    fn counts(&mut self) -> Option<&mut Counts>;
    /// The address of the storage which starts there, which a program can look at.
    fn address_of(&self, at: usize) -> Done<u64>;
    /// A sync point of CICS, for EXEC DLI TERM.
    fn cics_commits(&mut self);
}

/// Of a PCB, while the program is executed.
#[derive(Clone, Debug, Default)]
struct State {
    /// Where its mask is.
    start: usize,
    size: usize,
    position: Position,
    /// Of a modifiable alternate PCB, by CHNG.
    destination: Option<String>,
}

/// A message which goes out when the unit of work is committed.
struct Output {
    pcb: usize,
    destination: String,
    module: Option<String>,
    segments: Vec<Vec<u8>>,
    /// PURG ended it.
    is_complete: bool,
}

/// What there is of IMS while the program is executed.
#[derive(Default)]
pub struct Session {
    ims: Option<Rc<Ims>>,
    trees: Vec<Tree>,
    /// As they were when the last unit of work ended.
    committed: Vec<Tree>,
    pcbs: Vec<State>,
    /// The PSB can be used: in CICS after SCHD, with its options.
    scheduled: bool,
    sysserve: bool,
    nodhabend: bool,
    is_cics: bool,
    /// The input message which the program got last, and its next segment.
    message: Option<(usize, usize)>,
    next_message: usize,
    outputs: Vec<Output>,
    /// XRST was done.
    restarted: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Function {
    GetUnique,
    GetNext,
    GetNextInParent,
}

/// The segments a Get found: all from the root down, and those which it moves.
struct Got {
    path: Vec<usize>,
    moved: Vec<usize>,
}

/// The segment types from the root down to this one.
fn chain(d: &Database, kind: usize) -> Vec<usize> {
    let mut out: Vec<usize> = std::iter::successors(Some(kind), |&k| d.segments[k].parent).collect();
    out.reverse();
    out
}

/// How many bytes the mask of a PCB has.
pub fn mask_size(ims: &Ims, pcb: usize) -> usize {
    match &ims.pcbs[pcb].kind {
        PcbKind::Io => 64,
        PcbKind::Alternate { .. } => 12,
        PcbKind::Database { database, sensitive, .. } => {
            let d = &ims.databases[*database];
            let key = |k: usize| chain(d, k).iter().filter_map(|&s| d.segments[s].key.as_ref()).map(|k| k.length).sum::<usize>();
            36 + sensitive.iter().map(|&k| key(k)).max().unwrap_or(0)
        }
    }
}

/// What the mask of a PCB has when the program starts.
pub fn first_mask(ims: &Ims, pcb: usize) -> Vec<u8> {
    let mut mask = vec![b' '; mask_size(ims, pcb)];
    match &ims.pcbs[pcb].kind {
        PcbKind::Io => {}
        PcbKind::Alternate { destination, .. } => put_text(&mut mask[..8], destination.as_deref().unwrap_or_default()),
        PcbKind::Database { database, procopt, sensitive } => {
            let d = &ims.databases[*database];
            put_text(&mut mask[..8], &d.name);
            mask[8..10].copy_from_slice(b"00");
            put_text(&mut mask[12..16], procopt);
            mask[16..20].fill(0);
            // When the program starts, the type of the database is there.
            put_text(&mut mask[20..28], &d.organization);
            mask[28..32].copy_from_slice(&0u32.to_be_bytes());
            mask[32..36].copy_from_slice(&(sensitive.len() as u32).to_be_bytes());
        }
    }
    mask
}

impl Session {
    /// The databases of the description, and the PCBs, whose masks are at `masks`, as
    /// [`first_mask`] makes them. In CICS the PSB is there after SCHD.
    pub fn new(ims: Rc<Ims>, is_cics: bool, masks: Vec<Range<usize>>) -> Result<Session, String> {
        // Before the program starts, so also for CALL 'CBLTDLI', which EXEC DLI becomes (GUID-32A6B455 of
        // Enterprise Developer 11.0).
        if cobaltite_runtime::charset::ebcdic() {
            return Err("not supported: `ims` of the description of the input with CHARSET\"EBCDIC\", as its segments and keys, the function codes, segment names and search arguments which the program gives, and the status codes and names which DL/I puts into the PCBs are not converted between ASCII and EBCDIC here".into());
        }
        let trees = ims.databases.iter().map(Tree::new).collect::<Result<Vec<_>, _>>()?;
        let pcbs = masks.into_iter().map(|r| State { start: r.start, size: r.len(), ..State::default() }).collect();
        Ok(Session { committed: trees.clone(), trees, pcbs, is_cics, scheduled: !is_cics, ims: Some(ims), ..Session::default() })
    }

    /// Whether the description has `ims`.
    pub fn is_on(&self) -> bool {
        self.ims.is_some()
    }

    /// Where the masks of the PCBs are, which have addresses.
    pub fn areas(&self) -> impl Iterator<Item = Range<usize>> + '_ {
        self.pcbs.iter().map(|s| s.start..s.start + s.size)
    }

    fn ims(&self) -> &Ims {
        self.ims.as_deref().expect("there is a description of IMS")
    }

    /// The database of a DB PCB, its PROCOPT and the segments it can see.
    fn database(&self, p: usize) -> (usize, &str, &[usize]) {
        match &self.ims().pcbs[p].kind {
            PcbKind::Database { database, procopt, sensitive } => (*database, procopt, sensitive),
            _ => unreachable!("it is a DB PCB"),
        }
    }

    /// Whether the PROCOPT allows it: A is G, I, R and D.
    fn may(&self, p: usize, letter: char) -> bool {
        let procopt = self.database(p).1;
        procopt.contains(letter) || procopt.contains('A') && "GIRD".contains(letter)
    }

    /// The levels of a call from the root down to the segment it is for, with those
    /// which it does not have.
    fn levels(&self, p: usize, given: Vec<Level>, pins_missing: bool) -> Result<Vec<Level>, Status> {
        let (db, _, sensitive) = self.database(p);
        let d = &self.ims().databases[db];
        let Some(last) = given.last() else { return Ok(Vec::new()) };
        let kinds = chain(d, last.kind);
        if given.iter().any(|g| !sensitive.contains(&g.kind)) {
            return Err(*b"AC");
        }
        let mut out: Vec<Level> = Vec::new();
        let mut given = given.into_iter().peekable();
        let position = &self.pcbs[p].position;
        let tree = &self.trees[db];
        let established = |i: usize, k: usize| position.path.get(i).copied().filter(|&n| tree.alive(n) && tree.nodes[n].kind == k);
        for (i, &k) in kinds.iter().enumerate() {
            let mut level = match given.next_if(|g| g.kind == k) {
                Some(g) => Level { is_given: true, ..g },
                None => Level { kind: k, pinned: if pins_missing { established(i, k) } else { None }, ..Level::default() },
            };
            if level.here || level.current {
                level.pinned = established(i, k);
            }
            if level.current {
                for (j, above) in out.iter_mut().enumerate() {
                    above.pinned = established(j, above.kind);
                }
            }
            if let Some(keys) = level.concatenated.take() {
                let mut at = 0;
                for (j, l) in out.iter_mut().chain([&mut level]).enumerate() {
                    let Some(key) = &d.segments[kinds[j]].key else { return Err(*b"AJ") };
                    let Some(value) = keys.get(at..at + key.length) else { return Err(*b"AJ") };
                    at += key.length;
                    let test = store::Test { start: key.start, operator: store::Ordering2::Equal, value: value.to_vec(), is_key: true };
                    l.tests = vec![vec![test]];
                }
            }
            out.push(level);
        }
        // They are not in the order of the hierarchy.
        if given.next().is_some() {
            return Err(*b"AC");
        }
        Ok(out)
    }

    /// What was retrieved with hold is not held any more: "IMS rejects the DLET call if the preceding call for the PCB was not a Get Hold,
    /// REPL, or DLET call" (IMS 13 Application Programming APIs SC19-3647-01, pp. 8-9, 15).
    fn release(&mut self, p: usize) {
        self.pcbs[p].position.held.clear();
    }

    /// "An unsuccessful GU or GN call cancels parentage" (SC19-3647-01, p. 18), also that of P, which "is canceled by a subsequent GU, GHU, GN,
    /// or GHN" (p. 222). So it ends when the call begins, also where that is rejected; [`Session::get`] sets it anew.
    fn loses_parent(&mut self, p: usize) {
        let position = &mut self.pcbs[p].position;
        (position.parentage, position.parent_by_code) = (None, false);
    }

    /// GU, GN and GNP, with or without hold. GA and GK come with what was found.
    fn get(&mut self, p: usize, function: Function, given: Vec<Level>, hold: bool) -> Done<(Status, Option<Got>)> {
        let is_unqualified = given.is_empty();
        if !self.may(p, 'G') || given.iter().any(|l| l.moved) && !self.database(p).1.contains('P') {
            return Ok((*b"AM", None));
        }
        let (db, _, sensitive) = self.database(p);
        let sensitive = sensitive.to_vec();
        let ims = self.ims.clone().expect("there is one");
        let d = &ims.databases[db];
        let levels = match self.levels(p, given, function == Function::GetUnique) {
            Ok(l) => l,
            Err(s) => return Ok((s, None)),
        };
        let position = self.pcbs[p].position.clone();
        let tree = &self.trees[db];
        let parentage = position.parentage.filter(|&n| tree.alive(n));
        let found = if is_unqualified {
            let (from, under) = match function {
                Function::GetUnique => (Cursor::Start, None),
                Function::GetNext => (position.cursor, None),
                Function::GetNextInParent => match parentage {
                    Some(parent) => (position.cursor, Some(parent)),
                    None => return Ok((*b"GP", None)),
                },
            };
            match tree.next_in_order(from, &sensitive, under) {
                Some(n) => {
                    let path = tree.path_to(n);
                    let crosses = position.path.first().is_some_and(|&r| r != path[0]);
                    if tree.has_new_roots && crosses && function == Function::GetNext {
                        return wrong("not supported: going on to the next root, whose order the description does not tell, as roots were inserted");
                    }
                    Ok(path)
                }
                None if function == Function::GetNext => Err(None),
                None => Err(Some((position.path.clone(), position.cursor))),
            }
        } else {
            let (parent, above, wanted) = match function {
                Function::GetNextInParent => {
                    let Some(parent) = parentage else { return Ok((*b"GP", None)) };
                    let depth = d.segments[tree.nodes[parent].kind].level;
                    if levels.len() <= depth {
                        return Ok((*b"GP", None));
                    }
                    // Not the path of the position, which is elsewhere after ISRT.
                    let above = tree.path_to(parent);
                    let is_above = levels.iter().zip(&above).all(|(l, &n)| l.kind == tree.nodes[n].kind);
                    // A qualified one is "satisfied by the current position at that level" (SC19-3647-01, p. 19).
                    let holds = |(i, l): (usize, &Level)| {
                        let at = position.path.get(i).filter(|&&n| tree.alive(n) && tree.nodes[n].kind == l.kind);
                        l.tests.is_empty() || at.is_some_and(|&n| satisfies(&tree.nodes[n].data, &l.tests))
                    };
                    if !is_above || !levels[..depth].iter().enumerate().all(holds) {
                        // The position is as it was.
                        return Ok((*b"GE", None));
                    }
                    (Some(parent), above, &levels[depth..])
                }
                _ => (None, Vec::new(), &levels[..]),
            };
            let from = if function == Function::GetUnique { Cursor::Start } else { position.cursor };
            match Search::run(tree, d, wanted, parent, above, from) {
                Ok(path) => Ok(path),
                Err((_, Some(problem))) => return wrong(problem),
                Err((m, None)) if m.at_end && function == Function::GetNext => Err(None),
                Err((m, None)) => Err(Some((m.path, m.cursor))),
            }
        };
        let state = &mut self.pcbs[p].position;
        let path = match found {
            Ok(path) => path,
            Err(None) => {
                *state = Position { last: state.last, ..Position::default() };
                return Ok((*b"GB", None));
            }
            Err(Some((path, cursor))) => {
                // At a level which is satisfied "P is still valid", also after GE (SC19-3647-01, p. 222).
                let by_code = levels.iter().rposition(|l| l.sets_parent).and_then(|i| path.get(i)).copied();
                state.path = path;
                state.cursor = cursor;
                if by_code.is_some() {
                    (state.parentage, state.parent_by_code) = (by_code, true);
                }
                return Ok((*b"GE", None));
            }
        };
        let target = *path.last().expect("it found one");
        let kind = self.trees[db].nodes[target].kind;
        let mut status = BLANK;
        if is_unqualified && function != Function::GetUnique {
            match position.path.last().map(|&n| (position.path.len(), self.trees[db].nodes[n].kind)) {
                Some((depth, _)) if path.len() < depth => status = *b"GA",
                Some((depth, k)) if path.len() == depth && k != kind => status = *b"GK",
                _ => {}
            }
        }
        let is_moved = |i: usize| levels.get(i).is_some_and(|l| l.moved) || i + 1 == path.len();
        let moved: Vec<usize> = path.iter().enumerate().filter(|(i, _)| is_moved(*i)).map(|(_, n)| *n).collect();
        let sets = path.iter().zip(&levels).filter(|(_, l)| l.sets_parent).map(|(n, _)| *n).last();
        let state = &mut self.pcbs[p].position;
        state.cursor = Cursor::After(target);
        state.last = Some(kind);
        (state.parentage, state.parent_by_code) = match function {
            _ if sets.is_some() => (sets, true),
            Function::GetNextInParent => (state.parentage, state.parent_by_code),
            _ => (Some(target), false),
        };
        state.held = if hold { moved.clone() } else { Vec::new() };
        state.path = path.clone();
        Ok((status, Some(Got { path, moved })))
    }

    /// ISRT: those from the first level with data on are inserted.
    fn insert(&mut self, p: usize, given: Vec<Level>, data: Vec<Vec<u8>>) -> Done<Status> {
        if self.database(p).1.contains('L') {
            return wrong("not supported: loading a database, with PROCOPT=L or LS");
        }
        if !self.may(p, 'I') {
            return Ok(*b"AM");
        }
        if given.last().is_some_and(|l| !l.tests.is_empty() || l.concatenated.is_some()) {
            return Ok(*b"AJ");
        }
        let db = self.database(p).0;
        let ims = self.ims.clone().expect("there is one");
        let d = &ims.databases[db];
        let levels = match self.levels(p, given, true) {
            Ok(l) => l,
            Err(s) => return Ok(s),
        };
        let first = levels.len() - data.len();
        if levels[first..].iter().any(|l| !l.is_given) {
            return wrong("not supported: a path insert which does not have each segment it inserts");
        }
        if levels[first..].iter().zip(&data).any(|(l, bytes)| fits(&d.segments[l.kind], bytes).is_err()) {
            return Ok(*b"V1");
        }
        let mut path = if first == 0 {
            Vec::new()
        } else {
            match Search::run(&self.trees[db], d, &levels[..first], None, Vec::new(), Cursor::Start) {
                Ok(path) => path,
                Err((_, Some(problem))) => return wrong(problem),
                Err((m, None)) => {
                    let state = &mut self.pcbs[p].position;
                    (state.path, state.cursor) = (m.path, m.cursor);
                    return Ok(*b"GE");
                }
            }
        };
        for (l, bytes) in levels[first..].iter().zip(data) {
            let parent = path.last().copied();
            let tree = &self.trees[db];
            let list = match parent {
                Some(n) => &tree.nodes[n].children,
                None => &tree.roots,
            };
            // Where the position is among the segments under the parent, for HERE.
            let here = match self.pcbs[p].position.cursor {
                Cursor::Before(x) => list.iter().position(|&c| c == x).map(|at| Here { at, of: x }),
                Cursor::After(x) | Cursor::Past(x) => list.iter().position(|&c| c == x).map(|i| Here { at: i + 1, of: x }),
                Cursor::Start | Cursor::End => None,
            };
            let random = parent.is_none() && d.is_random();
            let segment = &d.segments[l.kind];
            // "This is true for HDAM and PHDAM root segments and for dependent segments in any type of database" (SC19-3647-01, p. 28).
            let counts = parent.is_some() || matches!(d.organization.as_str(), "HDAM" | "PHDAM");
            let rule = if counts { rule_after(segment.rule, l.first, l.last) } else { Some(segment.rule) };
            // Only the first one of a path can have others beside it, so nothing was inserted yet.
            if rule.is_none() && tree.has_equals(d, parent, l.kind, &bytes) {
                return unsettled(decide("UDL005"), format!(
                    "not supported: ISRT of {}, which has insert = \"here\", with the command codes F and L together, as no manual tells which of them counts",
                    segment.name
                ));
            }
            match tree.place(d, parent, l.kind, &bytes, Some((rule.unwrap_or(segment.rule), here)), random) {
                Ok(at) => {
                    let n = self.trees[db].add(parent, l.kind, bytes, at);
                    self.trees[db].has_new_roots |= random;
                    path.push(n);
                }
                Err(same) => {
                    let state = &mut self.pcbs[p].position;
                    state.cursor = Cursor::Before(same);
                    state.path = path;
                    return Ok(*b"II");
                }
            }
        }
        let state = &mut self.pcbs[p].position;
        state.cursor = Cursor::After(*path.last().expect("it inserted one"));
        // "ISRT affects parentage only when you insert a segment that is not a dependent of the established parent" (SC19-3647-01, p. 18).
        let tree = &self.trees[db];
        if !state.parent_by_code && state.parentage.is_some_and(|parent| !tree.is_under(path[first], parent)) {
            state.parentage = None;
        }
        state.path = path;
        Ok(BLANK)
    }

    /// Whether GU, or GN if `is_next`, of the I/O PCB has a segment of a message to give. Else it ends with a status.
    fn has_text(&self, is_next: bool) -> bool {
        let Some(messages) = &self.ims().messages else { return false };
        match self.message {
            Some((m, segment)) if is_next => messages[m].segments.get(segment).is_some(),
            None if is_next => false,
            _ => messages.get(self.next_message).is_some(),
        }
    }

    /// The types of the segments which the last Get Hold retrieved.
    fn held(&self, p: usize) -> Vec<usize> {
        let db = self.database(p).0;
        self.pcbs[p].position.held.iter().map(|&n| self.trees[db].nodes[n].kind).collect()
    }

    /// DLET of one which the last Get Hold retrieved: the first of them, or that of this type.
    fn delete(&mut self, p: usize, kind: Option<usize>) -> Done<Status> {
        if !self.may(p, 'D') {
            return Ok(*b"AM");
        }
        let db = self.database(p).0;
        let held = std::mem::take(&mut self.pcbs[p].position.held);
        let Some(&first) = held.first() else { return Ok(*b"DJ") };
        let n = match kind {
            None => first,
            Some(k) => match held.iter().find(|&&n| self.trees[db].nodes[n].kind == k) {
                Some(&n) => n,
                None => {
                    let name = &self.ims().databases[db].segments[k].name;
                    return wrong(format!("not supported: DLET of {name}, which the last Get Hold did not retrieve"));
                }
            },
        };
        let tree = &self.trees[db];
        let next = tree.next_after(n);
        let mut parents: Vec<usize> = std::iter::successors(tree.nodes[n].parent, |&x| tree.nodes[x].parent).collect();
        parents.reverse();
        let ims = self.ims.clone().expect("there is one");
        for (i, state) in self.pcbs.iter_mut().enumerate() {
            if !matches!(&ims.pcbs[i].kind, PcbKind::Database { database, .. } if *database == db) {
                continue;
            }
            let position = &mut state.position;
            let under = |x: usize| tree.is_under(x, n);
            if let Cursor::After(x) | Cursor::Past(x) | Cursor::Before(x) = position.cursor {
                if under(x) {
                    position.cursor = next;
                }
            }
            if let Some(i) = position.path.iter().position(|&x| under(x)) {
                position.path.truncate(i);
            }
            position.parentage = position.parentage.filter(|&x| !under(x));
            position.held.retain(|&x| !under(x));
        }
        self.pcbs[p].position.path = parents;
        self.trees[db].remove(n);
        Ok(BLANK)
    }

    /// REPL of those which the last Get Hold retrieved, by their types. They stay held: "After one Get Hold call, multiple REPL calls or a DLET call following a REPL
    /// call are valid, but multiple DLET calls are not" (IMS/ESA 6 Messages and Codes GC26-8739-05, p. 1028).
    fn replace(&mut self, p: usize, all: Vec<(usize, Vec<u8>)>) -> Done<Status> {
        if !self.may(p, 'R') {
            return Ok(*b"AM");
        }
        let db = self.database(p).0;
        let held = self.pcbs[p].position.held.clone();
        if held.is_empty() {
            return Ok(*b"DJ");
        }
        let ims = self.ims.clone().expect("there is one");
        let d = &ims.databases[db];
        let mut changes = Vec::new();
        for (kind, data) in all {
            let Some(&n) = held.iter().find(|&&n| self.trees[db].nodes[n].kind == kind) else {
                return wrong(format!("not supported: REPL of {}, which the last Get Hold did not retrieve", d.segments[kind].name));
            };
            if fits(&d.segments[kind], &data).is_err() {
                return Ok(*b"V1");
            }
            if self.trees[db].key(d, n) != d.segments[kind].key.as_ref().map(|k| &data[k.start..k.start + k.length]) {
                return Ok(*b"DA");
            }
            changes.push((n, data));
        }
        for (n, data) in changes {
            self.trees[db].nodes[n].data = data;
        }
        Ok(BLANK)
    }

    /// The level, the name and the concatenated key of the lowest segment on the path.
    fn feedback(&self, p: usize) -> (usize, String, Vec<u8>) {
        let db = self.database(p).0;
        let d = &self.ims().databases[db];
        let tree = &self.trees[db];
        let path = &self.pcbs[p].position.path;
        match path.last() {
            Some(&n) => (path.len(), d.segments[tree.nodes[n].kind].name.clone(), tree.concatenated_key(d, path)),
            None => (0, String::new(), Vec::new()),
        }
    }

    /// The data of a segment.
    fn data(&self, p: usize, n: usize) -> &[u8] {
        &self.trees[self.database(p).0].nodes[n].data
    }

    // -- units of work -------------------------------------------------------

    fn lose_positions(&mut self) {
        for s in &mut self.pcbs {
            s.position = Position::default();
        }
    }

    /// Gives the lines for the messages which go out.
    fn commit(&mut self) -> Vec<String> {
        self.committed = self.trees.clone();
        self.lose_positions();
        std::mem::take(&mut self.outputs).iter().map(told).collect()
    }

    fn roll_back(&mut self) {
        self.trees = self.committed.clone();
        self.lose_positions();
        self.outputs.clear();
    }
}

/// `DL/I message to LTERM1: 'A' 'B'`
fn told(o: &Output) -> String {
    let module = o.module.as_ref().map_or(String::new(), |m| format!(" MOD({m})"));
    let segments: Vec<String> = o.segments.iter().map(|s| quoted(s)).collect();
    format!("DL/I message to {}{module}: {}", o.destination, segments.join(" "))
}

/// A segment of a message, after its length LL and ZZ.
fn framed(text: &[u8]) -> Vec<u8> {
    [&(text.len() as u16 + 4).to_be_bytes()[..], &[0, 0], text].concat()
}

/// Digits in packed decimal, with the sign F.
fn packed(digits: &str) -> Vec<u8> {
    let mut all: Vec<u8> = digits.bytes().map(|b| b - b'0').chain([0xF]).collect();
    if all.len() % 2 == 1 {
        all.insert(0, 0);
    }
    all.chunks(2).map(|c| (c[0] << 4) | c[1]).collect()
}

fn day_of_year(year: i32, month: u32, day: u32) -> u32 {
    use chrono::Datelike;
    chrono::NaiveDate::from_ymd_opt(year, month, day).map_or(0, |d| d.ordinal())
}

/// A name which a program gives IMS, without the blanks after it: of a segment, a field, a PCB, a
/// function, an MFS module. The names of IMS and of the description are ASCII (`crate::dli`), so a
/// name with other bytes is shown as X'..', which names nothing: what IMS does for a name which it
/// does not know then happens, as AC for a segment or AD for a function. Its bytes are never read
/// as characters which they are not.
fn name_text(bytes: &[u8]) -> String {
    let bytes = bytes.trim_ascii_end();
    match bytes.is_ascii() {
        true => String::from_utf8(bytes.to_vec()).expect("it is ASCII"),
        false => format!("X'{}'", bytes.iter().map(|b| format!("{b:02X}")).collect::<String>()),
    }
}

/// The segment type of a name in a database.
fn kind_of(d: &Database, name: &str) -> Option<usize> {
    d.segments.iter().position(|s| s.name.eq_ignore_ascii_case(name.trim_end()))
}

/// The data of a segment in an area: all of one of fixed length, and as long as its first
/// two bytes tell for one of variable length.
fn segment_data(d: &Database, kind: usize, area: &[u8]) -> Option<Vec<u8>> {
    let s = &d.segments[kind];
    let length = match s.shortest {
        None => s.length,
        Some(_) => u16::from_be_bytes([*area.first()?, *area.get(1)?]) as usize,
    };
    area.get(..length).map(<[u8]>::to_vec)
}

/// Puts a text into a field, with spaces after it.
fn put_text(to: &mut [u8], text: &str) {
    to.fill(b' ');
    let n = text.len().min(to.len());
    to[..n].copy_from_slice(&text.as_bytes()[..n]);
}

/// The end of the program, and sync points.
pub trait Units: Executes {
    /// The program ended as it should: what it did is committed.
    fn dli_ends(&mut self) -> Done<()> {
        if self.dli().is_on() {
            self.dli_commit()?;
        }
        Ok(())
    }

    fn dli_commit(&mut self) -> Done<()> {
        for line in self.dli_mut().commit() {
            writeln!(self.out(), "{line}")?;
        }
        Ok(())
    }

    /// SYNCPOINT of CICS, which also ends the PSB.
    fn dli_sync_point(&mut self, rolls_back: bool) -> Done<()> {
        if !self.dli().is_on() {
            return Ok(());
        }
        if rolls_back {
            self.dli_mut().roll_back();
        } else {
            self.dli_commit()?;
        }
        let session = self.dli_mut();
        session.scheduled = !session.is_cics;
        Ok(())
    }
}

impl<E: Executes + ?Sized> Units for E {}

/// The PCBs and the messages.
trait Pcbs: Executes {
    /// The part of a mask which DL/I writes: only that becomes known, so never more than is written.
    fn field(&mut self, p: usize, part: Range<usize>) -> &mut [u8] {
        let start = self.dli().pcbs[p].start;
        self.bytes_mut(start + part.start..start + part.end)
    }

    fn set_status(&mut self, p: usize, status: Status) {
        self.field(p, 10..12).copy_from_slice(&status);
    }

    /// Sets what a DB PCB tells of the position.
    fn set_feedback(&mut self, p: usize) {
        let (level, name, key) = self.dli().feedback(p);
        self.field(p, 8..10).copy_from_slice(format!("{level:02}").as_bytes());
        put_text(self.field(p, 20..28), &name);
        self.field(p, 28..32).copy_from_slice(&(key.len() as u32).to_be_bytes());
        self.field(p, 36..36 + key.len()).copy_from_slice(&key);
    }

    /// The words for a status in the description: the function, the PCB, and the segments.
    fn dli_words(&self, function: &str, p: usize, segments: &[String]) -> Vec<String> {
        let ims = self.dli().ims();
        let pcb = &ims.pcbs[p];
        let name = match &pcb.kind {
            PcbKind::Io => "IOPCB".to_string(),
            _ if pcb.name.is_some() => pcb.name.clone().unwrap_or_default(),
            PcbKind::Alternate { destination, .. } => destination.clone().unwrap_or_default(),
            PcbKind::Database { database, .. } => ims.databases[*database].name.clone(),
        };
        let all: Vec<String> = [function.trim().to_string(), name].into_iter().chain(segments.iter().cloned()).collect();
        words(&all.join(" "))
    }

    /// A status which the description has for this call.
    fn dli_forced(&mut self, command: &[String]) -> Option<Status> {
        let ims = self.dli().ims.clone()?;
        let counts = self.counts()?;
        let found = ims.status.iter().enumerate().find(|(i, f)| (f.repeats || counts.forced[*i] == 0) && fits_words(&f.command, command));
        let (i, f) = found?;
        counts.forced[i] += 1;
        Some(f.status)
    }

    /// GU and GN of the I/O PCB: the next message, or its next segment.
    fn get_message(&mut self, p: usize, is_next: bool) -> Done<Result<Vec<u8>, Status>> {
        let ims = self.dli().ims.clone().expect("there is one");
        let Some(messages) = &ims.messages else { return Ok(Err(*b"AL")) };
        if is_next {
            let Some((m, segment)) = self.dli().message else { return Ok(Err(*b"QE")) };
            let Some(text) = messages[m].segments.get(segment) else { return Ok(Err(*b"QD")) };
            self.dli_mut().message = Some((m, segment + 1));
            return Ok(Ok(framed(text)));
        }
        // With MODE=SNGL each message is a unit of work.
        if self.dli().message.is_some() && ims.single == Some(true) {
            self.dli_commit()?;
        }
        let Some(message) = messages.get(self.dli().next_message) else { return Ok(Err(*b"QC")) };
        let now = self.time_now().map_err(|_| Problem::Text("GU of the I/O PCB gives the date and time, so the description of the input needs `now`".into()))?;
        let m = self.dli().next_message;
        self.dli_mut().next_message += 1;
        self.dli_mut().message = Some((m, 1));
        if let Some(counts) = self.counts() {
            counts.messages += 1;
        }
        let day = day_of_year(now.year, now.month, now.day);
        put_text(self.field(p, 0..8), &message.terminal);
        let century = if now.year >= 2000 { 1 } else { 0 };
        self.field(p, 12..16).copy_from_slice(&packed(&format!("{century}{:02}{day:03}", now.year % 100)));
        self.field(p, 16..20).copy_from_slice(&packed(&format!("{:02}{:02}{:02}{}", now.hour, now.minute, now.second, now.hundredths / 10)));
        self.field(p, 20..24).copy_from_slice(&(m as u32 + 1).to_be_bytes());
        put_text(self.field(p, 24..32), message.module.as_deref().unwrap_or_default());
        put_text(self.field(p, 32..40), message.user.as_deref().unwrap_or_default());
        put_text(self.field(p, 40..48), message.group.as_deref().unwrap_or_default());
        self.field(p, 48..52).copy_from_slice(&packed(&format!("{:04}{day:03}", now.year)));
        let time = format!("{:02}{:02}{:02}{:02}0000", now.hour, now.minute, now.second, now.hundredths);
        let time: Vec<u8> = time.as_bytes().chunks(2).map(|c| ((c[0] - b'0') << 4) | (c[1] - b'0')).collect();
        self.field(p, 52..58).copy_from_slice(&time);
        Ok(Ok(framed(&message.segments[0])))
    }

    /// ISRT of a segment of a message to the I/O PCB or an alternate PCB.
    fn insert_message(&mut self, p: usize, text: Vec<u8>, module: Option<String>) -> Done<Status> {
        let ims = self.dli().ims.clone().expect("there is one");
        let destination = match &ims.pcbs[p].kind {
            PcbKind::Io => {
                let Some(messages) = &ims.messages else { return Ok(*b"AL") };
                let Some((m, _)) = self.dli().message else { return wrong("not supported: ISRT to the I/O PCB before the program got a message") };
                messages[m].terminal.clone()
            }
            PcbKind::Alternate { destination, .. } => match self.dli().pcbs[p].destination.clone().or(destination.clone()) {
                Some(d) => d,
                None => return Ok(*b"A3"),
            },
            PcbKind::Database { .. } => unreachable!("it is for messages"),
        };
        let session = self.dli_mut();
        match session.outputs.iter().position(|o| o.pcb == p && !o.is_complete) {
            Some(_) if module.is_some() => Ok(*b"A5"),
            Some(i) => {
                session.outputs[i].segments.push(text);
                Ok(BLANK)
            }
            None => {
                session.outputs.push(Output { pcb: p, destination, module, segments: vec![text], is_complete: false });
                Ok(BLANK)
            }
        }
    }

    /// PURG: the message is complete, and one of an express PCB goes out now.
    fn purge_message(&mut self, p: usize) -> Done<()> {
        let express = matches!(self.dli().ims().pcbs[p].kind, PcbKind::Alternate { express: true, .. });
        if let Some(i) = self.dli().outputs.iter().position(|o| o.pcb == p && !o.is_complete) {
            if express {
                let o = self.dli_mut().outputs.remove(i);
                writeln!(self.out(), "{}", told(&o))?;
            } else {
                self.dli_mut().outputs[i].is_complete = true;
            }
        }
        Ok(())
    }

    /// CHNG of a modifiable alternate PCB.
    fn change(&mut self, p: usize, destination: &[u8]) -> Status {
        match self.dli().ims().pcbs[p].kind {
            PcbKind::Alternate { modifiable: true, .. } => {
                let name = name_text(destination);
                put_text(self.field(p, 0..8), &name);
                self.dli_mut().pcbs[p].destination = Some(name);
                BLANK
            }
            _ => *b"A2",
        }
    }
}

impl<E: Executes + ?Sized> Pcbs for E {}
