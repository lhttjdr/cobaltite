//! What an operation, a condition and the end of a block look at before they do anything: one list for `run`, compiled
//! programs and Java (design/checks-of-operations.md).
//!
//! Each function takes every variant apart, without `_` for a variant and without `..` for its fields: a new operation, or a
//! new field with a place in it, does not compile until its line is here. What has no place to look at is written `field: _`.
//!
//! [`crate::undefined`] takes the [`Check::Defined`] of the list, and [`crate::unknown`] the [`Check::Known`]. A place can
//! have one without the other:
//!
//! - What a statement fills is no use of what was there, so it is not `Defined`. It is `Known`, as [`crate::unknown::places`]
//!   has all places of an operation.
//! - The record which WRITE, REWRITE and DELETE take, and the keys in it, are looked at when it is known which bytes these are.
//! - The name of a file is read again by the statements after OPEN, but only for a message.
#![deny(clippy::wildcard_enum_match_arm)]

use cobaltite_runtime::cics::CicsCommand;
use cobaltite_runtime::markup::Element;

use crate::undefined::is_json_status;
use crate::{
    Access, Address, Advance, Condition, Cut, End, Ending, Every, Expression, Field, File, FileId, Given, Invoked, Markup, NumberCall, OpenMode, Operand, Operation, Outside, Part, Passing,
    Phrase, Place, Program, Reading, Region, Returning, Store, Subscript, Table, TextCall,
};

/// What has to hold before an operation begins.
#[derive(Clone, Copy, Debug)]
pub enum Check<'a> {
    /// No byte of it is one which READ left undefined ([`crate::undefined`]).
    Defined(&'a Place),
    /// No byte of it is one whose value is not known ([`crate::unknown`]).
    Known(&'a Place),
    /// As `Defined`: what a CALL gives to the program or routine. A routine which Cobaltite executes asks itself for the bytes which it
    /// reads, so it is left out there ([`defined_for_routine`]; design/mf-library-memory.md).
    Given(&'a Place),
    /// The record of an argument BY REFERENCE of a CALL. How much of it the program called reaches is known only when that is known:
    /// `run` and compiled programs ask then ([`crate::undefined::reach_behind`]), and Java, not yet, before the CALL as `Given`.
    Behind(&'a Place),
}

/// The places which must not have undefined bytes, in their order.
pub(crate) fn defined(all: Vec<Check<'_>>) -> Vec<&Place> {
    let place = |c| match c {
        Check::Defined(p) | Check::Given(p) | Check::Behind(p) => Some(p),
        Check::Known(_) => None,
    };
    all.into_iter().filter_map(place).collect()
}

/// The same before a CALL whose program is asked for when it is known: without the records of its arguments.
pub(crate) fn defined_before_call(all: Vec<Check<'_>>) -> Vec<&Place> {
    defined(all.into_iter().filter(|c| !matches!(c, Check::Behind(_))).collect())
}

/// The same for the CALL of a routine which Cobaltite executes: without what it is given.
pub(crate) fn defined_for_routine(all: Vec<Check<'_>>) -> Vec<&Place> {
    all.into_iter().filter_map(|c| if let Check::Defined(p) = c { Some(p) } else { None }).collect()
}

/// The places whose bytes must be known, in their order.
pub(crate) fn known(all: Vec<Check<'_>>) -> Vec<&Place> {
    all.into_iter().filter_map(|c| if let Check::Known(p) = c { Some(p) } else { None }).collect()
}

/// What the walk over a place, an operand or an expression gives its places to.
pub(crate) trait Places<'a> {
    /// `as_number`: only the number in it is taken, as an expression or a subscript does, and not its bytes.
    fn add(&mut self, p: &'a Place, as_number: bool);
}

impl<'a> Places<'a> for Vec<&'a Place> {
    fn add(&mut self, p: &'a Place, _as_number: bool) {
        self.push(p);
    }
}

/// A place which is read, and whether only as a number.
pub(crate) type Use<'a> = (&'a Place, bool);

impl<'a> Places<'a> for Vec<Use<'a>> {
    fn add(&mut self, p: &'a Place, as_number: bool) {
        self.push((p, as_number));
    }
}

/// When a check is asked (design/checks-of-operations.md, "When an operand is asked").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Moment {
    /// Before the operation changes anything.
    Before,
    /// Just before the operation finds and stores the receiver with this number ([`crate::when::first_at_turn`]).
    Turn(usize),
}

/// The checks, and the places which are read, for [`crate::looked_at`].
struct List<'a> {
    all: Vec<(Moment, Check<'a>)>,
    uses: Vec<Use<'a>>,
    /// That of what is added now.
    moment: Moment,
    /// The first receiver with a turn.
    first_at_turn: usize,
}

impl<'a> List<'a> {
    fn new(first_at_turn: usize) -> List<'a> {
        List { all: Vec::new(), uses: Vec::new(), moment: Moment::Before, first_at_turn }
    }

    fn all(self) -> Vec<Check<'a>> {
        self.all.into_iter().map(|(_, c)| c).collect()
    }

    fn add(&mut self, checks: impl IntoIterator<Item = Check<'a>>) {
        let moment = self.moment;
        self.all.extend(checks.into_iter().map(|c| (moment, c)));
    }

    /// What is added from here on is for this receiver.
    fn receiver(&mut self, n: usize) {
        self.moment = if n >= self.first_at_turn { Moment::Turn(n) } else { Moment::Before };
    }

    fn both(&mut self, places: Vec<Use<'a>>) {
        for (p, _) in &places {
            self.add([Check::Defined(p), Check::Known(p)]);
        }
        self.uses.extend(places);
    }

    /// The bytes of the place are read.
    fn used(&mut self, p: &'a Place) {
        let mut out = Vec::new();
        place(p, &mut out);
        self.both(out);
    }

    fn each_used(&mut self, all: impl IntoIterator<Item = &'a Place>) {
        all.into_iter().for_each(|p| self.used(p));
    }

    /// Only where the place is has to be found.
    fn found(&mut self, p: &'a Place) {
        let mut out = Vec::new();
        inside(p, &mut out);
        self.both(out);
    }

    /// Its address is taken, or it is known only later which of its bytes are read.
    fn named(&mut self, p: &'a Place) {
        self.found(p);
        self.add([Check::Known(p)]);
        self.uses.push((p, false));
    }

    /// Read only for a message.
    fn told(&mut self, o: &'a Operand) {
        let mut out: Vec<&Place> = Vec::new();
        operand(o, &mut out);
        self.add(out.into_iter().map(Check::Known));
    }

    fn number(&mut self, e: &'a Expression) {
        let mut out = Vec::new();
        expression(e, &mut out);
        self.both(out);
    }

    fn value(&mut self, o: &'a Operand) {
        let mut out = Vec::new();
        operand(o, &mut out);
        self.both(out);
    }

    fn store(&mut self, s: &'a Store) {
        let Store { to, rounded: _, with, asks_sign_of_zero: _ } = s;
        self.found(to);
        with.iter().for_each(|e| self.number(e));
    }

    fn address(&mut self, a: &'a Address) {
        match a {
            Address::In(p) => self.used(p),
            Address::Of(p) => self.named(p),
            Address::Program(o) | Address::Outermost(o) => self.value(o),
            Address::Null => {}
        }
    }

    fn phrase(&mut self, p: &'a Phrase) {
        let Phrase { search: _, pattern, region } = p;
        pattern.iter().for_each(|o| self.value(o));
        self.region(region);
    }

    fn region(&mut self, r: &'a Region) {
        let Region { before, after } = r;
        before.iter().chain(after).for_each(|o| self.value(o));
    }

    fn advance(&mut self, a: Option<&'a Advance>) {
        match a {
            Some(Advance::Lines(e)) => self.number(e),
            Some(Advance::Page) | None => {}
        }
    }

    /// The values of LINAGE, which are used where a page begins: see [`of_page`].
    fn linage(&mut self, f: &'a File) {
        if let Some(l) = &f.linage {
            std::iter::once(&l.lines).chain(&l.footing).chain([&l.top, &l.bottom]).for_each(|e| self.number(e));
        }
    }

    /// The RELATIVE KEY.
    fn relative_key(&mut self, f: &'a File) {
        self.each_used(f.keyed.iter().filter_map(|k| k.number.as_ref()));
    }

    /// The same for WRITE, REWRITE and DELETE, which do not read it if the access is sequential.
    fn relative_key_for_update(&mut self, f: &'a File) {
        if f.keyed.as_ref().is_some_and(|k| k.access != Access::Sequential) {
            self.relative_key(f);
        }
    }

    /// SORT-RETURN, with which the program stops a SORT or MERGE.
    fn sort_return(&mut self, program: &'a Program) {
        if !program.rules.sorts_without_files {
            self.each_used(&program.sort_return);
        }
    }

    fn outside(&mut self, o: &'a Outside) {
        match o {
            Outside::CountArguments(to) | Outside::NextArgument(to) | Outside::Line(to) | Outside::Value(to) => self.found(to),
            Outside::Variable { name, to } => {
                self.value(name);
                self.found(to);
            }
            Outside::ChooseArgument(n) => self.number(n),
            Outside::SetLine(o) | Outside::Name(o) | Outside::SetValue(o) => self.value(o),
            Outside::SetVariable { name, value } => {
                self.value(name);
                self.value(value);
            }
        }
    }

    /// Where the items of XML and JSON are, the numbers of occurrences of their tables, and the names which they write. The
    /// items themselves are looked at where they are read: INDICATING and the numbers of occurrences tell which are, and for JSON
    /// PARSE the text. What SUPPRESS without WHEN leaves out of GENERATE is not used; only the room which it would need is reckoned, "before any
    /// suppression", where it can be read (JSON GENERATE, p. 376 of the Language Reference of 6.4; XML GENERATE, p. 484). The number of
    /// occurrences of a table is used also then, and has to be one which the table can have (HRLHLHPDF40F, general rule 4b).
    fn markup(&mut self, m: &'a Markup) {
        match m {
            Markup::Generate(g) => {
                std::iter::once(&g.into).chain(&g.count).chain([&g.from.place]).for_each(|p| self.found(p));
                self.counts(&g.from.element, false);
                g.xml.iter().flat_map(|x| x.namespace.iter().chain(&x.prefix)).for_each(|o| self.value(o));
            }
            Markup::ParseJson(p) => {
                [&p.text, &p.into.place].into_iter().for_each(|p| self.found(p));
                self.counts(&p.into.element, true);
            }
            Markup::StartXml(p) => self.found(&p.items.from),
        }
    }

    /// JSON PARSE (`is_parsed`) does not use the number of occurrences of what SUPPRESS leaves out.
    fn counts(&mut self, e: &'a Element<crate::InProgram>, is_parsed: bool) {
        self.counts_in(e, is_parsed, false);
    }

    fn counts_in(&mut self, e: &'a Element<crate::InProgram>, is_parsed: bool, is_left_out: bool) {
        let is_left_out = is_left_out || is_parsed && e.is_suppressed;
        if let Some(t) = &e.occurs {
            let mut out = Vec::new();
            expression(&t.count, &mut out);
            match is_left_out {
                true => self.add(out.into_iter().map(|(p, _): Use<'a>| Check::Known(p))),
                false => self.both(out),
            }
        }
        e.items.iter().flatten().for_each(|i| self.counts_in(i, is_parsed, is_left_out));
    }
}

/// The checks before `operation`. `None` if it is for a file and there is no `program`, as while it is lowered.
///
/// All places which are used, also what finds those which the statement may not come to, as the third item of UNSTRING ... INTO
/// when there are two pieces: IBM evaluates the subscripts "only once, at the beginning of the execution" (UNSTRING, p. 471
/// of the Language Reference of 6.4; STRING, p. 459; INSPECT, p. 360).
pub(crate) fn of_operation<'a>(operation: &'a Operation, program: Option<&'a Program>) -> Option<Vec<Check<'a>>> {
    walk(operation, program, usize::MAX).map(List::all)
}

/// The places which `operation` reads. What it only fills is not among them, and neither is what [`crate::looked_at`] asks for by itself.
pub(crate) fn uses_of_operation<'a>(operation: &'a Operation, program: &'a Program) -> Vec<Use<'a>> {
    walk(operation, Some(program), usize::MAX).map(|l| l.uses).unwrap_or_default()
}

/// Those of [`of_operation`] which are asked at this moment, in the same order. `first`: [`crate::when::first_at_turn`] of the operation.
pub(crate) fn at<'a>(operation: &'a Operation, program: &'a Program, first: usize, moment: Moment) -> Vec<Check<'a>> {
    let list = walk(operation, Some(program), first).expect("the files of a statement are in its program");
    list.all.into_iter().filter(|(m, _)| *m == moment).map(|(_, c)| c).collect()
}

fn walk<'a>(operation: &'a Operation, program: Option<&'a Program>, first_at_turn: usize) -> Option<List<'a>> {
    let mut l = List::new(first_at_turn);
    let file = |id: FileId| program.and_then(|p| p.files.get(id));
    match operation {
        Operation::Move { from, to } => {
            l.value(from);
            for (n, t) in to.iter().enumerate() {
                l.receiver(n);
                l.found(t);
            }
        }
        Operation::Compute { value, stores, checked: _, continues: _, unchecked: _ } => {
            l.number(value);
            for (n, s) in stores.iter().enumerate() {
                l.receiver(n);
                l.store(s);
            }
        }
        Operation::Divide { dividend, divisor, quotient, remainder, of_stored: _, checked: _, unchecked: _ } => {
            l.number(dividend);
            l.number(divisor);
            l.receiver(0);
            l.store(quotient);
            l.receiver(1);
            l.found(remainder);
        }
        Operation::Display { items, newline: _, to_errors: _, file: _ } => items.iter().for_each(|i| l.value(i)),
        Operation::Fill { to, pieces: _ } => l.found(to),
        Operation::CheckOccurrences { cut: c, name: _ } => {
            let mut out = Vec::new();
            cut(c, &mut out);
            l.both(out);
        }
        // Where the operands are, and not what is in them. A receiver of a pair which is asked late is found by the operation after it.
        Operation::Shares { statement: _, pairs } => {
            for p in pairs {
                match p.late {
                    None => [&p.a, &p.b].into_iter().for_each(|p| l.found(p)),
                    Some(late) if late.first.is_none() => l.found(&p.a),
                    Some(_) => {}
                }
            }
        }
        Operation::Accept { to, from: _ } => l.found(to),
        Operation::Pause { text } => l.value(text),
        Operation::Cancel { programs } => programs.iter().for_each(|o| l.value(o)),
        // STRING, UNSTRING and INSPECT use their receiving items too: the characters which they do not change stay.
        Operation::String { items, into, pointer } => {
            for (item, delimiter) in items {
                l.value(item);
                delimiter.iter().for_each(|d| l.value(d));
            }
            l.each_used(std::iter::once(into).chain(pointer));
        }
        Operation::Unstring { from, delimiters, into, pointer, tally } => {
            l.value(from);
            delimiters.iter().for_each(|(d, _)| l.value(d));
            for Field { to, delimiter, count } in into {
                l.each_used(std::iter::once(to).chain(delimiter).chain(count));
            }
            l.each_used(pointer.iter().chain(tally));
        }
        Operation::Tally { item, phrases } => {
            l.value(item);
            for (p, counter) in phrases {
                l.phrase(p);
                l.used(counter);
            }
        }
        Operation::Replace { item, phrases } => {
            l.used(item);
            for (p, by) in phrases {
                l.phrase(p);
                l.value(by);
            }
        }
        Operation::Convert { item, from, to, region } => {
            l.used(item);
            l.value(from);
            l.value(to);
            l.region(region);
        }
        // It looks itself, where the CALL or INVOKE put the object.
        Operation::SetObject { to: _, from: _, class: _, returned: true } => {}
        Operation::SetObject { to, from, class: _, returned: false } => {
            l.each_used(from);
            l.found(to);
        }
        Operation::SetClass { to, class: _ } => l.found(to),
        Operation::Point { to, at } => {
            l.address(at);
            for (n, p) in to.iter().enumerate() {
                l.receiver(n);
                l.found(p);
            }
        }
        Operation::PointBy { pointer, by } => {
            l.used(pointer);
            l.number(by);
        }
        Operation::Allocate { size, first, pieces: _, to } => {
            l.number(size);
            first.iter().for_each(|o| l.value(o));
            to.iter().for_each(|p| l.found(p));
        }
        Operation::Free { pointer } => l.used(pointer),
        Operation::SortTable { table, stride: _, keys: _ } => l.used(table),
        // EXEC SQL looks at each host variable which it reads, as many rows as it sends.
        Operation::Sql(_) => {}
        Operation::Open { file: id, mode, no_rewind: _, locking: _, reversed: _ } => {
            let f = file(*id)?;
            l.value(&f.assigned);
            match mode {
                OpenMode::Output | OpenMode::Extend => l.linage(f),
                OpenMode::Input | OpenMode::Both => {}
            }
        }
        Operation::DeleteFile { file: id } => l.value(&file(*id)?.assigned),
        Operation::Close { file: id, how: _ } | Operation::PrintPage { file: id, starts: _ } => l.told(&file(*id)?.assigned),
        // The record area is known too, as a key is in it and a shorter record leaves the rest of it as it was.
        Operation::Read { file: id, by, handled: _, lock: _, is_named: _ } => {
            let f = file(*id)?;
            l.told(&f.assigned);
            l.named(&f.record);
            match by {
                Reading::Key(_) => l.relative_key(f),
                Reading::Next | Reading::Previous => {}
            }
        }
        // Where its page turns also what `of_page` has.
        Operation::Write { file: id, record, advance, before: _, handled: _ } => {
            let f = file(*id)?;
            l.told(&f.assigned);
            l.advance(advance.as_ref());
            l.each_used(&f.length);
            l.named(record);
            l.named(&f.record);
            l.relative_key_for_update(f);
        }
        Operation::Rewrite { file: id, record, handled: _ } => {
            let f = file(*id)?;
            l.told(&f.assigned);
            l.each_used(&f.length);
            l.named(record);
            l.named(&f.record);
            l.relative_key_for_update(f);
        }
        Operation::Delete { file: id, handled: _ } => {
            let f = file(*id)?;
            l.told(&f.assigned);
            l.named(&f.record);
            l.relative_key_for_update(f);
        }
        Operation::Start { file: id, key: _, length: _, size, relation: _, handled: _, is_named: _ } => {
            let f = file(*id)?;
            size.iter().for_each(|e| l.number(e));
            l.told(&f.assigned);
            l.named(&f.record);
            l.relative_key(f);
        }
        Operation::Print { file: id, lines, text } => {
            l.told(&file(*id)?.assigned);
            l.number(lines);
            l.each_used(text);
        }
        // It writes the record, which the MOVE of FROM before it filled: RELEASE ... FROM is "MOVE identifier-1 TO
        // record-name-1" and then the RELEASE ("RELEASE statement", FROM phrase, p. 430 of the Language Reference of 6.4).
        Operation::Release { file: id, record } => {
            let f = file(*id)?;
            l.each_used(&f.length);
            l.used(record);
            l.named(&f.record);
        }
        // The records of the work file are not in storage.
        Operation::SortRecords { file: id, keys: _ } | Operation::SortDeclared { file: id, is_merge: _ } | Operation::Return { file: id } => {
            file(*id)?;
        }
        Operation::SortBegin { file: id, after: _ } | Operation::SortEnd { file: id } => {
            file(*id)?;
            l.sort_return(program?);
        }
        Operation::SortUsing { file: _, from, merges } => {
            // [MF] SORT looks at it when it has released a record.
            let program = program?;
            if merges.is_none() && program.rules.lines_of_micro_focus {
                l.sort_return(program);
            }
            l.value(&file(*from)?.assigned);
        }
        Operation::SortGiving { file: _, to, is_merge: _ } => {
            l.sort_return(program?);
            let to = file(*to)?;
            l.value(&to.assigned);
            l.each_used(&to.length);
        }
        // The area of the CD is checked where it is read, as it is the program which tells where it is.
        Operation::Purge { cd: _ } | Operation::MessageCount { cd: _ } => {}
        Operation::Receive { cd: _, into, segment: _, waits: _ } => l.found(into),
        Operation::Send { cd: _, from, end, advance, before: _, replacing: _ } => {
            l.each_used(from);
            match end {
                Ending::Item(p) => l.used(p),
                Ending::Nothing | Ending::Segment | Ending::Message | Ending::Group => {}
            }
            l.advance(advance.as_ref());
        }
        Operation::SwitchPaths { cd: _, on: _, paths: _, key } => l.value(key),
        // A statement for the screen looks at what it reads by itself, where it finds it (`screens.rs`), but for JSON-STATUS.
        Operation::DisplayOnScreen(_) | Operation::AcceptOnScreen(_) | Operation::CallForScreen(_) => {
            let all = crate::hostfd::special_operation_places(operation).unwrap_or_default();
            l.add(all.into_iter().filter(|p| is_json_status(p)).map(Check::Defined));
        }
        Operation::Outside(o) => l.outside(o),
        Operation::Markup(m) => l.markup(m),
        // No storage of the program.
        Operation::Count(_)
        | Operation::Unlock { file: _, open_needed: _ }
        | Operation::FreeRecordLocks
        | Operation::ForgetException
        | Operation::PassOver { to: _ }
        | Operation::Switch { number: _, on: _ }
        | Operation::Alter { paragraph: _, to: _ }
        | Operation::Fail(_)
        | Operation::SaveFrame(_)
        | Operation::RestoreFrame(_) => {}
    }
    Some(l)
}

/// Whether the looks before an operation pass over a place which cannot be found: the operation tells that where it comes to it, or never
/// comes to it. `false` where an operand can be moved in a way which has no turn: there the look ends the run for such a place.
///
/// - STRING, UNSTRING and INSPECT of GnuCOBOL find each operand in its turn (`run.string-subscripts`).
/// - ALLOCATE gives the record its new address, and then finds the item of RETURNING.
/// - XML and JSON: COUNT IN and the items of the group are found while the text is written or read.
pub fn passes_over(operation: &Operation, rules: &crate::Rules) -> bool {
    match operation {
        Operation::String { items: _, into: _, pointer: _ }
        | Operation::Unstring { from: _, delimiters: _, into: _, pointer: _, tally: _ }
        | Operation::Tally { item: _, phrases: _ }
        | Operation::Replace { item: _, phrases: _ }
        | Operation::Convert { item: _, from: _, to: _, region: _ } => rules.evaluates_string_once,
        Operation::Allocate { size: _, first: _, pieces: _, to: _ } | Operation::Markup(_) => false,
        // One receiver or none, the receivers of `first_at_turn`, or all is found before anything is stored.
        Operation::Move { from: _, to: _ }
        | Operation::Compute { value: _, stores: _, checked: _, continues: _, unchecked: _ }
        | Operation::Divide { dividend: _, divisor: _, quotient: _, remainder: _, checked: _, unchecked: _, of_stored: _ }
        | Operation::Display { items: _, newline: _, to_errors: _, file: _ }
        | Operation::Fill { to: _, pieces: _ }
        | Operation::CheckOccurrences { cut: _, name: _ }
        | Operation::Shares { statement: _, pairs: _ }
        | Operation::Accept { to: _, from: _ }
        | Operation::Pause { text: _ }
        | Operation::Cancel { programs: _ }
        | Operation::SetObject { to: _, from: _, class: _, returned: _ }
        | Operation::SetClass { to: _, class: _ }
        | Operation::Point { to: _, at: _ }
        | Operation::PointBy { pointer: _, by: _ }
        | Operation::Free { pointer: _ }
        | Operation::SortTable { table: _, stride: _, keys: _ }
        | Operation::Sql(_)
        | Operation::Open { file: _, mode: _, no_rewind: _, locking: _, reversed: _ }
        | Operation::DeleteFile { file: _ }
        | Operation::Close { file: _, how: _ }
        | Operation::PrintPage { file: _, starts: _ }
        | Operation::Read { file: _, by: _, handled: _, lock: _, is_named: _ }
        | Operation::Write { file: _, record: _, advance: _, before: _, handled: _ }
        | Operation::Rewrite { file: _, record: _, handled: _ }
        | Operation::Delete { file: _, handled: _ }
        | Operation::Start { file: _, key: _, length: _, size: _, relation: _, handled: _, is_named: _ }
        | Operation::Print { file: _, lines: _, text: _ }
        | Operation::Release { file: _, record: _ }
        | Operation::SortRecords { file: _, keys: _ }
        | Operation::SortDeclared { file: _, is_merge: _ }
        | Operation::Return { file: _ }
        | Operation::SortBegin { file: _, after: _ }
        | Operation::SortEnd { file: _ }
        | Operation::SortUsing { file: _, from: _, merges: _ }
        | Operation::SortGiving { file: _, to: _, is_merge: _ }
        | Operation::Purge { cd: _ }
        | Operation::MessageCount { cd: _ }
        | Operation::Receive { cd: _, into: _, segment: _, waits: _ }
        | Operation::Send { cd: _, from: _, end: _, advance: _, before: _, replacing: _ }
        | Operation::SwitchPaths { cd: _, on: _, paths: _, key: _ }
        | Operation::DisplayOnScreen(_)
        | Operation::AcceptOnScreen(_)
        | Operation::CallForScreen(_)
        | Operation::Outside(_)
        | Operation::Count(_)
        | Operation::Unlock { file: _, open_needed: _ }
        | Operation::FreeRecordLocks
        | Operation::ForgetException
        | Operation::PassOver { to: _ }
        | Operation::Switch { number: _, on: _ }
        | Operation::Alter { paragraph: _, to: _ }
        | Operation::Fail(_)
        | Operation::SaveFrame(_)
        | Operation::RestoreFrame(_) => true,
    }
}

/// The same for the end of a block. INVOKE of a method of the class library finds its arguments one by one, and EXEC CICS and EXEC DLI each
/// option when it is needed. So do the CALLs of the MQI and of OpenTP1 in the interpreter, which looks at them there.
pub fn end_passes_over(end: &End) -> bool {
    match end {
        End::Invoke(_) | End::Cics { command: _, then: _ } | End::Dli { command: _, then: _ } => false,
        End::Jump(_)
        | End::Branch { condition: _, yes: _, no: _ }
        | End::Switch { on: _, targets: _, otherwise: _ }
        | End::Altered { paragraph: _, otherwise: _ }
        | End::Perform { first: _, last: _, then: _, again: _ }
        | End::Return { procedure: _, next: _ }
        | End::Debug { first: _, last: _, then: _, subscripts: _ }
        | End::Declare { file: _, then: _, otherwise: _ }
        | End::StopSort { file: _, implied: _, next: _ }
        | End::Call { program: _, arguments: _, returning: _, convention: _, then: _, otherwise: _, letters: _ }
        | End::Chain { program: _, arguments: _, otherwise: _ }
        | End::Activate { function: _, arguments: _, result: _, then: _ }
        | End::XmlEvent(_)
        | End::Leave { or: _, given: _ }
        | End::Stop { given: _ } => true,
    }
}

/// The checks where a WRITE goes to the next page of a file with LINAGE, which is known only when it is done (`turns_page` of the
/// file). The items of LINAGE are used for the first page, by OPEN with OUTPUT or EXTEND, and "at the time a WRITE statement with the
/// ADVANCING PAGE phrase is executed or a page overflow condition occurs" for the one after it ("LINAGE clause", p. 190 of the
/// Language Reference of 6.4; HRLHLHPDF40E). A WRITE which stays on its page does not use them.
pub(crate) fn of_page(f: &File) -> Vec<Check<'_>> {
    let mut l = List::new(usize::MAX);
    l.linage(f);
    l.all()
}

/// The checks before one comparison. For NOT, AND and OR there are none: their conditions are evaluated in turn, and only as
/// far as they matter.
pub(crate) fn of_condition(condition: &Condition) -> Vec<Check<'_>> {
    list_of_condition(condition).all()
}

/// The places which one comparison reads.
pub(crate) fn uses_of_condition(condition: &Condition) -> Vec<Use<'_>> {
    list_of_condition(condition).uses
}

fn list_of_condition(condition: &Condition) -> List<'_> {
    let mut l = List::new(usize::MAX);
    match condition {
        Condition::Numbers(a, _, b) => {
            l.number(a);
            l.number(b);
        }
        Condition::Texts(a, _, b) | Condition::MixedTexts(a, _, b, _) | Condition::Like(a, b, _) => {
            l.value(a);
            l.value(b);
        }
        Condition::MayBeBetween { low, high } => {
            for (subject, bound, _) in std::iter::once(low).chain(high) {
                l.value(subject);
                l.value(bound);
            }
        }
        Condition::Class(p, _) | Condition::Characters(p, _) => l.used(p),
        Condition::Addresses(a, _, b) => {
            for a in [a, b] {
                match a {
                    // Its bytes are not looked at, only where it is.
                    Address::Of(p) => l.found(p),
                    Address::In(_) | Address::Program(_) | Address::Outermost(_) | Address::Null => l.address(a),
                }
            }
        }
        Condition::Same(a, b) => l.each_used(std::iter::once(a).chain(b)),
        Condition::InstanceOf { object, class: _, factory: _, only: _ } => l.each_used(object),
        // What it observes is the condition itself.
        Condition::Observed { decision: _, index: _, position: _, inner } => return list_of_condition(inner),
        Condition::Not(_) | Condition::And(_, _) | Condition::Or(_, _) => {}
        // No storage of the program. What EXEC SQL left is asked in the SQL of the run.
        Condition::Always(_)
        | Condition::Switch(_, _)
        | Condition::Debugging
        | Condition::Failed
        | Condition::Succeeded
        | Condition::AreaKept
        | Condition::Sql(_)
        | Condition::Fail(_)
        | Condition::Omitted(_)
        | Condition::Called => {}
    }
    l
}

/// The checks before the end of a block.
///
/// - INVOKE: the object and the name of the method.
/// - CALL, INVOKE, and LINK and XCTL of EXEC CICS: the arguments must not have undefined bytes ([`crate::undefined::call_uses`]).
///   Where the arguments are must be known; what is in them the program which is called looks at, as far as it uses it. A method of
///   the class library reads all of them.
/// - The other commands of EXEC CICS, and EXEC DLI: what finds their storage, and their names and numbers. The storage is
///   looked at where it is read, as how much of it is known only then.
/// - An event of XML PARSE: the document is looked at where it is read.
/// - GIVING of GOBACK, EXIT PROGRAM and STOP RUN: the system area, to which a MOVE before it put the item.
pub(crate) fn of_end<'a>(program: &'a Program, end: &'a End) -> Vec<Check<'a>> {
    list_of_end(program, end).all()
}

/// The places which the end of a block reads, but those which it passes: [`crate::looked_at`] asks for these by itself.
pub(crate) fn uses_of_end<'a>(program: &'a Program, end: &'a End) -> Vec<Use<'a>> {
    list_of_end(program, end).uses
}

fn list_of_end<'a>(program: &'a Program, end: &'a End) -> List<'a> {
    let mut l = List::new(usize::MAX);
    match end {
        // The condition is looked at as it is evaluated ([`of_condition`]).
        End::Branch { condition: _, yes: _, no: _ } => {}
        End::Switch { on, targets: _, otherwise: _ } => l.number(on),
        End::Debug { first: _, last: _, then: _, subscripts } => {
            for (to, e) in subscripts {
                l.found(to);
                l.number(e);
            }
        }
        End::StopSort { file: _, implied: false, next: _ } => l.sort_return(program),
        End::Call { program: name, arguments, returning: _, convention: _, then: _, otherwise: _, letters: _ } => {
            l.add(crate::undefined::call_uses(program, end));
            l.told(name);
            let mut out: Vec<&Place> = Vec::new();
            arguments.iter().filter(|a| !matches!(a.passing, Passing::Omitted)).for_each(|a| inside(&a.place, &mut out));
            l.add(out.into_iter().map(Check::Known));
        }
        // CHAIN passes the values of its arguments to another program's header: each is read whole, as a MOVE sender.
        End::Chain { program: name, arguments, otherwise: _ } => {
            l.told(name);
            arguments.iter().filter(|a| !matches!(a.passing, Passing::Omitted)).for_each(|a| l.used(&a.place));
        }
        // The function looks at what is in its arguments, as far as it uses it; its result has no value yet.
        End::Activate { function: _, arguments, result: _, then: _ } => {
            l.add(crate::undefined::call_uses(program, end));
            let mut out: Vec<&Place> = Vec::new();
            arguments.iter().filter(|a| !matches!(a.passing, Passing::Omitted)).for_each(|a| inside(&a.place, &mut out));
            l.add(out.into_iter().map(Check::Known));
        }
        End::Invoke(i) => {
            l.add(crate::undefined::call_uses(program, end));
            let mut out: Vec<&Place> = Vec::new();
            match &i.target {
                Invoked::Object(p) => place(p, &mut out),
                Invoked::Class(_) | Invoked::Super | Invoked::Data => {}
            }
            i.method.iter().for_each(|o| operand(o, &mut out));
            l.add(out.iter().copied().map(Check::Defined));
            match &i.cobol {
                Some(all) => all.iter().filter(|a| !matches!(a.passing, Passing::Omitted)).for_each(|a| place(&a.place, &mut out)),
                None => i.arguments.iter().for_each(|a| place(&a.place, &mut out)),
            }
            match &i.returning {
                Returning::Item(p) => inside(p, &mut out),
                Returning::Nothing => {}
            }
            l.add(out.into_iter().map(Check::Known));
        }
        End::Cics { command, then: _ } if matches!(command.command, CicsCommand::Link | CicsCommand::Xctl) => {
            l.add(crate::undefined::call_uses(program, end));
            // The name of the program and the lengths too.
            l.both(crate::undefined::command_uses(end).into_iter().map(|p| (p, false)).collect());
        }
        End::Cics { command: _, then: _ } | End::Dli { command: _, then: _ } => l.both(crate::undefined::command_uses(end).into_iter().map(|p| (p, false)).collect()),
        End::Leave { or: _, given: Some(p) } | End::Stop { given: Some(p) } => l.used(p),
        // What it gives back. RETURN-CODE is a number, and what is not known is not moved into one.
        End::Leave { or: _, given: None } if program.returning_storage.is_none() => l.add(program.returning.iter().flat_map(crate::unknown::place_uses).map(Check::Known)),
        // No storage of the program; `implied`: the SORT looked at it itself.
        End::StopSort { file: _, implied: true, next: _ }
        | End::Leave { or: _, given: None }
        | End::Stop { given: None }
        | End::XmlEvent(_)
        | End::Jump(_)
        | End::Altered { paragraph: _, otherwise: _ }
        | End::Perform { first: _, last: _, then: _, again: _ }
        | End::Return { procedure: _, next: _ }
        | End::Declare { file: _, then: _, otherwise: _ } => {}
    }
    l
}

/// A place and what it depends on.
pub(crate) fn place<'a>(p: &'a Place, out: &mut impl Places<'a>) {
    inside(p, out);
    out.add(p, false);
}

/// The items whose values tell where a place is, and how long it is.
pub fn tells_where(p: &Place) -> Vec<&Place> {
    let mut out = Vec::new();
    inside(p, &mut out);
    out
}

/// What the bytes of a place depend on.
pub(crate) fn inside<'a>(p: &'a Place, out: &mut impl Places<'a>) {
    let Place { name: _, area: _, address: _, size: _, kind: _, subscripts, cut: at_end, slides, part, item: _ } = p;
    for Subscript { value, max: _, stride: _, within: _ } in subscripts {
        expression(value, out);
    }
    if let Some(slides) = slides {
        slides.before.iter().chain(slides.strides.iter().flatten()).chain(&slides.size).for_each(|c| cut(c, out));
    }
    if let Some(c) = at_end {
        cut(c, out);
    }
    if let Some(part) = part {
        part_of(part, out);
    }
}

fn part_of<'a>(p: &'a Part, out: &mut impl Places<'a>) {
    let Part { start, length, width: _, may_be_empty: _, can_leave_item: _ } = p;
    expression(start, out);
    length.iter().for_each(|e| expression(e, out));
}

fn cut<'a>(c: &'a Cut, out: &mut impl Places<'a>) {
    let Cut { count, max: _, min: _, least: _, is_point: _, stride: _, is_inside: _, within } = c;
    expression(count, out);
    within.iter().for_each(|c| cut(c, out));
}

pub(crate) fn expression<'a>(e: &'a Expression, out: &mut impl Places<'a>) {
    match e {
        Expression::Item(p) => {
            inside(p, out);
            out.add(p, true);
        }
        Expression::Function(f) => {
            let NumberCall { function: _, text, numbers, texts, form: _, copies: _ } = &**f;
            text.iter().for_each(|o| operand(o, out));
            for n in numbers {
                match n {
                    Given::One(e) => expression(e, out),
                    Given::Every(e) => every(e, true, out),
                }
            }
            for t in texts {
                match t {
                    Given::One(o) => operand(o, out),
                    Given::Every(e) => every(e, false, out),
                }
            }
        }
        Expression::Negate(e) => expression(e, out),
        Expression::Binary { operator: _, left, right, form: _ } => {
            expression(left, out);
            expression(right, out);
        }
        Expression::Number(_) | Expression::Float(_) | Expression::Value(_) => {}
    }
}

pub(crate) fn operand<'a>(o: &'a Operand, out: &mut impl Places<'a>) {
    match o {
        Operand::Item(p) => place(p, out),
        Operand::Function(f) => {
            let TextCall { function: _, arguments, numbers, part, is_national: _ } = &**f;
            for a in arguments {
                match a {
                    Given::One(o) => operand(o, out),
                    Given::Every(e) => every(e, false, out),
                }
            }
            numbers.iter().for_each(|e| expression(e, out));
            if let Some(part) = part {
                part_of(part, out);
            }
        }
        Operand::Text(_) | Operand::National(_) | Operand::Number(_, _) | Operand::Figurative(_) => {}
    }
}

/// ALL as a subscript: the first occurrence, and the numbers of occurrences.
fn every<'a>(e: &'a Every, as_number: bool, out: &mut impl Places<'a>) {
    let Every { place: first, tables, all: _ } = e;
    for Table { count, least: _, is_point: _, min: _, max: _, stride: _ } in tables {
        expression(count, out);
    }
    inside(first, out);
    out.add(first, as_number);
}

#[cfg(test)]
mod tests {
    /// With `..` in a pattern, or `_` for a variant, a new place would be left out without a word (design/checks-of-operations.md, 7).
    #[test]
    fn nothing_is_left_out_of_a_pattern() {
        let source = include_str!("checks.rs").split("#[cfg(test)]").next().unwrap();
        for (n, line) in source.lines().enumerate().filter(|(_, l)| !l.trim_start().starts_with("//")) {
            assert!(!line.contains(".."), "line {}: {line}", n + 1);
            assert!(!line.trim_start().starts_with("_ =>"), "line {}: {line}", n + 1);
        }
    }
}
