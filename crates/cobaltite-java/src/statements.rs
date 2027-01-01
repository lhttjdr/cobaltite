//! Statements.

use std::collections::HashSet;
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_ir::{
    Area, Condition, End, Expression, Given, NumberFunction, Operand, Operation, Operator, Place, Reading, Relation, Store, Unchecked,
};
use cobaltite_rules::PerformsLeft;
use cobaltite_runtime::{Decimal, Floating, Kind, Repr, MAX_DIGITS};
use cobaltite_semantics::ItemId;

use crate::areas::assigned;
use crate::data::{description_of, expression};
use crate::functions::has_function_to_call_once;
use crate::held::{is_mark, is_number_held, Kept};
use crate::hexadecimal::divides_in_fixed_point;
use crate::names::Scope;
use crate::numbers::{decimals_of, is_native, is_scaled, largest_stored, power, shifted, storage, without, Num, Type, PRIMARY};
use crate::places::{floating_of, literal, number_of};
use crate::procedures::Jump;
use crate::syntax::{body, error, nodes, position, statements, unsupported, upper, Result};
use crate::{key, Translator};

/// Whether control can come to the end of some code.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Reach {
    Yes,
    /// Nothing may follow it in Java.
    No,
    /// It never does, but Java does not know that.
    Never,
}

impl Reach {
    /// For two branches.
    pub fn or(self, other: Reach) -> Reach {
        match (self, other) {
            (Reach::Yes, _) | (_, Reach::Yes) => Reach::Yes,
            (Reach::No, Reach::No) => Reach::No,
            _ => Reach::Never,
        }
    }
}

/// An inline PERFORM which we are in.
struct Loop {
    label: String,
    is_labelled: bool,
    /// A plain `break` would not leave all of it.
    needs_label: bool,
    /// Not a loop, as it is done only once.
    is_block: bool,
    can_continue: bool,
    was_left: bool,
    was_continued: bool,
    /// The number of switches around it.
    switches: usize,
    /// The number of loops of SEARCH around it.
    searches: usize,
}

/// The method which is being written.
#[derive(Default)]
pub(crate) struct Method {
    pub(crate) unit: usize,
    pub lines: crate::lines::Lines,
    pub indent: usize,
    /// Names of variables, and those of fields.
    pub names: Scope,
    loops: Vec<Loop>,
    pub switches: usize,
    /// Loops of SEARCH: `break` and `continue` in them need the label of an inline PERFORM.
    pub searches: usize,
    /// NEXT SENTENCE needs a label on the sentence.
    pub skips_sentence: bool,
    pub(crate) restarts: bool,
    reach: Option<Reach>,
    /// What the statement sets was cleared right before, see `take_clearing`.
    pub is_cleared: bool,
}

impl Method {
    pub fn new(unit: usize, names: Scope) -> Method {
        Method { unit, names, indent: 2, ..Default::default() }
    }

    pub fn line(&mut self, text: impl AsRef<str>) {
        self.lines.push(format!("{}{}", "    ".repeat(self.indent), text.as_ref()));
    }

    pub fn open(&mut self, text: &str) {
        self.line(format!("{text} {{"));
        self.indent += 1;
    }

    pub fn close(&mut self, text: &str) {
        self.indent -= 1;
        self.line(format!("}}{text}"));
    }

    /// Puts code in front of a line which was written before.
    fn prefix(&mut self, line: usize, text: &str) {
        let at = self.lines[line].len() - self.lines[line].trim_start().len();
        self.lines[line].insert_str(at, text);
    }

    /// Puts the lines from this one on into a block.
    pub(crate) fn wrap(&mut self, from: usize, start: &str) {
        self.lines[from..].iter_mut().filter(|l| !l.is_empty()).for_each(|l| l.insert_str(0, "    "));
        let indent = "    ".repeat(self.indent);
        self.lines.insert(from, format!("{indent}{start} {{"));
        self.lines.push(format!("{indent}}}"));
    }
}

/// One of the items of a PERFORM VARYING, as code.
struct Varying {
    /// With its type, if it is a variable of the loop only.
    reset: String,
    /// Without it.
    assigned: String,
    /// Sets the byte which says that an index of each call was SET, where FROM gave it a value (T1350).
    mark_reset: Option<String>,
    step: String,
    go_on: String,
    /// What looks whether the parameters in `assigned` and in `step` are in the bytes which the program was called with.
    reach_first: Option<String>,
    reach_step: Option<String>,
}

/// The checks of a part of a loop, and then that part.
fn after_looks(look: &Option<String>, code: &str) -> Vec<String> {
    look.iter().map(|l| format!("Cobol.done({l})")).chain([code.to_string()]).collect()
}

/// What is set before the loop: the reset of the item, without the byte of an index of each call which the VALUE gives.
fn declares(v: &Varying) -> Vec<String> {
    after_looks(&v.reach_first, &v.reset)
}

/// What is set before the loop: the reset of the item, and the byte of an index of each call which this SET sets.
fn reset_lines(v: &Varying) -> Vec<String> {
    let mut out = declares(v);
    if let Some(mark) = &v.mark_reset {
        out.push(mark.clone());
    }
    out
}

/// READ and RETURN, whose INTO is a MOVE.
fn is_read(s: &Tree) -> bool {
    s.is_node_named("readStatement") || s.is_node_named("returnStatement")
}

impl<'a> Translator<'a> {
    // -- methods and sentences -----------------------------------------------

    /// The statements of a sentence, or [MF] those before or after an ENTRY statement in it; tells
    /// whether what follows can be reached. NEXT SENTENCE before an ENTRY statement would go on
    /// past it, in the next unit, which is not translated.
    pub fn sentence_part(&mut self, s: &Rc<Tree>, part: std::ops::Range<usize>) -> bool {
        let from = self.method.lines.len();
        self.method.skips_sentence = false;
        let all = statements(s);
        let is_cut = part.end < all.len();
        let mut reach = self.statements(&all[part]);
        if self.method.skips_sentence && is_cut {
            let text = "not supported in Java: NEXT SENTENCE before an ENTRY statement in the same sentence";
            self.fail(error::<()>(s, text).unwrap_err());
        }
        if self.method.skips_sentence {
            self.method.wrap(from, "sentence:");
            reach = Reach::Yes;
        }
        self.method.reach = Some(reach);
        reach == Reach::Yes
    }

    pub fn finish_method(&mut self) -> Vec<String> {
        let jumps = self.units[self.method.unit].jumps;
        let reach = self.method.reach.unwrap_or(Reach::Yes);
        let m = &mut self.method;
        if m.restarts {
            if reach != Reach::No {
                m.line(if jumps { "return null;" } else { "return;" });
            }
            m.wrap(0, "restart: while (true)");
        } else if jumps && reach != Reach::No {
            m.line("return null;");
        } else if m.lines.last().is_some_and(|l| l == "        return;") {
            m.lines.pop();
        }
        m.lines.take_marked()
    }

    fn statements(&mut self, all: &[Rc<Tree>]) -> Reach {
        let first = self.method.lines.len();
        for s in all {
            self.position = position(s);
            self.take_clearing(s, first);
            let from = self.method.lines.len();
            for c in self.comments.before(s) {
                self.method.line(format!("// {c}"));
            }
            let start = self.method.lines.len();
            let reach = match self.statement(s) {
                Ok(r) => r,
                Err(e) => {
                    self.fail(e);
                    Reach::Yes
                }
            };
            let beside = self.comments.beside(s);
            match beside {
                Some(b) if self.method.lines.len() == start + 1 => {
                    self.method.lines[start].push_str(&format!(" // {b}"));
                }
                other => {
                    // And those in places which Java does not have.
                    let indent = "    ".repeat(self.method.indent);
                    let rest = self.comments.inside(s).into_iter().chain(other);
                    let rest: Vec<String> = rest.map(|c| format!("{indent}// {c}")).collect();
                    self.method.lines.splice(start.max(from)..start.max(from), rest);
                }
            }
            if reach != Reach::Yes {
                return reach;
            }
        }
        Reach::Yes
    }

    /// Those of a phrase, in a block which was opened.
    pub fn phrase(&mut self, body: Option<&Rc<Tree>>) -> Reach {
        body.map_or(Reach::Yes, |b| self.statements(&statements(b)))
    }

    pub fn operations(&self, node: &Rc<Tree>) -> Vec<&'a Operation> {
        let mut all = self.operations.get(&key(&position(node))).cloned().unwrap_or_default();
        // The checks of the operands are written before the statement (`check_shared`). [MF] DE-EDIT"1": `de_edited` checks the
        // characters with the MOVE.
        all.retain(|o| !matches!(o, Operation::Shares { .. }) && !cobaltite_ir::is_not_all_digits(o) && !crate::held::is_mark(o) && !self.is_index_flag_move(o));
        all
    }

    /// What ends the statement.
    pub(crate) fn ends_of(&self, node: &Rc<Tree>) -> Vec<&'a End> {
        self.ends.get(&key(&position(node))).cloned().unwrap_or_default()
    }

    pub fn condition(&self, node: &Rc<Tree>) -> Result<&'a Condition> {
        let ends = self.ends.get(&key(&position(node)));
        // Not that of a value for a RETURN-CODE whose size is not told, which PERFORM VARYING compares before its own; and not the
        // branch which serial SEARCH runs first on the byte of an index of each call (T1350), which comes before its loop test.
        let is_own = |c: &Condition| !matches!(c, Condition::Or(a, _) if matches!(&**a, Condition::Numbers(Expression::Item(p), ..) if p.name == cobaltite_ir::RETURN_CODE_NUMBER));
        let is_flag = |c: &Condition| match c {
            Condition::Texts(Operand::Item(p), Relation::NotEqual, Operand::Text(t)) if p.item.is_none() && t.len() == 1 && t[0] == b'1' => {
                let owner = self.world.owner(self.id, p.area);
                self.world.all[owner].1.is_unset_flag(p.address)
            }
            Condition::Texts(Operand::Item(p), Relation::Equal, Operand::Text(t)) if p.item.is_none() && t.len() == 1 && t[0] == b'0' => {
                let owner = self.world.owner(self.id, p.area);
                self.world.all[owner].1.is_unset_flag(p.address)
            }
            _ => false,
        };
        let found = ends.into_iter().flatten().find_map(|e| match e {
            End::Branch { condition, .. } if is_own(condition) && !is_flag(condition) => Some(condition),
            _ => None,
        });
        found.map_or_else(|| unsupported(node), Ok)
    }

    fn statement(&mut self, s: &Rc<Tree>) -> Result<Reach> {
        self.at_part(s, |t| t.statement_with_place(s))
    }

    /// Writes the lines of a statement, or of a part of one with a place of its own in the interpreter, as a WHEN or a file of SORT: they
    /// tell where that is, for the messages of errors when it is executed.
    pub(crate) fn at_part<T>(&mut self, part: &Rc<Tree>, write: impl FnOnce(&mut Self) -> T) -> T {
        let place = crate::lines::place(&position(part), &self.source);
        let outer = self.method.lines.current.replace(place);
        // In the order of the interpreter: the sending item of a MOVE comes before the others.
        for p in self.operations(part).into_iter().flat_map(|o| cobaltite_ir::unknown::places(o, None).unwrap_or_default()) {
            crate::lines::subscripts(Some(place), p, &self.ir.files);
        }
        // The condition of a loop stands in its head, which has the place of this phrase.
        if part.is_node_named("varying") || part.is_node_named("until") {
            for p in crate::looks::places_compared(&self.ends_of(part)) {
                crate::lines::subscripts(Some(place), p, &self.ir.files);
            }
        }
        let out = write(self);
        self.method.lines.current = outer;
        out
    }

    fn statement_with_place(&mut self, s: &Rc<Tree>) -> Result<Reach> {
        // Nothing of the operand is evaluated, so nothing of it is checked.
        if self.goes_on(s) {
            return self.statement_itself(s);
        }
        if s.is_node_named("moveStatement") {
            self.refuse_unheld(&self.operations(s))?;
        }
        // A phrase of the statement can have statements with receivers and pairs of their own.
        let turns = self.turns_of(s);
        let of_copy = self.copies_sent(s);
        let outer = (std::mem::replace(&mut self.turns, turns), std::mem::take(&mut self.looked), std::mem::take(&mut self.taken), std::mem::take(&mut self.carried_to), std::mem::replace(&mut self.of_copy, of_copy), self.moving.take(), std::mem::take(&mut self.held_values));
        self.held = None;
        let reach = self.statement_with_looks(s);
        (self.turns, self.looked, self.taken, self.carried_to, self.of_copy, self.moving, self.held_values) = outer;
        reach
    }

    fn statement_with_looks(&mut self, s: &Rc<Tree>) -> Result<Reach> {
        let first = self.statement_parts(s).swap_remove(0);
        self.begin_part(s, 0, &first, self.ends_of(s))?;
        self.section_functions(s)?;
        self.one_pointer_per_record(s)?;
        let outer = std::mem::take(&mut self.late_shares);
        let reach = self.check_shared(s).and_then(|()| self.statement_itself(s)).and_then(|reach| self.all_shares_asked().and_then(|()| self.all_looked_at(s)).map(|()| reach));
        self.late_shares = outer;
        let reach = reach?;
        self.undefined_after(s)?;
        Ok(reach)
    }

    /// The MOVE of INTO of READ and RETURN, as [`Self::move_statement`] has a written one. `sends`: writes the move of a sender which is not in the
    /// storage of the program, or only a part of it.
    pub(crate) fn moves_of_into(&mut self, moves: &[&'a Operation], s: &Rc<Tree>, mut sends: impl FnMut(&mut Self, &'a Operand, &'a Place) -> Result<bool>) -> Result<()> {
        for &o in moves {
            #[allow(clippy::wildcard_enum_match_arm, reason = "What the MOVE of INTO does not have is refused.")]
            match o {
                Operation::Fail(text) if text.starts_with(cobaltite_ir::RETURN_CODE_BEYOND) => self.return_code_beyond(text, s)?,
                // The guard is written with the move, as in `move_statement`.
                Operation::Fail(_) if self.program.settings_at(s).host_num_move => {}
                Operation::Move { from, to } => {
                    // `sends` writes to it too.
                    self.declare_number_for_return_code(o)?;
                    if let [t] = to.as_slice() {
                        if sends(self, from, t)? {
                            continue;
                        }
                    }
                    self.operation(o, s)?;
                }
                _ => return unsupported(s),
            }
        }
        Ok(())
    }

    /// The operations of a MOVE, part by part (`held.rs`).
    fn move_statement(&mut self, s: &Rc<Tree>) -> Result<()> {
        let parts = self.statement_parts(s);
        for (n, part) in parts.iter().cloned().enumerate() {
            if n > 0 {
                self.begin_part(s, n, &part, Vec::new())?;
                self.check_shared_in(&part, s)?;
            }
            self.declare_part(s, n)?;
            for o in part {
                // [MF] HOST-NUMMOVE: `check_moved` of the IR guards a MOVE of a numeric item of USAGE DISPLAY with a
                // branch that fails when its characters are not a valid number (HRCDRHCDIR8U). A statement is
                // translated from its syntax tree here, so the guard is written with the MOVE (`host_num_move_guard`).
                let is_guard = self.program.settings_at(s).host_num_move && matches!(o, Operation::Fail(text) if !text.starts_with(cobaltite_ir::RETURN_CODE_BEYOND));
                // The checks and the variables are written before.
                if is_guard || matches!(o, Operation::Shares { .. }) || cobaltite_ir::is_not_all_digits(o) || is_number_held(o) {
                    continue;
                }
                if is_mark(o) {
                    // The copy of an argument is used by a function whose value has its variable already.
                    if cobaltite_ir::held::is_sender_copy(o) {
                        self.kept = Some(Kept { first: self.method.lines.len(), from: None });
                    }
                    continue;
                }
                self.begin_operation(o, s)?;
                self.declare_number_for_return_code(o)?;
                self.operation(o, s)?;
            }
        }
        Ok(())
    }

    /// The operations of a SET, part by part: one with several groups has held something behind a change (`held.rs`).
    fn set_statement(&mut self, s: &Rc<Tree>) -> Result<()> {
        for (n, part) in self.statement_parts(s).into_iter().enumerate() {
            if n > 0 {
                self.begin_part(s, n, &part, Vec::new())?;
                self.check_shared_in(&part, s)?;
            }
            self.declare_part(s, n)?;
            // The checks and the variables are written before, and a function whose argument was copied has its variable.
            for o in part.into_iter().filter(|o| !matches!(o, Operation::Shares { .. }) && !is_number_held(o) && !is_mark(o)) {
                if self.is_index_flag_move(o) {
                    continue;
                }
                self.begin_operation(o, s)?;
                self.declare_number_for_return_code(o)?;
                self.operation(o, s)?;
            }
        }
        Ok(())
    }

    /// [MF] The end of a run where a number beyond 4 bytes goes to RETURN-CODE and its size is not told (HRCDRHCDIR5S), with the
    /// condition for it where that is only known in the run.
    fn return_code_beyond(&mut self, text: &str, s: &Rc<Tree>) -> Result<()> {
        let at = key(&position(s));
        let is_it = |b: &cobaltite_ir::Block| b.operations.iter().any(|(o, p)| matches!(o, Operation::Fail(t) if t == text) && key(p) == at);
        let ir = self.ir;
        let condition = ir.blocks.iter().find_map(|b| match &b.end {
            End::Branch { condition, yes, .. } if is_it(&ir.blocks[*yes]) => Some(condition),
            _ => None,
        });
        let text = crate::encoded::quoted_text(text);
        let line = match condition {
            // What is sent can be another one now: that is asked where the copy was made.
            Some(condition) if self.kept.as_ref().is_some_and(|k| k.from.is_some()) => {
                let test = self.test(condition, false)?.code;
                let name = self.method.names.add("beyond");
                self.line_at_copy(format!("boolean {name} = {test};"));
                format!("if ({name}) Cobol.fail({text});")
            }
            Some(condition) => format!("if ({}) Cobol.fail({text});", self.test(condition, false)?.code),
            None => format!("Cobol.fail({text});"),
        };
        self.method.line(line);
        Ok(())
    }

    fn statement_itself(&mut self, s: &Rc<Tree>) -> Result<Reach> {
        match s.name().unwrap_or_default() {
            "moveStatement" => {
                let done = self.move_statement(s);
                (self.moving, self.kept) = (None, None);
                done?;
            }
            "setStatement" => self.set_statement(s)?,
            "declareStatement" | "allocateStatement" | "freeStatement" => {
                for o in self.operations(s) {
                    self.begin_operation(o, s)?;
                    self.declare_number_for_return_code(o)?;
                    self.operation(o, s)?;
                }
            }
            "displayStatement" => return self.display(s),
            // [MF] HRLHLHPDF906, as a DISPLAY; what CHANGED keeps in the run unit is not in Java.
            "exhibitStatement" if s.child_tokens().iter().any(|t| t.text().eq_ignore_ascii_case("CHANGED")) => return self.no("EXHIBIT CHANGED, not yet"),
            "exhibitStatement" => return self.display(s),
            "initializeStatement" => self.initialize(s)?,
            "addStatement" | "subtractStatement" | "multiplyStatement" | "divideStatement" | "computeStatement" => {
                return self.arithmetic(s);
            }
            "ifStatement" => return self.if_statement(s),
            "evaluateStatement" => return self.evaluate(s),
            "performStatement" => return self.perform(s),
            "goToStatement" => return self.go_to(s),
            "alterStatement" => self.alter(s)?,
            "initiateStatement" | "generateStatement" | "terminateStatement" => self.report_statement(s)?,
            "suppressStatement" => {
                for o in self.operations(s) {
                    self.operation(o, s)?;
                }
            }
            "searchStatement" => return self.search(s),
            "exitStatement" => return self.exit(s),
            "continueStatement" | "useStatement" => {}
            // Nothing where they are ignored (Settings::ignores_trace, ignores_enter); all else is refused when it is lowered.
            "readyTraceStatement" | "resetTraceStatement" | "enterStatement" => {}
            // Of Micro Focus: they free the locks for records.
            "commitStatement" | "rollbackStatement" => {
                if self.operations(s).iter().any(|o| matches!(o, Operation::FreeRecordLocks)) {
                    self.method.line("CobolFile.freeAllRecords();");
                }
            }
            // [MF] OLDNEXTSENTENCE: it does what CONTINUE does (HRCDRHCDIR4Q).
            "nextSentenceStatement" if self.program.settings_at(&s).next_sentence_continues => {}
            "nextSentenceStatement" => {
                self.method.skips_sentence = true;
                self.method.line("break sentence;");
                return Ok(Reach::No);
            }
            "openStatement" | "closeStatement" | "deleteFileStatement" => self.open_or_close(s)?,
            "unlockStatement" => self.unlock(s)?,
            "readStatement" => return self.read(s),
            "returnStatement" => return self.read(s),
            "writeStatement" | "rewriteStatement" => return self.write(s),
            "releaseStatement" => return self.write(s),
            "deleteStatement" | "startStatement" => return self.delete_or_start(s),
            "sortStatement" | "mergeStatement" => self.sort(s)?,
            "stringStatement" => return self.string(s),
            "unstringStatement" => return self.unstring(s),
            "inspectStatement" => self.inspect(s)?,
            "acceptStatement" => self.accept(s)?,
            "callStatement" => return self.call_program(s),
            "invokeStatement" => return self.invoke(s),
            "cancelStatement" => self.cancel(s)?,
            "gobackStatement" if upper(s) != "GOBACK" => return self.give_back(s),
            "stopStatement" if self.stop_gives(s) => return self.give_back(s),
            "gobackStatement" if self.is_called() => return Ok(self.go_back()),
            "stopStatement" if self.pauses(s) => self.pause(s)?,
            "stopStatement" | "gobackStatement" => {
                // [RM] STOP RUN with an integer stores it in RETURN-CODE before it ends (HRLHLHDRMF01U922; RM/COBOL
                // Language Reference Manual, second edition, p. 424).
                for o in self.operations(s) {
                    self.operation(o, s)?;
                }
                return Ok(self.end_run());
            }
            "execSQLStatement" => self.exec_sql(s)?,
            _ if crate::markup::is_one(s) => return self.markup(s),
            // It only tells how the precompiler works, as in cobaltite-ir.
            "execTextDataStatement" if cobaltite_semantics::oracle_option(s).is_some() => {}
            _ => return unsupported(s),
        }
        Ok(Reach::Yes)
    }

    pub(crate) fn operation(&mut self, o: &'a Operation, s: &Rc<Tree>) -> Result<()> {
        self.begin_operation(o, s)?;
        self.reach_of_operation(o, s)?;
        match o {
            Operation::Move { from, to } => {
                // A copy was looked at when it was made, and has no marks.
                let is_kept = self.is_kept(from);
                let taken = if is_kept { None } else { self.take_not_known_for(from, to)? };
                // [MF] HOST-NUMMOVE (HRCDRHCDIR8U): the guard of `check_moved` of the IR, written with the MOVE.
                if !is_kept && (s.is_node_named("moveStatement") || is_read(s)) {
                    if let Some(guard) = self.host_num_move_guard(from, s)? {
                        self.method.line(guard);
                    }
                }
                // Each receiver gets it right after it is stored.
                self.not_known = taken;
                let moved = self.move_to_all(from, to);
                let taken = self.not_known.take();
                moved?;
                if let Some(taken) = taken {
                    self.method.line(format!("{taken}.back();"));
                }
            }
            Operation::Compute { value, stores, checked: false, unchecked, .. } => self.undefined_by(*unchecked, |t| t.compute(value, stores, s.is_node_named("setStatement")))?,
            // [MF] SWITCH-TYPE"1": with more than one program a switch which one sets is its own, which the
            // switches of all programs together here are not (HRCDRHCDIR6V).
            Operation::Switch { .. } if self.ir.own_switches && self.world.all.len() > 1 => {
                return self.no("SET of a switch where each program has switches of its own (SWITCH-TYPE\"1\" of Micro Focus) and the run has more than one program");
            }
            // [MF] SWITCH-TYPE"2": what a program changed is lost when it ends before another is called (HRCDRHCDIR6V), which
            // the interpreter refuses where a switch is read so, and Java does not check.
            Operation::Switch { .. } if self.ir.iso_switches && self.world.all.len() > 1 => {
                return self.no(crate::ISO_SWITCHES);
            }
            Operation::Switch { number, on } => {
                self.switches.insert(*number);
                self.method.line(format!("CobolSwitches.on[{number}] = {on};"));
            }
            Operation::Fail(text) if text.starts_with(cobaltite_ir::RETURN_CODE_BEYOND) => self.return_code_beyond(text, s)?,
            Operation::Point { to, at } => self.point(to, at)?,
            Operation::PointBy { pointer, by } => self.point_by(pointer, by)?,
            Operation::Allocate { size, first, pieces, to } => self.allocate(size, first.as_ref(), pieces, to)?,
            Operation::Free { pointer } => self.free(pointer)?,
            Operation::SetObject { to, from, class, .. } => self.set_object(to, from.as_ref(), class.as_deref())?,
            Operation::SetClass { to, class } => self.set_class(to, class)?,
            Operation::Sql(q) => self.sql(q)?,
            Operation::Outside(what) => self.outside(what)?,
            // Of statements which have a translation of their own, or none.
            Operation::Count(..)
            // `operations` leaves it out: `late_shares` has what it asks.
            | Operation::Shares { .. }
            | Operation::CheckOccurrences { .. }
            | Operation::Compute { .. }
            | Operation::Divide { .. }
            | Operation::Accept { .. }
            | Operation::Display { .. }
            | Operation::Pause { .. }
            | Operation::Unlock { .. }
            | Operation::FreeRecordLocks
            | Operation::ForgetException
            | Operation::Fill { .. }
            | Operation::String { .. }
            | Operation::Unstring { .. }
            | Operation::Tally { .. }
            | Operation::Replace { .. }
            | Operation::Convert { .. }
            | Operation::Alter { .. }
            | Operation::Open { .. }
            | Operation::Close { .. }
            | Operation::DeleteFile { .. }
            | Operation::Read { .. }
            | Operation::Write { .. }
            | Operation::Print { .. }
            | Operation::PrintPage { .. }
            | Operation::Fail(..)
            | Operation::SaveFrame(..)
            | Operation::RestoreFrame(..)
            | Operation::Rewrite { .. }
            | Operation::Delete { .. }
            | Operation::Start { .. }
            | Operation::SortBegin { .. }
            | Operation::SortUsing { .. }
            | Operation::SortRecords { .. }
            | Operation::SortGiving { .. }
            | Operation::SortDeclared { .. }
            | Operation::SortEnd { .. }
            | Operation::SortTable { .. }
            | Operation::Release { .. }
            | Operation::Return { .. }
            | Operation::Cancel { .. }
            | Operation::Receive { .. }
            | Operation::Send { .. }
            | Operation::Purge { .. }
            | Operation::SwitchPaths { .. }
            | Operation::MessageCount { .. }
            | Operation::DisplayOnScreen(..)
            | Operation::AcceptOnScreen(..)
            | Operation::CallForScreen(..)
            | Operation::Markup(..) => return unsupported(s),
        }
        Ok(())
    }

    /// DISPLAY UPON ENVIRONMENT-NAME and ENVIRONMENT-VALUE (HRLHLHPDF80D) and SET ENVIRONMENT of
    /// GnuCOBOL: the variables which the program sets, which the filename mapping reads before
    /// those of the system (BKFHFHNAMEU002), see `Cobol.Environment`. A name is read in the
    /// encoding of the source, strictly, as the interpreter reads it (`name_of_variable`), which
    /// `Cobol.Environment` takes to refuse a name with a character of more than one code.
    fn outside(&mut self, what: &'a cobaltite_ir::Outside) -> Result<()> {
        let trims = self.ir.rules.surroundings == cobaltite_ir::Surroundings::GnuCobol;
        match what {
            cobaltite_ir::Outside::Name(name) => {
                let name = self.variable_name(name)?;
                let encoding: String = crate::encoded::encoding_arguments(self.ir).iter().map(|e| format!(", {e}")).collect();
                self.method.line(format!("Cobol.Environment.name({name}{encoding});"));
            }
            cobaltite_ir::Outside::SetValue(value) => {
                let code = self.set_environment(value)?;
                self.method.line(code + ";");
            }
            cobaltite_ir::Outside::SetVariable { name, value } => {
                let name = self.variable_name(name)?;
                let value = self.text(value, 1)?.code;
                let encoding: String = crate::encoded::encoding_arguments(self.ir).iter().map(|e| format!(", {e}")).collect();
                self.method.line(format!("Cobol.Environment.set({name}, {value}, {trims}{encoding});"));
            }
            _ => return self.no(crate::undefined::NOT_OUTSIDE),
        }
        Ok(())
    }

    /// The call which gives the variable whose name was chosen this value, false if none was.
    fn set_environment(&mut self, value: &Operand) -> Result<String> {
        let trims = self.ir.rules.surroundings == cobaltite_ir::Surroundings::GnuCobol;
        let value = self.text(value, 1)?.code;
        Ok(format!("Cobol.Environment.setValue({value}, {trims})"))
    }

    /// The Java expression of the name of an environment variable: a literal read now, an item
    /// when the program runs.
    fn variable_name(&mut self, name: &Operand) -> Result<String> {
        match name {
            Operand::Text(bytes) => {
                let to = bytes.iter().rposition(|b| !matches!(b, b' ' | 0)).map_or(0, |i| i + 1);
                let name = self.ir.name_of_bytes(&bytes[..to]).map_err(|e| crate::Error {
                    position: self.position.clone(),
                    text: format!("the name of the environment variable X'{}': {e}, the encoding in which the source is read", bytes.iter().map(|b| format!("{b:02X}")).collect::<String>()),
                })?;
                Ok(crate::encoded::quoted_text(&name))
            }
            Operand::Item(p) => {
                let chars = self.text(name, 1)?.code;
                self.name_in_item(&chars, crate::encoded::Named::Variable, &p.name)
            }
            _ => self.no("the name of an environment variable which is no literal or alphanumeric item"),
        }
    }

    /// Whether a STOP statement is one with a literal, which goes on after the operator, unlike STOP RUN.
    pub(crate) fn pauses(&self, s: &Rc<Tree>) -> bool {
        matches!(self.operations(s).first(), Some(Operation::Pause { .. }))
    }

    /// STOP with a literal: the text for the operator, who lets the program go on with a line, as
    /// `pause` of the interpreter has it (`Cobol.pause`).
    fn pause(&mut self, s: &Rc<Tree>) -> Result<()> {
        let [Operation::Pause { text }] = self.operations(s)[..] else { return unsupported(s) };
        // The interpreter shows it on the screen once the screen is used (`pause` in cobaltite-interp); Java
        // refuses DISPLAY and ACCEPT on the screen, and here also the CALLs for it, so it never has a screen.
        let screens = self.world.all.iter().flat_map(|(_, l)| &l.blocks).flat_map(|b| &b.operations);
        if screens.map(|(o, _)| o).any(|o| matches!(o, Operation::DisplayOnScreen(_) | Operation::AcceptOnScreen(_) | Operation::CallForScreen(_))) {
            return self.no("STOP with a literal in a run which uses the screen");
        }
        let text = self.displayed(text)?;
        self.method.line(format!("Cobol.pause({text});"));
        Ok(())
    }

    /// DISPLAY UPON ENVIRONMENT-NAME and ENVIRONMENT-VALUE with ON EXCEPTION and NOT ON EXCEPTION, as `display_outside` of
    /// cobaltite-ir has them: only a value for which no name was chosen is an exception.
    fn display_outside(&mut self, what: &'a cobaltite_ir::Outside, s: &Rc<Tree>) -> Result<Reach> {
        let (failed, mut succeeded) = (body(s, "onException"), body(s, "notOnException"));
        if succeeded.is_none() && !self.ir.rules.display_has_exceptions {
            succeeded = failed.as_ref().and_then(cobaltite_ir::misplaced).and_then(|p| p.child_named("nestedStatements"));
        }
        // A phrase after it can be that of a statement around it, which has it then.
        let has_phrases = self.condition(s).is_ok();
        match what {
            cobaltite_ir::Outside::SetValue(value) if has_phrases => {
                let code = self.set_environment(value)?;
                let is_set = self.method.names.add("isSet");
                self.method.line(format!("boolean {is_set} = {code};"));
                self.branch(&format!("!{is_set}"), &is_set, failed.as_ref(), succeeded.as_ref())
            }
            _ => {
                self.outside(what)?;
                Ok(if has_phrases { self.phrase(succeeded.as_ref()) } else { Reach::Yes })
            }
        }
    }

    fn display(&mut self, s: &Rc<Tree>) -> Result<Reach> {
        if let [Operation::Outside(what)] = self.operations(s)[..] {
            return self.display_outside(what, s);
        }
        // Its statements are always executed (`display` of cobaltite-ir); elsewhere the phrase is of a statement around it.
        if self.ir.rules.display_has_exceptions && s.has_child("notOnException") {
            return self.no("NOT ON EXCEPTION of a DISPLAY");
        }
        for o in self.operations(s) {
            let Operation::Display { items, newline, to_errors, file } = o else {
                // [MF] The record at the address in a pointer which the DISPLAY dereferences.
                if let Operation::Point { to, at } = o {
                    self.point(to, at)?;
                    continue;
                }
                if let Operation::DisplayOnScreen(_) = o {
                    return self.no("DISPLAY on the screen");
                }
                if let Operation::Outside(_) = o {
                    self.operation(o, s)?;
                    continue;
                }
                return unsupported(s);
            };
            let mut parts: Vec<String> = Vec::new();
            let mut text: Vec<u8> = Vec::new();
            for i in items {
                // Literals next to each other are one.
                if let Operand::Text(t) = i {
                    text.extend(t);
                    continue;
                }
                if !text.is_empty() {
                    parts.push(self.displayed(&Operand::Text(std::mem::take(&mut text)))?);
                }
                parts.push(self.displayed(i)?);
            }
            if !text.is_empty() {
                parts.push(self.displayed(&Operand::Text(text))?);
            }
            // [MF] OUTDD (HRCDRHCDIR4Z).
            if let Some((file, width)) = file {
                let field = self.to_open(*file)?;
                let text = if parts.is_empty() { "\"\"".to_string() } else { parts.join(" + ") };
                self.method.line(format!("{field}.display({text}, {newline}, {width}, {}, {});", self.ir.files[*file].cuts_longer, self.decided_point("UDI079")));
                continue;
            }
            let method = match (*to_errors, *newline) {
                (false, true) => "outPrintln",
                (false, false) => "outPrint",
                (true, true) => "errPrintln",
                (true, false) => "errPrint",
            };
            self.method.line(format!("Cobol.{method}({});", crate::encoded::concatenated(&parts)));
        }
        Ok(Reach::Yes)
    }

    fn initialize(&mut self, s: &Rc<Tree>) -> Result<()> {
        if nodes(s).iter().any(|n| !matches!(n.name(), Some("identifier" | "qualifiedDataName" | "replacing"))) {
            return unsupported(s);
        }
        let replaces = s.has_child("replacing");
        // FASTINIT: the FILLER items of the first element go to the others before the group is
        // initialized, in the area of the group which the INITIALIZE after them is of.
        let mut copies: Vec<(&Place, &Place)> = Vec::new();
        let mut of_copies: Vec<&'a Operation> = Vec::new();
        for o in self.after_held(s)? {
            // The looks for those copies stand where the copies are written.
            if crate::areas::fast_copy(o).is_some() {
                of_copies.push(o);
            } else {
                for of in std::mem::take(&mut of_copies).into_iter().chain([o]) {
                    self.begin_operation(of, s)?;
                    self.passed_over(of)?;
                }
            }
            if let Operation::CheckOccurrences { cut, name } = o {
                self.check_counts(name, cut)?;
                continue;
            }
            if let Some(copy) = crate::areas::fast_copy(o) {
                copies.push(copy);
                continue;
            }
            if !copies.is_empty() {
                // With an item after BY the IR has a MOVE for each item, and no group to copy in.
                let Operation::Fill { to: group, .. } = o else {
                    if let (true, Operation::Move { .. }) = (replaces, o) {
                        return self.no("INITIALIZE with an item after BY of a table whose first element FASTINIT copies to the others (its FILLER items and pointers)");
                    }
                    return unsupported(s);
                };
                let Some(item) = group.item.filter(|_| group.part.is_none() && group.cut.is_none() && self.is_viewed(group.item.unwrap_or_default())) else {
                    return unsupported(s);
                };
                let area = self.area_of(item, group)?;
                for (from, to) in copies.drain(..) {
                    let at = |p: &Place| p.address.checked_sub(group.address).filter(|a| a + p.size <= group.size).map(|a| a + 1);
                    let (Some(a), Some(b)) = (at(from), at(to)) else { return unsupported(s) };
                    // [MF] FASTINIT copies the FILLER items of the first element with their marks of undefined bytes and of bytes which
                    // are not known, also those of ACCEPT ... FROM ENVIRONMENT and of a NULL: what the first has undefined or not known
                    // is so in all, and what it has a value for defines the others (HRLHLHPDF90B). `rawText` copies the bytes without a
                    // look at unknown marks; `copyMarks` takes the marks of the source, replaces those of the destination and adds them.
                    let (src, dst) = (self.method.names.add("copyFrom"), self.method.names.add("copyTo"));
                    self.method.line(format!("Cobol.Area {src} = {area}.part({a}, {});", from.size));
                    self.method.line(format!("Cobol.Area {dst} = {area}.part({b}, {});", to.size));
                    self.method.line(format!("{dst}.set({src}.rawText());"));
                    self.method.line(format!("Cobol.copyMarks({src}, {dst});"));
                }
                self.moving = Some(o);
            }
            // REPLACING by an item is a MOVE to each item of the category; one in a table is
            // there once for each occurrence, at its address, see `element_of`.
            if let (true, Operation::Move { from, to }) = (replaces, o) {
                if let [t] = to.as_slice() {
                    if let Some(element) = self.element_of(t)? {
                        self.move_to_all(from, std::slice::from_ref(&element))?;
                        continue;
                    }
                }
                self.operation(o, s)?;
                continue;
            }
            // A pointer gets NULL, or with REPLACING what it says; for Micro Focus an object reference
            // too. Those in a table are there for each occurrence, as with a MOVE.
            if let Operation::Point { to, at } = o {
                let mut elements = Vec::new();
                for t in to {
                    elements.push(self.element_of(t)?.unwrap_or_else(|| t.clone()));
                }
                self.point(&elements, at)?;
                continue;
            }
            if let Operation::SetObject { to, from, class, .. } = o {
                let element = self.element_of(to)?.unwrap_or_else(|| to.clone());
                self.set_object(&element, from.as_ref(), class.as_deref())?;
                continue;
            }
            // Spaces for a part, whatever it is a part of.
            if let Operation::Move { to, .. } = o {
                if matches!(to.as_slice(), [t] if t.part.is_some()) {
                    self.operation(o, s)?;
                    continue;
                }
            }
            let Operation::Fill { to, pieces } = o else { return unsupported(s) };
            if replaces {
                let Some(item) = to.item.filter(|_| to.part.is_none() && to.cut.is_none()) else { return unsupported(s) };
                // In an area the bytes which the IR has go there as they are.
                if self.is_viewed(item) {
                    let to = &self.found_once(to, pieces.len())?;
                    let area = self.area_of(item, to)?;
                    for (offset, bytes) in pieces {
                        let text = crate::areas::characters(bytes);
                        self.method.line(format!("{area}.part({}, {}).set({text});", offset + 1, bytes.len()));
                    }
                    continue;
                }
                self.initialize_replacing(item, to, pieces, s)?;
                continue;
            }
            let Some(item) = to.item.filter(|_| to.part.is_none()) else { return unsupported(s) };
            let path = self.path(&Place { cut: None, ..to.clone() })?;
            if let Some(cut) = &to.cut {
                // What is after its end stays as it is.
                let count = self.count_in(to, cut)?.code;
                let is_viewed = self.is_viewed(item);
                let counted = if is_viewed { &mut self.fields.areas.counted } else { &mut self.fields.counted };
                counted.insert(item);
                self.method.line(format!("{path}.initialize({count});"));
            } else if self.program.items[item].is_group() {
                if self.is_viewed(item) {
                    self.fields.areas.initialized.insert(item);
                } else {
                    self.fields.initialized.insert(item);
                }
                self.method.line(format!("{path}.initialize();"));
            } else {
                match self.initialized(item) {
                    Some(value) => self.method.line(assigned(&path, &value) + ";"),
                    // An edited item: what the IR puts there, such as an edited zero.
                    None => self.initialize_replacing(item, to, pieces, s)?,
                }
            }
        }
        if !copies.is_empty() {
            return unsupported(s);
        }
        Ok(())
    }

    /// INITIALIZE with an item after BY moves it to each occurrence of an item in a table, at the
    /// address of that occurrence and with only the subscripts of the group after INITIALIZE
    /// (`initialize_by_moves` in cobaltite-ir; "INITIALIZE statement", p. 352 of the Language
    /// Reference of Enterprise COBOL 6.4: each occurrence is set). Here that occurrence gets the
    /// other subscripts as numbers, from where it is. `None` for one with all its subscripts.
    pub(crate) fn element_of(&self, t: &Place) -> Result<Option<Place>> {
        let Some(item) = t.item else { return Ok(None) };
        let items = &self.program.items;
        let chain = self.fields.chain(self.program, item);
        let tables = chain.iter().filter(|&&i| items[i].occurs.is_some()).count();
        if t.subscripts.len() >= tables {
            return Ok(None);
        }
        let refused = || self.no(format!("INITIALIZE with an item after BY of {}, which is in a table, where the occurrence is not known", t.name));
        if t.part.is_some() || t.cut.is_some() || t.slides.is_some() {
            return refused();
        }
        // The item with the groups around it, innermost first, at its first occurrence.
        let name = |i: ItemId| items[i].name.as_deref().unwrap_or("FILLER").to_uppercase();
        let groups: Vec<String> = chain.iter().rev().skip(1).map(|&i| name(i)).collect();
        // A GLOBAL item of a program around this one is among the data of that program, in its own storage.
        let (ir, area) = match t.area {
            Area::Outer(_) => (self.world.all[self.world.owner(self.id, t.area)].1, Area::Own),
            Area::OuterParameter(_, n) => (self.world.all[self.world.owner(self.id, t.area)].1, Area::Parameter(n)),
            Area::OuterBased(_, n) => (self.world.all[self.world.owner(self.id, t.area)].1, Area::Based(n)),
            _ => (self.ir, t.area),
        };
        let mut found = ir.data.iter().filter_map(|d| {
            let is_it = d.area == area && d.name == name(item) && d.groups == groups && d.tables.len() == tables && d.address <= t.address;
            is_it.then(|| occurrences(&t.subscripts, &d.tables, t.address - d.address)).flatten().map(|s| (s, d.address))
        });
        let (Some((subscripts, address)), None) = (found.next(), found.next()) else { return refused() };
        Ok(Some(Place { subscripts, address, ..t.clone() }))
    }

    /// The place of an operation which finds it once, and which Java writes in so many lines: the first of them can change a subscript, which can
    /// be in what is set, so each is in a local variable then. GnuCOBOL finds them again for each item (measured with cobc 3.2, WHN-327), and so do
    /// the lines.
    fn found_once(&mut self, to: &Place, lines: usize) -> Result<Place> {
        match lines > 1 && self.ir.rules.surroundings != cobaltite_rules::Surroundings::GnuCobol {
            true => self.held_at(to),
            false => Ok(to.clone()),
        }
    }

    /// INITIALIZE with REPLACING by a literal, or of an edited item: the bytes
    /// which the IR has for the items it sets, put into each of these items. `to` is where `item` is: its subscripts are those of each of them.
    fn initialize_replacing(&mut self, item: ItemId, to: &Place, pieces: &[(usize, Vec<u8>)], s: &Rc<Tree>) -> Result<()> {
        let mut all = Vec::new();
        if !self.elementary_of_one(item, &mut all) {
            let name = self.program.items[item].name.as_deref().unwrap_or("FILLER");
            return self.no(format!("INITIALIZE {name} REPLACING, as it has OCCURS or REDEFINES"));
        }
        let to = &self.found_once(to, all.len())?;
        let base = self.program.items[item].layout.map_or(0, |l| l.offset) as usize;
        for (offset, bytes) in pieces {
            let mut at = *offset;
            while at < offset + bytes.len() {
                let Some(&(e, size)) = all.iter().find(|(e, _)| self.program.items[*e].layout.is_some_and(|l| l.offset as usize - base == at)) else {
                    return unsupported(s);
                };
                let slice = &bytes[at - offset..(at - offset + size).min(bytes.len())];
                if slice.len() != size {
                    return unsupported(s);
                }
                let place = Place { area: to.area, subscripts: to.subscripts.clone(), ..self.place_of_item(e) };
                let code = match self.format(e) {
                    Some(f) => {
                        let Some(constant) = f.constant(slice) else { return unsupported(s) };
                        assigned(&self.path(&place)?, &constant)
                    }
                    None => self.moved(&Operand::Text(slice.to_vec()), &place)?,
                };
                self.method.line(code + ";");
                at += size;
            }
        }
        Ok(())
    }

    /// The elementary items in a group, with their sizes. False if one of them
    /// has OCCURS or REDEFINES, or is in one which has.
    pub(crate) fn elementary_in(&self, item: ItemId, out: &mut Vec<(ItemId, usize)>) -> bool {
        self.program.items[item].layout.is_some_and(|l| l.occurrences == 1) && self.elementary_of_one(item, out)
    }

    /// The same for one occurrence of an item, which can have OCCURS itself.
    fn elementary_of_one(&self, item: ItemId, out: &mut Vec<(ItemId, usize)>) -> bool {
        let i = &self.program.items[item];
        let Some(l) = i.layout.filter(|_| i.redefines.is_none()) else { return false };
        if !i.is_group() {
            out.push((item, l.size as usize));
            return true;
        }
        i.children.iter().all(|&c| self.elementary_in(c, out))
    }

    // -- arithmetic ----------------------------------------------------------

    fn arithmetic(&mut self, s: &Rc<Tree>) -> Result<Reach> {
        let (failed, succeeded) = (body(s, "onSizeError"), body(s, "notOnSizeError"));
        if self.divides_as_acos(s) {
            return self.divide_of_acos(s);
        }
        let mut reach = Reach::Yes;
        let operations = self.after_held(s)?;
        // NOT ON SIZE ERROR alone, where that is as without the phrase (`Unchecked::REPORTS`): the targets get what they
        // get without it, and a size error skips the phrase. `compute_checked` does that; DIVIDE does not yet.
        let reports = |o: &&Operation| matches!(o, Operation::Divide { unchecked, .. } if unchecked.reports());
        if operations.iter().any(reports) {
            return self.no("DIVIDE with NOT ON SIZE ERROR without ON SIZE ERROR, which is as without the phrase by these rules, so that a size error stores what it stores without it and skips the phrase");
        }
        // ADD and SUBTRACT CORRESPONDING: each is computed, and a size error of any of them counts.
        let found = |o: &&&Operation| matches!(o, Operation::Compute { checked: true, .. }) || matches!(o, Operation::Compute { unchecked, .. } if unchecked.reports());
        let several = operations.iter().filter(found).count() > 1;
        let shared = several.then(|| self.method.names.add("sizeError"));
        if let Some(flag) = &shared {
            self.method.line(format!("boolean {flag} = false;"));
        }
        for o in operations {
            self.begin_operation(o, s)?;
            match o {
                Operation::Compute { value, stores, checked: false, unchecked, .. } if unchecked.reports() => {
                    let shared = shared.as_deref();
                    reach = self.undefined_by(*unchecked, |t| t.compute_checked(value, stores, s, None, succeeded.as_ref(), shared))?;
                }
                Operation::Compute { value, stores, checked: false, unchecked, .. } => self.undefined_by(*unchecked, |t| t.compute(value, stores, false))?,
                Operation::Compute { value, stores, checked: true, unchecked, .. } => {
                    let adds = crate::unused_half::only_adds(*unchecked);
                    let shared = shared.as_deref();
                    reach = self.undefined_by(adds, |t| t.compute_checked(value, stores, s, failed.as_ref(), succeeded.as_ref(), shared))?;
                }
                Operation::Divide { dividend, divisor, quotient, remainder, of_stored, checked: false, unchecked } if !quotient.rounded => {
                    self.undefined_by(*unchecked, |t| t.unless_zero(&[dividend, divisor], |t| t.divide(dividend, divisor, &quotient.to, remainder, *of_stored)))?;
                }
                Operation::Divide { dividend, divisor, quotient, remainder, of_stored, checked, unchecked } => {
                    let phrases = (failed.as_ref(), succeeded.as_ref());
                    reach = self.undefined_by(if *checked { cobaltite_ir::Unchecked::CUT } else { *unchecked }, |t| t.divide_by_store((dividend, divisor), quotient, remainder, *of_stored, *checked, s, phrases.0, phrases.1))?;
                }
                _ => return unsupported(s),
            }
        }
        if let Some(flag) = shared {
            reach = self.branch(&flag, &format!("!{flag}"), failed.as_ref(), succeeded.as_ref())?;
        }
        Ok(reach)
    }

    /// Whether [`Self::divide_of_acos`] writes a statement: its operations stand in two branches.
    pub(crate) fn divides_as_acos(&self, s: &Rc<Tree>) -> bool {
        let is_acos = self.ir.rules.division_by_zero == cobaltite_ir::DivisionByZero::Dividend;
        s.is_node_named("divideStatement") && is_acos && body(s, "onSizeError").is_none() && body(s, "notOnSizeError").is_none()
    }

    /// [MF] DIVIDE with CHECKDIV"ACOS", without ON SIZE ERROR: by zero the quotient and the remainder get the
    /// dividend, see `Lowerer::divide` in cobaltite-ir. With GIVING the first operation is for that.
    fn divide_of_acos(&mut self, s: &Rc<Tree>) -> Result<Reach> {
        let condition = self.condition(s)?;
        let mut operations = self.operations(s);
        if s.child_named("giving").is_some() {
            let o = operations.remove(0);
            let Operation::Compute { value, stores, checked: false, unchecked, .. } = o else { return unsupported(s) };
            let test = self.test(condition, false)?.code;
            self.method.open(&format!("if ({test})"));
            self.begin_operation(o, s)?;
            self.undefined_by(*unchecked, |t| t.compute(value, stores, false))?;
            self.method.close(" else {");
            self.method.indent += 1;
        } else {
            let test = self.test(condition, true)?.code;
            self.method.open(&format!("if ({test})"));
        }
        for o in operations {
            self.begin_operation(o, s)?;
            match o {
                Operation::Compute { value, stores, checked: false, unchecked, .. } => self.undefined_by(*unchecked, |t| t.compute(value, stores, false))?,
                Operation::Divide { dividend, divisor, quotient, remainder, of_stored, checked: false, unchecked } if !quotient.rounded => {
                    self.undefined_by(*unchecked, |t| t.divide(dividend, divisor, &quotient.to, remainder, *of_stored))?;
                }
                Operation::Divide { dividend, divisor, quotient, remainder, of_stored, checked: false, unchecked } => {
                    self.undefined_by(*unchecked, |t| t.divide_by_store((dividend, divisor), quotient, remainder, *of_stored, false, s, None, None))?;
                }
                _ => return unsupported(s),
            }
        }
        self.method.close("");
        Ok(Reach::Yes)
    }

    /// The value which several targets need, if it is not a literal, as a
    /// variable.
    fn set_value(&mut self, value: &Expression, stores: &[Store]) -> Result<()> {
        // With NOT ON SIZE ERROR alone the value is stored once more at a size error (`unchecked_store`).
        let is_shared = stores.len() > 1 || self.unchecked.reports();
        // Each store takes those which it needs.
        let decimals = |t: &Store| match &*t.to.kind {
            Kind::Number(n) => n.scale.max(0) as u32 + t.rounded as u32,
            Kind::Edited(e) => e.decimals() + t.rounded as u32,
            _ => 0,
        };
        let decimals = stores.iter().map(decimals).max().unwrap_or(0);
        self.value_decimals = decimals_of(value, None);
        self.value_is_exact = false;
        self.value_is_filled = self.has_filled(value);
        self.value_unsigned4 = self.unchecked.adds_small() && self.has_unsigned_4byte(value);
        let is_whole = stores.iter().all(|t| t.with.is_none());
        let divides = stores.iter().any(|t| t.with.as_ref().is_some_and(divides));
        let exact = if is_whole { None } else { self.exact_value(value, divides)? };
        let mut n = match exact {
            Some(n) => n,
            None if is_whole && stores.iter().all(|t| floating_of(&t.to).is_none()) => {
                let keeps_sign = stores.iter().any(|t| self.keeps_sign(&t.to));
                self.computed_for(value, decimals, keeps_sign)?
            }
            None => self.number(value)?.without_sign_of_zero(),
        };
        if is_shared && n.literal.is_none() {
            let name = self.method.names.add("value");
            self.method.line(format!("{} {name} = {};", n.kind.name(), n.code));
            (n.code, n.precedence) = (name, PRIMARY);
        }
        self.value = Some(n);
        Ok(())
    }

    /// Writes an arithmetic statement without ON SIZE ERROR, whose targets in `unchecked` end the run
    /// at a size error, as their value is undefined then (yaGIFm~isanvDJYFRzN45g): see `stored_as` and
    /// `edited`, which check them.
    fn undefined_by<T>(&mut self, unchecked: cobaltite_ir::Unchecked, write: impl FnOnce(&mut Self) -> Result<T>) -> Result<T> {
        let before = std::mem::replace(&mut self.unchecked, unchecked);
        let result = write(self);
        self.unchecked = before;
        result
    }

    /// Sets the byte `xIsSet` when an index of each call is given a value, unless the value is the index itself or
    /// begins with it (T1350).
    pub(crate) fn mark_index_set(&mut self, to: &Place, value: &Expression) -> Result<()> {
        if let Some((set, _)) = self.unset_index_set(to) {
            if !cobaltite_ir::value_begins_with(to, value) {
                self.method.line(format!("{set} = true;"));
            }
        }
        Ok(())
    }

    fn compute(&mut self, value: &'a Expression, stores: &'a [Store], mark: bool) -> Result<()> {
        if self.is_hexadecimal(value, stores) && !self.unchecked.is_cut() {
            // Only IBM has hexadecimal floating point, whose rules cut; the stores of that code are not checked.
            return self.no("a size error without ON SIZE ERROR, whose value is undefined, with hexadecimal floating point");
        }
        if self.is_hexadecimal(value, stores) {
            return self.compute_hexadecimal(value, stores);
        }
        if let [s] = stores {
            if s.with.is_none() {
                return self.unless_zero(&[value], |t| {
                    t.shares_late(0)?;
                    t.asks_sign_of_zero = s.asks_sign_of_zero;
                    let before = t.unchecked;
                    t.unchecked = s.unchecked(before);
                    let code = t.assignment(&s.to, value, s.rounded);
                    t.unchecked = before;
                    t.method.line(code? + ";");
                    if mark {
                        t.mark_index_set(&s.to, value)?;
                    }
                    Ok(())
                });
            }
        }
        self.unless_zero(&[value], |t| {
            t.set_value(value, stores)?;
            let same = t.value.as_ref().map(|n| Expression::Value(cobaltite_runtime::Form { integer: 0, decimals: n.scale }));
            let same = same.expect("just set");
            for (n, s) in stores.iter().enumerate() {
                t.shares_late(n)?;
                let with = s.with.as_ref();
                // A single one has the value itself in it.
                let values: Vec<_> = with.into_iter().chain((stores.len() == 1).then_some(value)).collect();
                let own: Vec<_> = with.into_iter().collect();
                t.unless_any_is_zero(&values, &own, &own, |t| {
                    t.asks_sign_of_zero = s.asks_sign_of_zero;
                    let before = t.unchecked;
                    t.unchecked = s.unchecked(before);
                    let code = t.assignment(&s.to, with.unwrap_or(&same), s.rounded);
                    t.unchecked = before;
                    t.method.line(code? + ";");
                    if mark {
                        // Without its own `with`, every store gets `value`, which is what the IR judges the flag by.
                        t.mark_index_set(&s.to, with.unwrap_or(value))?;
                    }
                    Ok(())
                })?;
            }
            Ok(())
        })
    }

    /// Where division by zero changes nothing: puts what computes these values
    /// into an `if` for what they divide by.
    fn unless_zero(&mut self, values: &[&Expression], write: impl FnOnce(&mut Self) -> Result<()>) -> Result<()> {
        self.unless_any_is_zero(values, values, values, write)
    }

    /// `dividing`: those whose divisions by zero are looked for. `sized`: those in which an intermediate result with too many
    /// digits changes nothing either, see [`Translator::size_tests`].
    fn unless_any_is_zero(
        &mut self,
        values: &[&Expression],
        dividing: &[&Expression],
        sized: &[&Expression],
        write: impl FnOnce(&mut Self) -> Result<()>,
    ) -> Result<()> {
        let divisors: Vec<_> = dividing.iter().flat_map(|e| divisors(e)).collect();
        // A negative number to a power with decimals is the same as division by zero.
        let has_powers = self.keeps_digits() && values.iter().any(|e| has_power(e));
        if !self.ir.rules.ignores_division_by_zero() {
            return write(self);
        }
        let mut too_large = Vec::new();
        let bound = self.value_bound();
        sized.iter().for_each(|e| self.find_too_large(e, bound, &mut too_large));
        let has_sizes = !too_large.is_empty();
        if divisors.is_empty() && !has_powers && !has_sizes {
            return write(self);
        }
        // Where a division by zero ends the run, it matters whether it or a result with too many digits comes first.
        let is_order_needed = has_sizes && !divisors.is_empty() && self.ir.rules.refuses_division_by_zero();
        if has_powers || is_order_needed || values.iter().any(|e| has_function_to_call_once(e)) {
            // Those cannot be tested before.
            self.method.open("try");
            let result = self.catching_zero(true, write);
            let name = self.method.names.clone().add("e");
            if has_sizes {
                self.method.close(&format!(" catch (HexFloat.SizeError {name}) {{"));
                self.method.indent += 1;
                self.method.line("// Nothing is stored then.");
            }
            self.method.close(&format!(" catch (Functions.DivisionByZero {name}) {{"));
            self.method.indent += 1;
            if self.ir.rules.refuses_division_by_zero() {
                // A power without a result stays a size error (Fault::NoPower in the interpreter).
                self.method.line(format!("if (!({name} instanceof Functions.NoPower)) throw new IllegalStateException({});", undefined_division()));
            }
            self.method.line("// Nothing is stored then.");
            self.method.close("");
            return result;
        }
        let from = self.method.lines.len();
        if has_sizes {
            self.testing_sizes(|t| t.catching_zero(false, write))?;
            let mut tests = Vec::new();
            for e in sized {
                let bound = self.value_bound();
                self.size_tests(e, bound, &mut tests)?;
            }
            // Nothing is stored if one of them does not fit.
            let fits: Vec<&str> = tests.iter().map(|t| t.trim_start_matches('!')).collect();
            self.method.wrap(from, &format!("if ({})", fits.join(" && ")));
        } else {
            self.catching_zero(false, write)?;
        }
        // If one of them is computed with others, then those come before it.
        let mut tests = Vec::new();
        self.zero_tests(dividing, false, "!=", &mut tests)?;
        if !tests.is_empty() {
            self.method.wrap(from, &format!("if ({})", tests.join(" && ")));
            self.refuse_otherwise();
        }
        Ok(())
    }

    /// The tests whether what these divide by is zero, joined with `||` for the operator `==` and with `&&` for `!=`. What is
    /// computed before a division is read before its divisor is tested, as in `run`: characters which are no number end the
    /// program then (error 163 of Micro Focus, HRRTRHRTSW0E), and are no size error.
    fn zero_tests(&mut self, all: &[&Expression], in_functions: bool, operator: &str, out: &mut Vec<String>) -> Result<()> {
        let mut steps = Vec::new();
        all.iter().for_each(|e| find_steps(e, in_functions, &mut steps));
        let last = steps.iter().rposition(|s| matches!(s, Step::Divisor(_))).map_or(0, |n| n + 1);
        for step in &steps[..last] {
            let test = match step {
                Step::Read(p) => match self.read_test(p, operator)? {
                    Some(test) if !out.contains(&test) => test,
                    _ => continue,
                },
                Step::Divisor(d) => compared_to_zero(&self.testing_sizes(|t| t.number(d))?, operator),
            };
            out.push(test);
        }
        Ok(())
    }

    /// The same for DIVIDE with REMAINDER, whose divisor `b` is `divisor`.
    fn dividend_and_zero(&mut self, a: &Expression, b: &Expression, divisor: &Num, operator: &str) -> Result<String> {
        let mut steps = Vec::new();
        find_steps(a, false, &mut steps);
        let mut tests = Vec::new();
        // One with a function is computed before (`held`).
        for step in steps.iter().filter(|_| !has_function_to_call_once(a) && !has_function_to_call_once(b)) {
            let Step::Read(p) = step else { continue };
            tests.extend(self.read_test(p, operator)?);
        }
        tests.push(compared_to_zero(divisor, operator));
        Ok(tests.join(if operator == "==" { " || " } else { " && " }))
    }

    /// A test which reads an item and changes nothing in the result of the others, if its characters need not be a number and
    /// end the program then.
    fn read_test(&mut self, p: &Place, operator: &str) -> Result<Option<String>> {
        // By their last four bits all characters are digits (GnuCOBOL); the bytes of a packed number need not be one there either.
        let reads_all = self.world.run[self.id].invalid_zoned == cobaltite_runtime::InvalidZoned::LowFourBits;
        let can_end = number_of(p).is_some_and(|n| match n.repr {
            Repr::Zoned(_) | Repr::National(_) => !reads_all,
            Repr::Packed | Repr::UnsignedPacked | Repr::Decimal => true,
            _ => false,
        });
        if !can_end {
            return Ok(None);
        }
        let path = self.path(p)?;
        // A field has a number in any case.
        Ok(path.ends_with(')').then(|| format!("{}Cobol.isRead({path})", if operator == "==" { "!" } else { "" })))
    }

    /// The test that a divisor is not zero, before it is used.
    pub(crate) fn is_not_zero_now(&mut self, e: &Expression) -> Result<String> {
        Ok(compared_to_zero(&self.testing_sizes(|t| t.number(e))?, "!="))
    }

    /// Whether there is a `catch` around it for division by zero.
    fn catching_zero<T>(&mut self, is_caught: bool, write: impl FnOnce(&mut Self) -> Result<T>) -> Result<T> {
        let before = std::mem::replace(&mut self.catches_zero, is_caught);
        let result = write(self);
        self.catches_zero = before;
        result
    }

    /// With ON SIZE ERROR: nothing is stored then.
    fn compute_checked(
        &mut self,
        value: &'a Expression,
        stores: &'a [Store],
        s: &Rc<Tree>,
        failed: Option<&Rc<Tree>>,
        succeeded: Option<&Rc<Tree>>,
        into: Option<&str>,
    ) -> Result<Reach> {
        let all = || std::iter::once(value).chain(stores.iter().filter_map(|t| t.with.as_ref()));
        // NOT ON SIZE ERROR alone as without the phrase (`Unchecked::REPORTS`): a target with a size error gets
        // what it gets without the phrase, see `unchecked_store`; only the simple paths below do that.
        let reporting = self.unchecked.reports();
        if reporting && (self.is_hexadecimal(value, stores) || all().any(|e| has_every(e) || has_power(e) || self.has_hexadecimal_parts(e) || self.has_limited_steps(e))) {
            return self.no("NOT ON SIZE ERROR without ON SIZE ERROR, which is as without the phrase by these rules, with ALL subscripts, **, hexadecimal floating point, or SUM or RANGE of a binary item whose bytes hold more than its PICTURE");
        }
        // Those which find a size error while they compute have a `try` of their own.
        if into.is_some() && (self.is_hexadecimal(value, stores) || all().any(|e| has_every(e) || has_power(e) || self.has_hexadecimal_parts(e) || self.has_limited_steps(e))) {
            return unsupported(s);
        }
        if self.is_hexadecimal(value, stores) {
            return self.compute_hexadecimal_checked(value, stores, failed, succeeded);
        }
        let all = || std::iter::once(value).chain(stores.iter().filter_map(|t| t.with.as_ref()));
        // Except for GnuCOBOL the numbers for the subscript ALL are computed where a size error is caught.
        if all().any(|e| self.has_hexadecimal_parts(e) || self.has_limited_steps(e) || (!self.keeps_digits() && has_every(e))) {
            return self.compute_parts_checked(value, stores, s, failed, succeeded);
        }
        // There zero in MOD and REM ends the program, even with ON SIZE ERROR, except for IBM.
        let is_exact = self.keeps_digits();
        let mut divisors = Vec::new();
        all().for_each(|e| find_divisors(e, !is_exact, &mut divisors));
        // A power can have no result, which is a size error, and zero to the power of zero is one, but
        // also a size error.
        if is_exact && (all().any(has_power) || (!divisors.is_empty() && all().any(has_function_to_call_once))) {
            if into.is_some() || reporting {
                return unsupported(s);
            }
            return self.catching_zero(true, |t| t.compute_parts_checked(value, stores, s, failed, succeeded));
        }
        if divisors.iter().any(|d| contains_division(d)) && !is_exact {
            return unsupported(s);
        }
        // With several targets one whose own division is by zero is left out, and the
        // others are stored.
        let per_store = stores.len() > 1;
        if !per_store {
            self.testing_sizes(|t| t.set_value(value, stores))?;
        }
        let mut tests = Vec::new();
        let dividing: Vec<&Expression> = if per_store { vec![value] } else { all().collect() };
        self.zero_tests(&dividing, !is_exact, "==", &mut tests)?;
        self.size_tests(value, None, &mut tests)?;
        if !per_store {
            let bound = self.value_bound();
            for with in stores.iter().filter_map(|t| t.with.as_ref()) {
                self.size_tests(with, bound, &mut tests)?;
            }
        }
        let same = Expression::Value(cobaltite_runtime::Form { integer: 0, decimals: 0 });

        if let ([t], [], None) = (stores, tests.as_slice(), into) {
            let (test, store) = self.testing_sizes(|c| c.checked_store(t, &same, s))?;
            let Some(failed) = failed else {
                self.method.open(&format!("if ({test})"));
                self.method.line(store);
                let reach = self.phrase(succeeded);
                if reporting && !self.unchecked.stores_as_checked(&t.to.kind) {
                    let store = self.unchecked_store(t)?;
                    self.method.close(" else {");
                    self.method.indent += 1;
                    self.method.line(store);
                }
                self.method.close("");
                return Ok(reach.or(Reach::Yes));
            };
            self.method.open(&format!("if ({test})"));
            self.method.line(store);
            let reach = self.phrase(succeeded);
            self.method.close(" else {");
            self.method.indent += 1;
            let reach = reach.or(self.phrase(Some(failed)));
            self.method.close("");
            return Ok(reach);
        }

        let flag = self.method.names.add("sizeError");
        let start = if tests.is_empty() { "false".to_string() } else { tests.join(" || ") };
        self.method.line(format!("boolean {flag} = {start};"));
        if !tests.is_empty() {
            self.method.open(&format!("if (!{flag})"));
        }
        if per_store {
            self.testing_sizes(|t| t.set_value(value, stores))?;
        }
        for (n, t) in stores.iter().enumerate() {
            self.shares_late(n)?;
            let mut zero = Vec::new();
            if let Some(with) = t.with.as_ref().filter(|_| per_store) {
                self.zero_tests(&[with], !is_exact, "==", &mut zero)?;
                let bound = self.value_bound();
                self.size_tests(with, bound, &mut zero)?;
            }
            if !zero.is_empty() {
                self.method.open(&format!("if ({})", zero.join(" || ")));
                self.method.line(format!("{flag} = true;"));
                self.method.close(" else {");
                self.method.indent += 1;
            }
            let (test, store) = self.testing_sizes(|c| c.checked_store(t, &same, s))?;
            self.method.open(&format!("if ({test})"));
            self.method.line(store);
            self.method.close(" else {");
            self.method.indent += 1;
            self.method.line(format!("{flag} = true;"));
            if reporting && !self.unchecked.stores_as_checked(&t.to.kind) {
                let store = self.unchecked_store(t)?;
                self.method.line(store);
            }
            self.method.close("");
            if !zero.is_empty() {
                self.method.close("");
            }
        }
        if !tests.is_empty() {
            self.method.close("");
        }
        if let Some(into) = into {
            self.method.open(&format!("if ({flag})"));
            self.method.line(format!("{into} = true;"));
            self.method.close("");
            return Ok(Reach::Yes);
        }
        self.branch(&flag, &format!("!{flag}"), failed, succeeded)
    }

    /// What a target gets at a size error without ON SIZE ERROR (`Unchecked::REPORTS`): the store of `compute`,
    /// checked as `self.unchecked` says, of the value which `set_value` set or of the target's own.
    fn unchecked_store(&mut self, t: &'a Store) -> Result<String> {
        let scale = self.value.as_ref().map(|n| n.scale).expect("set by set_value");
        let same = Expression::Value(cobaltite_runtime::Form { integer: 0, decimals: scale });
        let half = self.has_no_half(&t.to)?;
        // The half byte is zero there, so that the store is the usual one.
        let unchecked = Unchecked::new(self.unchecked.bits() & !(Unchecked::ADDS_SINGLE | Unchecked::ADDS_SMALL | Unchecked::STEPS | Unchecked::ADDS_SMALL_PACKED));
        self.asks_sign_of_zero = t.asks_sign_of_zero;
        let store = self.undefined_by(unchecked, |c| c.assignment(&t.to, t.with.as_ref().unwrap_or(&same), t.rounded))? + ";";
        Ok(match half {
            Some(half) => format!("if ({half}) {store}"),
            None => store,
        })
    }

    /// The same if a function in it is computed in floating point of IBM, which can
    /// have a size error of its own. And by the rules of GnuCOBOL for a division which
    /// cannot be tested before.
    fn compute_parts_checked(
        &mut self,
        value: &'a Expression,
        stores: &'a [Store],
        s: &Rc<Tree>,
        failed: Option<&Rc<Tree>>,
        succeeded: Option<&Rc<Tree>>,
    ) -> Result<Reach> {
        let all = || std::iter::once(value).chain(stores.iter().filter_map(|t| t.with.as_ref()));
        let is_exact = self.ir.rules.is_exact();
        if !is_exact && all().any(|e| divides_in_fixed_point(e, false)) {
            return self.no("a division in fixed point with a FUNCTION in floating point and ON SIZE ERROR");
        }
        let flag = self.method.names.add("sizeError");
        self.method.line(format!("boolean {flag} = false;"));
        let has_powers = is_exact && all().any(has_power);
        if has_powers {
            self.method.line("Functions.zeroPower = false;");
        }
        self.is_checked = true;
        let done = self.attempt(&flag, |t| {
            t.set_value(value, stores)?;
            let same = Expression::Value(cobaltite_runtime::Form { integer: 0, decimals: 0 });
            for (n, one) in stores.iter().enumerate() {
                t.shares_late(n)?;
                let store = |t: &mut Self| {
                    let (test, store) = t.checked_store(one, &same, s)?;
                    t.method.open(&format!("if ({test})"));
                    t.method.line(store);
                    t.method.close(" else {");
                    t.method.indent += 1;
                    t.method.line(format!("{flag} = true;"));
                    t.method.close("");
                    Ok(())
                };
                // The others are stored in any case.
                let can_fail = !is_exact || one.with.as_ref().is_some_and(|e| !divisors(e).is_empty() || has_power(e));
                if stores.len() > 1 && can_fail { t.attempt(&flag, store)? } else { store(t)? }
            }
            Ok(())
        });
        self.is_checked = false;
        done?;
        // The one of zero to the power of zero is stored all the same.
        if has_powers {
            self.method.open("if (Functions.zeroPower)");
            self.method.line(format!("{flag} = true;"));
            self.method.close("");
        }
        // What comes then is not in the `try`.
        self.catching_zero(false, |t| t.branch(&flag, &format!("!{flag}"), failed, succeeded))
    }

    /// Writes what computes a result. Gives the test whether it fits, and the
    /// statement to store it.
    fn checked_store(&mut self, t: &'a Store, same: &Expression, s: &Rc<Tree>) -> Result<(String, String)> {
        // The interpreter finds a target before it looks whether the number fits.
        let areas = self.areas_in_place(&t.to);
        self.check_there(&areas);
        if let Some(kind) = floating_of(&t.to) {
            let value = self.number(t.with.as_ref().unwrap_or(same))?;
            let name = self.method.names.add("result");
            self.method.line(format!("BigDecimal {name} = {};", if value.kind == Type::Big { value.code } else { value.big() }));
            let java = if kind == Floating::Short { "Float" } else { "Double" };
            let store = assigned(&self.path(&t.to)?, &format!("Cobol.to{java}({name})")) + ";";
            return Ok((format!("Cobol.fits{java}({name})"), store));
        }
        let decimals = match number_of(&t.to) {
            Some(n) if !is_native(&n) => n.scale.max(0) as u32,
            None if floating_of(&t.to).is_none() => match self.edited_decimals(&t.to) {
                Some(decimals) => decimals,
                None => return unsupported(s),
            },
            _ => return unsupported(s),
        } + t.rounded as u32;
        let keeps_sign = self.keeps_sign(&t.to);
        let value = self.computed_for(t.with.as_ref().unwrap_or(same), decimals, keeps_sign)?;
        self.asks_sign_of_zero = t.asks_sign_of_zero;
        let (test, store) = self.checked_value(value, &t.to, t.rounded, s)?;
        Ok((self.fits_with_half(test, &t.to)?, store))
    }

    /// The test whether a number fits into a target, which has to be a number
    /// which is not COMP-5, or numeric-edited without P, and the statement which
    /// stores it. What computes it is written before.
    fn checked_value(&mut self, value: Num, to: &Place, rounded: bool, s: &Rc<Tree>) -> Result<(String, String)> {
        let asks = std::mem::take(&mut self.asks_sign_of_zero);
        if number_of(to).is_none() && floating_of(to).is_none() {
            // A numeric-edited item: its digits before the point have to be enough.
            let Some(decimals) = self.edited_decimals(to) else { return unsupported(s) };
            let picture = self.program.items[description_of(self.program, to.item.expect("an edited item"))].picture.as_ref();
            let digits = picture.map_or(0, |p| p.digits as i32 - p.scale);
            let value = value.cut(decimals, rounded, self.keeps_sign(to));
            let name = self.method.names.add("result");
            self.method.line(format!("{} {name} = {};", value.kind.name(), value.code));
            let test = format!("Cobol.fits({name}, {digits})");
            let result = Num::new(name, PRIMARY, value.kind, value.max, value.scale, value.can_be_negative);
            let store = assigned(&self.path(to)?, &self.edited(result, to)) + ";";
            return Ok((test, store));
        }
        let Some(n) = number_of(to).filter(|n| !is_native(n)) else { return unsupported(s) };
        if is_scaled(&n) {
            // With P in the picture: only the digits are kept, and these have to fit.
            let digits = storage(n);
            let Some((kind, max)) = self.field_type_of(&digits, to) else { return unsupported(s) };
            let value = shifted(value, n.scale).cut(0, rounded, self.keeps_sign(to));
            let name = self.method.names.add("result");
            self.method.line(format!("{} {name} = {};", value.kind.name(), value.code));
            let test = format!("Cobol.fits({name}, {})", digits.digits);
            let result = Num::new(name, PRIMARY, value.kind, value.max.min(largest_stored(&digits, max)), 0, value.can_be_negative);
            let code = self.stored_as(result, to, digits, kind, max, false)?;
            let store = assigned(&self.path(to)?, &self.with_sign_asked(code, to, asks)) + ";";
            return Ok((test, store));
        }
        let Some((_, max)) = self.field_type_of(&n, to) else { return unsupported(s) };
        let value = value.cut(n.scale as u32, rounded, self.keeps_sign(to));
        let name = self.method.names.add("result");
        self.method.line(format!("{} {name} = {};", value.kind.name(), value.code));
        let test = format!("Cobol.fits({name}, {})", n.digits as i32 - n.scale);
        let fitting = largest_stored(&n, max) / crate::numbers::power(n.scale as u32 - value.scale);
        let result = Num::new(name, PRIMARY, value.kind, value.max.min(fitting), value.scale, value.can_be_negative);
        let code = self.stored(result, to, false)?;
        let store = assigned(&self.path(to)?, &self.with_sign_asked(code, to, asks)) + ";";
        Ok((test, store))
    }

    /// DIVIDE with REMAINDER, with a quotient which is ROUNDED or ON SIZE ERROR.
    /// The remainder is that of the quotient which is not rounded. After a size
    /// error of the quotient only GnuCOBOL still sets it.
    #[allow(clippy::too_many_arguments)]
    fn divide_by_store(
        &mut self,
        (a, b): (&'a Expression, &'a Expression),
        quotient: &'a Store,
        rest: &'a Place,
        of_stored: bool,
        checked: bool,
        s: &Rc<Tree>,
        failed: Option<&Rc<Tree>>,
        succeeded: Option<&Rc<Tree>>,
    ) -> Result<Reach> {
        let own_scale = self.quotient_scale(&quotient.to)?;
        let scale = own_scale.max(0) as u32;
        if floating_of(rest).is_some() {
            return unsupported(s);
        }
        let (x, y) = (self.held(a, "dividend")?, self.held(b, "divisor")?);
        let flag = checked.then(|| self.method.names.add("sizeError"));
        let skips_zero = flag.is_none() && self.ir.rules.ignores_division_by_zero() && !is_not_zero(b);
        match &flag {
            Some(f) => {
                let tests = self.dividend_and_zero(a, b, &y, "==")?;
                self.method.line(format!("boolean {f} = {tests};"));
                self.method.open(&format!("if (!{f})"));
            }
            None if skips_zero => {
                let tests = self.dividend_and_zero(a, b, &y, "!=")?;
                self.method.open(&format!("if ({tests})"));
            }
            None => {}
        }
        let rounded = quotient.rounded;
        let [all, exact, rest_name] = ["quotient", "exactQuotient", "remainder"].map(|n| self.method.names.add(n));
        let (big_x, big_y) = (x.big(), y.big());
        let negative = x.can_be_negative || y.can_be_negative;
        let code = match negative && self.keeps_sign(&quotient.to) {
            true => format!("Cobol.cutQuotient({}, {}, {})", x.argument(), y.argument(), scale + rounded as u32),
            false => format!("{big_x}.divide({big_y}, {}, RoundingMode.DOWN)", scale + rounded as u32),
        };
        let (code, is_cut) = self.carried_quotient(code, &x, &y, scale + rounded as u32);
        self.method.line(format!("BigDecimal {all} = {code};"));
        // With P in its PICTURE the item has none of the last digits of the quotient, and the remainder is that of what it has.
        let exact = if rounded || own_scale < 0 {
            let (code, _) = self.carried_quotient(format!("{big_x}.divide({big_y}, {own_scale}, RoundingMode.DOWN)"), &x, &y, scale);
            self.method.line(format!("BigDecimal {exact} = {code};"));
            exact
        } else {
            all.clone()
        };
        let exact = self.quotient_for_remainder(&exact, &quotient.to, of_stored);
        let (code, rest_limit) = self.carried_remainder(&x, &y, b, &exact, scale);
        self.method.line(format!("BigDecimal {rest_name} = {code};"));
        let max = without(x.max.saturating_mul(crate::numbers::power(y.scale + scale + rounded as u32)), x.scale);
        let max = if is_cut { self.most_carried() } else { max };
        let quotient_value = Num::new(all, PRIMARY, Type::Big, max, scale + rounded as u32, negative);
        let rest_scale = x.scale.max(y.scale + scale);
        let rest_max = y.max.saturating_mul(crate::numbers::power(rest_scale - y.scale - scale + own_scale.min(0).unsigned_abs()));
        let rest_max = if is_cut { rest_limit } else { rest_max };
        let rest_value = Num::new(rest_name, PRIMARY, Type::Big, rest_max, rest_scale, x.can_be_negative);
        let Some(f) = flag else {
            for (n, (value, place, rounded)) in [(quotient_value, &quotient.to, rounded), (rest_value, rest, false)].into_iter().enumerate() {
                self.shares_late(n)?;
                let target = self.path(place)?;
                let code = self.stored_any(value, place, rounded)?;
                self.method.line(assigned(&target, &code) + ";");
            }
            if skips_zero {
                self.method.close("");
                self.refuse_otherwise();
            }
            return Ok(Reach::Yes);
        };
        self.shares_late(0)?;
        // The interpreter finds a target before it looks whether the number fits.
        let areas = self.areas_in_place(&quotient.to);
        self.check_there(&areas);
        let (test, store) = self.checked_value(quotient_value, &quotient.to, rounded, s)?;
        self.fits_or(&test, &store, &f);
        let is_exact = self.ir.rules.is_exact();
        if !is_exact {
            self.method.open(&format!("if (!{f})"));
        }
        self.shares_late(1)?;
        let areas = self.areas_in_place(rest);
        self.check_there(&areas);
        let (test, store) = self.checked_value(rest_value, rest, false, s)?;
        self.fits_or(&test, &store, &f);
        if !is_exact {
            self.method.close("");
        }
        self.method.close("");
        self.branch(&f, &format!("!{f}"), failed, succeeded)
    }

    /// The quotient `code` of a DIVIDE with REMAINDER, with so many decimals, and whether it can lose its first digits: it is an
    /// intermediate result, "the quotient used to calculate the remainder is in an intermediate field" (Language Reference of
    /// Enterprise COBOL 6.5, p. 347), of 30 digits at most, "and the program continues running" (Programming Guide of 6.5, pp.
    /// 837-840). As `limited_division` of cobaltite-runtime.
    fn carried_quotient(&self, code: String, dividend: &Num, divisor: &Num, decimals: u32) -> (String, bool) {
        let most = self.ir.rules.most_digits().unwrap_or(MAX_DIGITS);
        let integer = most.saturating_sub(decimals);
        // The divisor has at least a 1 in its last place.
        let least = divisor.literal.map_or(1, |n| n.value.unsigned_abs().max(1));
        if !self.ir.rules.cuts_digits() || dividend.is_below(least, (integer + dividend.scale) as i32 - divisor.scale as i32) {
            return (code, false);
        }
        (format!("HexFloat.carried({code}, {integer}, {most})"), true)
    }

    /// The largest number which [`Self::carried_quotient`] leaves, without its point.
    fn most_carried(&self) -> u128 {
        power(self.ir.rules.most_digits().unwrap_or(MAX_DIGITS)) - 1
    }

    /// The remainder after the quotient `exact`, and the most it can be, without its point, after a quotient which lost digits.
    /// The product and the difference are intermediate results too, each with its own places before the point.
    fn carried_remainder(&self, dividend: &Num, divisor: &Num, right: &Expression, exact: &str, scale: u32) -> (String, u128) {
        let most = self.ir.rules.most_digits().unwrap_or(MAX_DIGITS);
        // With P after its digits the divisor has fewer decimals than none.
        let of_divisor = decimals_of(right, None).unwrap_or(divisor.scale as i32);
        let of_product = (scale as i32 + of_divisor).max(0) as u32;
        let carried = |code: String, decimals: u32| {
            if !self.ir.rules.cuts_digits() {
                return code;
            }
            let code = if decimals > most { format!("{code}.setScale({most}, RoundingMode.DOWN)") } else { code };
            let integer = most.saturating_sub(decimals);
            // Neither of them is larger than the dividend.
            match dividend.is_below(1, (integer + dividend.scale) as i32) {
                true => code,
                false => format!("HexFloat.carried({code}, {integer}, {most})"),
            }
        };
        let product = carried(format!("{exact}.multiply({})", divisor.big()), of_product);
        let of_rest = of_product.min(most).max(dividend.scale);
        let limit = power(most.saturating_sub(of_rest) + dividend.scale.max(divisor.scale + scale)) - 1;
        (carried(format!("{}.subtract({product})", dividend.big()), of_rest), limit)
    }

    /// What a number is when it is stored in an item, which may also be
    /// numeric-edited, as a REMAINDER can be.
    pub(crate) fn stored_any(&mut self, value: Num, to: &Place, rounded: bool) -> Result<String> {
        if number_of(to).is_some() || floating_of(to).is_some() {
            return self.stored(value, to, rounded);
        }
        let Some(decimals) = self.edited_decimals(to) else { return self.no(format!("the PICTURE of {}", to.name)) };
        let value = if rounded { value.cut(decimals, true, self.keeps_sign(to)) } else { value };
        Ok(self.edited(value, to))
    }

    /// The quotient with which the remainder is computed: as its item has it, with its digits and
    /// its sign or none, where `of_stored` of [`Operation::Divide`] says so.
    fn quotient_for_remainder(&self, exact: &str, quotient: &Place, of_stored: bool) -> String {
        if !of_stored {
            return exact.to_string();
        }
        let (digits, signed) = cobaltite_runtime::statements::stored_quotient(&quotient.kind);
        let before_point = (digits as i32 - cobaltite_runtime::statements::quotient_scale(&quotient.kind)).max(0);
        let value = if signed { exact.to_string() } else { format!("{exact}.abs()") };
        format!("{value}.remainder(BigDecimal.TEN.pow({before_point}))")
    }

    /// The decimals of a quotient, which may be numeric-edited; below zero with P in its PICTURE.
    fn quotient_scale(&self, quotient: &Place) -> Result<i32> {
        match number_of(quotient) {
            Some(q) => Ok(q.scale),
            None => match self.edited_decimals(quotient) {
                Some(decimals) if floating_of(quotient).is_none() => Ok(decimals as i32),
                _ => self.no(format!("REMAINDER with the quotient {}", quotient.name)),
            },
        }
    }

    /// The decimals of a numeric-edited item, unless it has P in its picture.
    fn edited_decimals(&self, to: &Place) -> Option<u32> {
        let picture = self.program.items[description_of(self.program, to.item?)].picture.as_ref()?;
        u32::try_from(picture.scale).ok()
    }

    /// Stores what fits, or else sets the flag for a size error.
    fn fits_or(&mut self, test: &str, store: &str, flag: &str) {
        self.method.open(&format!("if ({test})"));
        self.method.line(store);
        self.method.close(" else {");
        self.method.indent += 1;
        self.method.line(format!("{flag} = true;"));
        self.method.close("");
    }

    /// DIVIDE with REMAINDER
    fn divide(&mut self, a: &'a Expression, b: &'a Expression, quotient: &'a Place, rest: &'a Place, of_stored: bool) -> Result<()> {
        let (dividend, divisor) = (self.held(a, "dividend")?, self.held(b, "divisor")?);
        let from = self.method.lines.len();
        self.divide_numbers((a, b), (dividend, divisor.clone()), quotient, rest, of_stored)?;
        if self.ir.rules.ignores_division_by_zero() && !is_not_zero(b) {
            let tests = self.dividend_and_zero(a, b, &divisor, "!=")?;
            self.method.wrap(from, &format!("if ({tests})"));
            self.refuse_otherwise();
        }
        Ok(())
    }

    /// [MF] Where the result of a division by zero is undefined (CHECKDIV"ANSI" and the like,
    /// Z6vC1BSsRIsd7rmAXRBZ4A of Visual COBOL 12.0), the block which a test for divisors that are not zero just
    /// closed gets an `else` which refuses it when it happens, as the interpreter does.
    fn refuse_otherwise(&mut self) {
        if !self.ir.rules.refuses_division_by_zero() {
            return;
        }
        let last = self.method.lines.len() - 1;
        self.method.lines[last].push_str(" else {");
        self.method.indent += 1;
        self.method.line(format!("throw new IllegalStateException({});", undefined_division()));
        self.method.close("");
    }

    /// The number, as a variable if it must not be computed twice.
    fn held(&mut self, e: &Expression, name: &str) -> Result<Num> {
        let n = self.number(e)?;
        if !has_function_to_call_once(e) {
            return Ok(n);
        }
        let name = self.method.names.add(name);
        self.method.line(format!("{} {name} = {};", n.kind.name(), n.code));
        Ok(Num { code: name, precedence: PRIMARY, literal: None, ..n })
    }

    fn divide_numbers(
        &mut self,
        (left, right): (&'a Expression, &'a Expression),
        (dividend, divisor): (Num, Num),
        quotient: &'a Place,
        rest: &'a Place,
        of_stored: bool,
    ) -> Result<()> {
        let own_scale = self.quotient_scale(quotient)?;
        let scale = own_scale.max(0) as u32;
        let mut sources = Vec::new();
        [left, right].into_iter().for_each(|e| expression(e, &mut sources));
        let is_shared = quotient.item.is_some_and(|i| self.is_viewed(i)) && sources.iter().any(|s| self.can_touch(s, quotient));
        let (a, b) = (dividend, divisor);
        let negative = a.can_be_negative || b.can_be_negative;
        let keeps_sign = negative && self.keeps_sign(quotient);
        // Between the two there can be a check of the remainder's place.
        let is_late = !self.late_shares.is_empty() || self.turns.iter().any(|t| t.has_looks());
        // javac refuses a division by the literal zero (`-Xlint:divzero`), also where a test keeps control from it.
        let is_zero = b.literal.is_some_and(|n| n.is_zero());
        if a.kind < Type::Big && b.kind < Type::Big && !is_zero && number_of(quotient).is_some_and(|q| q.scale == 0) && !of_stored && !keeps_sign {
            let kind = a.kind.max(b.kind);
            let code = |sign| format!("{} {sign} {}", a.at(1), b.at(2));
            let quotient_value = Num::new(code('/'), 1, kind, a.max, 0, negative);
            let rest_value = Num::new(code('%'), 1, kind, a.max.min(b.max), 0, a.can_be_negative);
            let (target, rest_target) = (self.path(quotient)?, self.path(rest)?);
            let quotient_code = self.stored(quotient_value, quotient, false)?;
            // It may be one of the numbers.
            if a.code.contains(&target) || b.code.contains(&target) || is_shared || is_late {
                let name = self.method.names.add("remainder");
                self.method.line(format!("{} {name} = {};", kind.name(), rest_value.code));
                let rest_value = Num { code: name, precedence: PRIMARY, ..rest_value };
                self.shares_late(0)?;
                self.method.line(assigned(&target, &quotient_code) + ";");
                self.shares_late(1)?;
                let code = self.stored_any(rest_value, rest, false)?;
                self.method.line(assigned(&rest_target, &code) + ";");
            } else {
                self.method.line(assigned(&target, &quotient_code) + ";");
                let code = self.stored_any(rest_value, rest, false)?;
                self.method.line(assigned(&rest_target, &code) + ";");
            }
            return Ok(());
        }
        let names = ["quotient", "remainder"].map(|n| self.method.names.add(n));
        let max = without(a.max.saturating_mul(crate::numbers::power(b.scale + scale)), a.scale);
        let code = match keeps_sign {
            true => format!("Cobol.cutQuotient({}, {}, {scale})", a.argument(), b.argument()),
            false => format!("{}.divide({}, {scale}, RoundingMode.DOWN)", a.big(), b.big()),
        };
        let (code, is_cut) = self.carried_quotient(code, &a, &b, scale);
        let max = if is_cut { self.most_carried() } else { max };
        self.method.line(format!("BigDecimal {} = {code};", names[0]));
        let mut exact = names[0].clone();
        if own_scale < 0 {
            // With P in its PICTURE the item has none of the last digits.
            exact = self.method.names.add("exactQuotient");
            self.method.line(format!("BigDecimal {exact} = {}.setScale({own_scale}, RoundingMode.DOWN);", names[0]));
        }
        let exact = self.quotient_for_remainder(&exact, quotient, of_stored);
        let (code, rest_limit) = self.carried_remainder(&a, &b, right, &exact, scale);
        self.method.line(format!("BigDecimal {} = {code};", names[1]));
        let quotient_value = Num::new(names[0].clone(), PRIMARY, Type::Big, max, scale, negative);
        // It is less than the divisor in the last place of the quotient.
        let rest_scale = a.scale.max(b.scale + scale);
        let rest_max = b.max.saturating_mul(crate::numbers::power(rest_scale - b.scale - scale + own_scale.min(0).unsigned_abs()));
        let rest_max = if is_cut { rest_limit } else { rest_max };
        let rest_value = Num::new(names[1].clone(), PRIMARY, Type::Big, rest_max, rest_scale, a.can_be_negative);
        for (n, (value, place)) in [(quotient_value, quotient), (rest_value, rest)].into_iter().enumerate() {
            self.shares_late(n)?;
            let target = self.path(place)?;
            let code = self.stored_any(value, place, false)?;
            self.method.line(assigned(&target, &code) + ";");
        }
        Ok(())
    }

    // -- conditional statements ----------------------------------------------

    /// `test` and `inverse` are the same condition, and its opposite.
    pub fn branch(&mut self, test: &str, inverse: &str, yes: Option<&Rc<Tree>>, no: Option<&Rc<Tree>>) -> Result<Reach> {
        let at = self.method.lines.len();
        self.method.open(&format!("if ({test})"));
        let inside = self.method.lines.len();
        let yes = self.phrase(yes);
        if self.method.lines.len() == inside {
            // There is only the other branch, if any.
            self.method.lines.truncate(at);
            self.method.indent -= 1;
            self.method.open(&format!("if ({inverse})"));
            let no = self.phrase(no);
            if self.method.lines.len() == at + 1 {
                self.method.lines.truncate(at);
                self.method.indent -= 1;
                // Nothing is done, but the run can end where the condition is evaluated.
                if can_end_the_run(test) {
                    self.method.open(&format!("if ({test})"));
                    self.method.line("// Nothing.");
                    self.method.close("");
                }
                return Ok(Reach::Yes);
            }
            self.method.close("");
            return Ok(no.or(yes));
        }
        let before = self.method.lines.len();
        self.method.close(" else {");
        self.method.indent += 1;
        let no_reach = self.phrase(no);
        if self.method.lines.len() == before + 1 {
            self.method.lines.truncate(before);
        }
        self.method.close("");
        self.join_else_if(before);
        Ok(yes.or(no_reach))
    }

    /// An `else` with only an `if` in it is an `else if`.
    fn join_else_if(&mut self, line: usize) {
        let indent = "    ".repeat(self.method.indent);
        let inner = format!("{indent}    ");
        let lines = &self.method.lines;
        let is_chain = lines.get(line).is_some_and(|l| *l == format!("{indent}}} else {{"))
            && lines[line + 1].starts_with(&format!("{inner}if ("))
            // The next line as far out as that has to be its end.
            && lines[line + 2..lines.len() - 1]
                .iter()
                .filter(|l| l.len() > inner.len() && !l[inner.len()..].starts_with(' '))
                .all(|l| l[inner.len()..].starts_with("} else") || l[inner.len()..] == *"}")
            && lines[line + 2..lines.len() - 1].iter().filter(|l| l[inner.len().min(l.len())..] == *"}").count() == 1;
        if !is_chain {
            return;
        }
        let all = self.method.lines.drain(line + 1..);
        self.method.lines[line] = format!("{indent}}} else {}", all[0].0.trim_start());
        self.method.lines.set_place(line, all[0].1);
        let rest = &all[1..all.len() - 1];
        self.method.lines.extend(rest.iter().map(|(l, p)| (l.strip_prefix("    ").unwrap_or(l).to_string(), *p)));
    }

    fn if_statement(&mut self, s: &Rc<Tree>) -> Result<Reach> {
        let condition = self.condition(s)?;
        let (test, inverse) = (self.test(condition, false), self.test(condition, true));
        // Also look at the branches if the condition is not supported.
        let (test, inverse, failure) = match (test, inverse) {
            (Ok(t), Ok(i)) => (t.code, i.code, None),
            (Err(e), _) | (_, Err(e)) => (String::new(), String::new(), Some(e)),
        };
        let reach = self.branch(&test, &inverse, body(s, "thenBranch").as_ref(), body(s, "elseBranch").as_ref())?;
        failure.map_or(Ok(reach), Err)
    }

    fn evaluate(&mut self, s: &Rc<Tree>) -> Result<Reach> {
        let mut whens: Vec<(&Condition, Rc<Tree>)> = Vec::new();
        // The WHENs, whose places the interpreter tells.
        let mut places: Vec<Rc<Tree>> = Vec::new();
        let mut other = None;
        for w in nodes(s) {
            if let Some(b) = w.child_named("nestedStatements") {
                match w.name().unwrap_or_default() {
                    "when" => {
                        whens.push((self.condition(&w)?, b));
                        places.push(w.clone());
                    }
                    _ => other = Some(b),
                }
            }
        }
        if whens.len() > 1 {
            if let Some((subject, cases)) = self.cases(&whens)? {
                self.at_part(&places[0], |t| -> Result<()> {
                    // The interpreter checks the subject at the first comparison.
                    let first = crate::looks::first_comparison(whens[0].0);
                    // It was written before, at the place of the statement.
                    for p in cobaltite_ir::undefined::condition_uses(first) {
                        crate::lines::subscripts(t.method.lines.current, p, &t.ir.files);
                    }
                    for line in t.looks_of_subject(whens[0].0)? {
                        t.method.line(line);
                    }
                    t.method.open(&format!("switch ({subject})"));
                    Ok(())
                })?;
                return self.switch(cases, &whens, other.as_ref());
            }
        }
        if whens.is_empty() {
            return Ok(self.phrase(other.as_ref()));
        }
        let mut reach: Option<Reach> = None;
        for (i, (condition, body)) in whens.iter().enumerate() {
            self.at_part(&places[i], |t| -> Result<()> {
                let test = t.test(condition, false)?;
                if i == 0 {
                    t.method.open(&format!("if ({})", test.code));
                } else {
                    t.method.close(&format!(" else if ({}) {{", test.code));
                    t.method.indent += 1;
                }
                Ok(())
            })?;
            let r = self.phrase(Some(body));
            reach = Some(reach.map_or(r, |before| before.or(r)));
        }
        if other.is_some() {
            self.method.close(" else {");
            self.method.indent += 1;
        }
        let last = self.phrase(other.as_ref());
        self.method.close("");
        Ok(last.or(reach.expect("there is a WHEN")))
    }

    /// If all conditions compare the same item with constants: these.
    fn cases(&mut self, whens: &[(&'a Condition, Rc<Tree>)]) -> Result<Option<(String, Vec<String>)>> {
        let (mut subject, mut all, mut seen) = (None, Vec::new(), HashSet::new());
        for (condition, _) in whens {
            let mut constants = Vec::new();
            let mut stack = vec![*condition];
            while let Some(c) = stack.pop() {
                let (place, constant) = match c {
                    Condition::Or(a, b) => {
                        stack.extend([&**b, &**a]);
                        continue;
                    }
                    Condition::Numbers(Expression::Item(p), Relation::Equal, n @ Expression::Number(_)) => {
                        let (n, item) = (self.number(n)?, self.number(&Expression::Item(p.clone()))?);
                        if n.kind != Type::Int || item.kind != Type::Int {
                            return Ok(None);
                        }
                        (p, n.code)
                    }
                    Condition::Texts(Operand::Item(p), Relation::Equal, o @ (Operand::Text(_) | Operand::Number(..)))
                        if number_of(p).is_none() =>
                    {
                        let code = self.constant_text(o)?;
                        // Only literals can be a case.
                        if !code.ends_with('"') {
                            return Ok(None);
                        }
                        (p, code)
                    }
                    _ => return Ok(None),
                };
                // Not those of a condition name.
                let is_item = place.item.is_none_or(|i| self.program.items[i].name.as_ref() == Some(&place.name));
                if !is_item || place.part.is_some() || place.cut.is_some() || !seen.insert(constant.clone()) {
                    return Ok(None);
                }
                let path = self.subject(place)?;
                if *subject.get_or_insert_with(|| path.clone()) != path {
                    return Ok(None);
                }
                constants.push(constant);
            }
            all.push(constants.join(", "));
        }
        Ok(subject.map(|s| (s, all)))
    }

    fn subject(&mut self, p: &Place) -> Result<String> {
        let path = self.path(p)?;
        Ok(if matches!(&*p.kind, Kind::Text) && p.item.is_some_and(|i| self.program.items[i].is_group()) {
            self.fields.read_as_text.insert(p.item.expect("a group"));
            format!("Cobol.strip({path}.text())")
        } else {
            path
        })
    }

    /// The cases of a `switch` which was opened.
    fn switch(
        &mut self,
        cases: Vec<String>,
        whens: &[(&'a Condition, Rc<Tree>)],
        other: Option<&Rc<Tree>>,
    ) -> Result<Reach> {
        self.method.switches += 1;
        let mut reach: Option<Reach> = None;
        let bodies = whens.iter().map(|w| Some(&w.1));
        let cases = cases.into_iter().map(|c| format!("case {c} ->"));
        for (case, body) in cases.zip(bodies).chain(other.map(|o| ("default ->".to_string(), Some(o)))) {
            self.method.open(&case);
            let r = self.phrase(body);
            self.method.close("");
            reach = Some(reach.map_or(r, |before| before.or(r)));
        }
        self.method.switches -= 1;
        self.method.close("");
        let reach = reach.expect("there is a WHEN");
        Ok(if other.is_none() { Reach::Yes } else { reach })
    }

    // -- jumps ---------------------------------------------------------------

    fn go_to(&mut self, s: &Rc<Tree>) -> Result<Reach> {
        let names = s.children_named("procedureName");
        // Where ALTER said, if it did. Without a name it does nothing until then.
        let altered = self.units[self.method.unit].procedure.and_then(|p| self.altered.get(&p)).cloned();
        if let Some(field) = altered.filter(|_| !s.has_child("dependingOn")) {
            self.method.open(&format!("if ({field} != null)"));
            self.method.line(format!("return {field};"));
            self.method.close("");
            if names.is_empty() {
                return Ok(Reach::Yes);
            }
        }
        if !s.has_child("dependingOn") {
            // [MF] Without a name, and no ALTER for it, it is as CONTINUE (HRLHLHPDF909).
            return names.first().map_or(Ok(Reach::Yes), |n| self.jump_to(n));
        }
        let ends = self.ends.get(&key(&position(s)));
        let on = ends.into_iter().flatten().find_map(|e| match e {
            End::Switch { on, .. } => Some(on),
            _ => None,
        });
        let Some(on) = on else { return unsupported(s) };
        let on = self.number(on)?;
        // A number which is no int is none of these.
        let on = if on.kind == Type::Int { on.code } else { format!("Cobol.intOrZero({})", on.code) };
        self.method.open(&format!("switch ({on})"));
        self.method.switches += 1;
        for (i, n) in names.iter().enumerate() {
            self.method.open(&format!("case {} ->", i + 1));
            self.jump_to(n)?;
            self.method.close("");
        }
        self.method.open("default ->");
        self.method.line("// It goes on here.");
        self.method.close("");
        self.method.switches -= 1;
        self.method.close("");
        Ok(Reach::Yes)
    }

    fn jump_to(&mut self, name: &Rc<Tree>) -> Result<Reach> {
        let unit = self.method.unit;
        self.jump_as(self.jump(unit, name)?)
    }

    fn jump_as(&mut self, jump: Jump) -> Result<Reach> {
        match jump {
            Jump::Restart => {
                self.method.restarts = true;
                self.method.line("continue restart;");
            }
            Jump::Return => return Ok(self.return_from_unit()),
            Jump::To(t) if self.ends_there(t) => {
                self.method.line(format!("{}();", self.units[t].method));
                return Ok(Reach::Never);
            }
            Jump::To(t) => self.method.line(format!("return Paragraph.{};", self.units[t].constant)),
        }
        Ok(Reach::No)
    }

    pub(crate) fn return_from_unit(&mut self) -> Reach {
        let jumps = self.units[self.method.unit].jumps;
        self.method.line(if jumps { "return null;" } else { "return;" });
        Reach::No
    }

    /// The end of the run.
    pub(crate) fn end_run(&mut self) -> Reach {
        let is_last = self.units[self.method.unit].is_last && !self.is_called();
        match is_last {
            true => self.method.line("return;"),
            false => {
                let code = self.code_at_stop();
                self.method.line(format!("throw new Cobol.StopRun({code});"));
            }
        }
        Reach::No
    }

    /// What `Cobol.StopRun` gets for the system where this program ends the run: its RETURN-CODE, whichever program the
    /// run started with (HRLHLHPDFC06). Nothing if no program uses it, so that it is 0.
    pub(crate) fn code_at_stop(&mut self) -> String {
        if !self.world.uses_return_code {
            return String::new();
        }
        self.uses_return_code = true;
        self.code_told("", format!("{}returnCode", self.cast_of_code()))
    }

    /// [MF] `code` where the RETURN-CODE of `of`, a program and a dot or this one, leaves the run: what a routine for byte-stream files
    /// did not tell of it is asked there (UCA051, UCA053).
    pub(crate) fn code_told(&self, of: &str, code: String) -> String {
        match self.ir.follows_statuses && self.uses_return_code {
            true => format!("Cobol.told({code}, {of}{})", crate::library::CODE_MARKS),
            false => code,
        }
    }

    /// The system gets the low 4 bytes of a RETURN-CODE which is a long, with RTNCODE-SIZE"8", as `cobaltite run` gives them.
    pub(crate) fn cast_of_code(&self) -> &'static str {
        if self.ir.return_code.size == 8 { "(int) " } else { "" }
    }

    /// RM of Micro Focus: EXIT PROGRAM closes the files of the program, see `Program::exit_closes_files`
    /// in cobaltite-ir.
    pub(crate) fn close_on_exit(&mut self) {
        if !self.ir.exit_closes_files {
            return;
        }
        let own = self.fields.files.iter().zip(&self.ir.files).filter(|(_, f)| f.outer.is_none() && !f.is_for_sort);
        let names: Vec<String> = own.map(|(name, _)| name.clone()).collect();
        for name in names {
            self.method.line(format!("if ({name}.isOpen()) {{\n    {name}.closeLeft();\n}}\n{name}.forgetLock();"));
        }
    }

    /// Whether a STOP RUN has GIVING or RETURNING of Micro Focus (HRLHLHPDFC06).
    fn stop_gives(&self, s: &Rc<Tree>) -> bool {
        self.ends.get(&key(&position(s))).into_iter().flatten().any(|e| matches!(e, End::Stop { given: Some(_) }))
    }

    /// EXIT PROGRAM GIVING in the program which runs first goes on, and evaluates nothing (HRLHLHPDF907), but with
    /// EXITPROGRAM"GOBACK" (GUID-4C982429).
    pub(crate) fn goes_on(&self, s: &Rc<Tree>) -> bool {
        s.is_node_named("exitStatement") && s.has_child("returningPhrase") && !self.exit_program_leaves(s)
    }

    /// Whether EXIT PROGRAM does not go on: in a program which was called, and with EXITPROGRAM"GOBACK" of Micro
    /// Focus also in the one which runs first, where it is GOBACK, which ends the run (GUID-4C982429, HRLHLHPDF908).
    /// Both by the settings of the statement `s`.
    pub(crate) fn exit_program_leaves(&self, s: &Tree) -> bool {
        self.is_called() || self.program.settings_at(s).exit_program_goes_back
    }

    /// Back to the program which called this one.
    pub(crate) fn go_back(&mut self) -> Reach {
        let is_last = self.units[self.method.unit].is_last;
        if let Some(place) = self.method.lines.current.filter(|_| self.world.tells_leaving(self.id)) {
            self.method.line(format!("leftAt = {};", crate::lines::constant(place)));
        }
        self.method.line(if is_last { "return;" } else { "throw new Cobol.GoBack();" });
        Reach::No
    }

    fn exit(&mut self, s: &Rc<Tree>) -> Result<Reach> {
        if s.has_child("returningPhrase") {
            return self.give_back(s);
        }
        let what = upper(s);
        match what.as_str() {
            "EXIT PROGRAM" if self.is_called() => {
                self.close_on_exit();
                return Ok(self.go_back());
            }
            "EXIT PROGRAM" if self.exit_program_leaves(s) => return Ok(self.end_run()),
            "EXIT METHOD" => return Ok(self.go_back()),
            // The main program is not left by EXIT PROGRAM.
            "EXIT" | "EXIT PROGRAM" => return Ok(Reach::Yes),
            "EXIT PARAGRAPH" => return Ok(self.return_from_unit()),
            "EXIT SECTION" if self.any_end_comes_back() => {
                if !self.ends_section(self.method.unit) {
                    return unsupported(s);
                }
                if let Some(performs) = self.leaves_paragraph(self.method.unit) {
                    self.method.line(format!("{performs}.leaveParagraph();"));
                }
                if let Some(last) = self.leaves_through(self.method.unit) {
                    self.method.line(format!("return Paragraph.{};", self.units[last].constant));
                    return Ok(Reach::No);
                }
                return Ok(self.return_from_unit());
            }
            "EXIT SECTION" => return self.jump_as(self.jump_to_section_end(self.method.unit)),
            "EXIT PERFORM" | "EXIT PERFORM CYCLE" => {}
            _ => return unsupported(s),
        }
        let (switches, searches) = (self.method.switches, self.method.searches);
        let in_search = self.method.loops.last().is_some_and(|l| searches > l.searches);
        if in_search && what.ends_with("CYCLE") && self.method.loops.last().is_some_and(|l| l.needs_label) {
            // The label is on the outermost loop of VARYING ... AFTER.
            return self.no("EXIT PERFORM CYCLE in SEARCH, in a PERFORM with AFTER");
        }
        let Some(l) = self.method.loops.last_mut() else { return unsupported(s) };
        let is_cycle = what.ends_with("CYCLE") && !l.is_block;
        let code = if is_cycle {
            if !l.can_continue {
                return unsupported(s);
            }
            l.was_continued = true;
            if in_search {
                l.is_labelled = true;
                format!("continue {};", l.label)
            } else {
                "continue;".to_string()
            }
        } else {
            l.was_left = true;
            if l.needs_label || l.is_block || switches > l.switches || in_search {
                l.is_labelled = true;
                format!("break {};", l.label)
            } else {
                "break;".into()
            }
        };
        self.method.line(code);
        Ok(Reach::No)
    }

    // -- PERFORM -------------------------------------------------------------

    /// What is done each time. Tells also how it was left.
    fn round(&mut self, s: &Rc<Tree>, needs_label: bool, is_block: bool, can_continue: bool) -> Result<(Reach, Loop)> {
        let depth = self.method.loops.len();
        self.method.loops.push(Loop {
            label: if depth == 0 { "loop".into() } else { format!("loop{}", depth + 1) },
            is_labelled: false,
            needs_label,
            is_block,
            can_continue,
            was_left: false,
            was_continued: false,
            switches: self.method.switches,
            searches: self.method.searches,
        });
        let reach = match self.performed_by(s)? {
            Some(range) => {
                if let Some(call) = self.call_of(s, range)? {
                    self.method.line(call);
                }
                Reach::Yes
            }
            None => {
                let body = s.child_named("nestedStatements");
                self.phrase(body.as_ref())
            }
        };
        Ok((reach, self.method.loops.pop().expect("the loop")))
    }

    fn label(&mut self, line: usize, l: &Loop) {
        if l.is_labelled {
            self.method.prefix(line, &format!("{}: ", l.label));
        }
    }

    fn perform(&mut self, s: &Rc<Tree>) -> Result<Reach> {
        if self.performs_section(s) {
            self.invoke_section(s, s)?;
            return Ok(Reach::Yes);
        }
        let phrase = ["times", "until", "varying"].iter().find_map(|n| s.child_named(n));
        let at = self.method.lines.len();
        let unit = self.method.unit;
        let is_again = self.reached_from(s, unit).contains(&unit);
        let stays = self.ir.rules.performs_left.stays();
        let has_own_count = self.ir.rules.performs_left == PerformsLeft::Stay;
        self.nests |= is_again && stays;
        if is_again && !stays && s.has_child("procedureName") {
            self.note(crate::AGAIN.into());
        }
        let Some(phrase) = phrase else {
            let (reach, l) = self.round(s, false, true, false)?;
            if l.is_labelled {
                self.method.wrap(at, &format!("{}:", l.label));
                return Ok(Reach::Yes);
            }
            return Ok(reach);
        };
        let test_after = phrase.child_named("testPosition").is_some_and(|t| upper(&t).ends_with("AFTER"));
        match phrase.name().unwrap_or_default() {
            "times" => {
                let Some(Operation::Compute { value, .. }) = self.operations(s).first().copied() else {
                    return unsupported(s);
                };
                let count = literal(value);
                // In COBOL the loop has one counter, also if it is executed
                // again before it has ended; with Micro Focus the number is
                // that of each execution (HRLHLHPDFB01).
                let rounds = self.is_hexadecimal(value, &[]);
                let header = if is_again && !has_own_count {
                    let n = self.number(value)?.with_scale(0, rounds);
                    let (kind, code) = times(n);
                    let name = self.fields.top.add("remaining");
                    self.note("This loop can come to itself again, which then also changes how often it is repeated".into());
                    self.method.names.add(&name);
                    self.counters.push((kind, name.clone()));
                    format!("for ({name} = {code}; {name} > 0; {name}--)")
                } else if let Some(n) = count.filter(|n| *n <= i32::MAX as i128) {
                    let name = self.method.names.clone().add("n");
                    format!("for (int {name} = 0; {name} < {n}; {name}++)")
                } else {
                    let n = self.number(value)?.with_scale(0, rounds);
                    let name = self.method.names.clone().add("left");
                    let (kind, code) = times(n);
                    format!("for ({kind} {name} = {code}; {name} > 0; {name}--)")
                };
                // Inner ones need other names.
                let names = self.method.names.clone();
                if let Some(variable) = header.split_whitespace().nth(2).filter(|v| *v != "=") {
                    self.method.names.add(variable);
                }
                self.method.open(&header);
                let (_, l) = self.round(s, false, false, true)?;
                self.method.names = names;
                self.method.close("");
                self.label(at, &l);
                Ok(Reach::Yes)
            }
            "until" => {
                let condition = self.condition(&phrase)?;
                let go_on = self.go_on(condition)?;
                if test_after {
                    self.method.open("do");
                    let (reach, l) = self.round(s, false, false, true)?;
                    self.at_part(&phrase, |t| t.method.close(&format!(" while ({go_on});")));
                    self.label(at, &l);
                    let comes_to_test = reach != Reach::No || l.was_continued;
                    return Ok(if (comes_to_test && go_on != "true") || l.was_left { Reach::Yes } else { Reach::No });
                }
                // The interpreter tells the place of the phrase, not of the statement.
                self.at_part(&phrase, |t| t.method.open(&format!("while ({go_on})")));
                let (_, l) = self.round(s, false, false, true)?;
                self.method.close("");
                self.label(at, &l);
                Ok(if go_on == "true" && !l.was_left { Reach::No } else { Reach::Yes })
            }
            _ => self.perform_varying(s, &phrase, test_after),
        }
    }

    fn perform_varying(&mut self, s: &Rc<Tree>, phrase: &Rc<Tree>, test_after: bool) -> Result<Reach> {
        let at = self.method.lines.len();
        let all: Vec<Rc<Tree>> = std::iter::once(phrase.clone()).chain(phrase.children_named("after")).collect();
        let mut codes = Vec::new();
        let mut are_local = true;
        for v in &all {
            let (code, is_local) = self.varying(v, s)?;
            codes.push(code);
            are_local &= is_local;
        }
        if test_after && codes.len() > 1 {
            return self.perform_varying_after(s, &codes);
        }
        if test_after {
            let [v] = codes.as_slice() else { return unsupported(s) };
            reset_lines(v).iter().for_each(|l| self.method.line(format!("{l};")));
            let start = self.method.lines.len();
            self.method.open("while (true)");
            let (_, l) = self.round(s, false, false, false)?;
            let done = self.condition(phrase)?;
            let done = self.test(done, false)?.code;
            self.at_part(phrase, |t| t.method.open(&format!("if ({done})")));
            self.method.line("break;");
            self.method.close("");
            self.at_part(phrase, |t| after_looks(&v.reach_step, &v.step).iter().for_each(|l| t.method.line(format!("{l};"))));
            self.method.close("");
            self.label(start, &l);
            return Ok(Reach::Yes);
        }
        // Variables which are used nowhere else can be set when their loop
        // starts. Others have values also outside of it.
        for (i, v) in codes.iter().enumerate() {
            let inner: Vec<String> = codes[i + 1..].iter().flat_map(reset_lines).collect();
            let with_inner = |first: Vec<String>| {
                if are_local { first.join(", ") } else { [first, inner.clone()].concat().join(", ") }
            };
            // A declaration list of `for` cannot hold an assignment: the byte of an index of each call is set before the loop.
            let reset = if are_local {
                if let Some(mark) = &v.mark_reset {
                    self.method.line(format!("{mark};"));
                }
                with_inner(declares(v))
            } else if i == 0 {
                with_inner(reset_lines(v))
            } else {
                String::new()
            };
            let header = format!("for ({reset}; {}; {})", v.go_on, with_inner(after_looks(&v.reach_step, &v.step)));
            self.at_part(&all[i], |t| t.method.open(&header));
        }
        let (_, l) = self.round(s, codes.len() > 1, false, true)?;
        for _ in &codes {
            self.method.close("");
        }
        self.label(at, &l);
        Ok(if codes.iter().any(|v| v.go_on == "true") && !l.was_left { Reach::No } else { Reach::Yes })
    }

    /// Whether a loop goes on, which ends when `until` holds. With numeric literals alone Java would know the value too, and
    /// refuse the statements after a loop without an end, or those in one which is never entered.
    fn go_on(&mut self, until: &'a Condition) -> Result<String> {
        Ok(match constant(until) {
            Some(false) => "true".into(),
            Some(true) => "Cobol.never()".into(),
            // What Java could compute, but `constant` does not.
            None if is_without_items(until) => format!("Cobol.holds({})", self.test(until, true)?.code),
            None => self.test(until, true)?.code,
        })
    }

    /// WITH TEST AFTER and AFTER phrases: after each round the innermost item is
    /// tested first. If it is not done it goes to its next value; else the one
    /// outside of it is tested, which may go to its next value, and then those
    /// inside of it start again.
    fn perform_varying_after(&mut self, s: &Rc<Tree>, codes: &[Varying]) -> Result<Reach> {
        // Variables of the loop are declared in a block of their own.
        let declares = codes.iter().any(|v| v.reset != v.assigned);
        if declares {
            self.method.line("{");
            self.method.indent += 1;
        }
        for v in codes {
            reset_lines(v).iter().for_each(|l| self.method.line(format!("{l};")));
        }
        let start = self.method.lines.len();
        self.method.open("while (true)");
        let (_, l) = self.round(s, false, false, false)?;
        for (i, v) in codes.iter().enumerate().rev() {
            self.method.open(&format!("if ({})", v.go_on));
            after_looks(&v.reach_step, &v.step).iter().for_each(|l| self.method.line(format!("{l};")));
            for inner in &codes[i + 1..] {
                let mut lines = after_looks(&inner.reach_first, &inner.assigned);
                if let Some(mark) = &inner.mark_reset {
                    lines.push(mark.clone());
                }
                lines.iter().for_each(|l| self.method.line(format!("{l};")));
            }
            self.method.line("continue;");
            self.method.close("");
        }
        self.method.line("break;");
        self.method.close("");
        self.label(start, &l);
        if declares {
            self.method.close("");
        }
        Ok(Reach::Yes)
    }

    /// Also tells whether the item is only a variable of the loop.
    fn varying(&mut self, v: &Rc<Tree>, s: &Rc<Tree>) -> Result<(Varying, bool)> {
        self.position = position(v);
        // [MF] Where the size of RETURN-CODE is not told, a value beyond 4 bytes ends the run in each round
        // (HRCDRHCDIR5S): the values go to a number of their own, from which RETURN-CODE gets them.
        let untold = self.operations(v).into_iter().find_map(|o| match o {
            Operation::Fail(text) if text.starts_with(cobaltite_ir::RETURN_CODE_BEYOND) => Some(crate::encoded::quoted_text(text)),
            _ => None,
        });
        let return_code = self.operations(v).into_iter().find_map(|o| match o {
            Operation::Move { from: Operand::Item(p), to } if p.name == cobaltite_ir::RETURN_CODE_NUMBER => to.first(),
            _ => None,
        });
        let mut operations = self.operations(v).into_iter().filter_map(|o| match o {
            Operation::Compute { value, stores, unchecked, .. } => Some((value, stores.first()?, *unchecked)),
            _ => None,
        });
        let is_step = |e: &Expression| matches!(e, Expression::Binary { .. });
        // FROM of an AFTER phrase is there once more for each phrase around it, as the item starts again when that one takes a step
        // (`perform_varying` of the IR). The step of the item itself comes last. FROM can be a sum too.
        let (Some((from, target, _)), Some((step, stepped, adds))) = (operations.next(), operations.next_back().filter(|o| is_step(o.0))) else {
            return unsupported(v);
        };
        let target = return_code.unwrap_or(&target.to);
        // The interpreter checks what FROM and BY use in each round, which Java does not.
        let item = format!("{target:?}");
        let ir = self.ir;
        let used: Vec<&Place> =
            self.operations(v).into_iter().flat_map(|o| cobaltite_ir::undefined::uses(ir, o)).filter(|p| format!("{p:?}") != item).collect();
        if !self.defined_places(&used, crate::looks::Form::Before)?.is_empty() {
            return self.no("PERFORM VARYING with an item which a shorter record can leave undefined");
        }
        let until = self.condition(v)?;
        // Not an element of a table whose subscript is one.
        let is_variable = !self.path(target)?.contains(['.', '[']);
        let is_local = is_variable && v.child_named("identifier").is_some_and(|i| {
            self.defined_in(&i).iter().any(|d| self.fields.locals.contains(d))
        });
        let assigned = match &untold {
            Some(why) => self.checked_return_code(target, from, why)?,
            None => self.assignment(target, from, false)?,
        };
        // FROM which is not the item itself gives an index of each call a value.
        let mark_reset = if untold.is_none() && !cobaltite_ir::value_begins_with(target, from) {
            self.unset_index_set(target).map(|(set, _)| format!("{set} = true"))
        } else {
            None
        };
        let mut reach_first = self.looks_of_loop(from, target)?;
        let reach_step = self.looks_of_loop(step, target)?;
        let mut reset = assigned.clone();
        if is_local {
            let kind = self.format_of(target).and_then(|n| n.java(target.size)).unwrap_or("int");
            // Only one declaration can be in the head of the loop: the check goes with the value.
            if let (Some(look), Some((name, value))) = (reach_first.take(), assigned.split_once(" = ")) {
                reset = format!("{name} = {look} ? {value} : {}", if ["int", "long"].contains(&kind) { "0" } else { "null" });
            }
            reset = format!("{kind} {reset}");
        }
        // As the loop goes on the item is not more than this. It can be far less, where a sum in 4 bytes is not enough to tell
        // that it does not fit in them.
        let path = self.path(target)?;
        let limit = match until {
            Condition::Numbers(Expression::Item(p), Relation::Greater | Relation::GreaterOrEqual, limit)
                if untold.is_none() && self.path(p)? == path && !self.is_set_in_loop(target, s, v) =>
            {
                let limit = self.number(limit)?;
                (limit.scale == 0).then_some(limit.max)
            }
            _ => None,
        };
        self.limit = limit.map(|l| (path, l));
        let step = match &untold {
            Some(why) => self.checked_return_code(target, step, why),
            None => {
                self.asks_sign_of_zero = stepped.asks_sign_of_zero;
                self.undefined_by(adds, |t| t.assignment(target, step, false))
            }
        };
        self.limit = None;
        let go_on = self.go_on(until)?;
        Ok((Varying { reset, assigned, mark_reset, step: step?, go_on, reach_first, reach_step }, is_local))
    }

    /// [MF] RETURN-CODE gets a value in a loop, or the run ends with the text `why` where that does not fit in 4 bytes.
    fn checked_return_code(&mut self, to: &Place, value: &Expression, why: &str) -> Result<String> {
        let path = self.path(to)?;
        let value = self.number_for(value, 0)?.with_scale(0, false);
        Ok(assigned(&path, &format!("Cobol.inFourBytes({}, {why})", value.code)))
    }

    /// Whether something else than the loop itself can set its item.
    fn is_set_in_loop(&self, item: &Place, s: &Rc<Tree>, v: &Rc<Tree>) -> bool {
        if self.world.has_aliases(self.id, item) {
            return true;
        }
        let is_it = |p: &Place| p.name == item.name && p.address == item.address;
        let own = key(&position(v));
        let setting: HashSet<_> = self
            .operations
            .iter()
            .filter(|(at, _)| **at != own)
            .filter(|(_, all)| {
                all.iter().any(|o| match o {
                    Operation::Read { file, .. } if overlaps(&self.ir.files[*file].record, item) => true,
                    Operation::Read { file, .. } | Operation::Write { file, .. } => {
                        let sets_number = matches!(o, Operation::Read { by: Reading::Next | Reading::Previous, .. } | Operation::Write { .. });
                        let file = &self.ir.files[*file];
                        let number = file.keyed.as_ref().filter(|_| sets_number).and_then(|k| k.number.as_ref());
                        file.status.iter().chain(&file.length).chain(number).any(|t| overlaps(t, item) || is_it(t))
                    }
                    Operation::Sql(q) => {
                        let mut is_set = false;
                        let mut look = |t: &Place| is_set |= overlaps(t, item) || is_it(t);
                        q.each_changed(&mut look);
                        self.ir.sql_area.each_place(&mut look);
                        is_set
                    }
                    _ => crate::calls::changed_by(o).into_iter().any(|t| overlaps(t, item) || is_it(t)),
                })
            })
            .map(|(at, _)| at)
            .chain(self.ends.iter().filter_map(|(at, all)| {
                let is_passed = |e: &&End| match e {
                    End::Call { program, arguments, returning, .. } => {
                        let returned = if let Some(cobaltite_ir::Returning::Item(to)) = returning { Some(to) } else { None };
                        arguments.iter().map(|a| &a.place).chain(returned).any(|p| overlaps(p, item)) || self.world.is_changed_by_call(self.id, program, item)
                    }
                    End::Invoke(i) => {
                        let returned = if let cobaltite_ir::Returning::Item(to) = &i.returning { Some(to) } else { None };
                        i.cobol.iter().flatten().map(|a| &a.place).chain(returned).any(|p| overlaps(p, item)) || self.world.is_changed_by_invoke(self.id, i, item)
                    }
                    _ => false,
                };
                all.iter().any(is_passed).then_some(at)
            }))
            // By the place in its file alone, as the tokens below have no COPY statements: all copies of a copybook count.
            .map(|(file, line, column, _)| (file.clone(), *line, *column))
            .collect();
        if setting.is_empty() {
            return false;
        }
        let units = self.reached_from(s, self.method.unit);
        let nodes = units.iter().flat_map(|&u| self.units[u].sentences.clone()).chain([s.clone()]);
        let mut inside = nodes.flat_map(|n| n.tokens());
        inside.any(|t| {
            let p = t.start();
            setting.contains(&(p.resource().cloned(), p.linenumber, p.position_in_line))
        })
    }
}

/// How often a loop is executed, with its type. The counter of COBOL has 18
/// digits.
fn times(n: Num) -> (&'static str, String) {
    match n.kind {
        Type::Big if n.max == u128::MAX => ("long", format!("Cobol.truncate({}, 18, 0).longValue()", n.code)),
        Type::Big => ("long", format!("{}.longValue()", n.primary())),
        _ => (n.kind.name(), n.code),
    }
}

/// Whether two places can have storage in common. For items in tables only
/// the first occurrence is looked at, so they are taken to do so. [MF] A part which can go beyond its item can be all from there on.
pub(crate) fn overlaps(a: &Place, b: &Place) -> bool {
    if a.area != b.area {
        return false;
    }
    let end = |p: &Place| match p.part.as_ref().is_some_and(|part| part.can_leave_item) {
        true => usize::MAX,
        false => p.address + p.size,
    };
    !a.subscripts.is_empty() || !b.subscripts.is_empty() || (a.address < end(b) && b.address < end(a))
}

/// The value of a condition which has only numeric literals.
fn constant(c: &Condition) -> Option<bool> {
    match c {
        Condition::Always(b) => Some(*b),
        Condition::Not(c) => constant(c).map(|b| !b),
        Condition::And(a, b) => Some(constant(a)? && constant(b)?),
        Condition::Or(a, b) => Some(constant(a)? || constant(b)?),
        Condition::Numbers(a, relation, b) => Some(relation.holds(constant_number(a)?.compare(constant_number(b)?))),
        Condition::Texts(..)
        | Condition::MixedTexts(..)
        | Condition::MayBeBetween { .. }
        | Condition::Addresses(..)
        | Condition::Same(..)
        | Condition::Class(..)
        | Condition::Characters(..)
        | Condition::Switch(..)
        | Condition::Debugging
        | Condition::Failed
        | Condition::Succeeded
        | Condition::AreaKept
        | Condition::Sql(_)
        | Condition::Fail(_)
        | Condition::Like(..)
        | Condition::Omitted(_)
        | Condition::Called
        | Condition::InstanceOf { .. }
        | Condition::Observed { .. } => None,
    }
}

/// The value of an expression which has only literals, computed as the run does. `None` also in floating point, and for `**`.
fn constant_number(e: &Expression) -> Option<Decimal> {
    use cobaltite_ir::Operator;
    if e.is_float() {
        return None;
    }
    match e {
        Expression::Number(n) => Some(*n),
        Expression::Negate(e) => Some(constant_number(e)?.negated()),
        Expression::Binary { operator, left, right, form } => {
            let (a, b) = (constant_number(left)?, constant_number(right)?);
            match operator {
                Operator::Add => a.plus(b, *form).ok(),
                Operator::Subtract => a.plus(b.negated(), *form).ok(),
                Operator::Multiply => a.times(b, *form).ok(),
                Operator::Divide | Operator::Power => None,
            }
        }
        Expression::Float(_) | Expression::Item(_) | Expression::Value(_) | Expression::Function(_) => None,
    }
}

/// Whether a condition compares numbers without any item.
fn is_without_items(c: &Condition) -> bool {
    match c {
        Condition::Not(c) => is_without_items(c),
        Condition::And(a, b) | Condition::Or(a, b) => is_without_items(a) && is_without_items(b),
        Condition::Always(_) => true,
        Condition::Numbers(a, _, b) => {
            let mut places = Vec::new();
            [a, b].into_iter().for_each(|e| crate::data::expression(e, &mut places));
            places.is_empty()
        }
        Condition::Texts(..)
        | Condition::MixedTexts(..)
        | Condition::MayBeBetween { .. }
        | Condition::Addresses(..)
        | Condition::Same(..)
        | Condition::Class(..)
        | Condition::Characters(..)
        | Condition::Switch(..)
        | Condition::Debugging
        | Condition::Failed
        | Condition::Succeeded
        | Condition::AreaKept
        | Condition::Sql(_)
        | Condition::Fail(_)
        | Condition::Like(..)
        | Condition::Omitted(_)
        | Condition::Called
        | Condition::InstanceOf { .. }
        | Condition::Observed { .. } => false,
    }
}

/// What can be zero. `in_functions`: also in MOD and REM.
fn find_divisors<'e>(e: &'e Expression, in_functions: bool, out: &mut Vec<&'e Expression>) {
    match e {
        Expression::Negate(e) => find_divisors(e, in_functions, out),
        Expression::Binary { operator, left, right, .. } => {
            find_divisors(left, in_functions, out);
            find_divisors(right, in_functions, out);
            if *operator == Operator::Divide && !is_not_zero(right) {
                out.push(right);
            }
        }
        Expression::Function(f) => {
            let numbers = || f.numbers.iter().filter_map(|n| if let Given::One(e) = n { Some(e) } else { None });
            numbers().for_each(|e| find_divisors(e, in_functions, out));
            let divides = in_functions && matches!(f.function, NumberFunction::Modulo | NumberFunction::Remainder);
            out.extend(numbers().nth(1).filter(|e| divides && !is_not_zero(e)));
        }
        _ => {}
    }
}

/// What a computation does, in its order, as far as it can end it.
enum Step<'e> {
    Read(&'e Place),
    Divisor(&'e Expression),
}

/// The items which it reads, and what can be zero as in [`find_divisors`], in the order in which `run` computes them.
fn find_steps<'e>(e: &'e Expression, in_functions: bool, out: &mut Vec<Step<'e>>) {
    match e {
        Expression::Negate(e) => find_steps(e, in_functions, out),
        Expression::Binary { operator, left, right, .. } => {
            find_steps(left, in_functions, out);
            let before = out.len();
            find_steps(right, in_functions, out);
            if *operator == Operator::Divide && !is_not_zero(right) {
                // The test of the divisor reads it.
                if out[before..].iter().all(|s| matches!(s, Step::Read(_))) {
                    out.truncate(before);
                }
                out.push(Step::Divisor(right));
            }
        }
        Expression::Function(f) => {
            let numbers = || f.numbers.iter().filter_map(|n| if let Given::One(e) = n { Some(e) } else { None });
            numbers().for_each(|e| find_steps(e, in_functions, out));
            let divides = in_functions && matches!(f.function, NumberFunction::Modulo | NumberFunction::Remainder);
            out.extend(numbers().nth(1).filter(|e| divides && !is_not_zero(e)).map(Step::Divisor));
        }
        Expression::Item(p) => out.push(Step::Read(p)),
        Expression::Number(_) | Expression::Float(_) | Expression::Value(_) => {}
    }
}

/// The text of the refusal of a division by zero whose result is undefined, the same as in the interpreter.
fn undefined_division() -> String {
    crate::texts::quoted(cobaltite_runtime::UNDEFINED_DIVISION.as_bytes())
}

fn compared_to_zero(n: &Num, operator: &str) -> String {
    if n.kind == Type::Big { format!("{}.signum() {operator} 0", n.big()) } else { format!("{} {operator} 0", n.code) }
}

/// What can be zero, other than in MOD and REM.
fn divisors(e: &Expression) -> Vec<&Expression> {
    let mut all = Vec::new();
    find_divisors(e, false, &mut all);
    all
}

/// Whether it has a power, which the semantic model did not make a product of.
fn has_power(e: &Expression) -> bool {
    match e {
        Expression::Negate(e) => has_power(e),
        Expression::Binary { operator, left, right, .. } => *operator == Operator::Power || has_power(left) || has_power(right),
        Expression::Function(f) => f.numbers.iter().any(|n| matches!(n, Given::One(e) if has_power(e))),
        _ => false,
    }
}

/// Whether it has a division, also one by a literal.
fn divides(e: &Expression) -> bool {
    match e {
        Expression::Negate(e) => divides(e),
        Expression::Binary { operator, left, right, .. } => *operator == Operator::Divide || divides(left) || divides(right),
        Expression::Function(f) => f.numbers.iter().any(|n| matches!(n, Given::One(e) if divides(e))),
        _ => false,
    }
}

pub(crate) fn is_not_zero(e: &Expression) -> bool {
    match e {
        Expression::Negate(e) => is_not_zero(e),
        _ => matches!(e, Expression::Number(n) if !n.is_zero()),
    }
}

pub(crate) fn contains_division(e: &Expression) -> bool {
    let mut all = Vec::new();
    find_divisors(e, true, &mut all);
    !all.is_empty()
}

/// Whether a function in it has the subscript ALL.
fn has_every(e: &Expression) -> bool {
    match e {
        Expression::Negate(e) => has_every(e),
        Expression::Binary { left, right, .. } => has_every(left) || has_every(right),
        Expression::Function(f) => f.numbers.iter().any(|n| matches!(n, Given::Every(_)) || matches!(n, Given::One(e) if has_every(e))),
        _ => false,
    }
}

/// The subscripts of the tables after those `given`, as numbers, of the occurrence which is
/// `offset` bytes after the first one. `tables` are those around it, from the outermost: the bytes
/// of an occurrence and how many there are. `None` if it is not at the start of one.
fn occurrences(given: &[cobaltite_ir::Subscript], tables: &[(usize, u64)], mut offset: usize) -> Option<Vec<cobaltite_ir::Subscript>> {
    let mut out = given.to_vec();
    for &(stride, max) in tables.get(given.len()..)? {
        let n = offset.checked_div(stride)?;
        offset %= stride;
        if n as u64 >= max {
            return None;
        }
        let value = Expression::Number(cobaltite_runtime::Decimal::new(n as i128 + 1, 0));
        out.push(cobaltite_ir::Subscript { index: None, value, max, stride, within: None, is_asked: true });
    }
    (offset == 0).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::{occurrences, Expression};

    /// The subscripts which `element_of` gives an occurrence, and where it refuses: an offset
    /// which is not the start of an occurrence, or beyond the last one.
    #[test]
    fn occurrences_from_offsets() {
        // TE OCCURS 2 of 11 bytes, TI OCCURS 3 of 2 bytes in it, 5 bytes after the start of TE.
        let tables = [(11, 2), (2, 3)];
        let number = |e: &Expression| match e {
            Expression::Number(n) => n.to_integer(),
            _ => None,
        };
        let numbers = |o: usize| occurrences(&[], &tables, o).map(|s| s.iter().map(|s| number(&s.value)).collect::<Vec<_>>());
        assert_eq!(numbers(0), Some(vec![Some(1), Some(1)]));
        assert_eq!(numbers(11 + 4), Some(vec![Some(2), Some(3)]));
        assert_eq!(occurrences(&[], &tables, 11 + 4).unwrap().iter().map(|s| (s.max, s.stride)).collect::<Vec<_>>(), [(2, 11), (3, 2)]);
        assert!(numbers(11 + 5).is_none(), "not at the start of an occurrence");
        assert!(numbers(22).is_none(), "after the last occurrence");
        assert!(occurrences(&[], &[(0, 2)], 0).is_none(), "no bytes");
    }
}

/// Whether evaluating this condition of Java can throw: it calls a method, finds an occurrence or divides.
fn can_end_the_run(test: &str) -> bool {
    let bytes = test.as_bytes();
    let is_call = |i: usize| i > 0 && (bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_' || bytes[i - 1] == b'$');
    bytes.iter().enumerate().any(|(i, b)| match b {
        b'(' => is_call(i),
        b'[' | b'/' | b'%' => true,
        _ => false,
    })
}
