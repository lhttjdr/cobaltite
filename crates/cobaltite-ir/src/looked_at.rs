//! Whether a program looks at the bytes of an item, or takes only the number in it (design/hitachi-execution.md, 4.4). Asked where no
//! page tells what these bytes are: whether an arithmetic statement of Hitachi COBOL2002 leaves zero with a minus sign (URR071), and
//! what an item of USAGE INDEX, BINARY-LONG and the like holds.
//!
//! It is one pass over the operations, conditions and ends of the program, and follows no value into another item: what hands the bytes
//! on, as a MOVE to a group, is itself a look. An item which another program can see is always taken for one.

use std::ops::Range;

use cobaltite_rules::SignOfZero;
use cobaltite_runtime::{Class, Kind, ZeroSign};

use crate::checks::{self, inside, Use};
use crate::lower::{Lowerer, Unknown};
use crate::syntax::position;
use crate::{Area, Condition, End, Error, Field, ItemEntry, Operand, Operation, Passing, Place, Program};

/// The places which a program reads, each with whether it takes only the number in it.
pub(crate) struct Looks<'p> {
    program: &'p Program,
    uses: Vec<Use<'p>>,
}

impl<'p> Looks<'p> {
    pub(crate) fn of(program: &'p Program) -> Looks<'p> {
        let mut looks = Looks { program, uses: Vec::new() };
        for block in &program.blocks {
            for (o, _) in &block.operations {
                looks.operation(o);
            }
            looks.end(&block.end);
        }
        // What the program gives back, and the host variables of its cursors.
        looks.all(program.returning.iter());
        program.cursors.iter().for_each(|c| c.each_place(&mut |p: &'p Place| looks.uses.push((p, false))));
        looks
    }

    /// These places with all their bytes.
    fn all(&mut self, places: impl IntoIterator<Item = &'p Place>) {
        for p in places {
            checks::place(p, &mut self.uses);
        }
    }

    /// Of a receiver only what finds it is read.
    fn receivers(&mut self, places: impl IntoIterator<Item = &'p Place>) {
        for p in places {
            inside(p, &mut self.uses);
        }
    }

    /// Items which count, whose number is taken and changed.
    fn numbers(&mut self, places: impl IntoIterator<Item = &'p Place>) {
        for p in places {
            inside(p, &mut self.uses);
            self.uses.push((p, true));
        }
    }

    fn operands(&mut self, all: impl IntoIterator<Item = &'p Operand>) {
        all.into_iter().for_each(|o| checks::operand(o, &mut self.uses));
    }

    fn operation(&mut self, operation: &'p Operation) {
        match operation {
            // The receivers get the number of an item which has no such sign, and one that has it gives it to those which can have it
            // too. A MOVE to a group has the sender as characters, so it is a look (`move_to` of statements.rs).
            Operation::Move { from: Operand::Item(from), to }
                if matches!(&*from.kind, Kind::Number(_)) && (from.kind.zero_sign() != ZeroSign::Stored || to.iter().all(|t| t.kind.zero_sign() != ZeroSign::Stored)) =>
            {
                self.numbers([from]);
                self.receivers(to);
            }
            Operation::Unstring { from, delimiters, into, pointer, tally } => {
                self.operands(std::iter::once(from).chain(delimiters.iter().map(|(d, _)| d)));
                for Field { to, delimiter, count } in into {
                    self.receivers(std::iter::once(to).chain(delimiter).chain(count));
                }
                self.numbers(pointer.iter().chain(tally));
            }
            Operation::String { items, into, pointer } => {
                self.operands(items.iter().flat_map(|(item, delimiter)| std::iter::once(item).chain(delimiter)));
                self.receivers([into]);
                self.numbers(pointer);
            }
            Operation::Sql(s) => s.each_place(&mut |p: &'p Place| self.uses.push((p, false))),
            _ => match crate::hostfd::special_operation_places(operation) {
                Some(places) => self.all(places),
                None => self.uses.extend(checks::uses_of_operation(operation, self.program)),
            },
        }
    }

    fn condition(&mut self, condition: &'p Condition) {
        match condition {
            Condition::Not(c) => self.condition(c),
            Condition::Observed { inner, .. } => self.condition(inner),
            Condition::And(a, b) | Condition::Or(a, b) => {
                self.condition(a);
                self.condition(b);
            }
            Condition::Class(p, Class::Numeric) => self.numbers([p]),
            _ => self.uses.extend(checks::uses_of_condition(condition)),
        }
    }

    fn end(&mut self, end: &'p End) {
        match end {
            End::Branch { condition, .. } => self.condition(condition),
            End::Call { program, arguments, .. } => {
                self.operands([program]);
                self.arguments(arguments);
            }
            End::Chain { program, arguments, .. } => {
                self.operands([program]);
                self.arguments(arguments);
            }
            End::Activate { arguments, .. } => self.arguments(arguments),
            _ => match crate::hostfd::special_end_places(end) {
                Some(places) => self.all(places),
                None => self.uses.extend(checks::uses_of_end(self.program, end)),
            },
        }
    }

    fn arguments(&mut self, arguments: &'p [crate::Argument]) {
        for a in arguments.iter().filter(|a| !matches!(a.passing, Passing::Omitted)) {
            self.all([&a.place]);
            if let Passing::Value(o) = &a.passing {
                self.operands([o]);
            }
        }
    }

    /// LINKAGE, EXTERNAL and what a program around this one has as GLOBAL; the same of its own storage, and the FILE SECTION.
    fn is_shared(&self, area: Area, bytes: &Range<usize>) -> bool {
        let overlaps = |other: &Range<usize>| other.start < bytes.end && bytes.start < other.end;
        area != Area::Own || self.program.global_storage.iter().any(overlaps) || self.program.files.iter().any(|f| f.record.area == area && overlaps(&f.record.extent()))
    }

    /// Whether the bytes of an item are looked at, which has these with all its occurrences.
    fn has(&self, area: Area, bytes: &Range<usize>, entry: Option<ItemEntry>) -> bool {
        let overlaps = |other: &Range<usize>| other.start < bytes.end && bytes.start < other.end;
        if self.is_shared(area, bytes) {
            return true;
        }
        self.uses.iter().any(|(p, as_number)| {
            let is_itself = entry.is_some() && p.item_entry() == entry && p.part.is_none();
            p.area == area && overlaps(&p.extent()) && !(is_itself && *as_number)
        })
    }

    pub(crate) fn is_looked_at(&self, place: &Place) -> bool {
        self.has(place.area, &place.extent(), place.item_entry())
    }
}

/// After the program is lowered: which of its stores ask for the sign of a zero. The errors: an item of USAGE INDEX, BINARY-LONG and the
/// like whose bytes it looks at, where no page tells them.
pub(crate) fn settle(program: &mut Program, unknown: &Unknown, lowerer: &Lowerer) -> Vec<Error> {
    let asks = program.rules.sign_of_zero == SignOfZero::KeptByMove;
    if !asks && !unknown.tells_no_native_form() {
        return Vec::new();
    }
    let looks = Looks::of(program);
    let mut errors = Vec::new();
    let native = if unknown.tells_no_native_form() { lowerer.native_items() } else { Vec::new() };
    for (i, name, usage, (area, bytes)) in native {
        if looks.has(area, &bytes, Some(ItemEntry::new(area, i))) {
            let text = format!(
                "not supported: {name} has USAGE {usage}, and the program looks at its bytes, whose form no page tells (3021-3-602-50, p. 824, names only \
                 BINARY, COMP and COMP-4)"
            );
            errors.push(Error { position: position(&lowerer.program.items[i].node), text });
        }
    }
    let asked: Vec<bool> = stores_of(program).map(|s| s.asks_sign_of_zero && looks.is_looked_at(&s.to)).collect();
    let stores = program.blocks.iter_mut().flat_map(|b| &mut b.operations).filter_map(|(o, _)| if let Operation::Compute { stores, .. } = o { Some(stores) } else { None });
    stores.flatten().zip(asked).for_each(|(s, asks)| s.asks_sign_of_zero = asks);
    errors
}

fn stores_of(program: &Program) -> impl Iterator<Item = &crate::Store> {
    let operations = program.blocks.iter().flat_map(|b| &b.operations);
    operations.filter_map(|(o, _)| if let Operation::Compute { stores, .. } = o { Some(stores) } else { None }).flatten()
}
