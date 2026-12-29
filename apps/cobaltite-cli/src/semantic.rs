//! Text output of the semantic model: record layouts and problems.

use std::collections::BTreeSet;
use std::path::Path;
use std::rc::Rc;

use cobaltite_core::data::{DialectUse, Position};
use cobaltite_core::trees::Tree;
use cobaltite_parser::Words;
use cobaltite_semantics::calls::{link, summarize, Finding, Unit};
use cobaltite_semantics::flow::StepKind;
use cobaltite_semantics::{Access, Certainty, Model, Program};

/// `file:line:column`, where the file may be a copybook.
pub fn place(source: &Path, node: &Tree) -> String {
    match node.start_position() {
        None => source.display().to_string(),
        Some(p) => position(source, &p),
    }
}

fn position(source: &Path, p: &Position) -> String {
    let file = p.resource_name().map(|r| r.to_string()).unwrap_or_else(|| source.display().to_string());
    format!("{}:{}:{}", file, p.linenumber, p.position_in_line)
}

/// One line per problem; gives the lines, and how many are certain. The refusal of a point of behaviour no manual
/// settles is told as `run` and the line endings tell it: its place and its text, which starts with its code.
pub fn problems(source: &Path, model: &Model) -> (Vec<String>, usize) {
    let issues = || model.programs.iter().flat_map(|p| &p.issues);
    let line = |i: &cobaltite_semantics::Issue| match is_point(i.certainty, &i.text) {
        true => format!("{}: {}", place(source, &i.node), i.text),
        false => issue_line(&place(source, &i.node), i.certainty, i.id, &i.text),
    };
    (issues().map(line).collect(), issues().filter(|i| i.certainty == Certainty::Sure).count())
}

/// Whether a problem is the refusal of a point of behaviour no manual settles: certain, with the code of the point in
/// its text, as `Refusal::with` writes it (`cobaltite_semantics::invoked`, UCA017).
fn is_point(certainty: Certainty, text: &str) -> bool {
    certainty == Certainty::Sure && cobaltite_rules::unspecified::registry().named_in(text).is_some()
}

/// The point and the level `policy` asked for, if a problem is the refusal of a point (see [`problems`]): `check
/// --json` gives it as an error of kind `unspecified` with the code as its ID (docs/using/json.md).
pub fn refused_point(certainty: Certainty, text: &str, policy: &cobaltite_rules::unspecified::Policy) -> Option<(&'static cobaltite_rules::unspecified::Point, cobaltite_rules::unspecified::Level)> {
    let point = cobaltite_rules::unspecified::registry().named_in(text).filter(|_| is_point(certainty, text))?;
    crate::unspecified::refusal_of(&point.code, policy)
}

/// `file:line:column: kind: text`; with the ID of its rule after a remark (docs/using/lint.md).
pub fn issue_line(place: &str, certainty: Certainty, id: &str, text: &str) -> String {
    match certainty {
        Certainty::Sure => format!("{place}: problem: {text}"),
        Certainty::Unsure => format!("{place}: uncertain: {text}"),
        Certainty::Remark => format!("{place}: remark: {text} [{}]", cobaltite_lint::rule(id).map_or(id, |r| r.code)),
    }
}

/// What is needed of a file for [`call_problems`].
pub fn units(source: &Path, model: &Model) -> Vec<Unit<String>> {
    summarize(model).iter().map(|u| u.at(&|n| place(source, n))).collect()
}

/// The problems of all programs: how certain, where, and what.
pub fn issues(model: &Model) -> impl Iterator<Item = (Certainty, &'static str, &Rc<Tree>, &str)> {
    model.programs.iter().flat_map(|p| &p.issues).map(|i| (i.certainty, i.id, &i.node, i.text.as_str()))
}

/// As [`units`], with places as `place` gives them.
pub fn units_at<P>(model: &Model, place: &dyn Fn(&Rc<Tree>) -> P) -> Vec<Unit<P>> {
    summarize(model).iter().map(|u| u.at(place)).collect()
}

/// For `check --for`: the settings of the linter count for the CALLs of routines of the library which Cobaltite does not
/// have, as these end the run of a command which was asked about: a CALL is not told where the rule is off or a comment
/// allows it. Gives the severity of the rule.
pub fn library_severity(tree: &Rc<Tree>, model: &Model, units: &mut [Unit<serde_json::Value>], settings: &cobaltite_lint::Settings) -> cobaltite_lint::Severity {
    let rule = cobaltite_semantics::remarks::LIBRARY_ROUTINE;
    let severity = settings.severity(rule);
    let mut suppressions = cobaltite_lint::Suppressions::of(tree, model);
    // The units are those of the programs, in their order.
    for (unit, p) in units.iter_mut().zip(&model.programs) {
        for (told, call) in unit.calls.iter_mut().zip(&p.calls) {
            let is_allowed = cobaltite_lint::Place::of_node(&call.place).is_some_and(|at| suppressions.allows(rule, &at));
            told.tells_library &= severity != cobaltite_lint::Severity::Off && !is_allowed;
        }
        for (told, set) in unit.addressed.iter_mut().zip(&p.addressed) {
            let is_allowed = cobaltite_lint::Place::of_node(&set.place).is_some_and(|at| suppressions.allows(rule, &at));
            told.tells_library &= severity != cobaltite_lint::Severity::Off && !is_allowed;
        }
    }
    severity
}

/// A problem for `check --json` (docs/using/json.md): a certain one is an error, an uncertain one a
/// warning, a remark an info.
pub fn json_finding(certainty: Certainty, id: &str, text: &str, position: serde_json::Value) -> serde_json::Value {
    let (severity, kind) = match certainty {
        Certainty::Sure => ("error", "problem"),
        Certainty::Unsure => ("warning", "uncertain"),
        Certainty::Remark => ("info", "remark"),
    };
    // A remark is a finding of a rule of the linter: its code, and its name, group and source.
    match cobaltite_lint::rule(id).filter(|_| certainty == Certainty::Remark) {
        Some(r) => serde_json::json!({ "severity": severity, "kind": kind, "id": r.code, "name": r.id, "group": r.group(), "source": r.source, "text": text, "position": position }),
        None => serde_json::json!({ "severity": severity, "kind": kind, "id": id, "text": text, "position": position }),
    }
}

/// As [`problems`], for the calls between the programs of all files.
pub fn call_problems(files: &[Vec<Unit<String>>]) -> (Vec<String>, usize) {
    let found: Vec<Finding<String>> = link(files).into_iter().flatten().collect();
    let certain = found.iter().filter(|f| f.certainty == Certainty::Sure).count();
    (found.iter().map(|f| issue_line(&f.place, f.certainty, f.id, &f.text)).collect(), certain)
}

/// A line for text the grammar does not know: where, in which node, and what.
pub fn unknown(source: &Path, what: &cobaltite_semantics::NotUnderstood) -> String {
    let at = match what.tokens.first().map(|t| t.start()) {
        None => source.display().to_string(),
        Some(p) => position(source, p),
    };
    format!("{}: {}: {}", at, what.within.name().unwrap_or_default(), what.text())
}

/// A line for syntax which not all dialects have: where, who has it, in which
/// rule of the grammar, and the word it starts with.
pub fn dialect_use(source: &Path, u: &DialectUse, words: &Words) -> String {
    let t = words.starting_with(&u.first);
    format!("{}: {}: {}: {}", position(source, t.start()), u.mark, u.mark.rule, t.text())
}

/// Where control goes from each section and paragraph of a program.
pub fn flow(p: &Program) -> String {
    let flow = &p.flow;
    let reach = flow.reach();
    let mut out = format!("PROGRAM {}\n", p.name);
    if !flow.complete {
        out.push_str("  (not complete: some text or names are missing, or were not understood)\n");
    }
    // First for the statements before any section or paragraph.
    for at in std::iter::once(None).chain((0..p.procedures.len()).map(Some)) {
        let (mut performs, mut goes_to, mut reached) = (BTreeSet::new(), BTreeSet::new(), false);
        let (mut ends, mut any) = (false, false);
        for (step, &reachable) in flow.steps.iter().zip(&reach.steps).filter(|(s, _)| s.procedure == at) {
            reached |= reachable;
            match step.kind {
                StepKind::Perform { first, last } => {
                    any = true;
                    performs.insert((first, last));
                }
                StepKind::Statement(ref s) => {
                    let jumps = ["goToStatement", "resumeStatement", "execSQLStatement", "execCICSStatement"];
                    let jumps = jumps.iter().any(|n| s.has_child(n));
                    any = true;
                    ends |= step.next.is_empty();
                    for &n in &step.next {
                        match flow.steps[n].kind {
                            // Otherwise it is only the next one.
                            StepKind::Start(i) if jumps => {
                                goes_to.insert(i);
                            }
                            _ => {}
                        }
                    }
                }
                _ => {}
            }
        }
        let (indent, title) = match at {
            None if !any => continue,
            None => ("  ", "(start)".to_string()),
            Some(i) if p.procedures[i].is_section => ("  ", format!("{} SECTION", p.procedures[i].name)),
            Some(i) if p.procedures[i].section.is_some() => ("    ", p.procedures[i].name.clone()),
            Some(i) => ("  ", p.procedures[i].name.clone()),
        };
        out.push_str(&format!("{indent}{title}{}\n", if reached || !flow.complete { "" } else { "  (never executed)" }));
        let name = |i: usize| p.procedures[i].name.as_str();
        for (first, last) in performs {
            let thru = if first == last { String::new() } else { format!(" THRU {}", name(last)) };
            out.push_str(&format!("{indent}  performs {}{}\n", name(first), thru));
        }
        for i in goes_to {
            out.push_str(&format!("{indent}  goes to {}\n", name(i)));
        }
        if at.is_some_and(|i| reach.falls_through[i]) {
            for &n in &flow.steps[flow.procedures[at.unwrap_or_default()].1].next {
                match flow.steps[n].kind {
                    StepKind::Start(i) => out.push_str(&format!("{indent}  falls through to {}\n", name(i))),
                    StepKind::Finish => ends = true,
                    _ => {}
                }
            }
        }
        if ends {
            out.push_str(&format!("{indent}  can end the program\n"));
        }
    }
    out
}

/// The lines where each data item is used. Those of a group are not repeated
/// for the items in it.
pub fn uses(p: &Program) -> String {
    let mut out = format!("PROGRAM {}\n", p.name);
    for (id, depth) in p.outline() {
        let lines = |wanted: &[Access]| {
            let found = p.uses.iter().filter(|u| u.item == id && !u.implicit && wanted.contains(&u.access));
            let found: BTreeSet<i32> = found.filter_map(|u| u.node.start_position()).map(|p| p.linenumber as i32).collect();
            found.iter().map(|l| l.to_string()).collect::<Vec<_>>().join(" ")
        };
        let item = &p.items[id];
        let name = item.name.as_deref().unwrap_or("FILLER");
        let mut line = format!("  {:<42}", format!("{}{:02} {}", "  ".repeat(depth), item.level, name));
        let columns: [(&str, &[Access]); 4] = [
            ("set", &[Access::Write, Access::Update, Access::ReadWrite]),
            ("used", &[Access::Read, Access::ReadWrite]),
            ("set or used", &[Access::Any]),
            ("length used", &[Access::Length]),
        ];
        for (title, wanted) in columns {
            let found = lines(wanted);
            if !found.is_empty() {
                line.push_str(&format!("  {title}: {found}"));
            }
        }
        out.push_str(line.trim_end());
        out.push('\n');
    }
    out
}

const HEADER: &str = "  offset  length  occurs  item";

/// The layout of all records of a program.
pub fn layout(p: &Program) -> String {
    let mut out = format!("PROGRAM {}\n{}\n", p.name, HEADER);
    for (id, depth) in p.outline() {
        let item = &p.items[id];
        let (is_offset_untold, is_length_untold) = p.untold_layout(id);
        let (offset, length, occurs) = match item.layout {
            None => ("?".into(), "?".into(), String::new()),
            Some(l) => (
                // After OCCURS UNBOUNDED no place is the last one, and a group with it has no greatest length.
                match () {
                    _ if p.is_after_unbounded(id) => "*".into(),
                    _ if is_offset_untold => "?".into(),
                    _ => format!("{}{}{}", l.offset, if l.moves { "~" } else { "" }, if l.assumed { "!" } else { "" }),
                },
                match () {
                    _ if p.is_unbounded_group(id) => "*".into(),
                    _ if is_length_untold => "?".into(),
                    _ => l.size.to_string(),
                },
                match item.occurs {
                    Some(o) if o.unbounded => "*".into(),
                    Some(_) => l.occurrences.to_string(),
                    None => String::new(),
                },
            ),
        };
        let name = item.name.as_deref().unwrap_or("FILLER");
        let head =
            format!("{:>8}{:>8}{:>8}  {}{:02} {}", offset, length, occurs, "  ".repeat(depth), item.level, name);
        out.push_str(format!("{:<58} {}", head, p.clauses(id)).trim_end());
        out.push('\n');
    }
    out
}
