//! The procedure division.

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_rules::{ByValue, PerformsLeft, Shown};
use cobaltite_runtime::{nchar_converted, Class, DbcsForm, Decimal, Figurative, Kind, Number, Signs, Pointer, Repr, SignPlace};
use cobaltite_semantics as sem;
use sem::Definition;

use crate::conditions::{and, or, Plan, Subject};
use crate::debugging::Mention;
use crate::environment::all_below;
use crate::length::Length;
use crate::lower::Lowerer;
use crate::national::{as_bytes, display_of, DbcsLiteral};
use crate::operands::{Name, address_untold, as_number, binary, decimals, has_floating, is_floating, shape, Value};
use crate::rules::most_digits;
use crate::sections::Kept;
use crate::syntax::{error, nodes, only, only_of, parts, position, text_of, unsupported, upper, Result};
use crate::*;

type Part = crate::syntax::Part;

/// A subject of `EVALUATE` as the WHENs use it (design/mf-user-functions.md, "`EVALUATE` without points").
enum HeldSubject {
    Truth(bool),
    /// The truth value of a condition, held in a flag.
    Condition { flag: Place },
    /// Nothing is copied: it is read again where it is compared. `expanded`: every object it is compared with is a partial expression,
    /// so that each simple condition evaluates it again.
    Value { value: Value, dbcs: DbcsLiteral, expanded: bool },
}

/// An `EVALUATE` with a function: the nodes of its subjects, and the objects of each WHEN.
struct Evaluate {
    subject_nodes: Vec<Rc<Tree>>,
    subjects: Vec<HeldSubject>,
    objects: Vec<Vec<Rc<Tree>>>,
}

fn evaluate_fail(name: &str) -> String {
    format!("not supported yet: the function {name} in EVALUATE; MOVE its result to an item in a statement before, and use the item")
}

/// `WHEN ANY`.
fn is_any(object: &Rc<Tree>) -> bool {
    matches!(parts(object).as_slice(), [Part::Word(w)] if w == "ANY")
}

/// [MF] The digits of the temporary for what goes to RETURN-CODE where its size is not told, see `check_untold_return_code`: as
/// many as a binary item can have at most (HRCDRHCDIR3T).
const UNTOLD_DIGITS: u32 = 31;

/// Coverage: which case each edge of the next branch is (docs/ai/graph-export/README.md, "Control flow"); `None`
/// for one which is not counted.
pub(crate) enum Cases {
    /// Of [`End::Branch`], where it goes if the condition holds and if not; of [`End::Call`] with
    /// ON EXCEPTION, its exception and the other.
    Two(Option<String>, Option<String>),
    /// Of [`End::Switch`], GO TO DEPENDING ON: `go-to:<n>` and `go-to:other`.
    Switch,
}

impl Cases {
    pub fn both(yes: &str, no: &str) -> Cases {
        Cases::Two(Some(yes.into()), Some(no.into()))
    }

    pub fn yes(yes: &str) -> Cases {
        Cases::Two(Some(yes.into()), None)
    }
}

/// Coverage: the case of the edge of a phrase, by the name of its node: `atEnd` is `at-end`,
/// `notOnSizeError` is `not-size-error`, as the CFG export names them.
pub(crate) fn case_of(phrase: &str) -> String {
    match phrase {
        "atEndOfPage" => return "eop".into(),
        "notAtEndOfPage" => return "not-eop".into(),
        _ => {}
    }
    let (not, rest) = match phrase.strip_prefix("not") {
        Some(r) => ("not-", r),
        None => ("", phrase),
    };
    let rest = rest.strip_prefix("On").or_else(|| rest.strip_prefix("on")).unwrap_or(rest);
    let mut kebab = String::new();
    for (i, c) in rest.chars().enumerate() {
        if c.is_uppercase() && i > 0 {
            kebab.push('-');
        }
        kebab.extend(c.to_lowercase());
    }
    format!("{not}{kebab}")
}

/// Where statements go to which do not go to the next one.
#[derive(Clone, Copy)]
pub(crate) struct Context {
    pub procedure: Option<ProcedureId>,
    pub next_sentence: BlockId,
    /// For the innermost inline PERFORM: after it, and its next iteration.
    inline: Option<(BlockId, BlockId)>,
}

/// A target of an arithmetic statement.
struct Target {
    place: Place,
    rounded: bool,
    /// Its name in the statement, for what is said about it.
    node: Option<Rc<Tree>>,
}

impl Target {
    /// The decimals which have to be computed for it.
    fn decimals(&self) -> u32 {
        self.places() + self.rounded as u32
    }

    /// Its decimals, and whether it is ROUNDED: see `shaped_for`.
    fn receiver(&self) -> (u32, bool) {
        (self.places(), self.rounded)
    }

    fn places(&self) -> u32 {
        match &*self.place.kind {
            Kind::Number(n) => n.form().decimals,
            Kind::Edited(e) | Kind::NationalEdited(e) => e.decimals(),
            _ => 0,
        }
    }

    fn as_expression(&self, node: &Tree) -> Result<Expression> {
        as_number(Value::Operand(Operand::Item(self.place.clone())), node)
    }
}

/// How a target is computed from its old value and the rest of the statement.
#[derive(Clone, Copy)]
enum Update {
    /// GIVING, or COMPUTE.
    Replace,
    With(Operator),
}

/// What text the refusal of floating point with ARITH(EXTEND) gives as its reason.
pub(crate) const EXTENDED_FLOATS: &str = "which is computed in extended-precision (128-bit) floating point: the Programming Guide of \
    Enterprise COBOL 6.4 (SC27-8714-03, pp. 794-800) does not tell how many hexadecimal digits each operation keeps and how it \
    rounds to them, nor how many digits a fixed-point receiver gets from such a number (\"Conversions and precision\" has 9 for \
    COMP-1 and 18 for COMP-2 only); see docs/evidence/README.md";

/// ARITH(EXTEND): an arithmetic statement with something in floating point is computed in extended precision, which
/// is refused, but in single or long precision, as with ARITH(COMPAT), where all receivers and operands are COMP-1
/// or COMP-2 items and there is no multiplication or exponentiation ("Floating-point data and intermediate results"
/// in the Programming Guide of 6.4, SC27-8714-03, p. 800). A floating-point literal is an operand which is not such
/// an item, and so is an external floating-point item.
fn extended_floats(s: &Tree, value: &Expression, targets: &[Target], update: Update) -> Result<()> {
    fn leaves<'e>(e: &'e Expression, out: &mut Vec<&'e Expression>, multiplies: &mut bool) {
        match e {
            Expression::Binary { operator, left, right, .. } => {
                *multiplies |= matches!(operator, Operator::Multiply | Operator::Power);
                leaves(left, out, multiplies);
                leaves(right, out, multiplies);
            }
            // A minus sign is no multiplication.
            Expression::Negate(e) => leaves(e, out, multiplies),
            e => out.push(e),
        }
    }
    let (mut all, mut multiplies) = (Vec::new(), matches!(update, Update::With(Operator::Multiply)));
    leaves(value, &mut all, &mut multiplies);
    let in_float = value.is_float() || targets.iter().any(|t| t.place.is_float());
    if !in_float {
        return Ok(());
    }
    let is_item = |e: &&Expression| matches!(e, Expression::Item(p) if is_floating(p));
    if !multiplies && all.iter().all(is_item) && targets.iter().all(|t| is_floating(&t.place)) {
        return Ok(());
    }
    let named = all.iter().find_map(|e| match e {
        Expression::Item(p) if p.is_float() => Some(p.name.clone()),
        _ => None,
    });
    let named = named.or_else(|| targets.iter().find(|t| t.place.is_float()).map(|t| t.place.name.clone()));
    let what = match named {
        Some(name) => format!("computing with {name} with ARITH(EXTEND)"),
        None => "computing with a floating-point literal with ARITH(EXTEND)".to_string(),
    };
    error(s, format!("not supported: {what}, {EXTENDED_FLOATS}"))
}

/// One of the items of a PERFORM VARYING.
struct Varying {
    item: Place,
    from: Expression,
    by: Expression,
    until: Plan,
    /// For USE FOR DEBUGGING: the item, and those of the condition.
    set: Vec<Mention>,
    tested: Vec<Mention>,
    node: Rc<Tree>,
}

impl Evaluate {
    /// The value objects of a WHEN from a position on: those of a value which are no partial expression and not ANY.
    fn value_objects(&self, when: usize, from: usize) -> Vec<Rc<Tree>> {
        let is_value = |j: usize, o: &Rc<Tree>| {
            matches!(self.subjects[j], HeldSubject::Value { .. }) && !is_any(o) && sem::user_functions::partial_expression(&sem::user_functions::without_parentheses(o).0).is_none()
        };
        self.objects[when].iter().enumerate().skip(from).filter(|(j, o)| is_value(*j, o)).map(|(_, o)| o.clone()).collect()
    }
}

impl Lowerer<'_> {
    // -- blocks --------------------------------------------------------------

    pub fn block(&mut self) -> BlockId {
        let spaces_zero = self.spaces_zero.unwrap_or(false);
        self.blocks.push(Block { operations: Vec::new(), end: End::Stop { given: None }, end_position: Position::default(), segment: self.segment, spaces_zero });
        self.blocks.len() - 1
    }

    /// [MF] Before an operation or the end of the current block for a statement: if it is compiled with SPZERO and the
    /// block is not, or the other way round, the operations go on in a new block (HRCDRHCDIR64).
    fn with_spaces_zero(&mut self, node: &Tree) {
        let Some(on) = self.spaces_zero else { return };
        let block = &mut self.blocks[self.current];
        if block.spaces_zero == on {
            return;
        }
        if block.operations.is_empty() {
            block.spaces_zero = on;
            return;
        }
        let next = self.block();
        let at = self.source_place(node);
        let block = &mut self.blocks[self.current];
        (block.end, block.end_position) = (End::Jump(next), at);
        self.current = next;
    }

    pub fn add(&mut self, operation: Operation, node: &Tree) {
        if let Some((item, read @ None)) = &mut self.undefined {
            // The statements for files are not followed here: the item which is undefined
            // (`accept_from_outside`) is not looked for in the storage of a file.
            if crate::unknown::places(&operation, None).is_some_and(|all| all.iter().any(|p| overlaps(p, item))) {
                *read = Some(node.program_text().split_whitespace().collect::<Vec<_>>().join(" "));
            }
        }
        self.with_spaces_zero(node);
        self.check_shared(&operation, node);
        self.note_turn(&operation);
        let at = self.source_place(node);
        self.blocks[self.current].operations.push((operation, at));
    }

    /// Where a node is in the source, with the statements which copied it in.
    pub fn source_place(&self, node: &Tree) -> Position {
        crate::syntax::source_place(node)
    }

    /// Ends the current block, and goes on with another one.
    pub fn end(&mut self, end: End, node: &Tree, next: BlockId) {
        if let (Some((item, read @ None)), End::Branch { condition, .. }) = (&mut self.undefined, &end) {
            if crate::undefined::condition_uses(condition).iter().any(|p| overlaps(p, item)) {
                *read = Some(node.program_text().split_whitespace().collect::<Vec<_>>().join(" "));
            }
        }
        let end = match (self.coverage, self.cases.take()) {
            (true, Some(cases)) => self.counted(end, cases, node),
            _ => end,
        };
        self.with_spaces_zero(node);
        let at = self.source_place(node);
        let block = &mut self.blocks[self.current];
        (block.end, block.end_position) = (end, at);
        self.current = next;
    }

    /// Coverage: the index of a probe, the same for the same probe.
    pub fn probe(&mut self, probe: crate::Probe) -> usize {
        match self.probes.iter().position(|p| *p == probe) {
            Some(i) => i,
            None => {
                self.probes.push(probe);
                self.probes.len() - 1
            }
        }
    }

    /// Coverage: the end of a branch with its edges counted, each through a block of its own which counts
    /// it and goes on to where the edge went.
    fn counted(&mut self, end: End, cases: Cases, node: &Tree) -> End {
        let statement = self.within.last().copied();
        let edge = |l: &mut Self, case: Option<String>, to: BlockId| -> BlockId {
            let (Some(case), Some(statement)) = (case, statement) else { return to };
            let position = l.source_place(node);
            let probe = l.probe(crate::Probe::Branch { statement, case, position: position.clone() });
            let b = l.block();
            l.blocks[b].operations.push((Operation::Count(probe), position.clone()));
            (l.blocks[b].end, l.blocks[b].end_position) = (End::Jump(to), position);
            b
        };
        match (end, cases) {
            (End::Branch { mut condition, yes, no }, Cases::Two(y, n)) => {
                // Its simple conditions, in the order in which they are written, make a decision (C2, MC/DC).
                let mut conditions = Vec::new();
                let decision = self.decisions.len();
                numbered(&mut condition, decision, None, &mut conditions);
                if let (false, Some(statement)) = (conditions.is_empty(), statement) {
                    self.decisions.push(crate::Decision { statement, position: self.source_place(node), conditions });
                }
                let yes = edge(self, y, yes);
                let no = edge(self, n, no);
                End::Branch { condition, yes, no }
            }
            (End::Switch { on, targets, otherwise }, Cases::Switch) => {
                let targets = targets.into_iter().enumerate().map(|(i, t)| edge(self, Some(format!("go-to:{}", i + 1)), t)).collect();
                let otherwise = edge(self, Some("go-to:other".into()), otherwise);
                End::Switch { on, targets, otherwise }
            }
            (End::Call { program, arguments, returning, convention, then, otherwise: Some(otherwise), letters }, Cases::Two(y, n)) => {
                let otherwise = Some(edge(self, y, otherwise));
                let then = edge(self, n, then);
                End::Call { program, arguments, returning, convention, then, otherwise, letters }
            }
            (End::Chain { program, arguments, otherwise: Some(otherwise) }, Cases::Two(y, _)) => {
                let otherwise = Some(edge(self, y, otherwise));
                End::Chain { program, arguments, otherwise }
            }
            (end, _) => end,
        }
    }

    /// Coverage: one more where control is now, for a probe of the statement being lowered.
    pub fn count_case(&mut self, case: &str, node: &Tree) {
        if let (true, Some(&statement)) = (self.coverage, self.within.last()) {
            let probe = self.probe(crate::Probe::Branch { statement, case: case.into(), position: self.source_place(node) });
            self.add(Operation::Count(probe), node);
        }
    }

    // -- sections, paragraphs and sentences ----------------------------------

    pub fn entry_and_procedures(&mut self, division: &Rc<Tree>) {
        self.current = self.block();
        for p in 0..self.program.procedures.len() {
            self.segment = self.segment_of(p);
            let (start, end) = (self.block(), self.block());
            self.starts.push(start);
            self.ends.push(end);
        }
        self.segment = None;
        let mut alterations = Vec::new();
        all_below(division, "alterationClause", &mut alterations);
        for a in alterations {
            // If this is wrong the statement says so.
            self.altered.extend(a.child_named("procedureName").and_then(|n| self.any_procedure(&n).ok()));
        }
        self.describe_reports();
        let declaratives = division.child_named("declaratives");
        if let Some(e) = declaratives.as_ref().and_then(|d| self.describe_declaratives(d).err()) {
            self.fail(e);
        }
        self.assign_declaratives();
        if let Some(declaratives) = declaratives {
            // Nothing gets here but by a PERFORM, or after an error.
            let entry = std::mem::replace(&mut self.current, self.blocks.len());
            self.block();
            self.is_declarative = true;
            self.contents(&declaratives, None);
            self.is_declarative = false;
            self.blocks[self.current].end = End::Leave { or: None, given: None };
            self.current = entry;
        }
        self.copy_parameters(division);
        self.starts_program(division);
        self.connects_at_start(division);
        self.contents(division, None);
        self.leave_at_end();
        self.lower_reports();
    }

    /// Control which comes to the end of the statements goes back, as by an implicit EXIT PROGRAM (HRLHLHCPRO01U958).
    pub fn leave_at_end(&mut self) {
        let at = crate::syntax::end_of_statements(&self.program.node);
        let block = &mut self.blocks[self.current];
        (block.end, block.end_position) = (End::Leave { or: None, given: None }, at);
    }

    /// The sentences, paragraphs and sections which are in a node. All are in
    /// the order of the source, so control falls through them.
    fn contents(&mut self, node: &Rc<Tree>, procedure: Option<ProcedureId>) {
        // The header, while there is nothing after it.
        let mut header = procedure.map(|_| node);
        let mut is_first = true;
        for c in nodes(node) {
            match c.name().unwrap_or_default() {
                "header" | "paragraphName" | "sectionName" | "segmentNumber" | "declaratives" | "sectionParameters" => {}
                // Control goes past it, as if there was only the header.
                "sentence" if c.descendant(&["statement", "useStatement"]).is_some() => {}
                "sentence" => {
                    (header, is_first) = (None, false);
                    self.sentence(&c, procedure);
                }
                "paragraph" | "section" | "declarativeSection" => {
                    let Some(i) = self.program.procedures.iter().position(|p| Rc::ptr_eq(&p.node, &c)) else {
                        self.fail(unsupported::<()>(&c).unwrap_err());
                        continue;
                    };
                    let is_for_debugging = self.debug_sections.contains(&i);
                    if is_for_debugging && self.debugging.is_none() {
                        // A comment.
                        continue;
                    }
                    if !is_first || header.is_some() {
                        self.falls_through(header, &c);
                    }
                    (header, is_first) = (None, false);
                    // [MF] Only PERFORM runs it (HRLHLHPDF601 of Visual COBOL 9.0).
                    if self.program.is_parameterized(i) {
                        let name = &self.program.procedures[i].name;
                        let text = format!("control went on into the parameterized section {name}, which only PERFORM can run");
                        self.add(Operation::Fail(text), &c);
                    }
                    self.end(End::Jump(self.starts[i]), &c, self.starts[i]);
                    self.segment = self.segment_of(i);
                    let outer = self.is_debugging;
                    self.is_debugging |= is_for_debugging;
                    if self.coverage {
                        let probe = self.probe(crate::Probe::Procedure(i));
                        self.add(Operation::Count(probe), &c);
                    }
                    self.debug_procedure(i, &c);
                    let before = self.size();
                    self.contents(&c, Some(i));
                    self.sections.scratch.insert(i, before..self.size());
                    self.is_debugging = outer;
                    self.end(End::Jump(self.ends[i]), &c, self.ends[i]);
                    let next = self.block();
                    self.end(End::Return { procedure: i, next }, &c, next);
                }
                _ => self.fail(unsupported::<()>(&c).unwrap_err()),
            }
        }
    }

    fn segment_of(&self, procedure: ProcedureId) -> Option<u8> {
        let section = self.program.procedures[procedure].section.unwrap_or(procedure);
        let number = self.program.procedures[section].node.child_named("segmentNumber")?;
        text_of(&number).parse().ok().filter(|n| *n >= 50 && self.rules.renews_segments)
    }

    fn sentence(&mut self, node: &Rc<Tree>, procedure: Option<ProcedureId>) {
        let next = self.block();
        self.statements(node, Context { procedure, next_sentence: next, inline: None });
        self.end(End::Jump(next), node, next);
    }

    /// Those of a sentence, or `nestedStatements`.
    fn statements(&mut self, node: &Rc<Tree>, context: Context) {
        for c in nodes(node) {
            let done = match c.name().unwrap_or_default() {
                "statement" => self.statement(&c, context),
                "missingPeriod" | "missingPeriodBeforeTheEnd" | "missingPeriodAtTheEnd" => Ok(()),
                _ => unsupported(&c),
            };
            // To find everything which is not supported.
            if let Err(e) = done {
                self.fail(e);
            }
        }
    }

    fn statement(&mut self, node: &Rc<Tree>, context: Context) -> Result<()> {
        let s = only(node)?;
        // [MF] SPZERO counts for the statements after its $SET (HRCDRHCDIR64), see `sem::Program::spaces_zero`.
        let outer_spaces_zero = self.spaces_zero.replace(self.program.spaces_zero.contains(&(Rc::as_ptr(&s) as usize)));
        // [MF] So does DBSPACE where its page has "$SET: 任意" (HHBUCHCOMP08), see `sem::Program::dbcs_space_turned`.
        let outer_dbcs_space = self.dbcs_space_turned.replace(self.program.dbcs_space_turned.contains(&(Rc::as_ptr(&s) as usize)));
        let done = self.statement_with_flag(node, &s, context);
        self.spaces_zero = outer_spaces_zero;
        self.dbcs_space_turned.set(outer_dbcs_space);
        done
    }

    fn statement_with_flag(&mut self, node: &Rc<Tree>, s: &Rc<Tree>, context: Context) -> Result<()> {
        let s = s.clone();
        let end = {
            let mut end = self.source_place(&s);
            if let Some(p) = s.end_position() {
                (end.file, end.line, end.column) = (p.resource().cloned(), p.linenumber, p.position_in_line);
            }
            end
        };
        let position = self.source_place(&s);
        // A statement which is lowered more than once, as for a parameterized section, is there once.
        let key = (position.file.clone(), position.line, position.column);
        let index = match self.statement_at.get(&key) {
            Some(&i) => i,
            None => {
                let number = self.numbers.get(&Rc::as_ptr(node)).copied();
                let behind = if self.coverage { self.within.last().copied().zip(edge_to(node)) } else { None };
                if self.coverage && number.is_none() {
                    return crate::syntax::internal(&s, "a statement without its number in the flow of control");
                }
                self.statements.push(crate::Statement { kind: s.name().unwrap_or_default().to_string(), position, end, procedure: context.procedure, number, tests_after: is_loop_tested_after(&s), behind, enters: Vec::new() });
                self.statement_at.insert(key, self.statements.len() - 1);
                self.statements.len() - 1
            }
        };
        if self.coverage {
            let probe = self.probe(crate::Probe::Statement(index));
            self.add(Operation::Count(probe), &s);
        }
        self.within.push(index);
        let done = self.statement_in(node, &s, context);
        self.within.pop();
        done
    }

    /// `node` is the `statement` around `s`, by which the dereferences of pointers in it are found.
    fn statement_in(&mut self, node: &Rc<Tree>, s: &Rc<Tree>, context: Context) -> Result<()> {
        let s = s.clone();
        // See `may_be_altered`.
        let is_altered = s.is_node_named("goToStatement") && !s.has_child("dependingOn") && context.procedure.is_some_and(|p| self.altered.contains(&p));
        if !is_altered || self.rules.debugs_by_cause {
            self.at_line(&s);
        }
        let mentions = self.mentioned(&s)?;
        let outer = std::mem::replace(&mut self.mentions, mentions);
        // [MF] Sections as functions are performed first.
        let values = std::mem::take(&mut self.sections.values);
        let activated = std::mem::take(&mut self.activated);
        let prepared = std::mem::take(&mut self.prepared);
        // [MF] EXIT PROGRAM GIVING in a program which was not called goes on, and evaluates nothing (HRLHLHPDF907), the
        // pointers which its operand dereferences included. With EXITPROGRAM"GOBACK" it is GOBACK (GUID-4C982429).
        let gives = s.is_node_named("exitStatement") && s.has_child("returningPhrase") && self.rules.by_value == ByValue::SystemArea;
        let goes_on = (gives && !self.program.settings_at(&s).exit_program_goes_back && !self.is_suite).then(|| {
            let (called, next) = (self.block(), self.block());
            self.end(End::Branch { condition: Condition::Called, yes: called, no: next }, &s, called);
            next
        });
        let done = self.point_dereferences(node).and_then(|_| self.section_functions(&s, context.procedure)).and_then(|_| self.start_activations(&s)).and_then(|_| {
            let errors = self.errors.len();
            self.lower_statement(&s, context)?;
            // A part which was refused has not come to its activations.
            if self.errors.len() == errors { self.all_emitted(&s) } else { Ok(()) }
        }).and_then(|_| self.debug_statement(&s));
        if let Some(next) = goes_on {
            self.end(End::Jump(next), &s, next);
        }
        self.sections.values = values;
        self.activated = activated;
        self.prepared = prepared;
        self.mentions = outer;
        done
    }

    /// Tells a section for debugging of the statement, if this was not done yet.
    fn debug_statement(&mut self, s: &Rc<Tree>) -> Result<()> {
        self.mentions.take().map_or(Ok(()), |m| self.debug_mentioned(m, s))
    }

    fn lower_statement(&mut self, s: &Rc<Tree>, context: Context) -> Result<()> {
        let outer = self.shared_at.replace((self.current, self.blocks[self.current].operations.len()));
        let turn = self.turn.replace(crate::when::Turn::of(s, self.size()));
        let sender = self.sender.take();
        self.now_held = None;
        let errors = self.errors.len();
        let done = self.lower_statement_itself(s, context);
        self.shared_at = outer;
        // One which is refused keeps its own message.
        if done.is_ok() && self.errors.len() == errors {
            self.check_turns(s);
        }
        (self.turn, self.sender) = (turn, sender);
        done
    }

    fn lower_statement_itself(&mut self, s: &Rc<Tree>, context: Context) -> Result<()> {
        match s.name().unwrap_or_default() {
            "readyTraceStatement" | "resetTraceStatement" if self.program.settings.ignores_trace() => Ok(()),
            "enterStatement" if self.program.settings.ignores_enter() => Ok(()),
            "moveStatement" => self.move_statement(&s),
            "displayStatement" => self.display(&s, context),
            "exhibitStatement" => self.exhibit(s),
            "acceptStatement" => self.accept(&s, context),
            "addStatement" | "subtractStatement" | "multiplyStatement" | "divideStatement" | "computeStatement" => {
                self.rounds_all.set(self.program.settings_at(s).rounds_after_floating && has_floating_literal(&s));
                self.floats_by_statement.set(self.ibm_arith_extend());
                let lowered = match s.name().unwrap_or_default() {
                    "addStatement" => self.add_statement(&s, context),
                    "subtractStatement" => self.subtract(&s, context),
                    "multiplyStatement" => self.multiply(&s, context),
                    "divideStatement" => self.divide(&s, context),
                    _ => self.compute(&s, context),
                };
                self.rounds_all.set(false);
                self.floats_by_statement.set(false);
                lowered
            }
            "ifStatement" => self.if_statement(&s, context),
            "evaluateStatement" => self.evaluate(&s, context),
            "performStatement" => self.perform(&s, context),
            "declareStatement" => self.declare_locals(&s),
            "setStatement" => self.set(&s),
            "goToStatement" => self.go_to(&s, context),
            "alterStatement" => self.alter(&s),
            "exitStatement" => self.exit(&s, context),
            // See `describe_declaratives`.
            "useStatement" => Ok(()),
            "continueStatement" if upper(&s) == "CONTINUE" => Ok(()),
            // With OLDNEXTSENTENCE of Micro Focus it does what CONTINUE does (HRCDRHCDIR4Q).
            "nextSentenceStatement" if self.program.settings_at(&s).next_sentence_continues => Ok(()),
            "nextSentenceStatement" => {
                self.leave(End::Jump(context.next_sentence), &s);
                Ok(())
            }
            "initializeStatement" => self.initialize(&s),
            "allocateStatement" => self.allocate(&s),
            "freeStatement" => self.free(&s),
            "stringStatement" => {
                self.string(&s)?;
                self.phrases(&s, "onOverflow", "notOnOverflow", context);
                Ok(())
            }
            "unstringStatement" => {
                self.unstring(&s)?;
                self.phrases(&s, "onOverflow", "notOnOverflow", context);
                Ok(())
            }
            "inspectStatement" => self.inspect(&s),
            "openStatement" => self.open(&s),
            "closeStatement" => self.close(&s),
            "readStatement" => self.read(&s, context),
            "writeStatement" => self.write(&s, context),
            "rewriteStatement" => self.rewrite(&s, context),
            "deleteStatement" => self.delete(&s, context),
            "deleteFileStatement" if self.dialect().file_forms_of_micro_focus => self.delete_files(&s),
            "startStatement" => self.start(&s, context),
            "unlockStatement" => self.unlock(&s),
            // [MF] They free the locks which the run unit holds on records, not those on files (HRLHLHPDF808, HRLHLHPDFB06). Without
            // Fileshare ROLLBACK undoes nothing (HRLHLHPDFB06).
            "commitStatement" | "rollbackStatement" if self.program.settings.locks_files => {
                self.add(Operation::FreeRecordLocks, &s);
                Ok(())
            }
            "sortStatement" | "mergeStatement" => self.sort(&s),
            "searchStatement" => self.search(&s, context),
            "releaseStatement" => self.release(&s),
            "returnStatement" => self.return_statement(&s, context),
            "callStatement" => self.call(&s, context),
            "chainStatement" => self.chain(&s, context),
            "invokeStatement" => self.invoke(&s, context),
            "cancelStatement" => self.cancel(&s),
            "receiveStatement" => self.receive(&s, context),
            "sendStatement" => self.send(&s),
            "enableStatement" => self.switch_paths(&s, true),
            "disableStatement" => self.switch_paths(&s, false),
            "purgeStatement" => self.purge(&s),
            "initiateStatement" => self.initiate(&s),
            "generateStatement" => self.generate(&s),
            "terminateStatement" => self.terminate(&s),
            "suppressStatement" => self.suppress(&s, context),
            "execCICSStatement" => self.cics(&s, context),
            "execDLIStatement" => self.dli(&s),
            "entryStatement" => self.entry_statement(&s),
            "execSQLStatement" => self.sql(&s, context),
            // It only tells how the precompiler works, or the semantics refuse it.
            "execTextDataStatement" if sem::oracle_option(&s).is_some() => Ok(()),
            "jsonGenerateStatement" | "xmlGenerateStatement" => self.generate_markup(&s, context),
            "jsonParseStatement" => self.parse_json(&s, context),
            "xmlParseStatement" => self.parse_xml(&s, context),
            "stopStatement" if upper(&s) == "STOP RUN" => {
                self.leave(End::Stop { given: None }, &s);
                Ok(())
            }
            // [RM] STOP RUN with an integer data item or literal stores it in RETURN-CODE (HRLHLHDRMF01U922; RM/COBOL
            // Language Reference Manual, second edition, p. 424). DIALECT"RM" sets RM"ANSI", and RM and RM"ANSI" give
            // the same here.
            "stopStatement" if self.stop_run_sets_return_code() && rm_stop_run_operand(&s).is_some() => {
                let operand = rm_stop_run_operand(&s).expect("the guard found it");
                let value = self.value(&operand)?;
                // That of RM/COBOL itself has to be of USAGE DISPLAY.
                let only_display = self.program.settings.rules.stop_run_number == Some(true);
                let from = match value {
                    Value::Operand(Operand::Number(n, digits)) if n.scale <= 0 => Operand::Number(n, digits),
                    Value::Operand(Operand::Item(p)) if matches!(&*p.kind, Kind::Number(n) if n.scale <= 0) => {
                        if only_display && !crate::conditions::is_zoned(&p) {
                            return error(
                                &operand,
                                format!("{} in STOP RUN is not an integer data item of USAGE DISPLAY (RM/COBOL Language Reference Manual, second edition, p. 424)", text_of(&operand)),
                            );
                        }
                        Operand::Item(p)
                    }
                    Value::Operand(_) => {
                        return error(
                            &operand,
                            format!("{} in STOP RUN is not an integer data item or an integer literal (HRLHLHDRMF01U922; RM/COBOL Language Reference Manual, second edition, p. 424)", text_of(&operand)),
                        );
                    }
                    _ => return unsupported(&s),
                };
                let target = self.return_code.clone();
                if self.program.settings.return_code_untold {
                    self.check_untold_return_code(&from, false, &operand, &s)?;
                }
                self.add(Operation::Move { from, to: vec![target] }, &s);
                self.leave(End::Stop { given: None }, &s);
                Ok(())
            }
            // [MF] What GIVING or RETURNING names is in the system area, which the system gets (HRLHLHPDFC06), also from
            // a program with RETURNING in its header: it does not come back.
            "stopStatement" if self.rules.by_value == ByValue::SystemArea && stop_run_gives(&s).is_some() => {
                let Some(phrase) = stop_run_gives(&s) else { return unsupported(&s) };
                // SIZE of an integer is in the picture HRLHLHPDFC20IMG, but no rule of the page tells what it does.
                let [given] = phrase.as_slice() else { return unsupported(&s) };
                let given = self.system_area_with(given, &s, Roles { called: false, first: true })?;
                self.leave(End::Stop { given: Some(given) }, &s);
                Ok(())
            }
            "stopStatement" => match parts(&s).as_slice() {
                [_, Part::Node(n)] if n.is_node_named("literal") => {
                    self.needs("run.stop-with-text", &s)?;
                    // [MF] Also a DBCS literal, shown as it is (HRLHLHDBCS18, HRLHLHDBCS01S014).
                    let text = match self.operand_or_dbcs_literal(n)?.0 {
                        // As it is written.
                        Operand::Number(..) => Operand::Text(text_of(n).bytes().map(cobaltite_runtime::charset::local).collect()),
                        Operand::Figurative(Figurative::All(_) | Figurative::AllNational(_)) | Operand::National(_) => {
                            return unsupported(&s);
                        }
                        other => other,
                    };
                    self.add(Operation::Pause { text }, &s);
                    Ok(())
                }
                _ => unsupported(&s),
            },
            "gobackStatement" if upper(&s) == "GOBACK" => {
                self.leave(End::Leave { or: None, given: None }, &s);
                Ok(())
            }
            "gobackStatement" if !s.has_child("raisingPhrase") => {
                // In the program which runs first it is STOP RUN with the same phrase
                // (HRLHLHPDF908), which gives the system area to the system (HRLHLHPDFC06).
                let given = self.give_back(&only(&s)?, &s)?;
                self.leave(End::Leave { or: None, given: Some(given) }, &s);
                Ok(())
            }
            _ => unsupported(&s),
        }
    }

    /// Goes elsewhere. What follows can only be reached otherwise, if at all.
    fn leave(&mut self, end: End, node: &Tree) {
        let next = self.block();
        self.end(end, node, next);
    }

    /// [RM] Whether STOP RUN takes an integer data item or literal, which it stores in RETURN-CODE (HRLHLHDRMF01U922;
    /// RM/COBOL Language Reference Manual, second edition, p. 424): with RM or RM"ANSI" (DIALECT"RM" sets RM"ANSI"), and
    /// in RM/COBOL.
    fn stop_run_sets_return_code(&self) -> bool {
        self.program.settings.rm.is_some() || self.program.settings.rules.stop_run_number == Some(true)
    }

    // -- MOVE, SET and DISPLAY -----------------------------------------------

    fn move_statement(&mut self, s: &Rc<Tree>) -> Result<()> {
        let mut all = nodes(s).into_iter();
        let Some(from) = all.next() else { return unsupported(s) };
        // MOVE CONVERSION of Fujitsu converts the encoding, which is not done.
        if from.is_node_named("conversion") {
            return unsupported(s);
        }
        if from.is_node_named("corresponding") {
            let receivers = all.collect::<Vec<_>>();
            let from = only(&from)?;
            let mut groups = receivers.iter().map(|to| self.corresponding(&from, to, s)).collect::<Result<Vec<_>>>()?;
            for (n, to) in receivers.iter().enumerate() {
                self.hold_groups(&mut groups, n, s)?;
                self.begin_group();
                for (a, b) in groups[n].clone() {
                    if [&a, &b].iter().any(|p| matches!(*p.kind, Kind::Bits(_))) {
                        self.move_bits(Operand::Item(a), false, vec![(b, to.clone())], s)?;
                        continue;
                    }
                    if let (Kind::Pointer(_), Kind::Pointer(_)) = (&*a.kind, &*b.kind) {
                        self.point(vec![b], Address::In(a), to, s)?;
                        continue;
                    }
                    let a = Operand::Item(a);
                    let (b, after) = self.cut_comp_5(Some(&a), vec![(b, to.clone())], s)?;
                    self.check_moved(&a, s);
                    self.move_to(a, b, s)?;
                    for (cut, place, node) in after {
                        self.move_to(Operand::Item(cut), vec![(place, node)], s)?;
                    }
                }
            }
            return Ok(());
        }
        // [MF] The coercion of a pointer tells only its type, which `check` compares.
        self.move_one(&from, all.filter(|n| !n.is_node_named("pointerCoercion")).collect(), s)
    }

    /// The MOVE of the operand `sent` to the items `all`, but for CONVERSION and CORRESPONDING. Also that of FROM in WRITE, REWRITE and RELEASE, which is
    /// "equivalent to ... MOVE identifier-1 TO record-name" (HRLHLHPDFC0E, HRLHLHPDFB05, HRLHLHPDFB03; Enterprise COBOL 6.5 Language Reference, pp. 443, 445
    /// and 487): what cannot be done is told with what FROM is.
    pub(crate) fn move_one(&mut self, sent: &Rc<Tree>, all: Vec<Rc<Tree>>, s: &Rc<Tree>) -> Result<()> {
        if self.moves_bits(sent, &all, s)? {
            return Ok(());
        }
        let is_from = sem::into::from_phrase(s).is_some();
        let (from, is_dbcs_literal) = self.sent_value(sent, s)?;
        if let Value::Operand(Operand::Item(p)) = &from {
            if matches!(&*p.kind, Kind::Object) {
                return error(s, format!("{} is an object reference, which is set with SET, not moved", p.name));
            }
        }
        if self.move_address(|| upper(sent), &from, &all, s)?.is_some() {
            return Ok(());
        }
        if self.rules.surroundings == cobaltite_rules::Surroundings::MicroFocus {
            for n in std::iter::once(sent).chain(&all) {
                if self.is_index(n) {
                    let text = format!("{} is an index, which cannot be an operand of MOVE, only of SET (HRLHLHPDFA02)", upper(n));
                    return error(n, text);
                }
            }
        }
        let all = all.into_iter();
        let from = match from {
            Value::Address(_) => unreachable!("was moved"),
            Value::Operand(o) => o,
            // Only GnuCOBOL takes it after FROM (measured with cobc 3.2).
            Value::Expression(_) if is_from && self.rules.surroundings != cobaltite_rules::Surroundings::GnuCobol => {
                return error(sent, sem::into::numeric_function(&text_of(sent), s, self.manual_of_from()));
            }
            // A function, which is like an assignment for numbers.
            Value::Expression(mut value) => {
                let mut stores = Vec::new();
                let targets = all.map(|n| Ok((self.target(&n)?, n))).collect::<Result<Vec<_>>>()?;
                if self.needs_turns(&targets) {
                    return self.function_in_turns(value, targets, s);
                }
                let (targets, mut after) = self.cut_comp_5(None, targets, s)?;
                for (mut to, n) in targets {
                    if !matches!(&*to.kind, Kind::Number(_) | Kind::Floating(_)) && to.kind.numeric_editing().is_none() {
                        let why = if self.activated.is_empty() { "" } else { ", which is neither numeric nor numeric-edited (HRLHLHPDFA02)" };
                        return error(&n, format!("not supported: moving the number from a function to {}{why}{}", to.name, self.remedy_beside_activation()));
                    }
                    if self.program.settings.return_code_untold && self.is_return_code(&to) {
                        let number = self.untold_return_code();
                        after.push((number.clone(), std::mem::replace(&mut to, number), n));
                    }
                    stores.push(Store { to, rounded: false, with: None, asks_sign_of_zero: false });
                }
                let wanted = decimals(&value);
                self.shaped(&mut value, wanted, s)?;
                self.host_arithmetic(&value, s)?;
                self.add(Operation::Compute { value, stores, checked: false, continues: false, unchecked: Unchecked::CUT }, s);
                for (cut, place, node) in after {
                    self.move_to(Operand::Item(cut), vec![(place, node)], s)?;
                }
                return Ok(());
            }
        };
        let to = all.map(|n| Ok((self.target(&n)?, n))).collect::<Result<Vec<_>>>()?;
        if is_dbcs_literal == DbcsLiteral::Binary {
            let is_number = |p: &Place| matches!(&*p.kind, Kind::Number(_) | Kind::Floating(_)) || p.kind.numeric_editing().is_some();
            if let Some((place, _)) = to.iter().find(|(p, _)| !is_number(p)) {
                return self.binary_size_untold(sent, &format!("it is moved to {}, which has characters, and no page tells how many digits the number has", place.name));
            }
        }
        let refused = match &to[..] {
            [(place, node)] if is_from => check_move(&from, &place.name, &place.kind, node).err().map(|e| (e.text, remedy_of_from(&from, &place.kind))),
            _ => None,
        };
        self.moved_dbcs_literal.set(is_dbcs_literal.is());
        let moved = self.move_checked(from, to, s);
        self.moved_dbcs_literal.set(false);
        moved.map_err(|e| match refused {
            Some((text, remedy)) if text == e.text => Error { text: text + &sem::into::as_from(s, remedy), ..e },
            _ => e,
        })
    }

    /// Whose page tells what can stand after FROM.
    fn manual_of_from(&self) -> sem::into::Manual {
        match self.rules.surroundings {
            cobaltite_rules::Surroundings::MicroFocus => sem::into::Manual::MicroFocus,
            _ if self.rules.pointers == crate::Pointers::Ibm => sem::into::Manual::Ibm,
            _ => sem::into::Manual::Other,
        }
    }

    /// A MOVE which another statement makes, or a written one: the guard of HOST-NUMMOVE, the cut of TRUNC"ACU" and the pairs of URR061. It does not
    /// ask the table of kinds, which `check` has (`can_move`).
    pub(crate) fn move_checked(&mut self, from: Operand, to: Vec<(Place, Rc<Tree>)>, s: &Tree) -> Result<()> {
        self.check_moved(&from, s);
        self.move_to_all(from, to, s)
    }

    /// Adds a MOVE to several receivers, each of which is found "immediately before the data is moved" to it (HRLHLHPDFA02). Those which go
    /// through a number of their own ([`Self::goes_through_number`]) come after the others, unless what is in one receiver tells where
    /// another is: then there is one operation for each, in the order of the statement.
    pub(crate) fn move_to_all(&mut self, from: Operand, to: Vec<(Place, Rc<Tree>)>, s: &Tree) -> Result<()> {
        if !self.needs_turns(&to) {
            let (to, after) = self.cut_comp_5(Some(&from), to, s)?;
            self.move_to(from, to, s)?;
            for (cut, place, node) in after {
                self.move_to(Operand::Item(cut), vec![(place, node)], s)?;
            }
            return Ok(());
        }
        if let Operand::Function(_) = &from {
            return self.characters_in_turns(from, to, s);
        }
        let changed: Vec<Place> = to[..to.len() - 1].iter().map(|(p, _)| p.clone()).collect();
        if let Operand::Item(p) = &from {
            let is_text = |k: &Kind| matches!(k, Kind::Text | Kind::RightText);
            for (n, (later, _)) in to.iter().enumerate().skip(1) {
                if is_text(&p.kind) || self.is_group_of(later) {
                    self.check_within_sender(p, &changed[..n], later, s)?;
                }
            }
        }
        self.hold_sender(&from, &changed, s)?;
        // The first one takes it where it is.
        let mut sender = self.sender.take();
        for receiver in to {
            let (one, after) = self.cut_numbers(Some(&from), vec![receiver]);
            self.move_to(from.clone(), one, s)?;
            for (cut, place, node) in after {
                self.move_to(Operand::Item(cut), vec![(place, node)], s)?;
            }
            self.sender = self.sender.take().or(sender.take());
        }
        Ok(())
    }

    /// Adds a MOVE of the number of a function where each receiver has to have its value before the next one is found: the function is
    /// computed once, into a hidden item for each of the receivers, and these get them in turn.
    fn function_in_turns(&mut self, mut value: Expression, targets: Vec<(Place, Rc<Tree>)>, s: &Tree) -> Result<()> {
        let (mut stores, mut turns) = (Vec::new(), Vec::new());
        for (to, n) in targets {
            if !matches!(&*to.kind, Kind::Number(_) | Kind::Floating(_)) && to.kind.numeric_editing().is_none() {
                return error(&n, format!("not supported: moving the number from a function to {}", to.name));
            }
            let (result, to, n) = self.result_in_turn(to, n);
            stores.push(Store { to: result.clone(), rounded: false, with: None, asks_sign_of_zero: false });
            turns.push((result, to, n));
        }
        let wanted = decimals(&value);
        self.shaped(&mut value, wanted, s)?;
        self.host_arithmetic(&value, s)?;
        self.add(Operation::Compute { value, stores, checked: false, continues: false, unchecked: Unchecked::CUT }, s);
        self.move_results(turns, s)
    }

    /// The same for the characters of a function.
    fn characters_in_turns(&mut self, from: Operand, to: Vec<(Place, Rc<Tree>)>, s: &Tree) -> Result<()> {
        let (mut results, mut turns) = (Vec::new(), Vec::new());
        for (to, n) in to {
            if self.program.settings.return_code_untold && self.is_return_code(&to) {
                // How many digits it gives is not known, which is an error there.
                self.check_untold_return_code(&from, false, &n, s)?;
            }
            // Where the length of the receiver can be another one, it gets as many of the characters from the left as it then has.
            let (result, to, n) = self.result_in_turn(to, n);
            let (name, node) = (to.name.clone(), n.clone());
            results.push((Place { name, ..result.clone() }, node));
            turns.push((result, to, n));
        }
        self.move_to(from, results, s)?;
        // The rules of MOVE were asked with the names of the receivers; what is filled has its own.
        let filled = match self.blocks[self.current].operations.last_mut() {
            Some((Operation::Move { from: Operand::Function(_), to }, _)) if to.len() == turns.len() => to,
            _ => return error(s, "internal error: a MOVE of a function to several receivers which was not one operation"),
        };
        for (place, (result, ..)) in filled.iter_mut().zip(&mut turns) {
            place.name = result.name.clone();
            // As characters to a number with RM.
            result.kind = place.kind.clone();
        }
        self.move_results(turns, s)
    }

    /// The hidden item in which a receiver gets the result of a function: the number through which it goes, or one of its kind and size.
    fn result_in_turn(&mut self, to: Place, n: Rc<Tree>) -> (Place, Place, Rc<Tree>) {
        if self.program.settings.return_code_untold && self.is_return_code(&to) {
            return (self.untold_return_code(), to, n);
        }
        let (mut one, mut after) = self.cut_numbers(None, vec![(to, n)]);
        match (after.pop(), one.pop()) {
            (Some(cut), _) => cut,
            (None, Some((to, n))) => (self.result_for(&to), to, n),
            (None, None) => unreachable!("there was one receiver"),
        }
    }

    /// The receivers get their results in turn: a number as a number, and all else as the bytes which it has, so that nothing is edited or
    /// aligned twice.
    fn move_results(&mut self, turns: Vec<(Place, Place, Rc<Tree>)>, s: &Tree) -> Result<()> {
        let as_bytes = |p: Place| Place { kind: Rc::new(Kind::Text), ..p };
        for (result, to, node) in turns {
            let is_number = |p: &Place| matches!(&*p.kind, Kind::Number(_) | Kind::Floating(_));
            match is_number(&result) && is_number(&to) {
                true => self.move_to(Operand::Item(result), vec![(to, node)], s)?,
                false => self.add(Operation::Move { from: Operand::Item(as_bytes(result)), to: vec![as_bytes(to)] }, s),
            }
        }
        Ok(())
    }

    /// Whether this operand is an index-name or an index data item.
    fn is_index(&self, operand: &Rc<Tree>) -> bool {
        let node = if operand.is_node_named("sending") { only(operand).unwrap_or_else(|_| operand.clone()) } else { operand.clone() };
        if node.is_node_named("literal") {
            return false;
        }
        let Ok(name) = self.name(&node) else { return false };
        match self.resolved(&name.node) {
            Ok(Some(sem::Target { definition: Definition::Index(_), .. })) => true,
            Ok(Some(sem::Target { program, definition: Definition::Item(i) })) => self.around(program).is_some_and(|(_, l)| {
                let item = &l.program.items[i];
                item.usage == sem::Usage::Index && !item.is_group() && name.modifier.is_none()
            }),
            _ => false,
        }
    }

    /// [MF] The number which a text literal, or ALL with one, is for a number or a numeric-edited item, as
    /// [`sem::texts_as_numbers`] decides it for `check` too: an unsigned integer, or zero with an error which is reported, or
    /// a refusal. `size` is that of the item in bytes, `node` the statement or the literal, and `at` the item.
    pub(crate) fn number_of_literal(&self, from: &Operand, name: &str, kind: &Kind, size: usize, node: &Tree, at: &Tree) -> Result<Option<Operand>> {
        use sem::texts_as_numbers::{not_an_integer, refusal, text_as_number, Receiver, TextAsNumber};
        let is_number = matches!(kind, Kind::Number(_)) || kind.numeric_editing().is_some();
        if !is_number || !self.program.settings.texts_are_integers() {
            return Ok(None);
        }
        let (text, is_all) = match from {
            Operand::Text(t) => (t, false),
            Operand::Figurative(Figurative::All(t)) if !t.is_empty() => (t, true),
            _ => return Ok(None),
        };
        let to = match kind {
            Kind::Number(n) if !matches!(n.repr, Repr::Zoned(_) | Repr::National(_)) => {
                // Also what stands for a COMP-5 item which TRUNC"ACU" cuts (`cut_comp_5`).
                let kept = (n.repr == Repr::Packed).then(|| (n.digits as i32 - n.scale).max(0) as u32);
                Receiver { positions: None, kept }
            }
            k => Receiver { positions: Some(if k.is_national() { size / 2 } else { size }), kept: None },
        };
        let written = self.written(node).unwrap_or_else(|| format!("\"{}\"", String::from_utf8_lossy(text)));
        match text_as_number(text, is_all, self.is_ebcdic(), to) {
            TextAsNumber::Integer(value, digits) => Ok(Some(Operand::Number(Decimal::new(value, 0), digits))),
            TextAsNumber::NoInteger => {
                let error = Error { position: position(node), text: not_an_integer(&written, name) };
                let mut reported = self.reported.borrow_mut();
                // A statement can be lowered more than once.
                if !reported.iter().any(|e| e.position == error.position && e.text == error.text) {
                    reported.push(error);
                }
                Ok(Some(Operand::Figurative(Figurative::Zero)))
            }
            found => match refusal(found, &written, name, &self.program.settings.rules.unspecified) {
                Some(text) => error(at, text),
                None => crate::syntax::internal(node, "a literal which is neither a number nor refused"),
            },
        }
    }

    /// The source text of the literal in a node or statement, or of the value of the constant which it names.
    pub(crate) fn written(&self, node: &Tree) -> Option<String> {
        if let Some(from) = sem::into::from_phrase(node) {
            return self.written(&from);
        }
        if node.is_node_named("literal") {
            return Some(text_of(node));
        }
        if let Some(l) = node.child_named("literal") {
            return Some(text_of(&l));
        }
        // After BY of INITIALIZE the name itself is the node.
        let named = match node.child_named("sending").or_else(|| node.child_named("constant")) {
            Some(operand) => only(&operand),
            None if node.is_node_named("identifier") => only(node),
            None => return None,
        };
        let named = named.ok()?;
        match self.resolved(&self.name(&named).ok()?.node) {
            Ok(Some(sem::Target { program, definition: Definition::Constant(i) })) => self.around(program).map(|(_, l)| l.program.constants[i].value.clone()),
            _ => None,
        }
    }

    /// [MF] Whether a MOVE is one with an item or literal of class DBCS of the directive DBCS, which it
    /// checks. Items of class DBCS and alphanumeric or alphabetic items mix, and the bytes are moved as they
    /// are, padded with DBCS spaces (HRLHLHDBCS16). A literal which is moved to one is a DBCS literal, or
    /// SPACE, the only figurative constant which is one (HRLHLHDBCS01U777). A DBCS literal moved to another
    /// item is refused, as the page does not mix them.
    ///
    /// An alphanumeric item which would be padded: with NODBSPACE a DBCS space is x"2020", two single-byte
    /// spaces (HRCDRHCDIR2J), so the DBCS spaces of HRLHLHDBCS16 and the single-byte spaces of mixed data
    /// items (40QTXoFe5w1Rp8oV1~mJeQ) are the same bytes: it is padded with x"20", by `move_to` of
    /// cobaltite-runtime. An odd number of them would be half a DBCS space, which no page tells. With
    /// DBSPACE the pages conflict: DBCS spaces (HRLHLHDBCS16), the single-byte space
    /// (40QTXoFe5w1Rp8oV1~mJeQ), or no such MOVE (coCjRdkXPXzYULBDaoBD8g), so that is refused.
    fn check_micro_focus_dbcs_move(&self, from: &Operand, place: &Place, node: &Tree) -> Result<bool> {
        let is_literal = self.moved_dbcs_literal.get();
        if !matches!(*place.kind, Kind::Dbcs(Some(_), ..)) && from.dbcs_space().is_none() && !is_literal {
            return Ok(false);
        }
        if self.program.settings.nchar {
            return self.check_nchar_move(from, place, node);
        }
        let size = |o: &Operand| match o {
            Operand::Item(p) if p.part.is_none() && p.has_fixed_length() => Some(p.size),
            Operand::Text(t) => Some(t.len()),
            _ => None,
        };
        let is_group = place.part.is_none() && place.item.is_some_and(|i| self.owner(place).program.items[i].is_group());
        match (&*place.kind, from) {
            (Kind::Dbcs(None, ..), _) => Ok(false),
            (Kind::Dbcs(Some(_), ..), Operand::Item(p)) if matches!(*p.kind, Kind::Dbcs(Some(_), ..) | Kind::Text | Kind::RightText) => {
                if size(from).is_some_and(|n| n < place.size && (place.size - n) % 2 != 0) && place.has_fixed_length() {
                    return error(node, format!("not supported: moving {} to {}, which would be padded with half a DBCS space", p.name, place.name));
                }
                Ok(true)
            }
            (Kind::Dbcs(Some(_), ..), Operand::Text(_) | Operand::Figurative(Figurative::All(_))) if is_literal => Ok(true),
            (Kind::Dbcs(Some(_), ..), Operand::Figurative(Figurative::Space)) => Ok(true),
            (Kind::Dbcs(Some(_), ..), _) => error(node, format!("this cannot be moved to {}, which is of class DBCS: only an item of class DBCS, an alphanumeric or alphabetic item, a DBCS literal or SPACE can (HRLHLHDBCS16, HRLHLHDBCS01U777)", place.name)),
            _ if is_literal => error(node, format!("not supported: moving a DBCS literal to {}, which is not of class DBCS, as the page does not mix them (HRLHLHDBCS16)", place.name)),
            // To a group, as any MOVE to one, see `move_to`.
            (Kind::Text, Operand::Item(_)) if is_group => Ok(false),
            (Kind::Text, Operand::Item(p)) => {
                // x"20" is the single-byte space here, as DBCS items are refused with CHARSET"EBCDIC" (`kind_of`).
                let nodbspace = from.dbcs_space() == Some([b' ', b' ']);
                match (size(from), (place.part.is_none() && place.has_fixed_length()).then_some(place.size)) {
                    (Some(n), Some(m)) if n >= m => Ok(true),
                    (Some(n), Some(m)) if nodbspace && (m - n) % 2 == 0 => Ok(true),
                    (Some(_), Some(_)) if nodbspace => error(node, format!(
                        "not supported: moving {} to {}, which would be padded with an odd number of bytes, half a DBCS space, which no page tells (HRLHLHDBCS16, HRCDRHCDIR2J)",
                        p.name, place.name
                    )),
                    (Some(_), Some(_)) => error(node, format!(
                        "not supported: moving {} to {}, which would be padded: with DBSPACE the pages conflict, as MOVE (DBCS) pads with DBCS spaces (HRLHLHDBCS16), \
                         Mixed Data Items has single-byte spaces in an alphanumeric item (40QTXoFe5w1Rp8oV1~mJeQ), and the general MOVE allows no such MOVE \
                         (coCjRdkXPXzYULBDaoBD8g); with NODBSPACE a DBCS space is x\"2020\" (HRCDRHCDIR2J), and it is padded with x\"20\"",
                        p.name, place.name
                    )),
                    // Whether it is padded, and with how many bytes, is only known when it runs.
                    (None, _) => error(node, format!(
                        "not supported: moving {} to {}, as the sending item {} has no fixed length (reference modification or a variable length), so it could be \
                         padded, with DBCS spaces as MOVE (DBCS) says (HRLHLHDBCS16), or with half of one",
                        p.name, place.name, p.name
                    )),
                    (Some(_), None) => error(node, format!(
                        "not supported: moving {} to {}, as the receiving item {} has no fixed length (reference modification or a variable length), so it could be \
                         padded, with DBCS spaces as MOVE (DBCS) says (HRLHLHDBCS16), or with half of one",
                        p.name, place.name, place.name
                    )),
                }
            }
            _ => error(node, format!("not supported: moving DBCS characters to {}, which is not alphanumeric (HRLHLHDBCS16)", place.name)),
        }
    }

    /// [MF] NCHAR: a MOVE with an item or literal of class NCHAR, by the table and rules of HRLHLHEDBC0Y; whether
    /// `move_to` of cobaltite-runtime makes it, by the kind of the receiver.
    /// - NCHAR to NCHAR, NCHAR-EDITED or JUSTIFIED NCHAR: the bytes unchanged, padded with DBCS spaces (G3, G4, G5).
    /// - NCHAR to alphanumeric: the bytes unchanged, padded with single-byte spaces (G2).
    /// - Alphanumeric, alphabetic or group to NCHAR or NCHAR-EDITED (the note of the table counts groups among
    ///   the senders): DBCS characters unchanged, the single-byte ones converted (G1, G4). The runtime moves
    ///   them by `nchar_converted`, which stops the program at a character other than a space, whose
    ///   "equivalent double-byte character" no manual gives. A literal is converted here, see `nchar_literal`.
    /// - An NCHAR-EDITED sender (S1), and another than NCHAR to JUSTIFIED NCHAR (S2), are errors.
    fn check_nchar_move(&self, from: &Operand, place: &Place, node: &Tree) -> Result<bool> {
        let is_literal = self.moved_dbcs_literal.get();
        let is_nchar = |k: &Kind| matches!(k, Kind::Dbcs(Some(_), _, Some(_)));
        let is_group = place.part.is_none() && place.item.is_some_and(|i| self.owner(place).program.items[i].is_group());
        if let Operand::Item(p) = from {
            if matches!(&*p.kind, Kind::Dbcs(_, DbcsForm::Edited(_), _)) {
                return error(node, format!("{} is NCHAR-EDITED, which cannot be the sending item of a MOVE (HRLHLHEDBC0Y S1)", p.name));
            }
        }
        if !is_nchar(&place.kind) {
            return match (&*place.kind, from) {
                // To a group, as any MOVE to one, see `move_to`.
                (Kind::Text, Operand::Item(_)) if is_group => Ok(false),
                (Kind::Text, Operand::Item(_) | Operand::Text(_)) => Ok(true),
                (_, Operand::Item(p)) => error(
                    node,
                    format!(
                        "not supported: moving {}, which is of class NCHAR, to {}, as the table of HRLHLHEDBC0Y moves NCHAR only to \
                         alphanumeric items without JUSTIFIED and to items of class NCHAR",
                        p.name, place.name
                    ),
                ),
                _ => error(
                    node,
                    format!(
                        "not supported: moving an NCHAR literal to {}, as the table of HRLHLHEDBC0Y moves NCHAR only to alphanumeric items \
                         without JUSTIFIED and to items of class NCHAR",
                        place.name
                    ),
                ),
            };
        }
        let sends_nchar = match from {
            Operand::Item(p) => is_nchar(&p.kind),
            Operand::Text(_) | Operand::Figurative(Figurative::All(_)) => is_literal,
            Operand::Figurative(Figurative::Space) => true,
            _ => false,
        };
        if matches!(&*place.kind, Kind::Dbcs(_, DbcsForm::Right, _)) && !sends_nchar {
            return error(node, format!("{} is JUSTIFIED and of class NCHAR, so what is moved to it has to be of class NCHAR (HRLHLHEDBC0Y S2)", place.name));
        }
        match from {
            _ if sends_nchar => Ok(true),
            Operand::Item(p) if matches!(*p.kind, Kind::Text | Kind::RightText) => Ok(true),
            Operand::Figurative(f) => {
                let name = match f {
                    Figurative::Zero => "ZERO",
                    Figurative::HighValue => "HIGH-VALUE",
                    Figurative::LowValue => "LOW-VALUE",
                    Figurative::Quote => "QUOTE",
                    _ => "this figurative constant",
                };
                error(
                    node,
                    format!(
                        "not supported: moving {name} to {}, which is of class NCHAR: as an alphanumeric figurative constant its characters \
                         of one byte are converted into \"the equivalent double-byte characters\" (HRLHLHEDBC0Y), whose table no manual has; \
                         Net Express 5.1 WP1 gives NCHAR values only where nothing but an NCHAR literal is allowed (lhedbc01.htm \"Figurative \
                         Constants\"), which a MOVE to NCHAR is not, and Visual COBOL makes only SPACE a DBCS literal (HRLHLHDBCS01U777)",
                        place.name
                    ),
                )
            }
            _ => error(
                node,
                format!(
                    "not supported: moving this to {}, which is of class NCHAR, as the table of HRLHLHEDBC0Y has only alphanumeric, \
                     alphabetic and NCHAR senders",
                    place.name
                ),
            ),
        }
    }

    /// [MF] NCHAR: an alphanumeric literal, or ALL with one, moved to an item of class NCHAR, with its characters
    /// converted now as `nchar_converted` converts those of an item (HRLHLHEDBC0Y G1, G4): spaces become DBCS spaces,
    /// DBCS characters stay; any other character is refused here. `None` if it is no such MOVE.
    fn nchar_literal(&self, from: &Operand, place: &Place, node: &Tree) -> Result<Option<Operand>> {
        let Kind::Dbcs(Some(space), form, Some(code)) = &*place.kind else { return Ok(None) };
        // JUSTIFIED needs an NCHAR sender (S2), which `check_nchar_move` tells.
        if self.moved_dbcs_literal.get() || *form == DbcsForm::Right {
            return Ok(None);
        }
        // What is cut off is not converted.
        let length = match form {
            DbcsForm::Edited(b) => Some(2 * b.iter().filter(|b| b.is_none()).count()),
            _ if place.part.is_none() && place.has_fixed_length() => Some(place.size),
            _ => None,
        };
        let converted = |t: &[u8], length: Option<usize>| match nchar_converted(t, *space, *code, length.unwrap_or(2 * t.len())) {
            Ok(c) => Ok(c),
            Err(fault) => error(node, fault.to_string()),
        };
        Ok(match from {
            Operand::Text(t) => Some(Operand::Text(converted(t, length)?)),
            Operand::Figurative(Figurative::All(t)) if !t.is_empty() => Some(Operand::Figurative(Figurative::All(converted(t, None)?))),
            _ => None,
        })
    }

    /// HOST-NUMMOVE of Micro Focus: a numeric item of USAGE DISPLAY which is moved stops the
    /// program if its characters are not a valid number, as the page tells only that it is like
    /// the mainframe for "a subset" of such moves (HRCDRHCDIR8U): what they give is not known.
    pub(crate) fn check_moved(&mut self, from: &Operand, s: &Tree) {
        let Operand::Item(p) = from else { return };
        if !self.program.settings_at(s).host_num_move || !crate::conditions::is_zoned(p) {
            return;
        }
        // [MF] With SPZERO too: no page tells which of the two counts for spaces (HRCDRHCDIR8U, HRCDRHCDIR64).
        if self.spaces_zero == Some(true) {
            let text = format!("not supported: moving {} with spaces in it, with HOST-NUMMOVE and SPZERO of Micro Focus, as no page tells which of the two counts then (HRCDRHCDIR8U, HRCDRHCDIR64)", p.name);
            let has_space = crate::conditions::has_space(self, p);
            self.when(has_space, s, |l| l.add(Operation::Fail(text), s));
        }
        let text = format!("not supported: moving {} with HOST-NUMMOVE, as its characters are not a valid number", p.name);
        self.when(Condition::Not(Box::new(Condition::Class(p.clone(), Class::Numeric))), s, |l| l.add(Operation::Fail(text), s));
    }

    /// With `run.comp-5-moves = "picture"` (`TRUNC"ACU"` of Micro Focus) a MOVE to a COMP-5
    /// item cuts the number to the digits of its picture, in decimal. It goes there through
    /// a packed number with these digits: such targets get one in their place, and what is
    /// to be moved from it after the MOVE comes back. A number which wraps keeps its sign on
    /// the way, as it would get it even with an unsigned picture. A group in `from`, what is sent, makes it a move of bytes, which cuts nothing.
    #[allow(clippy::type_complexity)]
    pub(crate) fn cut_comp_5(&mut self, from: Option<&Operand>, to: Vec<(Place, Rc<Tree>)>, s: &Tree) -> Result<(Vec<(Place, Rc<Tree>)>, Vec<(Place, Place, Rc<Tree>)>)> {
        if self.sends_group(from) {
            return Ok((to, Vec::new()));
        }
        // The others get their numbers first, so they cannot share a record with these.
        let record = |l: &Self, p: &Place| p.item.map(|i| (p.area, l.owner(p).program.record_of(i)));
        for (i, (a, _)) in to.iter().enumerate().filter(|(_, (a, _))| self.is_cut_comp_5(a)) {
            if to.iter().enumerate().any(|(j, (b, _))| j != i && (record(self, b).is_none() || record(self, b) == record(self, a))) {
                let text = "as with TRUNC\"ACU\" it gets its number after them";
                return error(s, format!("not supported: moving to {} and to what is in the same record, {text}", a.name));
            }
        }
        Ok(self.cut_numbers(from, to))
    }

    /// The same for receivers which get their values one after the other, whatever they share.
    #[allow(clippy::type_complexity)]
    fn cut_numbers(&mut self, from: Option<&Operand>, to: Vec<(Place, Rc<Tree>)>) -> (Vec<(Place, Rc<Tree>)>, Vec<(Place, Place, Rc<Tree>)>) {
        let is_group = self.sends_group(from);
        let cut: Vec<bool> = to.iter().map(|(p, _)| !is_group && self.is_cut_comp_5(p)).collect();
        if !cut.contains(&true) {
            return (to, Vec::new());
        }
        let (mut before, mut after) = (Vec::new(), Vec::new());
        for ((place, node), cut) in to.into_iter().zip(cut) {
            let n = match &*place.kind {
                Kind::Number(n) if cut => *n,
                _ => {
                    before.push((place, node));
                    continue;
                }
            };
            let signed = n.signed || matches!(n.repr, Repr::Wrapped { .. });
            let packed = Number { repr: Repr::Packed, signed, signs: Signs::Ascii, ..n };
            // With the name of the item, which messages have.
            let temporary = Place { kind: Rc::new(Kind::Number(packed)), name: place.name.clone(), ..self.temporary("CUT", n.digits as usize / 2 + 1) };
            // URR061 is asked for the item itself (`check_shared`).
            self.cut_receivers.insert(temporary.address, place.clone());
            before.push((temporary.clone(), node.clone()));
            after.push((temporary, place, node));
        }
        (before, after)
    }

    fn sends_group(&self, from: Option<&Operand>) -> bool {
        matches!(from, Some(Operand::Item(p)) if self.is_group_of(p))
    }

    /// Whether a MOVE to it goes through a packed number: [`Self::cut_comp_5`].
    fn is_cut_comp_5(&self, p: &Place) -> bool {
        let item = self.item_described(p).filter(|_| self.rules.cuts_comp_5_moves);
        let numeric = item.and_then(|i| i.picture.as_ref()).is_some_and(|p| p.category == sem::Category::Numeric);
        item.is_some_and(|i| i.usage == sem::Usage::NativeBinary) && numeric && matches!(&*p.kind, Kind::Number(_))
    }

    /// Whether a receiver of MOVE gets its value from a number of its own, which comes after the operation for the others.
    pub(crate) fn goes_through_number(&self, p: &Place) -> bool {
        self.is_cut_comp_5(p) || self.program.settings.return_code_untold && self.is_return_code(p)
    }

    /// [MF] "If identifier-1 is a data item described with USAGE BINARY-CHAR, USAGE BINARY-SHORT, USAGE BINARY-LONG or USAGE
    /// BINARY-DOUBLE, identifier-2 must be a numeric or numeric-edited item" (HRLHLHPDFA02), so a group is none either.
    fn check_binary_to_characters(&self, from: &Operand, to: &Place, node: &Tree) -> Result<()> {
        let Operand::Item(p) = from else { return Ok(()) };
        let is_number = matches!(&*to.kind, Kind::Number(_) | Kind::Floating(_)) || to.kind.numeric_editing().is_some();
        if self.rules.surroundings != cobaltite_rules::Surroundings::MicroFocus || is_number || p.part.is_some() || !self.is_binary_char_to_double(p) {
            return Ok(());
        }
        error(
            node,
            format!(
                "{} cannot be moved to {}: an item of BINARY-CHAR, BINARY-SHORT, BINARY-LONG or BINARY-DOUBLE can only be moved to a \
                 numeric or numeric-edited item (HRLHLHPDFA02)",
                p.name, to.name
            ),
        )
    }

    /// Whether an item has USAGE BINARY-CHAR, BINARY-SHORT, BINARY-LONG or BINARY-DOUBLE.
    fn is_binary_char_to_double(&self, p: &Place) -> bool {
        let usage = |i: sem::ItemId| match &self.owner(p).program.items[i].usage {
            sem::Usage::Other(u) => u.split_whitespace().next().is_some_and(|u| ["BINARY-CHAR", "BINARY-SHORT", "BINARY-LONG", "BINARY-DOUBLE"].contains(&u)),
            _ => false,
        };
        matches!(&*p.kind, Kind::Number(_)) && p.item.is_some_and(usage)
    }

    /// [MF] The digits of PIC X(8) COMP-X or COMP-5, `how`: from 4.0 on HRLHLHPDF40Q has 17 numbers of
    /// digits for 16 sizes, and both 18 and 19 can be that of 8 bytes: the point UAR021, whose value is 18.
    pub(crate) fn digits_of_eight_bytes(&self, p: &Place, how: &str, node: &Tree) -> Result<()> {
        let is_one = self.rules.surroundings == cobaltite_rules::Surroundings::MicroFocus
            && !self.program.settings.rules.mf_eight_bytes_have_18_digits()
            && p.size == 8
            && matches!(&*p.kind, Kind::Number(n) if matches!(n.repr, Repr::Wrapped { .. }) && n.scale == 0 && n.digits == Number::digits_held(8));
        if !is_one {
            return Ok(());
        }
        let place = format!("not supported: {}, PIC X(8) COMP-X or COMP-5, {how}, as it is not told whether it has 18 or 19 digits (HRLHLHPDF40Q)", p.name);
        match self.decide("UAR021", &place) {
            Ok(_eighteen) => Ok(()),
            Err(text) => error(node, text),
        }
    }

    /// Adds a MOVE. If one of the two is a group, the bytes are moved as they
    /// are, even if the other one is a number. Only JUSTIFIED still counts. A
    /// national group is like an item with its characters.
    pub fn move_to(&mut self, from: Operand, to: Vec<(Place, Rc<Tree>)>, s: &Tree) -> Result<()> {
        crate::when::has_one_receiver(self.turn.as_ref(), to.len(), s)?;
        let is_group = |l: &Self, p: &Place| {
            *p.kind == Kind::Text && p.part.is_none() && (l.result_is_group(p) == Some(true) || p.item.is_some_and(|i| l.owner(p).program.items[i].is_group()))
        };
        let raw = |p: &Place| match &*p.kind {
            Kind::Text | Kind::RightText => p.clone(),
            _ => Place { kind: Rc::new(Kind::Text), ..p.clone() },
        };
        let is_wide = |k: &Kind| k.is_national() || matches!(k, Kind::Dbcs(..));
        let is_signed_zoned = |p: &Place| crate::conditions::is_zoned(p) && matches!(&*p.kind, Kind::Number(n) if n.signed);
        let from_group = matches!(&from, Operand::Item(p) if is_group(self, p));
        let as_it_stands = match &from {
            Operand::Item(p) if self.ignores_picture_of(p, s) => Some(p.clone()),
            _ => None,
        };
        let mut has_digits_only = false;
        let mut moves: Vec<(Operand, Vec<Place>)> = Vec::new();
        let mut untold = Vec::new();
        for (place, node) in to {
            self.check_binary_to_characters(&from, &place, &node)?;
            // [MF] NCHAR: an alphanumeric literal gets its characters converted for an item of class NCHAR.
            let converted = self.nchar_literal(&from, &place, &node)?;
            let is_dbcs_move = converted.is_some() || self.check_micro_focus_dbcs_move(&from, &place, &node)?;
            let (from, place) = match &from {
                _ if is_dbcs_move => (converted.unwrap_or_else(|| from.clone()), place),
                Operand::Item(_) if from_group => (from.clone(), raw(&place)),
                Operand::Item(p) if is_wide(&place.kind) && self.is_plain_group(p) => (from.clone(), raw(&place)),
                // SIGNDISCARD of Micro Focus (GUID-FC4EC52A): the group is taken as an alphanumeric item.
                Operand::Item(p) if is_group(self, &place) && self.program.settings.sign_discard && is_signed_zoned(p) => (from.clone(), place),
                Operand::Item(p) if is_group(self, &place) || is_wide(&p.kind) && self.is_plain_group(&place) => {
                    (Operand::Item(raw(p)), place)
                }
                Operand::National(_) | Operand::Figurative(Figurative::AllNational(_)) if self.is_plain_group(&place) => {
                    (as_bytes(from.clone()), place)
                }
                _ => (from.clone(), place),
            };
            // [MF] DE-EDIT"1": the digits of an edited item as they stand, whatever its picture.
            let from = match (&as_it_stands, &from) {
                (Some(p), Operand::Item(q)) if p.kind == q.kind && is_number_for_de_edit(&place.kind) => {
                    has_digits_only = true;
                    self.digits_as_they_stand(p, &node)?
                }
                _ => from,
            };
            // With RM of Micro Focus characters go to a numeric item as to one which is alphanumeric and
            // justified right, filled with spaces on the left (BKCGCGRMCIS002F002 of Visual COBOL 8.0,
            // HRLHLHDRMF01U917). The pages show it for USAGE DISPLAY only.
            let is_characters = matches!(&from, Operand::Text(_)) || matches!(&from, Operand::Item(p) if matches!(&*p.kind, Kind::Text | Kind::RightText));
            let place = match &*place.kind {
                Kind::Number(_) if is_characters && self.program.settings.rm.is_some() => {
                    if !crate::conditions::is_zoned(&place) {
                        return error(&node, format!("not supported: moving characters to {} with RM, as it is not of USAGE DISPLAY", place.name));
                    }
                    Place { kind: Rc::new(Kind::RightText), ..place }
                }
                // [GC] A group moved to a COMP-5 number without a sign and decimals moves its bytes (GCX-005).
                Kind::Number(_) if from_group && self.is_native_number(&place) => self.bytes_of_native(&place),
                _ => place,
            };
            // [GC] Figurative constants moved to a COMP-5 number without a sign and decimals (GCX-064, 065).
            let (from, place) = if self.is_native_number(&place) {
                let is_mf = self.program.settings.rules.name == "GC+MF";
                let is_rm = self.program.settings.rules.name == "GC+RM";
                match &from {
                    Operand::Figurative(Figurative::Zero | Figurative::LowValue) => (Operand::Number(Decimal::new(0, 0), 1), place),
                    Operand::Figurative(Figurative::All(t)) if !t.is_empty() && t.iter().all(|b| *b == b'0') => {
                        (Operand::Number(Decimal::new(0, 0), 1), place)
                    }
                    Operand::Figurative(Figurative::All(t)) if !t.is_empty() => {
                        let has_non_digit = t.iter().any(|b| !b.is_ascii_digit());
                        if is_mf && has_non_digit {
                            (Operand::Number(Decimal::new(0, 0), 1), place)
                        } else {
                            let digits: String = t
                                .iter()
                                .map(|&b| {
                                    let c = if b.is_ascii_digit() { b - b'0' } else { b & 0x0F };
                                    b'0' + (c % 10)
                                })
                                .map(char::from)
                                .collect();
                            let text: String = digits.chars().cycle().take(38).collect();
                            match text.parse::<i128>() {
                                Ok(value) => (Operand::Number(Decimal::new(value, 0), 1), place),
                                Err(_) => (from.clone(), place),
                            }
                        }
                    }
                    Operand::Figurative(Figurative::HighValue | Figurative::Quote) if is_mf => (Operand::Number(Decimal::new(0, 0), 1), place),
                    Operand::Figurative(Figurative::HighValue | Figurative::Quote) => (from.clone(), self.bytes_of_native(&place)),
                    Operand::Figurative(Figurative::Space) if is_mf => (Operand::Number(Decimal::new(0, 0), 1), place),
                    Operand::Figurative(Figurative::Space) if is_rm => (from.clone(), self.bytes_of_native(&place)),
                    _ => (from.clone(), place),
                }
            } else {
                (from.clone(), place)
            };
            // [GC] A function of a COMP-5 number without a sign and decimals: its digits when moved to a number or to characters.
            let from = if let Operand::Function(call) = &from {
                if let Some((digits, _, _)) = self.native_function_item(call) {
                    let wants = !is_group(self, &place)
                        && matches!(&*place.kind, Kind::Text | Kind::RightText | Kind::Number(_) | Kind::Floating(_) | Kind::Edited(_) | Kind::NationalEdited(_));
                    if wants {
                        self.wrapped_native_function(call, digits, true).unwrap_or_else(|| from.clone())
                    } else {
                        from.clone()
                    }
                } else {
                    from.clone()
                }
            } else {
                from.clone()
            };
            let number = if is_dbcs_move { None } else { self.number_of_literal(&from, &place.name, &place.kind, place.size, s, &node)? };
            let from = number.unwrap_or(from);
            if !is_dbcs_move {
                check_move(&from, &place.name, &place.kind, &node)?;
            }
            let from = if from_group || is_dbcs_move { from } else { self.characters_as_cobc(from, &place, &node)? };
            // [GC] cobc 3.2 puts the characters of a literal which are not all digits there as they are, or half bytes of them.
            if let (Operand::Text(t), Kind::Number(n), cobaltite_rules::ZonedMoves::ByCharacters) = (&from, &*place.kind, self.rules.zoned_moves) {
                let keeps = matches!(n.repr, Repr::Zoned(SignPlace::First | SignPlace::Last) if n.scale <= 0) || matches!(n.repr, Repr::Packed | Repr::UnsignedPacked);
                if keeps && !t.iter().all(u8::is_ascii_digit) {
                    let text = format!(
                        "not supported: moving to {} a nonnumeric literal whose characters are not all digits: cobc 3.2 makes no number of \
                         them there, as it does of an item with these characters",
                        place.name
                    );
                    return error(&node, text);
                }
            }
            if !matches!(&*place.kind, Kind::Number(_) | Kind::Floating(_)) && place.kind.numeric_editing().is_none() {
                if let Operand::Item(p) = &from {
                    self.digits_of_eight_bytes(p, "moved to characters", &node)?;
                }
            }
            if place.kind.is_national() {
                self.check_characters(&from, &node)?;
            }
            if let (Kind::Dbcs(None, ..), Operand::Item(p)) = (&*place.kind, &from) {
                if place.part.is_none() && p.part.is_none() && p.size < place.size {
                    let text = "as it is not known which spaces DBCS items have";
                    return error(&node, format!("not supported: moving the shorter {} to {}, {text}", p.name, place.name));
                }
            }
            // Literals only with the same bytes, as one converted for NCHAR has others, and numbers with the same value, as ALL
            // is another one for each size.
            let kind = |o: &Operand| match o {
                Operand::Item(p) => (Some(p.kind.clone()), None, None),
                Operand::Text(t) | Operand::Figurative(Figurative::All(t)) => (None, Some(t.clone()), None),
                Operand::Number(n, digits) => (None, None, Some((n.value, n.scale, *digits))),
                _ => (None, None, None),
            };
            let mut place = place;
            if self.program.settings.return_code_untold && self.is_return_code(&place) {
                if let Some(number) = self.check_untold_return_code(&from, from_group, &node, s)? {
                    untold.push((number.clone(), std::mem::replace(&mut place, number), node.clone()));
                }
            }
            match moves.last_mut().filter(|m| kind(&m.0) == kind(&from)) {
                Some(last) => last.1.push(place),
                None => moves.push((from, vec![place])),
            }
        }
        // The sending item is found once, before the first of them (`when.rs`).
        let first = match &from {
            Operand::Item(p) if self.sender.is_none() && self.is_sent_from_copy(p, moves.iter().map(|m| m.1.len()).sum()) => {
                let all: Vec<Place> = moves.iter().flat_map(|m| m.1.iter().cloned()).collect();
                self.copy_sender(p, &all[..all.len() - 1], s)?;
                0
            }
            _ => usize::from(moves.len() > 1),
        };
        if let (Operand::Item(p), true) = (&from, moves.len() > 1) {
            let is_text = |o: &Operand| matches!(o, Operand::Item(q) if matches!(&*q.kind, Kind::Text | Kind::RightText));
            let mut changed: Vec<Place> = Vec::new();
            for (n, (from, to)) in moves.iter().enumerate() {
                if n > 0 && is_text(from) && self.is_sent_once(p) {
                    to.iter().try_for_each(|t| self.check_within_sender(p, &changed, t, s))?;
                }
                if n + 1 < moves.len() {
                    changed.extend(to.iter().cloned());
                }
            }
            if self.sender.is_none() {
                self.hold_sender(&from, &changed, s)?;
            }
        }
        // The first one takes it where it is, if it is not always copied.
        for (from, _) in moves.iter_mut().skip(first) {
            if let Operand::Item(p) = from {
                *p = self.sent_now(p.clone());
            }
        }
        if let Some(p) = as_it_stands.filter(|_| has_digits_only) {
            let text = not_all_digits(&p.name, &self.program.settings.rules.unspecified);
            let digits: Vec<u8> = (b'0'..=b'9').map(cobaltite_runtime::charset::local).collect();
            let place = Place { kind: Rc::new(Kind::Text), ..self.sent_now(p) };
            self.when(Condition::Not(Box::new(Condition::Characters(place, digits.into()))), s, |l| l.add(Operation::Fail(text), s));
        }
        for (from, to) in moves {
            self.add(Operation::Move { from, to }, s);
        }
        for (number, place, node) in untold {
            self.move_to(Operand::Item(number), vec![(place, node)], s)?;
        }
        Ok(())
    }

    /// [MF] Stops the run at a MOVE of a number beyond 4 bytes to RETURN-CODE where it is not told whether it has 4 or 8
    /// (HRCDRHCDIR5S). An arithmetic statement stops there anyway, as its result does not fit in the bytes of the target.
    /// Characters are a number only once they are moved: then it gives a temporary which gets them first, and from which
    /// RETURN-CODE gets the number. A group gives its bytes as they are, 4 or 8 of them, so it is refused.
    fn check_untold_return_code(&mut self, from: &Operand, is_group: bool, node: &Tree, s: &Tree) -> Result<Option<Place>> {
        let beyond = || address_untold("a RETURN-CODE which does not fit in 4 bytes");
        // What is after the point is cut off, so these are the first numbers which do not fit.
        let (low, high) = (Decimal::new(i32::MIN as i128 - 1, 0), Decimal::new(i32::MAX as i128 + 1, 0));
        let characters = match from {
            Operand::Number(n, _) => {
                if n.compare(low).is_le() || n.compare(high).is_ge() {
                    self.add(Operation::Fail(beyond()), s);
                }
                return Ok(None);
            }
            // ZERO; `check_move` refuses the others.
            Operand::Figurative(_) => return Ok(None),
            Operand::Item(p) if is_group => {
                return error(node, address_untold(&format!("moving the group {} to RETURN-CODE, which gets 4 or 8 of its bytes", p.name)));
            }
            Operand::Item(p) if matches!(&*p.kind, Kind::Number(_) | Kind::Floating(_)) => {
                // Fewer digits always fit.
                if p.size > 1 {
                    let sent = self.sent_now(p.clone());
                    let is = |relation, limit| Condition::Numbers(Expression::Item(sent.clone()), relation, Expression::Number(limit));
                    let is_beyond = Condition::Or(Box::new(is(Relation::LessOrEqual, low)), Box::new(is(Relation::GreaterOrEqual, high)));
                    self.when(is_beyond, s, |l| l.add(Operation::Fail(beyond()), s));
                }
                return Ok(None);
            }
            // Its picture has no more digits than a number can have. With DE-EDIT"1" each character is one.
            Operand::Item(p) if p.kind.numeric_editing().is_some() => Some(if self.ignores_picture_of(p, s) { p.size } else { 1 }),
            Operand::Item(p) => Some(if p.kind.is_wide() { p.size / 2 } else { p.size }),
            Operand::Text(t) => Some(t.len()),
            Operand::National(t) => Some(t.len() / 2),
            Operand::Function(_) => None,
        };
        if characters.is_none_or(|n| n > UNTOLD_DIGITS as usize) {
            let what = format!("moving characters to RETURN-CODE which can be more than {UNTOLD_DIGITS}");
            return error(node, address_untold(&what));
        }
        Ok(Some(self.untold_return_code()))
    }

    /// A number with room for what goes to RETURN-CODE where its size is not told.
    fn untold_return_code(&mut self) -> Place {
        let number = Number { repr: Repr::Packed, digits: UNTOLD_DIGITS, scale: 0, signed: true, signs: Signs::Ascii };
        Place { kind: Rc::new(Kind::Number(number)), ..self.temporary(crate::RETURN_CODE_NUMBER, UNTOLD_DIGITS as usize / 2 + 1) }
    }

    /// [MF] The edited item `p` as the sender of a MOVE to a number or an edited number with DE-EDIT"1", which "ignores the
    /// PICTURE clause of the sending field" (HRCDRHCDIR2K): the unsigned integer whose digits it holds. What it does with
    /// other characters is not told, the point UDI033: refused here where the picture always has one, and else when the MOVE
    /// runs (`move_to`).
    fn digits_as_they_stand(&self, p: &Place, node: &Tree) -> Result<Operand> {
        let refused = |why: &str| error(node, self.de_edit_refusal(&format!("not supported: moving {} with DE-EDIT\"1\", {why}", p.name)));
        match &*p.kind {
            Kind::Edited(e) if !e.can_be_all_digits() => refused("as its picture always has a character which is no digit"),
            Kind::Edited(_) if p.size > 38 => refused("as it has more than 38 digits"),
            Kind::Edited(e) => Ok(Operand::Item(Place { kind: Rc::new(Kind::Edited(e.clone().with_digits_as_they_stand())), ..p.clone() })),
            // A national edited item is refused for Micro Focus before this (`national.rs`).
            _ => unreachable!("an edited item of Micro Focus"),
        }
    }

    /// [MF] Whether `p` is an edited number which the statement `s` takes with DE-EDIT"1".
    pub fn ignores_picture_of(&self, p: &Place, s: &Tree) -> bool {
        p.kind.numeric_editing().is_some() && self.program.settings_at(s).de_edit_ignores_picture
    }

    /// The refusal of the point UDI033 at `place`: it has no value which a level could accept.
    pub fn de_edit_refusal(&self, place: &str) -> String {
        crate::syntax::refused_point(cobaltite_rules::unspecified::registry().decide("UDI033", &self.program.settings.rules.unspecified), place)
    }

    fn set(&mut self, s: &Rc<Tree>) -> Result<()> {
        if self.set_outside(s)? {
            return Ok(());
        }
        let mut targets = Vec::new();
        for n in nodes(s) {
            match n.name().unwrap_or_default() {
                "qualifiedDataName" | "identifier" | "addressOf" => targets.push(n),
                // [MF] AS typedef-name-1 after a typed pointer only tells the type, which the
                // analysis checks (USAGE, orn0QZ4XgkL2ETAB_kfGIw of Visual COBOL 10.0).
                "pointerCoercion" => {}
                "to" => {
                    let value = only_of(&n, |c| !c.is_node_named("pointerCoercion"))?;
                    // Refused with its reason.
                    if value.is_node_named("concatenation") {
                        self.value(&value)?;
                    }
                    let targets = self.set_objects(std::mem::take(&mut targets), &value, s)?;
                    let targets = self.set_pointers(targets, &value, s)?;
                    let mut sent = None;
                    for t in &targets {
                        self.set_to(t, &value, &targets, &mut sent, s)?;
                    }
                }
                "up" | "down" => {
                    let value = only(&n)?;
                    let mut by = self.integer_operand(&value)?;
                    let operator = if n.is_node_named("up") { Operator::Add } else { Operator::Subtract };
                    let targets = std::mem::take(&mut targets);
                    self.hold_set_value(&mut by, &targets, s)?;
                    for t in targets {
                        if self.move_pointer(&t, &by, &value, n.is_node_named("down"), s)? {
                            continue;
                        }
                        let item = Target { place: self.place(&t, Length::Sent)?, rounded: false, node: None };
                        self.integer_receiver(&item.place, &t)?;
                        let sum = binary(operator, item.as_expression(&t)?, by.clone());
                        let packed = matches!(&*item.place.kind, Kind::Number(n) if matches!(n.repr, Repr::Packed | Repr::UnsignedPacked));
                        let adds = Unchecked::new(self.adds_single_integer(&by, operator == Operator::Subtract, packed, false));
                        self.assign_as(item.place, sum, adds, false, s);
                    }
                }
                "lastException" if self.rules.has_gnucobol_statuses => {
                    self.add(Operation::ForgetException, s);
                    return Ok(());
                }
                _ => return unsupported(s),
            }
        }
        if targets.is_empty() { Ok(()) } else { unsupported(s) }
    }

    /// The number which SET gives to index-names, index data items and pointers is taken once, before the first of `targets` is changed:
    /// "as it was at the beginning of the execution of the statement" (HRLHLHPDFC03; ANSI X3.23-1985, VI-128; Enterprise COBOL 6.4
    /// Language Reference, PDF p. 470). cobc 3.2 finds it again for each (design/shared-storage.md, 8).
    fn hold_set_value(&mut self, value: &mut Expression, targets: &[Rc<Tree>], s: &Rc<Tree>) -> Result<()> {
        if !self.finds_set_once() {
            return Ok(());
        }
        // The last one changes nothing which is used later. One which cannot be found is told at its turn.
        let but_last = &targets[..targets.len().saturating_sub(1)];
        let mut changed = Vec::new();
        for t in but_last {
            changed.extend(self.pointer_target(t).ok().flatten().or_else(|| self.place(t, Length::Sent).ok()));
        }
        self.hold_number_sent(value, &changed, s)
    }

    /// `targets`: all which get the value. `sent`: the number, from the first one on which gets it.
    fn set_to(&mut self, target: &Rc<Tree>, value: &Rc<Tree>, targets: &[Rc<Tree>], sent: &mut Option<Expression>, s: &Rc<Tree>) -> Result<()> {
        if let Some(number) = self.switch(target)? {
            let on = match value.name().unwrap_or_default() {
                "on" => true,
                "off" => false,
                _ => return unsupported(s),
            };
            self.switch_kind(target)?;
            self.add(Operation::Switch { number, on }, s);
            return Ok(());
        }
        if let Some(i) = self.condition_name(target) {
            // [MF] SET of a condition-name of an external floating-point item: FALSE no page tells; TRUE moves its value
            // by the MOVE rules (HRLHLHPDF40R, HRLHLHPDF60I).
            if value.name() == Some("false") {
                let condition_item = self.around(i.0).map(|(_, l)| l.program.conditions[i.1].item);
                if condition_item.and_then(|id| self.around(i.0).and_then(|(_, l)| l.kind_of(id).ok())).is_some_and(|k| crate::external_float::is_external_float(&k)) {
                    let place = self.conditional_variable(target, i, Length::Received)?;
                    let which = upper(target);
                    let item = place.item.and_then(|id| self.owner(&place).program.items[id].name.clone()).unwrap_or_else(|| place.name.clone());
                    return error(target, format!(
                        "not yet: SET {which} TO FALSE, where {which} is defined on the external floating-point item {item}: no page tells which bytes make it false"
                    ));
                }
            }
            // The literal of the FALSE phrase is placed as that of the VALUE clause by TRUE ([MF] HRLHLHPDFC03; Enterprise COBOL 6.4
            // Language Reference, format 4 of SET; RM/COBOL 12 Language Reference, pp. 406 and 408; cobc 3.2 moves it). It has to be there. It is no syntax of
            // the standard of 1985, which only `strict` tells.
            let first = match value.name().unwrap_or_default() {
                "true" => self.condition_values(i)?.into_iter().next(),
                "false" => match self.false_condition_value(i)? {
                    None => return error(target, format!("{} has no FALSE phrase in its VALUE clause, and cannot be set to FALSE", text_of(target))),
                    literal => literal,
                },
                _ => None,
            };
            let Some(mut first) = first else { return unsupported(s) };
            // A group with the number of its occurrences in it is a receiving item here (HRLHLHPDF40F; Enterprise COBOL 6.4 Language
            // Reference, p. 205; cobc 3.2, measured).
            let mut place = self.conditional_variable(target, i, Length::Received)?;
            // [MF] The boolean literal of the VALUE clause, or ZERO.
            if let Kind::Bits(bits) = &*place.kind {
                self.fits_bits(&first.low, *bits, target)?;
                self.add(Operation::Move { from: first.low, to: vec![place] }, s);
                return Ok(());
            }
            // [MF] A DBCS literal or SPACE to an item of class DBCS, see `named_condition`.
            if matches!(*place.kind, Kind::Dbcs(Some(_), ..)) && (first.dbcs || matches!(first.low, Operand::Figurative(Figurative::Space))) {
                self.add(Operation::Move { from: first.low, to: vec![place] }, s);
                return Ok(());
            }
            if self.rules.sets_like_value {
                // A numeric literal is moved here, and not what `condition_values` has edited, for the point of BLANK WHEN ZERO.
                if let Some(Ok(number @ Operand::Number(..))) = self.around(i.0).map(|(_, there)| there.literal_of_condition(&first.node)) {
                    first.low = number;
                }
                self.zero_with_blanks(&place, &first.low, target)?;
                if let Some(kind) = kind_for_value(&place.kind, &first.low) {
                    place.kind = Rc::new(kind);
                }
            }
            let target_name = match crate::external_float::place_external_float(&place) {
                true => place.item.and_then(|id| self.owner(&place).program.items[id].name.clone()).unwrap_or_else(|| place.name.clone()),
                false => place.name.clone(),
            };
            check_move(&first.low, &target_name, &place.kind, target)?;
            if place.kind.is_national() {
                self.check_characters(&first.low, target)?;
            }
            self.add(Operation::Move { from: first.low, to: vec![place] }, s);
            return Ok(());
        }
        let place = self.place(target, Length::Sent)?;
        if !matches!(&*place.kind, Kind::Number(_)) {
            return unsupported(s);
        }
        let number = match sent {
            Some(number) => number.clone(),
            None => {
                let mut number = self.number_of(self.number_value(value)?, value)?;
                self.hold_set_value(&mut number, targets, s)?;
                sent.insert(number).clone()
            }
        };
        self.assign(place, number, s);
        Ok(())
    }

    /// [MF] The numeric literal 0 for a numeric-edited item with BLANK WHEN ZERO: "the same as if the numeric literal were
    /// moved", and "independent of any BLANK WHEN ZERO", both of the VALUE clause (HRLHLHPDF40R).
    fn zero_with_blanks(&self, place: &Place, literal: &Operand, node: &Rc<Tree>) -> Result<()> {
        let is_zero = matches!(literal, Operand::Number(n, _) if n.is_zero()) && matches!(*place.kind, Kind::Edited(_) | Kind::NationalEdited(_));
        let is_blank = || place.item.is_some_and(|i| self.owner(place).program.items[i].blank_when_zero);
        if !is_zero || !self.program.settings.rules.has_point("UDT061") || !is_blank() {
            return Ok(());
        }
        // The place has the name of the condition.
        let name = place.item.and_then(|i| self.owner(place).program.items[i].name.as_deref()).unwrap_or("FILLER");
        let what = format!("not supported: SET of a condition-name of {name}, which has BLANK WHEN ZERO, with the numeric literal 0");
        self.decide("UDT061", &what).map(|_| ()).or_else(|text| error(node, text))
    }

    /// What DISPLAY shows of an item, or of what a function gives.
    pub(crate) fn displayed(&self, node: &Rc<Tree>) -> Result<Operand> {
        // [MF] "converted to USAGE DISPLAY" (HRLHLHPDF80D): a character for each bit.
        if let Some(place) = self.bits_place(node)? {
            return Ok(Operand::Item(place));
        }
        if let Some(boolean) = self.boolean_function(node, false)? {
            return Ok(boolean);
        }
        match self.value(node)? {
            Value::Operand(mut o) => {
                // The length of something.
                if let Operand::Number(..) = &o {
                    self.can_show_number(&text_of(node), node)?;
                }
                if let Operand::Function(call) = &o {
                    if matches!(call.function, crate::TextFunction::Trim { .. }) {
                        if let Some(Given::One(Operand::Item(p))) = call.arguments.first().filter(|a| {
                            matches!(a, Given::One(Operand::Item(p)) if p.part.is_none() && self.item_is_native_number(p))
                        }) {
                            return error(node, format!("not supported: DISPLAY of TRIM of {}, a binary number, as the digits which it shows depend on the bytes which are left; MOVE it to an item first", p.name));
                        }
                    }
                    if let Some((_, display, _)) = self.native_function_item(call) {
                        if let Some(wrapped) = self.wrapped_native_function(call, display, false) {
                            o = wrapped;
                        }
                    }
                }
                self.can_show(&o, node)?;
                Ok(self.shown(o))
            }
            Value::Address(a) => self.displayed_address(a, node),
            // MAX of numbers and the like, for a dialect in which no page tells what is shown of a number.
            Value::Expression(_) if self.unknown.has_point("run.display-numbers") && !self.knows("run.arithmetic") => {
                self.can_show_number(&text_of(node), node)?;
                Err(self.unknown_rule("run.arithmetic", "it has a function", node))
            }
            // Its Language Reference only has those with characters there.
            Value::Expression(_) if !self.rules.is_exact() => {
                error(node, "not supported: DISPLAY of a function which gives a number, for IBM and Micro Focus")
            }
            Value::Expression(e) => self.displayed_number(e, node),
        }
    }

    /// MAX and the like are one of their arguments, and shown like that.
    fn displayed_number(&self, mut value: Expression, node: &Rc<Tree>) -> Result<Operand> {
        let wanted = decimals(&value);
        shape(&mut value, wanted, most_digits(&self.rules));
        let call = match value {
            Expression::Function(call) => call,
            value => return Ok(shown_by(TextFunction::ShownNumber, Vec::new(), Some(value))),
        };
        let place = match call.function {
            NumberFunction::Maximum => Some(NumberFunction::PlaceOfMaximum),
            NumberFunction::Minimum => Some(NumberFunction::PlaceOfMinimum),
            NumberFunction::Absolute => None,
            // It is one of them if there is not an even number.
            NumberFunction::Median => Some(NumberFunction::Median),
            _ => return Ok(shown_by(TextFunction::ShownNumber, Vec::new(), Some(Expression::Function(call)))),
        };
        let mut arguments = Vec::new();
        for (n, node) in call.numbers.iter().zip(self.arguments_in(node)?) {
            arguments.push(match n {
                Given::Every(every) => Given::Every(every.clone()),
                Given::One(_) => Given::One(match self.value(&node)? {
                    Value::Operand(Operand::Number(..)) => self.shown_literal(&node)?,
                    Value::Operand(o) => {
                        self.can_show(&o, &node)?;
                        self.shown(o)
                    }
                    Value::Expression(e) => self.displayed_number(e, &node)?,
                    Value::Address(_) => return unsupported(&node),
                }),
            });
        }
        Ok(match place {
            None => shown_by(TextFunction::ShownAbsolute, arguments, None),
            Some(function) => {
                let number = Expression::Function(Box::new(NumberCall { function, ..*call }));
                shown_by(TextFunction::ShownArgument, arguments, Some(number))
            }
        })
    }

    /// The item which describes the place, unless it is a part of one: of a level 66 which renames one item, that one.
    fn item_described(&self, place: &Place) -> Option<&sem::DataItem> {
        let items = &self.owner(place).program.items;
        let mut item = &items[place.item.filter(|_| place.part.is_none())?];
        while let Some((first, _)) = item.renames.filter(|(first, last)| first == last) {
            item = &items[first];
        }
        Some(item)
    }

    /// Whether the place is an item declared COMP-5 (or COMPUTATIONAL-5), also with the number of its bytes, whatever its bytes look like.
    fn is_comp_5(&self, place: &Place) -> bool {
        self.item_described(place).is_some_and(|i| i.usage == sem::Usage::NativeBinary)
    }

    /// Whether it is known what DISPLAY shows of an item.
    fn can_show(&self, operand: &Operand, node: &Rc<Tree>) -> Result<()> {
        let Operand::Item(place) = operand else { return Ok(()) };
        if let Kind::Object = &*place.kind {
            return error(node, format!("{} is an object reference, which DISPLAY cannot show", place.name));
        }
        // [MF] With the DBCS directive a DBCS item can be where an alphanumeric one can (HRLHLHDBCS01S010),
        // so DISPLAY shows its bytes, in the code page of the source.
        if operand.is_dbcs() && operand.dbcs_space().is_none() {
            return error(node, format!("not supported: DISPLAY of {}, as the code page of DBCS characters is not known", place.name));
        }
        // Without the rule only a zoned number without a sign and without P is shown. Its bytes are its digits,
        // which DISPLAY of RM/COBOL shows as they are (LRM pp. 301, 306), and so does the value which the run
        // has without the rule, `micro-focus` (`SELDOM_NEEDED`); `readable` would put in a decimal point.
        // Not where the rule is a point: no page of Hitachi tells what is shown of any number (URR070).
        if let Kind::Number(n) = &*place.kind {
            self.can_show_number(&place.name, node)?;
            if !self.knows("run.display-numbers") && !(matches!(n.repr, Repr::Zoned(_)) && !n.signed && n.scale >= 0) {
                let why = format!("{} is a number which has a sign, is not of USAGE DISPLAY or has P in its picture", place.name);
                return Err(self.unknown_rule("run.display-numbers", &why, node));
            }
        }
        // [MF] HRLHLHPDF80D converts it "to USAGE DISPLAY with separate sign", and nothing tells the form of COMP"UNPACKED".
        if self.rules.shown.follows_micro_focus() && matches!(&*place.kind, Kind::Number(n) if n.signed && n.signs == Signs::Unpacked) {
            let what = format!("not supported: DISPLAY of {}, as it is not known what is shown of COMP with COMP\"UNPACKED\" and a sign (the rule run.display-numbers)", place.name);
            return error(node, crate::syntax::refused_point(cobaltite_rules::unspecified::registry().decide("UDT049", &self.program.settings.rules.unspecified), &what));
        }
        // [MF] The sign and the order of the bytes are "the only differences between" COMP-X and COMP-5 (bhx1742953021833, HRLHLHCLANU943),
        // so without a sign it is shown as COMP-5. With the highest byte first (run.byte-order big-endian, as on SPARC) COMP-5 has the bytes
        // of COMP-X, so its usage tells them apart; COMP-5 is shown by run.display-comp-5. Asked before DISPSIGN, whose values do not help it.
        let is_comp_x = |n: &Number| n.repr == Repr::Wrapped { is_little: false } && !self.is_comp_5(place);
        if self.rules.shown.follows_micro_focus() && matches!(&*place.kind, Kind::Number(n) if n.signed && is_comp_x(n)) {
            return error(node, format!(
                "not supported: DISPLAY of {}, COMP-X with a sign, which the page does not allow (HRLHLHCLANU943); leave the S out of its picture, or \
                 describe it as COMP-5",
                place.name
            ));
        }
        // [MF] With DISPSIGN of the dialects of the IBM mainframe the place of the sign is told, but for these (GUID-D16C5A95).
        let by_dispsign = matches!(self.rules.shown, Shown::MicroFocusCompat | Shown::MicroFocusSep);
        if let Kind::Number(n) = &*place.kind {
            // Numbers of other usages are converted to USAGE DISPLAY first (HRLHLHPDF80D), which has the sign as SIGN tells it.
            let signs = match n.repr {
                Repr::Zoned(SignPlace::Leading | SignPlace::Trailing) => None,
                Repr::Zoned(_) => Some(n.signs),
                _ => Some(self.signs(Repr::Zoned(SignPlace::Last))),
            };
            let unspecified = &self.program.settings.rules.unspecified;
            // [MF] With a directive or dialect of the mainframe and no DISPSIGN, KB 2315 of the vendor speaks against the page.
            let is_packed_compat = self.rules.shown.has_comp_3_as_compat() && n.signed && n.repr == Repr::Packed;
            if is_packed_compat {
                let what = format!(
                    "not supported: DISPLAY of {}, COMP-3 with a sign, with a directive or dialect of the IBM mainframe, as the vendor tells that the sign \
                     is not shown there (KB 2315), and its book that it is a separate one (HRLHLHPDF80D); MOVE it to an item of USAGE DISPLAY or an \
                     edited one and show that",
                    place.name
                );
                self.decide("UDT078", &what).map(|_| ()).or_else(|text| error(node, text))?;
            }
            let is_compat = is_packed_compat || self.rules.shown == Shown::MicroFocusCompat;
            if is_compat && n.signed && signs.is_some_and(|s| !s.in_positive_digits()) {
                let (by, remedy) = match is_packed_compat {
                    true => (" as with DISPSIGN\"COMPAT\", which UDT078 takes,", "SIGN\"EBCDIC\""),
                    false if self.program.settings.rules.mf_has_dispsign_rocket() => (" with DISPSIGN\"COMPAT\"", "SIGN\"EBCDIC\", DISPSIGN\"SEP\" or DISPSIGN\"ROCKET\""),
                    false => (" with DISPSIGN\"COMPAT\"", "SIGN\"EBCDIC\" or DISPSIGN\"SEP\""),
                };
                let what = format!(
                    "not supported: DISPLAY of {}{by} and SIGN\"ASCII\": the sign is shown unformatted, as on the mainframe (GUID-D16C5A95), \
                     and the page does not tell whether as the byte which it is here or as the letter which it is there; with {remedy} it is known",
                    place.name
                );
                return error(node, crate::syntax::refused_point(cobaltite_rules::unspecified::registry().decide("UDI076", unspecified), &what));
            }
            if self.rules.shown == Shown::MicroFocusSep && n.signed && matches!(n.repr, Repr::Zoned(SignPlace::Trailing)) {
                let what = format!(
                    "not supported: DISPLAY of {}, which has SIGN TRAILING SEPARATE, with DISPSIGN\"SEP\": the page has the sign always in front \
                     (GUID-D16C5A95), and the Cumulative Changes of 12.0 (p. 28) have it in front or at the end by the data definition",
                    place.name
                );
                return error(node, crate::syntax::refused_point(cobaltite_rules::unspecified::registry().decide("UDI077", unspecified), &what));
            }
        }
        let unknown = match &*place.kind {
            Kind::Number(n) => match n.repr {
                Repr::Decimal if !by_dispsign => n.signed.then_some("COMP-2 with COMP2\"DECIMAL\" and a sign"),
                Repr::Integer { .. } if place.name != "RETURN-CODE" => Some("special registers"),
                _ => None,
            },
            _ => None,
        };
        if let (true, Some(what)) = (self.rules.shown.follows_micro_focus(), unknown) {
            return error(node, format!(
                "not supported: DISPLAY of {}, as it is not known what is shown of {what} (the rule run.display-numbers)",
                place.name
            ));
        }
        // What no page settles. A number of USAGE DISPLAY is shown as it is without a sign and with a separate one; where a sign goes which is
        // in a digit is told from 11.0 on (its release notes, p. 9; gwe1742953112886_2 of 12.0; HRLHLHPDF80D has "separate sign"). COMP-5 with a sign is printed with 5
        // digits for S9(4) (16-bit `int`, 12.2.1.3 of prh2cp of Object COBOL 4.1) and with 10 for S9(9) (kft1742952402734,
        // vlkfnvUf_D5mIsajCK~khA). COMP-X is shown as COMP-5 without a sign, and of one byte a page prints it: "013" of PIC X COMP-X with 13
        // (mzy1742953323607). At 3.0 a dialect of the mainframe has an included sign as it is stored (its release notes, 2879364).
        match &*place.kind {
            Kind::Number(n) if matches!(n.repr, Repr::Zoned(_)) && self.rules.shown.follows_micro_focus() => {
                let is_in_digit = n.signed && !matches!(n.repr, Repr::Zoned(SignPlace::Leading | SignPlace::Trailing));
                let is_told = self.rules.shown == Shown::MicroFocusAsStored || self.program.settings.rules.mf_page_places_included_sign();
                if is_in_digit && !is_told {
                    self.uses_unsettled("run.display-numbers");
                }
            }
            Kind::Number(n) if matches!(n.repr, Repr::Native { .. } | Repr::Wrapped { .. }) => {
                let is_told = match is_comp_x(n) {
                    true => place.size == 1 && n.scale == 0 && n.digits_shown(1) == 2,
                    false => n.signed && n.scale == 0 && matches!(n.digits, 4 | 9),
                };
                if !is_told {
                    self.uses_unsettled("run.display-comp-5");
                }
            }
            // RETURN-CODE too, which is shown as COMP is.
            Kind::Number(_) | Kind::Floating(_) => self.uses_unsettled("run.display-numbers"),
            // [MF] An external floating-point item shows its stored bytes (HRLHLHPDF40G).
            Kind::ExternalFloat(_) => {}
            _ => {}
        }
        match &*place.kind {
            // These would be shown as an integer with the lowest byte first.
            Kind::Number(Number { repr: Repr::Native { is_little: false }, .. }) if self.rules.shows_native_integers => error(
                node,
                format!("not supported: DISPLAY of {}, as COMP-5 with the highest byte first is not shown as an integer", place.name),
            ),
            Kind::Number(Number { repr: Repr::Native { .. }, .. }) => self.needs("run.display-comp-5", node),
            _ => Ok(()),
        }
    }

    /// The same for a number which is no item, or an item of any description: refused where `run.display-numbers` is a point which the
    /// policy refuses.
    pub(crate) fn can_show_number(&self, what: &str, node: &Tree) -> Result<()> {
        match self.unknown.is_refused("run.display-numbers") {
            true => Err(self.unknown_rule("run.display-numbers", &format!("{what} is a number"), node)),
            false => Ok(()),
        }
    }

    /// What DISPLAY shows of an item.
    pub(crate) fn shown(&self, operand: Operand) -> Operand {
        match operand {
            // The length of something.
            Operand::Number(n, digits) => {
                Operand::Text(format!("{:0width$}", n.value, width = digits as usize).bytes().map(cobaltite_runtime::charset::local).collect())
            }
            Operand::Item(p) if self.rules.shows_native_integers => match &*p.kind {
                Kind::Number(n) if n.repr == (Repr::Native { is_little: true }) => {
                    let digits = cobaltite_runtime::binary_digits(p.size) as u32;
                    let n = Number { repr: Repr::Integer { is_little: true }, digits, scale: 0, signed: n.signed, signs: Signs::Ascii };
                    Operand::Item(Place { kind: Rc::new(Kind::Number(n)), ..p })
                }
                _ => Operand::Item(p),
            },
            other => other,
        }
    }

    fn display(&mut self, s: &Rc<Tree>, context: Context) -> Result<()> {
        if self.display_window(s)? || self.display_on_screen(s)? || self.display_outside(s, context)? {
            return Ok(());
        }
        let (mut items, mut newline, mut to_errors) = (Vec::new(), true, false);
        let (mut then, mut to_console) = (None, false);
        let mut file = match s.child_named("uponClause") {
            None => self.output_file("DISPLAY without UPON", s)?,
            Some(_) => None,
        };
        for p in parts(s) {
            let n = match p {
                Part::Word(w) if w == "DISPLAY" => continue,
                Part::Word(_) => return unsupported(s),
                Part::Node(n) => n,
            };
            match n.name().unwrap_or_default() {
                "identifier" | "concatenation" => items.push(self.displayed(&n)?),
                // [MF] The pointer of Pointer Dereferencing, which is in the name before it.
                "dtAtPositioning" if self.is_dereferencing_at(&n) => {}
                "literal" => match self.shown_varying_length(&n, s)? {
                    Some(shown) => items.push(shown),
                    None => items.push(self.shown_literal(&n)?),
                },
                "withNoAdvancing" => newline = false,
                "uponClause" => match self.device(&only(&n)?)?.as_str() {
                    "CONSOLE" => to_console = true,
                    "SYSOUT" => file = self.output_file("DISPLAY UPON SYSOUT", s)?,
                    // They are not named by the page of OUTDD.
                    "SYSLIST" | "SYSLST" => {}
                    "STDOUT" | "PRINT" | "PRINTER" | "PRINTER-1" | "ALTERNATE-CONSOLE" => {}
                    "SYSERR" | "STDERR" => to_errors = true,
                    _ => return unsupported(&n),
                },
                "end" => {}
                "onException" | "notOnException" if !self.taken.iter().any(|t| Rc::ptr_eq(t, &n)) => {
                    self.needs("run.on-exception-after-display", &n)?;
                    if !self.rules.display_has_exceptions {
                        return unsupported(s);
                    }
                    // There is never one here.
                    if n.is_node_named("notOnException") {
                        then = Some(part(&n, "nestedStatements")?);
                    }
                }
                "notOnException" => {}
                _ => return unsupported(s),
            }
        }
        // cobc -std=acu shows these on the screen (console-is-crt, rules GC+ACU), which was not measured.
        if self.rules.screens == crate::Screens::ConsoleIsCrt && (to_console || s.child_named("uponClause").is_none()) {
            return error(s, "not supported: DISPLAY without UPON or UPON CONSOLE, which is on the screen with console-is-crt (rules GC+ACU), and that was not measured".to_string());
        }
        // Elsewhere national characters are written as they are stored.
        if to_console {
            items = items.into_iter().map(|o| if o.is_national() { display_of(o) } else { o }).collect();
        }
        self.add(Operation::Display { items, newline, to_errors, file }, s);
        if then.is_some() {
            self.branch(Condition::Always(true), then, None, s, context);
        }
        Ok(())
    }

    // -- arithmetic ----------------------------------------------------------

    fn round(&self, target: &mut Target, node: &Tree) -> Result<()> {
        // It has no effect then.
        if target.place.is_float() && self.rules.is_limited() {
            return Ok(());
        }
        // [MF] "In a floating-point arithmetic operation, the ROUNDED phrase is treated as documentary; the result of a
        // floating-point operation is always rounded" (HRLHLHDPF60R): as every such receiver.
        if is_floating(&target.place) && self.rules.precision == cobaltite_rules::Precision::Forty {
            target.rounded = true;
            return Ok(());
        }
        if is_floating(&target.place) {
            return error(node, format!("not supported: ROUNDED for {}, which is in floating point", target.place.name));
        }
        target.rounded = true;
        Ok(())
    }

    /// The targets in `node`, with their ROUNDED.
    fn targets(&self, node: &Rc<Tree>) -> Result<Vec<Target>> {
        let mut out: Vec<Target> = Vec::new();
        for p in parts(node) {
            match p {
                Part::Node(n) if matches!(n.name(), Some("identifier" | "qualifiedDataName" | "managedExpression")) => {
                    let place = self.place(&n, Length::Sent)?;
                    // An external floating-point item is refused by `compute_for`, with the statement's words.
                    if !matches!(&*place.kind, Kind::Number(_) | Kind::Floating(_) | Kind::ExternalFloat(_)) && place.kind.numeric_editing().is_none() {
                        return error(&n, format!("{} is not a number", place.name));
                    }
                    // [MF] Whether a COMP-1 or COMP-2 item can get the value is asked where that is known: `floating_receivers`.
                    let is_asked_later = self.floats_by_statement.get() || self.rules.precision == cobaltite_rules::Precision::Forty;
                    if !(is_asked_later && is_floating(&place)) {
                        crate::operands::can_compute_with(&self.rules, self, &place, &n)?;
                    }
                    out.push(Target { place, rounded: false, node: Some(n.clone()) });
                    if self.rounds_all.get() {
                        self.round(out.last_mut().expect("it was pushed"), node)?;
                    }
                }
                Part::Word(w) if w == "ROUNDED" => match out.last_mut() {
                    Some(last) => self.round(last, node)?,
                    None => return unsupported(node),
                },
                Part::Word(_) => {}
                Part::Node(_) if node.is_node_named("computeStatement") => break,
                Part::Node(_) => return unsupported(node),
            }
        }
        Ok(out)
    }

    /// [MF] Asks the point UAR001 for the COMP-1 and COMP-2 items among the receivers of an arithmetic statement: not where
    /// `value` replaces what is in one and is stored alike by every reading of the pages (`floating_stores.rs`), nor where it is
    /// such an item alone (`float_alone`): the only one without an operation, whose sender was asked for in any other statement.
    fn floating_receivers(&self, s: &Rc<Tree>, value: &Expression, targets: &[Target], update: Update) -> Result<()> {
        let copied = match value {
            Expression::Negate(e) => e,
            e => e,
        };
        let is_copy = matches!(update, Update::Replace) && matches!(copied, Expression::Item(p) if is_floating(p));
        if self.rules.precision != cobaltite_rules::Precision::Forty || is_copy {
            return Ok(());
        }
        for t in targets.iter().filter(|t| is_floating(&t.place)) {
            if !matches!(update, Update::Replace) || !self.stores_alike(value, &t.place, has_floating_literal(s)) {
                crate::operands::can_compute_with(&self.rules, self, &t.place, t.node.as_ref().unwrap_or(s))?;
            }
        }
        Ok(())
    }

    /// The operands right in `node`: those before TO, FROM and so on.
    fn addends(&self, node: &Rc<Tree>) -> Result<Vec<Expression>> {
        let is_operand = |n: &Rc<Tree>| matches!(n.name(), Some("identifier" | "literal"));
        nodes(node).iter().filter(|n| is_operand(n)).map(|n| {
            let value = self.number_value(n)?;
            if matches!(value, Value::Operand(Operand::Figurative(Figurative::Zero))) { Ok(figurative_zero()) } else { self.computed_of(value, n) }
        }).collect()
    }

    /// The items of two groups which have the same names, as the program sees them. All have the subscripts of their group, which
    /// [`Self::hold_groups`] keeps.
    fn corresponding(&self, from: &Rc<Tree>, to: &Rc<Tree>, s: &Tree) -> Result<Vec<(Place, Place)>> {
        let group = |node: &Rc<Tree>| {
            let name = self.name(node)?;
            let target = self.resolved(&name.node)?;
            match target {
                Some(sem::Target { program, definition: Definition::Item(i) }) if name.modifier.is_none() => {
                    let Some((_, l)) = self.around(program) else { return unsupported(node) };
                    if !l.program.items[i].is_group() {
                        return error(node, format!("{} is not a group", text_of(node)));
                    }
                    Ok((name, l.program, program, i))
                }
                _ => unsupported(node),
            }
        };
        let ((a, a_in, a_id, x), (b, b_in, b_id, y)) = (group(from)?, group(to)?);
        let mut pairs = Vec::new();
        sem::correspond((a_in, x), (b_in, y), (s.is_node_named("moveStatement"), self.rules.has_gnucobol_pointers()), &mut pairs);
        for (i, p) in pairs.iter().enumerate() {
            if pairs[..i].iter().any(|q| q.0 == p.0 || q.1 == p.1) {
                let name = a_in.items[p.0].name.as_deref().unwrap_or_default();
                return error(s, format!("not supported: CORRESPONDING with {name}, as one of the groups has it more than once"));
            }
        }
        // IBM leaves these out, and for cobc they are errors.
        let category = |p: &sem::Program, i: sem::ItemId| p.items[i].picture.as_ref().map(|p| p.category);
        for &(i, j) in &pairs {
            use sem::Category::*;
            let is_wrong = match (category(a_in, i), category(b_in, j)) {
                (Some(Alphabetic | AlphanumericEdited), Some(Numeric | NumericEdited | ExternalFloat)) => true,
                (Some(Numeric | NumericEdited | ExternalFloat), Some(Alphabetic)) => true,
                _ => false,
            };
            if is_wrong {
                let name = a_in.items[i].name.as_deref().unwrap_or_default();
                return error(s, format!("not supported: CORRESPONDING with {name}, which cannot be moved to the other one"));
            }
        }
        // None of them is in a table which the group is not in. Each is named by its own name, not that of
        // the group, for what is said about it.
        // A group which is moved to one gets what the written MOVE gives it; the items of ADD and SUBTRACT are numbers.
        let received = if s.is_node_named("moveStatement") { Length::Received } else { Length::Sent };
        let place = |name: &Name, program, item, own: &sem::Program, length| {
            let target = sem::Target { program, definition: Definition::Item(item) };
            let subscripts = self.subscripts(&name.subscripts)?;
            // [MF] Bit data items are moved; ADD and SUBTRACT, which cannot have them, refuse them.
            let is_moved = s.is_node_named("moveStatement") && self.around(program).is_some_and(|(_, l)| l.is_bits(item));
            let place = match is_moved {
                true => self.bits_place_of(program, item, &name.node, subscripts)?,
                false => self.place_in(Some(target), &name.node, subscripts, length)?,
            };
            Ok(match own.items[item].name.as_deref() {
                Some(own) => Place { name: own.to_uppercase(), ..place },
                None => place,
            })
        };
        pairs.into_iter().map(|(i, j)| Ok((place(&a, a_id, i, a_in, Length::Sent)?, place(&b, b_id, j, b_in, received)?))).collect()
    }

    /// ADD and SUBTRACT with CORRESPONDING. All are computed, also if one of them
    /// has a size error.
    fn each_corresponding(&mut self, s: &Rc<Tree>, operator: Operator, context: Context) -> Result<()> {
        let (from, to) = (part(s, "corresponding")?, part(s, if operator == Operator::Add { "to" } else { "from" })?);
        let Some(group) = nodes(&to).into_iter().next() else { return unsupported(s) };
        let rounded = parts(&to).iter().any(|p| matches!(p, Part::Word(w) if w == "ROUNDED"));
        let mut groups = [self.corresponding(&only(&from)?, &group, s)?];
        self.hold_groups(&mut groups, 0, s)?;
        self.begin_group();
        let [pairs] = groups;
        // [MF] FP-ROUNDING but "ISO2002": all receivers are rounded if one of the sending items is in floating point, and but
        // "ISO2002" and "OSVS" also if one of the receivers is (HRCDRHCDIR8R), whichever pair it is in.
        let settings = self.program.settings_at(s);
        let rounded = rounded
            || (settings.rounds_after_floating && pairs.iter().any(|(from, _)| is_floating(from)))
            || (settings.rounds_with_floating_receiver && pairs.iter().any(|(_, to)| is_floating(to)));
        if pairs.is_empty() {
            self.compute_for(s, Expression::Number(Decimal::new(0, 0)), Vec::new(), Update::Replace, false)?;
        }
        for (i, (from, place)) in pairs.into_iter().enumerate() {
            let value = self.computed_of(Value::Operand(Operand::Item(from)), &group)?;
            crate::operands::can_compute_with(&self.rules, self, &place, &group)?;
            let mut target = Target { place, rounded: false, node: Some(group.clone()) };
            if rounded {
                self.round(&mut target, &to)?;
            }
            self.compute_for(s, value, vec![target], Update::With(operator), i > 0)?;
        }
        self.on_size_error(s, context)
    }

    fn add_statement(&mut self, s: &Rc<Tree>, context: Context) -> Result<()> {
        if s.has_child("corresponding") {
            return self.each_corresponding(s, Operator::Add, context);
        }
        let mut all = self.addends(s)?;
        match s.child_named("giving") {
            Some(giving) => {
                if let Some(to) = s.child_named("to") {
                    all.extend(self.addends(&to)?);
                }
                self.arithmetic(s, sum(all, s)?, self.targets(&giving)?, Update::Replace, context)
            }
            None => {
                let targets = self.targets(&part(s, "to")?)?;
                self.arithmetic(s, sum(all, s)?, targets, Update::With(Operator::Add), context)
            }
        }
    }

    fn subtract(&mut self, s: &Rc<Tree>, context: Context) -> Result<()> {
        if s.has_child("corresponding") {
            return self.each_corresponding(s, Operator::Subtract, context);
        }
        let all = sum(self.addends(s)?, s)?;
        match s.child_named("giving") {
            Some(giving) => {
                let from = sum(self.addends(&part(s, "from")?)?, s)?;
                let difference = binary(Operator::Subtract, from, all);
                self.arithmetic(s, difference, self.targets(&giving)?, Update::Replace, context)
            }
            None => {
                let targets = self.targets(&part(s, "from")?)?;
                self.arithmetic(s, all, targets, Update::With(Operator::Subtract), context)
            }
        }
    }

    fn multiply(&mut self, s: &Rc<Tree>, context: Context) -> Result<()> {
        let first = sum(self.addends(s)?, s)?;
        let by = part(s, "by")?;
        match s.child_named("giving") {
            Some(giving) => {
                let product = binary(Operator::Multiply, first, sum(self.addends(&by)?, s)?);
                self.arithmetic(s, product, self.targets(&giving)?, Update::Replace, context)
            }
            None => self.arithmetic(s, first, self.targets(&by)?, Update::With(Operator::Multiply), context),
        }
    }

    /// [MF] With CHECKDIV"ACOS" and without ON SIZE ERROR the quotient and the remainder get the dividend if the
    /// divisor is zero (HRCDRHCDIR1U); for DIVIDE ... INTO without GIVING the dividends are the targets themselves.
    fn divide(&mut self, s: &Rc<Tree>, context: Context) -> Result<()> {
        if self.rules.division_by_zero != cobaltite_rules::DivisionByZero::Dividend || has_size_error(s) {
            return self.divided(s, context);
        }
        let first = sum(self.addends(s)?, s)?;
        let into = part(s, "into")?;
        let (divisor, on_zero) = match s.child_named("giving") {
            None => (first, None),
            Some(giving) => {
                let second = sum(self.addends(&into)?, s)?;
                let is_by = matches!(parts(&into).first(), Some(Part::Word(w)) if w == "BY");
                let (dividend, divisor) = if is_by { (first, second) } else { (second, first) };
                let mut targets = self.targets(&giving)?;
                if let Some(remainder) = s.child_named("remainder") {
                    targets.extend(self.targets(&remainder)?);
                }
                (divisor, Some((dividend, targets)))
            }
        };
        let (zero, other, after) = (self.block(), self.block(), self.block());
        let condition = Condition::Numbers(divisor, Relation::Equal, Expression::Number(Decimal::ZERO));
        self.end(End::Branch { condition, yes: zero, no: other }, s, zero);
        if let Some((dividend, targets)) = on_zero {
            self.compute_for(s, dividend, targets, Update::Replace, false)?;
        }
        self.end(End::Jump(after), s, other);
        self.divides_by_not_zero.set(true);
        let divided = self.divided(s, context);
        self.divides_by_not_zero.set(false);
        divided?;
        self.end(End::Jump(after), s, after);
        Ok(())
    }

    fn divided(&mut self, s: &Rc<Tree>, context: Context) -> Result<()> {
        let first = sum(self.addends(s)?, s)?;
        let into = part(s, "into")?;
        let Some(giving) = s.child_named("giving") else {
            return self.arithmetic(s, first, self.targets(&into)?, Update::With(Operator::Divide), context);
        };
        let second = sum(self.addends(&into)?, s)?;
        let is_by = matches!(parts(&into).first(), Some(Part::Word(w)) if w == "BY");
        let (dividend, divisor) = if is_by { (first, second) } else { (second, first) };
        let mut targets = self.targets(&giving)?;
        let Some(remainder) = s.child_named("remainder") else {
            return self.arithmetic(s, binary(Operator::Divide, dividend, divisor), targets, Update::Replace, context);
        };
        // The quotient of which the remainder is computed is not shaped as an expression.
        if !self.knows("run.arithmetic") {
            return Err(self.unknown_rule("run.arithmetic", crate::operands::DIVIDES, s));
        }
        let remainder = self.targets(&remainder)?.pop();
        let (Some(t), Some(remainder), true) = (targets.pop(), remainder, targets.is_empty()) else {
            return unsupported(s);
        };
        for t in [&t, &remainder] {
            crate::operands::can_compute_with(&self.rules, self, &t.place, t.node.as_ref().unwrap_or(s))?;
        }
        // [MF] DIVIDE with REMAINDER (formats 4 and 5) forbids floating-point items (HRLHLHPDF80E), external ones too.
        if let Some(p) = crate::external_float::expression_external_float(&dividend)
            .or_else(|| crate::external_float::expression_external_float(&divisor))
            .or_else(|| crate::external_float::first_external_float([&t.place, &remainder.place]))
        {
            return error(s, format!(
                "{} cannot be used in DIVIDE with REMAINDER, as no floating-point data items or literals may be specified when Format 4 or 5 is used (HRLHLHPDF80E)",
                p.name
            ));
        }
        if [&dividend, &divisor].into_iter().any(has_floating) || is_floating(&t.place) || is_floating(&remainder.place) {
            return error(s, "not supported: REMAINDER in floating point");
        }
        if self.rounds_all.get() {
            let place = "not supported: REMAINDER with FP-ROUNDING and a floating-point literal, as the manual does not tell whether the remainder is rounded";
            return error(s, crate::syntax::refused_point(cobaltite_rules::unspecified::registry().decide("UAR006", &self.program.settings.rules.unspecified), place));
        }
        // [MF] REMAINDER counts for the statements behind its $SET (HRCDRHCDIR96, HHBUCHCOMP08).
        let remainder_rule = self.program.settings_at(s).rules.run.remainder.unwrap_or(self.rules.remainder);
        let of_stored = remainder_rule == cobaltite_rules::Remainder::StoredQuotient;
        // The remainder is computed with the quotient as its item has it, which can have more
        // digits than its picture in these.
        let holds_more = |n: &Number| matches!(n.repr, Repr::WholeBinary | Repr::Native { .. } | Repr::Wrapped { .. } | Repr::Integer { .. });
        if of_stored && !t.rounded && matches!(&*t.place.kind, Kind::Number(n) if holds_more(n)) {
            let why = "as the remainder is computed with the quotient as its item has it, which can have more digits than its picture";
            return error(s, format!("not supported: REMAINDER with the quotient {}, {why}", t.place.name));
        }
        // With P the item lacks the last digits of the quotient. REMAINDER"2" of Micro Focus has a quotient with a sign and enough digits,
        // and its page does not tell the place of the last one; IBM has an intermediate field with ROUNDED and for an edited item, and
        // does not tell its places. Else the quotient is that of the item.
        if cobaltite_runtime::statements::quotient_scale(&t.place.kind) < 0 {
            use cobaltite_rules::Remainder;
            let is_edited = matches!(&*t.place.kind, Kind::Edited(_) | Kind::NationalEdited(_));
            let of = format!("not supported: DIVIDE with REMAINDER into {}, whose PICTURE has P,", t.place.name);
            let decided = match remainder_rule {
                Remainder::SignedQuotient => {
                    let place = format!("{of} with REMAINDER\"2\", as no page tells whether the quotient of the remainder has the digits which the item has not (HRCDRHCDIR96)");
                    self.decide("UAR025", &place).map(|_| ())
                }
                Remainder::IntermediateField if t.rounded || is_edited => {
                    let how = if t.rounded { "with ROUNDED" } else { "which is numeric-edited" };
                    let place = format!("{of} {how}, as no page tells whether the intermediate field of its quotient has the digits which the item has not (Language Reference of Enterprise COBOL 6.4, p. 338)");
                    self.decide("UAR026", &place).map(|_| ())
                }
                // The whole quotient of GnuCOBOL is measured.
                Remainder::WholeQuotient | Remainder::StoredQuotient | Remainder::IntermediateField => Ok(()),
            };
            if let Err(why) = decided {
                return error(s, why);
            }
        }
        // The quotient as an intermediate result.
        if self.program.settings.has_host_arithmetic() {
            let mut quotient = binary(Operator::Divide, dividend.clone(), divisor.clone());
            if self.rules.precision == cobaltite_rules::Precision::OsVs {
                // A single pair, which TRUNC can make an intermediate result (GC26-3857-3, p. 419).
                let r = crate::os_vs::Receiver { pair: true, binary: crate::os_vs::is_cut_binary(&t.place), binary_operand: false, has_remainder: true };
                self.shaped_for(&mut quotient, &[t.receiver()], 0, Some(r), s)?;
            } else {
                shape(&mut quotient, t.decimals(), most_digits(&self.rules));
            }
            self.host_arithmetic(&quotient, s)?;
        }
        self.reports_with_acos(s)?;
        let checked = self.is_checked(s);
        let quotient = Store { to: t.place, rounded: t.rounded, with: None, asks_sign_of_zero: false };
        let unchecked = self.unchecked(s, &[&dividend, &divisor]);
        self.add(Operation::Divide { dividend, divisor, quotient, remainder: remainder.place, of_stored, checked, unchecked }, s);
        self.on_size_error(s, context)
    }

    /// [MF] The COMP-1 or COMP-2 item which is all of the expression of a COMPUTE, also in parentheses or with a sign. Its exact
    /// binary value is stored, cut without ROUNDED: 2.3 in a COMP-2 is shown as 2.29, and as 2.30 with ROUNDED ("Avoiding Data
    /// Inaccuracies" in prwrit, docs/evidence/micro-focus.md#mf-move-floating). So it is not the point UAR001, which is about
    /// what such an item gives to an operation.
    fn float_alone(&self, expression: &Rc<Tree>) -> Result<Option<Expression>> {
        let (mut node, mut negative) = (expression.clone(), false);
        loop {
            let below = nodes(&node);
            node = match (node.name().unwrap_or_default(), below.as_slice()) {
                ("arithmeticExpression" | "nested" | "expression" | "term" | "factor" | "identifierAtom", [one]) => one.clone(),
                ("base", [sign, atom]) if matches!(sign.name(), Some("neg" | "pos")) => {
                    negative ^= sign.is_node_named("neg");
                    atom.clone()
                }
                ("identifier", _) => break,
                _ => return Ok(None),
            };
        }
        let value = self.value(&node)?;
        if self.floating_of_micro_focus(&value).is_none() {
            return Ok(None);
        }
        let item = as_number(value, &node)?;
        Ok(Some(if negative { Expression::Negate(Box::new(item)) } else { item }))
    }

    fn compute(&mut self, s: &Rc<Tree>, context: Context) -> Result<()> {
        if self.compute_boolean(s)? {
            return Ok(());
        }
        // `**` by an integral literal comes as products, which have n - 2 operations more than the source.
        self.power_products.set(0);
        let expression = part(s, "arithmeticExpression")?;
        let float = self.float_alone(&expression)?;
        let targets = self.targets(s);
        let value = float.map_or_else(|| self.raw(&expression), Ok)?;
        self.computed_products.set(Some(self.power_products.get()));
        let done = self.arithmetic(s, value, targets?, Update::Replace, context);
        self.computed_products.set(None);
        done
    }

    fn arithmetic(
        &mut self,
        s: &Rc<Tree>,
        value: Expression,
        targets: Vec<Target>,
        update: Update,
        context: Context,
    ) -> Result<()> {
        if targets.is_empty() {
            return unsupported(s);
        }
        self.compute_for(s, value, targets, update, false)?;
        self.on_size_error(s, context)
    }

    /// [MF] Puts the value of an expression into an item of the program's own as COMPUTE without ROUNDED does, for an argument of a function
    /// of the user (HRLHLHPDF620S005): with a size error the value is undefined, as there.
    pub(crate) fn compute_into(&mut self, to: Place, s: &Rc<Tree>, value: impl FnOnce(&Self) -> Result<Expression>) -> Result<()> {
        self.power_products.set(0);
        let value = value(self)?;
        self.computed_products.set(Some(self.power_products.get()));
        let done = self.compute_for(s, value, vec![Target { place: to, rounded: false, node: None }], Update::Replace, false);
        self.computed_products.set(None);
        done
    }

    /// `continues`: see [`Operation::Compute`].
    fn compute_for(&mut self, s: &Rc<Tree>, mut value: Expression, mut targets: Vec<Target>, update: Update, continues: bool) -> Result<()> {
        // [MF] External floating-point items as operands of arithmetic: the pages allow floating-point items as numeric
        // operands and tell no precision (slice 2); DIVIDE with REMAINDER (formats 4 and 5) forbids them (HRLHLHPDF80E).
        if let Some(p) = crate::external_float::expression_external_float(&value)
            .cloned()
            .or_else(|| crate::external_float::first_external_float(targets.iter().map(|t| &t.place)).cloned())
        {
            if s.name() == Some("divideStatement") && s.has_child("remainder") {
                return error(s, format!(
                    "{} cannot be used in DIVIDE with REMAINDER, as no floating-point data items or literals may be specified when Format 4 or 5 is used (HRLHLHPDF80E)",
                    p.name
                ));
            }
            let verb = match s.name().unwrap_or_default() {
                "addStatement" => "ADD",
                "subtractStatement" => "SUBTRACT",
                "multiplyStatement" => "MULTIPLY",
                "divideStatement" => "DIVIDE",
                "computeStatement" => "COMPUTE",
                "performStatement" => "PERFORM",
                _ => "arithmetic",
            };
            crate::external_float::refuse_external_float(s, verb, std::iter::once(&p), crate::external_float::ARITHMETIC)?;
        }
        self.floating_receivers(s, &value, &targets, update)?;
        // [MF] FP-ROUNDING but "ISO2002" rounds the receivers if a sending item is in floating point, and but "ISO2002" and
        // "OSVS" also if a receiver is (HRCDRHCDIR8R; ADD and SUBTRACT CORRESPONDING decide in `each_corresponding`).
        // A COMP-1 or COMP-2 item as a sender is only reached where it is alone (`float_alone`) or the policy accepts UAR001
        // (`operands::can_compute_with`), and as a receiver also where `floating_receivers` lets it pass; it is rounded in any case, below.
        let settings = self.program.settings_at(s);
        if (settings.rounds_after_floating && has_floating(&value))
            || (settings.rounds_with_floating_receiver && targets.iter().any(|t| is_floating(&t.place)))
        {
            for t in targets.iter_mut().filter(|t| !is_floating(&t.place)) {
                self.round(t, s)?;
            }
        }
        // [MF] And a floating-point receiver is always rounded (HRLHLHDPF60R, `round`).
        if self.rules.precision == cobaltite_rules::Precision::Forty {
            targets.iter_mut().filter(|t| is_floating(&t.place)).for_each(|t| t.rounded = true);
        }
        if self.ibm_arith_extend() {
            extended_floats(s, &value, &targets, update)?;
        }
        let receivers: Vec<_> = targets.iter().map(Target::receiver).collect();
        let products = self.computed_products.take().unwrap_or(0);
        // ARITHMETIC"OSVS": the last operation stores into the receiver if there is one, with GIVING or COMPUTE
        // (GC26-3857-3, p. 420); otherwise it is an intermediate result, as with ADD A B TO C.
        let direct = (matches!(update, Update::Replace) && targets.len() == 1).then(|| crate::os_vs::Receiver {
            pair: crate::os_vs::operations(&value) as isize - products == 1,
            binary: crate::os_vs::is_cut_binary(&targets[0].place),
            ..Default::default()
        });
        // ADD A TO B: a single pair, unless the value is computed from several operands.
        let alone = crate::os_vs::operations(&value) == 0;
        let binary_operand = matches!(&value, Expression::Item(p) if crate::os_vs::is_cut_binary(p));
        if self.rules.precision == cobaltite_rules::Precision::OsVs
            && targets.iter().any(|t| is_floating(&t.place))
            && matches!(value, Expression::Binary { .. } | Expression::Negate(_))
        {
            return error(s, "not supported: an arithmetic expression for a floating-point receiver with ARITHMETIC\"OSVS\", as Appendix D \
                             of IBM VS COBOL for OS/VS (GC26-3857-3, p. 419) counts the decimals of the receivers in dmax, and those have none");
        }
        let is_packed_place = |p: &Place| matches!(&*p.kind, Kind::Number(n) if matches!(n.repr, Repr::Packed | Repr::UnsignedPacked));
        let adds = match update {
            Update::With(operator @ (Operator::Add | Operator::Subtract)) => {
                let subtracts = operator == Operator::Subtract;
                let any_packed = targets.iter().any(|t| is_packed_place(&t.place));
                if any_packed && targets.iter().any(|t| !is_packed_place(&t.place)) && !self.is_checked(s) {
                    let packed_bits = self.adds_single_integer(&value, subtracts, true, false);
                    let other_bits = self.adds_single_integer(&value, subtracts, false, false);
                    if packed_bits != other_bits {
                        (other_bits & !Unchecked::ADDS_SMALL) | Unchecked::ADDS_SMALL_PACKED
                    } else {
                        packed_bits
                    }
                } else {
                    self.adds_single_integer(&value, subtracts, any_packed, false)
                }
            }
            _ => 0,
        };
        let form = self.shaped_for(&mut value, &receivers, 0, direct, s)?;
        self.host_arithmetic(&value, s)?;
        let mut stores = Vec::new();
        for t in targets {
            let with = match update {
                Update::Replace => None,
                Update::With(operator) => {
                    let mut e = binary(operator, t.as_expression(s)?, Expression::Value(form));
                    let r = crate::os_vs::Receiver { pair: alone, binary: crate::os_vs::is_cut_binary(&t.place), binary_operand, has_remainder: false };
                    self.shaped_for(&mut e, &[t.receiver()], 0, Some(r), s)?;
                    Some(e)
                }
            };
            stores.push(Store { asks_sign_of_zero: self.may_ask_sign_of_zero(&t.place), to: t.place, rounded: t.rounded, with });
        }
        let values: Vec<_> = std::iter::once(&value).chain(stores.iter().filter_map(|s| s.with.as_ref())).collect();
        let bits = self.unchecked(s, &values).bits();
        let checked = self.is_checked(s);
        self.reports_with_acos(s)?;
        let unchecked = Unchecked::new(bits | adds);
        self.add(Operation::Compute { value, stores, checked, continues, unchecked }, s);
        Ok(())
    }

    /// [MF] A numeric operand, with the figurative constant ZERO kept apart from the literal 0: it is not one fixed-point number.
    fn integer_operand(&self, node: &Rc<Tree>) -> Result<Expression> {
        let value = self.number_value(node)?;
        if matches!(value, Value::Operand(Operand::Figurative(Figurative::Zero))) { Ok(figurative_zero()) } else { self.integer_of(value, node) }
    }

    /// [GC] What of `value`, which is added or subtracted, decides about the unused half byte of a packed receiver and about
    /// the rules of one integer: the bits [`Unchecked::ADDS_SINGLE`], [`Unchecked::ADDS_SMALL`] and [`Unchecked::STEPS`].
    /// A literal without a decimal point from -2147483648 to 2147483647 (for SUBTRACT from -2147483647), a constant of level
    /// 78, `LENGTH OF`, `FUNCTION LENGTH` and `BYTE-LENGTH`; an item without decimals and P of up to 9 digits, or binary of
    /// up to 4 bytes, `INDEX` too. Several literals count as their sum, and an item with the literal 0 behind it as the item;
    /// not with `literal_sums_apart`. Not one integer: 10 digits, 8 bytes, decimals, `P` (but for a packed receiver), `COMP-1`,
    /// `COMP-2`, 0 before an item, any other function. The figurative constant `ZERO` alone counts as the literal 0 (NUM-772).
    fn adds_single_integer(&self, value: &Expression, subtracts: bool, packed_receiver: bool, steps: bool) -> u16 {
        if self.dialect().unused_half != cobaltite_runtime::UnusedHalf::LeftOut {
            return 0;
        }
        let apart = self.rules.literal_sums_apart;
        let is_zero_literal = |e: &Expression| matches!(e, Expression::Number(d) if d.scale == 0 && d.value == 0);
        // An item with the literal 0 behind it counts as the item, where several literals are added together.
        let mut folded = value;
        if !apart {
            while let Expression::Binary { operator: Operator::Add, left, right, .. } = folded {
                if is_zero_literal(right) { folded = left; } else { break; }
            }
        }
        fn literal_sum(e: &Expression) -> Option<Decimal> {
            match e {
                Expression::Number(d) => Some(*d),
                Expression::Binary { operator: Operator::Add, left, right, .. } => {
                    let (left, right) = (literal_sum(left)?, literal_sum(right)?);
                    // Room for all digits: the exact sum.
                    left.plus(right, Form { integer: 38, decimals: left.scale.max(right.scale).max(0) as u32 }).ok()
                }
                _ => None,
            }
        }
        let is_binary = |p: &Place| matches!(&*p.kind, Kind::Number(n) if matches!(n.repr, Repr::Binary | Repr::WholeBinary | Repr::Native { .. } | Repr::Integer { .. } | Repr::Wrapped { .. }));
        let item_fits = |n: &Number, p: &Place| n.digits <= 9 || is_binary(p) && p.size <= 4;
        let min: i128 = if subtracts { i32::MIN as i128 + 1 } else { i32::MIN as i128 };
        let one = match folded {
            Expression::Number(_) => literal_sum(folded).is_some_and(|d| d.scale == 0 && (min..=i32::MAX as i128).contains(&d.value)),
            Expression::Binary { operator: Operator::Add, .. } if !apart => {
                literal_sum(folded).is_some_and(|d| d.scale == 0 && (min..=i32::MAX as i128).contains(&d.value))
            }
            Expression::Item(p) => match &*p.kind {
                Kind::Number(n) if n.scale == 0 => item_fits(n, p),
                // An item with P counts only for a packed receiver, whose rule stays.
                Kind::Number(n) if n.scale < 0 => packed_receiver && item_fits(n, p),
                _ => false,
            },
            Expression::Function(f) if !f.is_float() => matches!(f.function, NumberFunction::Length),
            // The figurative constant ZERO, which `figurative_zero` makes, counts as the literal 0 (PM ruling of T1270 review 2).
            Expression::Negate(inner) => matches!(&**inner, Expression::Number(d) if d.scale == 0 && d.value == 0),
            _ => false,
        };
        let single = match folded {
            Expression::Number(_) => true,
            Expression::Binary { operator: Operator::Add, .. } => !apart && literal_sum(folded).is_some(),
            Expression::Item(p) => matches!(&*p.kind, Kind::Number(_)),
            Expression::Function(f) => !f.is_float() && matches!(f.function, NumberFunction::Length),
            // The figurative constant ZERO, which `figurative_zero` makes.
            Expression::Negate(inner) => matches!(&**inner, Expression::Number(d) if d.scale == 0 && d.value == 0),
            _ => false,
        };
        if !single && !one {
            return 0;
        }
        let mut bits = Unchecked::ADDS_SINGLE;
        if one {
            bits |= Unchecked::ADDS_SMALL;
            if steps {
                bits |= Unchecked::STEPS;
            }
        }
        bits
    }

    /// [HI] Whether an arithmetic statement which stores into the item can leave zero with a minus sign there. Once all programs of the
    /// source are lowered, only the targets whose bytes the program looks at still ask ([`crate::looked_at::settle`]).
    fn may_ask_sign_of_zero(&self, to: &Place) -> bool {
        self.rules.sign_of_zero == cobaltite_rules::SignOfZero::KeptByMove && to.kind.zero_sign() == cobaltite_runtime::ZeroSign::Stored
    }

    /// For the program's own assignments, and those without other phrases.
    pub fn assign(&mut self, to: Place, value: Expression, node: &Tree) {
        self.assign_as(to, value, Unchecked::CUT, false, node)
    }

    /// `unchecked`: what is added to the item, for the step of PERFORM VARYING. That is arithmetic (`is_step`), which can ask for the
    /// sign of a zero.
    fn assign_as(&mut self, to: Place, mut value: Expression, unchecked: Unchecked, is_step: bool, node: &Tree) {
        // [MF] SET and PERFORM VARYING with RETURN-CODE, whose size is not told, see `check_untold_return_code`.
        if self.program.settings.return_code_untold && self.is_return_code(&to) {
            let number = self.untold_return_code();
            self.assign(number.clone(), value, node);
            let from = Operand::Item(number);
            if let Err(e) = self.check_untold_return_code(&from, false, node, node) {
                self.fail(e);
            }
            self.add(Operation::Move { from, to: vec![to] }, node);
            return;
        }
        let target = Target { place: to, rounded: false, node: None };
        let r = crate::os_vs::Receiver {
            pair: crate::os_vs::operations(&value) == 1,
            binary: crate::os_vs::is_cut_binary(&target.place),
            ..Default::default()
        };
        if let Err(e) = self.shaped_for(&mut value, &[target.receiver()], 0, Some(r), node) {
            self.fail(e);
            return;
        }
        let stores = vec![Store { asks_sign_of_zero: is_step && self.may_ask_sign_of_zero(&target.place), to: target.place, rounded: false, with: None }];
        self.add(Operation::Compute { value, stores, checked: false, continues: false, unchecked }, node);
    }

    fn on_size_error(&mut self, s: &Rc<Tree>, context: Context) -> Result<()> {
        // The statements of the phrases are not those which `extended_floats` checked.
        self.floats_by_statement.set(false);
        self.phrases(s, "onSizeError", "notOnSizeError", context);
        Ok(())
    }

    /// What is done if the statement failed, and if not.
    pub fn phrases(&mut self, s: &Rc<Tree>, failed: &str, succeeded: &str, context: Context) {
        if let Err(e) = self.debug_statement(s) {
            self.fail(e);
        }
        let body = |n: &str| s.child_named(n).and_then(|p| p.child_named("nestedStatements"));
        if s.has_child(failed) || s.has_child(succeeded) {
            self.cases = Some(Cases::both(&case_of(failed), &case_of(succeeded)));
            self.branch(Condition::Failed, body(failed), body(succeeded), s, context);
        }
    }

    // -- conditional statements ----------------------------------------------

    pub fn branch(&mut self, condition: Condition, yes: Option<Rc<Tree>>, no: Option<Rc<Tree>>, s: &Tree, context: Context) {
        let after = self.block();
        let start_of = |l: &mut Self, body: &Option<Rc<Tree>>| if body.is_some() { l.block() } else { after };
        let (yes_start, no_start) = (start_of(self, &yes), start_of(self, &no));
        self.end(End::Branch { condition, yes: yes_start, no: no_start }, s, after);
        let on_failure = self.undefined_on_failure.take();
        for (n, (start, body)) in [(yes_start, yes), (no_start, no)].into_iter().enumerate() {
            let outer = (n == 0 && on_failure.is_some()).then(|| std::mem::replace(&mut self.undefined, on_failure.clone().map(|p| (p, None))));
            self.body(start, body, after, s, context);
            if let Some(outer) = outer {
                self.undefined_read = std::mem::replace(&mut self.undefined, outer).and_then(|(_, read)| read);
            }
        }
    }

    /// The statements of a phrase, if there are any: from `start`, and then on
    /// to `after`.
    pub fn body(&mut self, start: BlockId, body: Option<Rc<Tree>>, after: BlockId, s: &Tree, context: Context) {
        if let Some(body) = body {
            self.current = start;
            self.statements(&body, context);
            self.end(End::Jump(after), s, after);
        }
    }

    fn if_statement(&mut self, s: &Rc<Tree>, context: Context) -> Result<()> {
        // What is in the branches is looked at even if the condition is not
        // supported, to find everything which is not.
        // [MF] Its comparisons are of those which DBSPACE"MIXED" defines (HRCDRHCDIR2J).
        let condition = self.with_mixed(true, || self.condition_shape(&part(s, "condition")?));
        let body = |n: &str| s.child_named(n).and_then(|p| p.child_named("nestedStatements"));
        let (result, plan) = match condition {
            Ok(shape) => (Ok(()), self.plan_of(shape)),
            Err(e) => (Err(e), Plan::One(Condition::Always(true))),
        };
        self.cases = Some(Cases::both("true", "false"));
        self.branch_plan(plan, body("thenBranch"), body("elseBranch"), s, context)?;
        result
    }

    /// `branch` with a condition which may be lowered simple condition by simple condition; `One` is `branch` as today.
    fn branch_plan(&mut self, plan: Plan, yes: Option<Rc<Tree>>, no: Option<Rc<Tree>>, s: &Rc<Tree>, context: Context) -> Result<()> {
        let shape = match plan {
            Plan::One(condition) => {
                self.branch(condition, yes, no, s, context);
                return Ok(());
            }
            Plan::Split(shape) => shape,
        };
        self.cases = None;
        let after = self.block();
        let start_of = |l: &mut Self, body: &Option<Rc<Tree>>| if body.is_some() { l.block() } else { after };
        let (yes_start, no_start) = (start_of(self, &yes), start_of(self, &no));
        self.compile_shape(shape, yes_start, no_start, after, &[])?;
        self.current = after;
        let on_failure = self.undefined_on_failure.take();
        for (n, (start, body)) in [(yes_start, yes), (no_start, no)].into_iter().enumerate() {
            let outer = (n == 0 && on_failure.is_some()).then(|| std::mem::replace(&mut self.undefined, on_failure.clone().map(|p| (p, None))));
            self.body(start, body, after, s, context);
            if let Some(outer) = outer {
                self.undefined_read = std::mem::replace(&mut self.undefined, outer).and_then(|(_, read)| read);
            }
        }
        Ok(())
    }

    fn evaluate(&mut self, s: &Rc<Tree>, context: Context) -> Result<()> {
        if self.prepared.is_empty() {
            return self.evaluate_plain(s, context);
        }
        self.evaluate_with_activations(s, context)
    }

    fn evaluate_plain(&mut self, s: &Rc<Tree>, context: Context) -> Result<()> {
        let subjects = s.children_named("subject").iter().map(|n| self.with_mixed(true, || self.subject(n))).collect::<Result<Vec<_>>>()?;
        let after = self.block();
        // Those of a WHEN without statements, which shares the next ones.
        let mut pending: Option<Condition> = None;
        let (mut whens, mut has_other) = (0, false);
        for w in nodes(s) {
            match w.name().unwrap_or_default() {
                "subject" | "end" => {}
                "when" => {
                    whens += 1;
                    let objects = w.children_named("object");
                    if objects.len() != subjects.len() {
                        return error(&w, format!("this needs {} values, not {}", subjects.len(), objects.len()));
                    }
                    let mut all: Option<Condition> = None;
                    for (subject, object) in subjects.iter().zip(&objects) {
                        let c = self.with_mixed(true, || self.selection(subject, object))?;
                        // Each subject and object of a value is a simple condition, for coverage; one of TRUE or FALSE
                        // has its own.
                        let c = if matches!(subject, Subject::Value(..)) { self.observed(c, object) } else { c };
                        all = Some(match all {
                            None => c,
                            Some(before) => and(before, c),
                        });
                    }
                    let Some(mut condition) = all else { return unsupported(&w) };
                    if let Some(before) = pending.take() {
                        condition = or(before, condition);
                    }
                    let Some(body) = w.child_named("nestedStatements") else {
                        pending = Some(condition);
                        continue;
                    };
                    let (yes, no) = (self.block(), self.block());
                    self.cases = Some(Cases::yes(&format!("when:{whens}")));
                    self.end(End::Branch { condition, yes, no }, &w, yes);
                    self.statements(&body, context);
                    self.end(End::Jump(after), &w, no);
                }
                // Any conditions right before it do not matter then.
                "whenOther" => {
                    pending = None;
                    has_other = true;
                    self.count_case("when:other", &w);
                    if let Some(body) = w.child_named("nestedStatements") {
                        self.statements(&body, context);
                    }
                }
                _ => return unsupported(&w),
            }
        }
        if pending.is_some() {
            return error(s, "the last WHEN has no statements");
        }
        if !has_other {
            self.count_case("when:other", s);
        }
        self.end(End::Jump(after), s, after);
        Ok(())
    }

    /// `EVALUATE` with an activation of its own: a branch of its own for each WHEN and object, and a subject activated once or in
    /// each simple condition (design/mf-user-functions.md, "`EVALUATE` without points").
    fn evaluate_with_activations(&mut self, s: &Rc<Tree>, context: Context) -> Result<()> {
        let subject_nodes = s.children_named("subject");
        let count = subject_nodes.len();
        let mut whens: Vec<(Rc<Tree>, Vec<Rc<Tree>>, Option<Rc<Tree>>)> = Vec::new();
        let mut when_other: Option<Rc<Tree>> = None;
        for w in nodes(s) {
            match w.name().unwrap_or_default() {
                "subject" | "end" => {}
                "when" => {
                    let objects = w.children_named("object");
                    if objects.len() != count {
                        return error(&w, format!("this needs {} values, not {}", count, objects.len()));
                    }
                    whens.push((w.clone(), objects, w.child_named("nestedStatements")));
                }
                "whenOther" => when_other = Some(w.clone()),
                _ => return unsupported(&w),
            }
        }
        let n = whens.len();
        if whens.last().is_some_and(|(_, _, body)| body.is_none()) && when_other.is_none() {
            return error(s, "the last WHEN has no statements");
        }
        // What each position is: of a value, whether each of its objects is a partial expression.
        let mut forms = Vec::new();
        let mut expanded = Vec::new();
        for (i, node) in subject_nodes.iter().enumerate() {
            let form = self.with_mixed(true, || self.subject_form(node))?;
            let is_value = matches!(form, crate::conditions::SubjectForm::Value(..));
            expanded.push(is_value && n > 0 && whens.iter().all(|(_, objects, _)| self.partial_object(&objects[i]).is_some()));
            forms.push(form);
        }
        let objects: Vec<Vec<Rc<Tree>>> = whens.iter().map(|(_, objects, _)| objects.clone()).collect();
        // Refused before anything is emitted, where the pages differ or no page tells the order: two functions which both do more
        // than compute, a subject taken at the start and an object of the first WHEN at its position or before it ...
        for (i, node) in subject_nodes.iter().enumerate().filter(|(i, _)| !expanded[*i]) {
            let Some(subject) = self.impure_under(std::slice::from_ref(node)) else { continue };
            for j in 0..=i {
                let Some(first) = objects.first() else { break };
                let mut beside = vec![first[j].clone()];
                if expanded[j] {
                    beside.insert(0, subject_nodes[j].clone());
                }
                if let Some(other) = self.impure_under(&beside) {
                    return error(s, crate::activations::two_functions(&self.prepared_name(subject), &self.prepared_name(other)));
                }
            }
        }
        // ... and a subject compared both ways.
        for (i, node) in subject_nodes.iter().enumerate() {
            let is_mixed = matches!(forms[i], crate::conditions::SubjectForm::Value(..)) && !expanded[i] && objects.first().is_some_and(|w| self.partial_object(&w[i]).is_some());
            if let Some(key) = self.impure_under(std::slice::from_ref(node)).filter(|_| is_mixed) {
                return error(node, evaluate_fail(&self.prepared_name(key)));
            }
        }
        let mut subjects = Vec::new();
        for (i, (node, form)) in subject_nodes.iter().zip(forms).enumerate() {
            // What one page compares before the function of this subject, and reads after it.
            let mut outside = subject_nodes[..i].to_vec();
            outside.extend(objects.first().into_iter().flat_map(|w| w[..=i].iter().cloned()));
            subjects.push(self.hold_subject(node, form, expanded[i], &outside)?);
        }
        let evaluate = Evaluate { subject_nodes, subjects, objects };
        // The first function which does more than compute, of the subjects taken at the start: the pages differ on how often each is
        // evaluated, from the second WHEN on.
        let at_start: Vec<Rc<Tree>> = evaluate.subject_nodes.iter().zip(&expanded).filter(|(_, e)| !**e).map(|(n, _)| n.clone()).collect();
        let subject_fail: Option<String> = (n >= 2).then(|| self.impure_under(&at_start)).flatten().map(|key| evaluate_fail(&self.prepared_name(key)));
        // Behind a matching WHEN: the first such function in a value object of a later one.
        let object_fail: Vec<Option<String>> = (0..n)
            .map(|k| {
                let later: Vec<Rc<Tree>> = (k + 1..n).flat_map(|j| evaluate.value_objects(j, 0)).collect();
                self.impure_under(&later).map(|key| evaluate_fail(&self.prepared_name(key)))
            })
            .collect();
        let after = self.block();
        let other_block = when_other.as_ref().map(|_| self.block());
        let matched: Vec<BlockId> = (0..n).map(|_| self.block()).collect();
        let mut matched_target = vec![after; n];
        for k in (0..n).rev() {
            matched_target[k] = match (&whens[k].2, k + 1 < n, other_block) {
                (Some(_), _, _) => matched[k],
                (None, true, _) => matched_target[k + 1],
                (None, false, Some(other)) => other,
                (None, false, None) => after,
            };
        }
        // Each WHEN is a branch of its own; the `no` of one is where the next starts.
        let mut start = self.current;
        for k in 0..n {
            self.current = start;
            if k == 1 {
                if let Some(text) = &subject_fail {
                    self.add(Operation::Fail(text.clone()), &whens[k].0);
                }
            }
            let fail_target = if k + 1 < n {
                self.block()
            } else if let Some(other) = other_block {
                other
            } else {
                after
            };
            let count = evaluate.objects[k].len();
            let mut obj_start = start;
            for j in 0..count {
                self.current = obj_start;
                let yes = if j + 1 < count { self.block() } else { matched[k] };
                // Where this object does not match, one page has evaluated what stands behind it, and the other has not.
                let mut behind = evaluate.value_objects(k, j + 1);
                if k == 0 {
                    behind.extend(evaluate.subject_nodes.iter().zip(&expanded).skip(j + 1).filter(|(_, e)| !**e).map(|(n, _)| n.clone()));
                }
                let stop = self.impure_under(&behind).map(|key| (self.block(), evaluate_fail(&self.prepared_name(key))));
                let no = stop.as_ref().map_or(fail_target, |(block, _)| *block);
                self.emit_object_branch(&evaluate, k, j, yes, no)?;
                if let Some((block, text)) = stop {
                    self.current = block;
                    self.add(Operation::Fail(text), &whens[k].0);
                    self.end(End::Jump(fail_target), &whens[k].0, fail_target);
                }
                obj_start = yes;
            }
            start = fail_target;
        }
        // The matched blocks, then the block of WHEN OTHER.
        for k in 0..n {
            let (w, _, body) = &whens[k];
            self.current = matched[k];
            if let Some(text) = &object_fail[k] {
                self.add(Operation::Fail(text.clone()), w);
            }
            match body {
                Some(body) => {
                    self.statements(body, context);
                    self.end(End::Jump(after), w, after);
                }
                None => {
                    let target = matched_target[k];
                    self.end(End::Jump(target), w, target);
                }
            }
        }
        if let (Some(other), Some(block)) = (&when_other, other_block) {
            self.current = block;
            if let Some(body) = other.child_named("nestedStatements") {
                self.statements(&body, context);
            }
            self.end(End::Jump(after), other, after);
        }
        self.current = after;
        Ok(())
    }

    /// A subject before the first WHEN: a function is activated unless each simple condition of the objects does it, and a condition
    /// is evaluated into a flag.
    fn hold_subject(&mut self, node: &Rc<Tree>, form: crate::conditions::SubjectForm, expanded: bool, outside: &[Rc<Tree>]) -> Result<HeldSubject> {
        match form {
            crate::conditions::SubjectForm::Truth(is_true) => Ok(HeldSubject::Truth(is_true)),
            crate::conditions::SubjectForm::Condition(inner) => {
                let shape = self.with_mixed(true, || self.condition_shape(&inner))?;
                let flag = self.counter("(condition)", 1);
                let (set_one, set_zero, after) = (self.block(), self.block(), self.block());
                self.compile_shape(shape, set_one, set_zero, after, outside)?;
                self.current = set_one;
                self.assign(flag.clone(), Expression::Number(Decimal::new(1, 0)), &inner);
                self.end(End::Jump(after), node, after);
                self.current = set_zero;
                self.assign(flag.clone(), Expression::Number(Decimal::new(0, 0)), &inner);
                self.end(End::Jump(after), node, after);
                self.current = after;
                Ok(HeldSubject::Condition { flag })
            }
            crate::conditions::SubjectForm::Value(value, dbcs) => {
                if !expanded {
                    self.activate_at(node, outside)?;
                }
                Ok(HeldSubject::Value { value, dbcs, expanded })
            }
        }
    }

    /// The activations of a subject or a value object, in front of what compares it.
    fn activate_at(&mut self, node: &Rc<Tree>, outside: &[Rc<Tree>]) -> Result<()> {
        for key in self.prepared_under(std::slice::from_ref(node)) {
            self.emit_activation(key, std::slice::from_ref(node), outside, node)?;
        }
        Ok(())
    }

    /// The first activation below these nodes, in source order, whose function does more than compute its result.
    fn impure_under(&self, nodes: &[Rc<Tree>]) -> Option<crate::activations::PreparedKey> {
        self.prepared_under(nodes).find(|&key| !self.computes_only(key))
    }

    /// Whether an object is a partial expression, and then what it is without parentheses, and whether it had them. A class-name
    /// alone is one (HRLHLHPDF903, syntax rule 7).
    fn partial_object(&self, object: &Rc<Tree>) -> Option<(Rc<Tree>, bool)> {
        let (inner, opened) = sem::user_functions::without_parentheses(object);
        if let Some(partial) = sem::user_functions::partial_expression(&inner) {
            return Some((partial, opened));
        }
        let [condition] = &nodes(&inner)[..] else { return None };
        self.is_class_name_object(condition).then(|| (condition.clone(), opened))
    }

    /// One object of a WHEN: a match goes to `yes`, else to `no`.
    fn emit_object_branch(&mut self, e: &Evaluate, k: usize, j: usize, yes: BlockId, no: BlockId) -> Result<()> {
        let object = e.objects[k][j].clone();
        // The subjects which are read after a function of this object: all of them, or in the last WHEN the later ones.
        let is_last = k + 1 == e.objects.len();
        let behind = if is_last { e.subject_nodes[j + 1..].to_vec() } else { e.subject_nodes.clone() };
        // With them its own subject, as they are one relation.
        let mut with_own = behind.clone();
        with_own.push(e.subject_nodes[j].clone());
        let has_function = self.prepared_under(std::slice::from_ref(&object)).next().is_some();
        match &e.subjects[j] {
            HeldSubject::Truth(is_true) => {
                if has_function {
                    if let Some(condition) = object.children_named("condition").into_iter().next() {
                        let shape = self.with_mixed(true, || self.condition_shape(&condition))?;
                        let (y, n) = if *is_true { (yes, no) } else { (no, yes) };
                        return self.compile_shape(shape, y, n, yes, &behind);
                    }
                }
                let c = self.with_mixed(true, || self.selection(&Subject::Truth(*is_true), &object))?;
                self.end(End::Branch { condition: c, yes, no }, &object, yes);
                Ok(())
            }
            HeldSubject::Condition { flag } => {
                let one = Condition::Numbers(Expression::Item(flag.clone()), Relation::Equal, Expression::Number(Decimal::new(1, 0)));
                if has_function {
                    if let Some(condition) = object.children_named("condition").into_iter().next() {
                        let shape = self.with_mixed(true, || self.condition_shape(&condition))?;
                        let (t, f) = (self.block(), self.block());
                        self.end(End::Branch { condition: one, yes: t, no: f }, &object, t);
                        self.current = t;
                        self.compile_shape(shape.clone(), yes, no, yes, &behind)?;
                        self.current = f;
                        return self.compile_shape(shape, no, yes, yes, &behind);
                    }
                }
                let c = self.with_mixed(true, || self.selection(&Subject::Condition(one), &object))?;
                self.end(End::Branch { condition: c, yes, no }, &object, yes);
                Ok(())
            }
            HeldSubject::Value { value, dbcs, expanded } => {
                match self.partial_object(&object) {
                    Some((inner, opened)) if matches!(inner.name(), Some("relationObject" | "abbreviatedDisjunction" | "abbreviatedConjunction" | "abbreviatedNegation")) => {
                        let again = expanded.then(|| e.subject_nodes[j].clone());
                        let shape = self.with_mixed(true, || self.condition_shape_about(&inner, (value.clone(), *dbcs), again, opened))?;
                        return self.compile_shape(shape, yes, no, yes, &with_own);
                    }
                    // A sign or class condition is one simple condition.
                    Some(_) if *expanded => self.activate_at(&e.subject_nodes[j], &with_own)?,
                    _ => self.activate_at(&object, &with_own)?,
                }
                let c = self.with_mixed(true, || self.selection(&Subject::Value(value.clone(), *dbcs), &object))?;
                self.end(End::Branch { condition: c, yes, no }, &object, yes);
                Ok(())
            }
        }
    }

    // -- PERFORM and jumps ---------------------------------------------------

    /// Whether a PERFORM is active until the end of its range is reached, also when it was left by a GO TO and is
    /// executed again (run.performs-left). A PERFORM-TYPE of Micro Focus other than "MF" has its own rules for that.
    pub fn performs_stay(&self) -> bool {
        self.rules.performs_left.stays() && self.program.settings.perform_depth.is_none()
    }

    /// Those for debugging are only for each other.
    pub fn procedure(&self, node: &Rc<Tree>) -> Result<ProcedureId> {
        let found = self.any_procedure(node)?;
        match self.is_for_debugging(found) && !self.is_debugging {
            true => error(node, format!("not supported: {} here, as it is in a section with USE FOR DEBUGGING", text_of(node))),
            false => Ok(found),
        }
    }

    pub(crate) fn any_procedure(&self, node: &Rc<Tree>) -> Result<ProcedureId> {
        match self.definition(&*part(node, "name")?)? {
            Some(Definition::Procedure(i)) => Ok(i),
            _ => error(node, format!("{} is not a section or paragraph", text_of(node))),
        }
    }

    fn perform(&mut self, s: &Rc<Tree>, context: Context) -> Result<()> {
        let mut names = Vec::new();
        let (mut phrase, mut body, mut arguments) = (None, None, None);
        for n in nodes(s) {
            match n.name().unwrap_or_default() {
                "procedureName" => {
                    names.push(self.procedure(&n)?);
                    if self.declarative_of(names.first().copied()).is_some() != self.declarative_of(names.last().copied()).is_some() {
                        return error(s, "PERFORM has to be either for DECLARATIVES or for what follows them");
                    }
                }
                "times" | "until" | "varying" => phrase = Some(n),
                "nestedStatements" => body = Some(n),
                "sectionArguments" => arguments = Some(n),
                "end" => {}
                _ => return unsupported(s),
            }
        }
        // [MF] Parameterized sections, and what has DECLARE in it.
        if let Some(arguments) = arguments {
            return self.perform_with_arguments(&names, &arguments, s, context.procedure);
        }
        if phrase.is_none() {
            if let Some(&first) = names.first() {
                self.enters(first);
            }
        }
        let mut frame = None;
        if let (Some(&first), Some(&last)) = (names.first(), names.last()) {
            let program = self.program;
            let in_header = |i: usize| program.is_parameterized(i) || program.procedures[i].section.is_some_and(|s| program.is_parameterized(s));
            if names.len() == 1 && phrase.is_none() && program.is_parameterized(first) {
                return self.perform_section(first, Vec::new(), None, s, context.procedure, false);
            }
            if (first..=last).any(in_header) {
                let text = "a parameterized section can only be performed alone, without THRU, TIMES, UNTIL or VARYING, \
                            and its paragraphs not at all (GUID-4987D1E4 of Visual COBOL 9.0)";
                return error(s, text);
            }
            if self.has_locals(first, last) {
                frame = Some(self.frame(first, last));
            }
        }
        let test_after = phrase.as_ref().is_some_and(is_tested_after);
        let after = self.block();
        let again = self.block();
        let context = Context { inline: Some((after, again)), ..context };
        // What is done each time; it goes on with `again`.
        let each_time = self.rules.debugs_by_cause;
        let round = |l: &mut Self| {
            if let (Some(&first), Some(&last)) = (names.first(), names.last()) {
                if each_time {
                    l.at_line(s);
                    l.because("PERFORM LOOP", s);
                }
                if let Some(frame) = frame {
                    l.add(Operation::SaveFrame(frame), s);
                }
                l.end(End::Perform { first: l.starts[first], last, then: again, again: l.performs_stay() }, s, again);
                l.back_at(s);
                if let Some(frame) = frame {
                    l.add(Operation::RestoreFrame(frame), s);
                }
            } else {
                if let Some(body) = &body {
                    l.statements(body, context);
                }
                l.end(End::Jump(again), s, again);
            }
        };
        // With cobc a procedure which is performed again is told what was last.
        if !names.is_empty() && !each_time {
            self.because("PERFORM LOOP", s);
        }
        let Some(phrase) = phrase else {
            round(self);
            self.end(End::Jump(after), s, after);
            return Ok(());
        };
        match phrase.name().unwrap_or_default() {
            "times" => {
                let n = only(&phrase)?;
                self.no_mentions(&n)?;
                let times = self.integer_of(self.number_value(&n)?, &n)?;
                let left = self.counter("(times)", 18);
                self.sections.counts.push(left.address..left.address + left.size);
                self.assign(left.clone(), times, s);
                let (test, start) = (self.block(), self.block());
                self.end(End::Jump(test), s, test);
                let some = Expression::Item(left.clone());
                let condition = Condition::Numbers(some.clone(), Relation::Greater, Expression::Number(Decimal::ZERO));
                self.cases = Some(Cases::both("loop", "loop-exit"));
                self.end(End::Branch { condition, yes: start, no: after }, s, start);
                // "The number of times specified by ... the initial value ... for that execution" (HRLHLHPDFB01): one
                // which is executed within itself has a count of its own. With cobc 3.2 it is the same one.
                let has_own_count = self.performs_stay() && self.rules.performs_left == PerformsLeft::Stay;
                let is_within_itself = has_own_count && context.procedure.is_some_and(|p| self.can_come_to(s, p));
                let count = is_within_itself.then(|| self.frame_of(Kept::Count(left.address..left.address + left.size)));
                if let Some(count) = count {
                    self.add(Operation::SaveFrame(count), s);
                }
                round(self);
                if let Some(count) = count {
                    self.add(Operation::RestoreFrame(count), s);
                }
                self.assign(left, binary(Operator::Subtract, some, Expression::Number(Decimal::new(1, 0))), s);
                self.end(End::Jump(test), s, after);
            }
            "until" => {
                let until = self.until(&phrase)?;
                let tested = self.tested(&phrase)?;
                let (test, start) = (self.block(), self.block());
                self.end(End::Jump(if test_after { start } else { test }), s, test);
                self.test(until, &tested, after, start, &phrase, start)?;
                round(self);
                self.end(End::Jump(test), s, after);
            }
            _ => {
                let all = self.varying(&phrase)?;
                self.perform_varying(&all, test_after, after, &round, s)?;
            }
        }
        Ok(())
    }

    /// The end of a loop, or not. What is in the condition was looked at then, so a
    /// section for debugging can be told.
    fn test(&mut self, until: Plan, tested: &[Mention], yes: BlockId, no: BlockId, node: &Tree, next: BlockId) -> Result<()> {
        let shape = match until {
            Plan::One(condition) => {
                if tested.is_empty() {
                    self.cases = Some(Cases::both("loop-exit", "loop"));
                    self.end(End::Branch { condition, yes, no }, node, next);
                    return Ok(());
                }
                let (is_done, is_not) = (self.block(), self.block());
                self.cases = Some(Cases::both("loop-exit", "loop"));
                self.end(End::Branch { condition, yes: is_done, no: is_not }, node, is_done);
                self.debug_loop(tested, node)?;
                self.end(End::Jump(yes), node, is_not);
                self.debug_loop(tested, node)?;
                self.end(End::Jump(no), node, next);
                return Ok(());
            }
            Plan::Split(shape) => shape,
        };
        self.cases = None;
        if tested.is_empty() {
            self.compile_shape(shape, yes, no, next, &[])?;
            self.current = next;
            return Ok(());
        }
        let (is_done, is_not) = (self.block(), self.block());
        self.compile_shape(shape, is_done, is_not, is_done, &[])?;
        self.current = is_done;
        self.debug_loop(tested, node)?;
        self.end(End::Jump(yes), node, is_not);
        self.debug_loop(tested, node)?;
        self.end(End::Jump(no), node, next);
        Ok(())
    }

    /// `node`: an `until`, or what has one.
    fn until(&self, node: &Rc<Tree>) -> Result<Plan> {
        match node.child_named("condition") {
            // [MF] Its comparisons are of those which DBSPACE"MIXED" defines (HRCDRHCDIR2J).
            Some(c) => {
                let shape = self.with_mixed(true, || self.condition_shape(&c))?;
                Ok(self.plan_of(shape))
            }
            None if upper(node).ends_with("UNTIL EXIT") || upper(node).ends_with("NO LIMIT") => Ok(Plan::One(Condition::Always(false))),
            None => unsupported(node),
        }
    }

    fn varying(&self, phrase: &Rc<Tree>) -> Result<Vec<Varying>> {
        let mut out = Vec::new();
        for node in std::iter::once(phrase.clone()).chain(phrase.children_named("after")) {
            let target = part(&node, "identifier")?;
            let item = self.place(&target, Length::Sent)?;
            crate::external_float::refuse_external_float(&target, "PERFORM", std::iter::once(&item), crate::external_float::ARITHMETIC)?;
            if !matches!(&*item.kind, Kind::Number(_) | Kind::Floating(_)) {
                return error(&target, format!("{} is not a number", item.name));
            }
            self.changed_number(&item, &target)?;
            let value = |n: &str| -> Result<Expression> {
                let inner = only(&*part(&node, n)?)?;
                let value = self.number_value(&inner)?;
                if matches!(value, Value::Operand(Operand::Figurative(Figurative::Zero))) { Ok(figurative_zero()) } else { self.number_of(value, &inner) }
            };
            let by = if node.has_child("by") { value("by")? } else { Expression::Number(Decimal::new(1, 0)) };
            let from = value("from")?;
            if let Some(p) = crate::external_float::expression_external_float(&from).or_else(|| crate::external_float::expression_external_float(&by)) {
                crate::external_float::refuse_external_float(&node, "PERFORM", std::iter::once(p), crate::external_float::ARITHMETIC)?;
            }
            let phrase = part(&node, "until")?;
            let until = self.until(&phrase)?;
            for n in node.child_named("from").iter().chain(&node.child_named("by")) {
                self.no_mentions(n)?;
            }
            let mut set = self.mentions(&target)?;
            set.retain(|m| m.counts());
            out.push(Varying { item, from, by, until, set, tested: self.tested(&phrase)?, node });
        }
        Ok(out)
    }

    fn perform_varying(
        &mut self,
        all: &[Varying],
        test_after: bool,
        after: BlockId,
        round: &dyn Fn(&mut Self),
        s: &Rc<Tree>,
    ) -> Result<()> {
        let reset = |l: &mut Self, v: &Varying| {
            l.assign(v.item.clone(), v.from.clone(), &v.node);
            l.debug_loop(&v.set, &v.node)
        };
        let step = |l: &mut Self, v: &Varying| {
            let sum = binary(Operator::Add, Expression::Item(v.item.clone()), v.by.clone());
            let packed = matches!(&*v.item.kind, Kind::Number(n) if matches!(n.repr, Repr::Packed | Repr::UnsignedPacked));
            let adds = Unchecked::new(l.adds_single_integer(&v.by, false, packed, true));
            l.assign_as(v.item.clone(), sum, adds, true, &v.node);
            l.debug_loop(&v.set, &v.node)
        };
        for v in all {
            reset(self, v)?;
        }
        let start = self.block();
        let tests: Vec<BlockId> = all.iter().map(|_| self.block()).collect();
        let steps: Vec<BlockId> = all.iter().map(|_| self.block()).collect();
        let branch = |l: &mut Self, v: &Varying, yes, no, next| {
            l.test(v.until.clone(), &v.tested, yes, no, &v.node, next)
        };
        let last = all.len() - 1;
        if test_after {
            // The innermost one is tested first. If it is done the one
            // outside of it is, which may go to its next value.
            self.end(End::Jump(start), s, start);
            round(self);
            self.end(End::Jump(tests[last]), s, after);
            for (i, v) in all.iter().enumerate() {
                self.current = tests[i];
                branch(self, v, if i == 0 { after } else { tests[i - 1] }, steps[i], steps[i])?;
                step(self, v)?;
                for inner in &all[i + 1..] {
                    reset(self, inner)?;
                }
                self.end(End::Jump(start), &v.node, after);
            }
        } else {
            self.end(End::Jump(tests[0]), s, start);
            round(self);
            self.end(End::Jump(steps[last]), s, after);
            for (i, v) in all.iter().enumerate() {
                self.current = tests[i];
                let done = if i == 0 { after } else { steps[i - 1] };
                branch(self, v, done, if i == last { start } else { tests[i + 1] }, steps[i])?;
                step(self, v)?;
                for inner in &all[i + 1..] {
                    reset(self, inner)?;
                }
                self.end(End::Jump(tests[i]), &v.node, after);
            }
        }
        Ok(())
    }

    /// See [`crate::Statement::enters`].
    pub(crate) fn enters(&mut self, procedure: ProcedureId) {
        if let Some(&s) = self.within.last() {
            let list = &mut self.statements[s].enters;
            if !list.contains(&procedure) {
                list.push(procedure);
            }
        }
    }

    fn go_to(&mut self, s: &Rc<Tree>, context: Context) -> Result<()> {
        let names = s.children_named("procedureName");
        for n in names.iter() {
            if self.declarative_of(Some(self.procedure(n)?)) != self.declarative_of(context.procedure) {
                return error(s, "not supported: GO TO into a section of the DECLARATIVES, or out of it");
            }
        }
        // [MF] RESTRICT-GOTO: "a syntax error for GO TO statements that transfer control outside the current
        // section" (GUID-52D8FC04).
        if self.program.settings_at(s).restricts_go_to {
            let procedures = &self.program.procedures;
            let section = |p: ProcedureId| if procedures[p].is_section { Some(p) } else { procedures[p].section };
            let here = context.procedure.and_then(section);
            for n in names.iter() {
                if section(self.procedure(n)?) != here {
                    return error(s, format!("GO TO {} goes out of the section it is in, which RESTRICT-GOTO does not allow", text_of(n)));
                }
            }
        }
        let targets = names.iter().map(|n| Ok(self.starts[self.procedure(n)?])).collect::<Result<Vec<_>>>()?;
        let altered = context.procedure.filter(|p| self.altered.contains(p));
        match (s.child_named("dependingOn"), targets.as_slice()) {
            (Some(on), [_, ..]) => {
                let item = only(&on)?;
                let on = self.integer_of(self.number_value(&item)?, &item)?;
                self.debug_statement(s)?;
                self.because("", s);
                let otherwise = self.block();
                self.cases = Some(Cases::Switch);
                self.end(End::Switch { on, targets, otherwise }, s, otherwise);
            }
            (None, &[target]) => {
                match altered {
                    Some(paragraph) => self.may_be_altered(paragraph, s),
                    None => self.enters(self.procedure(&names[0])?),
                }
                self.because("", s);
                self.leave(End::Jump(target), s);
            }
            // It does nothing until it is altered.
            (None, []) if nodes(s).is_empty() => {
                if let Some(paragraph) = altered {
                    self.may_be_altered(paragraph, s);
                }
            }
            _ => return unsupported(s),
        }
        Ok(())
    }

    /// Goes to where ALTER put a paragraph, if it did. cobc only takes note of the
    /// GO TO if not.
    fn may_be_altered(&mut self, paragraph: ProcedureId, s: &Rc<Tree>) {
        let otherwise = self.block();
        if self.rules.debugs_by_cause {
            self.because("", s);
        }
        self.end(End::Altered { paragraph, otherwise }, s, otherwise);
        if !self.rules.debugs_by_cause {
            self.at_line(s);
        }
    }

    fn alter(&mut self, s: &Rc<Tree>) -> Result<()> {
        // NOALTER of Micro Focus: "specify NOALTER if the program has no ALTER", and nothing more (HRCDRHCDIR16).
        if !self.program.settings.flags.alter {
            return error(s, "not supported: ALTER with NOALTER, whose page tells only that the program then has none (HRCDRHCDIR16)");
        }
        for a in nodes(s) {
            let names = a.children_named("procedureName");
            let [from, to] = names.as_slice() else { return unsupported(s) };
            let (paragraph, to) = (self.procedure(from)?, self.procedure(to)?);
            let first = self.program.procedures[paragraph].node.child_named("sentence").and_then(|s| nodes(&s).first().cloned());
            let is_go_to = |s: Rc<Tree>| only(&s).is_ok_and(|s| s.is_node_named("goToStatement") && !s.has_child("dependingOn"));
            if self.program.procedures[paragraph].is_section || !first.is_some_and(is_go_to) {
                return error(s, format!("{} is not a paragraph with nothing but a GO TO", text_of(from)));
            }
            if self.declarative_of(Some(paragraph)) != self.declarative_of(Some(to)) {
                return error(s, "not supported: GO TO into a section of the DECLARATIVES, or out of it");
            }
            self.add(Operation::Alter { paragraph, to: self.starts[to] }, s);
            self.debug_alter(paragraph, to, s);
        }
        Ok(())
    }

    /// GIVING or RETURNING of GOBACK or EXIT PROGRAM, for Micro Focus: what is in the system
    /// area when the program comes back, or ends the run (HRLHLHPDF907). Without it that is
    /// the RETURN-CODE of the program, which this does not change. The place it gives has the
    /// bytes of the area, and the type and usage which the item after GIVING of the CALL needs
    /// (HRLHLHPDF804): COMP-5 for a number, USAGE POINTER for ADDRESS OF, else that of the item.
    fn give_back(&mut self, given: &Rc<Tree>, s: &Tree) -> Result<Place> {
        self.needs("run.by-value", given)?;
        if self.rules.by_value != ByValue::SystemArea || self.is_method() {
            return unsupported(s);
        }
        if self.returning.is_some() || self.returning_is_first && self.has_giving {
            return error(given, "a program with RETURNING in its header cannot give back anything else");
        }
        // EXIT PROGRAM is only read in a program which was called, unless it is GOBACK there (GUID-4C982429).
        let first = !s.is_node_named("exitStatement") || self.program.settings_at(s).exit_program_goes_back || self.is_suite;
        self.system_area_with(given, s, Roles { called: true, first })
    }

    /// The system area with what follows GIVING or RETURNING of GOBACK, EXIT PROGRAM or STOP RUN. It is for a program which called
    /// this one, in the size of an address (HRLHLHPDF907, HRLHLHPDF804), or the status of the run, whose size
    /// `status_sizes` gives (HRLHLHPDFC06). Each has its own rules: what a caller cannot take ends the run when the statement is
    /// reached in a called program, and what cannot be the status is refused before a run which starts with this program.
    fn system_area_with(&mut self, given: &Rc<Tree>, s: &Tree, roles: Roles) -> Result<Place> {
        self.needs("run.by-value", given)?;
        if self.is_method() {
            return unsupported(s);
        }
        // The area has the size of an address (HRLHLHPDF804), and is COMP-5 of that size,
        // whatever the picture of RETURN-CODE.
        let Some(size) = self.address_size() else { return error(given, "the length of addresses is not known") };
        let digits = match size {
            4 => 10,
            8 => 19,
            _ => return error(given, format!("not supported: a system area of {size} bytes")),
        };
        let mut area = Place { kind: Rc::new(Kind::Number(self.native(digits))), ..self.temporary(&text_of(given), size) };
        // The formats have an identifier or an integer here, a numeric literal without decimals (HRLHLHNOTN), also H"nn"
        // (HRLHLHCLANU014F002).
        let neither = |given: &Rc<Tree>| error(given, format!("{} after GIVING is neither an identifier nor an integer (HRLHLHPDF907, HRLHLHPDF908, HRLHLHPDFC06)", text_of(given)));
        // A b"" literal is an integer where it is a number (GUID-9B910ADC).
        if given.is_node_named("numericLiteral") && self.binary_digits(given)?.is_none() {
            return neither(given);
        }
        let from = match self.number_value(given)? {
            // An item of USAGE POINTER, by its bytes as every item.
            Value::Address(Address::In(p)) => Value::Operand(Operand::Item(p)),
            // ZERO stands for a literal also where only a numeric one can be (HRLHLHCLANU014F004), and 0 is taken in
            // the example `goback returning 0` (GUID-3F646409).
            Value::Operand(Operand::Figurative(Figurative::Zero)) => Value::Operand(Operand::Number(Decimal::new(0, 0), 1)),
            other => other,
        };
        let from = match from {
            // SET of the area, as USAGE POINTER, to the address.
            Value::Address(at @ Address::Of(_)) => {
                // GOBACK sets "an arbitrary returned value" in the program which runs first (HRLHLHPDF908).
                if !roles.called {
                    return error(given, no_status(&text_of(given)));
                }
                // The runner of a test suite needs a number, as RETURN-CODE does.
                if self.is_suite {
                    let text = no_number(&text_of(given));
                    self.when(Condition::Not(Box::new(Condition::Called)), s, |l| l.add(Operation::Fail(text), s));
                }
                let pointer = Pointer { is_little: self.rules.has_little_pointers(), of_program: false };
                let area = Place { kind: Rc::new(Kind::Pointer(pointer)), ..area };
                self.point(vec![area.clone()], at, given, s)?;
                return Ok(area);
            }
            Value::Operand(Operand::Number(n, _)) if n.scale <= 0 => {
                let fits = |size: usize| match size {
                    2 => i16::try_from(n.value).is_ok(),
                    4 => i32::try_from(n.value).is_ok(),
                    8 => i64::try_from(n.value).is_ok(),
                    _ => false,
                };
                let sizes = self.status_sizes(area.size, roles);
                let longest = *sizes.iter().max().expect("there is a size");
                let text = text_of(given);
                let called = (!fits(area.size)).then(|| format!("{text} does not fit in the {} bytes of the system area", area.size));
                let first = (!fits(longest)).then(|| format!("{text} does not fit in {}", self.of_status(&sizes)));
                self.refuse_in(roles, called, first, given, s)?;
                // The system gets the low 4 bytes of the area, as those of a RETURN-CODE which is longer than it.
                let n = if fits(area.size) { n } else { Decimal::new(n.value as i32 as i128, 0) };
                // A constant (level 78) stands for its literal: the area has that as its name, not the name of the constant.
                if !crate::is_integer_given(&area) {
                    area.name = n.value.to_string();
                }
                Operand::Number(n, digits)
            }
            // RETURN-CODE is what the area gets without GIVING too, as a MOVE to COMP-5, whatever size and usage it has here
            // (HRLHLHPDFC06, HRLHLHPDF907; `goback returning return-code` in GUID-82574520).
            Value::Operand(Operand::Item(p)) if self.is_return_code(&p) => Operand::Item(p),
            Value::Operand(Operand::Item(p)) => return self.item_in_system_area(p, area, given, s, roles),
            Value::Operand(Operand::Figurative(_) | Operand::Text(_) | Operand::Number(..)) => return neither(given),
            _ => return unsupported(given),
        };
        self.add(Operation::Move { from, to: vec![area.clone()] }, s);
        Ok(area)
    }

    /// [MF] The sizes which an item can have as the status of the run (HRLHLHPDFC06). From Visual COBOL 3.0 on the page has it depend on
    /// RTNCODE-SIZE, the size of RETURN-CODE. The books before have the item hold what the system area holds, which is `area`, the size
    /// of an address (HRLHLHPDF804), and be typically S9(9) COMP-5, whatever RTNCODE-SIZE says.
    fn status_sizes(&self, area: usize, roles: Roles) -> Vec<usize> {
        match self.program.settings.rules.mf_status_has_rtncode_size() {
            // The runner of a test suite is a caller, but STOP RUN ends the run there too.
            _ if self.is_suite && roles.called => vec![area],
            true => vec![self.return_code.size],
            false if area == 4 => vec![4],
            false => vec![4, area],
        }
    }

    /// [GC] What a MOVE of characters to a number sends where cobc 3.2 does not go by the characters alone (measured, see
    /// docs/evidence/README.md): to RETURN-CODE and SORT-RETURN, and from a function whose first argument is a number.
    fn characters_as_cobc(&self, from: Operand, to: &Place, node: &Tree) -> Result<Operand> {
        /// The longest item which cobc takes digit by digit.
        const BY_DIGITS: usize = 9;
        let is_number = matches!(&*to.kind, Kind::Number(_) | Kind::Floating(_)) || to.kind.numeric_editing().is_some();
        if self.rules.zoned_moves != cobaltite_rules::ZonedMoves::ByCharacters || !is_number {
            return Ok(from);
        }
        if let Operand::Function(call) = &from {
            if let Some((name, is_edited)) = number_as_first_argument(call) {
                let what = match is_edited {
                    true => {
                        "a numeric-edited item whose characters are not all digits, spaces, commas and a point of its number: cobc 3.2 \
                         takes its number, but loses the sign for some functions"
                    }
                    false => "a number with a sign: cobc 3.2 keeps the sign for some functions and receivers only",
                };
                let text = format!("not supported: moving to {} the result of a function of characters whose argument {name} is {what}", to.name);
                return error(node, text);
            }
        }
        let is_sort_return = self.sort_return.as_ref().is_some_and(|r| to.part.is_none() && (to.area, to.address, to.size) == (r.area, r.address, r.size));
        if !self.is_return_code(to) && !is_sort_return {
            return Ok(from);
        }
        match from {
            Operand::Item(p) if matches!(&*p.kind, Kind::Text | Kind::RightText) && p.size <= BY_DIGITS => {
                if p.part.is_some() {
                    let text = format!(
                        "not supported: moving a part of {} to {}: of an item of up to {BY_DIGITS} characters cobc 3.2 takes others than \
                         those of the part",
                        p.name, to.name
                    );
                    return error(node, text);
                }
                // Each character is a digit there, by its last four bits, as those of an item PIC 9(n) are.
                let digits = Number { repr: Repr::Zoned(SignPlace::Last), signed: false, ..Number::counter(p.size as u32) };
                Ok(Operand::Item(Place { kind: Rc::new(Kind::Number(digits)), ..p }))
            }
            Operand::Text(t) if !t.iter().all(u8::is_ascii_digit) => {
                let text = format!(
                    "not supported: moving to {} a nonnumeric literal whose characters are not all digits: cobc 3.2 makes another number \
                     of them there than of an item with these characters",
                    to.name
                );
                error(node, text)
            }
            other => Ok(other),
        }
    }

    /// Whether it is the special register RETURN-CODE, all of it.
    pub(crate) fn is_return_code(&self, p: &Place) -> bool {
        let code = &self.return_code;
        p.part.is_none() && p.item == code.item && (&p.name, &p.area, p.address, p.size) == (&code.name, &code.area, code.address, code.size)
    }

    /// These sizes, as the messages have them.
    fn of_status(&self, sizes: &[usize]) -> String {
        let all: Vec<String> = sizes.iter().map(usize::to_string).collect();
        let why = if self.program.settings.rules.mf_status_has_rtncode_size() { ", which RTNCODE-SIZE gives" } else { "" };
        format!("the {} bytes of the status of the run{why} (HRLHLHPDFC06)", all.join(" or "))
    }

    /// Refuses a run which starts with this program, before anything of it is executed ([`Program::as_first`]). The operation is for a
    /// program which is not the first and has no caller either: one which EXEC CICS LINK or XCTL starts, or in Java a class with `main`
    /// that the program of another translation calls.
    fn refuse_as_first(&mut self, text: String, given: &Tree, s: &Tree) {
        self.as_first.get_mut().refused.push(Error { position: position(given), text: text.clone() });
        self.add(Operation::Fail(text), s);
    }

    /// Refuses what neither of the roles can take, or what one cannot in that one. The texts are why not.
    fn refuse_in(&mut self, roles: Roles, called: Option<String>, first: Option<String>, given: &Tree, s: &Tree) -> Result<()> {
        match (called.filter(|_| roles.called), first.filter(|_| roles.first)) {
            (None, None) => {}
            (Some(text), first) if first.is_some() || !roles.first => return error(given, text),
            (Some(text), _) => self.when(Condition::Called, s, |l| l.add(Operation::Fail(text), s)),
            (None, Some(text)) if !roles.called => return error(given, text),
            (None, Some(text)) => self.when(Condition::Not(Box::new(Condition::Called)), s, |l| l.refuse_as_first(text, given, s)),
        }
        Ok(())
    }

    /// See [`system_area_with`](Self::system_area_with).
    fn item_in_system_area(&mut self, p: Place, area: Place, given: &Rc<Tree>, s: &Tree, roles: Roles) -> Result<Place> {
        let name = if p.part.is_some() { text_of(given) } else { p.name.clone() };
        // It is moved to a number where it is used, which can be in another program.
        if self.ignores_picture_of(&p, s) {
            return error(given, self.de_edit_refusal(&format!("not supported: {name} after GIVING with DE-EDIT\"1\", as it is an edited item")));
        }
        let sizes = self.status_sizes(area.size, roles);
        let is_comp_5 = crate::is_of_type(&p.kind, &area.kind, self.rules.is_little_endian) && p.part.is_none();
        // Decimals and P in the PICTURE make it another type than the integer which the area is.
        let is_scaled = matches!(&*p.kind, Kind::Number(n) if n.scale != 0);
        let of_area = format!("{name} after GIVING has to have the {} bytes of the system area", area.size);
        let of_status = format!("{name} after GIVING has to have {}", self.of_status(&sizes));
        // Whether its length is right, or a condition with which it is not.
        let sized = |sizes: &[usize], wrong: &str| {
            let mut unless = None;
            for &size in sizes {
                match given_size(&p, size) {
                    Some(GivenSize::Fits) => return Ok(None),
                    Some(GivenSize::Wrong) => {}
                    Some(GivenSize::Unless(condition)) => {
                        unless = Some(match unless {
                            Some(before) => Condition::And(Box::new(before), Box::new(condition)),
                            None => condition,
                        });
                    }
                    None => return Err(format!("not supported: {name} after GIVING, whose length depends on an OCCURS DEPENDING ON")),
                }
            }
            unless.map(Some).ok_or_else(|| wrong.to_string())
        };
        // An alphanumeric item can have fewer: as many "as is required to hold the return value" (HRLHLHPDF907), as in HRLHLHEXAM03.
        let is_short = roles.called && p.size < area.size && p.part.is_none() && !p.varies() && matches!(*p.kind, Kind::Text | Kind::RightText) && !self.is_plain_group(&p);
        let called = if is_short { Ok(None) } else { sized(&[area.size], &of_area) };
        // What a program which called this one gets.
        let given_area = Place { kind: p.kind.clone(), size: if is_short { p.size } else { area.size }, ..area.clone() };
        let mut first = sized(&sizes, &of_status);
        // What the runner of a test suite gets is no status, but a MOVE of the item, as RETURN-CODE does (HRLHLHPDF804).
        let to_runner = self.is_suite && roles.called;
        if to_runner {
            if first.is_ok() && check_move(&Operand::Item(p.clone()), &area.name, &area.kind, given).is_err() {
                first = Err(no_number(&name));
            }
        } else if first.is_ok() && roles.first && (!is_comp_5 || is_scaled) {
            let why = if is_comp_5 { "it is not an integer" } else { "it is not COMP-5" };
            // A program which called this one cannot get it at any level.
            let nor = match called.is_err() && roles.called {
                true => format!(", and a program which called this one can only get {} bytes", area.size),
                false => String::new(),
            };
            let place = format!("not supported: {name} after GIVING as the status of the run, as {why}{nor}");
            let decided = match check_move(&Operand::Item(p.clone()), &area.name, &area.kind, given) {
                // The status is what a MOVE makes of it, if the policy accepts that.
                Ok(()) if roles.called => self.decide_as_first("UCA041", &place).map(|_| ()),
                Ok(()) => self.decide("UCA041", &place).map(|_| ()),
                Err(_) => Err(no_status(&name)),
            };
            if let Err(text) = decided {
                // The point says more than the size for a caller, which another item would have to have as well.
                if called.is_err() && roles.called {
                    return error(given, text);
                }
                first = Err(text);
            }
        }
        match (&called, &first) {
            // An item of another size has to fit in both, as it is not known here how the program is used.
            (Err(_), Err(_)) if roles.called && sizes != [area.size] => return error(given, format!("{of_area}, or {} if the run starts with this program", self.of_status(&sizes))),
            (Err(text), Err(_)) if roles.called => return error(given, text.clone()),
            (_, Err(text)) if !roles.called => return error(given, text.clone()),
            (Err(text), _) if !roles.first => return error(given, text.clone()),
            _ => {}
        }
        // COMP-5 with the size of the area is right in both roles, by its bytes.
        let is_the_same = is_comp_5 && !is_scaled && roles.called && called.is_ok() && first.is_ok();
        // For a program which called this one: its bytes, as if this were the description of the area. A pointer as well, as SET
        // of the area would be.
        let bytes = Operation::Move {
            from: Operand::Item(Place { kind: Rc::new(Kind::Text), ..p.clone() }),
            to: vec![Place { kind: Rc::new(Kind::Text), ..given_area.clone() }],
        };
        let checked = |l: &mut Self, size: std::result::Result<Option<Condition>, String>, wrong: String| match size {
            Err(text) => {
                l.add(Operation::Fail(text), s);
                false
            }
            // Only known when it is executed.
            Ok(Some(condition)) => {
                l.when(condition, s, |l| l.add(Operation::Fail(wrong), s));
                true
            }
            Ok(None) => true,
        };
        let to_caller = |l: &mut Self| {
            if checked(l, called, of_area) {
                l.add(bytes, s);
            }
        };
        if !roles.first || is_the_same {
            to_caller(self);
            return Ok(given_area);
        }
        // For the system: "as if a MOVE statement had been executed" to COMP-5 (HRLHLHPDFC06). A group is moved by its bytes, those
        // of the status, so it is COMP-5 of them.
        let from = match self.is_plain_group(&p) && !to_runner {
            true => Place { kind: Rc::new(Kind::Number(self.native(match p.size { 2 => 5, 4 => 10, _ => 19 }))), ..p.clone() },
            false => p.clone(),
        };
        let to = area.clone();
        let to_system = |l: &mut Self| -> Result<()> {
            if let Err(text) = first {
                match to_runner {
                    true => l.add(Operation::Fail(text), s),
                    false => l.refuse_as_first(text, given, s),
                }
            } else if checked(l, first, of_status) {
                let from = Operand::Item(from);
                l.check_moved(&from, s);
                l.move_to(from, vec![(to, given.clone())], s)?;
            }
            Ok(())
        };
        if !roles.called {
            to_system(self)?;
            return Ok(area);
        }
        let mut moved = Ok(());
        self.choose(Condition::Called, s, to_caller, |l| moved = to_system(l));
        moved?;
        Ok(given_area)
    }

    /// EXIT PROGRAM: in a program which was not called it goes on, or, with EXITPROGRAM"GOBACK" of
    /// Micro Focus, it is GOBACK there, which ends the run (GUID-4C982429, HRLHLHPDF908). In a called
    /// program it is the same with both, closing the files with RM.
    fn exit_program(&mut self, given: Option<Place>, s: &Rc<Tree>) {
        let next = self.block();
        if !self.program.settings_at(s).exit_program_goes_back {
            self.end(End::Leave { or: Some(next), given }, s, next);
            return;
        }
        let back = self.block();
        self.end(End::Leave { or: Some(back), given: given.clone() }, s, back);
        self.end(End::Leave { or: None, given }, s, next);
    }

    fn exit(&mut self, s: &Rc<Tree>, context: Context) -> Result<()> {
        // With RM it closes the files of the program, see `Program::exit_closes_files`.
        let has_externals = (0..self.program.files.len()).any(|f| self.external_name(f).is_some());
        if upper(s).starts_with("EXIT PROGRAM") && self.program.settings.rm == Some(false) {
            if has_externals {
                return error(s, "not supported: EXIT PROGRAM with RM in a program with EXTERNAL files, as the page does not tell whether it closes them");
            }
            self.closing_exits.push(position(s));
        }
        if let Some(phrase) = s.child_named("returningPhrase") {
            if !upper(s).starts_with("EXIT PROGRAM ") {
                return unsupported(s);
            }
            let given = only(&phrase)?;
            let given = self.give_back(&given, s)?;
            self.exit_program(Some(given), s);
            return Ok(());
        }
        let is_section = |p: ProcedureId| self.program.procedures[p].is_section;
        let target = match upper(s).as_str() {
            "EXIT" => return Ok(()),
            "EXIT METHOD" if self.is_method() => {
                let next = self.block();
                self.end(End::Leave { or: None, given: None }, s, next);
                return Ok(());
            }
            // `check.functions.place` tells of it elsewhere (HRLHLHPDF907).
            "EXIT FUNCTION" if self.is_user_function() => {
                let next = self.block();
                self.end(End::Leave { or: None, given: None }, s, next);
                return Ok(());
            }
            "EXIT PROGRAM" if self.is_method() => return error(s, "a method ends with EXIT METHOD or GOBACK, not EXIT PROGRAM"),
            "EXIT PROGRAM" => {
                self.exit_program(None, s);
                return Ok(());
            }
            "EXIT PARAGRAPH" => context.procedure.filter(|&p| !is_section(p)).map(|p| self.ends[p]),
            "EXIT SECTION" => {
                let section = context.procedure.map(|p| self.program.procedures[p].section.unwrap_or(p));
                section.filter(|&p| is_section(p)).map(|p| self.ends[p])
            }
            "EXIT PERFORM" => context.inline.map(|i| i.0),
            "EXIT PERFORM CYCLE" => context.inline.map(|i| i.1),
            _ => return unsupported(s),
        };
        let Some(target) = target else { return error(s, format!("there is nothing here for {}", upper(s))) };
        self.leave(End::Jump(target), s);
        Ok(())
    }
}

pub(crate) fn part(node: &Rc<Tree>, name: &str) -> Result<Rc<Tree>> {
    node.child_named(name).map_or_else(|| unsupported(node), Ok)
}

pub(crate) fn has_size_error(s: &Tree) -> bool {
    s.has_child("onSizeError") || s.has_child("notOnSizeError")
}

impl Lowerer<'_> {
    /// Whether the targets of the arithmetic statement `s` keep their values on a size error: with ON SIZE ERROR,
    /// and with NOT ON SIZE ERROR alone where `run.not-on-size-error-alone` is "keep" (cobc 3.2).
    pub(crate) fn is_checked(&self, s: &Tree) -> bool {
        s.has_child("onSizeError") || s.has_child("notOnSizeError") && self.rules.not_alone_size_errors == cobaltite_rules::NotAlone::Keep
    }

    /// NOT ON SIZE ERROR alone where that is as without a phrase ("If the ON SIZE ERROR phrase is not specified",
    /// yaGIFm~isanvDJYFRzN45g; RM/COBOL LRM p. 202): the targets
    /// get what they get without it, and a size error skips the phrase ([`Unchecked::REPORTS`]).
    pub(crate) fn reports(&self, s: &Tree) -> bool {
        !s.has_child("onSizeError") && s.has_child("notOnSizeError") && self.rules.not_alone_size_errors == cobaltite_rules::NotAlone::NoPhrase
    }

    /// [MF] NOT ON SIZE ERROR alone, as without a phrase, with CHECKDIV"ACOS": refused, as its page tells only what
    /// DIVIDE without ON SIZE ERROR does on division by zero (HRCDRHCDIR1U), not whether that is a size error for the phrase.
    fn reports_with_acos(&self, s: &Tree) -> Result<()> {
        if self.reports(s) && self.rules.division_by_zero == cobaltite_rules::DivisionByZero::Dividend {
            let place = "not supported: NOT ON SIZE ERROR without ON SIZE ERROR with CHECKDIV\"ACOS\", as its page does not tell whether division by zero is then a size error (HRCDRHCDIR1U)";
            return error(s, crate::syntax::refused_point(cobaltite_rules::unspecified::registry().decide("UAR007", &self.program.settings.rules.unspecified), place));
        }
        Ok(())
    }

    /// Which targets of the arithmetic statement `s`, which computes `values`, end the program on a size
    /// error without ON SIZE ERROR, by `run.size-error-decimal`, `-binary` and `-bytes` (see
    /// [`Unchecked`]). With `host-arithmetic` (HRCDRHCDIR8C) DISPLAY, COMP-3 and COMP-6 targets lose their
    /// high-order digits only when no source is in floating point, there is no `**` and no intrinsic
    /// function, and no operand, no intermediate result and nothing of what is composed of the operands has
    /// more than 31 digits, as the forms which this gives them count them.
    pub(crate) fn unchecked(&self, s: &Tree, values: &[&Expression]) -> Unchecked {
        use cobaltite_rules::SizeErrors;
        let mut bits = 0;
        match self.rules.decimal_size_errors {
            SizeErrors::Cut => {}
            // "bytes" is only a value of size-error-binary, "notrunc-cut" of size-error-bytes.
            SizeErrors::Undefined | SizeErrors::Bytes | SizeErrors::NotruncCut => bits |= Unchecked::DECIMAL | Unchecked::OTHER,
            SizeErrors::HostArithmetic => {
                bits |= Unchecked::OTHER;
                if !is_host_arithmetic(s, values) {
                    bits |= Unchecked::DECIMAL | Unchecked::HOST;
                }
            }
        }
        match self.rules.binary_size_errors {
            SizeErrors::Cut => {}
            SizeErrors::Bytes => bits |= Unchecked::BINARY | Unchecked::BINARY_BYTES,
            _ => bits |= Unchecked::BINARY,
        }
        if self.reports(s) {
            bits |= Unchecked::REPORTS;
        }
        if self.rules.bytes_size_errors != SizeErrors::Cut {
            bits |= Unchecked::BYTES;
            if self.rules.bytes_size_errors == SizeErrors::NotruncCut {
                bits |= Unchecked::WHOLE_CUT;
            }
        }
        // For IBM and GnuCOBOL the bytes decide (TRUNC(BIN), no binary-truncate).
        if self.rules.surroundings == cobaltite_rules::Surroundings::MicroFocus {
            bits |= Unchecked::BY_PICTURE;
        }
        Unchecked::new(bits)
    }
}

/// [MF] Whether HOSTARITHMETIC cuts the high-order digits of a decimal target of `s` (HRCDRHCDIR8C):
/// see [`Lowerer::unchecked`].
fn is_host_arithmetic(s: &Tree, values: &[&Expression]) -> bool {
    fn has_power(t: &Tree) -> bool {
        // `**` by an integral literal can be products by now.
        t.is_node_named("power") || t.children().iter().any(|c| has_power(c))
    }
    /// Digits before and after the point of what `e` computes, and in `widest` the most digits of it or any part.
    /// The forms of intermediate results are capped at their limit, so a sum, a product and a quotient are counted
    /// from their operands: a sum has one integer digit more than the wider and the most decimals, a product the
    /// digits of both, a quotient the integer digits of the dividend and the decimals of the divisor before the point.
    fn shape(e: &Expression, widest: &mut u32) -> Option<(u32, u32)> {
        let split = |digits: u32, scale: i32| match scale {
            s if s < 0 => (digits + s.unsigned_abs(), 0),
            s => (digits.saturating_sub(s as u32), s as u32),
        };
        let (integer, decimals) = match e {
            Expression::Function(_) | Expression::Float(_) => return None,
            Expression::Number(n) => split(n.value.unsigned_abs().checked_ilog10().map_or(1, |d| d + 1), n.scale),
            Expression::Item(p) => match &*p.kind {
                Kind::Number(n) => split(n.digits, n.scale),
                // "送り側項目が浮動小数点項目ではない" (HRCDRHCDIR8C), which only point UAR001 reaches.
                Kind::Floating(_) => return None,
                _ => (0, 0),
            },
            Expression::Value(form) => (form.integer, form.decimals),
            Expression::Negate(e) => shape(e, widest)?,
            Expression::Binary { operator: Operator::Power, .. } => return None,
            Expression::Binary { operator, left, right, form } => {
                let ((li, ld), (ri, rd)) = (shape(left, widest)?, shape(right, widest)?);
                let (i, d) = match operator {
                    Operator::Multiply => (li + ri, ld + rd),
                    Operator::Add | Operator::Subtract => (li.max(ri) + 1, ld.max(rd)),
                    _ => (li + rd, ld),
                };
                (i.max(form.integer), d.max(form.decimals))
            }
        };
        *widest = (*widest).max(integer + decimals);
        Some((integer, decimals))
    }
    let fits = |e: &&Expression| {
        let mut widest = 0;
        !e.is_float() && shape(e, &mut widest).is_some() && widest <= 31
    };
    !has_power(s) && values.iter().all(fits)
}

fn sum(all: Vec<Expression>, node: &Tree) -> Result<Expression> {
    all.into_iter().reduce(|a, b| binary(Operator::Add, a, b)).map_or_else(|| unsupported(node), Ok)
}

/// [GC] The figurative constant ZERO in arithmetic: it has the value 0, and is no literal 0 for the rules of one integer.
fn figurative_zero() -> Expression {
    Expression::Negate(Box::new(Expression::Number(Decimal::ZERO)))
}

/// Whether a MOVE of an edited number to an item of this kind takes its value, which DE-EDIT decides.
pub fn is_number_for_de_edit(kind: &Kind) -> bool {
    matches!(kind, Kind::Number(_) | Kind::Floating(_)) || kind.numeric_editing().is_some()
}

/// [MF] Why a MOVE of the edited item `name` with DE-EDIT"1" stops the run (point UDI033, HRCDRHCDIR2K): see `move_to`.
pub fn not_all_digits(name: &str, policy: &cobaltite_rules::unspecified::Policy) -> String {
    let place = format!("not supported: moving {name} {NOT_ALL_DIGITS}");
    crate::syntax::refused_point(cobaltite_rules::unspecified::registry().decide("UDI033", policy), &place)
}

const NOT_ALL_DIGITS: &str = "with DE-EDIT\"1\", as its characters are not all digits";

/// Whether the operation is that of [`not_all_digits`]. Java checks the characters where it moves them.
pub fn is_not_all_digits(o: &Operation) -> bool {
    matches!(o, Operation::Fail(text) if text.contains(NOT_ALL_DIGITS))
}

fn shown_by(function: TextFunction, arguments: Vec<Given<Operand>>, number: Option<Expression>) -> Operand {
    Operand::Function(Box::new(TextCall { function, arguments, numbers: number.into_iter().collect(), part: None, is_national: false }))
}

/// [RM] The operand after `STOP RUN` when it is an integer data item or a literal (HRLHLHDRMF01U922).
fn rm_stop_run_operand(s: &Rc<Tree>) -> Option<Rc<Tree>> {
    match parts(s).as_slice() {
        [Part::Word(stop), Part::Node(endpoint), Part::Node(operand)]
            if stop == "STOP" && endpoint.name() == Some("endpoint") && upper(endpoint).trim() == "RUN" && matches!(operand.name(), Some("identifier" | "literal")) =>
        {
            Some(operand.clone())
        }
        _ => None,
    }
}

/// [MF] What follows GIVING or RETURNING of STOP RUN: the operand, and the integer of SIZE if there is one.
fn stop_run_gives(s: &Rc<Tree>) -> Option<Vec<Rc<Tree>>> {
    match parts(s).as_slice() {
        [Part::Word(stop), Part::Node(endpoint), Part::Word(giving), rest @ ..]
            if stop == "STOP" && endpoint.name() == Some("endpoint") && upper(endpoint).trim() == "RUN" && matches!(giving.as_str(), "GIVING" | "RETURNING") =>
        {
            Some(rest.iter().filter_map(|p| if let Part::Node(n) = p { Some(n.clone()) } else { None }).collect())
        }
        _ => None,
    }
}

/// Who can get what follows GIVING: a program which called this one, and the system.
#[derive(Clone, Copy)]
struct Roles {
    called: bool,
    first: bool,
}

/// What a program which is called without GIVING ends with when it gives back the bytes of an address, which are no number.
fn no_number(name: &str) -> String {
    format!("{name} does not have a valid number in it, which RETURN-CODE and the runner of the test suite need (HRLHLHPDF804)")
}

/// The refusal, at every level, of what a MOVE cannot send to a number as the status of the run.
fn no_status(name: &str) -> String {
    format!("not supported: {name} after GIVING as the status of the run, as it is not COMP-5 and cannot be moved to a number (HRLHLHPDFC06)")
}

/// Whether an item after GIVING has the bytes of the system area ("identifier-1 must describe the same number of
/// character positions as is required to hold the return value in the system area", HRLHLHPDF907, HRLHLHPDFC06).
enum GivenSize {
    Fits,
    Wrong,
    /// It has not if this condition holds.
    Unless(Condition),
}

/// None: with reference modification up to the end of an item whose length changes.
fn given_size(p: &Place, wanted: usize) -> Option<GivenSize> {
    let known = |fits| Some(if fits { GivenSize::Fits } else { GivenSize::Wrong });
    let Some(part) = &p.part else { return known(p.size == wanted) };
    if wanted % part.width != 0 {
        return known(false);
    }
    // In characters. Without a length the part goes up to the end, so its start tells it.
    let wanted = (wanted / part.width) as i128;
    let (counted, right) = match &part.length {
        Some(length) => (length, wanted),
        None if !p.has_fixed_length() => return None,
        None => (&part.start, (p.size / part.width) as i128 - wanted + 1),
    };
    match counted {
        Expression::Number(n) => known(n.to_integer().is_some_and(|n| n as i128 == right)),
        _ if right < 1 => known(false),
        _ => Some(GivenSize::Unless(Condition::Numbers(counted.clone(), Relation::NotEqual, Expression::Number(Decimal::new(right, 0))))),
    }
}

/// What can be done where [`check_move`] refuses what FROM sends to a record of this kind.
fn remedy_of_from(from: &Operand, to: &Kind) -> sem::into::Remedy {
    use sem::into::Remedy;
    let is_number = matches!(to, Kind::Number(_) | Kind::Floating(_)) || to.numeric_editing().is_some();
    match from {
        Operand::Item(p) if is_number && matches!(&*p.kind, Kind::Edited(e) if !e.is_numeric) => Remedy::ItemOfCharacters,
        Operand::Item(p) if matches!(&*p.kind, Kind::Number(n) if n.scale > 0) && matches!(to, Kind::Text | Kind::RightText | Kind::Edited(_)) && !is_number => Remedy::RecordWhichIsGroup,
        _ => Remedy::None,
    }
}

/// Whether the sending item or literal can be moved to the receiving item.
pub(crate) fn check_move(from: &Operand, name: &str, kind: &Kind, node: &Tree) -> Result<()> {
    let target_is_number = matches!(kind, Kind::Number(_)) || kind.numeric_editing().is_some();
    if matches!(kind, Kind::Pointer(_)) || matches!(from, Operand::Item(p) if matches!(&*p.kind, Kind::Pointer(_))) {
        return error(node, format!("this cannot be moved to {name}, as one of the two is a pointer"));
    }
    if matches!(kind, Kind::Dbcs(..)) || from.is_dbcs() {
        return match matches!(kind, Kind::Dbcs(..)) && from.is_dbcs() {
            true => Ok(()),
            false => error(node, format!("not supported: this MOVE to {name}, as the code page of DBCS characters is not known")),
        };
    }
    let is_number = matches!(from, Operand::Item(p) if matches!(&*p.kind, Kind::Number(_)));
    if from.is_national() && !is_number && matches!(kind, Kind::Text | Kind::RightText | Kind::Edited(_)) && !target_is_number {
        return error(node, format!("{name} cannot receive national characters, only what FUNCTION DISPLAY-OF makes of them"));
    }
    // [MF] An external floating-point item (HRLHLHPDFA02): moved to and from numbers, numeric-edited items, COMP-1
    // and COMP-2 and other external floating-point items; elementary alphanumeric or alphanumeric-edited data on either
    // side is not yet done (the MOVE table has one column for internal and external floating point).
    if crate::external_float::is_external_float(kind) {
        let allowed = match from {
            Operand::Number(..) | Operand::Figurative(Figurative::Zero) => true,
            Operand::Item(p) => {
                matches!(&*p.kind, Kind::Number(_) | Kind::Floating(_) | Kind::ExternalFloat(_)) || p.kind.numeric_editing().is_some()
            }
            _ => false,
        };
        return match allowed {
            true => Ok(()),
            false => error(node, format!("not yet: this MOVE to {name}, as moving alphanumeric or alphanumeric-edited data to an external floating-point item is not yet done (HRLHLHPDFA02)")),
        };
    }
    if let Operand::Item(p) = from {
        if crate::external_float::place_external_float(p) {
            let allowed = matches!(kind, Kind::Number(_) | Kind::Floating(_) | Kind::ExternalFloat(_)) || kind.numeric_editing().is_some();
            return match allowed {
                true => Ok(()),
                false => error(node, format!("not yet: this MOVE from {}, as moving an external floating-point item to alphanumeric or alphanumeric-edited data is not yet done (HRLHLHPDFA02)", p.name)),
            };
        }
    }
    let is_floating = |k: &Kind| matches!(k, Kind::Floating(_));
    if is_floating(kind) || matches!(from, Operand::Item(p) if is_floating(&p.kind)) {
        let is_number = match from {
            Operand::Number(..) | Operand::Figurative(Figurative::Zero) => true,
            Operand::Item(p) => matches!(&*p.kind, Kind::Number(_) | Kind::Floating(_)),
            _ => false,
        };
        return match is_number && (target_is_number || is_floating(kind)) {
            true => Ok(()),
            false => error(node, format!("not supported: this MOVE to {name}, as only numbers are moved to and from floating point")),
        };
    }
    let integer = |scale: i32| {
        if target_is_number || scale <= 0 {
            Ok(())
        } else {
            error(node, format!("{name} cannot receive a number with decimals"))
        }
    };
    match from {
        Operand::Number(n, _) => integer(n.scale),
        Operand::Item(p) => match &*p.kind {
            Kind::Number(n) => integer(n.scale),
            // Otherwise it is the number which was edited.
            Kind::Edited(e) if target_is_number && !e.is_numeric => {
                error(node, format!("not supported: moving the alphanumeric-edited {} to a number", p.name))
            }
            Kind::NationalEdited(e) if target_is_number && !e.is_numeric => {
                error(node, format!("not supported: moving the national-edited {} to a number", p.name))
            }
            _ => Ok(()),
        },
        Operand::Figurative(Figurative::Zero) | Operand::Text(_) | Operand::National(_) | Operand::Function(_) => Ok(()),
        Operand::Figurative(_) if target_is_number => {
            error(node, format!("{name} is a number, which cannot receive this constant"))
        }
        Operand::Figurative(_) => Ok(()),
    }
}

/// Whether a sending item of an arithmetic statement is a floating-point literal, as `+7.6E0`;
/// not in the statements of ON SIZE ERROR.
fn has_floating_literal(n: &Rc<Tree>) -> bool {
    !n.is_node_named("nestedStatements") && (n.is_node_named("floatingPoint") || n.children().iter().any(has_floating_literal))
}

/// The case of the edge which a statement in another one is behind, as coverage names it.
fn edge_to(node: &Rc<Tree>) -> Option<String> {
    let phrase = node.parent().filter(|p| p.is_node_named("nestedStatements"))?.parent()?;
    Some(match phrase.name()? {
        "performStatement" => "loop".into(),
        "thenBranch" => "true".into(),
        "elseBranch" => "false".into(),
        "whenOther" => "when:other".into(),
        "when" => {
            let around = phrase.parent().filter(|p| p.is_node_named("evaluateStatement"))?;
            let whens = around.children_named("when");
            format!("when:{}", 1 + whens.iter().position(|w| Rc::ptr_eq(w, &phrase))?)
        }
        "continuationOfStatement" => return None,
        name => case_of(name),
    })
}

/// Whether this phrase of a PERFORM has WITH TEST AFTER.
fn is_tested_after(phrase: &Rc<Tree>) -> bool {
    phrase.child_named("testPosition").is_some_and(|t| upper(&t).ends_with("AFTER"))
}

fn is_loop_tested_after(s: &Rc<Tree>) -> bool {
    s.is_node_named("performStatement") && ["until", "varying"].iter().filter_map(|n| s.child_named(n)).any(|p| is_tested_after(&p))
}

/// Whether two places can have bytes in common, with all occurrences of their tables. [MF] A part which can go beyond its item can be all
/// from there on.
fn overlaps(a: &Place, b: &Place) -> bool {
    let end = |p: &Place| match p.part.as_ref().is_some_and(|part| part.can_leave_item) {
        true => usize::MAX,
        false => p.address + p.size,
    };
    a.area == b.area && a.address < end(b) && b.address < end(a)
}

/// Coverage: numbers the [`Condition::Observed`] of a decision in the order in which they are written,
/// a condition before the values in it, and tells which one each is in.
fn numbered(c: &mut Condition, decision: usize, within: Option<usize>, out: &mut Vec<crate::DecisionCondition>) {
    match c {
        Condition::Observed { decision: d, index, position, inner } => {
            (*d, *index) = (decision, out.len());
            out.push(crate::DecisionCondition { position: position.clone(), within });
            let me = *index;
            numbered(inner, decision, Some(me), out);
        }
        Condition::Not(a) => numbered(a, decision, within, out),
        Condition::And(a, b) | Condition::Or(a, b) => {
            numbered(a, decision, within, out);
            numbered(b, decision, within, out);
        }
        _ => {}
    }
}

/// As what an item of `kind` takes `literal` by the rules of the VALUE clause, if not as by a MOVE (run.set-condition):
/// JUSTIFIED does not count, and an edited item takes a nonnumeric literal or a figurative constant as it is written. A
/// numeric literal is edited.
fn kind_for_value(kind: &Kind, literal: &Operand) -> Option<Kind> {
    let is_numeric = matches!(literal, Operand::Number(..));
    match kind {
        Kind::RightText => Some(Kind::Text),
        Kind::RightNational => Some(Kind::National),
        Kind::Edited(_) if !is_numeric => Some(Kind::Text),
        Kind::NationalEdited(_) if !is_numeric => Some(Kind::National),
        _ => None,
    }
}

/// The first argument of a function of characters, also in a function there, if cobc 3.2 makes another number of the result than
/// its characters are, as it gives it the description of that argument: the name of a number with a sign, or (true) of a
/// numeric-edited item which shows more than its number.
fn number_as_first_argument(call: &TextCall) -> Option<(&str, bool)> {
    let of_place = |p: &Place| match &*p.kind {
        _ if p.part.is_some() => None,
        Kind::Number(n) if n.signed => Some(false),
        kind => kind.numeric_editing().filter(|e| !e.shows_number_alone()).map(|_| true),
    };
    match call.arguments.first()? {
        Given::One(Operand::Item(p)) => of_place(p).map(|e| (p.name.as_str(), e)),
        Given::One(Operand::Function(inner)) => number_as_first_argument(inner),
        Given::Every(every) => of_place(&every.place).map(|e| (every.place.name.as_str(), e)),
        _ => None,
    }
}
