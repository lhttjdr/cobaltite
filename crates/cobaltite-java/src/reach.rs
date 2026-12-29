//! Where a statement gets to the parameters of the first program of a run.
//!
//! The description of the input can give that program a parameter with fewer bytes than its record has (`parm`, a record which a
//! REDEFINES passes), or not at all. The interpreter ends the run where it finds a place which goes beyond the bytes (`range_at`), or
//! a parameter which is not there. A Java program looks at a place itself only where it reads or writes it, and then only at the
//! whole record, so each place is looked at (`looks.rs` writes it): before the statement, if control gets there in any case, else where its operand is
//! evaluated: in the comparison of a condition, at the turn of an item of STRING or of a receiver of UNSTRING, after the test of a
//! divisor, at the MOVE of INTO, at the turn of a receiver whose subscript the statement changes. What the statement evaluates before
//! the place can end the run as well, as a subscript which is 0: that comes first.

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_ir::{Area, Condition, End, Expression, Operand, Operation, Place};
use cobaltite_runtime::Kind;

use crate::held::Looks;
use crate::looks::Question;
use crate::missing::{found, Step};
use crate::syntax::Result;
use crate::Translator;

/// Whether a place is the same whatever the items have.
pub(crate) fn is_fixed(p: &Place) -> bool {
    let is_literal = |e: &Expression| crate::places::literal(e).is_some();
    p.cut.is_none() && p.subscripts.iter().all(|s| is_literal(&s.value)) && p.part.iter().all(|part| is_literal(&part.start) && part.length.as_ref().is_none_or(is_literal))
}

pub(crate) fn has_function(e: &Expression) -> bool {
    match e {
        Expression::Function(_) => true,
        Expression::Negate(e) => has_function(e),
        Expression::Binary { left, right, .. } => has_function(left) || has_function(right),
        _ => false,
    }
}

pub(crate) fn is_number(p: &Place) -> bool {
    matches!(&*p.kind, Kind::Number(_))
}

impl Translator<'_> {
    /// Whether the program can be called with fewer bytes of a parameter than it has: the first program, whose
    /// parameters the description of the input gives.
    pub fn checks_reach(&self) -> bool {
        self.id == 0 && !self.ir.parameters.is_empty()
    }

    /// Before a statement: the places of parameters which it gets to in any case. The others are looked at where they are evaluated.
    pub(crate) fn reach_before(&mut self, s: &Rc<Tree>, looks: &Looks<'_>) -> Result<()> {
        if !self.checks_reach() {
            return Ok(());
        }
        let mut steps: Vec<Step> = Vec::new();
        for &o in &looks.operations {
            // Where they are evaluated (`string`, `unstring`).
            if matches!(o, Operation::String { .. } | Operation::Unstring { .. }) {
                continue;
            }
            if !self.world.missing.begins(o) && self.is_looked_at_there(s, o) {
                continue;
            }
            let from = steps.len();
            self.reached_steps(o, true, &mut steps);
            drop_addressed(&mut steps, from, cobaltite_ir::unknown::addressed(o).as_slice());
        }
        for e in looks.ends.iter().copied() {
            match e {
                // Where its comparisons are evaluated.
                End::Branch { .. } => {}
                _ if self.is_end_checked_before(e) => self.end_steps(e, &mut steps),
                // The arguments of a CALL are not looked for if there is no such program.
                End::Call { program: called @ Operand::Text(_), .. } if self.world.programs_called(self.id, called).is_empty() => {}
                _ => only_found(|out| crate::data::end_places(e, out), &mut steps),
            }
        }
        self.write_looks(&steps, Question::Within)
    }

    /// Whether the places of an operation to which control need not get are looked at where it is translated.
    fn is_looked_at_there(&self, s: &Rc<Tree>, o: &Operation) -> bool {
        match s.name().unwrap_or_default() {
            "readStatement" | "returnStatement" => matches!(o, Operation::Move { .. }),
            _ => false,
        }
    }

    /// Where an operation of [`Self::is_looked_at_there`] is translated.
    pub(crate) fn reach_of_operation(&mut self, o: &Operation, s: &Rc<Tree>) -> Result<()> {
        if !self.checks_reach() || self.world.missing.begins(o) || !self.is_looked_at_there(s, o) {
            return Ok(());
        }
        let mut steps = Vec::new();
        self.reached_steps(o, true, &mut steps);
        drop_addressed(&mut steps, 0, cobaltite_ir::unknown::addressed(o).as_slice());
        self.write_looks(&steps, Question::Within)
    }

    /// Where the turn of these operands comes, in this order.
    pub(crate) fn reach_of_operands<'p>(&mut self, operands: impl IntoIterator<Item = &'p Operand>) -> Result<()> {
        let mut steps = Vec::new();
        operands.into_iter().for_each(|o| crate::missing::all_found(|out| crate::data::operand(o, out), &mut steps));
        self.look_there(&steps)
    }

    /// The same for places.
    pub(crate) fn reach_of_places<'p>(&mut self, places: impl IntoIterator<Item = &'p Place>) -> Result<()> {
        let mut steps = Vec::new();
        places.into_iter().for_each(|p| found(p, &mut steps));
        self.look_there(&steps)
    }

    /// For an expression in the head of a loop, and then the item which gets it: something which is true.
    pub(crate) fn reach_of_loop(&mut self, value: &Expression, to: &Place) -> Result<Option<String>> {
        if !self.checks_reach() {
            return Ok(None);
        }
        let mut steps = Vec::new();
        crate::missing::evaluated(value, true, &mut steps);
        found(to, &mut steps);
        self.looks_as_condition(&steps)
    }

    /// For one comparison or test of a condition, where it is evaluated.
    pub(crate) fn reach_condition(&mut self, c: &Condition) -> Result<Option<String>> {
        // The method of a condition name (`relative`) is in the class of its group; who calls it has the check.
        if !self.checks_reach() || self.relative || matches!(c, Condition::And(..) | Condition::Or(..) | Condition::Not(_) | Condition::Observed { .. }) {
            return Ok(None);
        }
        let mut steps = crate::missing::condition_steps(c);
        let mut addressed = Vec::new();
        crate::data::addressed(c, &mut addressed);
        drop_addressed(&mut steps, 0, &addressed);
        self.looks_as_condition(&steps)
    }

    /// The same for a condition which is written as a whole: of the comparison which comes first, as all are of one item.
    pub(crate) fn reach_first(&mut self, c: &Condition) -> Result<Option<String>> {
        match c {
            Condition::And(a, _) | Condition::Or(a, _) | Condition::Not(a) => self.reach_first(a),
            Condition::Observed { inner, .. } => self.reach_first(inner),
            _ => self.reach_condition(c),
        }
    }

    /// Before a statement: the parameters which it gets to in any case, but which Java need not read there, as those of a computation
    /// which it does not begin if the divisor is zero. If one is not there, what the statement evaluates before it comes first.
    pub(crate) fn there_before(&mut self, looks: &Looks<'_>) -> Result<()> {
        let mut steps = Vec::new();
        let mut is_needed = false;
        for o in looks.operations.iter().copied() {
            if !self.is_at_operation && !self.world.missing.is_first(o) {
                continue;
            }
            let from = steps.len();
            self.reached_steps(o, false, &mut steps);
            let mut uses = steps[from..].iter().filter_map(|s| if let Step::Uses(p) = s { Some(*p) } else { None });
            is_needed |= !crate::missing::is_always_used(o) && uses.any(|p| !self.areas_in_place(p).is_empty());
        }
        if is_needed { self.write_looks(&steps, Question::There) } else { Ok(()) }
    }

    /// The steps of an operation to places which it gets to, without the receivers which have a turn, and up to what ends the run before; only
    /// up to what need not go on, as a division, unless `goes_on`.
    fn reached_steps<'p>(&self, o: &'p Operation, goes_on: bool, out: &mut Vec<Step<'p>>) {
        let first = self.first_of(o);
        match o {
            Operation::Compute { value, stores, .. } => {
                let is_sure = |e: &'p Expression, out: &mut Vec<Step<'p>>| crate::missing::evaluated(e, goes_on, out) && (goes_on || crate::missing::has_few_digits(e));
                if !is_sure(value, out) {
                    return;
                }
                for s in stores.iter().take(first.receivers) {
                    let from = out.len();
                    let goes_there = s.with.as_ref().is_none_or(|e| is_sure(e, out));
                    // What it divides by can be the value which is computed for all: that has no variable yet.
                    out[from..].iter_mut().filter(|s| matches!(s, Step::NotZero(Expression::Value(_)))).for_each(|s| *s = Step::NotZero(value));
                    if !goes_there {
                        break;
                    }
                    found(&s.to, out);
                }
            }
            Operation::Divide { dividend, divisor, quotient, remainder, .. } => {
                if crate::missing::evaluated(dividend, goes_on, out) && crate::missing::evaluated(divisor, goes_on, out) && goes_on {
                    out.push(Step::NotZero(divisor));
                    found(&quotient.to, out);
                    if first.receivers > 1 {
                        found(remainder, out);
                    }
                }
            }
            Operation::Move { from, to } => {
                if first.sent {
                    crate::missing::all_found(|out| crate::data::operand(from, out), out);
                }
                to.iter().take(first.receivers).for_each(|t| crate::missing::moved(from, t, out));
            }
            o if crate::missing::is_always_used(o) => crate::missing::operation_steps(o, first, out),
            // No page tells their order: only where the places are.
            o if goes_on => only_found(|out| crate::data::operation_places(o, out), out),
            _ => {}
        }
    }
}

/// The places which `list` gives, without what is evaluated for them.
fn only_found<'p>(list: impl FnOnce(&mut Vec<&'p Place>), out: &mut Vec<Step<'p>>) {
    let mut places = Vec::new();
    list(&mut places);
    out.extend(places.into_iter().filter(|p| matches!(p.area, Area::Parameter(_))).map(Step::Found));
}

/// ADDRESS OF an item looks at none of its bytes.
fn drop_addressed(steps: &mut Vec<Step>, from: usize, addressed: &[&Place]) {
    let mut n = 0;
    steps.retain(|s| {
        n += 1;
        !matches!(s, Step::Uses(p) | Step::Found(p) if n > from && addressed.iter().any(|a| std::ptr::eq(*a, *p)))
    });
}
