//! Binary items whose bytes can hold more than their PICTURE.
//!
//! A number stored in COMP is cut to its PICTURE where the rules say so (TRUNC of Micro Focus,
//! HRCDRHCDIR73, and TRUNC(STD) of IBM), but the item has the bytes of a binary number, and what
//! puts bytes there without storing a number, such as a MOVE to its group, can leave a larger
//! one. The interpreter reads all the bytes, so the field in Java needs the type and the bounds
//! which they give, not those of the PICTURE.
//!
//! Only these items get them ([`crate::nest::Program::filled`]); all others keep the type of
//! their PICTURE. They are:
//!
//! - what is in a `Cobol.Area` which something else can set (`Areas::filled`): with REDEFINES
//!   or RENAMES, in a group which gets characters, in the record of a file which is read, EXTERNAL,
//!   or where a pointer can point,
//! - what is in the LINKAGE SECTION, as the program which calls has described it otherwise,
//!   and what is given BY REFERENCE or gets what RETURNING gives,
//! - what is used before it is set, without a VALUE (`assigned.rs`),
//! - what EXEC SQL sees with all the bits of its bytes.
//!
//! [MF] And items with digits and a sign which can be zero with the sign of a negative number, which an `int` has not
//! (HRLHLHDPF60RS005): [`Translator::find_signed_zeros`].

use std::collections::HashSet;

use cobaltite_ir::{End, Expression, Given, Operand, Operation, Operator, Passing, Place, Returning};
use cobaltite_runtime::{Decimal, Kind, Number, Repr};
use cobaltite_semantics::ItemId;

use crate::data::{description_of, number_of_item};
use crate::numbers::decimals_of;
use crate::places::number_of;
use crate::Translator;

impl Translator<'_> {
    /// What a CALL gives BY REFERENCE or sets, and what EXEC SQL sees with all its bits; and whether a program in this one
    /// reads a file.
    pub(crate) fn given_to_others(&self) -> (HashSet<ItemId>, bool) {
        let mut given: HashSet<ItemId> = HashSet::new();
        for l in self.lowered_below() {
            let mut of_sql = |q: &Place| {
                if matches!(&*q.kind, Kind::Number(n) if n.repr == Repr::WholeBinary) {
                    given.extend(q.item);
                }
            };
            for (o, _) in l.blocks.iter().flat_map(|b| &b.operations) {
                if let Operation::Sql(s) = o {
                    s.each_place(&mut of_sql);
                }
            }
            l.cursors.iter().for_each(|c| c.each_place(&mut of_sql));
            for b in &l.blocks {
                let End::Call { arguments, returning, .. } = &b.end else { continue };
                let by_reference = arguments.iter().filter(|a| matches!(a.passing, Passing::Reference) && !a.is_copy);
                given.extend(by_reference.filter_map(|a| a.place.item));
                if let Some(Returning::Item(to)) = returning {
                    given.extend(to.item);
                }
            }
        }
        // The files which programs in this one read, as `find_areas` looks at those which it reads itself.
        let inner = self.programs_below().into_iter().filter(|(id, _)| *id != self.id);
        let reads = |o: &Operation| matches!(o, Operation::Read { .. } | Operation::Return { .. });
        let is_read_inside = inner.into_iter().any(|(_, l)| l.blocks.iter().flat_map(|b| &b.operations).any(|(o, _)| reads(o)));
        (given, is_read_inside)
    }

    /// Finds those which this program has, also for the programs in it. After [`Translator::find_areas`].
    pub(crate) fn find_filled(&self) {
        let p = self.program;
        let (given, is_read_inside) = self.given_to_others();
        let mut filled = p.filled.borrow_mut();
        let keeps_sign = self.ir.rules.sign_of_zero != cobaltite_rules::SignOfZero::Dropped;
        for item in p.own_items.clone() {
            if number_of_item(p, item).is_none_or(|n| n.repr != Repr::Binary && !(keeps_sign && n.has_sign_of_zero())) {
                continue;
            }
            let chain = self.fields.chain(p, item);
            let record = &p.items[chain[0]];
            let is_set = |i: &ItemId| self.fields.areas.filled.contains(i) || given.contains(i);
            if p.is_given(chain[0]) || (is_read_inside && record.file.is_some()) || chain.iter().any(is_set) {
                filled.insert(item);
            }
        }
        if keeps_sign {
            self.find_signed_zeros(&mut filled);
        }
    }

    /// Adds the items which a MOVE or an arithmetic statement can set to zero with the sign of a negative number ([MF] HRLHLHDPF60RS005;
    /// [HI] 3021-3-602-50, p. 837): those which get fewer digits than a number can have, and those which get such a zero by MOVE.
    fn find_signed_zeros(&self, found: &mut HashSet<ItemId>) {
        loop {
            let before = found.len();
            for (o, _) in self.lowered_below().flat_map(|l| &l.blocks).flat_map(|b| &b.operations) {
                match o {
                    Operation::Move { from, to } => {
                        let set = to.iter().filter(|t| signed_digits(t).is_some_and(|n| self.can_move_signed_zero(from, &n, t.size, found)));
                        let set: Vec<ItemId> = set.filter_map(|t| self.own_description(t)).collect();
                        found.extend(set);
                    }
                    Operation::Compute { value, stores, checked, unchecked, .. } => {
                        let decimals = decimals_of(value, None);
                        // Any number can become zero where the first digits are left out: without a size error and where its result is not
                        // undefined, as for MOVE of a function (`Unchecked::CUT`).
                        let cuts = |to: &Place| !checked && unchecked.undefined_for(&to.kind).is_none();
                        let set = stores.iter().filter(|s| {
                            let Some(n) = signed_digits(&s.to) else { return false };
                            let e = s.with.as_ref().unwrap_or(value);
                            if let Expression::Number(literal) = e {
                                return becomes_signed_zero(*literal, &n, s.to.size);
                            }
                            let loses = decimals_of(e, decimals).is_none_or(|d| d > n.scale) || cuts(&s.to);
                            loses && (can_be_negative(e) || s.with.is_some() && can_be_negative(value))
                        });
                        found.extend(set.filter_map(|s| self.own_description(&s.to)));
                    }
                    Operation::Divide { dividend, divisor, quotient, remainder, .. } if can_be_negative(dividend) || can_be_negative(divisor) => {
                        found.extend([&quotient.to, remainder].into_iter().filter(|t| signed_digits(t).is_some()).filter_map(|t| self.own_description(t)));
                    }
                    _ => {}
                }
            }
            if found.len() == before {
                return;
            }
        }
    }

    /// The item of this program which describes a place.
    fn own_description(&self, p: &Place) -> Option<ItemId> {
        p.item.filter(|i| self.program.has(*i)).map(|i| description_of(self.program, i))
    }

    fn can_move_signed_zero(&self, from: &Operand, to: &Number, size: usize, found: &HashSet<ItemId>) -> bool {
        let p = match from {
            Operand::Number(n, _) => return becomes_signed_zero(*n, to, size),
            Operand::Item(p) => p,
            _ => return false,
        };
        let Some(n) = number_of(p) else { return p.is_float() || p.kind.zero_sign() == cobaltite_runtime::ZeroSign::Shown };
        let is_cut = n.scale > to.scale || n.digits as i32 - n.scale > to.digits as i32 - to.scale || !n.has_sign_of_zero();
        // An item of a program around this one is not looked at.
        let has_it = || self.own_description(p).is_none_or(|i| found.contains(&i));
        n.signed && (is_cut || has_it())
    }
}

/// The number of an item which has the sign of zero.
fn signed_digits(p: &Place) -> Option<Number> {
    number_of(p).filter(|n| n.has_sign_of_zero())
}

fn becomes_signed_zero(literal: Decimal, to: &Number, size: usize) -> bool {
    let mut bytes = vec![0; size];
    to.put(&mut bytes, literal, false, false);
    literal.value < 0 && to.get(&bytes).is_ok_and(Decimal::is_zero)
}

/// Whether the value of an expression can be below zero, as far as its items tell.
fn can_be_negative(e: &Expression) -> bool {
    let of_item = |p: &Place| number_of(p).is_none_or(|n| n.signed);
    match e {
        Expression::Number(n) => n.value < 0,
        Expression::Item(p) => of_item(p),
        // The caller looks at it by itself.
        Expression::Value(_) => false,
        Expression::Float(_) | Expression::Negate(_) => true,
        Expression::Binary { operator: Operator::Subtract, .. } => true,
        Expression::Binary { left, right, .. } => can_be_negative(left) || can_be_negative(right),
        Expression::Function(f) => {
            f.numbers.is_empty()
                || f.numbers.iter().any(|n| match n {
                    Given::One(e) => can_be_negative(e),
                    Given::Every(every) => of_item(&every.place),
                })
        }
    }
}
