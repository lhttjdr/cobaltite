//! INITIALIZE as a list of steps: its operations are listed first, with the places as they are written, then what tells where these are is
//! held as far as an earlier step can change it, and then each step adds its operation (design/evaluate-when.md, section 12).

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_semantics::ItemId;

use crate::held::Found;
use crate::lower::Lowerer;
use crate::syntax::Result;
use crate::{Address, Cut, Operand, Operation, Place};

/// Something which INITIALIZE does. Each is one operation, which finds all its receivers itself.
pub(crate) enum Step {
    /// HRLHLHPDF40F, general rule 4b: the number of occurrences has to be within its range.
    Check { cut: Cut, name: String },
    /// [MF] FASTINIT: bytes of the first element of a table in `item`, for another element.
    Copy { from: Place, to: Place, item: ItemId },
    /// A value which is no item, for each of these.
    Constant { from: Operand, to: Vec<Place> },
    /// Bytes which are known now. Without any it only passes over the item (`Marks::pass_over`).
    Fill { to: Place, pieces: Vec<(usize, Vec<u8>)> },
    /// A MOVE to one item. `is_dbcs`: of a DBCS literal of Micro Focus.
    Move { from: Operand, to: Place, node: Rc<Tree>, is_dbcs: bool },
    /// [MF] A MOVE of an item to a bit data item.
    Bits { from: Operand, to: Place, node: Rc<Tree> },
    /// A SET of pointers.
    Point { to: Vec<Place>, at: Address, node: Rc<Tree> },
    /// [MF] A SET of an object reference.
    Object { to: Place, from: Option<Place> },
}

impl Step {
    /// Whether it only passes over an item which always has the same length: before the other steps, so that none changes where it is and
    /// nothing has to be held for it.
    fn only_passes(&self) -> bool {
        matches!(self, Step::Fill { to, pieces } if pieces.is_empty() && to.cut.is_none())
    }

    /// What it sends, if that is a place, and its receivers.
    fn places(&mut self) -> (Option<&mut Place>, Vec<&mut Place>) {
        fn item(o: &mut Operand) -> Option<&mut Place> {
            match o {
                Operand::Item(p) => Some(p),
                Operand::Text(_) | Operand::National(_) | Operand::Number(..) | Operand::Figurative(_) | Operand::Function(_) => None,
            }
        }
        match self {
            Step::Check { cut: _, name: _ } => (None, Vec::new()),
            Step::Copy { from, to, item: _ } => (Some(from), vec![to]),
            Step::Constant { from, to } => (item(from), to.iter_mut().collect()),
            Step::Fill { to, pieces: _ } => (None, vec![to]),
            Step::Move { from, to, node: _, is_dbcs: _ } | Step::Bits { from, to, node: _ } => (item(from), vec![to]),
            Step::Point { to, at, node: _ } => {
                let from = match at {
                    Address::In(p) | Address::Of(p) => Some(p),
                    // ADDRESS OF PROGRAM behind BY is a valid Outermost value (HRLHLHPDF90B); it has no source item.
                    Address::Null | Address::Program(_) | Address::Outermost(_) => None,
                };
                (from, to.iter_mut().collect())
            }
            Step::Object { to, from } => (from.as_mut(), vec![to]),
        }
    }
}

impl Lowerer<'_> {
    /// Adds the operations of an INITIALIZE. Where the page wants its operands to be found once, each subscript, start and length which a
    /// receiver before its last use can change is held first, for all steps which use it.
    pub(crate) fn add_steps(&mut self, mut steps: Vec<Step>, s: &Rc<Tree>) -> Result<()> {
        steps.sort_by_key(|step| !step.only_passes());
        if self.finds_items_once() {
            let mut found = Found::default();
            for step in steps.iter_mut().filter(|step| !step.only_passes()) {
                // The bytes which FASTINIT copies have no item of their own, but can be those of another parameter.
                let of_copy = if let Step::Copy { item, .. } = step { Some(*item) } else { None };
                let (from, to) = step.places();
                from.into_iter().for_each(|p| found.uses(p));
                for p in to {
                    found.changes(p, of_copy.or(p.item));
                }
            }
            // The section of USE FOR DEBUGGING for an item which the statement names finds it once more, behind the statement.
            if self.mentions.is_some() {
                found.uses_all_at_the_end();
            }
            if let Some(held) = self.hold_found(found, s)? {
                let places = steps.iter_mut().filter(|step| !step.only_passes()).map(Step::places).flat_map(|(from, to)| from.into_iter().chain(to));
                places.for_each(|p| held.give(p));
                self.now_held = Some(held);
                self.check_after_held();
            }
        }
        for step in steps {
            match step {
                Step::Check { cut, name } => self.add(Operation::CheckOccurrences { cut, name }, s),
                Step::Copy { from, to, item: _ } => self.add(Operation::Move { from: Operand::Item(from), to: vec![to] }, s),
                Step::Constant { from, to } => self.add(Operation::Move { from, to }, s),
                Step::Fill { to, pieces } => self.add(Operation::Fill { to, pieces }, s),
                Step::Move { from, to, node, is_dbcs } => {
                    let before = self.moved_dbcs_literal.replace(is_dbcs);
                    let moved = self.move_to(from, vec![(to, node)], s);
                    self.moved_dbcs_literal.set(before);
                    moved?;
                }
                Step::Bits { from, to, node } => self.move_bits(from, false, vec![(to, node)], s)?,
                Step::Point { to, at, node } => self.point(to, at, &node, s)?,
                Step::Object { to, from } => self.add(Operation::SetObject { to, from, class: None, returned: false }, s),
            }
        }
        Ok(())
    }
}
