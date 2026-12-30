//! The special registers other than RETURN-CODE, and the parameters of sections, in the data flow of the graph. As for
//! RETURN-CODE ([`crate::return_code`]) what runs and checks a program does not see this: [`add_registers`] changes the model of a
//! graph only.
//!
//! - A register is an item where a program which has it, or one in that, names it. What sets and reads it is in [`effects`], from:
//!   Enterprise COBOL 6.4 Language Reference SC27-8713-03, pp. 21 to 30, 491 to 493; HRLHLHCLANU020 and HRLHLHPDF40E of Micro
//!   Focus; CICS TS 5.3 Application Programming Reference SC34-7402-00, pp. 421, 677, 682, 887 to 904.
//! - One whose writers are not known here is told ([`Register::is_untold`]).
//! - A statement which performs procedures itself, as SORT, XML PARSE and PERFORM of a section with parameters, sets some items
//!   before them and others after: the second place is a [`StepKind::Round`] of it.

use std::collections::HashMap;
use std::rc::Rc;

use cobaltite_core::data::Access;
use cobaltite_core::trees::Tree;
use cobaltite_rules::{SortRegisters, Surroundings};

use crate::flow::{Case, Flow, Step, StepId, StepKind};
use crate::return_code::{named_uses, register, use_of};
use crate::syntax::*;
use crate::uses::Use;
use crate::*;

/// The item of a program which stands for a special register.
#[derive(Clone, Debug)]
pub struct Register {
    pub item: ItemId,
    pub name: String,
    /// What sets it is not known, or no page tells whether the programs in this one share it.
    pub is_untold: bool,
}

/// Which one: the program which has it, the file or the report of a counter, and the name.
type Key = (ProgramId, Option<String>, String);

/// Values and no items: they are the same all the time, or nothing in the program sets them.
const VALUES: [&str; 11] = ["WHEN-COMPILED", "CURRENT-DATE", "TIME-OF-DAY", "SHIFT-IN", "SHIFT-OUT", "JNIENVPTR", "DATE", "TIME", "DAY", "DAY-OF-WEEK", "NIL"];
const OF_SORT: [&str; 5] = ["SORT-CONTROL", "SORT-CORE-SIZE", "SORT-FILE-SIZE", "SORT-MESSAGE", "SORT-MODE-SIZE"];
/// The fields of the EIB whose values a task has from its start, or which [`of_cics`] knows.
const OF_EIB: [&str; 17] = [
    "EIBFN", "EIBRCODE", "EIBRESP", "EIBRESP2", "EIBAID", "EIBCPOSN", "EIBCOMPL", "EIBRECV", "EIBREQID", "EIBDATE", "EIBTIME", "EIBRSRCE", "EIBDS", "EIBCALEN",
    "EIBTRNID", "EIBTRMID", "EIBTASKN",
];

/// Whether it is an item of the SQLCA which GEN-SQLCA of OpenESQL adds (GUID-F3AFCCF2): only there a name of it is built in.
fn is_of_sqlca(name: &str) -> bool {
    crate::open_esql::field(name).is_some()
}

/// Whether a name which is built in is one of a register that has an item in the graph. The others are values, devices and words.
fn is_register(name: &str) -> bool {
    let starts = |of: &[&str]| of.iter().any(|x| name.starts_with(x));
    !VALUES.contains(&name) && (starts(&["SORT-", "XML-", "JSON-", "DEBUG-", "EIB", "DIB"]) || matches!(name, "TALLY" | "LINAGE-COUNTER" | "PAGE-COUNTER" | "LINE-COUNTER" | "DFHEIBLK")) || is_of_sqlca(name)
}

/// Adds the registers which the programs name, with their uses, and what a call of a section does with its parameters.
pub fn add_registers(model: &mut Model) {
    let reports = report_groups::reports(model);
    for id in 0..model.programs.len() {
        sections(model, id);
    }
    let mut named: HashMap<Key, Vec<(ProgramId, Vec<Rc<Tree>>)>> = HashMap::new();
    for (id, p) in model.programs.iter().enumerate() {
        let built_in = p.references.iter().filter(|r| r.outcome == Outcome::BuiltIn && is_register(&r.name)).cloned();
        for r in built_in.chain(counters(p)) {
            let all = named.entry(key(model, &reports, id, &r)).or_default();
            match all.last_mut().filter(|(q, _)| *q == id) {
                Some((_, nodes)) => nodes.push(r.node.clone()),
                None => all.push((id, vec![r.node.clone()])),
            }
        }
    }
    if named.is_empty() {
        return;
    }
    // Those which are set after what a statement performs.
    for id in 0..model.programs.len() {
        let owner = outermost(model, id);
        let has = |name: &str| named.contains_key(&(owner, None, name.to_string()));
        let (of_sort, of_xml) = (has("SORT-RETURN"), has("XML-CODE"));
        let flow = &mut model.programs[id].flow;
        for step in 0..flow.steps.len() {
            let StepKind::Statement(t) = &flow.steps[step].kind else { continue };
            if of_sort && (t.has_child("sortStatement") || t.has_child("mergeStatement")) || of_xml && t.has_child("xmlParseStatement") {
                place_after(flow, step, step);
            }
        }
    }
    let mut keys: Vec<Key> = named.keys().cloned().collect();
    keys.sort();
    let mut items: HashMap<Key, ItemId> = HashMap::new();
    let mut of_program = vec![0; model.programs.len()];
    for key in &keys {
        items.insert(key.clone(), model.programs[key.0].items.len() + of_program[key.0]);
        of_program[key.0] += 1;
    }
    let mut found: Vec<(ProgramId, Use)> = Vec::new();
    for key in &keys {
        for (id, nodes) in &named[key] {
            found.extend(named_uses(&model.programs[*id], *id, items[key], nodes.iter()).into_iter().map(|u| (key.0, u)));
        }
    }
    for id in 0..model.programs.len() {
        for (key, access, node, step) in effects(model, id) {
            if let Some(&item) = items.get(&key) {
                found.push((key.0, Use { implicit: true, ..use_of(id, item, access, &node, step) }));
            }
        }
        for (report, counter, access, may_keep, node, step) in report_groups::of_counters(&reports, &model.programs[id]) {
            let key = (report.program, Some(report.name(model).to_string()), counter.to_string());
            if let Some(&item) = items.get(&key) {
                found.push((key.0, Use { implicit: true, may_keep, ..use_of(id, item, access, &node, step) }));
            }
        }
    }
    for key in keys {
        let is_untold = is_untold(model, &key, &named[&key]);
        let p = &mut model.programs[key.0];
        let name = match &key.1 {
            Some(of) => format!("{of}.{}", key.2),
            None => key.2.clone(),
        };
        p.registers.push(Register { item: p.items.len(), name: key.2, is_untold });
        p.items.push(register(&p.node, &name));
    }
    for (owner, u) in found {
        model.programs[owner].uses.push(u);
    }
}

/// LINAGE-COUNTER, PAGE-COUNTER and LINE-COUNTER where the grammar has a node for them: no reference stands for these.
fn counters(p: &Program) -> Vec<Reference> {
    fn walk(node: &Rc<Tree>, out: &mut Vec<Reference>) {
        for c in node.children().iter().filter(|c| c.is_node() && !is_unit(c)) {
            if !matches!(c.name(), Some("qualifiedLinageCounter" | "qualifiedReportCounter")) {
                walk(c, out);
                continue;
            }
            let word = c.tokens().iter().find(|t| counts(t)).map(|t| t.text().to_uppercase());
            let qualifiers = ["fileName", "reportName"].iter().filter_map(|n| c.child_named(n)).map(|n| name_of(&n)).collect();
            out.extend(word.map(|name| Reference { name, qualifiers, node: c.clone(), outcome: Outcome::BuiltIn }));
        }
    }
    let mut out = Vec::new();
    walk(&p.node, &mut out);
    out
}

fn outermost(model: &Model, mut id: ProgramId) -> ProgramId {
    while let Some(up) = model.programs[id].parent {
        id = up;
    }
    id
}

/// The register which a reference names. LINAGE-COUNTER is one of each file (HRLHLHPDF40E), the counters of a page of each report.
fn key(model: &Model, reports: &[report_groups::Report], id: ProgramId, r: &Reference) -> Key {
    if matches!(r.name.as_str(), "PAGE-COUNTER" | "LINE-COUNTER") {
        if let Some(report) = report_groups::of_counter(model, reports, id, r) {
            return (report.program, Some(report.name(model).to_string()), r.name.clone());
        }
    }
    let of = r.qualifiers.first().filter(|_| r.name.ends_with("-COUNTER")).cloned();
    if r.name != "LINAGE-COUNTER" {
        return (outermost(model, id), of, r.name.clone());
    }
    let mut around = std::iter::successors(Some(id), |&q| model.programs[q].parent);
    let has_file = |q: &ProgramId| model.programs[*q].files.iter().any(|f| of.as_ref().map_or_else(|| has_linage(f), |n| f.name.eq_ignore_ascii_case(n)));
    let Some(owner) = around.find(has_file) else { return (id, of, r.name.clone()) };
    let name = of.or_else(|| model.programs[owner].files.iter().find(|f| has_linage(f)).map(|f| f.name.clone()));
    (owner, name, r.name.clone())
}

fn has_linage(f: &File) -> bool {
    f.description.as_ref().is_some_and(|d| first_below(d, "linageClause").is_some())
}

fn is_untold(model: &Model, (owner, of, name): &Key, named: &[(ProgramId, Vec<Rc<Tree>>)]) -> bool {
    let p = &model.programs[*owner];
    let is_micro_focus = p.settings.rules.run.surroundings == Some(Surroundings::MicroFocus);
    let is_shared = named.iter().any(|(id, _)| id != owner);
    match name.as_str() {
        // No page of Micro Focus tells whether a program in another one has the same.
        "SORT-RETURN" | "TALLY" => is_micro_focus && is_shared,
        n if OF_SORT.contains(&n) => p.settings.rules.sort_registers.is_none(),
        n if n.starts_with("EIB") => !OF_EIB.contains(&n),
        // A group has the bytes of other names, which the register does not tell.
        n if is_of_sqlca(n) => crate::open_esql::SQLCA.iter().any(|f| f.parent == Some(n)),
        n if n.starts_with("XML-") || n.starts_with("JSON-") => false,
        // Of which report is not known.
        "PAGE-COUNTER" | "LINE-COUNTER" => of.is_none(),
        n => n != "LINAGE-COUNTER",
    }
}

type Effect = (Key, Access, Rc<Tree>, StepId);

/// What the statements of a program do with the registers without naming them.
fn effects(model: &Model, id: ProgramId) -> Vec<Effect> {
    let p = &model.programs[id];
    let owner = outermost(model, id);
    let targets: HashMap<*const Tree, Target> = p.references.iter().filter_map(|r| match r.outcome {
        Outcome::Resolved(t) => Some((Rc::as_ptr(&r.node), t)),
        _ => None,
    }).collect();
    let reads_registers = p.settings.rules.sort_registers == Some(SortRegisters::ReadBySort);
    let after: HashMap<StepId, StepId> = p.flow.steps.iter().enumerate().filter_map(|(i, s)| match s.kind {
        StepKind::Round(of) => Some((of, i)),
        _ => None,
    }).collect();
    let mut out: Vec<Effect> = Vec::new();
    for (step, s) in p.flow.steps.iter().enumerate() {
        let StepKind::Statement(statement) = &s.kind else { continue };
        let Some(kind) = statement.children().into_iter().find(|c| c.is_node()) else { continue };
        let mut add = |name: &str, access: Access, step: StepId| out.push(((owner, None, name.to_string()), access, kind.clone(), step));
        let last = after.get(&step).copied().unwrap_or(step);
        match kind.name().unwrap_or_default() {
            // The SORT of a table reads and sets none.
            name @ ("sortStatement" | "mergeStatement") if ["input", "using"].iter().any(|n| kind.has_child(n)) => {
                // Those of Micro Focus hold only spaces or zeros (HRLHLHCLANU020).
                for register in OF_SORT.iter().filter(|n| reads_registers && (name == "sortStatement" || **n != "SORT-FILE-SIZE")) {
                    add(register, Access::Read, step);
                }
                // It looks whether the program stopped it, before its procedures and after them, and sets its own.
                add("SORT-RETURN", Access::Read, step);
                add("SORT-RETURN", Access::Read, last);
                add("SORT-RETURN", Access::Write, last);
            }
            "releaseStatement" | "returnStatement" => add("SORT-RETURN", Access::Read, step),
            "examineStatement" if says_word(&kind, "TALLYING") => add("TALLY", Access::Write, step),
            "xmlParseStatement" => {
                let performs = kind.has_child("procedureName");
                let of_event = ["XML-EVENT", "XML-TEXT", "XML-NTEXT", "XML-INFORMATION", "XML-NAMESPACE", "XML-NAMESPACE-PREFIX", "XML-NNAMESPACE", "XML-NNAMESPACE-PREFIX"];
                of_event.iter().filter(|_| performs).for_each(|n| add(n, Access::Write, step));
                add("XML-CODE", Access::Write, step);
                // The parser takes what the procedure left there.
                if performs {
                    add("XML-CODE", Access::Read, last);
                }
            }
            "xmlGenerateStatement" => add("XML-CODE", Access::Write, step),
            "jsonGenerateStatement" => add("JSON-CODE", Access::Write, step),
            "jsonParseStatement" => ["JSON-CODE", "JSON-STATUS"].iter().for_each(|n| add(n, Access::Write, step)),
            "execCICSStatement" => of_cics(&kind).into_iter().for_each(|n| add(n, Access::Write, step)),
            // Each statement which is executed sets the SQLCA.
            "execSQLStatement" if embedded::sets_sqlcode(&kind) => crate::open_esql::SQLCA.iter().for_each(|f| add(f.name, Access::Write, step)),
            "openStatement" => {
                for name in kind.children_named("fileName") {
                    out.extend(linage(model, crate::texts::target_in(&targets, &name), true).into_iter().map(|(key, access)| (key, access, kind.clone(), step)));
                }
            }
            "writeStatement" => {
                let named = kind.child_named("recordName").or_else(|| kind.child_named("fileName"));
                let target = named.and_then(|n| crate::texts::target_in(&targets, &n));
                out.extend(linage(model, target, advances_page(&kind)).into_iter().map(|(key, access)| (key, access, kind.clone(), step)));
            }
            _ => {}
        }
    }
    out
}

/// What is done with the LINAGE-COUNTER of a file, which the file or a record of it tells: it is set to 1, or increased.
fn linage(model: &Model, target: Option<Target>, is_reset: bool) -> Vec<(Key, Access)> {
    let Some(t) = target else { return Vec::new() };
    let p = &model.programs[t.program];
    let file = match t.definition {
        Definition::File(f) => Some(f),
        Definition::Item(i) => p.files.iter().position(|f| f.records.contains(&p.record_of(i))),
        _ => None,
    };
    let Some(name) = file.map(|f| p.files[f].name.clone()) else { return Vec::new() };
    let key = (t.program, Some(name), "LINAGE-COUNTER".to_string());
    let read = (!is_reset).then(|| (key.clone(), Access::Read));
    read.into_iter().chain([(key.clone(), Access::Write)]).collect()
}

/// Whether a WRITE has ADVANCING PAGE. END-OF-PAGE is another word, and its statements are nodes.
fn advances_page(write: &Rc<Tree>) -> bool {
    fn has(node: &Rc<Tree>) -> bool {
        node.children().iter().any(|c| match c.token() {
            Some(t) => t.text().eq_ignore_ascii_case("PAGE"),
            None => !matches!(c.name(), Some("identifier" | "recordName" | "atEndOfPage" | "notAtEndOfPage" | "nestedStatements")) && has(c),
        })
    }
    has(write)
}

fn says_word(node: &Rc<Tree>, word: &str) -> bool {
    node.child_tokens().iter().any(|t| t.text().eq_ignore_ascii_case(word))
}

/// The fields of the EIB which a command sets (SC34-7402-00, appendix A; START and POST: pp. 421, 677, 682).
fn of_cics(exec: &Rc<Tree>) -> Vec<&'static str> {
    let mut out = vec!["EIBFN", "EIBRCODE", "EIBRESP", "EIBRESP2"];
    let Some(statement) = first_below(exec, "cicsStatement") else { return out };
    let command = statement.child_named("command").map(|c| name_of(&c)).unwrap_or_default();
    let words: Vec<String> = statement.tokens().iter().filter(|t| counts(t)).map(|t| t.text().to_uppercase()).collect();
    let options = embedded::cics_options(&statement);
    let has = |name: &str| options.iter().any(|(n, _)| n == name) || words.get(1).is_some_and(|w| w == name);
    let of_file = has("FILE") || has("DATASET");
    match command.split_whitespace().next().unwrap_or_default() {
        "ASKTIME" => out.extend(["EIBDATE", "EIBTIME"]),
        "START" | "POST" if !has("REQID") || has("NOCHECK") || has("ATTACH") => out.push("EIBREQID"),
        "RECEIVE" if !has("MAP") => out.extend(["EIBAID", "EIBCPOSN", "EIBCOMPL", "EIBRECV"]),
        "RECEIVE" | "CONVERSE" => out.extend(["EIBAID", "EIBCPOSN"]),
        _ => {}
    }
    // Table 19, p. 904: BMS, files, interval control, journals, programs, queues and terminals.
    let has_resource = match command.split_whitespace().next().unwrap_or_default() {
        "START" | "SEND" | "RECEIVE" | "CONVERSE" | "LINK" | "XCTL" | "LOAD" | "RELEASE" | "READQ" | "WRITEQ" | "DELETEQ" => true,
        "READ" | "REWRITE" | "UNLOCK" | "STARTBR" | "READNEXT" | "READPREV" | "ENDBR" | "RESETBR" => true,
        "WRITE" | "DELETE" | "WAIT" => of_file || ["JOURNALNAME", "JOURNALNUM"].iter().any(|n| has(n)),
        _ => false,
    };
    if has_resource {
        out.push("EIBRSRCE");
    }
    // "the last data set referred to in a file control request" (p. 888)
    if has_resource && of_file {
        out.push("EIBDS");
    }
    out
}

// -- statements which perform procedures -------------------------------------

/// The place after the procedures which a statement performs, made if there is none; none if it performs none.
/// `from`: the step from which it does, itself or the place after a function in it.
fn place_after(flow: &mut Flow, from: StepId, step: StepId) -> Option<StepId> {
    let performed = |flow: &Flow, at: StepId, by: Case| {
        flow.steps[at].cases.iter().find(|(t, case)| *case == by && matches!(flow.steps[*t].kind, StepKind::Perform { .. })).map(|(t, _)| *t)
    };
    let mut at = performed(flow, from, Case::Perform)?;
    while let Some(next) = performed(flow, at, Case::Return) {
        at = next;
    }
    if let Some((round, _)) = flow.steps[at].cases.iter().find(|(t, _)| matches!(flow.steps[*t].kind, StepKind::Round(of) if of == step)) {
        return Some(*round);
    }
    let round = flow.steps.len();
    let of = &mut flow.steps[at];
    let (next, cases) = (std::mem::replace(&mut of.next, vec![round]), std::mem::replace(&mut of.cases, vec![(round, Case::Return)]));
    let procedure = of.procedure;
    flow.steps.push(Step { kind: StepKind::Round(step), procedure, next, cases, after: None });
    Some(round)
}

/// The names in statements which are those of sections with parameters, with the section.
pub(crate) fn parameterized(p: &Program, id: ProgramId) -> HashMap<*const Tree, usize> {
    let of = |r: &Reference| match r.outcome {
        Outcome::Resolved(Target { program, definition: Definition::Procedure(i) }) if program == id && p.procedures[i].node.has_child("sectionParameters") => Some((Rc::as_ptr(&r.node), i)),
        _ => None,
    };
    p.references.iter().filter_map(of).collect()
}

/// Puts the sections which the statements use as functions into the flow, each performed after the statement and before what follows
/// it: `DECLARE D AS BINARY-LONG = PLUS(3)` executes PLUS (GUID-5F718DAC of Micro Focus). Those of a PERFORM with UNTIL stand where
/// it evaluates its phrases ([`in_perform`]).
pub(crate) fn call_functions(p: &mut Program, id: ProgramId) {
    if !p.procedures.iter().any(|x| x.node.has_child("sectionParameters")) {
        return;
    }
    let targets = parameterized(p, id);
    let mut flow = std::mem::take(&mut p.flow);
    for step in 0..flow.steps.len() {
        let StepKind::Statement(statement) = &flow.steps[step].kind else { continue };
        let Some(kind) = statement.children().into_iter().find(|c| c.is_node()) else { continue };
        let mut all = Vec::new();
        functions_in(p, &kind, &targets, &mut all);
        if all.is_empty() {
            continue;
        }
        let phrase = kind.child_named("varying").or_else(|| kind.child_named("until")).filter(|_| kind.is_node_named("performStatement"));
        let functions = match phrase {
            Some(phrase) => in_perform(p, &mut flow, step, &phrase, &targets),
            None => {
                let mut calls = Vec::new();
                let enter = all.into_iter().fold(step, |at, function| call(&mut flow, at, step, function, &mut calls));
                Functions { calls, enter, places: Vec::new() }
            }
        };
        flow.functions.insert(step, functions);
    }
    p.flow = flow;
}

/// The sections which a statement uses as functions, in the flow.
#[derive(Clone, Debug)]
pub(crate) struct Functions {
    calls: Vec<Call>,
    /// The step from which control goes on into the procedures that the statement performs, or to what follows.
    enter: StepId,
    /// Of PERFORM VARYING: for it and each AFTER.
    places: Vec<Places>,
}

#[derive(Clone, Debug)]
struct Call {
    node: Rc<Tree>,
    section: usize,
    /// Where its arguments are evaluated, and where its value is taken.
    before: StepId,
    after: StepId,
}

/// Where a PERFORM evaluates VARYING or AFTER (HRLHLHPDFB01).
#[derive(Clone, Debug)]
struct Places {
    phrase: Rc<Tree>,
    /// Where FROM is evaluated, where the item gets it, where it goes up by BY, and where the condition is evaluated.
    from: StepId,
    set: StepId,
    by: StepId,
    until: StepId,
}

fn call(flow: &mut Flow, at: StepId, statement: StepId, (node, section): (Rc<Tree>, usize), calls: &mut Vec<Call>) -> StepId {
    let after = add_call(flow, at, statement, section);
    calls.push(Call { node, section, before: at, after });
    after
}

/// A place of a statement in the flow, which goes on so.
fn add_place(flow: &mut Flow, statement: StepId, cases: Vec<(StepId, Case)>) -> StepId {
    let next = cases.iter().map(|c| c.0).collect();
    let procedure = flow.steps[statement].procedure;
    flow.steps.push(Step { kind: StepKind::Round(statement), procedure, next, cases, after: None });
    flow.steps.len() - 1
}

/// Has a step go on so, and gives how it went on.
fn go_on(flow: &mut Flow, at: StepId, cases: Vec<(StepId, Case)>) -> Vec<(StepId, Case)> {
    flow.steps[at].next = cases.iter().map(|c| c.0).collect();
    std::mem::replace(&mut flow.steps[at].cases, cases)
}

/// The functions in UNTIL and VARYING of a PERFORM, in the order of HRLHLHPDFB01 for the items X and Y of VARYING and AFTER:
/// - X gets its FROM, then Y; then the conditions of X and of Y;
/// - after the statements Y goes up by its BY and its condition is evaluated again; when that holds X goes up by its BY, Y gets its
///   FROM again, and the condition of X comes;
/// - WITH TEST AFTER the condition of Y comes behind the statements and then that of X, each before its item goes up.
fn in_perform(p: &Program, flow: &mut Flow, step: StepId, phrase: &Rc<Tree>, targets: &HashMap<*const Tree, usize>) -> Functions {
    let is_varying = phrase.is_node_named("varying");
    let phrases: Vec<Rc<Tree>> = std::iter::once(phrase.clone()).chain(phrase.children_named("after")).collect();
    let of = |node: Option<Rc<Tree>>| {
        let mut out = Vec::new();
        node.iter().for_each(|n| functions_in(p, n, targets, &mut out));
        out
    };
    // Those in a subscript of the item come with FROM.
    let from: Vec<_> = phrases.iter().map(|x| if is_varying { [of(x.child_named("from")), of(x.child_named("identifier"))].concat() } else { Vec::new() }).collect();
    let by: Vec<_> = phrases.iter().map(|x| of(x.child_named("by").filter(|_| is_varying))).collect();
    let until: Vec<_> = phrases.iter().map(|x| of(if is_varying { x.child_named("until") } else { Some(x.clone()) })).collect();
    let is_after = phrase.child_named("testPosition").is_some_and(|t| says(&t, "AFTER"));
    let round = flow.steps.iter().position(|s| matches!(s.kind, StepKind::Round(of) if of == step));
    let mut calls = Vec::new();
    let mut run = |flow: &mut Flow, at: StepId, all: &[(Rc<Tree>, usize)]| all.iter().fold(at, |at, f| call(flow, at, step, f.clone(), &mut calls));

    let mut places: Vec<Places> = Vec::new();
    let mut at = step;
    for (phrase, from) in phrases.iter().zip(&from) {
        // An item of AFTER gets its FROM at a place of its own, to which control comes back when the item before it went up.
        if !places.is_empty() {
            let cases = go_on(flow, at, Vec::new());
            let own = add_place(flow, step, cases);
            go_on(flow, at, vec![(own, Case::Next)]);
            at = own;
        }
        let set = run(flow, at, from);
        places.push(Places { phrase: phrase.clone(), from: at, set, by: round.unwrap_or(step), until: step });
        at = set;
    }
    // What a round comes back to: not to the FROM of the first item.
    let body = if at == step {
        step
    } else {
        let cases = go_on(flow, at, Vec::new());
        let body = add_place(flow, step, cases);
        go_on(flow, at, vec![(body, Case::Next)]);
        body
    };
    let last = phrases.len() - 1;
    let loops_to = round.and_then(|r| flow.steps[r].cases.iter().find(|c| c.1 == Case::Loop).map(|c| c.0));
    let mut enter = body;
    match (round, is_after) {
        (Some(round), true) => {
            let back = loops_to.filter(|&t| t != step).unwrap_or(body);
            let mut at = round;
            for i in (0..phrases.len()).rev() {
                places[i].until = at;
                at = run(flow, at, &until[i]);
                let target = if i == last { back } else { places[i + 1].from };
                let up = add_place(flow, step, vec![(target, Case::Loop)]);
                places[i].by = run(flow, up, &by[i]);
                // The last one is before the end of the PERFORM, the others before the condition of the item before.
                let mut rest = go_on(flow, at, Vec::new());
                if i == last {
                    rest.retain(|c| c.1 != Case::Loop);
                }
                if i == 0 {
                    rest.insert(0, (up, Case::Loop));
                    go_on(flow, at, rest);
                } else {
                    let next = add_place(flow, step, rest);
                    go_on(flow, at, vec![(up, Case::Loop), (next, Case::Next)]);
                    at = next;
                }
            }
        }
        (round, _) => {
            for i in 0..phrases.len() {
                places[i].until = enter;
                enter = run(flow, enter, &until[i]);
            }
            if let Some(round) = round {
                go_on(flow, round, vec![(places[last].until, Case::Loop)]);
                let mut at = run(flow, round, &by[last]);
                places[last].by = at;
                for i in (0..last).rev() {
                    let up = add_place(flow, step, vec![(places[i + 1].from, Case::Loop)]);
                    flow.steps[at].next.push(up);
                    flow.steps[at].cases.push((up, Case::Loop));
                    at = run(flow, up, &by[i]);
                    places[i].by = at;
                }
            }
        }
    }
    Functions { calls, enter, places: if is_varying { places } else { Vec::new() } }
}

impl Functions {
    /// Where a PERFORM VARYING uses a name, which the uses have at the statement or at its round.
    fn place_of(&self, u: &Use) -> Option<StepId> {
        let around = || std::iter::successors(Some(u.node.clone()), |n| n.parent());
        let (at, phrase) = around().find_map(|n| self.places.iter().find(|x| Rc::ptr_eq(&x.phrase, &n)).map(|x| (n, x)))?;
        if let Some(call) = around().find_map(|n| self.calls.iter().find(|c| Rc::ptr_eq(&c.node, &n))) {
            return Some(call.before);
        }
        let part = around().take_while(|n| !Rc::ptr_eq(n, &at)).last()?;
        Some(match part.name().unwrap_or_default() {
            "from" => phrase.from,
            "by" => phrase.by,
            "until" => phrase.until,
            _ if u.access == Access::Update => phrase.by,
            _ => phrase.set,
        })
    }
}

/// PERFORM of a section with parameters, and such a section as a function (GUID-5F718DAC, GUID-7241BE36, GUID-B798A606 of Micro
/// Focus): the call sets the parameters, and after it takes the item of RETURNING.
fn sections(model: &mut Model, id: ProgramId) {
    let p = &model.programs[id];
    if !p.procedures.iter().any(|x| x.node.has_child("sectionParameters")) {
        return;
    }
    let targets = parameterized(p, id);
    let mut new: Vec<Use> = Vec::new();
    // By the statement: the place after all it performs.
    let mut lasts: HashMap<StepId, StepId> = HashMap::new();
    let functions = model.programs[id].flow.functions.clone();
    for step in 0..model.programs[id].flow.steps.len() {
        let StepKind::Statement(statement) = &model.programs[id].flow.steps[step].kind else { continue };
        let Some(kind) = statement.children().into_iter().find(|c| c.is_node()) else { continue };
        let own = functions.get(&step);
        for c in own.iter().flat_map(|f| &f.calls) {
            new.extend(of_call(&model.programs[id], id, c.section, &kind, c.before, c.after));
        }
        let at = own.map_or(step, |f| f.enter);
        if at != step {
            lasts.insert(step, at);
        }
        let performed = kind.children_named("procedureName").iter().find_map(|n| section_in(n, &targets)).filter(|_| kind.is_node_named("performStatement"));
        if let Some(section) = performed {
            if let Some(round) = place_after(&mut model.programs[id].flow, at, step) {
                new.extend(of_call(&model.programs[id], id, section, &kind, at, round));
                lasts.insert(step, round);
            }
        }
    }
    let of_reference = by_reference(&model.programs[id], &targets);
    // The statement of its rounds too.
    let statement_of: Vec<StepId> = model.programs[id].flow.steps.iter().enumerate().map(|(i, s)| if let StepKind::Round(of) = s.kind { of } else { i }).collect();
    for p in &mut model.programs {
        for u in p.uses.iter_mut().filter(|u| u.program == id && !u.implicit) {
            let argument = u.node.ancestor("sectionArgument");
            if let Some(argument) = &argument {
                (u.access, u.in_out) = if of_reference.contains_key(&Rc::as_ptr(argument)) && is_sole(argument, &u.node) { (Access::Any, true) } else { (Access::Read, false) };
            } else if u.node.ancestor("sectionArguments").is_some() && !["subscript", "referenceModifier"].iter().any(|n| u.node.ancestor(n).is_some()) {
                u.access = Access::Write;
            }
            if u.node.ancestor("varying").is_some() {
                // The items of a PERFORM VARYING have their values before what it performs.
                if let Some(place) = u.step.and_then(|s| functions.get(&statement_of[s])).and_then(|f| f.place_of(u)) {
                    u.step = Some(place);
                    // Control comes to this place only where the item goes up.
                    u.may_keep &= u.access != Access::Update;
                }
                continue;
            }
            // What the statement itself sets it sets after the section.
            if let Some(&last) = u.step.and_then(|s| lasts.get(&s)).filter(|_| argument.is_none() && matches!(u.access, Access::Write | Access::Update | Access::ReadWrite)) {
                u.step = Some(last);
            }
        }
    }
    model.programs[id].uses.extend(new);
}

/// The section which a name in a node is one of.
fn section_in(node: &Rc<Tree>, targets: &HashMap<*const Tree, usize>) -> Option<usize> {
    targets.get(&Rc::as_ptr(node)).copied().or_else(|| node.children().iter().find_map(|c| section_in(c, targets)))
}

/// The sections which a statement uses as functions, but not the statements in it: those in an argument first.
fn functions_in(p: &Program, node: &Rc<Tree>, targets: &HashMap<*const Tree, usize>, out: &mut Vec<(Rc<Tree>, usize)>) {
    for c in node.children().iter().filter(|c| c.is_node()) {
        if matches!(c.name(), Some("statement" | "nestedStatements" | "procedureName")) {
            continue;
        }
        functions_in(p, c, targets, out);
        let own = c.is_node_named("functionWithoutKeyword").then(|| c.child_named("functionName").map(|n| name_of(&n))).flatten();
        let by_name = own.and_then(|name| (0..p.procedures.len()).find(|&i| p.procedures[i].is_section && p.procedures[i].name == name && returned(p, i).is_some()));
        // Its arguments are beside the name, in the node around it.
        let named = c.children().iter().find_map(|x| targets.get(&Rc::as_ptr(x)).copied()).filter(|&i| returned(p, i).is_some());
        out.extend(by_name.or(named).map(|section| (c.clone(), section)));
    }
}

/// Puts the PERFORM of a section between a step and what follows it, and gives the place after it.
fn add_call(flow: &mut Flow, at: StepId, statement: StepId, section: usize) -> StepId {
    let (perform, round) = (flow.steps.len(), flow.steps.len() + 1);
    let of = &mut flow.steps[at];
    let (next, cases) = (std::mem::replace(&mut of.next, vec![perform]), std::mem::replace(&mut of.cases, vec![(perform, Case::Perform)]));
    let procedure = of.procedure;
    flow.steps.push(Step { kind: StepKind::Perform { first: section, last: section }, procedure, next: vec![round], cases: vec![(round, Case::Return)], after: None });
    flow.steps.push(Step { kind: StepKind::Round(statement), procedure, next, cases, after: None });
    round
}

/// The parameters are set at a step, the item of RETURNING is read at another.
fn of_call(p: &Program, id: ProgramId, section: usize, kind: &Rc<Tree>, before: StepId, after: StepId) -> Vec<Use> {
    let of = |item: ItemId, access: Access, step: StepId| Use { implicit: true, ..use_of(id, item, access, kind, step) };
    let parameters = p.locals.iter().filter(|l| l.block == Some(section) && matches!(l.role, LocalRole::Parameter { .. }));
    let mut out: Vec<Use> = parameters.map(|l| of(l.item, Access::Write, before)).collect();
    out.extend(returned(p, section).map(|item| of(item, Access::Read, after)));
    out
}

fn returned(p: &Program, section: usize) -> Option<ItemId> {
    p.locals.iter().find(|l| l.block == Some(section) && matches!(l.role, LocalRole::Returning)).map(|l| l.item)
}

/// The arguments which the section can change: where the modes of the two differ, that of the section counts (GUID-B798A606,
/// example 6), but BY CONTENT gives it a copy (GUID-7241BE36). Each with that section.
pub(crate) fn by_reference(p: &Program, targets: &HashMap<*const Tree, usize>) -> HashMap<*const Tree, usize> {
    let mut out = HashMap::new();
    for s in &p.flow.steps {
        let StepKind::Statement(t) = &s.kind else { continue };
        let Some(perform) = t.child_named("performStatement") else { continue };
        let Some(section) = perform.children_named("procedureName").iter().find_map(|n| section_in(n, targets)) else { continue };
        let modes = p.locals.iter().filter(|l| l.block == Some(section)).filter_map(|l| match &l.role {
            LocalRole::Parameter { passing, .. } => Some(*passing == calls::Passing::Reference),
            _ => None,
        });
        let arguments = perform.child_named("sectionArguments").map(|a| a.children_named("sectionArgument")).unwrap_or_default();
        out.extend(arguments.iter().zip(modes).filter(|(a, is_reference)| *is_reference && !says_word(a, "CONTENT")).map(|(a, _)| (Rc::as_ptr(a), section)));
    }
    out
}

/// Whether an argument is no more than the item, and not one of its subscripts.
fn is_sole(argument: &Rc<Tree>, node: &Rc<Tree>) -> bool {
    !["subscript", "referenceModifier", "functionWithoutKeyword", "function"].iter().any(|n| node.ancestor(n).is_some_and(|a| a.ancestor("sectionArgument").is_some_and(|x| Rc::ptr_eq(&x, argument))))
}
