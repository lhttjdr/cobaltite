//! Files (group `lint.file`).

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_semantics::flow::{StepId, StepKind};
use cobaltite_semantics::{Access, Definition, ItemId, Model, Outcome, Program, Target, Use};

use crate::Settings;

/// An input-output statement of a file with `FILE STATUS`, after which no reachable statement
/// tests the status before the next input-output statement on the file. ISO/IEC 1989:2002, 9.1.13
/// and 12.3.4.7: the I-O status is set by `CLOSE`, `DELETE`, `OPEN`, `READ`, `REWRITE`, `START`,
/// `UNLOCK` and `WRITE`, and the `FILE STATUS` item has it. Style: the status is not tested.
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

/// The data item of the `FILE STATUS` clause of a `SELECT` statement, if it is of this program.
fn status_item(p: &Program, id: usize, select: &Rc<Tree>) -> Option<ItemId> {
    let clause = first_below(select, "fileStatusClause")?;
    let name = first_below(&clause, "qualifiedDataName")?.child_named("dataName")?;
    let reference = p.references.iter().find(|r| Rc::ptr_eq(&r.node, &name))?;
    let item_of = |t: &Target| match (t.program == id, t.definition) {
        (true, Definition::Item(i)) => Some(i),
        _ => None,
    };
    match &reference.outcome {
        Outcome::Resolved(t) => item_of(t),
        Outcome::Ambiguous(all) => all.iter().find_map(item_of),
        _ => None,
    }
}

/// Whether a use of the status item is a test of it: in a condition, or the subject of `EVALUATE`.
fn is_test(u: &Use) -> bool {
    u.access != Access::Write
        && ["condition", "subject", "until"].iter().any(|name| u.node.ancestor(name).is_some())
}

/// Whether the statement of `node` is one which reads or writes a file of `file`.
fn names_file(p: &Program, target: &Target, file: usize) -> bool {
    match target.definition {
        Definition::File(f) => f == file,
        Definition::Item(i) => p.items[p.record_of(i)].file == Some(file),
        _ => false,
    }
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
        // The flow step of each statement node of the program.
        let mut steps: HashMap<*const Tree, StepId> = HashMap::new();
        for (s, step) in flow.steps.iter().enumerate() {
            if let StepKind::Statement(node) = &step.kind {
                steps.insert(Rc::as_ptr(node), s);
            }
        }
        for (file, f) in p.files.iter().enumerate() {
            let Some(select) = &f.select else { continue };
            let Some(status) = status_item(p, id, select) else { continue };
            // The statements which read or write the file.
            let mut io: Vec<StepId> = Vec::new();
            for r in &p.references {
                let targets: Vec<&Target> = match &r.outcome {
                    Outcome::Resolved(t) => vec![t],
                    Outcome::Ambiguous(all) => all.iter().collect(),
                    _ => Vec::new(),
                };
                if !targets.iter().any(|t| t.program == id && names_file(p, t, file)) {
                    continue;
                }
                let Some(statement) = r.node.ancestor("statement") else { continue };
                if let Some(&s) = steps.get(&Rc::as_ptr(&statement)) {
                    if !io.contains(&s) {
                        io.push(s);
                    }
                }
            }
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
            // Whether a test of the status comes before the next overwrite on some path.
            let checked_after = |from: StepId| -> bool {
                let mut seen = HashSet::new();
                let mut todo: Vec<StepId> = flow.steps[from].next.clone();
                while let Some(s) = todo.pop() {
                    if !reach.steps[s] || !seen.insert(s) {
                        continue;
                    }
                    if overwrites.contains(&s) {
                        continue;
                    }
                    if tested.contains(&s) {
                        return true;
                    }
                    todo.extend(flow.steps[s].next.iter().copied());
                }
                false
            };
            let status_name = p.items[status].name.clone().unwrap_or_else(|| "FILE STATUS".into());
            for s in io {
                if !reach.steps[s] || checked_after(s) {
                    continue;
                }
                let StepKind::Statement(node) = &flow.steps[s].kind else { continue };
                let verb = first_word(node);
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
