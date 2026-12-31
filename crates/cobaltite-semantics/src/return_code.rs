//! The special register RETURN-CODE in the data flow of the graph. It is no data item of the source, so the model has none, and
//! what runs and checks a program does not see this: [`add_return_code`] gives the model of a graph an item for it.
//!
//! - A CALL gives the register of the calling program what the called one leaves in its own: HRLHLHPDF804 of Micro Focus; the
//!   Language Reference of IBM, "RETURN-CODE special register"; the Language Reference of RM/COBOL 12, p. 21; that of
//!   NetCOBOL V11.1, 2.3.12; 3021-3-602-50 of Hitachi, 17.1; cobc 3.2, measured.
//! - With RETURNING or GIVING it does not where the item is what the program gives back (Micro Focus, IBM, ILE, Fujitsu, Hitachi, the
//!   standard from 2002 on); but it does in RM/COBOL, where GIVING has one more argument (p. 283), and where no page puts the item in
//!   its place (GnuCOBOL, measured with cobc 3.2; ACUCOBOL-GT, p. 6-116 of its Reference Manual 8.1.3; NonStop COBOL and the standard
//!   of 1985).
//! - The programs in a program have the register of that one: IBM (Enterprise COBOL 6.4 Language Reference, p. 24), and measured with
//!   cobc 3.2. For Micro Focus each program has its own, which is zero when "that program is first entered" (HRLHLHCLANU020); the
//!   methods of a class are taken as having that of the class, and it is told that no page says so.
//! - After EXEC SQL "the content of the RETURN-CODE special register might not be valid" (Enterprise COBOL 6.4 Programming Guide, p. 509).
//! - GOBACK, EXIT PROGRAM and STOP RUN without a value of their own read it. STOP RUN reads it also with RETURNING or GIVING in the
//!   header: it ends the run, so no caller gets an item.
//!
//! The item is there only where the program or one which shares the register names it. What goes through a program which does not is
//! told by [`ReturnCode::calls`] and [`ReturnCode::handed_on`], so that a reader can follow it from program to program.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use cobaltite_core::data::Access;
use cobaltite_core::trees::Tree;
use cobaltite_rules::libraries::{self, Library};
use cobaltite_rules::{ByValue, Surroundings};

use crate::calls::Local;
use crate::flow::{StepId, StepKind};
use crate::syntax::*;
use crate::uses::{access, counters, path, Use};
use crate::*;

/// What a graph has of the register.
#[derive(Clone, Debug, Default)]
pub struct ReturnCode {
    /// The item which stands for it, the last one of the program which has the register: the outermost one, or [MF] each.
    pub item: Option<ItemId>,
    /// The statements of the program of which it is not known whether, or to what, they set it, also where nothing names it.
    pub untold: Vec<Rc<Tree>>,
    /// Each CALL which can set the register of its program, named there or not.
    pub calls: Vec<Rc<Tree>>,
    /// [MF] The register is that of the methods of the class too, which no page tells: it is taken so, as there would be an edge
    /// missing otherwise.
    pub is_shared_untold: bool,
    /// For a program which has the register: it can give its caller, or the run, a value of the register which a CALL or a statement
    /// put there, and no statement of the graph reads that.
    pub handed_on: bool,
}

/// What a CALL does with the register of its program.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Sets {
    Always,
    /// It can leave it as it is.
    Maybe,
    /// The same, and nothing in the source or the manuals tells which.
    Untold,
    Never,
}

/// The functions of SQLLIB, which leave something unpredictable in RETURN-CODE (Pro*COBOL Programmer's Guide 10.2, A-2).
pub(crate) const SQLLIB: [&str; 7] = ["SQLADR", "SQLROWIDGET", "SQLPRC", "SQLPR2", "SQLNUL", "SQLGLM", "SQLGLS"];

/// The calls of DL/I and of IBM MQ, whose status is in the PCB, the AIB or a parameter (IMS 10 Application Programming Guide,
/// SC18-9698-01, pp. 45-48; IBM MQ 9.4 Developing Applications Reference, p. 201): what is then in RETURN-CODE is not told.
const SERVICES: [&str; 28] = [
    "CBLTDLI", "AIBTDLI", "MQBACK", "MQBEGIN", "MQBUFMH", "MQCB", "MQCLOSE", "MQCMIT", "MQCONN", "MQCONNX", "MQCRTMH", "MQCTL", "MQDISC", "MQDLTMH",
    "MQDLTMP", "MQGET", "MQINQ", "MQINQMP", "MQMHBUF", "MQOPEN", "MQPUT", "MQPUT1", "MQSET", "MQSETMP", "MQSTAT", "MQSUB", "MQSUBRQ", "CEETDLI",
];

/// Gives each program which has a RETURN-CODE an item for it, with its uses, if it or a program which shares it names the register,
/// and each program what its CALLs do with it. Only for a graph.
pub fn add_return_code(model: &mut Model) {
    // The program whose register a program has: the outermost one, or itself.
    let has_own = |id: ProgramId| {
        let mut outwards = std::iter::successors(Some(id), |&i| model.programs[i].parent).map(|i| &model.programs[i]);
        let is_micro_focus = model.programs[id].settings.rules.run.surroundings == Some(Surroundings::MicroFocus);
        is_micro_focus && outwards.all(is_program)
    };
    let owners: Vec<ProgramId> = (0..model.programs.len())
        .map(|id| std::iter::successors(Some(id), |&i| model.programs[i].parent.filter(|_| !has_own(i))).last().expect("it has itself"))
        .collect();
    // The programs in one of Micro Focus do not see its register, the methods of a class do.
    let is_alone: Vec<bool> = (0..model.programs.len()).map(has_own).collect();
    let owner_of = |id: ProgramId| owners[id];
    let named: HashSet<ProgramId> = (0..model.programs.len()).filter(|&id| names(&model.programs[id]).next().is_some()).map(owner_of).collect();
    let of_sql: Vec<Vec<Rc<Tree>>> = model.programs.iter().map(sql_of).collect();
    if named.is_empty() && model.programs.iter().all(|p| p.calls.is_empty()) && of_sql.iter().all(|s| s.is_empty()) {
        return;
    }
    let calls = calls::within(model);
    let mut found: HashMap<ProgramId, Vec<Use>> = HashMap::new();
    let mut of_calls: Vec<Vec<(Rc<Tree>, Sets)>> = vec![Vec::new(); model.programs.len()];
    // By the program which has the register: whether something from outside, or a statement, gives the register a value, and whether a statement
    // which ends the program or the run takes it.
    let mut gets: HashSet<ProgramId> = HashSet::new();
    let mut ends: HashSet<ProgramId> = HashSet::new();
    let mut shared_untold: HashSet<ProgramId> = HashSet::new();
    for id in 0..model.programs.len() {
        let owner = owner_of(id);
        let item = model.programs[owner].items.len();
        let shares = |c: &Local| c.to.iter().any(|&(p, _)| owner_of(p) == owner);
        let p = &model.programs[id];
        of_calls[id] = calls_of(model, id, &calls[id], &shares);
        let is_from_outside = |statement: &Rc<Tree>| !calls[id].iter().any(|c| is_at(p, c, statement) && shares(c));
        if !of_sql[id].is_empty() || of_calls[id].iter().any(|(statement, _)| is_from_outside(statement)) {
            gets.insert(owner);
        }
        // What ends a contained program gives the value to the program around it, which has the same register.
        let gives_item = gives_item(p);
        let is_end = |kind: &Rc<Tree>| ends_with_it(kind, gives_item) && (id == owner || kind.is_node_named("stopStatement"));
        if p.flow.steps.iter().any(|s| matches!(&s.kind, StepKind::Statement(n) if n.children().iter().any(|c| c.is_node() && is_end(c)))) {
            ends.insert(owner);
        }
        // A contained program has its own, so this is a part of a class.
        let is_micro_focus = p.settings.rules.run.surroundings == Some(Surroundings::MicroFocus);
        if is_micro_focus && id != owner && (names(p).next().is_some() || !of_calls[id].is_empty()) {
            shared_untold.insert(owner);
        }
        if named.contains(&owner) {
            let uses = uses_of(model, id, item, &of_calls[id], &of_sql[id]);
            if uses.iter().any(|u| matches!(u.access, Access::Write | Access::Update | Access::ReadWrite)) {
                gets.insert(owner);
            }
            found.entry(owner).or_default().extend(uses);
        }
    }
    let handed_on: Vec<bool> = (0..model.programs.len())
        .map(|id| {
            let p = &model.programs[id];
            owners[id] == id && gets.contains(&id) && (!named.contains(&id) && ends.contains(&id) || !gives_item(p) && falls_off_its_end(p))
        })
        .collect();
    for (((p, calls), sql), handed_on) in model.programs.iter_mut().zip(of_calls).zip(of_sql).zip(handed_on) {
        p.return_code.handed_on = handed_on;
        for (statement, sets) in calls {
            if sets == Sets::Untold {
                p.return_code.untold.push(statement.clone());
            }
            p.return_code.calls.push(statement);
        }
        p.return_code.untold.extend(sql);
    }
    for (owner, uses) in found {
        let p = &mut model.programs[owner];
        p.return_code.item = Some(p.items.len());
        p.return_code.is_shared_untold = shared_untold.contains(&owner);
        p.items.push(DataItem { global: !is_alone[owner], ..register(&p.node, "RETURN-CODE") });
        p.uses.extend(uses);
    }
}

/// Whether it is a program, and no class, nor something in one.
fn is_program(p: &Program) -> bool {
    let is_of_class = matches!(p.node.name(), Some("methodDefinition" | "factoryDefinition" | "classObjectDefinition" | "instanceDefinition" | crate::class_body::INITIALIZATION));
    !is_of_class && !p.is_object && !p.node.has_child("classDefinition")
}

/// The places where a program names the register, and no item of its own with that name. PROGRAM-STATUS of NetCOBOL is the same
/// register (V11.1 Language Reference, 2.3.12, p. 67).
fn names(p: &Program) -> impl Iterator<Item = &Rc<Tree>> {
    let is_register = |r: &&Reference| r.outcome == Outcome::BuiltIn && matches!(r.name.as_str(), "RETURN-CODE" | "PROGRAM-STATUS");
    p.references.iter().filter(is_register).map(|r| &r.node)
}

/// Whether a CALL is this statement.
fn is_at(p: &Program, call: &Local, statement: &Rc<Tree>) -> bool {
    matches!(&p.flow.steps[call.step].kind, StepKind::Statement(n) if Rc::ptr_eq(n, statement))
}

/// A program with RETURNING or GIVING in its header gives back that item, and not the register, only in the dialects where the item is
/// what the program gives back: Micro Focus (one storage, HRLHLHPDF602) and IBM, ILE, Fujitsu, Hitachi and the standard from 2002 on
/// (the final value, SC27-8713-03 p. 323). In RM/COBOL the item is an argument, beside the register (Language Reference 12, pp. 21,
/// 283); and where the way is `unknown` (GnuCOBOL, ACUCOBOL-GT, NonStop COBOL, the standard of 1985) the end of the program reads the
/// register: measured with cobc 3.2, and "shared by all programs of a run unit" for ACUCOBOL-GT (Reference Manual 8.1.3, p. 6-116).
fn gives_item(p: &Program) -> bool {
    matches!(p.settings.rules.result_of_call(), ResultOfCall::Storage | ResultOfCall::Back)
        && p.entries.iter().any(|e| e.returned.is_some() || e.returns_unknown)
}

/// Whether control can come to the end of the program without a statement which ends it: that does what EXIT PROGRAM or STOP RUN does.
fn falls_off_its_end(p: &Program) -> bool {
    let reach = p.flow.reach();
    let is_there = |(i, s): (usize, &crate::flow::Step)| matches!(s.kind, StepKind::Finish) && reach.steps[i];
    p.flow.steps.iter().enumerate().any(is_there)
}

/// [IBM] The EXEC SQL statements which are executed: what they leave in the register is not told (Enterprise COBOL 6.4 Programming Guide,
/// p. 509). The declarative ones do nothing in the run.
fn sql_of(p: &Program) -> Vec<Rc<Tree>> {
    if p.library() != Some(Library::Ibm) {
        return Vec::new();
    }
    let is_executed = |exec: &Rc<Tree>| {
        let words: Vec<String> = exec.all_text().to_uppercase().split_whitespace().skip(2).take(2).map(str::to_string).collect();
        let words: Vec<&str> = words.iter().map(String::as_str).collect();
        !matches!(words[..], ["DECLARE" | "INCLUDE" | "WHENEVER", ..] | ["BEGIN" | "END", "DECLARE"])
    };
    let statement = |s: &crate::flow::Step| match &s.kind {
        StepKind::Statement(n) => n.child_named("execSQLStatement").filter(is_executed).map(|_| n.clone()),
        _ => None,
    };
    p.flow.steps.iter().filter_map(statement).collect()
}

/// The CALLs of a program which can set the register.
fn calls_of(model: &Model, id: ProgramId, calls: &[Local], shares: &dyn Fn(&Local) -> bool) -> Vec<(Rc<Tree>, Sets)> {
    let mut out = Vec::new();
    for (step, s) in model.programs[id].flow.steps.iter().enumerate() {
        let StepKind::Statement(statement) = &s.kind else { continue };
        let Some(kind) = statement.child_named("callStatement") else { continue };
        let call = calls.iter().find(|c| c.step == step);
        let sets = sets(model, id, &kind, call, call.is_some_and(shares));
        if sets != Sets::Never {
            out.push((statement.clone(), sets));
        }
    }
    out
}

/// The uses of a special register by the statements which name it, at `nodes`.
pub(crate) fn named_uses<'a>(p: &Program, id: ProgramId, item: ItemId, nodes: impl Iterator<Item = &'a Rc<Tree>>) -> Vec<Use> {
    let (mut steps, mut rounds) = (HashMap::new(), HashMap::new());
    for (i, s) in p.flow.steps.iter().enumerate() {
        match &s.kind {
            StepKind::Statement(n) => _ = steps.insert(Rc::as_ptr(n), i),
            StepKind::Round(of) => _ = rounds.entry(*of).or_insert(i),
            _ => {}
        }
    }
    let mut uses = Vec::new();
    for node in nodes {
        let step = std::iter::successors(node.parent(), |n| n.parent()).find_map(|n| steps.get(&Rc::as_ptr(&n)).copied());
        let Some(step) = step else { continue };
        let how = prototypes::access(p, node, access(node));
        let path = path(node);
        let is = |name: &str| path.iter().any(|n| n.is_node_named(name));
        // What is called gets the register itself.
        let in_out = how == Access::Any && (is("callStatement") || is("invokeStatement")) && !is("addressOf") && !is("pointedAt");
        uses.push(Use { in_out, ..use_of(id, item, how, node, step) });
        // PERFORM VARYING adds to it after each round.
        if let Some(&round) = rounds.get(&step).filter(|_| how == Access::Write && is("varying")) {
            uses.push(Use { may_keep: true, ..use_of(id, item, Access::Update, node, round) });
        }
    }
    counters(&mut uses, 0);
    uses
}

/// A use of a special register which the statement names.
pub(crate) fn use_of(program: ProgramId, item: ItemId, access: Access, node: &Rc<Tree>, step: StepId) -> Use {
    Use { item, access, node: node.clone(), program, step: Some(step), implicit: false, may_keep: false, argument: None, in_out: false, new_address: None, told_only: false }
}

fn uses_of(model: &Model, id: ProgramId, item: ItemId, calls: &[(Rc<Tree>, Sets)], sql: &[Rc<Tree>]) -> Vec<Use> {
    let p = &model.programs[id];
    let of = |access: Access, node: &Rc<Tree>, step: StepId| use_of(id, item, access, node, step);
    let mut uses = named_uses(p, id, item, names(p));
    let gives_item = gives_item(p);
    let sets: HashMap<*const Tree, Sets> = calls.iter().map(|(statement, sets)| (Rc::as_ptr(statement), *sets)).collect();
    for (step, s) in p.flow.steps.iter().enumerate() {
        let StepKind::Statement(statement) = &s.kind else { continue };
        let Some(kind) = statement.children().into_iter().find(|c| c.is_node()) else { continue };
        if kind.is_node_named("callStatement") {
            if let Some(sets) = sets.get(&Rc::as_ptr(statement)) {
                uses.push(Use { implicit: true, may_keep: *sets != Sets::Always, ..of(Access::Write, &kind, step) });
            }
        } else if sql.iter().any(|n| Rc::ptr_eq(n, statement)) {
            uses.push(Use { implicit: true, may_keep: true, ..of(Access::Write, &kind, step) });
        } else if ends_with_it(&kind, gives_item) {
            uses.push(Use { implicit: true, ..of(Access::Read, &kind, step) });
        }
    }
    uses
}

fn sets(model: &Model, id: ProgramId, call: &Rc<Tree>, to: Option<&Local>, shares: bool) -> Sets {
    let p = &model.programs[id];
    let rules = &p.settings.rules;
    let is_micro_focus = rules.run.surroundings == Some(Surroundings::MicroFocus);
    let has_word = |word: &str| call.child_tokens().iter().any(|t| t.text().eq_ignore_ascii_case(word));
    // CALL PROGRAM does not come back (RM/COBOL Language Reference 12, p. 285).
    if has_word("PROGRAM") || call.has_child("giving") && rules.run.by_value != Some(ByValue::GivingByReference) {
        return Sets::Never;
    }
    // [MF] Bit 2 of the call convention: "RETURN-CODE is not updated on exit" (HHMXCHMIXL19).
    if let Some(name) = call.child_named("mnemonicName").map(|n| name_of(&n)) {
        let number = prototypes::conventions_of(model, id).into_iter().find(|(n, _)| *n == name).and_then(|(_, number)| number.parse::<u32>().ok());
        if number.is_some_and(|n| n & 4 != 0) {
            return Sets::Never;
        }
    }
    let Some(to) = to else { return Sets::Maybe };
    // Names are left which are not known, as those in an item.
    let is_open = p.calls.iter().any(|c| c.step == to.step && !c.by_cics && c.unknown.is_some());
    let has = |q: ProgramId, name: &str| model.programs[q].entries.iter().any(|e| e.name.eq_ignore_ascii_case(name));
    let is_here = |name: &str| to.to.iter().any(|&(q, _)| has(q, name)) && !libraries::is_before_programs(p.library(), name);
    let has_omitted = call.child_named("using").is_some_and(|u| u.all_text().split_whitespace().any(|w| w.trim_matches(',').eq_ignore_ascii_case("OMITTED")));
    let of = |name: &String| match name.to_uppercase() {
        _ if is_here(name) => Sets::Always,
        n if SQLLIB.contains(&n.as_str()) || SERVICES.contains(&n.as_str()) => Sets::Untold,
        // "sets no RETURN-CODE, whose value is undefined" (OpenTP1, 3000-3-D55-A0, p. 39).
        n if n.starts_with("CBLDC") => Sets::Untold,
        // A service of Language Environment with OMITTED for the feedback code: "It is not altered if the service is unsuccessful"
        // (Enterprise COBOL 6.4 Programming Guide, p. 790).
        n if n.starts_with("CEE") && !is_micro_focus && has_omitted => Sets::Maybe,
        _ if !is_micro_focus => Sets::Always,
        _ => match libraries::executed(p.library(), name) {
            Some(e) if e.sets_return_code => Sets::Always,
            Some(_) => Sets::Never,
            // The page of a routine tells it, and Cobaltite does not have what it says.
            None if libraries::routine(p.library(), name).is_some() => Sets::Untold,
            None => Sets::Always,
        },
    };
    let all: Vec<Sets> = to.names.iter().map(of).collect();
    let fails = ["onOverflow", "onException", "threadPhrase"].iter().any(|n| call.has_child(n));
    match all.as_slice() {
        // Which program it is, is not known: `call-target` tells it.
        [] => Sets::Maybe,
        all if all.contains(&Sets::Untold) => Sets::Untold,
        all if all.iter().all(|s| *s == Sets::Never) && !is_open => Sets::Never,
        // A program in the same one sets it itself, where the caller sees it.
        all if fails || shares || is_open || all.iter().any(|s| matches!(s, Sets::Never | Sets::Maybe)) => Sets::Maybe,
        _ => Sets::Always,
    }
}

/// Whether the statement ends the program or the run with the register as its result.
fn ends_with_it(kind: &Rc<Tree>, gives_item: bool) -> bool {
    let text = || name_of(kind).split_whitespace().collect::<Vec<_>>().join(" ");
    match kind.name().unwrap_or_default() {
        "gobackStatement" => !gives_item && text() == "GOBACK",
        "exitStatement" => !gives_item && text() == "EXIT PROGRAM",
        "stopStatement" => text() == "STOP RUN",
        _ => false,
    }
}

/// An item which no text describes: it is where the program is.
pub(crate) fn register(program: &Rc<Tree>, name: &str) -> DataItem {
    DataItem {
        level: 1,
        name: Some(name.into()),
        node: program.clone(),
        name_node: None,
        parent: None,
        children: Vec::new(),
        section: Section::WorkingStorage,
        file: None,
        picture: None,
        usage: Usage::Binary,
        usage_bytes: None,
        sign: None,
        occurs: None,
        redefines: None,
        renames: None,
        synchronized: false,
        synchronized_itself: false,
        utf32: false,
        national_group: false,
        bit_group: false,
        justified: false,
        blank_when_zero: false,
        global: true,
        external: false,
        value: None,
        value_clause: None,
        type_of: None,
        points_to: None,
        copy_of: None,
        keeps_constant: false,
        has_conditions: false,
        incomplete: false,
        lacks_clauses: false,
        after_gap: false,
        layout: None,
    }
}
