//! Whether a program looks at the bytes of an item, or takes only the number in it (design/hitachi-execution.md, 4.4). Asked where no
//! page tells what these bytes are: whether an arithmetic statement of Hitachi COBOL2002 leaves zero with a minus sign (URR071), and
//! what an item of USAGE INDEX holds.
//!
//! It is one pass over the operations, conditions and ends of the program, and follows no value into another item: what hands the bytes
//! on, as a MOVE to a group, is itself a look. An item which another program can see is always taken for one.

use std::ops::Range;

use cobaltite_rules::SignOfZero;
use cobaltite_runtime::{Class, Kind};
use cobaltite_semantics::ItemId;

use crate::checks::{self, inside, Use};
use crate::lower::{Lowerer, Unknown};
use crate::operands::shape;
use crate::syntax::position;
use crate::{Area, Condition, End, Error, Expression, Field, Operand, Operation, Operator, Passing, Place, Program};

/// The places which a program reads, each with whether it takes only the number in it.
pub(crate) struct Looks<'p> {
    program: &'p Program,
    uses: Vec<Use<'p>>,
}

impl<'p> Looks<'p> {
    pub(crate) fn of(program: &'p Program) -> Looks<'p> {
        let mut looks = Looks { program, uses: Vec::new() };
        for block in &program.blocks {
            block.operations.iter().for_each(|(o, _)| looks.operation(o));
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
        places.into_iter().for_each(|p| inside(p, &mut self.uses));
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
            // A MOVE of a number to a group has the sender as characters, so it is a look (`move_to` of statements.rs).
            Operation::Move { from: Operand::Item(from), to } if matches!(&*from.kind, Kind::Number(_)) && to.iter().all(takes_no_sign) => {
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

    /// Whether the bytes of an item are looked at, which has these with all its occurrences.
    fn has(&self, area: Area, bytes: &Range<usize>, item: Option<ItemId>) -> bool {
        let overlaps = |other: &Range<usize>| other.start < bytes.end && bytes.start < other.end;
        // LINKAGE, EXTERNAL and what a program around this one has as GLOBAL; the same of its own storage, and the FILE SECTION.
        if area != Area::Own || self.program.global_storage.iter().any(overlaps) || self.program.files.iter().any(|f| f.record.area == area && overlaps(&f.record.extent())) {
            return true;
        }
        self.uses.iter().any(|(p, as_number)| {
            let is_itself = item.is_some() && p.item == item && p.part.is_none();
            p.area == area && overlaps(&p.extent()) && !(is_itself && *as_number)
        })
    }

    pub(crate) fn is_looked_at(&self, place: &Place) -> bool {
        self.has(place.area, &place.extent(), place.item)
    }
}

/// Whether a MOVE of a number to this item leaves its minus sign out where it is zero: to one without a sign, an edited one or an
/// elementary one with characters (ISO/IEC FCD 1989:2001, p. 484).
fn takes_no_sign(to: &Place) -> bool {
    match &*to.kind {
        Kind::Number(n) => !n.signed,
        Kind::Edited(_) | Kind::NationalEdited(_) | Kind::Text | Kind::RightText => true,
        _ => false,
    }
}

/// After the program is lowered: which of its stores ask for the sign of a zero. The errors: an item of USAGE INDEX whose bytes it looks
/// at, and where it depends on `run.sign-of-zero`, a statement for whose dialect that is not known.
pub(crate) fn settle(program: &mut Program, unknown: &Unknown, lowerer: &Lowerer) -> Vec<Error> {
    let is_by_move = program.rules.sign_of_zero == SignOfZero::KeptByMove;
    let without_rule = unknown.without_rule("run.sign-of-zero");
    let asks_for_indexes = is_by_move || unknown.lacks("run.binary-byte-order");
    if !is_by_move && without_rule.is_none() && !asks_for_indexes {
        return Vec::new();
    }
    let looks = Looks::of(program);
    let mut errors = Vec::new();
    if asks_for_indexes {
        for (i, name, bytes) in lowerer.index_items() {
            if looks.has(bytes.0, &bytes.1, Some(i)) {
                let text = format!(
                    "not supported: {name} has USAGE INDEX, and the program looks at its bytes, whose form no page tells (3021-3-602-50, p. 824, names only \
                     BINARY, COMP and COMP-4)"
                );
                errors.push(Error { position: position(&lowerer.program.items[i].node), text });
            }
        }
    }
    if let Some(text) = without_rule {
        let statements = program.blocks.iter().flat_map(|b| &b.operations).filter(|(o, _)| can_leave_sign_of_zero(o).any(|to| looks.is_looked_at(to)));
        errors.extend(statements.map(|(_, at)| Error { position: at.clone(), text: text.clone() }));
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

/// The receivers of a MOVE or a store in which a number below zero can become zero, as it has more digits in front or more decimals.
fn can_leave_sign_of_zero(operation: &Operation) -> std::vec::IntoIter<&Place> {
    let cuts = |value: &Expression, to: &Place| match &*to.kind {
        Kind::Number(n) if n.has_sign_of_zero() && can_be_negative(value) => {
            let form = shape(&mut value.clone(), 0, cobaltite_runtime::MAX_DIGITS);
            form.decimals as i32 > n.scale || form.integer as i32 > n.digits as i32 - n.scale
        }
        _ => false,
    };
    let all: Vec<&Place> = match operation {
        Operation::Move { from, to } => {
            let value = match from {
                Operand::Item(p) if matches!(&*p.kind, Kind::Number(_)) => Expression::Item(p.clone()),
                Operand::Number(n, _) => Expression::Number(*n),
                _ => return Vec::new().into_iter(),
            };
            to.iter().filter(|t| cuts(&value, t)).collect()
        }
        Operation::Compute { value, stores, .. } => stores.iter().filter(|s| cuts(s.with.as_ref().unwrap_or(value), &s.to)).map(|s| &s.to).collect(),
        _ => Vec::new(),
    };
    all.into_iter()
}

/// `with` of a store has the value of the statement in it, of which only its form is known.
fn can_be_negative(e: &Expression) -> bool {
    match e {
        Expression::Number(n) => n.value < 0,
        Expression::Item(p) => !matches!(&*p.kind, Kind::Number(n) if !n.signed),
        Expression::Binary { operator, left, right, .. } => *operator == Operator::Subtract || can_be_negative(left) || can_be_negative(right),
        Expression::Negate(_) | Expression::Function(_) | Expression::Value(_) | Expression::Float(_) => true,
    }
}
