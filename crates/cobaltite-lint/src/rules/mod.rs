//! The rules of the linter which look at the syntax tree and the model (docs/using/lint.md). Each group
//! has a file of its own; the table of all rules (`RULES`) is in the parent, `lib.rs`, and is the
//! only place where the groups meet.

pub mod cics;
pub mod copy;
pub mod data;
pub mod file;
pub mod flow;
pub mod meta;
pub mod names;
pub mod scope;
pub mod size;
pub mod sql;
pub mod style;

pub use cics::{HANDLE_AFTER_COMMAND, RESP2_WITHOUT_RESP, RESP_UNCHECKED};
pub use copy::COPY_REPLACING_CLASH;
pub use data::UNREFERENCED;
pub use file::STATUS_UNCHECKED;
pub use flow::{ALTER, FALL_THROUGH, GO_TO, GO_TO_OUT_OF_RANGE, REPEATED_WHEN};
pub use meta::{BAD_ALLOW, UNUSED_ALLOW};
pub use names::DUPLICATE_PROCEDURE;
pub use scope::{EXIT_PROGRAM_MAIN, IMPLICIT_END, MAIN_NO_STOP_RUN, MISSING_END_PROGRAM};
pub use size::{NESTING, PARAGRAPH};
pub use sql::{HOST_LENGTH, IDENTIFICATION_AREA, NO_WHERE, SELECT_STAR, UNCHECKED};
pub use style::{EVALUATE_NO_OTHER, MAGIC_NUMBER};

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use cobaltite_core::data::{Tag, TokenRef};
use cobaltite_core::trees::Tree;
use cobaltite_semantics::flow::{Flow, Reach, StepId, StepKind};
use cobaltite_semantics::{Access, ItemId, Model, Procedure, Program, Use};

use crate::Settings;

/// What the rules which look at the tree find in it: the rule, the node and the text.
pub fn find(tree: &Rc<Tree>, settings: &Settings) -> Vec<(&'static str, Rc<Tree>, String)> {
    let mut found = Vec::new();
    flow::find(tree, settings, &mut found);
    scope::find(tree, settings, &mut found);
    sql::find(tree, settings, &mut found);
    style::find(tree, settings, &mut found);
    size::find(tree, settings, &mut found);
    cics::find(tree, settings, &mut found);
    found
}

/// What the rules which look at the model find in it: the rule, the node and the text. `schema` is the
/// database, for the rules which need one.
pub fn model_rules(model: &Model, settings: &Settings, schema: Option<&mut dyn crate::Schema>) -> Result<Vec<(&'static str, Rc<Tree>, String)>, String> {
    let mut found = Vec::new();
    flow::fall_through(model, &mut found);
    data::model_rules(model, settings, &mut found);
    size::model_rules(model, settings, &mut found);
    sql::model_rules(model, settings, schema, &mut found)?;
    flow::go_to_out_of_range(model, &mut found);
    copy::model_rules(model, settings, &mut found);
    file::model_rules(model, settings, &mut found);
    cics::model_rules(model, settings, &mut found);
    scope::model_rules(model, settings, &mut found);
    names::model_rules(model, settings, &mut found);
    Ok(found)
}

/// What to do after a step, for [`walk`].
#[derive(PartialEq)]
enum Next {
    On,
    /// Not past this step.
    Stop,
    /// The answer is found.
    Found,
}

/// Follows control from `starts`, each with the range of the PERFORM which executes it, if that is known. `visit` gets each step
/// which control can reach, with that range. It goes into what a PERFORM executes and comes back from its end to that PERFORM;
/// an end of a range reached from further in, by a GO TO, returns too, as in `Flow::reach`. Without a range it is the main line, or,
/// with `can_be_performed`, a place which any PERFORM can have brought control to: from the end of a section or paragraph it goes
/// to what follows, if control can, and back to each PERFORM which ends there. Whether `visit` found something.
fn walk(flow: &Flow, reach: &Reach, starts: &[(Option<(usize, usize)>, StepId)], can_be_performed: bool, visit: &mut dyn FnMut(Option<(usize, usize)>, StepId) -> Next) -> bool {
    /// What one PERFORM executes; the first is without a PERFORM.
    #[derive(Default)]
    struct Frame {
        range: Option<(usize, usize)>,
        has_returned: bool,
        /// The PERFORMs which wait for its end, with the frame each is in.
        waiting: Vec<(usize, StepId)>,
    }
    let mut frames = vec![Frame::default()];
    let mut numbers: HashMap<(usize, usize), usize> = HashMap::new();
    let mut seen: HashSet<(usize, StepId)> = HashSet::new();
    let mut todo: Vec<(usize, StepId)> = Vec::new();
    // The sections and paragraphs whose end was reached in a frame of which it is not the end.
    let mut passed: HashSet<usize> = HashSet::new();
    for &(range, step) in starts {
        let frame = range.map_or(0, |r| {
            *numbers.entry(r).or_insert_with(|| {
                frames.push(Frame { range: Some(r), ..Frame::default() });
                frames.len() - 1
            })
        });
        todo.push((frame, step));
    }
    while let Some((frame, step)) = todo.pop() {
        if !reach.steps[step] || !seen.insert((frame, step)) {
            continue;
        }
        match visit(frames[frame].range, step) {
            Next::On => {}
            Next::Stop => continue,
            Next::Found => return true,
        }
        let follow = |todo: &mut Vec<(usize, StepId)>, frame: usize, step: StepId| todo.extend(flow.steps[step].next.iter().map(|&n| (frame, n)));
        match flow.steps[step].kind {
            StepKind::Perform { first, last } => {
                let inner = *numbers.entry((first, last)).or_insert_with(|| {
                    frames.push(Frame { range: Some((first, last)), ..Frame::default() });
                    frames.len() - 1
                });
                frames[inner].waiting.push((frame, step));
                if frames[inner].has_returned || passed.contains(&last) {
                    follow(&mut todo, frame, step);
                }
                todo.push((inner, flow.procedures[first].0));
            }
            StepKind::End(p) if frames[frame].range.is_some_and(|(_, last)| last == p) => {
                frames[frame].has_returned = true;
                for &(outer, perform) in &frames[frame].waiting {
                    follow(&mut todo, outer, perform);
                }
            }
            StepKind::End(p) => {
                passed.insert(p);
                for f in frames.iter().filter(|f| f.range.is_some_and(|(_, last)| last == p)) {
                    for &(outer, perform) in &f.waiting {
                        follow(&mut todo, outer, perform);
                    }
                }
                if frame != 0 || !can_be_performed || reach.falls_through[p] {
                    follow(&mut todo, frame, step);
                }
                if frame == 0 && can_be_performed {
                    for (s, other) in flow.steps.iter().enumerate() {
                        if reach.steps[s] && matches!(other.kind, StepKind::Perform { last, .. } if last == p) {
                            follow(&mut todo, 0, s);
                        }
                    }
                }
            }
            _ => follow(&mut todo, frame, step),
        }
    }
    false
}

/// Whether control can reach a step which `tests` after `from`, before one which `stops`. The round of a PERFORM evaluates
/// its condition, so it tests what the PERFORM tests; WITH TEST AFTER only the round does, behind what the PERFORM executes.
fn tested_after(flow: &Flow, reach: &Reach, from: StepId, tests: &dyn Fn(StepId) -> bool, stops: &dyn Fn(StepId) -> bool) -> bool {
    let starts: Vec<_> = flow.steps[from].next.iter().map(|&n| (None, n)).collect();
    walk(flow, reach, &starts, true, &mut |_, step| {
        if stops(step) {
            return Next::Stop;
        }
        match flow.steps[step].kind {
            StepKind::Round(perform) if tests(perform) => Next::Found,
            _ if tests(step) && !is_test_after(&flow.steps[step].kind) => Next::Found,
            _ => Next::On,
        }
    })
}

/// Whether a step is a PERFORM WITH TEST AFTER, in line or of paragraphs.
fn is_test_after(kind: &StepKind) -> bool {
    let StepKind::Statement(statement) = kind else { return false };
    own_nodes(statement, &["testPosition"]).iter().any(|t| cobaltite_semantics::text_of(t).to_uppercase().split_whitespace().any(|w| w == "AFTER"))
}

/// For each section and paragraph, whether control can go on from its end to what follows it other than inside the range
/// of a PERFORM which executes both, as `PERFORM A THRU B` does at the end of A, and `PERFORM S` at the end of each paragraph
/// of the section S but the last. The end of a range which is a section is the end of its last paragraph.
fn falls_out(procedures: &[Procedure], flow: &Flow, reach: &Reach) -> Vec<bool> {
    let mut out = vec![false; flow.procedures.len()];
    let entries = flow.entries.iter().map(|&e| (None, e));
    let declaratives = flow.declaratives.iter().map(|&d| (Some((d, d)), flow.procedures[d].0));
    let starts: Vec<_> = entries.chain(declaratives).collect();
    // The paragraphs of a section are behind it, up to the next section.
    let last_of = |procedure: usize| match procedures[procedure].is_section {
        true => procedures[procedure + 1..].iter().position(|p| p.is_section).map_or(procedures.len(), |n| procedure + 1 + n) - 1,
        false => procedure,
    };
    walk(flow, reach, &starts, false, &mut |range, step| {
        if let StepKind::End(p) = flow.steps[step].kind {
            out[p] |= range.is_none_or(|(first, last)| !(first..=last_of(last)).contains(&p));
        }
        Next::On
    });
    out
}

/// Whether a use of an item is a test of it: in a condition, or a subject or object of `EVALUATE`.
fn is_test(u: &Use) -> bool {
    u.access != Access::Write && ["condition", "subject", "object", "until"].iter().any(|name| u.node.ancestor(name).is_some())
}

/// Those of `moves`, steps with a MOVE, which give a value to an item which some condition of the program tests, itself or a
/// part of it or a group with it.
fn moves_to_tested(p: &Program, id: usize, moves: &HashSet<StepId>) -> Vec<StepId> {
    let own = || p.uses.iter().filter(|u| u.program == id);
    let is_in = |item: ItemId, group: ItemId| std::iter::successors(Some(item), |&i| p.items[i].parent).any(|i| i == group);
    let is_tested = |item: ItemId| own().any(|u| is_test(u) && (is_in(u.item, item) || is_in(item, u.item)));
    let given = own().filter(|u| !u.implicit && u.access == Access::Write);
    given.filter_map(|u| u.step.filter(|s| moves.contains(s) && is_tested(u.item))).collect()
}

/// Whether a token is a part of the program: not a comment, nor the sequence number or another area of a line.
fn is_code(t: &TokenRef) -> bool {
    t.has_tag(Tag::PROGRAM_TEXT_AREA) && !t.has_any_tag(&[Tag::COMMENT, Tag::SKIPPED])
}

/// The nodes of a statement itself which are of these kinds, not those of the statements in it.
fn own_nodes(statement: &Rc<Tree>, kinds: &[&str]) -> Vec<Rc<Tree>> {
    fn walk(node: &Rc<Tree>, kinds: &[&str], out: &mut Vec<Rc<Tree>>) {
        for c in node.children() {
            match c.name() {
                Some("statement") => {}
                Some(name) if kinds.contains(&name) => out.push(c),
                _ => walk(&c, kinds, out),
            }
        }
    }
    let mut out = Vec::new();
    walk(statement, kinds, &mut out);
    out
}
