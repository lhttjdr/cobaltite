//! The storage of a run, and the recorder of what its statements read and write ([`Flow`]), against
//! which tests check the data flow graph (design/flow-trace.md).
//!
//! Each `memory[range]` is a read, and each mutable one a write. One for which the statement found no
//! place is told as such ([`Flow::without_place`]). Without a recorder it is only a look whether there is one.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::ops::{Deref, DerefMut, Index, IndexMut, Range};

use cobaltite_ir::{Area, Place, Position, Program};

/// After so many executions of statements which write, or so many different accesses, the recorder stops.
const MOST: usize = 20_000_000;

/// The data of all programs.
#[derive(Default)]
pub(crate) struct Memory {
    bytes: Vec<u8>,
    recorder: Option<Box<RefCell<Recorder>>>,
}

/// What the statements of a run read and wrote, each once.
#[derive(Clone, Debug, Default)]
pub struct Flow {
    /// The statements, which the others name by their index: the program and the position.
    pub sites: Vec<(usize, Position)>,
    pub uses: Vec<Used>,
    pub reaches: Vec<Reached>,
    /// The statements which read (`false`) or wrote (`true`) bytes for which they found no place, so that no item is known.
    pub without_place: Vec<(usize, bool)>,
    /// Reads of a place which the list of checks does not have for what was executed.
    pub unlisted: Vec<Unlisted>,
    /// The run was too long to be recorded to its end.
    pub is_cut: bool,
}

/// An operation, the end of a block or a condition read a place for which `cobaltite_ir::undefined` or `cobaltite_ir::unknown`
/// has no check there (design/checks-of-operations.md).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Unlisted {
    pub site: usize,
    /// The variant of the IR, such as `Write`.
    pub of: String,
    /// `defined` or `known`.
    pub check: &'static str,
    /// Which part of the statement read it, for a part whose reads the list does not have ([`AFTER`], [`RETURNING`], [`STORAGE`]); else empty.
    pub role: &'static str,
    /// The place, in brackets if it is no item of the program, as the record area of a file.
    pub name: String,
}

/// The statement was done, and puts there what came of it: FILE STATUS, RELATIVE KEY, the lengths.
const AFTER: &str = "after";
/// Where the item after GIVING or RETURNING is.
pub(crate) const RETURNING: &str = "returning";
/// Storage which a statement or a routine looks at itself, as only it knows how much of it it reads.
pub(crate) const STORAGE: &str = "storage";

/// The bytes of an item, as the statement of a program names them.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Named {
    /// The program which describes the item, and which of its items it is. `None` where the program does not name
    /// one: an index, or the record area of a file.
    pub program: usize,
    pub item: Option<usize>,
    pub name: String,
    /// Where they are, in the storage of that program.
    pub area: Area,
    pub at: Range<usize>,
}

/// A statement read or wrote these bytes.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Used {
    pub site: usize,
    pub named: Named,
    pub writes: bool,
    /// Only for how many occurrences a table has (OCCURS DEPENDING ON), which the statement need not name.
    pub is_count: bool,
    /// Not by itself, but by a program which it called.
    pub is_below: bool,
    /// By its GLOBAL name in the program which was called: the statement does not pass it.
    pub is_global: bool,
    /// The site of the statement which did it: `site`, or in an entry of the REPORT SECTION, where no statement stands, the last GENERATE,
    /// INITIATE or TERMINATE which its program came to.
    pub by: usize,
    /// Of each program which was called and has not come back, from the statement on down to the one which used the bytes.
    pub path: Vec<Below>,
}

/// What a program below a CALL does while the bytes are used.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Below {
    /// As [`Used::by`].
    pub by: usize,
    /// The bytes as this statement names them, if it does.
    pub of: Option<OfItem>,
}

/// [`Named`] without its bytes.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct OfItem {
    pub program: usize,
    pub item: Option<usize>,
    pub name: String,
    pub area: Area,
}

/// A statement read what the other one was the last to write.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Reached {
    pub writer: usize,
    pub reader: usize,
    pub named: Named,
    /// The program was called again since: what one call left for the next.
    pub is_later_call: bool,
    /// As [`Used::by`], of the two statements.
    pub by_writer: usize,
    pub by_reader: usize,
    /// The statements below the one which wrote, as [`Used::path`]: each by its [`Used::by`]. What each of them names is a
    /// write of it in [`Flow::uses`].
    pub writer_path: Vec<usize>,
    pub reader_path: Vec<Below>,
    /// For a later call: the statements which entered the activations of the writer and of the reader.
    pub entered_writer: Option<usize>,
    pub entered_reader: Option<usize>,
}

/// What the lowered programs do not tell of the reports of a program, for the recorder.
#[derive(Clone, Debug, Default)]
pub struct ReportPlaces {
    /// Each node in the entries of the REPORT SECTION.
    pub entries: Vec<Position>,
    /// The statements in the USE BEFORE REPORTING sections.
    pub procedures: Vec<Position>,
}

/// The execution of a statement which wrote something.
#[derive(Clone, Copy)]
struct Node {
    activation: u32,
    site: u32,
    execution: u32,
    /// As [`Used::by`].
    by: u32,
    /// As [`Level::own_run`].
    report_run: u32,
    /// As [`Level::entered`].
    entered: u32,
    /// That of the statement which called the program.
    above: u32,
}

/// No statement wrote it: it has its first value.
const NONE: u32 = u32::MAX;

/// A place which the statement has found.
struct Found {
    place: Key,
    at: Range<usize>,
    program: usize,
    item: Option<usize>,
    name: String,
    area: Area,
    /// Where the area starts.
    base: usize,
}

/// Which place of the IR it is, for one of an item any place of this item with the same description: a function which goes through a
/// table makes places of its own.
type Key = (Option<usize>, usize, usize);

fn key(place: &Place) -> Key {
    (place.item, std::rc::Rc::as_ptr(&place.kind).addr(), if place.item.is_some() { 0 } else { place.address })
}

/// The checks which the lists have for what is executed.
struct Listed {
    depth: usize,
    of: String,
    defined: Vec<Key>,
    known: Vec<Key>,
}

/// A program which has not come back.
struct Level {
    activation: u32,
    program: usize,
    site: u32,
    execution: u32,
    /// As [`Used::by`].
    by: u32,
    /// The last GENERATE, INITIATE or TERMINATE, or [`NONE`].
    report: u32,
    /// The number of the execution of that statement, from its start until the program executes another statement outside of a USE
    /// BEFORE REPORTING section; else 0. `execution` is another one after each entry at which the statement prints.
    report_run: u32,
    /// `report_run` if what is executed is by that statement, else 0.
    own_run: u32,
    /// The statement which called the program, or [`NONE`].
    entered: u32,
    /// Its [`Node`], once it wrote something.
    node: u32,
    found: Vec<Found>,
    /// The places which a CALL and the like passes by reference, and its item of RETURNING.
    passed: Vec<Key>,
}

#[derive(Default)]
struct Recorder {
    /// Of each program, where its statements start and end, and those among them which are for reports.
    statements: Vec<Vec<(Position, Position)>>,
    of_reports: Vec<Vec<Position>>,
    /// Of each program, if the caller tells them.
    report_places: Vec<ReportPlaces>,
    report_runs: u32,
    sites: Vec<(usize, Position)>,
    /// Of each site.
    kinds: Vec<Kind>,
    by_position: HashMap<(usize, i32, i32, String), u32>,
    levels: Vec<Level>,
    activations: u32,
    executions: u32,
    nodes: Vec<Node>,
    /// For each byte, its last [`Node`].
    writers: Vec<u32>,
    uses: HashSet<Used>,
    reaches: HashSet<Reached>,
    without_place: HashSet<(usize, bool)>,
    listed: Option<Listed>,
    /// The role of what is read now ([`Unlisted::role`]).
    role: &'static str,
    unlisted: HashSet<Unlisted>,
    /// While the number of occurrences of a table is looked up.
    is_counting: bool,
    is_cut: bool,
}

/// What stands at a site.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Statement,
    /// GENERATE, INITIATE or TERMINATE.
    OfReport,
    /// In a USE BEFORE REPORTING section.
    BeforeReporting,
    /// In an entry of the REPORT SECTION.
    Entry,
    /// No statement, as the end of the program.
    Other,
}

fn same(a: &Position, b: &Position) -> bool {
    (a.line, a.column) == (b.line, b.column) && same_text(a, b)
}

/// Whether two positions are in the same text, brought in by the same COPY.
fn same_text(a: &Position, b: &Position) -> bool {
    a.file == b.file
        && match (&a.copied_at, &b.copied_at) {
            (None, None) => true,
            (Some(a), Some(b)) => same(a, b),
            _ => false,
        }
}

/// The statement of the program whose operation has this position, by where it starts.
pub fn statement_of(program: &Program, position: &Position) -> Position {
    let statements: Vec<(Position, Position)> = program.statements.iter().map(|s| (s.position.clone(), s.end.clone())).collect();
    statement_at(&statements, position).clone()
}

/// The bytes which a place of the program `of` can have, with all occurrences of its tables, as a run would name them.
pub fn named(programs: &[Program], of: usize, place: &Place) -> Named {
    Named { program: owner(programs, of, place), item: place.item, name: place.name.clone(), area: own(place.area), at: place.extent() }
}

/// Where the innermost statement around a position starts: an operation can be of a phrase of its statement.
fn statement_at<'a>(statements: &'a [(Position, Position)], position: &'a Position) -> &'a Position {
    let is_in = |(start, end): &&(Position, Position)| {
        same_text(start, position)
            && (start.line, start.column) <= (position.line, position.column)
            && (!same_text(end, position) || (position.line, position.column) <= (end.line, end.column))
    };
    statements.iter().filter(is_in).map(|(start, _)| start).max_by_key(|p| (p.line, p.column)).unwrap_or(position)
}

impl Recorder {
    fn site(&mut self, program: usize, position: &Position) -> u32 {
        // Two texts of one copybook are two places.
        let mut around = position.file.as_deref().unwrap_or_default().to_string();
        let mut up = position.copied_at.as_deref();
        while let Some(p) = up {
            around += &format!("|{}:{}:{}", p.file.as_deref().unwrap_or_default(), p.line, p.column);
            up = p.copied_at.as_deref();
        }
        let key = (program, position.line, position.column, around);
        if let Some(&site) = self.by_position.get(&key) {
            return site;
        }
        let of = statement_at(&self.statements[program], position);
        let site = if same(of, position) {
            let is_among = |of: fn(&ReportPlaces) -> &Vec<Position>| self.report_places.get(program).is_some_and(|r| of(r).iter().any(|p| same(p, position)));
            let kind = match () {
                _ if is_among(|r| &r.procedures) => Kind::BeforeReporting,
                _ if self.of_reports[program].iter().any(|p| same(p, position)) => Kind::OfReport,
                _ if self.statements[program].iter().any(|(start, _)| same(start, position)) => Kind::Statement,
                _ if is_among(|r| &r.entries) => Kind::Entry,
                _ => Kind::Other,
            };
            self.kinds.push(kind);
            self.sites.push((program, position.clone()));
            self.sites.len() as u32 - 1
        } else {
            self.site(program, &of.clone())
        };
        self.by_position.insert(key, site);
        site
    }

    /// The statement which is executed next, in a program which so many others wait for.
    fn at(&mut self, program: usize, depth: usize, position: &Position) {
        let site = self.site(program, position);
        self.role = "";
        self.levels.truncate(depth + 1);
        // XCTL and the like put another program into the place of one.
        if self.levels.get(depth).is_some_and(|l| l.program != program) {
            self.levels.truncate(depth);
        }
        self.executions += 1;
        while self.levels.len() <= depth {
            self.activations += 1;
            let entered = self.levels.last().map_or(NONE, |l| l.site);
            self.levels.push(Level { activation: self.activations, program, site, execution: self.executions, by: site, report: NONE, report_run: 0, own_run: 0, entered, node: NONE, found: Vec::new(), passed: Vec::new() });
        }
        let level = &mut self.levels[depth];
        level.found.clear();
        level.passed.clear();
        // The operations of one statement come one after another.
        if level.site != site {
            (level.site, level.execution, level.node) = (site, self.executions, NONE);
        }
        let kind = self.kinds[site as usize];
        match kind {
            // It is still the same one when it goes on after an entry.
            Kind::OfReport if level.report_run != 0 && level.report == site => {}
            Kind::OfReport => {
                self.report_runs += 1;
                (level.report, level.report_run) = (site, self.report_runs);
            }
            Kind::Statement => level.report_run = 0,
            // Also the start and the end of a procedure of USE BEFORE REPORTING, where no statement stands.
            Kind::Entry | Kind::BeforeReporting | Kind::Other => {}
        }
        level.by = if kind == Kind::Entry && level.report != NONE { level.report } else { site };
        level.own_run = if matches!(kind, Kind::OfReport | Kind::Entry) { level.report_run } else { 0 };
    }

    /// The node of what is executed now.
    fn node(&mut self) -> u32 {
        let mut above = NONE;
        for l in &mut self.levels {
            if l.node == NONE {
                self.nodes.push(Node { activation: l.activation, site: l.site, execution: l.execution, by: l.by, report_run: l.own_run, entered: l.entered, above });
                l.node = self.nodes.len() as u32 - 1;
            }
            above = l.node;
        }
        above
    }

    fn named(&self, level: usize, at: &Range<usize>) -> Option<Named> {
        let l = &self.levels[level];
        let mut found = l.found.iter().rev().filter(|f| f.at.start <= at.start && at.end <= f.at.end).peekable();
        let last = *found.peek()?;
        // What is done below a CALL is done to what it passes, though it can name the same bytes by a subscript too.
        let is_below = level + 1 < self.levels.len();
        let found = found.find(|f| is_below && l.passed.contains(&f.place)).unwrap_or(last);
        Some(Named { program: found.program, item: found.item, name: found.name.clone(), area: found.area, at: at.start - found.base..at.end - found.base })
    }

    /// The bytes as the program of a level can name them: as the statement of this level has them, or (`true`) as
    /// a statement below it which uses data of this program (GLOBAL): the innermost one, as that further down can have only a parameter.
    fn named_from(&self, level: usize, at: &Range<usize>) -> Option<(Named, bool)> {
        let top = self.levels.len() - 1;
        if let Some(named) = self.named(level, at) {
            return Some((named, false));
        }
        let is_of_this = |below: usize, n: &Named| n.program == self.levels[level].program && self.levels[below].program != n.program;
        (level + 1..=top).rev().find_map(|below| self.named(below, at).filter(|n| is_of_this(below, n))).map(|n| (n, true))
    }

    /// Of each program but the uppermost one, what it does while the bytes are used: [`Used::path`] of the statement of a level is
    /// what comes after it.
    fn below(&self, at: &Range<usize>) -> Vec<Below> {
        let of = |level: usize| self.named(level, at).map(|n| OfItem { program: n.program, item: n.item, name: n.name, area: n.area });
        (1..self.levels.len()).map(|level| Below { by: self.levels[level].by as usize, of: of(level) }).collect()
    }

    /// Whether to go on.
    fn is_on(&mut self) -> bool {
        self.is_cut |= self.nodes.len() + self.uses.len() + self.reaches.len() > MOST;
        !self.is_cut && !self.levels.is_empty()
    }

    fn wrote(&mut self, at: Range<usize>, size: usize) {
        if at.is_empty() || !self.is_on() {
            return;
        }
        let node = self.node();
        self.writers.resize(size, NONE);
        self.writers[at.clone()].fill(node);
        let below = self.below(&at);
        for level in 0..self.levels.len() {
            let is_below = level + 1 < self.levels.len();
            let (site, by) = (self.levels[level].site as usize, self.levels[level].by as usize);
            match self.named_from(level, &at) {
                Some((named, is_global)) => {
                    self.uses.insert(Used { site, named, writes: true, is_count: false, is_below, is_global, by, path: below[level..].to_vec() });
                }
                None if !is_below => {
                    self.without_place.insert((site, true));
                }
                // The data of the called program is no business of this one.
                None => {}
            }
        }
    }

    fn read(&mut self, at: Range<usize>, size: usize) {
        if at.is_empty() || !self.is_on() {
            return;
        }
        self.look_in_lists(&at);
        self.writers.resize(size, NONE);
        let mut start = at.start;
        while start < at.end {
            let writer = self.writers[start];
            let end = (start..at.end).find(|&i| self.writers[i] != writer).unwrap_or(at.end);
            self.read_of(writer, start..end);
            start = end;
        }
    }

    /// Whether the lists of checks have the place which is read. Not for what a statement does after a program which it called has
    /// come back.
    fn look_in_lists(&mut self, at: &Range<usize>) {
        let (Some(level), Some(listed)) = (self.levels.last(), &self.listed) else { return };
        let mut found = level.found.iter().rev().filter(|f| f.at.start <= at.start && at.end <= f.at.end).peekable();
        let Some(last) = found.peek().filter(|_| listed.depth + 1 == self.levels.len()) else { return };
        let name = if last.item.is_some() { last.name.clone() } else { format!("({})", last.name) };
        let places: Vec<Key> = found.map(|f| f.place).collect();
        for (check, list) in [("defined", &listed.defined), ("known", &listed.known)] {
            if !places.iter().any(|p| list.contains(p)) {
                self.unlisted.insert(Unlisted { site: level.site as usize, of: listed.of.clone(), check, role: self.role, name: name.clone() });
            }
        }
    }

    /// Bytes which have one last writer.
    fn read_of(&mut self, writer: u32, at: Range<usize>) {
        let below = self.below(&at);
        for level in (0..self.levels.len()).rev() {
            let l = &self.levels[level];
            let (activation, program, reader, execution, by) = (l.activation, l.program, l.site as usize, l.execution, l.by as usize);
            let (own_run, entered) = (l.own_run, l.entered);
            let is_below = level + 1 < self.levels.len();
            let mut of_this = None;
            let mut of_earlier = None;
            let mut up = writer;
            while up != NONE {
                let n = self.nodes[up as usize];
                if n.activation == activation {
                    of_this = Some(n);
                    break;
                }
                if of_earlier.is_none() && self.sites[n.site as usize].0 == program {
                    of_earlier = Some(n);
                }
                up = n.above;
            }
            // The statement wrote it itself, or a program which it called: nothing comes to it from outside.
            if of_this.is_some_and(|n| n.execution == execution) {
                return;
            }
            let Some((named, is_global)) = self.named_from(level, &at) else {
                if !is_below {
                    self.without_place.insert((reader, false));
                }
                continue;
            };
            self.uses.insert(Used { site: reader, named: named.clone(), writes: false, is_count: self.is_counting, is_below, is_global, by, path: below[level..].to_vec() });
            // What the program got from the one which called it is a flow there.
            let is_active = |n: &Node| self.levels.iter().any(|l| l.activation == n.activation);
            let from = of_this.map(|n| (n, false)).or(of_earlier.filter(|n| !is_active(n)).map(|n| (n, true)));
            // A GENERATE or TERMINATE which prints at several entries reads there what it wrote itself.
            let is_itself = |n: &Node| n.activation == activation && n.report_run != 0 && n.report_run == own_run;
            if let Some((n, is_later_call)) = from.filter(|(n, _)| !is_itself(n)) {
                let mut writer_path = Vec::new();
                let mut up = writer;
                while self.nodes[up as usize].execution != n.execution {
                    let below = self.nodes[up as usize];
                    writer_path.push(below.by as usize);
                    up = below.above;
                }
                writer_path.reverse();
                let reader_path = below[level..].to_vec();
                let entry = |site: u32| (is_later_call && site != NONE).then_some(site as usize);
                self.reaches.insert(Reached { writer: n.site as usize, reader, named, is_later_call, by_writer: n.by as usize, by_reader: by, writer_path, reader_path, entered_writer: entry(n.entered), entered_reader: entry(entered) });
            }
        }
    }
}

impl Memory {
    pub(crate) fn record(&mut self, programs: &[Program], report_places: Vec<ReportPlaces>) {
        let statements = programs.iter().map(|p| p.statements.iter().map(|s| (s.position.clone(), s.end.clone())).collect()).collect();
        let is_of_report = |s: &&cobaltite_ir::Statement| matches!(s.kind.as_str(), "generateStatement" | "initiateStatement" | "terminateStatement");
        let of_reports = programs.iter().map(|p| p.statements.iter().filter(is_of_report).map(|s| s.position.clone()).collect()).collect();
        self.recorder = Some(Box::new(RefCell::new(Recorder { statements, of_reports, report_places, ..Default::default() })));
    }

    pub(crate) fn recorded(&mut self) -> Flow {
        let Some(r) = self.recorder.take() else { return Flow::default() };
        let r = r.into_inner();
        Flow { sites: r.sites, uses: joined(r.uses, |u| &mut u.named.at), reaches: joined(r.reaches, |f| &mut f.named.at), without_place: r.without_place.into_iter().collect(), unlisted: r.unlisted.into_iter().collect(), is_cut: r.is_cut }
    }

    /// Before each operation, and before the end of each block.
    #[inline]
    pub(crate) fn at(&self, program: usize, depth: usize, position: &Position) {
        if let Some(r) = &self.recorder {
            r.borrow_mut().at(program, depth, position);
        }
    }

    /// What the lists of checks have for `what`, an operation, the end of a block or a condition, which is executed next: the places
    /// which must not have undefined bytes, and those which have to be known.
    #[inline]
    pub(crate) fn listed<'p>(&self, depth: usize, what: &dyn std::fmt::Debug, lists: impl FnOnce() -> [Vec<&'p Place>; 2]) {
        if let Some(r) = &self.recorder {
            let [defined, known] = lists().map(|l| l.into_iter().map(key).collect());
            r.borrow_mut().listed = Some(Listed { depth, of: variant(what), defined, known });
        }
    }

    /// What the end of a block which calls passes.
    #[inline]
    pub(crate) fn passes(&self, depth: usize, end: &cobaltite_ir::End) {
        // Without a recorder nothing is worked out: a run comes here at the end of each block.
        let Some(r) = &self.recorder else { return };
        if let Some(called) = cobaltite_ir::undefined::called(end) {
            if let Some(level) = r.borrow_mut().levels.get_mut(depth) {
                let by_reference = called.arguments.iter().filter(|(_, is_reference)| *is_reference).map(|(place, _)| *place);
                level.passed = by_reference.chain(called.returning).map(key).collect();
            }
        }
    }

    /// The same for a part of what is executed, which has a list of its own.
    pub(crate) fn listed_within<'p, T>(&self, depth: usize, what: &dyn std::fmt::Debug, lists: impl FnOnce() -> [Vec<&'p Place>; 2], look: impl FnOnce() -> T) -> T {
        let Some(r) = &self.recorder else { return look() };
        let before = r.borrow_mut().listed.take();
        self.listed(depth, what, lists);
        let found = look();
        r.borrow_mut().listed = before;
        found
    }

    /// What is read meanwhile has this role ([`Unlisted::role`]).
    pub(crate) fn during<T>(&self, role: &'static str, look: impl FnOnce() -> T) -> T {
        let Some(r) = &self.recorder else { return look() };
        let before = std::mem::replace(&mut r.borrow_mut().role, role);
        let found = look();
        r.borrow_mut().role = before;
        found
    }

    /// The statement was done: what is read from here on is only for where its results go.
    pub(crate) fn after(&self) {
        if let Some(r) = &self.recorder {
            r.borrow_mut().role = AFTER;
        }
    }

    /// Where a statement of the program at this depth has found a place, which is an item of the program `owner` says: of
    /// the one which called, when a program gives something back.
    #[inline]
    pub(crate) fn found(&self, depth: usize, place: &Place, base: usize, at: &Range<usize>, owner: impl FnOnce() -> usize) {
        if let Some(r) = &self.recorder {
            if let Some(level) = r.borrow_mut().levels.get_mut(depth) {
                level.found.push(Found { place: key(place), at: at.clone(), program: owner(), item: place.item, name: place.name.clone(), area: own(place.area), base });
            }
        }
    }

    /// The bytes, for what the interpreter has to know and the statement does not use.
    pub(crate) fn peek(&self, at: Range<usize>) -> &[u8] {
        &self.bytes[at]
    }

    /// The bytes to change, by a statement which then tells with [`Memory::wrote`] what it wrote.
    pub(crate) fn part(&mut self, at: Range<usize>) -> &mut [u8] {
        &mut self.bytes[at]
    }

    /// The statement uses the bytes, which it got with [`Memory::peek`].
    pub(crate) fn read(&self, at: Range<usize>) {
        if let Some(r) = &self.recorder {
            r.borrow_mut().read(at, self.bytes.len());
        }
    }

    pub(crate) fn wrote(&self, at: Range<usize>) {
        if let Some(r) = &self.recorder {
            r.borrow_mut().wrote(at, self.bytes.len());
        }
    }

    /// The bytes to change to what no statement has written, as when a program starts anew.
    pub(crate) fn renewed(&mut self, at: Range<usize>) -> &mut [u8] {
        if let Some(r) = &self.recorder {
            let writers = &mut r.borrow_mut().writers;
            let end = at.end.min(writers.len());
            if at.start < end {
                writers[at.start..end].fill(NONE);
            }
        }
        &mut self.bytes[at]
    }

    /// Looks up how many occurrences a table has: what is read meanwhile is read for that.
    pub(crate) fn counting<T>(&self, look: impl FnOnce() -> T) -> T {
        let Some(r) = &self.recorder else { return look() };
        let before = std::mem::replace(&mut r.borrow_mut().is_counting, true);
        let found = look();
        r.borrow_mut().is_counting = before;
        found
    }

    /// Who wrote the bytes last, for [`Memory::put_back`]. Nothing without a recorder.
    pub(crate) fn writers(&self, at: Range<usize>) -> Vec<u32> {
        let Some(r) = &self.recorder else { return Vec::new() };
        let writers = &r.borrow().writers;
        at.map(|i| writers.get(i).copied().unwrap_or(NONE)).collect()
    }

    /// The bytes to change to what they were before, when `writers` wrote them.
    pub(crate) fn put_back(&mut self, at: Range<usize>, writers: &[u32]) -> &mut [u8] {
        if let Some(r) = &self.recorder {
            let of = &mut r.borrow_mut().writers;
            of.resize(self.bytes.len(), NONE);
            of[at.clone()].copy_from_slice(writers);
        }
        &mut self.bytes[at]
    }

    pub(crate) fn truncate(&mut self, size: usize) {
        self.bytes.truncate(size);
        if let Some(r) = &self.recorder {
            r.borrow_mut().writers.truncate(size);
        }
    }
}

impl Index<Range<usize>> for Memory {
    type Output = [u8];

    #[inline]
    fn index(&self, at: Range<usize>) -> &[u8] {
        self.read(at.clone());
        &self.bytes[at]
    }
}

impl IndexMut<Range<usize>> for Memory {
    #[inline]
    fn index_mut(&mut self, at: Range<usize>) -> &mut [u8] {
        self.wrote(at.clone());
        &mut self.bytes[at]
    }
}

impl Deref for Memory {
    type Target = Vec<u8>;

    fn deref(&self) -> &Vec<u8> {
        &self.bytes
    }
}

impl DerefMut for Memory {
    fn deref_mut(&mut self) -> &mut Vec<u8> {
        &mut self.bytes
    }
}

/// The name of the variant: what its `Debug` writes first.
fn variant(what: &dyn std::fmt::Debug) -> String {
    struct Name(String);
    impl std::fmt::Write for Name {
        fn write_str(&mut self, s: &str) -> std::fmt::Result {
            let name: &str = s.split(|c: char| !c.is_alphanumeric()).next().unwrap_or_default();
            self.0 += name;
            // The rest is not asked for.
            if name.len() == s.len() { Ok(()) } else { Err(std::fmt::Error) }
        }
    }
    let mut name = Name(String::new());
    let _ = std::fmt::write(&mut name, format_args!("{what:?}"));
    name.0
}

/// Those which differ only in their bytes, as the elements of a table, as one with all bytes from the first to the last.
fn joined<T: Eq + std::hash::Hash>(all: HashSet<T>, at: fn(&mut T) -> &mut Range<usize>) -> Vec<T> {
    let mut found: HashMap<T, Range<usize>> = HashMap::new();
    for mut one in all {
        let bytes = std::mem::take(at(&mut one));
        found.entry(one).and_modify(|b| *b = b.start.min(bytes.start)..b.end.max(bytes.end)).or_insert(bytes);
    }
    let put = |(mut one, bytes): (T, Range<usize>)| {
        *at(&mut one) = bytes;
        one
    };
    found.into_iter().map(put).collect()
}

/// The area as the program names it which has it.
fn own(area: Area) -> Area {
    match area {
        Area::Outer(_) => Area::Own,
        Area::OuterParameter(_, n) => Area::Parameter(n),
        Area::OuterBased(_, n) => Area::Based(n),
        area => area,
    }
}

/// The program which has the items of the area of a place, for a place of the program `of`.
pub(crate) fn owner(programs: &[Program], of: usize, place: &Place) -> usize {
    // Those of the program which contains it are first.
    if let Area::External(n) = place.area {
        let mut at = of;
        while let Some(up) = programs[at].parent.filter(|&up| n.own < programs[up].externals.len()) {
            at = up;
        }
        return at;
    }
    let up = match place.area {
        Area::Outer(up) | Area::OuterParameter(up, _) | Area::OuterBased(up, _) => up,
        _ => 0,
    };
    (0..up).fold(of, |i, _| programs[i].parent.expect("there are as many"))
}
