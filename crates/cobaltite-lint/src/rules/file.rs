//! Files (group `lint.file`).

use std::collections::HashSet;
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_semantics::flow::{StepId, StepKind};
use cobaltite_semantics::{Access, Definition, ItemId, Model, Outcome, Program, Reference, Target, Use};

use crate::Settings;

/// An input-output statement of a file with `FILE STATUS`, after which no reachable statement
/// tests the status before the next input-output statement on the file. ISO/IEC FCD 1989:2001
/// (COBOL 2002), 9.1.13 and 12.3.4.7: the I-O status is set by `CLOSE`, `DELETE`, `OPEN`, `READ`,
/// `REWRITE`, `START`, `UNLOCK` and `WRITE`, and the `FILE STATUS` item has it. Style: the status
/// is not tested.
pub const STATUS_UNCHECKED: &str = "lint.file.status-unchecked";

fn first_below(node: &Rc<Tree>, name: &str) -> Option<Rc<Tree>> {
    if node.is_node_named(name) {
        return Some(node.clone());
    }
    node.children().into_iter().find_map(|c| first_below(&c, name))
}

/// The first word of a node in upper case.
fn first_word(node: &Rc<Tree>) -> String {
    let text: String = node.tokens().iter().map(|t| t.text()).collect();
    text.trim_start().chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '-').collect::<String>().to_uppercase()
}

/// The verb of an input-output statement node which sets the I-O status.
fn io_verb(node: &Rc<Tree>) -> Option<&'static str> {
    match node.name()? {
        "openStatement" => Some("OPEN"),
        "closeStatement" => Some("CLOSE"),
        "readStatement" => Some("READ"),
        "writeStatement" => Some("WRITE"),
        "rewriteStatement" => Some("REWRITE"),
        "deleteStatement" | "deleteFileStatement" => Some("DELETE"),
        "startStatement" => Some("START"),
        "unlockStatement" => Some("UNLOCK"),
        _ => None,
    }
}

/// The data item of the `FILE STATUS` clause of a `SELECT` statement, if it is of this program.
fn status_item(p: &Program, id: usize, select: &Rc<Tree>) -> Option<ItemId> {
    let clause = first_below(select, "fileStatusClause")?;
    let name = first_below(&clause, "dataName")?;
    let item_of = |t: &Target| match (t.program == id, t.definition) {
        (true, Definition::Item(i)) => Some(i),
        _ => None,
    };
    let outcome_item = |r: &Reference| match &r.outcome {
        Outcome::Resolved(t) => item_of(t),
        Outcome::Ambiguous(all) => all.iter().find_map(item_of),
        _ => None,
    };
    // The reference of the name, or any reference of the clause (a qualified name).
    if let Some(i) = p.references.iter().find(|r| Rc::ptr_eq(&r.node, &name)).and_then(outcome_item) {
        return Some(i);
    }
    if let Some(i) = p
        .references
        .iter()
        .filter(|r| r.node.ancestor("fileStatusClause").is_some_and(|a| Rc::ptr_eq(&a, &clause)))
        .find_map(outcome_item)
    {
        return Some(i);
    }
    // By its name, if only one item of the program has it.
    let wanted = first_word(&name);
    let mut own = p.items.iter().enumerate().filter(|(_, item)| item.name.as_deref() == Some(wanted.as_str())).map(|(i, _)| i);
    let first = own.next()?;
    own.next().is_none().then_some(first)
}

/// Whether a use of the status item is a test of it: in a condition, or the subject of `EVALUATE`.
fn is_test(u: &Use) -> bool {
    u.access != Access::Write
        && ["condition", "subject", "until"].iter().any(|name| u.node.ancestor(name).is_some())
}

/// The files which the statement `wrapper` reads or writes: it is an input-output statement, and
/// its own operands (not those of the statements nested in it) name a file or a record of it.
fn io_files(p: &Program, id: usize, wrapper: &Rc<Tree>) -> Option<(&'static str, HashSet<usize>)> {
    let inner = wrapper.children().into_iter().find(|c| c.is_node())?;
    let verb = io_verb(&inner)?;
    let mut files = HashSet::new();
    for r in &p.references {
        if !r.node.ancestor("statement").is_some_and(|a| Rc::ptr_eq(&a, wrapper)) {
            continue;
        }
        let targets: Vec<&Target> = match &r.outcome {
            Outcome::Resolved(t) => vec![t],
            Outcome::Ambiguous(all) => all.iter().collect(),
            _ => Vec::new(),
        };
        for t in targets.into_iter().filter(|t| t.program == id) {
            let file = match t.definition {
                Definition::File(f) => Some(f),
                Definition::Item(i) => p.items[p.record_of(i)].file,
                _ => None,
            };
            if let Some(f) = file.filter(|&f| f < p.files.len()) {
                files.insert(f);
            }
        }
    }
    Some((verb, files))
}

/// Input-output statements, of the files which have a `FILE STATUS`, which no reachable statement
/// tests the status after before the next input-output.
fn unchecked_files(model: &Model, found: &mut Vec<(&'static str, Rc<Tree>, String)>) {
    for (id, p) in model.programs.iter().enumerate() {
        let flow = &p.flow;
        if !flow.complete || flow.entries.is_empty() || !p.gaps.is_empty() {
            continue;
        }
        let reach = flow.reach();
        // The input-output steps of each file, with their statement and verb.
        let mut io_of_file: Vec<Vec<(StepId, Rc<Tree>, &'static str)>> = vec![Vec::new(); p.files.len()];
        for (s, step) in flow.steps.iter().enumerate() {
            let StepKind::Statement(wrapper) = &step.kind else { continue };
            let Some((verb, files)) = io_files(p, id, wrapper) else { continue };
            for f in files {
                io_of_file[f].push((s, wrapper.clone(), verb));
            }
        }
        for (file, f) in p.files.iter().enumerate() {
            let Some(select) = &f.select else { continue };
            let Some(status) = status_item(p, id, select) else { continue };
            let io = &io_of_file[file];
            if io.is_empty() {
                continue;
            }
            // The steps which overwrite the status item, and those which test it.
            let mut overwrites: HashSet<StepId> = HashSet::new();
            let mut tested: HashSet<StepId> = HashSet::new();
            for u in p.uses.iter().filter(|u| u.program == id && u.item == status) {
                let Some(step) = u.step else { continue };
                if u.implicit && u.access == Access::Write {
                    overwrites.insert(step);
                } else if is_test(u) {
                    tested.insert(step);
                }
            }
            // Whether a test of the status comes before the next overwrite on some path, also
            // inside the range of a PERFORM (`boundary` is the last procedure of that range).
            let checked_after = |from: StepId| -> bool {
                let mut seen: HashSet<(StepId, Option<usize>)> = HashSet::new();
                let mut todo: Vec<(StepId, Option<usize>)> = flow.steps[from].next.iter().map(|&s| (s, None)).collect();
                while let Some((s, boundary)) = todo.pop() {
                    if !reach.steps[s] || !seen.insert((s, boundary)) {
                        continue;
                    }
                    match &flow.steps[s].kind {
                        StepKind::End(p) if Some(*p) == boundary => continue,
                        StepKind::Perform { first, last } => {
                            if let Some(&(start, _)) = flow.procedures.get(*first) {
                                todo.push((start, Some(*last)));
                            }
                        }
                        _ => {}
                    }
                    if overwrites.contains(&s) {
                        continue;
                    }
                    if tested.contains(&s) {
                        return true;
                    }
                    todo.extend(flow.steps[s].next.iter().map(|&n| (n, boundary)));
                }
                false
            };
            let status_name = p.items[status].name.clone().unwrap_or_else(|| "FILE STATUS".into());
            for &(s, ref node, verb) in io {
                if !reach.steps[s] || checked_after(s) {
                    continue;
                }
                let text = format!("{verb} of file {} has no test of FILE STATUS {status_name} which control reaches after it", f.name);
                found.push((STATUS_UNCHECKED, node.clone(), text));
            }
        }
    }
}

/// What the rules of this group find in the model.
pub(super) fn model_rules(model: &Model, _settings: &Settings, found: &mut Vec<(&'static str, Rc<Tree>, String)>) {
    unchecked_files(model, found);
}
