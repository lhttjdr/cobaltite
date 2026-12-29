//! What GENERATE and TERMINATE do with the items which the REPORT SECTION names, in the data flow of the graph. As for the areas
//! ([`crate::areas`]) what runs and checks a program does not see this.
//!
//! - The groups which a statement presents, and when: Micro Focus HRLHLHRWRI11 (TYPE), HRLHLHRWRI17 (GENERATE).
//! - Sums: HRLHLHRWRI10. A sum counter is no item, so there is no use of it.
//! - PAGE-COUNTER and LINE-COUNTER: HRLHLHRWRI0K, HRLHLHRWRI0L, HRLHLHRWRI18 (INITIATE).

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use cobaltite_core::data::Access;
use cobaltite_core::trees::Tree;

use crate::flow::{StepId, StepKind};
use crate::return_code::use_of;
use crate::syntax::*;
use crate::uses::Use;
use crate::*;

/// The type of a group.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Type {
    ReportHeading,
    PageHeading,
    ControlHeading,
    Detail,
    ControlFooting,
    /// CONTROL FOOTING FINAL, "only once per report as the last body group": not by GENERATE.
    LastFooting,
    PageFooting,
    ReportFooting,
}

struct Group {
    /// Its name, by the place in [`Program::others`].
    other: Option<usize>,
    of: Type,
    entries: Vec<Rc<Tree>>,
}

/// A report of a program: the RD and the groups behind it.
pub(crate) struct Report {
    pub program: ProgramId,
    /// Its name, by the place in [`Program::others`].
    other: usize,
    entry: Rc<Tree>,
    groups: Vec<Group>,
}

/// What GENERATE, INITIATE and TERMINATE name.
pub(crate) struct Named<'a> {
    pub report: &'a Report,
    /// The DETAIL of `GENERATE group-name`, by its place in the report.
    detail: Option<usize>,
}

impl Report {
    pub fn name<'a>(&self, model: &'a Model) -> &'a str {
        &model.programs[self.program].others[self.other].name
    }

    /// Whether a node is in its entries.
    fn has(&self, node: &Rc<Tree>) -> bool {
        let is_in = |entry: &Rc<Tree>| std::iter::successors(Some(node.clone()), |n| n.parent()).any(|n| Rc::ptr_eq(&n, entry));
        is_in(&self.entry) || self.groups.iter().flat_map(|g| &g.entries).any(is_in)
    }
}

/// All reports, in the order of the programs and of the source.
pub(crate) fn reports(model: &Model) -> Vec<Report> {
    let mut out: Vec<Report> = Vec::new();
    for (program, p) in model.programs.iter().enumerate() {
        // Also tells the reports of this program from those of one in it.
        let other_at = |name: Option<Rc<Tree>>| name.and_then(|n| p.others.iter().position(|o| Rc::ptr_eq(&o.name_node, &n)));
        if !p.others.iter().any(|o| o.kind == "report") {
            continue;
        }
        for section in all_below(&p.node, "reportSection") {
            let mut is_own = false;
            for entry in section.children().into_iter().filter(|c| c.is_node()) {
                if entry.is_node_named("reportDescriptionEntry") {
                    let other = other_at(first_below(&entry, "reportName"));
                    is_own = other.is_some();
                    out.extend(other.map(|other| Report { program, other, entry, groups: Vec::new() }));
                } else if let (true, true, Some(report)) = (is_own, entry.is_node_named("reportGroupDescriptionEntry"), out.last_mut()) {
                    let is_first = entry.child_named("levelNumber").and_then(|l| text_of(&l).trim().parse::<u32>().ok()) == Some(1);
                    match report.groups.last_mut().filter(|_| !is_first) {
                        Some(group) => group.entries.push(entry),
                        None => report.groups.push(Group { other: other_at(entry.child_named("dataName")), of: type_of(&entry), entries: vec![entry] }),
                    }
                }
            }
        }
    }
    out
}

/// Gives the names of the REPORT SECTION their places ([`OtherName::in_report`]).
pub(crate) fn place_names(p: &mut Program, data_division: &Rc<Tree>) {
    for section in all_below(data_division, "reportSection") {
        let mut report = None;
        // The entries around the next one: the level of each, and its name if it has one.
        let mut open: Vec<(u32, Option<usize>)> = Vec::new();
        for entry in section.children().into_iter().filter(|c| c.is_node()) {
            let other_at = |name: Option<Rc<Tree>>| name.and_then(|n| p.others.iter().position(|o| Rc::ptr_eq(&o.name_node, &n)));
            if entry.is_node_named("reportDescriptionEntry") {
                report = other_at(first_below(&entry, "reportName"));
            } else if entry.is_node_named("reportGroupDescriptionEntry") {
                let level = entry.child_named("levelNumber").and_then(|l| text_of(&l).trim().parse().ok()).unwrap_or(1);
                open.retain(|(around, _)| *around < level);
                let other = other_at(entry.child_named("dataName"));
                if let (Some(report), Some(other)) = (report, other) {
                    let groups = open.iter().rev().filter_map(|(_, name)| *name).collect();
                    p.others[other].in_report = Some(InReport { report, groups, is_named: level == 1 || entry.has_child("sumClause") });
                }
                open.push((level, other));
            }
        }
    }
}

fn type_of(entry: &Rc<Tree>) -> Type {
    let words: Vec<String> = entry.child_named("reportGroupTypeClause").iter().flat_map(|c| c.child_tokens()).filter(counts).map(|t| t.text().to_uppercase()).collect();
    let is_final = words.iter().any(|w| w == "FINAL");
    let mut words = words.iter().map(|w| w.as_str()).filter(|w| !matches!(*w, "TYPE" | "IS"));
    match (words.next().unwrap_or_default(), words.next().unwrap_or_default()) {
        ("RH", _) | ("REPORT", "HEADING") => Type::ReportHeading,
        ("PH", _) | ("PAGE", "HEADING") => Type::PageHeading,
        ("CH", _) | ("CONTROL", "HEADING") => Type::ControlHeading,
        ("CF", _) | ("CONTROL", "FOOTING") if is_final => Type::LastFooting,
        ("CF", _) | ("CONTROL", "FOOTING") => Type::ControlFooting,
        ("PF", _) | ("PAGE", "FOOTING") => Type::PageFooting,
        ("RF", _) | ("REPORT", "FOOTING") => Type::ReportFooting,
        _ => Type::Detail,
    }
}

/// What the run does with a report at the entries of the REPORT SECTION, for the comparison of a run with the graph
/// (design/flow-trace.md).
pub struct Facts {
    pub program: ProgramId,
    /// The items in CONTROL, which GENERATE reads, with their programs.
    pub controls: Vec<(ProgramId, ItemId)>,
    /// The entries of all groups; the run does at the first one what is of no group.
    pub entries: Vec<Rc<Tree>>,
    /// Those of the groups of TYPE CONTROL FOOTING and REPORT FOOTING.
    pub footings: Vec<Rc<Tree>>,
    /// The entry of the report itself.
    pub entry: Rc<Tree>,
    /// Its name and those of its groups, one of which a GENERATE names, in upper case.
    pub names: Vec<String>,
    /// The statements in the USE BEFORE REPORTING sections for its groups, with the program of each.
    pub procedures: Vec<(ProgramId, Rc<Tree>)>,
}

/// Of each report of the programs.
pub fn facts(model: &Model) -> Vec<Facts> {
    let of_programs: Vec<HashMap<*const Tree, Target>> = model.programs.iter().map(targets).collect();
    let procedures = |r: &Report| {
        let mut out = Vec::new();
        for (id, p) in model.programs.iter().enumerate() {
            let is_of_report = |section: &&usize| {
                let clause = first_below(&p.procedures[**section].node, "beforeReportingDeclarative");
                let target = clause.and_then(|c| crate::texts::target_in(&of_programs[id], &c));
                matches!(target, Some(Target { program, definition: Definition::Other(o) }) if program == r.program && r.groups.iter().any(|g| g.other == Some(o)))
            };
            for &section in p.flow.declaratives.iter().filter(is_of_report) {
                let is_in = |s: &&crate::flow::Step| s.procedure.is_some_and(|x| x == section || p.procedures[x].section == Some(section));
                out.extend(p.flow.steps.iter().filter(is_in).filter_map(|s| if let StepKind::Statement(t) = &s.kind { Some((id, t.clone())) } else { None }));
            }
        }
        out
    };
    let of = |r: Report| {
        let mut controls = Vec::new();
        items_below(&r.entry.child_named("controlClause").into_iter().collect::<Vec<_>>(), &of_programs[r.program], &mut controls);
        let is_footing = |g: &&Group| matches!(g.of, Type::ControlFooting | Type::LastFooting | Type::ReportFooting);
        let entries = r.groups.iter().flat_map(|g| g.entries.clone()).collect();
        let footings = r.groups.iter().filter(is_footing).flat_map(|g| g.entries.clone()).collect();
        let others = &model.programs[r.program].others;
        let names = std::iter::once(r.other).chain(r.groups.iter().filter_map(|g| g.other)).map(|o| others[o].name.to_uppercase()).collect();
        Facts { program: r.program, controls, entries, footings, names, procedures: procedures(&r), entry: r.entry }
    };
    reports(model).into_iter().map(of).collect()
}

/// What the names in a program stand for.
pub(crate) fn targets(p: &Program) -> HashMap<*const Tree, Target> {
    let of = |r: &Reference| match r.outcome {
        Outcome::Resolved(t) => Some((Rc::as_ptr(&r.node), t)),
        _ => None,
    };
    p.references.iter().filter_map(of).collect()
}

/// The reports which GENERATE, INITIATE or TERMINATE names.
pub(crate) fn named<'a>(reports: &'a [Report], targets: &HashMap<*const Tree, Target>, statement: &Rc<Tree>) -> Vec<Named<'a>> {
    let mut out = Vec::new();
    // Its report-name is not a second name.
    for name in statement.children().iter().filter(|c| c.is_node() && !c.is_node_named("qualifier")) {
        let Some(Target { program, definition: Definition::Other(other) }) = crate::texts::target_in(targets, name) else { continue };
        for report in reports.iter().filter(|r| r.program == program) {
            let detail = report.groups.iter().position(|g| g.other == Some(other));
            if report.other == other || detail.is_some() {
                out.push(Named { report, detail });
            }
        }
    }
    out
}

/// The report whose PAGE-COUNTER or LINE-COUNTER a name is: that of its qualifier, the one in whose entries it is, or the only one.
pub(crate) fn of_counter<'a>(model: &Model, reports: &'a [Report], id: ProgramId, r: &Reference) -> Option<&'a Report> {
    let mut around = std::iter::successors(Some(id), |&q| model.programs[q].parent);
    if let Some(of) = r.qualifiers.first() {
        return around.find_map(|q| reports.iter().find(|x| x.program == q && x.name(model).eq_ignore_ascii_case(of)));
    }
    if let Some(own) = reports.iter().find(|x| x.program == id && x.has(&r.node)) {
        return Some(own);
    }
    let all: Vec<&Report> = around.map(|q| reports.iter().filter(|x| x.program == q).collect::<Vec<_>>()).find(|all| !all.is_empty())?;
    match all[..] {
        [one] => Some(one),
        _ => None,
    }
}

/// The items which the nodes name, also as subscripts and in conditions.
fn items_below(nodes: &[Rc<Tree>], targets: &HashMap<*const Tree, Target>, out: &mut Vec<(ProgramId, ItemId)>) {
    for node in nodes {
        if let Some(&Target { program, definition: Definition::Item(item) }) = targets.get(&Rc::as_ptr(node)) {
            out.push((program, item));
        }
        let inside: Vec<Rc<Tree>> = node.children().into_iter().filter(|c| c.is_node()).collect();
        items_below(&inside, targets, out);
    }
}

/// The addends of a SUM clause which a GENERATE adds: without UPON at each one, with it for the DETAIL named there. Sum counters
/// are no items and drop out.
fn addends(clause: &Rc<Tree>, detail: Option<usize>, targets: &HashMap<*const Tree, Target>, out: &mut Vec<(ProgramId, ItemId)>) {
    // For each SUM: its addends, and the names behind UPON.
    let mut sums: Vec<(Vec<Rc<Tree>>, Vec<Rc<Tree>>)> = Vec::new();
    let mut word = String::new();
    for c in clause.children() {
        if let Some(t) = c.token() {
            let text = t.text().to_uppercase();
            if text == "SUM" {
                sums.push(Default::default());
            }
            if matches!(text.as_str(), "SUM" | "UPON" | "RESET") {
                word = text;
            }
        } else if let Some(last) = sums.last_mut() {
            match word.as_str() {
                "SUM" => last.0.push(c),
                "UPON" => last.1.push(c),
                _ => {}
            }
        }
    }
    let is_detail = |n: &Rc<Tree>| detail.is_some() && crate::texts::target_in(targets, n).is_some_and(|t| matches!(t.definition, Definition::Other(o) if Some(o) == detail));
    for (items, upon) in sums {
        if upon.is_empty() || upon.iter().any(is_detail) {
            items_below(&items, targets, out);
        }
    }
}

/// The items which a statement reads for a report.
fn reads(named: &Named, is_generate: bool, targets: &HashMap<*const Tree, Target>) -> Vec<(ProgramId, ItemId)> {
    let report = named.report;
    let clause = |name: &str| report.entry.child_named(name).into_iter().collect::<Vec<_>>();
    let (mut out, mut controls) = (Vec::new(), Vec::new());
    items_below(&clause("codeClause"), targets, &mut out);
    items_below(&clause("controlClause"), targets, &mut controls);
    if is_generate {
        out.extend(controls.iter().copied());
    }
    // "As though a GENERATE data-name statement were being executed", if there is one DETAIL (HRLHLHRWRI11, rule 11).
    let mut details = report.groups.iter().filter(|g| g.of == Type::Detail);
    let only = details.next().filter(|_| details.next().is_none()).and_then(|g| g.other);
    let detail = named.detail.map_or(only, |i| report.groups[i].other);
    for (i, group) in report.groups.iter().enumerate() {
        let sums = group.entries.iter().filter_map(|e| e.child_named("sumClause"));
        if is_generate {
            sums.for_each(|c| addends(&c, detail, targets, &mut out));
        }
        if !presents(named, is_generate, i) {
            continue;
        }
        let mut of_group = Vec::new();
        for entry in &group.entries {
            let of_names = |c: &Rc<Tree>| c.is_node() && !matches!(c.name(), Some("sumClause" | "reportGroupTypeClause"));
            let clauses: Vec<Rc<Tree>> = entry.children().into_iter().filter(of_names).collect();
            items_below(&clauses, targets, &mut of_group);
        }
        // At the end these groups get the values of the controls which the last GENERATE has saved (HRLHLHRWRI11).
        let has_saved = !is_generate && matches!(group.of, Type::ControlFooting | Type::LastFooting | Type::ReportFooting);
        out.extend(of_group.into_iter().filter(|x| !has_saved || !controls.contains(x)));
    }
    let mut seen = HashSet::new();
    out.retain(|x| seen.insert(*x));
    out
}

/// Whether a statement can present a group. GENERATE of a report presents no DETAIL.
fn presents(named: &Named, is_generate: bool, group: usize) -> bool {
    match named.report.groups[group].of {
        Type::Detail => is_generate && named.detail == Some(group),
        Type::ReportHeading | Type::ControlHeading => is_generate,
        Type::LastFooting | Type::ReportFooting => !is_generate,
        Type::PageHeading | Type::PageFooting | Type::ControlFooting => true,
    }
}

/// The groups with a USE BEFORE REPORTING, by their program and name.
fn with_procedures(model: &Model, targets: &[HashMap<*const Tree, Target>]) -> HashSet<(ProgramId, usize)> {
    let mut out = HashSet::new();
    for (p, targets) in model.programs.iter().zip(targets) {
        for &section in &p.flow.declaratives {
            let clause = first_below(&p.procedures[section].node, "beforeReportingDeclarative");
            if let Some(Target { program, definition: Definition::Other(o) }) = clause.and_then(|c| crate::texts::target_in(targets, &c)) {
                out.insert((program, o));
            }
        }
    }
    out
}

/// The uses of the statements for reports, with the program which has the item, and the statements which perform a USE BEFORE
/// REPORTING: the way through it is not followed.
pub(crate) fn uses(model: &Model) -> (Vec<(ProgramId, Use)>, Vec<(ProgramId, Rc<Tree>)>) {
    let (mut found, mut untold) = (Vec::new(), Vec::new());
    let reports = reports(model);
    if reports.is_empty() {
        return (found, untold);
    }
    let targets: Vec<HashMap<*const Tree, Target>> = model.programs.iter().map(targets).collect();
    let performed = with_procedures(model, &targets);
    for (id, p) in model.programs.iter().enumerate() {
        for (step, s) in p.flow.steps.iter().enumerate() {
            let Some((statement, kind)) = of_reports(&s.kind) else { continue };
            let is_generate = kind.is_node_named("generateStatement");
            if kind.is_node_named("initiateStatement") {
                continue;
            }
            for named in named(&reports, &targets[id], &kind) {
                let report = named.report;
                let of_step = |(owner, item): (ProgramId, ItemId)| (owner, Use { implicit: true, ..use_of(id, item, Access::Read, &kind, step) });
                found.extend(reads(&named, is_generate, &targets[report.program]).into_iter().map(of_step));
                // The procedure of a DETAIL is performed for GENERATE of the report too (rule 11b).
                let is_done = |i: usize| presents(&named, is_generate, i) || is_generate && named.detail.is_none() && report.groups[i].of == Type::Detail;
                let has_procedure = |g: &Group| g.other.is_some_and(|o| performed.contains(&(report.program, o)));
                if report.groups.iter().enumerate().any(|(i, g)| is_done(i) && has_procedure(g)) {
                    untold.push((id, statement.clone()));
                }
            }
        }
    }
    (found, untold)
}

/// The statement of a step and what is in it, if it is one for reports.
fn of_reports(kind: &StepKind) -> Option<(Rc<Tree>, Rc<Tree>)> {
    let StepKind::Statement(statement) = kind else { return None };
    let kind = statement.children().into_iter().find(|c| c.is_node())?;
    matches!(kind.name(), Some("generateStatement" | "initiateStatement" | "terminateStatement")).then(|| (statement.clone(), kind))
}

/// What the statements of a program do with the counters of a report: `(report, counter, access, may keep, statement, step)`.
/// INITIATE sets them; the others go on from them and change them only with a line or a page.
pub(crate) fn of_counters<'a>(reports: &'a [Report], p: &Program) -> Vec<(&'a Report, &'static str, Access, bool, Rc<Tree>, StepId)> {
    let mut out = Vec::new();
    if reports.is_empty() {
        return out;
    }
    let targets = targets(p);
    for (step, s) in p.flow.steps.iter().enumerate() {
        let Some((_, kind)) = of_reports(&s.kind) else { continue };
        let is_initiate = kind.is_node_named("initiateStatement");
        for named in named(reports, &targets, &kind) {
            for counter in ["PAGE-COUNTER", "LINE-COUNTER"] {
                if !is_initiate {
                    out.push((named.report, counter, Access::Read, false, kind.clone(), step));
                }
                out.push((named.report, counter, Access::Write, !is_initiate, kind.clone(), step));
            }
        }
    }
    out
}
