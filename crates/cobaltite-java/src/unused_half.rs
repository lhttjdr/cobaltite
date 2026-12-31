//! [GC] The half byte of a packed number which none of its digits uses, where it need not be zero: what MOVE between packed
//! numbers, ADD, SUBTRACT, the step of PERFORM VARYING, a comparison and a key of SORT do with it, as `Number::moved_with_half`,
//! `add_with_half`, `refuses_compared` and `order_of_keys` of cobaltite-runtime (cobc 3.2, measured). A field of Java has only
//! the value, so those numbers whose half byte the program can see have their characters.

use std::collections::{HashMap, HashSet};

use cobaltite_ir::{Condition, End, Expression, Operand, Operation, Place, Unchecked};
use cobaltite_runtime::{Number, Repr, UnusedHalf};
use cobaltite_semantics::ItemId;

use crate::areas::characters_setter;
use crate::data::number_of_item;
use crate::encoded::quoted_text;
use crate::numbers::{storage, Num, Type, PRIMARY};
use crate::places::number_of;
use crate::syntax::Result;
use crate::Translator;

fn is_packed(n: &Number) -> bool {
    matches!(n.repr, Repr::Packed | Repr::UnsignedPacked)
}

/// Whether a half byte of the number is used by none of its digits.
pub(crate) fn has_unused_half(n: &Number) -> bool {
    n.has_unused_half()
}

/// The picture of a packed number as the methods of `Cobol` for this half byte get it: with P only its digits, and COMP-6 is told.
fn picture(n: &Number) -> Option<String> {
    let digits = if n.scale < 0 || n.scale > n.digits as i32 { storage(*n) } else { *n };
    let comp_6 = if n.repr == Repr::UnsignedPacked { " COMP-6" } else { "" };
    Some(format!("\"{}{comp_6}\"", crate::stored::picture(&digits)?.trim_matches('"')))
}

impl<'a> Translator<'a> {
    fn leaves_out_halves(&self) -> bool {
        self.ir.unused_half == UnusedHalf::LeftOut
    }

    /// The numbers which need their characters: those whose half byte can get a digit, by a statement which adds or by whatever
    /// sets the bytes of an area, and which a statement then uses for more than its value.
    pub(crate) fn items_with_halves(&self, used: &HashSet<ItemId>, in_use: &HashMap<ItemId, Vec<ItemId>>) -> Vec<ItemId> {
        if !self.leaves_out_halves() {
            return Vec::new();
        }
        let p = self.program;
        let own = |q: &Place| q.item.filter(|&i| q.part.is_none() && p.has(i) && number_of(q).is_some_and(|n| is_packed(&n)));
        let half = |q: &Place| own(q).filter(|_| number_of(q).is_some_and(|n| has_unused_half(&n)));
        let (mut moves, mut small, mut checked) = (Vec::new(), HashSet::new(), HashSet::new());
        // What is compared with a packed number for which the half byte can end the run, or is a record which RELEASE gives to a SORT.
        let mut told = HashSet::new();
        for b in self.lowered_below().flat_map(|l| &l.blocks) {
            if let End::Branch { condition, .. } = &b.end {
                let mut items = Vec::new();
                compared(condition, &mut items);
                told.extend(items.into_iter().filter_map(half));
            }
        }
        for (o, _) in self.lowered_below().flat_map(|l| &l.blocks).flat_map(|b| &b.operations) {
            match o {
                Operation::Move { from: Operand::Item(from), to } => {
                    let Some(sent) = half(from) else { continue };
                    moves.extend(to.iter().filter_map(own).map(|t| (sent, t)));
                }
                Operation::Release { record, .. } => told.extend(half(record)),
                Operation::Compute { stores, checked: has_phrase, unchecked, .. } if unchecked.adds_single() => {
                    for s in stores {
                        let Some(item) = half(&s.to) else { continue };
                        // With P at the end the sum itself ends the run if the half byte is not zero (`added_with_p`).
                        if *has_phrase || unchecked.reports() || number_of(&s.to).is_some_and(|n| n.scale < 0) {
                            checked.insert(item);
                        } else if unchecked.adds_small() && !s.rounded && number_of(&s.to).is_some_and(|n| n.repr == Repr::Packed && n.scale == 0 && n.digits <= 18) {
                            small.insert(item);
                        }
                    }
                }
                _ => {}
            }
        }
        // Another description of the same storage, a group or whoever is given it can set or see the bytes.
        let (given, _) = self.given_to_others();
        let is_seen = |item: ItemId| {
            let chain = self.fields.chain(p, item);
            chain.iter().any(|&i| self.fields.areas.is_member(i) || given.contains(&i) || self.fields.passing.contains(&i))
                || chain[..chain.len() - 1].iter().any(|i| used.contains(i))
                || in_use.get(&crate::areas::first_of(p, item)).is_some_and(|all| all.len() > 1)
        };
        // A MOVE to a number of the same description, or one with more digits, passes the half byte on.
        let mut can_have: HashSet<ItemId> = moves.iter().map(|m| m.0).chain(checked.iter().chain(&told).copied()).filter(|&i| is_seen(i)).collect();
        can_have.extend(&small);
        loop {
            let more: Vec<ItemId> = moves.iter().filter(|(from, to)| can_have.contains(from) && !can_have.contains(to)).map(|m| m.1).collect();
            let more: Vec<ItemId> = more.into_iter().filter(|&t| number_of_item(p, t).is_some_and(|n| has_unused_half(&n))).collect();
            if more.is_empty() {
                break;
            }
            can_have.extend(more);
        }
        let mut out: HashSet<ItemId> = moves.iter().filter(|m| can_have.contains(&m.0)).flat_map(|m| [m.0, m.1]).collect();
        out.extend(checked.union(&told).filter(|i| can_have.contains(i)));
        out.extend(small.iter().copied().filter(|&i| is_seen(i)));
        let mut out: Vec<ItemId> = out.into_iter().collect();
        out.sort_unstable();
        out
    }

    /// The number in a place whose characters Java has, its picture, its characters and what puts others there, up to them.
    fn halves_of(&mut self, p: &Place) -> Result<Option<(Number, String, String, String)>> {
        let Some(n) = number_of(p).filter(|n| self.leaves_out_halves() && is_packed(n) && p.part.is_none()) else { return Ok(None) };
        let path = self.path(p)?;
        let Some(text) = self.tested_text(p, &path) else { return Ok(None) };
        Ok(picture(&n).zip(characters_setter(&path)).map(|(picture, setter)| (n, picture, text.full, setter)))
    }

    /// MOVE between two packed numbers, where the half byte of the first one is seen in the second one.
    pub(crate) fn moved_with_half(&mut self, from: &Operand, to: &Place) -> Result<Option<String>> {
        let Operand::Item(p) = from else { return Ok(None) };
        let Some((t, target, _, setter)) = self.halves_of(to)? else { return Ok(None) };
        let before = self.method.lines.len();
        let Some((n, picture, text, _)) = self.halves_of(p)?.filter(|h| has_unused_half(&h.0)) else { return Ok(None) };
        // An item before this one can have changed the subscript, or the number itself.
        let text = self.sent_packed(from, text, before);
        // With P in a PICTURE the places of the digits are told, as the pictures do not have them.
        let has_p = |n: &Number| n.scale < 0 || n.scale > n.digits as i32;
        let shift = if has_p(&n) || has_p(&t) {
            let scale = |n: &Number| if has_p(n) { n.scale } else { 0 };
            format!(", {}", scale(&t) - scale(&n))
        } else {
            String::new()
        };
        Ok(Some(format!("{setter}Cobol.movedPacked({text}, {picture}, {target}, {}{shift}))", quoted_text(&p.name))))
    }

    /// The characters of the items of a comparison whose unused half byte has to be zero, those which can have one that is not: the run
    /// ends otherwise, after both numbers were read (`cobaltite_ir::unused_half`).
    pub(crate) fn compared_halves(&mut self, a: &Expression, b: &Expression) -> Result<Option<String>> {
        let mut texts = Vec::new();
        if self.leaves_out_halves() {
            for place in cobaltite_ir::unused_half::compared(a, b) {
                texts.extend(self.halves_of(place)?.map(|h| h.2));
            }
        }
        Ok((!texts.is_empty()).then(|| texts.join(", ")))
    }

    /// The value of a key of SORT or MERGE whose characters are `text`: the half byte counts there as one more digit.
    pub(crate) fn key_with_half(&self, n: &Number, text: &str, value: String) -> String {
        if !self.leaves_out_halves() || !has_unused_half(n) {
            return value;
        }
        format!("Cobol.keyWithHalf({text}, {value}, {}, {})", n.digits as i32 - n.scale, n.repr == Repr::Packed && n.signed)
    }

    /// The store of a sum of ADD, SUBTRACT or PERFORM VARYING without a phrase for size errors, into such a number.
    pub(crate) fn added_with_half(&mut self, sum: &Num, to: &Place, rounded: bool) -> Result<Option<String>> {
        if !self.unchecked.adds_single() {
            return Ok(None);
        }
        // With P at the front the sum is not that of the digits: the half byte becomes zero there, as by the usual store.
        let Some((_, picture, text, setter)) = self.halves_of(to)?.filter(|h| has_unused_half(&h.0) && h.0.scale >= 0 && h.0.scale <= h.0.digits as i32) else {
            return Ok(None);
        };
        let small = self.unchecked.adds_small() && !rounded;
        Ok(Some(format!("{setter}Cobol.addedPacked({text}, {picture}, {}, {rounded}, {small}))", sum.big())))
    }

    /// Whether a sum goes to a packed number with P at the end of its PICTURE, which has such a half byte, and then its characters, if
    /// Java has them: a field has a half byte of zero.
    fn half_with_p(&mut self, to: &Place) -> Result<Option<String>> {
        if !self.unchecked.adds_single() || !self.leaves_out_halves() || !number_of(to).is_some_and(|n| n.scale < 0 && has_unused_half(&n)) {
            return Ok(None);
        }
        Ok(Some(self.halves_of(to)?.map_or_else(|| "\"\"".to_string(), |h| h.2)))
    }

    /// The sum for such a number, without a phrase for size errors: the run ends if the half byte is not zero.
    pub(crate) fn added_with_p(&mut self, sum: Num, to: &Place) -> Result<Num> {
        Ok(match self.half_with_p(to)?.filter(|text| text != "\"\"") {
            Some(text) => Num::new(format!("Cobol.addedWithP({text}, {})", sum.big()), PRIMARY, Type::Big, sum.max, sum.scale, sum.can_be_negative),
            None => sum,
        })
    }

    /// The test whether the sum fits, with a phrase: the run ends for such a number if it does not, or if the half byte is not zero.
    pub(crate) fn fits_with_half(&mut self, test: String, to: &Place) -> Result<String> {
        if let Some(text) = self.half_with_p(to)? {
            return Ok(format!("Cobol.fitsWithP({text}, {test})"));
        }
        Ok(match self.has_no_half(to)? {
            Some(half) => format!("{half} && {test}"),
            None => test,
        })
    }

    /// The test whether the half byte is zero, for ADD and SUBTRACT with ON SIZE ERROR or NOT ON SIZE ERROR: a digit there is one
    /// too many.
    pub(crate) fn has_no_half(&mut self, to: &Place) -> Result<Option<String>> {
        if !self.unchecked.adds_single() {
            return Ok(None);
        }
        let halves = self.halves_of(to)?.filter(|h| has_unused_half(&h.0) && h.0.scale >= 0);
        Ok(halves.map(|(_, _, text, _)| format!("Cobol.hasNoUnusedHalf({text})")))
    }
}

/// The items whose unused half byte ends the run in a comparison of the condition if it is not zero.
fn compared<'p>(c: &'p Condition, out: &mut Vec<&'p Place>) {
    match c {
        Condition::Not(c) => compared(c, out),
        Condition::Observed { inner, .. } => compared(inner, out),
        Condition::And(a, b) | Condition::Or(a, b) => {
            compared(a, out);
            compared(b, out);
        }
        Condition::Numbers(a, _, b) => out.extend(cobaltite_ir::unused_half::compared(a, b)),
        _ => {}
    }
}

/// Of what `unchecked` tells only what is added, for a statement with ON SIZE ERROR.
pub(crate) fn only_adds(unchecked: Unchecked) -> Unchecked {
    Unchecked::new(unchecked.bits() & (Unchecked::ADDS_SINGLE | Unchecked::ADDS_SMALL | Unchecked::STEPS))
}

/// Whether the program has a packed item with such a half byte.
pub(crate) fn has_item(program: &crate::nest::Program) -> bool {
    (0..program.items.len()).filter_map(|i| number_of_item(program, i)).any(|n| has_unused_half(&n))
}
