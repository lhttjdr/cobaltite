//! What a statement evaluates once, before it changes anything: the subscripts, the reference modification and the
//! counts of OCCURS DEPENDING ON of its operands. One which the statement can change is put into a place of the
//! program's own first, and the operand uses that. So whatever executes the operations finds each operand where it was
//! at the start, and still tells one which is out of range only when the operand is used.

use std::ops::Range;
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_runtime::{Kind, Number};

use crate::lower::Lowerer;
use crate::syntax::{error, Result};
use crate::checks::operand;
use crate::unknown::{expression_uses, place_uses, places};
use crate::{Area, Cut, Expression, Given, Operand, Operation, Phrase, Place, Region};

/// Whether two places of one area have bytes in common.
fn overlap(a: &Place, b: &Place) -> bool {
    let (x, y): (Range<usize>, Range<usize>) = (a.extent(), b.extent());
    a.area == b.area && x.start < y.end && y.start < x.end
}

/// Whether two places can have bytes in common. A parameter, and what a pointer says, can be any storage which has a
/// name in the program. For what is only held: it is right also where they do not. A refusal asks [`Lowerer::shares`].
fn can_share(a: &Place, b: &Place) -> bool {
    if a.area == b.area {
        return overlap(a, b);
    }
    let is_anywhere = |p: &Place| matches!(p.area, Area::Parameter(_) | Area::OuterParameter(..) | Area::Based(_) | Area::OuterBased(..) | Area::Address(_));
    (is_anywhere(a) || is_anywhere(b)) && a.item.is_some() && b.item.is_some()
}

/// Whether where a place is, or how long, depends on what `changed` has.
fn moves_with(p: &Place, changed: &[Place]) -> bool {
    place_uses(p).into_iter().filter(|u| !std::ptr::eq(*u, p)).any(|u| changed.iter().any(|c| can_share(u, c)))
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
    fn check_after_held(&mut self) {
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
        place_uses(p).into_iter().filter(|u| !std::ptr::eq(*u, p)).any(|u| changed.iter().any(|c| self.shares(u, c)))
    }

    /// Whether an operand uses something of what is changed, for a refusal.
    fn depends(&self, o: &Operand, changed: &[Place]) -> bool {
        let mut used = Vec::new();
        operand(o, &mut used);
        used.iter().any(|u| changed.iter().any(|c| self.shares(u, c)))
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

    fn hold_cut(&mut self, cut: &mut Cut, changed: &[Place], s: &Tree) -> Result<()> {
        self.hold_value(&mut cut.count, changed, s)?;
        cut.within.iter_mut().try_for_each(|c| self.hold_cut(c, changed, s))
    }

    /// Holds the items which an expression uses, not its result: one with decimals is no subscript, and is told as such where
    /// the operand is used.
    fn hold_value(&mut self, e: &mut Expression, changed: &[Place], s: &Tree) -> Result<()> {
        if !expression_uses(e).into_iter().any(|u| changed.iter().any(|c| can_share(u, c))) {
            return Ok(());
        }
        let is_shared = expression_uses(e).into_iter().any(|u| changed.iter().any(|c| self.shares(u, c)));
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
            Expression::Function(f) => {
                if f.text.is_some() || !f.texts.is_empty() || f.numbers.iter().any(|n| matches!(n, Given::Every(_))) {
                    // Where the two only might be the same, as with a parameter, it stays as it is.
                    if !is_shared {
                        return Ok(());
                    }
                    return error(s, "not supported: a function which can have decimals in a subscript, with an argument which this statement can change");
                }
                for n in &mut f.numbers {
                    if let Given::One(e) = n {
                        self.hold_value(e, changed, s)?;
                    }
                }
            }
            Expression::Number(_) | Expression::Float(_) | Expression::Value(_) => {}
        }
        Ok(())
    }

    /// A place of the program's own for the number which an item has: binary where that has room for it, or as the item.
    fn item_held(&mut self, p: &Place) -> Place {
        match &*p.kind {
            Kind::Number(n) if n.digits <= 18 && (0..=n.digits as i32).contains(&n.scale) => {
                let kind = Rc::new(Kind::Number(Number { scale: n.scale, ..self.native(18) }));
                Place { kind, ..self.temporary("a subscript", 8) }
            }
            _ => Place { kind: p.kind.clone(), ..self.temporary("a subscript", p.size) },
        }
    }
}
