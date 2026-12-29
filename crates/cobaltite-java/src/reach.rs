//! Where a statement gets to the parameters of the first program of a run.
//!
//! The description of the input can give that program a parameter with fewer bytes than its record has (`parm`, a record which a
//! REDEFINES passes), or not at all. The interpreter ends the run where it finds a place which goes beyond the bytes (`range_at`), or
//! a parameter which is not there. A Java program looks at a place itself only where it reads or writes it, and then only at the
//! whole record, so each place is looked at here: before the statement, if control gets there in any case, else where its operand is
//! evaluated: in the comparison of a condition, at the turn of an item of STRING or of a receiver of UNSTRING, after the test of a
//! divisor, at the MOVE of INTO, at the turn of a receiver whose subscript the statement changes. What the statement evaluates before
//! the place can end the run as well, as a subscript which is 0: that comes first.

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_ir::{Area, Condition, End, Expression, Operand, Operation, Place};
use cobaltite_runtime::Kind;

use crate::encoded::quoted_text;
use crate::missing::{found, Step};
use crate::syntax::{position, Result};
use crate::{key, Translator};

/// What is looked for.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Look {
    /// Whether a parameter is there.
    There,
    /// Whether a place is in the bytes which were given.
    Within,
}

/// Something which is true or ends the run, or with which the rest is not done.
enum Code {
    Done(String),
    /// Only if this holds the statement goes on.
    If(String),
}

/// What a statement does up to the last place which is looked for.
#[derive(Default)]
struct Looks {
    codes: Vec<Code>,
    /// The areas of the parameters which are looked at.
    areas: Vec<String>,
    /// Nothing else is evaluated, and no place depends on an item.
    is_plain: bool,
}

impl Looks {
    /// An expression which is true, or ends the run.
    fn chain(&self) -> String {
        let mut out: Vec<String> = Vec::new();
        let mut done: Vec<&str> = Vec::new();
        let close = |done: &mut Vec<&str>, out: &mut Vec<String>| {
            if let [one] = done[..] {
                // Each of these methods gives true; a value does not.
                out.push(if is_look(one) { one.to_string() } else { format!("Cobol.inOrder({one})") });
            } else if !done.is_empty() {
                out.push(format!("Cobol.inOrder({})", done.join(", ")));
            }
            done.clear();
        };
        for c in &self.codes {
            match c {
                Code::Done(code) => done.push(code),
                Code::If(test) => {
                    close(&mut done, &mut out);
                    out.push(test.clone());
                }
            }
        }
        close(&mut done, &mut out);
        out.join(" && ")
    }

    fn has_test(&self) -> bool {
        self.codes.iter().any(|c| matches!(c, Code::If(_)))
    }
}

fn is_look(code: &str) -> bool {
    code.starts_with("Cobol.reach(") || code.starts_with("Cobol.there(")
}

/// Whether a place is the same whatever the items have.
pub(crate) fn is_fixed(p: &Place) -> bool {
    let is_literal = |e: &Expression| crate::places::literal(e).is_some();
    p.cut.is_none() && p.subscripts.iter().all(|s| is_literal(&s.value)) && p.part.iter().all(|part| is_literal(&part.start) && part.length.as_ref().is_none_or(is_literal))
}

fn has_function(e: &Expression) -> bool {
    match e {
        Expression::Function(_) => true,
        Expression::Negate(e) => has_function(e),
        Expression::Binary { left, right, .. } => has_function(left) || has_function(right),
        _ => false,
    }
}

fn is_number(p: &Place) -> bool {
    matches!(&*p.kind, Kind::Number(_))
}

impl Translator<'_> {
    /// Whether the program can be called with fewer bytes of a parameter than it has: the first program, whose
    /// parameters the description of the input gives.
    pub fn checks_reach(&self) -> bool {
        self.id == 0 && !self.ir.parameters.is_empty()
    }

    /// Whether the place of a receiver depends on what the statement puts into those before it.
    pub(crate) fn is_placed_late(&self, p: &Place, before: &[&Place]) -> bool {
        let mut places = Vec::new();
        crate::data::place(p, &mut places);
        places[1..].iter().any(|x| before.iter().any(|b| self.can_touch(x, b)))
    }

    /// The code which looks whether a place of a parameter is in the bytes which the program was called with.
    fn reached(&mut self, p: &Place) -> Result<Option<String>> {
        // A place without an item of the program is not in its LINKAGE SECTION. One which `slides` is refused for the whole program
        // (`rules.rs`).
        let (Area::Parameter(_), Some(item)) = (p.area, p.item) else { return Ok(None) };
        let name = quoted_text(&p.name);
        let area = match (&p.cut, &p.part) {
            (Some(cut), Some(part)) if !part.can_leave_item => {
                let (from, length, _) = self.part_with_cut(p, part, cut)?;
                let whole = self.area_of(item, &Place { cut: None, part: None, size: self.whole_size(p), ..p.clone() })?;
                format!("{whole}.part({from}, {length})")
            }
            _ => self.area_now(item, p)?,
        };
        // Where it is can depend on another parameter, which is not there.
        let mut places = Vec::new();
        crate::data::place(p, &mut places);
        let needed = self.areas_which_can_miss(&places[1..]);
        let area = if needed.is_empty() { area } else { format!("{} ? {area} : null", Self::have_bytes(&needed)) };
        Ok(Some(format!("Cobol.reach({area}, {name})")))
    }

    /// What these steps do, up to the last place which is looked for.
    fn looks(&mut self, steps: &[Step], look: Look) -> Result<Looks> {
        let mut all = Vec::new();
        {
            let is_asked = |p: &Place| match look {
                Look::There => self.area_which_can_miss(p).is_some(),
                Look::Within => matches!(p.area, Area::Parameter(_)),
            };
            steps.iter().for_each(|s| s.in_parts(&is_asked, &mut all));
        }
        let mut out = Looks { is_plain: true, ..Looks::default() };
        let mut last = 0;
        let mut seen: Vec<String> = Vec::new();
        for step in all {
            let mut asked = None;
            let codes = match step {
                Step::Uses(p) => match self.area_which_can_miss(p).filter(|_| look == Look::There) {
                    Some(area) => {
                        asked = Some(area.clone());
                        vec![format!("Cobol.there({area})")]
                    }
                    None => continue,
                },
                Step::Found(p) if look == Look::Within && matches!(p.area, Area::Parameter(_)) => {
                    let Some(code) = self.reached(p)? else { continue };
                    let Area::Parameter(n) = p.area else { continue };
                    out.is_plain &= is_fixed(p);
                    asked = Some(self.area_of_parameter(n).unwrap_or_default());
                    vec![code]
                }
                Step::NotZero(e) => {
                    out.codes.push(Code::If(self.is_not_zero_now(e)?));
                    // What was done for this is not left out after it.
                    out.is_plain = false;
                    continue;
                }
                // Evaluated twice it could be another one.
                Step::Computed(e) if has_function(e) => continue,
                // Showing characters does not end the run.
                Step::Shown(Operand::Item(p)) if !is_number(p) => continue,
                _ => self.steps_done(&[step])?,
            };
            let mut is_new = false;
            for code in codes {
                if !seen.contains(&code) {
                    seen.push(code.clone());
                    out.codes.push(Code::Done(code));
                    is_new = true;
                }
            }
            if let Some(area) = asked {
                if is_new {
                    last = out.codes.len();
                }
                if !out.areas.contains(&area) {
                    out.areas.push(area);
                }
            }
        }
        out.codes.truncate(last);
        out.is_plain &= out.codes.iter().all(|c| matches!(c, Code::Done(code) if is_look(code)));
        Ok(out)
    }

    /// Writes them as statements. Those which evaluate anything are only done if they are needed: if a parameter is not there, or has not
    /// all its bytes.
    fn write_looks(&mut self, steps: &[Step], look: Look) -> Result<()> {
        // What the codes declare belongs to them.
        let from = self.method.lines.len();
        let looks = self.looks(steps, look)?;
        if looks.codes.is_empty() {
            return Ok(());
        }
        if looks.is_plain {
            for c in &looks.codes {
                if let Code::Done(code) = c {
                    self.method.line(format!("{code};"));
                }
            }
            return Ok(());
        }
        let chain = looks.chain();
        self.method.line(if looks.has_test() { format!("Cobol.done({chain});") } else { format!("{chain};") });
        let areas: Vec<&String> = looks.areas.iter().filter(|a| !a.is_empty()).collect();
        if areas.len() == looks.areas.len() {
            let test = match look {
                Look::There => areas.iter().map(|a| format!("!Cobol.hasBytes({a})")).collect::<Vec<_>>(),
                Look::Within => areas.iter().map(|a| format!("Cobol.isShort({a})")).collect(),
            };
            self.method.wrap(from, &format!("if ({})", test.join(" || ")));
        }
        Ok(())
    }

    /// The same as something which is true, or ends the run.
    fn looks_as_condition(&mut self, steps: &[Step]) -> Result<Option<String>> {
        let looks = self.looks(steps, Look::Within)?;
        if looks.codes.is_empty() {
            return Ok(None);
        }
        let chain = looks.chain();
        if looks.is_plain {
            return Ok(Some(chain));
        }
        let mut whole: Vec<String> = looks.areas.iter().filter(|a| !a.is_empty()).map(|a| format!("Cobol.isShort({a})")).collect();
        if whole.len() < looks.areas.len() {
            whole.clear();
        }
        // What is after a divisor which is zero is not looked at.
        let chain = if looks.has_test() { format!("Cobol.done({chain})") } else { chain };
        Ok(Some(match &whole[..] {
            [] => chain,
            [one] => format!("(!{one} || {chain})"),
            _ => format!("(!({}) || {chain})", whole.join(" || ")),
        }))
    }

    /// Before a statement: the places of parameters which it gets to in any case. The others are looked at where they are evaluated.
    pub(crate) fn reach_before(&mut self, s: &Rc<Tree>) -> Result<()> {
        self.late_reach.clear();
        if !self.checks_reach() {
            return Ok(());
        }
        let operations = self.operations(s);
        let has_several = |o: &&&Operation| match o {
            Operation::Move { to, .. } => to.len() > 1,
            Operation::Compute { stores, .. } => stores.len() > 1,
            Operation::Divide { .. } => true,
            _ => false,
        };
        // Which receiver it is is only known by its number.
        let can_wait = operations.iter().filter(has_several).count() == 1;
        let mut steps: Vec<Step> = Vec::new();
        for &o in &operations {
            // Where they are evaluated (`string`, `unstring`).
            if matches!(o, Operation::String { .. } | Operation::Unstring { .. }) {
                continue;
            }
            if !self.world.missing.begins(o) && self.is_looked_at_there(s, o) {
                continue;
            }
            let from = steps.len();
            let late = self.reached_steps(o, Look::Within, &mut steps);
            drop_addressed(&mut steps, from, cobaltite_ir::unknown::addressed(o).as_slice());
            for (n, p) in late {
                match can_wait {
                    true => self.late_reach.push((n, p.clone())),
                    false => found(p, &mut steps),
                }
            }
        }
        for e in self.ends.get(&key(&position(s))).cloned().unwrap_or_default() {
            match e {
                // Where its comparisons are evaluated.
                End::Branch { .. } => {}
                _ if self.is_end_checked_before(e) => self.end_steps(e, &mut steps),
                // The arguments of a CALL are not looked for if there is no such program.
                End::Call { program: called @ Operand::Text(_), .. } if self.world.programs_called(self.id, called).is_empty() => {}
                _ => only_found(|out| crate::data::end_places(e, out), &mut steps),
            }
        }
        self.write_looks(&steps, Look::Within)
    }

    /// Whether the places of an operation to which control need not get are looked at where it is translated.
    fn is_looked_at_there(&self, s: &Rc<Tree>, o: &Operation) -> bool {
        match s.name().unwrap_or_default() {
            "moveStatement" | "setStatement" => true,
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
        let late = self.reached_steps(o, Look::Within, &mut steps);
        drop_addressed(&mut steps, 0, cobaltite_ir::unknown::addressed(o).as_slice());
        self.late_reach = late.into_iter().map(|(n, p)| (n, p.clone())).collect();
        self.write_looks(&steps, Look::Within)
    }

    /// Where the turn of these comes. The interpreter looks for a parameter before it computes which part of it is meant.
    fn at_turn(&mut self, steps: &[Step]) -> Result<()> {
        if steps.iter().any(|s| matches!(s, Step::Uses(p) if !is_fixed(p) && self.area_which_can_miss(p).is_some())) {
            self.write_looks(steps, Look::There)?;
        }
        if self.checks_reach() { self.write_looks(steps, Look::Within) } else { Ok(()) }
    }

    /// Where the turn of these operands comes, in this order.
    pub(crate) fn reach_of_operands<'p>(&mut self, operands: impl IntoIterator<Item = &'p Operand>) -> Result<()> {
        let mut steps = Vec::new();
        operands.into_iter().for_each(|o| crate::missing::all_found(|out| crate::data::operand(o, out), &mut steps));
        self.at_turn(&steps)
    }

    /// The same for places.
    pub(crate) fn reach_of_places<'p>(&mut self, places: impl IntoIterator<Item = &'p Place>) -> Result<()> {
        let mut steps = Vec::new();
        places.into_iter().for_each(|p| found(p, &mut steps));
        self.at_turn(&steps)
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

    /// Before the receiver `n` of the statement is changed: its place, if that was not looked at before the statement.
    pub(crate) fn reach_late(&mut self, n: usize) -> Result<()> {
        let Some(at) = self.late_reach.iter().position(|(m, _)| *m == n) else { return Ok(()) };
        let (_, p) = self.late_reach.remove(at);
        self.reach_of_places([&p])
    }

    /// Before a statement: the parameters which it gets to in any case, but which Java need not read there, as those of a computation
    /// which it does not begin if the divisor is zero. If one is not there, what the statement evaluates before it comes first.
    pub(crate) fn there_before(&mut self, s: &Rc<Tree>) -> Result<()> {
        let mut steps = Vec::new();
        let mut is_needed = false;
        for o in self.operations(s) {
            if !self.world.missing.is_first(o) {
                continue;
            }
            let from = steps.len();
            self.reached_steps(o, Look::There, &mut steps);
            let mut uses = steps[from..].iter().filter_map(|s| if let Step::Uses(p) = s { Some(*p) } else { None });
            is_needed |= !crate::missing::is_always_used(o) && uses.any(|p| !self.areas_in_place(p).is_empty());
        }
        if is_needed { self.write_looks(&steps, Look::There) } else { Ok(()) }
    }

    /// The steps of an operation to places which it gets to, but for what ends the run before; to look whether a parameter is there, only
    /// up to what need not go on. Also the receivers which come later, with their numbers: their place depends on one before, or on whether
    /// that got its number.
    fn reached_steps<'p>(&self, o: &'p Operation, look: Look, out: &mut Vec<Step<'p>>) -> Vec<(usize, &'p Place)> {
        let mut late = Vec::new();
        self.add_reached_steps(o, look == Look::Within, out, &mut late);
        late.retain(|(_, p): &(usize, &Place)| {
            let mut places = Vec::new();
            crate::data::place(p, &mut places);
            places.iter().any(|p| matches!(p.area, Area::Parameter(_)))
        });
        late
    }

    fn add_reached_steps<'p>(&self, o: &'p Operation, goes_on: bool, out: &mut Vec<Step<'p>>, late: &mut Vec<(usize, &'p Place)>) {
        match o {
            Operation::Compute { value, stores, .. } => {
                let is_sure = |e: &'p Expression, out: &mut Vec<Step<'p>>| crate::missing::evaluated(e, goes_on, out) && (goes_on || crate::missing::has_few_digits(e));
                if !is_sure(value, out) {
                    return;
                }
                for (n, s) in stores.iter().enumerate() {
                    let before: Vec<&Place> = stores[..n].iter().map(|s| &s.to).collect();
                    if self.is_placed_late(&s.to, &before) {
                        late.push((n, &s.to));
                        continue;
                    }
                    if !s.with.as_ref().is_none_or(|e| is_sure(e, out)) {
                        break;
                    }
                    found(&s.to, out);
                }
            }
            Operation::Divide { dividend, divisor, quotient, remainder, .. } => {
                if crate::missing::evaluated(dividend, goes_on, out) && crate::missing::evaluated(divisor, goes_on, out) && goes_on {
                    out.push(Step::NotZero(divisor));
                    found(&quotient.to, out);
                    late.push((1, remainder));
                }
            }
            Operation::Move { from, to } => {
                crate::missing::all_found(|out| crate::data::operand(from, out), out);
                for (n, t) in to.iter().enumerate() {
                    let before: Vec<&Place> = to[..n].iter().collect();
                    if self.is_placed_late(t, &before) {
                        late.push((n, t));
                        continue;
                    }
                    crate::missing::moved(from, t, out);
                }
            }
            o if crate::missing::is_always_used(o) => crate::missing::operation_steps(o, out),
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
