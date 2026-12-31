//! What a statement evaluates once, before it changes anything: the subscripts, the reference modification and the
//! counts of OCCURS DEPENDING ON of its operands. One which the statement can change is put into a place of the
//! program's own first, and the operand uses that. So whatever executes the operations finds each operand where it was
//! at the start, and still tells one which is out of range only when the operand is used.

use std::ops::Range;
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_rules::options::Overlapping;
use cobaltite_runtime::{Decimal, Kind, Number};

use crate::lower::Lowerer;
use crate::syntax::{error, Result};
use crate::checks::{expression, inside, operand, place};
use crate::unknown::places;
use crate::{Area, Cut, Every, Expression, Given, NumberCall, Operand, Operation, Part, Phrase, Place, Region, Slides, TextCall};

/// Whether two places of one area have bytes in common.
pub(crate) fn overlap(a: &Place, b: &Place) -> bool {
    let (x, y): (Range<usize>, Range<usize>) = (a.extent(), b.extent());
    a.area == b.area && x.start < y.end && y.start < x.end
}

/// Whether two places can have bytes in common. A parameter, and what a pointer says, can be any storage which has a
/// name in the program. For what is only held: it is right also where they do not. A refusal asks [`Lowerer::shares`].
pub(crate) fn can_share(a: &Place, b: &Place) -> bool {
    if a.area == b.area {
        return overlap(a, b);
    }
    let is_anywhere = |p: &Place| matches!(p.area, Area::Parameter(_) | Area::OuterParameter(..) | Area::Based(_) | Area::OuterBased(..) | Area::Address(_));
    (is_anywhere(a) || is_anywhere(b)) && a.item.is_some() && b.item.is_some()
}

/// Whether where a place is, or how long, depends on what `changed` has.
fn moves_with(p: &Place, changed: &[Place]) -> bool {
    tells_where(p).iter().any(|u| changed.iter().any(|c| can_share(u, c)))
}

// The names of the hidden items: they have no item of the program and lie in its own storage. `when.rs` and Java find them by these.

/// A number which tells where an operand is, or how long, as it was before the statement changed it.
pub const NUMBER_HELD: &str = "a subscript";
/// The bytes which a MOVE sends, as they were before the first receiver got them.
pub const SENDER_HELD: &str = "(what a MOVE sends)";
/// The bytes of an argument of a function which tells where an operand is.
pub const ARGUMENT_HELD: &str = "(an argument)";
/// The result of a function which a MOVE sends, for one of its receivers.
pub const RESULT_HELD: &str = "(the result of a function)";

/// Whether a place is all of a hidden item, as the operation has it which fills it.
pub fn is_held_item(p: &Place) -> bool {
    p.item.is_none() && p.area == Area::Own && [NUMBER_HELD, SENDER_HELD, ARGUMENT_HELD, RESULT_HELD].contains(&p.name.as_str())
}

/// The item whose bytes this operation copies, and the hidden item which has them then, if it is one of the kind `name`.
pub fn copied<'a>(o: &'a Operation, name: &str) -> Option<(&'a Place, &'a Place)> {
    let Operation::Move { from: Operand::Item(from), to } = o else { return None };
    let [to] = &to[..] else { return None };
    (is_held_item(to) && to.name == name).then_some((from, to))
}

/// Where a place starts in its area, if the source tells that.
fn first_byte(p: &Place) -> Option<usize> {
    let number = |e: &Expression| match e {
        Expression::Number(n) if n.scale == 0 => usize::try_from(n.value - 1).ok(),
        _ => None,
    };
    let mut at = p.address;
    for s in &p.subscripts {
        at += number(&s.value)? * s.stride;
    }
    if let Some(part) = &p.part {
        at += number(&part.start)? * part.width;
    }
    p.slides.is_none().then_some(at)
}

/// What a MOVE sends and one of its receivers can change.
#[derive(Clone, Debug)]
pub(crate) struct Sender {
    /// The item in the program.
    item: Place,
    /// Where it is taken from for the receivers after the first one: the item with what tells where it is held, or its bytes in
    /// [`SENDER_HELD`].
    held: Place,
}

/// The subscripts, starts and lengths which an INITIALIZE finds once, and what it changes, in the order of its operations.
#[derive(Debug, Default)]
pub(crate) struct Found {
    changed: Vec<Place>,
    /// Each with the number of the places in `changed` which come before its last use.
    all: Vec<(Expression, usize)>,
}

/// Those of them which are held, before and after that.
pub(crate) struct NowHeld(Vec<(Expression, Expression)>);

/// The numbers of the subscripts and of the reference modification of a place, but for constants.
fn numbers_of(p: &mut Place) -> impl Iterator<Item = &mut Expression> {
    let part = p.part.iter_mut().flat_map(|p| std::iter::once(&mut p.start).chain(&mut p.length));
    p.subscripts.iter_mut().map(|s| &mut s.value).chain(part).filter(|e| !matches!(e, Expression::Number(_)))
}

/// Whether two numbers are written alike.
fn is_same(a: &Expression, b: &Expression) -> bool {
    let is_plain = |p: &Place| p.subscripts.is_empty() && p.cut.is_none() && p.slides.is_none() && p.part.is_none();
    match (a, b) {
        // An INITIALIZE can have 100000 items with the same subscript.
        (Expression::Item(p), Expression::Item(q)) if is_plain(p) && is_plain(q) => (p.area, p.address, p.size, p.item, &p.kind) == (q.area, q.address, q.size, q.item, &q.kind),
        (a, b) => std::mem::discriminant(a) == std::mem::discriminant(b) && format!("{a:?}") == format!("{b:?}"),
    }
}

impl Found {
    /// A place which is found now.
    pub(crate) fn uses(&mut self, p: &Place) {
        for e in numbers_of(&mut p.clone()) {
            match self.all.iter_mut().find(|(of, _)| is_same(of, e)) {
                Some((_, last)) => *last = self.changed.len(),
                None => self.all.push((e.clone(), self.changed.len())),
            }
        }
    }

    /// A receiver: it is found, and then changed. `item`: the one which it belongs to.
    pub(crate) fn changes(&mut self, p: &Place, item: Option<cobaltite_semantics::ItemId>) {
        self.uses(p);
        self.changed.push(Place { item, ..p.clone() });
    }

    /// Each number is used once more behind the last receiver.
    pub(crate) fn uses_all_at_the_end(&mut self) {
        self.all.iter_mut().for_each(|(_, last)| *last = self.changed.len());
    }

    /// The first item which one of the numbers uses after it was changed.
    pub(crate) fn found_again(&self) -> Option<Place> {
        self.all.iter().find_map(|(e, last)| of_expression(e).into_iter().find(|u| self.changed[..*last].iter().any(|c| can_share(u, c))))
    }
}

impl NowHeld {
    /// Lets a place use what is held.
    pub(crate) fn give(&self, p: &mut Place) {
        numbers_of(p).for_each(|e| self.give_number(e));
    }

    pub(crate) fn give_number(&self, e: &mut Expression) {
        if let Some((_, now)) = self.0.iter().find(|(then, _)| is_same(then, e)) {
            *e = now.clone();
        }
    }
}

/// The item of a table with the subscript ALL, as long as all its occurrences: `checks.rs` has only the first one.
fn all_of(e: &Every) -> Place {
    let more: usize = e.tables.iter().map(|t| t.stride * (t.max.max(1) as usize - 1)).sum();
    Place { size: e.place.size + more, ..e.place.clone() }
}

/// All occurrences of each table with the subscript ALL which an expression uses.
fn tables_of(e: &Expression, out: &mut Vec<Place>) {
    match e {
        Expression::Item(p) => tables_inside(p, out),
        Expression::Function(f) => {
            let NumberCall { function: _, text, numbers, texts, form: _, copies: _ } = &**f;
            text.iter().for_each(|o| tables_of_operand(o, out));
            for n in numbers {
                match n {
                    Given::One(e) => tables_of(e, out),
                    Given::Every(e) => tables_of_every(e, out),
                }
            }
            texts.iter().for_each(|t| tables_of_text(t, out));
        }
        Expression::Negate(e) => tables_of(e, out),
        Expression::Binary { left, right, .. } => {
            tables_of(left, out);
            tables_of(right, out);
        }
        Expression::Number(_) | Expression::Float(_) | Expression::Value(_) => {}
    }
}

fn tables_of_text(t: &Given<Operand>, out: &mut Vec<Place>) {
    match t {
        Given::One(o) => tables_of_operand(o, out),
        Given::Every(e) => tables_of_every(e, out),
    }
}

fn tables_of_every(e: &Every, out: &mut Vec<Place>) {
    out.push(all_of(e));
    e.tables.iter().for_each(|t| tables_of(&t.count, out));
    tables_inside(&e.place, out);
}

fn tables_of_operand(o: &Operand, out: &mut Vec<Place>) {
    match o {
        Operand::Item(p) => tables_inside(p, out),
        Operand::Function(f) => {
            let TextCall { function: _, arguments, numbers, part, is_national: _ } = &**f;
            arguments.iter().for_each(|a| tables_of_text(a, out));
            numbers.iter().for_each(|e| tables_of(e, out));
            part.iter().for_each(|p| tables_of_part(p, out));
        }
        Operand::Text(_) | Operand::National(_) | Operand::Number(..) | Operand::Figurative(_) => {}
    }
}

fn tables_of_part(p: &Part, out: &mut Vec<Place>) {
    tables_of(&p.start, out);
    p.length.iter().for_each(|e| tables_of(e, out));
}

fn tables_inside(p: &Place, out: &mut Vec<Place>) {
    fn of_cut(c: &Cut, out: &mut Vec<Place>) {
        tables_of(&c.count, out);
        c.within.iter().for_each(|c| of_cut(c, out));
    }
    p.subscripts.iter().for_each(|s| tables_of(&s.value, out));
    if let Some(slides) = &p.slides {
        slides.before.iter().chain(slides.strides.iter().flatten()).chain(&slides.size).for_each(|c| of_cut(c, out));
    }
    p.cut.iter().for_each(|c| of_cut(c, out));
    p.part.iter().for_each(|p| tables_of_part(p, out));
}

/// What `checks.rs` lists of an operand, and `tables` with all occurrences.
fn with_tables(used: Vec<&Place>, mut tables: Vec<Place>) -> Vec<Place> {
    tables.extend(used.into_iter().cloned());
    tables
}

/// What tells where a place is, and how long.
pub(crate) fn tells_where(p: &Place) -> Vec<Place> {
    let (mut used, mut tables) = (Vec::new(), Vec::new());
    inside(p, &mut used);
    tables_inside(p, &mut tables);
    with_tables(used, tables)
}

/// What the subscripts of a place use, without what else tells where it is.
pub(crate) fn subscripts_of(p: &Place) -> Vec<Place> {
    p.subscripts.iter().flat_map(|s| of_expression(&s.value)).collect()
}

/// The functions with decimals in what tells where a place is. One in the argument of another one is not here.
fn functions_of<'a>(p: &'a Place, out: &mut Vec<&'a NumberCall>) {
    fn of<'a>(e: &'a Expression, out: &mut Vec<&'a NumberCall>) {
        match e {
            Expression::Function(f) => out.push(f),
            Expression::Negate(e) => of(e, out),
            Expression::Binary { left, right, .. } => {
                of(left, out);
                of(right, out);
            }
            Expression::Item(_) | Expression::Number(_) | Expression::Float(_) | Expression::Value(_) => {}
        }
    }
    fn of_cut<'a>(c: &'a Cut, out: &mut Vec<&'a NumberCall>) {
        of(&c.count, out);
        c.within.iter().for_each(|c| of_cut(c, out));
    }
    p.subscripts.iter().for_each(|s| of(&s.value, out));
    if let Some(slides) = &p.slides {
        slides.before.iter().chain(slides.strides.iter().flatten()).chain(&slides.size).for_each(|c| of_cut(c, out));
    }
    p.cut.iter().for_each(|c| of_cut(c, out));
    p.part.iter().flat_map(|p| std::iter::once(&p.start).chain(&p.length)).for_each(|e| of(e, out));
}

/// The functions with decimals in what tells where the operands of an operation are, those which it only changes too: the functions whose
/// arguments can be held.
pub fn located_functions(o: &Operation) -> Vec<&NumberCall> {
    let mut out = Vec::new();
    // `places` has what is read, and so no receiver of a MOVE.
    places(o, None).unwrap_or_default().into_iter().chain(crate::when::operands(o).changed).for_each(|p| functions_of(p, &mut out));
    out
}

/// The part of an item in LINKAGE whose bytes an operation copies, and the size of the copy, where only the run knows how long the part is:
/// it can be longer than its item, and then the run ends before anything is changed (`cobaltite_runtime::shared::copy_too_short`).
pub fn copied_part(o: &Operation) -> Option<(&Place, usize)> {
    let (from, to) = copied(o, SENDER_HELD).or_else(|| copied(o, ARGUMENT_HELD))?;
    let is_told = from.part.as_ref()?.length.as_ref().is_none_or(|e| matches!(e, Expression::Number(_)));
    let is_in_linkage = matches!(from.area, Area::Parameter(_) | Area::OuterParameter(..) | Area::Based(_) | Area::OuterBased(..) | Area::Address(_));
    (!is_told && is_in_linkage).then_some((from, to.size))
}

/// Whether an operation copies what a MOVE sends.
pub fn is_sender_copy(o: &Operation) -> bool {
    matches!(o, Operation::Move { to, .. } if matches!(&to[..], [to] if is_held_item(to) && to.name == SENDER_HELD))
}

/// A place, with what tells where it is.
pub(crate) fn of_place(p: &Place) -> Vec<Place> {
    let (mut used, mut tables) = (Vec::new(), Vec::new());
    place(p, &mut used);
    tables_inside(p, &mut tables);
    with_tables(used, tables)
}

/// What an operand uses.
pub(crate) fn of_operand(o: &Operand) -> Vec<Place> {
    let (mut used, mut tables) = (Vec::new(), Vec::new());
    operand(o, &mut used);
    tables_of_operand(o, &mut tables);
    with_tables(used, tables)
}

/// What a number uses.
pub(crate) fn of_expression(e: &Expression) -> Vec<Place> {
    let (mut used, mut tables) = (Vec::new(), Vec::new());
    expression(e, &mut used);
    tables_of(e, &mut tables);
    with_tables(used, tables)
}

/// The places which STRING and UNSTRING change while they go on.
fn changed(o: &Operation) -> Vec<Place> {
    match o {
        Operation::String { into, .. } => vec![into.clone()],
        Operation::Unstring { into, pointer, tally, .. } => {
            let fields = into.iter().flat_map(|f| std::iter::once(&f.to).chain(&f.delimiter).chain(&f.count));
            fields.chain(pointer).chain(tally).cloned().collect()
        }
        _ => Vec::new(),
    }
}

impl Lowerer<'_> {
    /// Adds a STRING or UNSTRING, after what it evaluates once (`run.string-subscripts`): all of it, or for GnuCOBOL only
    /// what it does not evaluate again in its course. `phrases`: how many items each DELIMITED phrase of STRING has.
    pub(crate) fn add_with_held(&mut self, mut operation: Operation, phrases: &[usize], s: &Tree) -> Result<()> {
        let changed = changed(&operation);
        if places(&operation, None).unwrap_or_default().iter().any(|p| self.moves(p, &changed)) {
            self.needs("run.string-subscripts", s)?;
        }
        let all = self.rules.evaluates_string_once;
        let first = phrases.first().copied().unwrap_or_default();
        if let (false, Operation::String { items, .. }) = (all, &operation) {
            // GnuCOBOL finds the delimiter once for each DELIMITED phrase, before its first item, and evaluates a function then.
            // The place of an item is held for the first phrase below.
            let mut start = 0;
            for (i, &count) in phrases.iter().enumerate() {
                let late = match items.get(start) {
                    Some((_, Some(Operand::Item(p)))) if i > 0 && self.moves(p, &changed) => Some(p.name.as_str()),
                    Some((_, Some(o @ Operand::Function(_)))) if self.depends(o, &changed) => Some("a function"),
                    _ => None,
                };
                if let Some(name) = late.filter(|_| count > 1) {
                    return error(s, format!("not supported: STRING with several items before DELIMITED BY {name}, whose {} this STRING can change", if name == "a function" { "value" } else { "place" }));
                }
                start += count;
            }
        }
        match &mut operation {
            Operation::String { items, into, pointer } => {
                for (i, (item, delimiter)) in items.iter_mut().enumerate() {
                    if let (true, Operand::Item(p)) = (all, item) {
                        self.hold(p, &changed, s)?;
                    }
                    if let (true, Some(Operand::Item(p))) = (all || i < first, delimiter) {
                        self.hold(p, &changed, s)?;
                    }
                }
                self.hold(into, &changed, s)?;
                pointer.iter_mut().try_for_each(|p| self.hold(p, &changed, s))?;
            }
            Operation::Unstring { into, pointer, tally, .. } => {
                // The sender and the delimiters are read before anything is changed.
                if all {
                    for f in into {
                        std::iter::once(&mut f.to).chain(&mut f.delimiter).chain(&mut f.count).try_for_each(|p| self.hold(p, &changed, s))?;
                    }
                    tally.iter_mut().try_for_each(|p| self.hold(p, &changed, s))?;
                }
                pointer.iter_mut().try_for_each(|p| self.hold(p, &changed, s))?;
            }
            _ => {}
        }
        self.check_after_held();
        self.add(operation, s);
        Ok(())
    }

    /// Adds an INSPECT TALLYING, whose counters get their numbers one after the other: where they are is evaluated once, as
    /// "the first operation in the execution of the INSPECT statement" (X3.23-1985, VI-96, rule 4; Enterprise COBOL 6.4 Language
    /// Reference, p. 360; HRLHLHPDF90C). GnuCOBOL does one phrase after the other, each with what the counters before it have
    /// then (measured with cobc 3.2). What it looks at is evaluated before any counter is set.
    pub(crate) fn add_tally(&mut self, item: Operand, mut phrases: Vec<(Phrase, Place)>, s: &Tree) -> Result<()> {
        let counters: Vec<Place> = phrases.iter().map(|(_, counter)| counter.clone()).collect();
        // The first operand of a phrase which depends on a counter of a phrase before it.
        let late = phrases.iter().enumerate().find_map(|(i, (phrase, _))| {
            let operands = phrase.pattern.iter().chain(&phrase.region.before).chain(&phrase.region.after);
            operands.into_iter().find(|o| self.depends(o, &counters[..i]))
        });
        let late = late.map(|o| match o {
            Operand::Item(p) => p.name.clone(),
            _ => "a function".into(),
        });
        if self.evaluates_inspect_once() {
            for (i, (_, counter)) in phrases.iter_mut().enumerate() {
                self.hold(counter, &counters[..i], s)?;
            }
            self.check_after_held();
        } else if let Some(name) = late {
            return error(s, format!("not supported: INSPECT TALLYING with {name} in a phrase after one whose counter changes it, as GnuCOBOL does one phrase after the other"));
        }
        self.add(Operation::Tally { item, phrases }, s);
        Ok(())
    }

    /// The check of the operands (`check_shared`) looks where they are, so it comes after what is held for that, which changes no
    /// item of the program. Called before the first operation of the statement that does.
    pub(crate) fn check_after_held(&mut self) {
        if let Some(at) = &mut self.shared_at {
            *at = (self.current, self.blocks[self.current].operations.len());
        }
    }

    /// RM/COBOL has no rule for STRING and UNSTRING, but for INSPECT it is once (LRM of 8.0, p. 6-100, rule 4).
    fn evaluates_inspect_once(&self) -> bool {
        self.rules.evaluates_string_once || !self.knows("run.string-subscripts")
    }

    /// Adds an INSPECT with TALLYING and REPLACING. They are two statements, but what the second one evaluates is "evaluated only
    /// once before executing the format 1 statement" (X3.23-1985, VI-99, rule 15), and not where a counter has moved it. The
    /// contents of an operand are those after the counting. GnuCOBOL does the two one after the other (measured with cobc 3.2).
    pub(crate) fn add_tally_and_replace(&mut self, tally: (Operand, Vec<(Phrase, Place)>), replace: (Place, Vec<(Phrase, Operand)>), s: &Tree) -> Result<()> {
        let (mut item, mut phrases) = replace;
        if self.evaluates_inspect_once() {
            let counters: Vec<Place> = tally.1.iter().map(|(_, counter)| counter.clone()).collect();
            self.hold(&mut item, &counters, s)?;
            for (phrase, by) in &mut phrases {
                let Region { before, after, .. } = &mut phrase.region;
                for o in phrase.pattern.iter_mut().chain(before).chain(after).chain([by]) {
                    if let Operand::Item(p) = o {
                        self.hold(p, &counters, s)?;
                        continue;
                    }
                    if self.depends(o, &counters) {
                        return error(s, "not supported: INSPECT with TALLYING and REPLACING, with a function after REPLACING which depends on a counter: it is evaluated before the counting (X3.23-1985, VI-99, rule 15; Enterprise COBOL 6.4 Language Reference, p. 360; HRLHLHPDF90C)");
                    }
                }
            }
        }
        self.add_tally(tally.0, tally.1, s)?;
        self.add(Operation::Replace { item, phrases }, s);
        Ok(())
    }

    /// Whether two places can really be the same storage, for a refusal: they overlap, or one is where a pointer says and the
    /// other is too, or has its address taken. A parameter is none of the program's own items, and two parameters are taken
    /// for two items: that a CALL gives the same one twice is not seen (design/string-subscripts.md, Known limits).
    fn shares(&self, a: &Place, b: &Place) -> bool {
        if a.area == b.area {
            return overlap(a, b);
        }
        // Whether it is where a pointer says, and whether as a parameter.
        let based = |p: &Place| match p.area {
            Area::Based(n) | Area::OuterBased(_, n) => Some(self.owner(p).based[n].parameter.is_some()),
            _ => None,
        };
        let is_addressed = |p: &Place| {
            let owner = self.owner(p);
            p.item.is_some_and(|i| self.unknown.addresses.addressed.contains(&(owner.id, owner.program.record_of(i))))
        };
        match (based(a), based(b)) {
            (Some(x), Some(y)) => !(x && y),
            (Some(_), None) => is_addressed(b),
            (None, Some(_)) => is_addressed(a),
            (None, None) => false,
        }
    }

    /// [`moves_with`] for a refusal.
    fn moves(&self, p: &Place, changed: &[Place]) -> bool {
        tells_where(p).iter().any(|u| changed.iter().any(|c| self.shares(u, c)))
    }

    /// Whether an operand uses something of what is changed, for a refusal.
    fn depends(&self, o: &Operand, changed: &[Place]) -> bool {
        of_operand(o).iter().any(|u| changed.iter().any(|c| self.shares(u, c)))
    }

    /// Whether the receivers of a MOVE have to get their values one after the other, each before the next one is found: where one of them
    /// goes through a number of its own ([`Self::goes_through_number`]), and what is in one of two tells where the other one is. Else
    /// those come after the others, in fewer operations.
    pub(crate) fn needs_turns(&self, to: &[(Place, Rc<Tree>)]) -> bool {
        to.iter().enumerate().filter(|(_, (a, _))| self.goes_through_number(a)).any(|(i, (a, _))| {
            let others = to.iter().enumerate().filter(|(j, _)| *j != i);
            others.into_iter().any(|(_, (b, _))| moves_with(b, std::slice::from_ref(a)) || moves_with(a, std::slice::from_ref(b)))
        })
    }

    /// Whether an operand uses something which `changed` can have, for what is held.
    pub(crate) fn can_depend(o: &Operand, changed: &[Place]) -> bool {
        of_operand(o).iter().any(|u| changed.iter().any(|c| can_share(u, c)))
    }

    /// Keeps the item which a MOVE sends, if it is found once and one of `changed` can change it or what tells where it is: from here on
    /// [`Self::sent_now`] has it.
    pub(crate) fn hold_sender(&mut self, from: &Operand, changed: &[Place], s: &Tree) -> Result<()> {
        let p = match from {
            Operand::Item(p) if self.is_sent_once(p) => p,
            // A function is computed once (`results_in_turns`), and the others are always the same.
            Operand::Item(_) | Operand::Function(_) | Operand::Text(_) | Operand::National(_) | Operand::Number(..) | Operand::Figurative(_) => return Ok(()),
        };
        if !Self::can_depend(from, changed) {
            return Ok(());
        }
        let mut held = p.clone();
        self.hold_item(&mut held, SENDER_HELD, changed, s)?;
        self.sender = Some(Sender { item: p.clone(), held });
        // The operands are looked at where they are then, and nothing of the program is changed yet.
        self.check_after_held();
        Ok(())
    }

    /// [GC] `run.zoned-moves = "by-characters"`: whether cobc 3.2 always sends a copy, so that a sign which is not valid is made valid there and
    /// not in the item, and a receiver in the same storage gets what was sent: a zoned item with a subscript, to several receivers (measured with
    /// `-std=default`, `ibm` and `mf`: WHN-280 to 285). With one receiver it sends the item itself, and a plain one always.
    pub(crate) fn is_sent_from_copy(&self, p: &Place, receivers: usize) -> bool {
        receivers > 1 && self.rules.zoned_moves == cobaltite_rules::ZonedMoves::ByCharacters && crate::conditions::is_zoned(p) && self.is_sent_once(p)
    }

    /// Copies what is sent, for all the receivers: from here on [`Self::sent_now`] has it.
    pub(crate) fn copy_sender(&mut self, p: &Place, changed: &[Place], s: &Tree) -> Result<()> {
        let mut held = p.clone();
        self.hold(&mut held, changed, s)?;
        let held = self.bytes_held(held, SENDER_HELD, s)?;
        self.sender = Some(Sender { item: p.clone(), held });
        self.check_after_held();
        Ok(())
    }

    /// The place from which the item `p`, or another view of it, is sent to the receivers after the first one.
    pub(crate) fn sent_now(&self, p: Place) -> Place {
        match &self.sender {
            Some(Sender { item, held }) if (item.area, item.address, item.item, item.size) == (p.area, p.address, p.item, p.size) => Place { kind: p.kind, ..held.clone() },
            _ => p,
        }
    }

    /// The item of which this place is a copy, for the check of operands which share storage: they are looked at where they are in
    /// the program.
    pub(crate) fn item_of_sender(&self, p: &Place) -> Option<&Place> {
        self.sender_items.iter().find(|(address, _)| p.item.is_none() && p.area == Area::Own && p.address == *address).map(|(_, item)| item)
    }

    /// [MF] Characters go one by one to an item which starts within them, and what is there then is sent: no copy has that. So refuses a MOVE of the characters of `p` to `later`, if one of `changed` before it is in the same storage and it can start behind the
    /// first byte of `p`. Two items which only might be one storage are looked at when the program runs (`shared.rs`).
    pub(crate) fn check_within_sender(&self, p: &Place, changed: &[Place], later: &Place, s: &Tree) -> Result<()> {
        let is_text = matches!(&*later.kind, Kind::Text | Kind::RightText);
        if self.program.settings.overlapping_operands() != Some(Overlapping::MicroFocus) || !is_text || !changed.iter().any(|c| overlap(p, c)) || !overlap(p, later) {
            return Ok(());
        }
        let can_start_behind = match (first_byte(p), first_byte(later)) {
            (Some(a), Some(b)) => a < b,
            _ => true,
        };
        match can_start_behind {
            true => error(s, format!("not supported: moving {} to itself or to what is in the same record, and then its characters to {}, which can start within it", p.name, later.name)),
            false => Ok(()),
        }
    }

    /// Makes an item the one which it is now, whatever happens to `changed`. What only tells where it is goes into numbers, and the item is
    /// read where it is. One which can get other contents is copied, all its bytes as they are, so that a group gets signs and digits
    /// which are not valid too.
    fn hold_item(&mut self, p: &mut Place, name: &str, changed: &[Place], s: &Tree) -> Result<()> {
        let is_changed = changed.iter().any(|c| can_share(p, c));
        self.hold(p, changed, s)?;
        if is_changed {
            *p = self.bytes_held(p.clone(), name, s)?;
        }
        Ok(())
    }

    /// Copies the bytes which `held` finds, and gives the place which has them, with its name, its kind, its length and its part.
    fn bytes_held(&mut self, held: Place, name: &str, s: &Tree) -> Result<Place> {
        if self.is_any_length(&held) && !held.part.as_ref().is_some_and(|p| matches!(p.length, Some(Expression::Number(_)))) {
            return error(s, format!("not supported: this statement needs a copy of {}, ANY LENGTH, which Cobaltite does not take yet: compute what uses it in a statement before", held.name));
        }
        let bytes = Rc::new(Kind::Text);
        // A part with a length is copied alone, as the whole item of a parameter can be longer than what was passed.
        let (from, part) = match &held.part {
            Some(part) if part.length.is_some() => {
                let first = Part { start: Expression::Number(Decimal::new(1, 0)), ..(**part).clone() };
                (Place { kind: bytes, ..held.clone() }, Some(Box::new(first)))
            }
            part => (Place { kind: bytes, part: None, ..held.clone() }, part.clone()),
        };
        // A part can go on behind its item: what a literal says of its length has room.
        let literal = held.part.as_ref().and_then(|part| match part.length.as_ref()? {
            Expression::Number(n) => Some(usize::try_from(n.to_integer()?).ok()? * part.width),
            _ => None,
        });
        let to = self.temporary(name, held.size.max(literal.unwrap_or(0)));
        self.for_the_call(&to);
        if name == SENDER_HELD {
            self.sender_items.push((to.address, held.clone()));
        } else {
            self.argument_copies.push(to.address);
        }
        self.add(Operation::Move { from: Operand::Item(from), to: vec![to.clone()] }, s);
        let slides = held.slides.map(|of| Box::new(Slides { before: Vec::new(), strides: Vec::new(), ..*of }));
        Ok(Place { name: held.name, kind: held.kind, cut: held.cut, slides, part, ..to })
    }

    /// A hidden item for what a function gives to this receiver, with its kind and its longest size.
    pub(crate) fn result_for(&mut self, to: &Place) -> Place {
        let result = Place { kind: to.kind.clone(), ..self.temporary(RESULT_HELD, to.size) };
        self.for_the_call(&result);
        result
    }

    /// Holds the arguments of a function which can have decimals, so that it gives the same later: numbers as numbers, characters and tables
    /// as their bytes.
    fn hold_arguments(&mut self, f: &mut NumberCall, changed: &[Place], s: &Tree) -> Result<()> {
        let made_before = self.argument_copies.len();
        let NumberCall { function: _, text, numbers, texts, form: _, copies } = f;
        text.iter_mut().try_for_each(|o| self.hold_operand(o, changed, s))?;
        for n in numbers {
            match n {
                Given::One(e) => self.hold_value(e, changed, s)?,
                Given::Every(e) => self.hold_every(e, changed, s)?,
            }
        }
        texts.iter_mut().try_for_each(|t| self.hold_text(t, changed, s))?;
        *copies = self.argument_copies[made_before..].to_vec();
        Ok(())
    }

    fn hold_text(&mut self, t: &mut Given<Operand>, changed: &[Place], s: &Tree) -> Result<()> {
        match t {
            Given::One(o) => self.hold_operand(o, changed, s),
            Given::Every(e) => self.hold_every(e, changed, s),
        }
    }

    fn hold_operand(&mut self, o: &mut Operand, changed: &[Place], s: &Tree) -> Result<()> {
        match o {
            Operand::Item(p) => self.hold_item(p, ARGUMENT_HELD, changed, s),
            Operand::Function(f) => {
                let TextCall { function: _, arguments, numbers, part, is_national: _ } = &mut **f;
                arguments.iter_mut().try_for_each(|a| self.hold_text(a, changed, s))?;
                numbers.iter_mut().try_for_each(|e| self.hold_value(e, changed, s))?;
                part.iter_mut().flat_map(|p| std::iter::once(&mut p.start).chain(&mut p.length)).try_for_each(|e| self.hold_value(e, changed, s))
            }
            Operand::Text(_) | Operand::National(_) | Operand::Number(..) | Operand::Figurative(_) => Ok(()),
        }
    }

    /// The same for a table with the subscript ALL: its copy starts where the first occurrence does and has the whole range, and the argument
    /// points into it with its own subscripts and strides.
    fn hold_every(&mut self, e: &mut Every, changed: &[Place], s: &Tree) -> Result<()> {
        let all = all_of(e);
        let is_changed = changed.iter().any(|c| can_share(&all, c));
        for t in &mut e.tables {
            self.hold_value(&mut t.count, changed, s)?;
        }
        self.hold(&mut e.place, changed, s)?;
        if !is_changed {
            return Ok(());
        }
        let own: usize = e.place.subscripts.iter().map(|s| s.stride * (s.max.max(1) as usize - 1)).sum();
        // As long as the count says, as a parameter can be shorter than its description. The bytes behind the last occurrence are none of the
        // argument's.
        let cut = match (&e.tables[..], &e.place.subscripts[..]) {
            ([t], []) if !matches!(t.count, Expression::Number(_)) => Some(Box::new(Cut {
                count: t.count.clone(),
                max: t.max,
                min: t.min,
                least: t.least,
                is_point: t.is_point,
                stride: t.stride,
                is_inside: false,
                within: Vec::new(),
            })),
            _ => None,
        };
        let from = Place { size: all.size + own, kind: Rc::new(Kind::Text), subscripts: Vec::new(), cut, slides: None, part: None, ..e.place.clone() };
        let to = self.temporary(ARGUMENT_HELD, from.size);
        self.argument_copies.push(to.address);
        self.for_the_call(&to);
        self.add(Operation::Move { from: Operand::Item(from), to: vec![to.clone()] }, s);
        for subscript in &mut e.place.subscripts {
            // [MF] Where it may lead to with NOBOUND: only what was copied is there.
            if let Some(within) = &mut subscript.within {
                (within.from, within.to) = (to.address, to.address + to.size);
            }
        }
        (e.place.area, e.place.address, e.place.item) = (to.area, to.address, None);
        Ok(())
    }

    /// Makes the place the one which it is now, whatever happens to `changed`.
    fn hold(&mut self, p: &mut Place, changed: &[Place], s: &Tree) -> Result<()> {
        if !moves_with(p, changed) {
            return Ok(());
        }
        for subscript in &mut p.subscripts {
            self.hold_value(&mut subscript.value, changed, s)?;
        }
        if let Some(slides) = &mut p.slides {
            for cut in slides.before.iter_mut().chain(slides.strides.iter_mut().flatten()).chain(&mut slides.size) {
                self.hold_cut(cut, changed, s)?;
            }
        }
        if let Some(cut) = &mut p.cut {
            self.hold_cut(cut, changed, s)?;
        }
        if let Some(part) = &mut p.part {
            for e in std::iter::once(&mut part.start).chain(&mut part.length) {
                self.hold_value(e, changed, s)?;
            }
        }
        Ok(())
    }

    /// Holds what tells where a place is which a SET is sent. The operands are looked at where they are then.
    pub(crate) fn hold_place(&mut self, p: &mut Place, changed: &[Place], s: &Tree) -> Result<()> {
        let before = self.operations_so_far();
        self.hold(p, changed, s)?;
        self.check_after_new(before);
        Ok(())
    }

    /// Holds what tells where the receivers of a SET are, by what those before each of them can change. One which `ADDRESS OF` its record
    /// moves in the same statement stays that of its turn, not yet ([`Self::is_moved`]).
    pub(crate) fn hold_receivers(&mut self, to: &mut [Place], s: &Tree) -> Result<()> {
        let before = self.operations_so_far();
        for n in 1..to.len() {
            let (earlier, later) = to.split_at_mut(n);
            if !self.is_moved(&later[0], earlier.iter()) {
                self.hold(&mut later[0], earlier, s)?;
            }
        }
        self.check_after_new(before);
        Ok(())
    }

    /// Holds the number which a SET is sent, for an item of it whose place or contents `changed` can change: its subscripts, and then the
    /// number at that place. [`Self::item_of_sender`] has the place for the check of shared storage.
    pub(crate) fn hold_number_sent(&mut self, e: &mut Expression, changed: &[Place], s: &Tree) -> Result<()> {
        let before = self.operations_so_far();
        match e {
            Expression::Item(p) => {
                if !of_place(p).iter().any(|u| changed.iter().any(|c| can_share(u, c))) {
                    return Ok(());
                }
                self.hold(p, changed, s)?;
                let now = self.item_held(p);
                self.for_the_call(&now);
                self.sender_items.push((now.address, p.clone()));
                let then = std::mem::replace(e, Expression::Item(now.clone()));
                self.assign(now, then, s);
            }
            Expression::Negate(e) => self.hold_number_sent(e, changed, s)?,
            Expression::Binary { left, right, .. } => {
                self.hold_number_sent(left, changed, s)?;
                self.hold_number_sent(right, changed, s)?;
            }
            Expression::Function(_) => self.hold_value(e, changed, s)?,
            Expression::Number(_) | Expression::Float(_) | Expression::Value(_) => {}
        }
        self.check_after_new(before);
        Ok(())
    }

    fn operations_so_far(&self) -> (crate::BlockId, usize) {
        (self.current, self.blocks[self.current].operations.len())
    }

    /// [`Self::check_after_held`], if something was held since `before`.
    fn check_after_new(&mut self, before: (crate::BlockId, usize)) {
        if before != self.operations_so_far() {
            self.check_after_held();
        }
    }

    /// Before the pairs of a group which CORRESPONDING gives its items, the number `n` of `groups`: the subscripts of the groups which an
    /// earlier pair can change are held, each in one hidden item for all pairs. What is sent is found once for all groups, or in RM/COBOL
    /// once for each; what tells how long an item is stays that of the turn of its pair (design/evaluate-when.md).
    pub(crate) fn hold_groups(&mut self, groups: &mut [Vec<(Place, Place)>], n: usize, s: &Tree) -> Result<()> {
        if !self.finds_groups_once() {
            return Ok(());
        }
        // The last pair changes nothing which one of them uses later.
        let but_last = |pairs: &[Vec<(Place, Place)>]| -> Vec<Place> {
            let all: Vec<Place> = pairs.iter().flatten().map(|(_, to)| to.clone()).collect();
            all[..all.len().saturating_sub(1)].to_vec()
        };
        let before = (self.current, self.blocks[self.current].operations.len());
        let sent = match (self.moves_to_each_group(), n) {
            (true, n) => n..n + 1,
            (false, 0) => 0..groups.len(),
            (false, n) => n..n,
        };
        let changed = but_last(&groups[sent.clone()]);
        self.hold_subscripts(groups[sent].iter_mut().flatten().map(|(from, _)| from), &changed, s)?;
        let changed = but_last(&groups[n..n + 1]);
        self.hold_subscripts(groups[n].iter_mut().map(|(_, to)| to), &changed, s)?;
        let earlier: Vec<Place> = groups[..n].iter().flatten().map(|(_, to)| to.clone()).collect();
        // The operands are looked at where they are then: where a group before this one tells that, not before it has its items.
        let is_moved = groups[n].iter().any(|(from, to)| [from, to].into_iter().any(|p| subscripts_of(p).iter().any(|u| earlier.iter().any(|c| can_share(u, c)))));
        if is_moved || before != (self.current, self.blocks[self.current].operations.len()) {
            self.check_after_held();
        }
        Ok(())
    }

    /// Holds the subscripts of these places alone, the same one once.
    fn hold_subscripts<'p>(&mut self, places: impl Iterator<Item = &'p mut Place>, changed: &[Place], s: &Tree) -> Result<()> {
        let mut held: Vec<(String, Expression)> = Vec::new();
        for subscript in places.flat_map(|p| &mut p.subscripts) {
            let then = format!("{:?}", subscript.value);
            if let Some((_, now)) = held.iter().find(|(of, _)| *of == then) {
                subscript.value = now.clone();
                continue;
            }
            self.hold_value(&mut subscript.value, changed, s)?;
            held.push((then, subscript.value.clone()));
        }
        Ok(())
    }

    /// Holds each of the numbers which something before its last use can change, in the order of their first use. `None` if there is none.
    pub(crate) fn hold_found(&mut self, found: Found, s: &Tree) -> Result<Option<NowHeld>> {
        let Found { changed, all } = found;
        let before = (self.current, self.blocks[self.current].operations.len());
        let mut held = Vec::new();
        for (then, last) in all {
            let mut now = then.clone();
            self.hold_value(&mut now, &changed[..last], s)?;
            held.push((then, now));
        }
        Ok((before != (self.current, self.blocks[self.current].operations.len())).then_some(NowHeld(held)))
    }

    fn hold_cut(&mut self, cut: &mut Cut, changed: &[Place], s: &Tree) -> Result<()> {
        self.hold_value(&mut cut.count, changed, s)?;
        cut.within.iter_mut().try_for_each(|c| self.hold_cut(c, changed, s))
    }

    /// Holds the items which an expression uses, not its result: one with decimals is no subscript, and is told as such where
    /// the operand is used.
    fn hold_value(&mut self, e: &mut Expression, changed: &[Place], s: &Tree) -> Result<()> {
        if !of_expression(e).iter().any(|u| changed.iter().any(|c| can_share(u, c))) {
            return Ok(());
        }
        match e {
            Expression::Item(p) => {
                let now = self.item_held(p);
                self.for_the_call(&now);
                let then = std::mem::replace(e, Expression::Item(now.clone()));
                self.assign(now, then, s);
            }
            Expression::Negate(e) => self.hold_value(e, changed, s)?,
            Expression::Binary { left, right, .. } => {
                self.hold_value(left, changed, s)?;
                self.hold_value(right, changed, s)?;
            }
            Expression::Function(f) if f.form.decimals == 0 && !f.is_float() => self.settle(e, s),
            Expression::Function(f) => self.hold_arguments(f, changed, s)?,
            Expression::Number(_) | Expression::Float(_) | Expression::Value(_) => {}
        }
        Ok(())
    }

    /// A place of the program's own for the number which an item has: binary where that has room for it, or as the item.
    fn item_held(&mut self, p: &Place) -> Place {
        match &*p.kind {
            Kind::Number(n) if n.digits <= 18 && (0..=n.digits as i32).contains(&n.scale) => {
                let kind = Rc::new(Kind::Number(Number { scale: n.scale, ..self.native(18) }));
                Place { kind, ..self.temporary(NUMBER_HELD, 8) }
            }
            _ => Place { kind: p.kind.clone(), ..self.temporary(NUMBER_HELD, p.size) },
        }
    }
}
