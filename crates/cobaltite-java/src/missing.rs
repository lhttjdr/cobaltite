//! A CALL with fewer arguments than the program which it calls has parameters.
//!
//! The program runs, and the run ends where it uses a parameter without an argument (`missing_parameter` of cobaltite-runtime), as in
//! the interpreter. Who calls it sets a field of its class to the number of arguments, and the program checks that field: before
//! the statement which uses the parameter, or for a condition where the condition is evaluated, so that AND and OR leave out what
//! the interpreter leaves out too. Only programs which some CALL gives fewer arguments have the field and the checks.
//!
//! A check before a statement is right only if the statement always gets to the parameter. Where it need not (as in the phrase INTO of
//! a READ, which is not done at the end of the file) or where Java does not look (as in the programs in it), the CALL is refused:
//! [`Translator::cannot_miss`].
//!
//! The first program of a run is called by nobody: it has the parameters which the description of the input gives, and without one none.
//! `main` sets the field to their number. As nothing can be refused there, each of them is also a `Cobol.Area` which ends the run where
//! its bytes are read or written, in that program and in those in it. What is left are the places where Java does not read what the
//! statement gets to (`reach.rs`), and those where it would before it is known whether the statement gets there
//! ([`Translator::area_which_can_miss`]).

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_ir as ir;
use cobaltite_runtime::Kind;
use cobaltite_ir::{Address, Area, Condition, End, Expression, Given, Operand, Operation, Operator, Place, TextCall, TextFunction};

use crate::calls::World;
use crate::encoded::quoted_text;
use crate::held::Looks;
use crate::looks::{can_be_nowhere, Check, First};
use crate::nest::Program;
use crate::syntax::{all_named, position, Result};
use crate::{key, Translator};

/// The statements which evaluate all that is in them before anything can end them, but for what [`is_always_used`] leaves out.
const STATEMENTS: [&str; 13] = [
    "moveStatement", "setStatement", "displayStatement", "exhibitStatement", "initializeStatement", "addStatement", "subtractStatement", "multiplyStatement",
    "divideStatement", "computeStatement", "goToStatement", "inspectStatement", "acceptStatement",
];

/// What is known of the CALLs with fewer arguments, and of the start of the run.
#[derive(Default)]
pub(crate) struct Missing {
    /// For each program the least number of arguments which a CALL gives it, if that is less than its parameters.
    fewest: Vec<Option<usize>>,
    /// The numbers of the parameters of those which are used where no check can be.
    unchecked: Vec<HashSet<usize>>,
    /// The operations and ends of the first block of each of [`STATEMENTS`] and of each CALL, by where they are in memory: control gets
    /// to them with the statement.
    first: HashSet<usize>,
    /// The same for each statement of the first program of the run.
    begins: HashSet<usize>,
}

/// Which operation or end it is.
fn identity<T>(of: &T) -> usize {
    std::ptr::from_ref(of) as usize
}

impl Missing {
    pub fn of(world: &World) -> Missing {
        let count = world.all.len();
        let mut out = Missing { fewest: vec![None; count], unchecked: vec![HashSet::new(); count], first: HashSet::new(), begins: HashSet::new() };
        for (caller, (_, lowered)) in world.all.iter().enumerate() {
            for b in &lowered.blocks {
                let End::Call { program, arguments, .. } = &b.end else { continue };
                let called = world.programs_called(caller, program).into_iter().map(|id| (id, arguments.len()));
                // [MF] A CALL of an entry point gives the parameters of the header nothing.
                let entered = (0..count).filter(|&id| !world.all[id].1.entries.is_empty()).map(|id| (id, 0));
                for (id, given) in called.chain(entered) {
                    if given < world.all[id].1.parameters.len() {
                        out.fewest[id] = Some(out.fewest[id].map_or(given, |n| n.min(given)));
                    }
                }
            }
        }
        // Nobody calls the program with which the run starts.
        if count > 0 && world.starts(0) && !world.all[0].1.parameters.is_empty() {
            out.fewest[0] = Some(0);
        }
        for id in (0..count).filter(|&id| out.fewest[id].is_some()) {
            out.unchecked[id] = unchecked(world, id, &mut out.first, &mut out.begins);
        }
        out
    }

    /// Whether control gets to an operation with its statement, unless one before it ends the run.
    pub(crate) fn begins(&self, o: &Operation) -> bool {
        self.begins.contains(&identity(o))
    }

    /// The same for one of [`STATEMENTS`].
    pub(crate) fn is_first(&self, o: &Operation) -> bool {
        self.first.contains(&identity(o))
    }
}

/// The parameters of a program which are used where the check of [`Translator::given_before`] or of a condition is not.
fn unchecked(world: &World, id: usize, reached: &mut HashSet<usize>, begins: &mut HashSet<usize>) -> HashSet<usize> {
    let (program, lowered): (&Program, &ir::Program) = world.all[id];
    let mut out = HashSet::new();
    // By its text, as not all operations have a list of their places.
    let mut find = |text: String, area: &dyn Fn(usize) -> String| out.extend((0..lowered.parameters.len()).filter(|&n| text.contains(&area(n))));
    let own = |n: usize| format!("{:?}", Area::Parameter(n));

    let statements: HashSet<_> = all_named(&program.node, &STATEMENTS).iter().map(|s| key(&position(s))).collect();
    // The first block of each statement: control need not get to the others.
    let mut first = HashMap::new();
    for (i, b) in lowered.blocks.iter().enumerate() {
        b.operations.iter().for_each(|(_, p)| _ = first.entry(key(p)).or_insert(i));
        first.entry(key(&b.end_position)).or_insert(i);
    }
    // EXIT PROGRAM GIVING goes on in the program which runs first, and evaluates nothing (`Translator::goes_on`).
    let goes_on = |s: &Rc<Tree>| world.starts(id) && !program.settings_at(s).exit_program_goes_back && s.has_child("returningPhrase");
    let passed_over: HashSet<_> = all_named(&program.node, &["exitStatement"]).iter().filter(|s| goes_on(s)).map(|s| key(&position(s))).collect();
    // [MF] The CALL of a routine looks for all of its arguments itself (`Translator::looks_of_routine`).
    let routines: HashSet<_> = lowered.blocks.iter().filter(|b| world.calls_routine(id, &b.end)).map(|b| key(&b.end_position)).collect();
    let mut in_blocks: Vec<&Place> = Vec::new();
    for (i, b) in lowered.blocks.iter().enumerate() {
        let is_checked = |at: crate::At| statements.contains(&at) && first[&at] == i;
        for (o, p) in &b.operations {
            crate::data::operation_places(o, &mut in_blocks);
            if id == 0 && first[&key(p)] == i {
                begins.insert(identity(o));
            }
            if is_checked(key(p)) {
                reached.insert(identity(o));
            }
            let is_of_routine = routines.contains(&key(p)) && is_copy_for_call(o);
            if !(is_always_used(o) && is_checked(key(p)) || passed_over.contains(&key(p)) || is_of_routine) {
                find(format!("{o:?}"), &own);
            }
        }
        crate::data::end_places(&b.end, &mut in_blocks);
        // A CALL looks for its arguments only if there is such a program.
        let calls = |e: &End| matches!(e, End::Call { program: called @ Operand::Text(_), .. } if first.get(&key(&b.end_position)) == Some(&i) && !world.programs_called(id, called).is_empty());
        if is_checked(key(&b.end_position)) || calls(&b.end) {
            reached.insert(identity(&b.end));
        }
        match &b.end {
            // Where the condition is evaluated.
            End::Branch { .. } => {}
            End::Switch { .. } if is_checked(key(&b.end_position)) => {}
            _ if passed_over.contains(&key(&b.end_position)) => {}
            end if world.calls_routine(id, end) => {}
            // All arguments are looked for before anything of the CALL is done. By the rules of Micro Focus and GnuCOBOL the program
            // which is called finds its parameter omitted instead (HRLHLHPDF60L).
            e @ End::Call { .. } if lowered.parameter_items.is_empty() && calls(e) => {}
            end => find(format!("{end:?}"), &own),
        }
    }
    // Files, cursors and the like.
    let in_blocks: HashSet<*const Place> = in_blocks.into_iter().map(std::ptr::from_ref).collect();
    for p in crate::data::places(lowered).into_iter().filter(|p| !in_blocks.contains(&std::ptr::from_ref(*p))) {
        find(format!("{:?}", p.area), &own);
    }
    // The programs in it, which use its parameters as those of one around them.
    for j in (0..world.all.len()).filter(|&j| j != id && world.is_in(j, id)) {
        let up = std::iter::successors(Some(j), |&i| world.parents[i]).take_while(|&i| i != id).count();
        let outer = |n: usize| format!("{:?}", Area::OuterParameter(up, n));
        let inner = world.all[j].1;
        for b in &inner.blocks {
            b.operations.iter().for_each(|(o, _)| find(format!("{o:?}"), &outer));
            find(format!("{:?}", b.end), &outer);
        }
        for p in crate::data::places(inner) {
            find(format!("{:?}", p.area), &outer);
        }
    }
    // [MF] One which is not in the LINKAGE SECTION is used once, where the program starts, and the CALL looks for it (`call_one`),
    // or `main` does.
    out.retain(|&n| !crate::sharing::is_copied(lowered, n));
    out
}

/// Whether an operation gets to all its places, or ends the run. A computation which can fail need not: with ON SIZE ERROR, or where a
/// division by zero leaves the result as it is, the rest of it is not done.
pub(crate) fn is_always_used(o: &Operation) -> bool {
    match o {
        Operation::Move { .. }
        | Operation::Display { .. }
        | Operation::Fill { .. }
        | Operation::Accept { .. }
        | Operation::Tally { .. }
        | Operation::Replace { .. }
        | Operation::Convert { .. }
        | Operation::Point { .. }
        | Operation::PointBy { .. }
        | Operation::SetObject { .. }
        | Operation::SetClass { .. } => true,
        Operation::Compute { value, stores, checked, .. } => {
            let mut all = std::iter::once(value).chain(stores.iter().filter_map(|s| s.with.as_ref()));
            all.all(|e| can_only_fail_in_size(e) && (!checked || !matches!(e, Expression::Binary { .. })))
        }
        _ => false,
    }
}

/// Whether an expression has neither a division, a power nor a function.
fn can_only_fail_in_size(e: &Expression) -> bool {
    match e {
        Expression::Number(_) | Expression::Float(_) | Expression::Item(_) | Expression::Value(_) => true,
        Expression::Negate(e) => can_only_fail_in_size(e) && !matches!(**e, Expression::Binary { .. }),
        Expression::Binary { operator, left, right, .. } => {
            matches!(operator, Operator::Add | Operator::Subtract | Operator::Multiply) && can_only_fail_in_size(left) && can_only_fail_in_size(right)
        }
        Expression::Function(_) => false,
    }
}

/// Adds the steps of an expression in the order in which they are evaluated. After a division by zero, a power or a function it need not
/// go on, as with ON SIZE ERROR: the steps end there, unless `goes_on`, where they tell what the rest of a division depends on. Whether
/// control gets to what is after the expression.
pub(crate) fn evaluated<'p>(e: &'p Expression, goes_on: bool, out: &mut Vec<Step<'p>>) -> bool {
    match e {
        Expression::Number(_) | Expression::Float(_) | Expression::Value(_) => true,
        Expression::Item(p) => {
            found(p, out);
            if matches!(&*p.kind, Kind::Number(_)) {
                out.push(Step::Read(p));
            }
            true
        }
        Expression::Negate(e) => evaluated(e, goes_on, out),
        Expression::Binary { operator, left, right, .. } => {
            if !(evaluated(left, goes_on, out) && evaluated(right, goes_on, out)) {
                return false;
            }
            if goes_on && matches!(operator, Operator::Divide) && !crate::statements::is_not_zero(right) {
                out.push(Step::NotZero(right));
            }
            goes_on || matches!(operator, Operator::Add | Operator::Subtract | Operator::Multiply)
        }
        Expression::Function(_) => {
            if goes_on {
                all_found(|out| crate::data::expression(e, out), out);
            }
            goes_on
        }
    }
}

/// Whether the items of an expression have so few digits that no sum or product of them is too large to go on.
pub(crate) fn has_few_digits(e: &Expression) -> bool {
    let mut places = Vec::new();
    crate::data::expression(e, &mut places);
    let digits = places.iter().map(|p| match &*p.kind {
        Kind::Number(n) => n.digits as usize + n.scale.unsigned_abs() as usize,
        _ => 100,
    });
    digits.sum::<usize>() <= 30
}

/// Whether an operation makes the copy of an argument BY CONTENT or BY VALUE, before its CALL.
pub(crate) fn is_copy_for_call(o: &Operation) -> bool {
    matches!(o, Operation::Move { to, .. } | Operation::Point { to, .. } if to.iter().all(|t| t.item.is_none()))
}

/// Whether a function gives characters whatever those of its arguments are, so that only finding these can end the run.
fn takes_any_characters(f: &TextCall) -> bool {
    let is_listed = matches!(f.function, TextFunction::Trim { .. } | TextFunction::UpperCase | TextFunction::LowerCase | TextFunction::Reverse);
    is_listed && f.numbers.is_empty() && f.part.is_none()
}

impl<'a> Translator<'a> {
    /// What of these is looked at before the statement: not the CALL of a routine by a literal, nor the copies made for it, as
    /// [`Translator::looks_of_routine`] asks at the CALL, in the order of the interpreter. For [`Translator::given_before`],
    /// [`Translator::reach_before`], [`Translator::unbounded_before`] and [`Translator::unknown_before`].
    pub(crate) fn without_routine(&self, looks: &Looks<'a>) -> Looks<'a> {
        let (mut operations, mut ends) = (looks.operations.clone(), looks.ends.clone());
        if ends.iter().any(|e| self.world.calls_routine(self.id, e)) {
            operations.retain(|o| !is_copy_for_call(o));
            ends.retain(|e| !self.world.calls_routine(self.id, e));
        }
        Looks { operations, ends }
    }
}

impl Translator<'_> {
    /// The area of the parameter which a place is in, if that is one of the first program of the run, which can be called without it.
    pub(crate) fn area_which_can_miss(&self, p: &Place) -> Option<String> {
        let (owner, n) = match p.area {
            Area::Parameter(n) => (self.id, n),
            Area::Based(b) => (self.id, self.ir.based[b].parameter?),
            Area::OuterParameter(_, n) => (self.world.owner(self.id, p.area), n),
            _ => return None,
        };
        if owner != 0 || !self.world.starts(0) {
            return None;
        }
        if self.id == 0 {
            return self.area_of_parameter(n);
        }
        let parameter = self.interfaces[0].parameters.get(n).filter(|p| p.is_area)?;
        parameter.name.as_ref().map(|f| format!("{}.this.{f}", self.world.classes[0]))
    }

    /// The area of a parameter of this program.
    pub(crate) fn area_of_parameter(&self, n: usize) -> Option<String> {
        let item = crate::sharing::parameter_of(self.program, self.ir, n)?;
        self.fields.areas.field_name(item).map(str::to_string)
    }

    /// The areas of the parameters which can be missing among these places, each once.
    pub(crate) fn areas_which_can_miss(&self, places: &[&Place]) -> Vec<String> {
        let mut out = Vec::new();
        for area in places.iter().filter_map(|p| self.area_which_can_miss(p)) {
            if !out.contains(&area) {
                out.push(area);
            }
        }
        out
    }

    /// The same for all places in a place, itself included.
    pub(crate) fn areas_in_place(&self, p: &Place) -> Vec<String> {
        let mut places = Vec::new();
        crate::data::place(p, &mut places);
        self.areas_which_can_miss(&places)
    }

    /// The same for an operand.
    pub(crate) fn areas_in_operand(&self, o: &Operand) -> Vec<String> {
        let mut places = Vec::new();
        crate::data::operand(o, &mut places);
        self.areas_which_can_miss(&places)
    }

    /// Whether finding a place can end the run: there need not be such a place, or it needs a parameter which can be missing. STRING and
    /// UNSTRING ask for such a one only when they come to it (design/string-subscripts.md, "An operand which is not there").
    pub(crate) fn place_can_fail(&self, p: &Place) -> bool {
        can_be_nowhere(p) || !self.areas_in_place(p).is_empty()
    }

    /// The same for an operand. A function can end the run by the value of an argument too, as CHAR of 0. The characters of a number which
    /// are no digits do not: these statements take them as they are.
    pub(crate) fn can_fail(&self, o: &Operand) -> bool {
        match o {
            Operand::Item(p) => self.place_can_fail(p),
            Operand::Function(f) => !takes_any_characters(f) || f.arguments.iter().any(|a| match a {
                Given::One(o) => self.can_fail(o),
                Given::Every(_) => true,
            }),
            Operand::Text(_) | Operand::National(_) | Operand::Number(..) | Operand::Figurative(_) => false,
        }
    }

    /// The condition which is true if all of these areas have bytes.
    pub(crate) fn have_bytes(areas: &[String]) -> String {
        areas.iter().map(|a| format!("Cobol.hasBytes({a})")).collect::<Vec<_>>().join(" && ")
    }

    /// The condition which is true if a program which some CALL gives fewer arguments was called without one that this place, or what tells
    /// where it is, belongs to. That of the first program is an area which says so itself.
    pub(crate) fn arguments_missing(&self, p: &Place) -> Option<String> {
        // The method of a condition name is in the class of its group; who calls it has the check.
        let fewest = self.world.missing.fewest[self.id].filter(|_| self.id != 0 && !self.relative)?;
        let field = self.arguments_given.as_ref()?;
        let mut places = Vec::new();
        crate::data::place(p, &mut places);
        let last = places.iter().filter_map(|p| if let Area::Parameter(n) = p.area { Some(n) } else { None }).max()?;
        (last >= fewest && last < self.ir.parameters.len()).then(|| format!("{field} < {}", last + 1))
    }

    /// Whether a statement gets to all places of this operation: [`Translator::given_before`] has checked them.
    pub(crate) fn is_checked_before(&self, o: &Operation) -> bool {
        is_always_used(o) && (self.is_at_operation || self.world.missing.first.contains(&identity(o)))
    }

    /// The same for the end of a block.
    pub(crate) fn is_end_checked_before(&self, e: &End) -> bool {
        self.world.missing.first.contains(&identity(e))
    }

    /// One place which a routine gets: what it uses has an argument, else the run ends.
    pub(crate) fn check_given_place(&mut self, p: &Place) -> Result<()> {
        let mut steps = Vec::new();
        found(p, &mut steps);
        self.check_given_steps(&steps)
    }

    /// The same for an operand which is copied.
    pub(crate) fn check_given_operand(&mut self, o: &Operand) -> Result<()> {
        let mut steps = Vec::new();
        all_found(|out| crate::data::operand(o, out), &mut steps);
        self.check_given_steps(&steps)
    }

    /// The same for an address, which a parameter without an argument has too.
    pub(crate) fn check_given_address(&mut self, a: &Address) -> Result<()> {
        let mut steps = Vec::new();
        address_steps(a, &mut steps);
        self.check_given_steps(&steps)
    }

    fn check_given_steps(&mut self, steps: &[Step]) -> Result<()> {
        for check in self.given_checks(steps)? {
            self.method.line(check.statement());
        }
        Ok(())
    }

    /// Whether some CALL gives this program fewer arguments than it has parameters.
    pub(crate) fn can_miss(&self) -> bool {
        self.world.missing.fewest[self.id].is_some()
    }

    /// Why a program cannot be called with only `count` arguments, if so.
    pub(crate) fn cannot_miss(&self, id: usize, count: usize) -> Option<String> {
        let needed = self.needed(id);
        if count >= needed {
            return None;
        }
        let missing = &self.world.missing;
        let used = (count..needed).find(|n| missing.unchecked[id].contains(n));
        let why = match used {
            Some(n) => format!("{} is used where Java does not find whether control gets to it", self.world.all[id].1.parameters[n]),
            // The field which has the number keeps it.
            None if self.world.calls_back => "the class library can call programs too".to_string(),
            None => {
                // No program gets here otherwise: each CALL ends a block, that of WHENEVER ... DO CALL too, and `Missing::of` finds the
                // programs of all blocks as those who ask here do.
                assert!(missing.fewest[id].is_some_and(|n| n <= count), "internal error: a CALL of {} with {count} arguments which Missing::of did not see", self.world.all[id].1.name);
                return None;
            }
        };
        Some(format!("with {count} of the {needed} items which it uses, as {why}"))
    }

    /// Why the run cannot start with this program without its parameters, if so.
    pub(crate) fn cannot_start_without(&self) -> Option<String> {
        if !self.can_miss() || self.is_called() {
            return None;
        }
        let needed = self.needed(self.id);
        // The field which has the number would keep 0 when the class library calls this program.
        let last = needed.checked_sub(1).filter(|_| self.world.calls_back)?;
        let name = &self.ir.parameters[last];
        Some(format!("not supported in Java: {name}, which the program was called without, is used, and the class library can call programs too"))
    }

    /// The checks that parameters have an argument, in the order in which the interpreter gets to them. What it does before the first use of
    /// one can end the run as well, as a subscript which is 0: the check does it first if the argument is missing, so that Java tells the
    /// same reason.
    pub(crate) fn given_checks(&mut self, steps: &[Step]) -> Result<Vec<Check>> {
        let (Some(field), Some(fewest)) = (self.arguments_given.clone(), self.world.missing.fewest[self.id]) else { return Ok(Vec::new()) };
        let ir = self.ir;
        let is_checked = |p: &Place| matches!(p.area, Area::Parameter(n) if n >= fewest && n < ir.parameters.len());
        // In what is computed as a whole a parameter can be missing too: its parts come before it.
        let mut all = Vec::new();
        steps.iter().for_each(|s| s.in_parts(&is_checked, &mut all));
        let (mut out, mut seen, mut before) = (Vec::new(), HashSet::new(), Vec::new());
        for step in all {
            let Step::Uses(p) = step else {
                before.push(step);
                continue;
            };
            let Area::Parameter(n) = p.area else { continue };
            if is_checked(p) && seen.insert(n) {
                out.push(Check { field: field.clone(), number: n + 1, name: quoted_text(&ir.parameters[n]), before: self.steps_done(&before)?.join(", ") });
            }
        }
        Ok(out)
    }

    /// Expressions which do what these steps do before one of them can end the run, for the arguments of a method.
    pub(crate) fn steps_done(&mut self, steps: &[Step]) -> Result<Vec<String>> {
        let mut out: Vec<String> = Vec::new();
        for step in steps {
            let codes = match step {
                Step::Uses(_) | Step::NotZero(_) => continue,
                Step::Found(p) => {
                    let mut codes = Vec::new();
                    for s in p.subscripts.iter().filter(|s| crate::places::literal(&s.value).is_none()) {
                        codes.push(format!("Objects.checkIndex({}, {})", self.index(&s.value)?, s.max));
                    }
                    if p.part.is_some() || p.cut.is_some() {
                        codes.push(self.text_of(p)?.code);
                    }
                    codes
                }
                Step::Computed(e) => vec![self.number(e)?.code],
                Step::Read(p) => vec![self.number(&Expression::Item((*p).clone()))?.code],
                Step::Shown(o) => vec![self.displayed(o)?],
            };
            for code in codes {
                if !out.contains(&code) {
                    out.push(code);
                }
            }
        }
        Ok(out)
    }

    /// What the interpreter does with the arguments of a CALL before it finds that the one with this number is not as the header has it:
    /// all copies, then the places up to that one.
    pub(crate) fn before_argument(&mut self, copied: &[&Place], arguments: &[ir::Argument], number: usize) -> Result<Vec<String>> {
        let mut steps = Vec::new();
        copied.iter().for_each(|p| found(p, &mut steps));
        arguments.iter().take(number + 1).for_each(|a| found(&a.place, &mut steps));
        // Literals cannot end it.
        steps.retain(|s| !matches!(s, Step::Computed(e) if crate::places::literal(e).is_some()));
        self.steps_done(&steps)
    }

    /// Before a statement: what its operations use has an argument, else the run ends.
    pub(crate) fn given_before(&mut self, looks: &Looks<'_>) -> Result<()> {
        self.arguments_checked = false;
        if self.arguments_given.is_none() {
            return Ok(());
        }
        let mut steps = Vec::new();
        for o in looks.operations.iter().copied().filter(|o| self.is_checked_before(o)) {
            operation_steps(o, self.first_of(o), &mut steps);
        }
        for e in looks.ends.iter().copied() {
            if !self.is_end_checked_before(e) {
                continue;
            }
            self.arguments_checked |= matches!(e, End::Call { .. });
            self.end_steps(e, &mut steps);
        }
        self.check_given_steps(&steps)?;
        self.there_before(looks)
    }

    /// The steps for the end of a block to which control gets with the statement.
    pub(crate) fn end_steps<'p>(&self, e: &'p End, steps: &mut Vec<Step<'p>>) {
        match e {
            // Where its comparisons are evaluated.
            End::Branch { .. } => {}
            End::Switch { on, .. } => steps.push(Step::Computed(on)),
            // Those after an argument which does not fit are not looked at.
            End::Call { program: called @ Operand::Text(_), arguments, returning, .. } => {
                let to = self.world.programs_called(self.id, called).into_iter().next();
                match to.and_then(|id| self.not_passed(id, arguments, returning.as_ref())) {
                    Some((n, _)) => arguments.iter().take(n + 1).for_each(|a| found(&a.place, steps)),
                    None => all_found(|out| crate::data::end_places(e, out), steps),
                }
            }
            _ => all_found(|out| crate::data::end_places(e, out), steps),
        }
    }

    /// The same for one comparison or test of a condition, for [`Check::condition`].
    pub(crate) fn given_condition(&mut self, c: &Condition) -> Result<Vec<Check>> {
        // The method of a condition name (`relative`) is in the class of its group; who calls it has the check.
        if self.arguments_given.is_none() || self.relative || matches!(c, Condition::And(..) | Condition::Or(..) | Condition::Not(_) | Condition::Observed { .. }) {
            return Ok(Vec::new());
        }
        self.given_checks(&condition_steps(c))
    }

    /// The same for a condition which is written as a whole, as that of a condition name or a `switch`: of the comparison which comes first,
    /// as all are of one item.
    pub(crate) fn given_first(&mut self, c: &Condition) -> Result<Vec<Check>> {
        match c {
            Condition::And(a, _) | Condition::Or(a, _) | Condition::Not(a) => self.given_first(a),
            Condition::Observed { inner, .. } => self.given_first(inner),
            _ => self.given_condition(c),
        }
    }
}

/// What the interpreter does in a statement or a comparison, as far as it can end the run.
#[derive(Clone, Copy)]
pub(crate) enum Step<'p> {
    /// Looks for the area of a place, which a parameter without an argument has not. Its subscripts come after it.
    Uses(&'p Place),
    /// Has found a place: its subscripts and its part are right.
    Found(&'p Place),
    /// Computes a value: the items in it have valid numbers.
    Computed(&'p Expression),
    /// Reads the number in an item.
    Read(&'p Place),
    /// Shows something.
    Shown(&'p Operand),
    /// Goes on only if this is not zero.
    NotZero(&'p Expression),
}

impl<'p> Step<'p> {
    /// Whether a number which the program keeps for itself is in it, for which Java has another variable or none.
    pub(crate) fn uses_own_number(self) -> bool {
        let mut places = Vec::new();
        match self {
            Step::Uses(p) | Step::Found(p) | Step::Read(p) => crate::data::place(p, &mut places),
            Step::Computed(e) | Step::NotZero(e) => crate::data::expression(e, &mut places),
            Step::Shown(o) => crate::data::operand(o, &mut places),
        }
        places.into_iter().any(crate::unknown::is_own_number)
    }

    /// Before a computation which uses such a parameter come its parts, in their order. One of literals cannot end the run.
    pub(crate) fn in_parts(self, is_checked: &dyn Fn(&Place) -> bool, out: &mut Vec<Step<'p>>) {
        if let Step::Computed(e) = self {
            let mut places = Vec::new();
            crate::data::expression(e, &mut places);
            if places.iter().any(|p| is_checked(p)) {
                let mut inner = Vec::new();
                match e {
                    Expression::Binary { left, right, .. } => inner.extend([Step::Computed(left), Step::Computed(right)]),
                    Expression::Negate(e) => inner.push(Step::Computed(e)),
                    _ => all_found(|out| crate::data::expression(e, out), &mut inner),
                }
                inner.into_iter().for_each(|s| s.in_parts(is_checked, out));
            }
            if places.is_empty() || has_value(e) {
                return;
            }
        }
        out.push(self);
    }
}

/// Whether the value which an arithmetic statement computed before is in it: before the statement there is none yet.
fn has_value(e: &Expression) -> bool {
    match e {
        Expression::Value(_) => true,
        Expression::Negate(e) => has_value(e),
        Expression::Binary { left, right, .. } => has_value(left) || has_value(right),
        _ => false,
    }
}

pub(crate) fn found<'p>(p: &'p Place, out: &mut Vec<Step<'p>>) {
    out.push(Step::Uses(p));
    out.extend(p.subscripts.iter().map(|s| Step::Computed(&s.value)));
    out.extend(p.cut.iter().map(|c| Step::Computed(&c.count)));
    if let Some(part) = &p.part {
        out.push(Step::Computed(&part.start));
        out.extend(part.length.iter().map(Step::Computed));
    }
    out.push(Step::Found(p));
}

/// The steps for the places which `list` gives in their order, each followed by those in it.
pub(crate) fn all_found<'p>(list: impl FnOnce(&mut Vec<&'p Place>), out: &mut Vec<Step<'p>>) {
    let mut places = Vec::new();
    list(&mut places);
    let mut rest = &places[..];
    while let Some(p) = rest.first() {
        found(p, out);
        let mut inner = Vec::new();
        crate::data::place(p, &mut inner);
        rest = &rest[inner.len()..];
    }
}

/// The steps for an address. That of a parameter without an argument is null: what is used are its subscripts and its part.
fn address_steps<'p>(a: &'p Address, out: &mut Vec<Step<'p>>) {
    match a {
        Address::Of(p) => {
            let mut steps = Vec::new();
            found(p, &mut steps);
            // To look at its part would read it.
            let is_whole = p.part.is_none() && p.cut.is_none();
            out.extend(steps.into_iter().filter(|s| !matches!(s, Step::Uses(_)) && (is_whole || !matches!(s, Step::Found(_)))));
        }
        _ => all_found(|out| crate::data::address(a, out), out),
    }
}

/// The steps of one comparison or test of a condition.
pub(crate) fn condition_steps(c: &Condition) -> Vec<Step<'_>> {
    let mut steps = Vec::new();
    match c {
        Condition::Numbers(a, _, b) => steps.extend([Step::Computed(a), Step::Computed(b)]),
        Condition::Addresses(a, _, b) => [a, b].into_iter().for_each(|a| address_steps(a, &mut steps)),
        _ => all_found(|out| crate::data::condition(c, out), &mut steps),
    }
    steps
}

/// The steps for a receiver of a MOVE.
pub(crate) fn moved<'p>(from: &'p Operand, to: &'p Place, out: &mut Vec<Step<'p>>) {
    found(to, out);
    // A number is read when it is stored.
    if let (Operand::Item(p), Kind::Number(_) | Kind::Edited(_)) = (from, &*to.kind) {
        if matches!(&*p.kind, Kind::Number(_)) {
            out.push(Step::Read(p));
        }
    }
}

/// The steps of an operation up to its receivers with a turn, in the order of `Machine::operation` of the interpreter.
pub(crate) fn operation_steps<'p>(o: &'p Operation, first: First, out: &mut Vec<Step<'p>>) {
    match o {
        Operation::Move { from, to } => {
            if first.sent {
                all_found(|out| crate::data::operand(from, out), out);
            }
            to.iter().take(first.receivers).for_each(|t| moved(from, t, out));
        }
        Operation::Compute { value, stores, .. } => {
            out.push(Step::Computed(value));
            for s in stores.iter().take(first.receivers) {
                out.extend(s.with.iter().map(Step::Computed));
                found(&s.to, out);
            }
        }
        Operation::Display { items, .. } => {
            for i in items {
                all_found(|out| crate::data::operand(i, out), out);
                if matches!(i, Operand::Item(_)) {
                    out.push(Step::Shown(i));
                }
            }
        }
        Operation::Point { to, at } => {
            address_steps(at, out);
            to.iter().take(first.receivers).for_each(|t| found(t, out));
        }
        _ => all_found(|out| crate::data::operation_places(o, out), out),
    }
}
