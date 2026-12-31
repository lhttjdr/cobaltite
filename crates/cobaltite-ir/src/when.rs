//! When a statement finds its operands: once, before it changes anything, or each at its own turn (design/evaluate-when.md).
//!
//! [`wanted`] has the answer of the page for each statement, [`operands`] what each operation is sent and what it changes. Both take
//! every variant apart, without `_`: a new statement, role or operation does not compile until its line is here. `held.rs` keeps what
//! has to be found before. [`Lowerer::check_turns`] looks at the finished operations of a statement: none may be sent what an earlier
//! one has changed, where the page says that it is found once. [`known`] tells Java when it can look at a place.
#![deny(clippy::wildcard_enum_match_arm)]

use cobaltite_core::trees::Tree;
use cobaltite_rules::Surroundings;
use cobaltite_runtime::Kind;

use crate::held::{can_share, is_held_item, of_expression, of_operand, of_place, subscripts_of, tells_where, Found, RESULT_HELD, SENDER_HELD};
use crate::lower::Lowerer;
use crate::syntax::{error, position, Result};
use crate::{Address, Area, Error, Expression, Field, Operand, Operation, Phrase, Place, Region, Rules};

/// When an operand is found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum When {
    /// Before the statement changes anything.
    Once,
    /// At its own turn, just before it is used or stored.
    Late,
    /// No answer yet: the operations stay as they are.
    Unasked,
}

/// The statements by what is asked of their operands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Statement {
    Move,
    MoveCorresponding,
    /// ADD and SUBTRACT CORRESPONDING.
    ArithmeticCorresponding,
    /// STRING, UNSTRING and INSPECT.
    Characters,
    Arithmetic,
    Set,
    Initialize,
    Search,
    Perform,
    /// READ and RETURN: the item of INTO.
    Into,
    /// WRITE, REWRITE and RELEASE: FROM is a MOVE before the statement.
    From,
    /// CALL and INVOKE.
    Call,
    /// XML, JSON, ACCEPT, DISPLAY, EXEC, SORT, the messages and the reports.
    Others,
    /// One operand at most, or none which the statement changes before it is used.
    Single,
}

/// What an operand is for its statement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// `is_plain`: an item without a subscript and without reference modification.
    Sent { is_plain: bool },
    Received,
}

impl Statement {
    /// The statement whose node has this name. `None` for a name which is not here, which is an internal error when the statement is
    /// lowered: the test below has all which are.
    fn of(s: &Tree) -> Option<Statement> {
        Statement::named(s.name()?, s.has_child("corresponding"))
    }

    fn named(name: &str, is_corresponding: bool) -> Option<Statement> {
        Some(match name {
            "moveStatement" if is_corresponding => Statement::MoveCorresponding,
            "moveStatement" => Statement::Move,
            "stringStatement" | "unstringStatement" | "inspectStatement" => Statement::Characters,
            "addStatement" | "subtractStatement" if is_corresponding => Statement::ArithmeticCorresponding,
            "addStatement" | "subtractStatement" | "multiplyStatement" | "divideStatement" | "computeStatement" => Statement::Arithmetic,
            "setStatement" => Statement::Set,
            "initializeStatement" => Statement::Initialize,
            "searchStatement" => Statement::Search,
            "performStatement" => Statement::Perform,
            "readStatement" | "returnStatement" => Statement::Into,
            "writeStatement" | "rewriteStatement" | "releaseStatement" => Statement::From,
            "callStatement" | "invokeStatement" => Statement::Call,
            "acceptStatement" | "displayStatement" | "exhibitStatement" | "allocateStatement" | "declareStatement" | "jsonGenerateStatement" | "jsonParseStatement"
            | "xmlGenerateStatement" | "xmlParseStatement" | "sortStatement" | "mergeStatement" | "receiveStatement" | "sendStatement" | "enableStatement"
            | "disableStatement" | "purgeStatement" | "generateStatement" | "initiateStatement" | "terminateStatement" | "execCICSStatement" | "execDLIStatement"
            | "execSQLStatement" => Statement::Others,
            "alterStatement" | "cancelStatement" | "chainStatement" | "closeStatement" | "commitStatement" | "continueStatement" | "deleteFileStatement" | "deleteStatement"
            | "enterStatement" | "entryStatement" | "evaluateStatement" | "execTextDataStatement" | "exitStatement" | "freeStatement" | "gobackStatement" | "goToStatement"
            | "ifStatement" | "nextSentenceStatement" | "openStatement" | "readyTraceStatement" | "resetTraceStatement" | "rollbackStatement" | "startStatement"
            | "stopStatement" | "suppressStatement" | "unlockStatement" | "useStatement" => Statement::Single,
            _ => return None,
        })
    }

    /// Whether there is an answer for its operands at all.
    fn is_asked(self) -> bool {
        match self {
            Statement::Move | Statement::MoveCorresponding | Statement::ArithmeticCorresponding | Statement::Characters | Statement::Initialize => true,
            Statement::Arithmetic
            | Statement::Set
            | Statement::Search
            | Statement::Perform
            | Statement::Into
            | Statement::From
            | Statement::Call
            | Statement::Others
            | Statement::Single => false,
        }
    }
}

/// When the page wants an operand of this role to be found, and which page.
fn wanted(statement: Statement, role: Role, rules: &Rules) -> (When, &'static str) {
    const MOVE: &str = "HRLHLHPDFA02; Enterprise COBOL 6.4 Language Reference, p. 401; ANSI X3.23-1985, VI-103";
    const CHARACTERS: &str = "HRLHLHPDFC0B, HRLHLHPDF90C; Enterprise COBOL 6.4 Language Reference, pp. 360, 459 and 471; ANSI X3.23-1985, VI-96 and XVII-68";
    const GROUPS: &str = "Enterprise COBOL 6.4 Language Reference, pp. 67 and 787; ANSI X3.23-1985, IV-18; HRLHLHPDFA02";
    const ITEMS: &str = "ANSI X3.23-1985, IV-18 and VI-93; Enterprise COBOL 6.4 Language Reference, pp. 67 and 352; HRLHLHPDF90B";
    const MEASURED: &str = "cobc 3.2";
    const UNASKED: (When, &str) = (When::Unasked, "design/evaluate-when.md, 10");
    match statement {
        Statement::Move => match role {
            // cobc 3.2 reads a plain item again (CALLS-603 to 605, 616 and 617), and takes any other once (CALLS-606 and 618).
            Role::Sent { is_plain: true } if rules.surroundings == Surroundings::GnuCobol => (When::Late, MEASURED),
            Role::Sent { is_plain: _ } => (When::Once, MOVE),
            Role::Received => (When::Late, MOVE),
        },
        // The subscripts of the groups: `found_again`. All else of a pair is that of its turn.
        Statement::MoveCorresponding | Statement::ArithmeticCorresponding => match role {
            Role::Sent { is_plain: _ } | Role::Received if rules.surroundings == Surroundings::GnuCobol => (When::Late, MEASURED),
            Role::Sent { is_plain: _ } | Role::Received => (When::Once, GROUPS),
        },
        Statement::Characters => match role {
            Role::Sent { is_plain: _ } | Role::Received if rules.evaluates_string_once => (When::Once, CHARACTERS),
            Role::Sent { is_plain: _ } | Role::Received => (When::Late, MEASURED),
        },
        Statement::Arithmetic => match role {
            Role::Sent { is_plain: _ } | Role::Received => UNASKED,
        },
        Statement::Set => match role {
            Role::Sent { is_plain: _ } | Role::Received => UNASKED,
        },
        // The subscripts and the reference modification alone: `Found`. What is in an item after BY is that of its turn.
        Statement::Initialize => match role {
            // cobc 3.2 finds them again for each item, but not for numbers next to each other which become zero: not yet.
            Role::Sent { is_plain: _ } | Role::Received if rules.surroundings == Surroundings::GnuCobol => UNASKED,
            Role::Sent { is_plain: _ } | Role::Received => (When::Once, ITEMS),
        },
        Statement::Search => match role {
            Role::Sent { is_plain: _ } | Role::Received => UNASKED,
        },
        Statement::Perform => match role {
            Role::Sent { is_plain: _ } | Role::Received => UNASKED,
        },
        Statement::Into => match role {
            Role::Sent { is_plain: _ } | Role::Received => UNASKED,
        },
        Statement::From => match role {
            Role::Sent { is_plain: _ } | Role::Received => UNASKED,
        },
        Statement::Call => match role {
            Role::Sent { is_plain: _ } | Role::Received => UNASKED,
        },
        Statement::Others => match role {
            Role::Sent { is_plain: _ } | Role::Received => UNASKED,
        },
        Statement::Single => match role {
            Role::Sent { is_plain: _ } | Role::Received => UNASKED,
        },
    }
}

/// What an operation uses, and what it changes. What tells where an item is comes with each, and a table with the subscript ALL with all
/// its occurrences.
#[derive(Default)]
pub(crate) struct Uses<'a> {
    /// What is sent, with what tells where it is.
    sent: Vec<Place>,
    is_plain: bool,
    /// Only what tells where the items are which are sent. For STRING, UNSTRING and INSPECT what is in them is that of then, and a function
    /// which is an operand itself is left out, as they refuse it where it depends on a counter (design/string-subscripts.md).
    located: Vec<Place>,
    /// What tells where the receivers are.
    found: Vec<Place>,
    /// Only what the subscripts of the items use which are sent, and of the receivers.
    sent_by: Vec<Place>,
    received_by: Vec<Place>,
    /// The receivers, in the order in which they are stored.
    pub(crate) changed: Vec<&'a Place>,
    /// The operands which are sent, but for those of a computation.
    from: Vec<&'a Operand>,
    /// The items which are sent.
    items: Vec<&'a Place>,
}

impl<'a> Uses<'a> {
    fn sends(&mut self, o: &'a Operand) {
        self.sent.extend(of_operand(o));
        if let Operand::Item(p) = o {
            self.located.extend(tells_where(p));
            self.sent_by.extend(subscripts_of(p));
            self.items.push(p);
        }
        self.from.push(o);
    }

    /// An item which SET reads, or whose address it takes.
    fn sends_place(&mut self, p: &'a Place) {
        self.sent.extend(of_place(p));
        self.located.extend(tells_where(p));
        self.sent_by.extend(subscripts_of(p));
        self.items.push(p);
    }

    fn sends_phrase(&mut self, p: &'a Phrase) {
        let Phrase { search: _, pattern, region } = p;
        pattern.iter().for_each(|o| self.sends(o));
        self.sends_region(region);
    }

    fn sends_region(&mut self, r: &'a Region) {
        let Region { before, after } = r;
        before.iter().chain(after).for_each(|o| self.sends(o));
    }

    /// A number which is computed for all receivers.
    fn computes(&mut self, e: &Expression) {
        self.sent.extend(of_expression(e));
        self.computes_for_one(e);
    }

    /// The same for one receiver alone, as its old number in ADD: that is found with this receiver, and not before the first one.
    fn computes_for_one(&mut self, e: &Expression) {
        fn items(e: &Expression, out: &mut Vec<Place>) {
            match e {
                Expression::Item(p) => out.extend(subscripts_of(p)),
                Expression::Negate(e) => items(e, out),
                Expression::Binary { left, right, .. } => {
                    items(left, out);
                    items(right, out);
                }
                // CORRESPONDING sends items.
                Expression::Function(_) | Expression::Number(_) | Expression::Float(_) | Expression::Value(_) => {}
            }
        }
        items(e, &mut self.sent_by);
    }

    fn changes(&mut self, p: &'a Place) {
        self.found.extend(tells_where(p));
        self.received_by.extend(subscripts_of(p));
        self.changed.push(p);
    }
}

/// What the user functions can change which an operation evaluates: their arguments BY REFERENCE, EXTERNAL and shared items. No
/// operation evaluates one yet, as they are refused (WHN-168).
fn changed_by_functions(_operation: &Operation) -> Vec<Place> {
    Vec::new()
}

/// What an operation uses, and what it changes: of those which a statement with an answer other than `Unasked` can have.
pub(crate) fn operands(operation: &Operation) -> Uses<'_> {
    let mut u = Uses::default();
    match operation {
        Operation::Move { from, to } => {
            u.sends(from);
            u.is_plain = matches!(from, Operand::Item(p) if is_plain(p));
            to.iter().for_each(|p| u.changes(p));
        }
        // The number of a function, and what is held.
        Operation::Compute { value, stores, checked: _, continues: _, unchecked: _ } => {
            u.computes(value);
            for s in stores {
                s.with.iter().for_each(|e| u.computes_for_one(e));
                u.changes(&s.to);
            }
        }
        Operation::Divide { dividend, divisor, quotient, remainder, of_stored: _, checked: _, unchecked: _ } => {
            u.computes(dividend);
            u.computes(divisor);
            u.changes(&quotient.to);
            u.changes(remainder);
        }
        Operation::Fill { to, pieces: _ } => u.changes(to),
        Operation::String { items, into, pointer } => {
            for (item, delimiter) in items {
                u.sends(item);
                delimiter.iter().for_each(|d| u.sends(d));
            }
            std::iter::once(into).chain(pointer).for_each(|p| u.changes(p));
        }
        Operation::Unstring { from, delimiters, into, pointer, tally } => {
            u.sends(from);
            delimiters.iter().for_each(|(d, _)| u.sends(d));
            for Field { to, delimiter, count } in into {
                std::iter::once(to).chain(delimiter).chain(count).for_each(|p| u.changes(p));
            }
            pointer.iter().chain(tally).for_each(|p| u.changes(p));
        }
        Operation::Tally { item, phrases } => {
            u.sends(item);
            for (phrase, counter) in phrases {
                u.sends_phrase(phrase);
                u.changes(counter);
            }
        }
        Operation::Replace { item, phrases } => {
            for (phrase, by) in phrases {
                u.sends_phrase(phrase);
                u.sends(by);
            }
            u.changes(item);
        }
        Operation::Convert { item, from, to, region } => {
            u.sends(from);
            u.sends(to);
            u.sends_region(region);
            u.changes(item);
        }
        Operation::SetObject { to, from, class: _, returned: _ } => {
            from.iter().for_each(|p| u.sends_place(p));
            u.changes(to);
        }
        Operation::SetClass { to, class: _ } => u.changes(to),
        Operation::Point { to, at } => {
            match at {
                Address::In(p) | Address::Of(p) => u.sends_place(p),
                // The name is read.
                Address::Program(o) | Address::Outermost(o) => u.sends(o),
                Address::Null => {}
            }
            to.iter().for_each(|p| u.changes(p));
        }
        Operation::PointBy { pointer, by } => {
            u.computes(by);
            u.sends_place(pointer);
            u.changes(pointer);
        }
        Operation::Count { .. }
        | Operation::Accept { .. }
        | Operation::Display { .. }
        | Operation::Pause { .. }
        | Operation::Unlock { .. }
        | Operation::FreeRecordLocks
        | Operation::ForgetException
        | Operation::CheckOccurrences { .. }
        | Operation::Switch { .. }
        | Operation::Allocate { .. }
        | Operation::Free { .. }
        | Operation::Alter { .. }
        | Operation::Open { .. }
        | Operation::Close { .. }
        | Operation::DeleteFile { .. }
        | Operation::Read { .. }
        | Operation::Write { .. }
        | Operation::Print { .. }
        | Operation::PrintPage { .. }
        | Operation::Shares { .. }
        | Operation::Fail { .. }
        | Operation::SaveFrame { .. }
        | Operation::RestoreFrame { .. }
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
        | Operation::DisplayOnScreen { .. }
        | Operation::AcceptOnScreen { .. }
        | Operation::CallForScreen { .. }
        | Operation::Outside { .. }
        | Operation::Markup { .. }
        | Operation::Sql { .. } => {}
    }
    u
}

/// An item without a subscript and without reference modification.
fn is_plain(p: &Place) -> bool {
    p.subscripts.is_empty() && p.part.is_none()
}

/// Whether a place is in the storage which was added to the program for the statement, from `added` on.
fn is_added(p: &Place, added: usize) -> bool {
    p.area == Area::Own && p.item.is_none() && p.address >= added
}

/// An operation of the statement which is lowered, for the check at its end.
#[derive(Debug, Default)]
struct Noted {
    sent: Vec<Place>,
    is_plain: bool,
    located: Vec<Place>,
    found: Vec<Place>,
    sent_by: Vec<Place>,
    received_by: Vec<Place>,
    /// Whether it only keeps something for the operations after it.
    is_held: bool,
    /// Without what was added to the storage of the program for the statement, which is no operand of it.
    changed: Vec<Place>,
}

impl Noted {
    /// `added`: where the storage begins which was added for the statement.
    fn of(operation: &Operation, added: usize) -> Noted {
        let Uses { sent, is_plain, located, found, sent_by, received_by, changed, from: _, items: _ } = operands(operation);
        let is_held = matches!(changed[..], [to] if is_held_item(to));
        let mut changed: Vec<Place> = changed.into_iter().filter(|p| !is_added(p, added)).cloned().collect();
        changed.extend(changed_by_functions(operation));
        Noted { sent, is_plain, located, found, sent_by, received_by, is_held, changed }
    }
}

/// The statement which is lowered, and its operations so far.
#[derive(Debug)]
pub(crate) struct Turn {
    /// `None`: its name has no answer.
    statement: Option<Statement>,
    operations: Vec<Noted>,
    /// Of CORRESPONDING: how many operations there are before the pairs of each group which receives.
    groups: Vec<usize>,
    /// Of INITIALIZE, which has no `operations`: it can have 100000.
    found: Found,
    added: usize,
}

impl Turn {
    /// `size`: of the storage of the program, before the statement is lowered.
    pub(crate) fn of(s: &Tree, size: usize) -> Turn {
        Turn { statement: Statement::of(s), operations: Vec::new(), groups: Vec::new(), found: Found::default(), added: size }
    }

    /// The receivers of the operations of a MOVE or SET so far, for the check of shared storage. Each pair of CORRESPONDING is a MOVE of its
    /// own.
    pub(crate) fn changed_before(&self) -> Vec<Place> {
        match matches!(self.statement, Some(Statement::Move | Statement::Set)) {
            true => self.operations.iter().flat_map(|o| &o.changed).cloned().collect(),
            false => Vec::new(),
        }
    }
}

/// The first operand which an operation finds again after an earlier one has changed it, though the page wants it once: the text of an
/// internal error, as no program has one.
fn found_again(statement: Statement, operations: &[Noted], rules: &Rules) -> Option<String> {
    let mut changed: Vec<&Place> = Vec::new();
    for o in operations {
        let sent = if statement == Statement::Characters { &o.located } else { &o.sent };
        for (used, role) in [(sent, Role::Sent { is_plain: o.is_plain }), (&o.found, Role::Received)] {
            let (when, page) = wanted(statement, role, rules);
            let again = match when {
                When::Once => used.iter().find(|p| changed.iter().any(|c| can_share(p, c))),
                When::Late | When::Unasked => None,
            };
            if let Some(p) = again {
                return Some(found_twice(p, page));
            }
        }
        changed.extend(&o.changed);
    }
    None
}

/// The same for CORRESPONDING, of which the subscripts alone are found once: for the receivers from the first pair of their group on, and
/// for a statement of its own for each group (`is_each`) so for what is sent too. `groups`: the number of the first operation of each group.
fn group_found_again(statement: Statement, operations: &[Noted], groups: &[usize], is_each: bool, rules: &Rules) -> Option<String> {
    let start_of = |n: usize| groups.iter().copied().filter(|g| *g <= n).max().unwrap_or(0);
    for (n, o) in operations.iter().enumerate().filter(|(_, o)| !o.is_held) {
        let sent_from = if is_each { start_of(n) } else { 0 };
        for (used, role, from) in [(&o.sent_by, Role::Sent { is_plain: o.is_plain }, sent_from), (&o.received_by, Role::Received, start_of(n))] {
            let (when, page) = wanted(statement, role, rules);
            let changed = operations[from..n].iter().flat_map(|o| &o.changed);
            let again = match when {
                When::Once => used.iter().find(|p| changed.clone().any(|c| can_share(p, c))),
                When::Late | When::Unasked => None,
            };
            if let Some(p) = again {
                return Some(found_twice(p, page));
            }
        }
    }
    None
}

/// Notes what an operation of INITIALIZE finds and changes. It finds no more than `add_steps` has held: the bytes which FASTINIT copies have
/// no item here, and so are not taken for those of another parameter.
fn note_found(found: &mut Found, operation: &Operation, added: usize) {
    let Uses { items, changed, .. } = operands(operation);
    items.into_iter().for_each(|p| found.uses(p));
    changed.into_iter().filter(|p| !is_added(p, added)).for_each(|p| found.changes(p, p.item));
    changed_by_functions(operation).iter().for_each(|p| found.changes(p, p.item));
}

/// The same for INITIALIZE, of which the subscripts and the reference modification are found once, by the receivers before their last use,
/// those of the same operation too. What is in the items is not compared: ANSI X3.23-1985, VI-93, rule 7 calls that undefined, and it runs.
fn item_found_again(found: &Found, rules: &Rules) -> Option<String> {
    let (when, page) = wanted(Statement::Initialize, Role::Received, rules);
    match when {
        When::Once => found.found_again().map(|p| found_twice(&p, page)),
        When::Late | When::Unasked => None,
    }
}

fn found_twice(p: &Place, page: &str) -> String {
    format!("internal error: {} is found again after this statement changed it, and is to be found once ({page})", p.name)
}

fn no_answer(name: Option<&str>) -> String {
    format!("internal error: it is not told when {} finds its operands", name.unwrap_or("this statement"))
}

/// An implied MOVE (INTO, FROM, SOURCE, the arguments of a section) has one receiver, so no later operation finds its sender again. A
/// second one is an internal error, as it has no answer here.
pub(crate) fn has_one_receiver(turn: Option<&Turn>, receivers: usize, s: &Tree) -> Result<()> {
    let is_move = turn.is_some_and(|t| matches!(t.statement, Some(Statement::Move | Statement::MoveCorresponding)));
    match is_move || receivers < 2 {
        true => Ok(()),
        false => error(s, "internal error: an implied MOVE with several receivers, for which it is not told when its sender is found"),
    }
}

impl Lowerer<'_> {
    /// Whether CORRESPONDING finds the subscripts of its groups once.
    pub(crate) fn finds_groups_once(&self) -> bool {
        wanted(Statement::MoveCorresponding, Role::Received, &self.rules).0 == When::Once
    }

    /// Whether SET takes what it is sent once, and finds receivers once where no page says otherwise: in every dialect which executes but
    /// GnuCOBOL, in those of Hitachi by the standard (ISO/IEC FCD 1989:2001, PDF p. 549; HIT-363). cobc 3.2 finds them again each time
    /// (design/probes/shared-storage/cobc-3.2.txt).
    pub(crate) fn finds_set_once(&self) -> bool {
        self.rules.surroundings != Surroundings::GnuCobol
    }

    /// Whether INITIALIZE finds the subscripts and the reference modification of all its operands once.
    pub(crate) fn finds_items_once(&self) -> bool {
        wanted(Statement::Initialize, Role::Received, &self.rules).0 == When::Once
    }

    /// Whether a MOVE CORRESPONDING to several groups is as one for each of them: in RM/COBOL (Language Reference of 12, p. 354), whose
    /// types alone have a number for STOP RUN.
    pub(crate) fn moves_to_each_group(&self) -> bool {
        self.program.settings.rules.stop_run_number == Some(true)
    }

    /// The pairs of the next group which receives begin here, for [`Self::check_turns`].
    pub(crate) fn begin_group(&mut self) {
        if let Some(turn) = &mut self.turn {
            turn.groups.push(turn.operations.len());
        }
    }

    /// Whether what is sent is found once in the statement which is lowered.
    pub(crate) fn is_sent_once(&self, p: &Place) -> bool {
        let role = Role::Sent { is_plain: is_plain(p) };
        self.turn.as_ref().and_then(|t| t.statement).is_some_and(|s| wanted(s, role, &self.rules).0 == When::Once)
    }

    /// Notes an operation which is added to the program, for [`Self::check_turns`], and those of SET for [`Turn::changed_before`].
    pub(crate) fn note_turn(&mut self, operation: &Operation) {
        let finds_items_once = self.finds_items_once();
        let Some(turn) = self.turn.as_mut().filter(|t| t.statement.is_some_and(|s| s.is_asked() || s == Statement::Set)) else { return };
        match (turn.statement == Some(Statement::Initialize), finds_items_once) {
            (true, true) => note_found(&mut turn.found, operation, turn.added),
            (true, false) => {}
            (false, _) => turn.operations.push(Noted::of(operation, turn.added)),
        }
    }

    /// At the end of a statement which was lowered without an error: that it has an answer, and that no operation finds again what is to
    /// be found once. No program gets one of the errors: `held.rs` holds such an operand, and each statement has its line in [`Statement::of`].
    pub(crate) fn check_turns(&mut self, s: &Tree) {
        let Some(turn) = &self.turn else { return };
        let text = match turn.statement {
            None => Some(no_answer(s.name())),
            // RM/COBOL has no value for STRING and UNSTRING.
            Some(Statement::Characters) if !self.knows("run.string-subscripts") => None,
            Some(statement @ (Statement::MoveCorresponding | Statement::ArithmeticCorresponding)) => {
                group_found_again(statement, &turn.operations, &turn.groups, self.moves_to_each_group(), &self.rules)
            }
            Some(Statement::Initialize) => item_found_again(&turn.found, &self.rules),
            Some(statement) => found_again(statement, &turn.operations, &self.rules),
        };
        if let Some(text) = text {
            self.fail(Error { position: position(s), text });
        }
    }
}

/// The receivers which an operation finds one after the other, in the order in which it stores them, each with what is computed for it
/// alone. An operation which finds all of its places before it stores one, or stores one alone, has none here; so have those which move an
/// operand in a way of their own ([`crate::checks::passes_over`]).
pub fn receivers(operation: &Operation) -> Vec<(&Place, Option<&Expression>)> {
    match operation {
        Operation::Move { from: _, to } | Operation::Point { to, at: _ } => to.iter().map(|t| (t, None)).collect(),
        Operation::Compute { value: _, stores, checked: _, continues: _, unchecked: _ } => stores.iter().map(|s| (&s.to, s.with.as_ref())).collect(),
        Operation::Divide { dividend: _, divisor: _, quotient, remainder, of_stored: _, checked: _, unchecked: _ } => vec![(&quotient.to, None), (remainder, None)],
        Operation::Fill { .. }
        | Operation::String { .. }
        | Operation::Unstring { .. }
        | Operation::Tally { .. }
        | Operation::Replace { .. }
        | Operation::Convert { .. }
        | Operation::SetObject { .. }
        | Operation::SetClass { .. }
        | Operation::PointBy { .. }
        | Operation::Count { .. }
        | Operation::Accept { .. }
        | Operation::Display { .. }
        | Operation::Pause { .. }
        | Operation::Unlock { .. }
        | Operation::FreeRecordLocks
        | Operation::ForgetException
        | Operation::CheckOccurrences { .. }
        | Operation::Switch { .. }
        | Operation::Allocate { .. }
        | Operation::Free { .. }
        | Operation::Alter { .. }
        | Operation::Open { .. }
        | Operation::Close { .. }
        | Operation::DeleteFile { .. }
        | Operation::Read { .. }
        | Operation::Write { .. }
        | Operation::Print { .. }
        | Operation::PrintPage { .. }
        | Operation::Shares { .. }
        | Operation::Fail { .. }
        | Operation::SaveFrame { .. }
        | Operation::RestoreFrame { .. }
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
        | Operation::DisplayOnScreen { .. }
        | Operation::AcceptOnScreen { .. }
        | Operation::CallForScreen { .. }
        | Operation::Outside { .. }
        | Operation::Markup { .. }
        | Operation::Sql { .. } => Vec::new(),
    }
}

/// The number of the first receiver of this operation whose looks wait for its turn, with each behind it. `usize::MAX` if none does.
///
/// It waits if a receiver before it can change where it is (design/checks-of-operations.md, "Which receivers wait"): by an item which tells
/// that, or, being a pointer, by the address of its record or of one which has such an item. The pointer of a record is no item of the
/// program, so [`can_share`] does not tell the second.
pub fn first_at_turn(operation: &Operation) -> usize {
    let all = receivers(operation);
    let moves = |n: usize| {
        let (to, earlier) = (all[n].0, all[..n].iter().map(|(p, _)| *p));
        let is_at_address = |p: &Place| matches!(p.area, Area::Based(_) | Area::OuterBased(..) | Area::Address(_));
        let has_pointer = || all[..n].iter().any(|(p, _)| matches!(*p.kind, Kind::Pointer(_)) && !is_held_item(p));
        Moments::uses_any(to, Look::Place, earlier) || has_pointer() && (is_at_address(to) || tells_where(to).iter().any(is_at_address))
    };
    (1..all.len()).find(|&n| moves(n)).unwrap_or(usize::MAX)
}

/// What a look asks of a place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    /// Where it is: is it given, does it reach too far, is its subscript right.
    Place,
    /// What is in it: is it known, is it defined.
    Bytes,
}

/// The earliest moment at which that is known, in the order of time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Known {
    /// Before the statement.
    Before,
    /// After the hidden items are filled, before the first receiver.
    Filled,
    /// After the user functions of the sender are evaluated, before the first receiver.
    Evaluated,
    /// Just before this receiver of this operation is stored.
    Turn { operation: usize, receiver: usize },
}

/// Which operand of an operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Which {
    Sent,
    /// By its number, in the order in which they are stored.
    Receiver(usize),
}

/// The earliest moment at which it is known where a place is, or what is in it. `operations`: those of the statement in their order,
/// without `Shares`. `operation`: the one which uses the operand. `place`: the operand, or an item in its subscript, position or length;
/// of a sender whose bytes are held the item itself. Control can come to the operand later, or not at all (design/calls.md).
///
/// ADD, SUBTRACT, MULTIPLY, DIVIDE, COMPUTE and SET find each receiver when its turn comes, though [`wanted`] has no answer for them yet: an
/// operation of theirs finds it just before it stores it.
pub fn known(statement: &Tree, operations: &[&Operation], operation: usize, which: Which, place: &Place, look: Look) -> Known {
    let Some(of) = Statement::of(statement).filter(|s| s.is_asked() || matches!(s, Statement::Arithmetic | Statement::Set)) else { return Known::Before };
    let moments = Moments { of, uses: operations.iter().map(|o| operands(o)).collect(), by_functions: operations.iter().map(|o| changed_by_functions(o)).collect() };
    match which {
        Which::Sent => moments.of_sent(operation, place, look),
        Which::Receiver(n) => moments.of_receiver(operation, n, place, look),
    }
}

struct Moments<'a> {
    of: Statement,
    uses: Vec<Uses<'a>>,
    /// What the user functions of each operation change.
    by_functions: Vec<Vec<Place>>,
}

impl Moments<'_> {
    /// The operation which fills the hidden item that a place is in, and the name of that item.
    fn filled_by(&self, p: &Place) -> Option<(usize, &str)> {
        let is_in = |t: &&&Place| is_held_item(t) && p.item.is_none() && p.area == Area::Own && t.address <= p.address && p.address < t.address + t.size.max(1);
        self.uses.iter().enumerate().find_map(|(n, u)| u.changed.iter().find(is_in).map(|t| (n, t.name.as_str())))
    }

    /// Whether what tells where a place is, or what is in it too, is among these.
    fn uses_any<'c>(place: &Place, look: Look, mut changed: impl Iterator<Item = &'c Place>) -> bool {
        let used = match look {
            Look::Place => tells_where(place),
            Look::Bytes => of_place(place),
        };
        changed.any(|c| !is_held_item(c) && used.iter().any(|u| can_share(u, c)))
    }

    /// The moment by the place alone, where the operations before `operation` and its first `receivers` receivers have changed theirs.
    fn alone(&self, operation: usize, receivers: usize, place: &Place, look: Look) -> Known {
        let before = self.uses[..operation].iter().flat_map(|u| &u.changed);
        let own = self.uses[operation].changed.iter().take(receivers);
        if Self::uses_any(place, look, before.chain(own).copied()) {
            return Known::Turn { operation, receiver: receivers };
        }
        if Self::uses_any(place, look, self.by_functions[..=operation].iter().flatten()) {
            return Known::Evaluated;
        }
        match tells_where(place).iter().any(|u| self.filled_by(u).is_some()) {
            true => Known::Filled,
            false => Known::Before,
        }
    }

    /// The moment of all which an operation is sent. What it gets from a copy was looked at when that was taken.
    fn of_senders(&self, operation: usize) -> Known {
        let moment = |p: &Place| match self.filled_by(p) {
            Some((by, SENDER_HELD | RESULT_HELD)) if by < operation => self.of_senders(by),
            Some(_) => Known::Filled,
            None => self.alone(operation, 0, p, Look::Bytes),
        };
        self.uses[operation].sent.iter().map(moment).max().unwrap_or(Known::Before)
    }

    /// Whether a receiver is found at its turn: one of the operations before this one, or of its own first ones.
    fn is_behind_late(&self, operation: usize, receivers: usize) -> bool {
        let is_late = |o: usize, n: usize| {
            let p = self.uses[o].changed[n];
            !is_held_item(p) && matches!(self.alone(o, n, p, Look::Place), Known::Turn { .. })
        };
        (0..operation).any(|o| (0..self.uses[o].changed.len()).any(|n| is_late(o, n))) || (0..receivers).any(|n| is_late(operation, n))
    }

    fn of_sent(&self, operation: usize, place: &Place, look: Look) -> Known {
        let is_copy = |o: &&Operand| matches!(o, Operand::Item(p) if self.filled_by(p).is_some_and(|(_, name)| name == SENDER_HELD));
        // The copy is taken from it before anything is changed.
        let own = if self.uses[operation].from.iter().any(is_copy) { self.alone(0, 0, place, look) } else { self.alone(operation, 0, place, look) };
        // All operations of a MOVE are sent the same operand, which the first of them has used.
        match self.of != Statement::Move && self.is_behind_late(operation, 0) {
            true => Known::Turn { operation, receiver: 0 },
            false => own,
        }
    }

    fn of_receiver(&self, operation: usize, n: usize, place: &Place, look: Look) -> Known {
        let turn = Known::Turn { operation, receiver: n };
        let uses = &self.uses[operation];
        let is_same = |p: &Place| (p.area, p.address, p.item) == (place.area, place.address, place.item);
        // The next reading of a plain sender: that of the first one, if none of these receivers changes it.
        if matches!(uses.from[..], [Operand::Item(p)] if is_plain(p) && is_same(p)) && !uses.changed.get(n).is_some_and(|p| is_same(p)) {
            return if Self::uses_any(place, look, uses.changed.iter().take(n).copied()) { turn } else { self.of_sent(operation, place, look) };
        }
        // No look comes before that of an operand which is used earlier: the senders, then the receivers in their order.
        if self.is_behind_late(operation, n) {
            return turn;
        }
        let own = self.alone(operation, n, place, look);
        match (0..=operation).map(|o| self.of_senders(o)).max().unwrap_or(Known::Before) {
            Known::Turn { .. } => turn,
            sent @ (Known::Before | Known::Filled | Known::Evaluated) => own.max(sent),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
    use cobaltite_semantics::{analyze, Dialect, Options as Semantics, Rules as DialectRules};

    use super::*;
    use crate::{Options, Program};

    /// The first statement of this name, and the program.
    struct Lowered {
        statement: Rc<Tree>,
        program: Program,
    }

    impl Lowered {
        /// `data`: from the header of the first section on.
        fn of(dialect: Dialect, data: &str, using: &str, statement: &str, name: &str) -> Lowered {
            Lowered::of_source(dialect, "", data, using, statement, name)
        }

        /// `set`: the line before the program.
        fn of_source(dialect: Dialect, set: &str, data: &str, using: &str, statement: &str, name: &str) -> Lowered {
            let source = format!("{set}IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\n{data}\nPROCEDURE DIVISION{using}.\n{statement}\nGOBACK.\n");
            let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
            let results = parser.parse_string(&source);
            assert!(results.valid, "{:?}\n{source}", results.errors);
            let tree = results.tree.unwrap();
            let model = analyze(&tree, Semantics { rules: DialectRules::of(dialect), ..Default::default() });
            let mut programs = crate::lower::lower(&model, Options { utf8: true, coverage: false }).unwrap_or_else(|e| panic!("{e:?}\n{source}"));
            fn find(t: &Rc<Tree>, name: &str) -> Option<Rc<Tree>> {
                if t.is_node_named(name) {
                    return Some(t.clone());
                }
                t.children().iter().find_map(|c| find(c, name))
            }
            Lowered { statement: find(&tree, name).unwrap(), program: programs.remove(0) }
        }

        /// Without the checks of shared storage, as [`known`] wants them.
        fn operations(&self) -> Vec<&Operation> {
            let at = position(&self.statement);
            let own = |p: &crate::Position| (p.line, p.column) == (at.line, at.column);
            let all = self.program.blocks.iter().flat_map(|b| &b.operations);
            all.filter(|(o, p)| own(p) && !matches!(o, Operation::Shares { .. } | Operation::Fail(_))).map(|(o, _)| o).collect()
        }

        fn known(&self, operation: usize, which: Which, place: &Place, look: Look) -> Known {
            known(&self.statement, &self.operations(), operation, which, place, look)
        }

        /// The last operation, and what it is sent: the item itself, if that is a copy of its bytes.
        fn last_sent(&self) -> (usize, Place) {
            let all = self.operations();
            let Some(Operation::Move { from: Operand::Item(p), .. }) = all.last().copied() else { panic!("{all:?}") };
            let item = all.iter().find_map(|o| crate::held::copied(o, SENDER_HELD)).map(|(item, _)| item);
            (all.len() - 1, item.unwrap_or(p).clone())
        }

        /// Where the receiver of this name is: operation and number.
        fn receiver(&self, name: &str) -> (usize, usize, Place) {
            let all = self.operations();
            let found = all.iter().enumerate().find_map(|(o, x)| operands(x).changed.iter().position(|p| p.name.starts_with(name)).map(|n| (o, n, operands(x).changed[n].clone())));
            found.unwrap_or_else(|| panic!("{name}: {all:?}"))
        }
    }

    const TABLE: &str = "WORKING-STORAGE SECTION.\n01 I PIC 9 VALUE 2.\n01 G. 02 G1 PIC X.\n01 A PIC 9.\n01 B PIC 9.\n01 W PIC X(3) VALUE \"2,7\".\nLINKAGE SECTION.\n01 T. 02 C PIC 9 OCCURS 5. 02 D PIC 9 OCCURS 5.\n01 J PIC 9.\n01 M PIC 9.";

    fn table(statement: &str, name: &str) -> Lowered {
        Lowered::of(Dialect::MicroFocus, TABLE, " USING T J M", statement, name)
    }

    /// WHN-125: each name which `lower_statement_itself` has is in `Statement::of`, and another one is an internal error.
    #[test]
    fn each_statement_has_an_answer() {
        let source = include_str!("statements.rs");
        let (_, text) = source.split_once("fn lower_statement_itself(").unwrap();
        let text = text.split("\n    }\n").next().unwrap();
        let names: Vec<&str> = text.split('"').filter(|w| w.ends_with("Statement") && w.chars().all(char::is_alphanumeric)).collect();
        assert!(names.len() > 60, "{names:?}");
        for name in names {
            assert!(Statement::named(name, false).is_some(), "{name}");
        }
        assert_eq!(Statement::named("otherStatement", false), None);
        assert_eq!(no_answer(Some("otherStatement")), "internal error: it is not told when otherStatement finds its operands");
    }

    /// WHN-123: without an operand which a receiver changes, a MOVE has its operations, one for each kind of receivers, and keeps nothing
    /// (HRLHLHPDFA02). T is a parameter, which no operation has changed when A is sent the second time. One which is changed before that
    /// can be A for `can_share`, and is no case of this row.
    #[test]
    fn nothing_is_kept_without_a_dependency_hrlhlhpdfa02() {
        for statement in ["MOVE A TO I B G", "MOVE A TO I B T"] {
            let l = table(statement, "moveStatement");
            let receivers: Vec<usize> = l.operations().iter().map(|o| operands(o).changed.len()).collect();
            assert_eq!(receivers, [2, 1], "{statement}: {:?}", l.operations());
            assert!(l.operations().iter().all(|o| !operands(o).changed.iter().any(|p| is_held_item(p))), "{statement}");
        }
    }

    /// WHN-124: an operation which finds a sender again after an earlier one has changed it (HRLHLHPDFA02). No statement is lowered to
    /// these two, which are of two statements.
    #[test]
    fn what_is_found_again_is_an_internal_error_hrlhlhpdfa02() {
        let (first, second) = (table("MOVE C(I) TO I", "moveStatement"), table("MOVE C(I) TO G", "moveStatement"));
        let noted = |l: &Lowered| l.operations().iter().map(|o| Noted::of(o, usize::MAX)).collect::<Vec<_>>();
        let (first, second, rules) = (noted(&first), noted(&second), &first.program.rules);
        let both: Vec<Noted> = first.into_iter().chain(second).collect();
        let text = found_again(Statement::Move, &both, rules).unwrap();
        assert!(text.starts_with("internal error: ") && text.contains("is found again after this statement changed it") && text.contains("HRLHLHPDFA02"), "{text}");
        assert_eq!(found_again(Statement::Move, &both[1..], rules), None);
        // A statement without an answer is passed over.
        assert_eq!(found_again(Statement::Set, &both, rules), None);
        // The groups of CORRESPONDING, whose subscripts are found once.
        let text = group_found_again(Statement::MoveCorresponding, &both, &[0], false, rules).unwrap();
        assert!(text.contains("pp. 67 and 787"), "{text}");
        assert_eq!(group_found_again(Statement::MoveCorresponding, &both, &[0, 1], true, rules), None);
    }

    /// WHN-148: an implied MOVE has one receiver.
    #[test]
    fn an_implied_move_has_one_receiver() {
        let l = table("MOVE A TO B", "moveStatement");
        let turn = |statement| Turn { statement: Some(statement), operations: Vec::new(), groups: Vec::new(), found: Found::default(), added: 0 };
        for statement in [Statement::Into, Statement::From, Statement::Others] {
            assert!(has_one_receiver(Some(&turn(statement)), 1, &l.statement).is_ok());
            let e = has_one_receiver(Some(&turn(statement)), 2, &l.statement).unwrap_err();
            assert!(e.text.starts_with("internal error: an implied MOVE with several receivers"), "{}", e.text);
        }
        assert!(has_one_receiver(Some(&turn(Statement::Move)), 2, &l.statement).is_ok());
    }

    /// WHN-150 to 153, 160 and 161: the place of a receiver whose subscript an earlier one changes is known at its turn.
    #[test]
    fn a_receiver_is_known_at_its_turn_hrlhlhpdfa02() {
        let l = table("MOVE 4 TO I C(I)", "moveStatement");
        let (operation, receiver, place) = l.receiver("C");
        assert_eq!((operation, receiver), (0, 1));
        assert_eq!(l.known(0, Which::Receiver(1), &place, Look::Place), Known::Turn { operation: 0, receiver: 1 });
        let (_, _, i) = l.receiver("I");
        assert_eq!(l.known(0, Which::Receiver(0), &i, Look::Place), Known::Before);
    }

    /// WHN-270 to 273: ADD, SUBTRACT, MULTIPLY, DIVIDE and COMPUTE have no answer in [`wanted`], but a receiver whose subscript an earlier one
    /// changes is known at its turn, with REMAINDER as the second one, and with CHECKDIV"ACOS" in both branches (HRCDRHCDIR1U).
    #[test]
    fn a_receiver_of_arithmetic_is_known_at_its_turn() {
        for (statement, name) in [
            ("ADD 1 TO I C(I)", "addStatement"),
            ("SUBTRACT 1 FROM I C(I)", "subtractStatement"),
            ("MULTIPLY 2 BY I C(I)", "multiplyStatement"),
            ("DIVIDE 2 INTO I C(I)", "divideStatement"),
            ("DIVIDE 7 BY 2 GIVING I REMAINDER C(I)", "divideStatement"),
            ("COMPUTE I C(I) = 5", "computeStatement"),
        ] {
            let l = table(statement, name);
            let (operation, receiver, c) = l.receiver("C");
            assert_eq!(receiver, 1, "{statement}");
            for look in [Look::Place, Look::Bytes] {
                assert_eq!(l.known(operation, Which::Receiver(1), &c, look), Known::Turn { operation, receiver: 1 }, "{statement}, {look:?}");
            }
            let (_, first, i) = l.receiver("I");
            assert_eq!(l.known(operation, Which::Receiver(first), &i, Look::Place), Known::Before, "{statement}");
            // Nothing of the statement tells where this one is.
            let l = table(&statement.replace("C(I)", "D(5)"), name);
            let (operation, receiver, d) = l.receiver("D");
            assert_eq!(l.known(operation, Which::Receiver(receiver), &d, Look::Place), Known::Before, "{statement}");
        }
        let l = Lowered::of_source(Dialect::MicroFocus, "$SET CHECKDIV\"ACOS\"\n", TABLE, " USING T J M", "DIVIDE 7 BY A GIVING I REMAINDER C(I)", "divideStatement");
        let all = l.operations();
        let branches: Vec<(usize, usize, &Place)> =
            all.iter().enumerate().flat_map(|(o, x)| operands(x).changed.into_iter().enumerate().filter(|(_, p)| p.name.starts_with('C')).map(move |(n, p)| (o, n, p))).collect();
        assert_eq!(branches.len(), 2, "{all:?}");
        for (operation, receiver, c) in branches {
            assert_eq!(l.known(operation, Which::Receiver(receiver), c, Look::Place), Known::Turn { operation, receiver });
        }
    }

    /// A pair which waits because of an earlier receiver of its own operation is asked at the turn of a receiver which waits, so the look at the
    /// bytes stands before it (design/checks-of-operations.md, "Which receivers wait").
    #[test]
    fn a_pair_does_not_wait_longer_than_the_looks_hrlhlhpdfa02() {
        let mut waiting = 0;
        for (statement, name) in [
            ("MOVE C(5) TO I C(I)", "moveStatement"),
            ("ADD C(5) TO I C(I)", "addStatement"),
            ("SUBTRACT C(5) FROM I C(I)", "subtractStatement"),
            ("MULTIPLY C(5) BY I C(I)", "multiplyStatement"),
            ("DIVIDE C(5) INTO I C(I)", "divideStatement"),
            ("DIVIDE C(5) BY 2 GIVING I REMAINDER C(I)", "divideStatement"),
            ("COMPUTE I C(I) = C(5)", "computeStatement"),
        ] {
            for dialect in [Dialect::MicroFocus, Dialect::Ibm] {
                let l = Lowered::of(dialect, TABLE, " USING T J M", statement, name);
                assert!(l.operations().iter().any(|o| first_at_turn(o) == 1), "{dialect:?}, {statement}: the second receiver does not wait");
                let mut late: Vec<usize> = Vec::new();
                for (o, _) in l.program.blocks.iter().flat_map(|b| &b.operations) {
                    if let Operation::Shares { pairs, .. } = o {
                        late.extend(pairs.iter().filter_map(|p| p.late).map(|l| l.second));
                        continue;
                    }
                    let own = Moments { of: Statement::Move, uses: vec![operands(o)], by_functions: vec![Vec::new()] };
                    for n in late.drain(..) {
                        if matches!(own.alone(0, n, receivers(o)[n].0, Look::Place), Known::Turn { .. }) {
                            assert!(n >= first_at_turn(o), "{dialect:?}, {statement}");
                            waiting += 1;
                        }
                    }
                }
            }
        }
        assert!(waiting > 0, "no pair waits");
    }

    /// CHK-047, 049, 067, 118, 123 and 130: the receiver from which on each one waits, by a subscript, a part, a count and the address of a record.
    #[test]
    fn the_first_receiver_with_a_turn_hrlhlhdpf60ru032_hrlhlhpdfc03() {
        let first = |statement: &str, name: &str| {
            let data = "WORKING-STORAGE SECTION.\n01 K PIC 99.\n01 J PIC 9.\n01 W PIC X(9).\n01 T. 02 E PIC 9 OCCURS 9.\n01 V. 02 VE PIC X OCCURS 1 TO 3 DEPENDING ON K.\n\
                01 PT POINTER.\n01 PS. 02 PE POINTER OCCURS 3.\nLINKAGE SECTION.\n01 LT. 02 TN PIC 9 OCCURS 9.\n01 LU. 02 UN PIC 9.";
            let l = Lowered::of(Dialect::MicroFocus, data, "", statement, name);
            l.operations().into_iter().map(first_at_turn).filter(|n| *n != usize::MAX).collect::<Vec<usize>>()
        };
        let none: [usize; 0] = [];
        assert_eq!(first("ADD 1 TO K E(K)", "addStatement"), [1]);
        // Each one behind it too.
        assert_eq!(first("ADD 1 TO J K E(K) J", "addStatement"), [2]);
        assert_eq!(first("ADD 1 TO J K E(1)", "addStatement"), none);
        assert_eq!(first("COMPUTE K E(E(K)) = 2", "computeStatement"), [1]);
        assert_eq!(first("DIVIDE 5 BY 2 GIVING K REMAINDER E(K)", "divideStatement"), [1]);
        assert_eq!(first("MOVE 2 TO K W(K:1)", "moveStatement"), [1]);
        assert_eq!(first("MOVE 2 TO K V", "moveStatement"), [1]);
        assert_eq!(first("MOVE 2 TO E(1) E(E(1))", "moveStatement"), [1]);
        assert_eq!(first("SET ADDRESS OF LT PE(TN(1)) TO PT", "setStatement"), [1]);
        // A pointer was changed, and that can be the address of any record.
        assert_eq!(first("SET PT ADDRESS OF LU PE(TN(1)) TO NULL\nSET ADDRESS OF LT TO NULL", "setStatement"), [2]);
        assert_eq!(first("SET PT PE(1) PE(K) TO NULL", "setStatement"), none);
        // One operation for each item, and one which finds all of its operands once.
        assert_eq!(first("SET K E(K) UP BY 1", "setStatement"), none);
        assert_eq!(first("STRING 'a' DELIMITED BY SIZE INTO W POINTER K", "stringStatement"), none);
    }

    /// WHN-274 and 275: the second pair of CORRESPONDING, whose subscript the first one changes: GnuCOBOL finds it again (cobc 3.2, measured), and the
    /// others hold it (WHN-023). Where the first pair can change what the second one sends, as a parameter can be that, no look at the
    /// receiver comes before that at its turn.
    #[test]
    fn a_pair_of_corresponding_is_known_at_its_turn_or_when_filled() {
        let own = "WORKING-STORAGE SECTION.\n01 A. 02 X PIC 9. 02 Y PIC 9.\n01 T. 02 HE OCCURS 4. 03 X PIC 9. 03 Y PIC 9.";
        let given = own.replace("01 T.", "LINKAGE SECTION.\n01 T.");
        for (data, using) in [(own, ""), (&given[..], " USING T")] {
            for dialect in [Dialect::GnuCobol, Dialect::MicroFocus, Dialect::Ibm] {
                let l = Lowered::of(dialect, data, using, "ADD CORRESPONDING A TO HE(X OF HE(1))", "addStatement");
                let (operation, receiver, y) = l.receiver("Y");
                let is_held = l.operations().iter().any(|o| operands(o).changed.iter().any(|p| is_held_item(p)));
                assert_eq!(is_held, dialect != Dialect::GnuCobol, "{dialect:?}");
                let expected = if is_held && using.is_empty() { Known::Filled } else { Known::Turn { operation, receiver } };
                assert_eq!(l.known(operation, Which::Receiver(receiver), &y, Look::Place), expected, "{dialect:?}{using}");
                let (operation, receiver, x) = l.receiver("X");
                let expected = if is_held { Known::Filled } else { Known::Before };
                assert_eq!(l.known(operation, Which::Receiver(receiver), &x, Look::Place), expected, "{dialect:?}{using}");
            }
        }
    }

    /// WHN-276 and 277: the same for the group which is sent, whose subscript the first pair changes.
    #[test]
    fn what_a_pair_of_corresponding_sends_is_known_at_its_turn_or_when_filled() {
        let data = "WORKING-STORAGE SECTION.\n01 GA. 02 X PIC 9. 02 Y PIC 9.\nLINKAGE SECTION.\n01 T. 02 HE OCCURS 4. 03 X PIC 9. 03 Y PIC 9.";
        for (statement, name) in [("ADD CORRESPONDING HE(X OF GA) TO GA", "addStatement"), ("MOVE CORRESPONDING HE(X OF GA) TO GA", "moveStatement")] {
            for dialect in [Dialect::GnuCobol, Dialect::MicroFocus, Dialect::Ibm] {
                let l = Lowered::of(dialect, data, " USING T", statement, name);
                let (operation, receiver, _) = l.receiver("Y");
                assert_eq!(receiver, 0);
                // A test: any other operation is its failure.
                #[allow(clippy::wildcard_enum_match_arm)]
                let sent = match l.operations()[operation] {
                    Operation::Move { from: Operand::Item(p), .. } => p.clone(),
                    Operation::Compute { value: Expression::Item(p), .. } => p.clone(),
                    other => panic!("{other:?}"),
                };
                let expected = if dialect == Dialect::GnuCobol { Known::Turn { operation, receiver } } else { Known::Filled };
                assert_eq!(l.known(operation, Which::Sent, &sent, Look::Place), expected, "{dialect:?}, {statement}");
            }
        }
    }

    /// WHN-278: SET has one operation for each item, and what it reads and changes there is known when that begins.
    #[test]
    fn an_item_of_set_is_known_at_its_turn() {
        for statement in ["SET I C(I) DOWN BY 1", "SET I C(I) TO A"] {
            let l = table(statement, "setStatement");
            let (operation, receiver, c) = l.receiver("C");
            assert_eq!((operation, receiver), (1, 0), "{statement}");
            for look in [Look::Place, Look::Bytes] {
                assert_eq!(l.known(operation, Which::Receiver(0), &c, look), Known::Turn { operation, receiver: 0 }, "{statement}, {look:?}");
                assert_eq!(l.known(operation, Which::Sent, &c, look), Known::Turn { operation, receiver: 0 }, "{statement}, {look:?}");
            }
            let (_, _, i) = l.receiver("I");
            assert_eq!(l.known(0, Which::Receiver(0), &i, Look::Place), Known::Before, "{statement}");
        }
    }

    /// WHN-154 to 159: what is sent, whose subscript is held, is known when that has its value.
    #[test]
    fn a_held_subscript_is_known_when_it_is_filled_hrlhlhpdfa02() {
        let l = table("MOVE C(I) TO I G", "moveStatement");
        let (last, c) = l.last_sent();
        for look in [Look::Place, Look::Bytes] {
            assert_eq!(l.known(last, Which::Sent, &c, look), Known::Filled, "{look:?}");
        }
        assert!(l.operations().iter().any(|o| matches!(operands(o).changed[..], [p] if p.name == crate::held::NUMBER_HELD)));
    }

    /// WHN-162: UNSTRING evaluates the subscript of its second receiver once, before the first gets its value (HRLHLHPDFC0B).
    #[test]
    fn a_receiver_of_unstring_is_known_when_its_subscript_is_filled_hrlhlhpdfc0b() {
        let l = table("UNSTRING W DELIMITED BY \",\" INTO I C(I)", "unstringStatement");
        let (operation, receiver, place) = l.receiver("C");
        assert_eq!(l.known(operation, Which::Receiver(receiver), &place, Look::Place), Known::Filled);
    }

    /// WHN-169 and 170: no look comes before that of an operand which is used earlier.
    #[test]
    fn looks_keep_the_order_of_the_operands_hrlhlhpdfa02() {
        let l = table("MOVE C(I) TO I G D(5)", "moveStatement");
        let (operation, receiver, d) = l.receiver("D");
        assert_eq!(l.known(operation, Which::Receiver(receiver), &d, Look::Place), Known::Filled);
        let l = table("MOVE 7 TO I C(I) D(5)", "moveStatement");
        let (operation, receiver, d) = l.receiver("D");
        assert_eq!((operation, receiver), (0, 2));
        assert_eq!(l.known(0, Which::Receiver(2), &d, Look::Place), Known::Turn { operation: 0, receiver: 2 });
    }

    /// WHN-174: J and M are parameters, which could be one item, so J is held, and the sender is known when that is filled.
    #[test]
    fn parameters_which_could_be_one_item_hrlhlhpdfa02() {
        let l = table("MOVE C(J) TO M G", "moveStatement");
        let (last, c) = l.last_sent();
        assert_eq!(l.known(last, Which::Sent, &c, Look::Place), Known::Filled);
        let (operation, receiver, g) = l.receiver("G");
        assert_eq!(l.known(operation, Which::Receiver(receiver), &g, Look::Place), Known::Filled);
    }

    /// WHN-175: GnuCOBOL reads a plain sender again for each receiver, here with the length which the first one has changed (cobc 3.2, measured).
    #[test]
    fn a_plain_sender_of_gnucobol_is_known_at_the_turn_of_each_receiver() {
        let data = "WORKING-STORAGE SECTION.\n01 M PIC 9 VALUE 2.\n01 X PIC X(5).\nLINKAGE SECTION.\n01 G. 02 G1 PIC X OCCURS 1 TO 5 DEPENDING ON M.";
        let l = Lowered::of(Dialect::GnuCobol, data, " USING G", "MOVE G TO M X", "moveStatement");
        let (operation, receiver, _) = l.receiver("X");
        let Operation::Move { from: Operand::Item(g), .. } = l.operations()[operation] else { panic!("{:?}", l.operations()) };
        let which = if receiver == 0 { Which::Sent } else { Which::Receiver(receiver) };
        assert_eq!(l.known(operation, which, g, Look::Place), Known::Turn { operation, receiver });
        assert_eq!(l.known(0, Which::Sent, g, Look::Place), Known::Before);
    }

    /// The items of the rows of INITIALIZE. LC, LK and LG are parameters.
    const RESETS: &str = "WORKING-STORAGE SECTION.\n01 G VALUE \"123456\". 02 GE OCCURS 3. 03 A PIC 9. 03 B PIC 9.\n01 R REDEFINES G. 02 I PIC 9.\n01 T. 02 C PIC 9 OCCURS 5. 02 CX PIC X OCCURS 5.\n01 K PIC 9.\n01 J PIC 9.\n01 V PIC 9.\nLINKAGE SECTION.\n01 LG. 02 LA PIC 9. 02 LB PIC 9.\n01 LK PIC 9.";

    fn resets(dialect: Dialect, statement: &str) -> Lowered {
        Lowered::of(dialect, RESETS, " USING LG LK", statement, "initializeStatement")
    }

    fn keeps(l: &Lowered) -> usize {
        l.operations().iter().filter(|o| operands(o).changed.iter().any(|p| is_held_item(p))).count()
    }

    /// INITIALIZE finds its operands once by ANSI X3.23-1985, IV-18 and VI-93; Enterprise COBOL 6.4 Language Reference, pp. 67 and 352; HRLHLHPDF90B.
    /// For GnuCOBOL there is no answer yet (WHN-242).
    #[test]
    fn initialize_has_an_answer_but_for_gnucobol_hrlhlhpdf90b() {
        for (dialect, expected) in [(Dialect::MicroFocus, When::Once), (Dialect::Ibm, When::Once), (Dialect::Iso1985, When::Once), (Dialect::Rm, When::Once), (Dialect::GnuCobol, When::Unasked)] {
            let l = resets(dialect, "INITIALIZE K C(K)");
            for role in [Role::Sent { is_plain: false }, Role::Sent { is_plain: true }, Role::Received] {
                let (when, page) = wanted(Statement::Initialize, role, &l.program.rules);
                assert_eq!(when, expected, "{dialect:?}, {role:?}");
                assert_eq!(page.contains("HRLHLHPDF90B"), expected == When::Once, "{dialect:?}: {page}");
            }
            // K is held for C(K), and nothing else is.
            assert_eq!((l.operations().len(), keeps(&l)), if expected == When::Once { (3, 1) } else { (2, 0) }, "{dialect:?}: {:?}", l.operations());
        }
    }

    /// WHN-203, 212, 213, 243, 250 and 251: where no step before the last use changes a subscript, or no step uses it, an INITIALIZE has one
    /// operation for each item or group which it sets, and keeps nothing (HRLHLHPDF90B).
    #[test]
    fn initialize_keeps_nothing_which_is_not_needed_hrlhlhpdf90b() {
        for (statement, expected) in [
            ("INITIALIZE GE(I)", 1),
            ("INITIALIZE GE(I) REPLACING NUMERIC BY 2", 1),
            ("INITIALIZE C(K) K REPLACING NUMERIC BY V", 2),
            ("INITIALIZE GE(J) REPLACING NUMERIC BY V", 2),
            ("INITIALIZE GE(J) REPLACING NUMERIC BY C(J)", 2),
            ("INITIALIZE G REPLACING NUMERIC BY 0 ALPHANUMERIC BY CX(I)", 6),
            ("INITIALIZE K CX(K) REPLACING NUMERIC BY 3", 1),
            ("INITIALIZE LG REPLACING NUMERIC BY 7 ALPHANUMERIC BY CX(LK)", 2),
        ] {
            for dialect in [Dialect::MicroFocus, Dialect::Ibm, Dialect::GnuCobol] {
                let l = resets(dialect, statement);
                assert_eq!((l.operations().len(), keeps(&l)), (expected, 0), "{dialect:?}, {statement}: {:?}", l.operations());
            }
        }
    }

    /// WHN-200, 204, 215, 216 and 232: each subscript is held once, for all steps which use it, before the first of them.
    #[test]
    fn initialize_holds_each_subscript_once_hrlhlhpdf90b() {
        for (statement, held, others) in [
            ("INITIALIZE GE(I) REPLACING NUMERIC BY V", 1, 2),
            ("INITIALIZE GE(1) REPLACING NUMERIC BY C(I)", 1, 2),
            ("INITIALIZE GE(I) REPLACING NUMERIC BY C(I)", 1, 2),
            ("INITIALIZE K C(K) C(K) REPLACING NUMERIC BY C(K)", 1, 3),
            ("INITIALIZE K J C(K) C(J)", 2, 4),
            ("INITIALIZE K C(K + 1) C(K)", 2, 3),
            ("INITIALIZE LG C(LK) REPLACING NUMERIC BY V", 1, 3),
        ] {
            let l = resets(Dialect::MicroFocus, statement);
            let all = l.operations();
            assert_eq!((keeps(&l), all.len()), (held, held + others), "{statement}: {all:?}");
            assert!(all[..held].iter().all(|o| matches!(operands(o).changed[..], [p] if is_held_item(p))), "{statement}: {all:?}");
        }
    }

    /// WHN-259 to 261: one operation with several receivers finds each at its turn, so the check of the finished list counts the receivers before
    /// the last one which uses a subscript. No program gets the error, as those are held (HRLHLHPDF90B).
    #[test]
    fn what_initialize_finds_again_is_an_internal_error_hrlhlhpdf90b() {
        let l = resets(Dialect::MicroFocus, "INITIALIZE C(K) K");
        let ((_, _, c), (_, _, k)) = (l.receiver("C"), l.receiver("K"));
        let rules = &l.program.rules;
        let told = |all: &[Operation]| {
            let mut found = Found::default();
            all.iter().for_each(|o| note_found(&mut found, o, usize::MAX));
            item_found_again(&found, rules)
        };
        let point = |to: &[&Place], at| Operation::Point { to: to.iter().map(|p| (*p).clone()).collect(), at };
        let object = |to: &Place, from: Option<&Place>| Operation::SetObject { to: to.clone(), from: from.cloned(), class: None, returned: false };
        let bits = |to: &[&Place]| Operation::Move { from: Operand::Figurative(cobaltite_runtime::Figurative::Zero), to: to.iter().map(|p| (*p).clone()).collect() };
        for wrong in [
            vec![point(&[&k, &c], Address::Null)],
            vec![bits(&[&k, &c])],
            vec![point(&[&k], Address::Null), point(&[&k], Address::In(c.clone()))],
            vec![point(&[&k], Address::Null), point(&[&k], Address::Of(c.clone()))],
            vec![object(&k, None), object(&c, None)],
            vec![object(&k, None), object(&k, Some(&c))],
        ] {
            let text = told(&wrong).unwrap_or_else(|| panic!("{wrong:?}"));
            assert!(text.starts_with("internal error: K is found again") && text.contains("HRLHLHPDF90B"), "{text}");
        }
        for right in [vec![point(&[&c, &k], Address::Null)], vec![bits(&[&c, &k])], vec![object(&k, Some(&c))], vec![object(&c, None), object(&k, None)]] {
            assert_eq!(told(&right), None, "{right:?}");
        }
        // The contents are not compared: C(1) is sent after it was changed (WHN-214).
        let l = resets(Dialect::Iso1985, "INITIALIZE GE(2) REPLACING NUMERIC BY A(2)");
        assert_eq!((l.operations().len(), keeps(&l)), (2, 0));
    }
}
