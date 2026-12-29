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
//! The first program of the run is called by nobody: it gets what the description of the input gives (`CobolSql.parameters`), and without
//! one nothing. `main` sets the field, and the programs in the first one look at it too. As no CALL can be refused, a statement which
//! need not get to a parameter that is not there ends the run as not supported (`Cobol.mayBeGiven`).

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_ir as ir;
use cobaltite_ir::{Area, Condition, End, Expression, Operation, Operator, Place};

use crate::calls::World;
use crate::encoded::quoted_text;
use crate::nest::Program;
use crate::syntax::{all_named, position};
use crate::{key, Translator};

/// The statements which evaluate all that is in them before anything can end them, but for what [`is_always_used`] leaves out.
const STATEMENTS: [&str; 12] = [
    "moveStatement", "setStatement", "displayStatement", "initializeStatement", "addStatement", "subtractStatement", "multiplyStatement",
    "divideStatement", "computeStatement", "goToStatement", "inspectStatement", "acceptStatement",
];

/// What is known of the CALLs with fewer arguments.
#[derive(Default)]
pub(crate) struct Missing {
    /// For each program the least number of arguments which a CALL gives it, if that is less than its parameters.
    fewest: Vec<Option<usize>>,
    /// The numbers of the parameters of those which are used where no check can be.
    unchecked: Vec<HashSet<usize>>,
    /// Of the first program and those in it: the operations to which control need not get when their statement is executed.
    later: HashSet<*const Operation>,
}

impl Missing {
    pub fn of(world: &World) -> Missing {
        let count = world.all.len();
        let mut out = Missing { fewest: vec![None; count], unchecked: vec![HashSet::new(); count], later: HashSet::new() };
        if count > 0 && world.starts(0) && !world.all[0].1.parameters.is_empty() {
            out.fewest[0] = Some(0);
            for (_, lowered) in (0..count).filter(|id| world.is_in(*id, 0)).map(|id| world.all[id]) {
                let first = first_blocks(lowered);
                let blocks = lowered.blocks.iter().enumerate();
                out.later.extend(blocks.flat_map(|(i, b)| b.operations.iter().map(move |o| (i, o))).filter(|(i, (_, p))| first[&key(p)] != *i).map(|(_, (o, _))| std::ptr::from_ref(o)));
            }
        }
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
        for id in (0..count).filter(|&id| out.fewest[id].is_some()) {
            out.unchecked[id] = unchecked(world, id);
        }
        out
    }
}

/// The first block of each statement: control need not get to the others.
fn first_blocks(lowered: &ir::Program) -> HashMap<crate::At, usize> {
    let mut first = HashMap::new();
    for (i, b) in lowered.blocks.iter().enumerate() {
        b.operations.iter().for_each(|(_, p)| _ = first.entry(key(p)).or_insert(i));
        first.entry(key(&b.end_position)).or_insert(i);
    }
    first
}

/// The parameters of a program which are used where the check of [`Translator::given_before`] or of a condition is not.
fn unchecked(world: &World, id: usize) -> HashSet<usize> {
    let (program, lowered): (&Program, &ir::Program) = world.all[id];
    let mut out = HashSet::new();
    // By its text, as not all operations have a list of their places.
    let mut find = |text: String, area: &dyn Fn(usize) -> String| out.extend((0..lowered.parameters.len()).filter(|&n| text.contains(&area(n))));
    let own = |n: usize| format!("{:?}", Area::Parameter(n));

    let statements: HashSet<_> = all_named(&program.node, &STATEMENTS).iter().map(|s| key(&position(s))).collect();
    let first = first_blocks(lowered);
    let mut in_blocks: Vec<&Place> = Vec::new();
    for (i, b) in lowered.blocks.iter().enumerate() {
        let is_checked = |at: crate::At| statements.contains(&at) && first[&at] == i;
        for (o, p) in &b.operations {
            crate::data::operation_places(o, &mut in_blocks);
            if !(is_always_used(o) && is_checked(key(p))) {
                find(format!("{o:?}"), &own);
            }
        }
        crate::data::end_places(&b.end, &mut in_blocks);
        match &b.end {
            // Where the condition is evaluated.
            End::Branch { .. } => {}
            End::Switch { .. } if is_checked(key(&b.end_position)) => {}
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
    out
}

/// Whether an operation gets to all its places, or ends the run. A computation which can fail need not: with ON SIZE ERROR, or where a
/// division by zero leaves the result as it is, the rest of it is not done.
fn is_always_used(o: &Operation) -> bool {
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

impl Translator<'_> {
    /// Whether some CALL gives this program fewer arguments than it has parameters, or the description of the input can.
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

    /// Whether the number of arguments is looked at: that of this program, or of the first one, which this one is in.
    fn looks_at_arguments(&self) -> bool {
        self.arguments_given.is_some() || self.world.missing.fewest[0].is_some() && self.world.is_in(self.id, 0)
    }

    /// The checks that the parameters of these places have an argument, in their order: `given` or `mayBeGiven` of `Cobol`.
    fn given_places(&self, places: &[&Place], check: &str) -> Vec<String> {
        let mut out = Vec::new();
        for p in places {
            let (owner, n) = match p.area {
                Area::Parameter(n) => (self.id, n),
                Area::OuterParameter(_, n) if self.world.owner(self.id, p.area) == 0 && self.world.starts(0) => (0, n),
                _ => continue,
            };
            let names = &self.world.all[owner].1.parameters;
            if n >= names.len() || self.world.missing.fewest[owner].is_none_or(|fewest| n < fewest) {
                continue;
            }
            let field = match owner == self.id {
                true => self.arguments_given.clone(),
                false => self.interfaces[owner].arguments_given.as_ref().map(|f| format!("{}.this.{f}", self.world.classes[owner])),
            };
            let Some(field) = field else { continue };
            let check = format!("Cobol.{check}({field}, {}, {})", n + 1, quoted_text(&names[n]));
            if !out.contains(&check) {
                out.push(check);
            }
        }
        out
    }

    /// Before a statement: what its operations use has an argument, else the run ends.
    pub(crate) fn given_before(&mut self, s: &Rc<Tree>) {
        if !self.looks_at_arguments() {
            return;
        }
        let (mut places, mut later): (Vec<&Place>, Vec<&Place>) = (Vec::new(), Vec::new());
        for o in self.operations(s) {
            let is_later = self.world.missing.later.contains(&std::ptr::from_ref(o));
            crate::data::operation_places(o, if is_later { &mut later } else { &mut places });
        }
        for e in self.ends.get(&key(&position(s))).into_iter().flatten() {
            if !matches!(e, End::Branch { .. }) {
                crate::data::end_places(e, &mut places);
            }
        }
        for check in self.given_places(&places, "given").into_iter().chain(self.given_places(&later, "mayBeGiven")) {
            self.method.line(format!("{check};"));
        }
    }

    /// The same for one comparison or test of a condition, as something which is true.
    pub(crate) fn given_condition(&self, c: &Condition) -> Option<String> {
        // The method of a condition name (`relative`) is in the class of its group; who calls it has the check.
        if !self.looks_at_arguments() || self.relative || matches!(c, Condition::And(..) | Condition::Or(..) | Condition::Not(_) | Condition::Observed { .. }) {
            return None;
        }
        let mut places = Vec::new();
        crate::data::condition(c, &mut places);
        let checks = self.given_places(&places, "given");
        (!checks.is_empty()).then(|| checks.join(" && "))
    }

    /// The same for a condition which is written as a whole, as that of a condition name or a `switch`: of the comparison which comes first,
    /// as all are of one item.
    pub(crate) fn given_first(&self, c: &Condition) -> Option<String> {
        match c {
            Condition::And(a, _) | Condition::Or(a, _) | Condition::Not(a) => self.given_first(a),
            Condition::Observed { inner, .. } => self.given_first(inner),
            _ => self.given_condition(c),
        }
    }
}
