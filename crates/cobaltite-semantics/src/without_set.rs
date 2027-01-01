//! Which indexes of a program can be read before a call gave them a value (design/control-flow.md, "An index which was not SET
//! in this call"): a walk of the flow from each entry which stops at each step that gives the index a value.

use std::collections::HashSet;
use std::rc::Rc;

use cobaltite_core::trees::Tree;

use crate::flow::{Flow, StepId, StepKind};
use crate::syntax::text_of;
use crate::{Access, Model, ProgramId, Use};

/// The indexes of program `id` which can be read before a call gave them a value, in the order of `Program::indexes`.
/// Only indexes of each call are looked at (`Program::index_is_of_each_call`). A program whose flow is not complete or can be
/// entered without a statement (declaratives, CICS conditions) gets all of them. An index which a contained program uses is
/// looked at too (GLOBAL).
pub fn indexes_without_set(model: &Model, id: ProgramId) -> Vec<usize> {
    let p = &model.programs[id];
    let rules = &p.settings.rules;
    if !matches!(rules.run.recursion, Some(cobaltite_rules::Recursion::MicroFocus | cobaltite_rules::Recursion::Recursive)) {
        return Vec::new();
    }
    let mut out = Vec::new();
    let whole = !p.flow.complete || !p.gaps.is_empty() || p.flow.asynchronous;
    for i in 0..p.indexes.len() {
        if !p.index_is_of_each_call(i) {
            continue;
        }
        if whole {
            out.push(i);
            continue;
        }
        let uses: Vec<&Use> = p.index_uses.iter().filter(|u| u.item == i).collect();
        // A contained program uses it: GLOBAL.
        let in_contained = uses.iter().any(|u| u.program != id && is_use(model, id, i, u));
        if in_contained {
            out.push(i);
            continue;
        }
        if uses.is_empty() {
            continue;
        }
        if uses.iter().any(|u| u.program == id && u.step.is_none()) || p.flow.entries.is_empty() {
            out.push(i);
            continue;
        }
        if is_looked_at(model, id, i, &uses, &p.flow) {
            out.push(i);
        }
    }
    out
}

/// Whether the use is one which reads the index (a target of SET or the index of SEARCH ALL gives it a value and is no read).
fn is_use(model: &Model, owner: ProgramId, index: usize, u: &Use) -> bool {
    if is_varying_identifier(u) {
        return false;
    }
    if u.access == Access::Write {
        return false;
    }
    let _ = (model, owner, index);
    true
}

/// The node `n` is inside `container` (it or below).
fn inside(n: &Rc<Tree>, container: &Rc<Tree>) -> bool {
    let mut at = n.clone();
    loop {
        if Rc::ptr_eq(&at, container) {
            return true;
        }
        match at.parent() {
            Some(p) => at = p,
            None => return false,
        }
    }
}

/// The ancestor named `name`, from the node up, below `stop` if given.
fn ancestor(node: &Rc<Tree>, name: &str) -> Option<Rc<Tree>> {
    let mut at = node.parent();
    while let Some(n) = at {
        if n.is_node_named(name) {
            return Some(n);
        }
        at = n.parent();
    }
    None
}

/// The varying or after phrase whose identifier is the node, if it is the index of a PERFORM VARYING.
fn varying_phrase(u: &Use) -> Option<Rc<Tree>> {
    let mut at = Some(u.node.clone());
    while let Some(n) = at {
        let name = n.name().unwrap_or_default();
        if name == "varying" || name == "after" {
            if let Some(ident) = n.child_named("identifier") {
                if inside(&u.node, &ident) {
                    return Some(n.clone());
                }
            }
            return None;
        }
        if matches!(name, "statement" | "performStatement" | "nestedStatements") {
            return None;
        }
        at = n.parent();
    }
    None
}

fn is_varying_identifier(u: &Use) -> bool {
    varying_phrase(u).is_some()
}

/// The words of `node`, with `TO`, `FROM` and punctuation left out, and the first one.
fn first_word(node: &Tree, skip: &[&str]) -> Option<String> {
    text_of(node)
        .split_whitespace()
        .map(|w| w.trim_matches(|c: char| c == '(' || c == ')' || c == ',' || c == '.'))
        .filter(|w| !w.is_empty())
        .find(|w| !skip.iter().any(|s| w.eq_ignore_ascii_case(s)))
        .map(|w| w.to_uppercase())
}

/// The child nodes of `node`, without the words and empty parts.
fn children(node: &Tree) -> Vec<Rc<Tree>> {
    node.children().into_iter().filter(|c| c.is_node()).collect()
}

/// Whether the expression `node` is the index itself or a sum or difference which begins with it, walking the tree as
/// `cobaltite_ir::value_begins_with` walks the expression it makes (T1350). The text alone does not do: `X+1` without
/// spaces has one word, and an index-name can itself end in a hyphen and digits.
fn expression_begins_with(name: &str, node: &Tree) -> bool {
    let kids = children(node);
    match node.name().unwrap_or_default() {
        "to" | "from" => {
            let inner: Vec<_> = kids.into_iter().filter(|c| c.name() != Some("pointerCoercion")).collect();
            match inner.as_slice() {
                [one] => expression_begins_with(name, one),
                _ => false,
            }
        }
        // Wrappers which add no operator.
        "arithmeticExpression" | "bitwiseInclusiveDisjunction" | "bitwiseExclusiveDisjunction" | "bitwiseConjunction" | "shifted"
        | "nested" | "identifierAtom" => match kids.as_slice() {
            [one] => expression_begins_with(name, one),
            _ => false,
        },
        // The leftmost term, before the additions and subtractions.
        "expression" => match kids.first() {
            Some(first) => expression_begins_with(name, first),
            None => false,
        },
        // Only alone, without `*`, `/` or `**`, which does not begin with the index.
        "term" | "factor" => match kids.as_slice() {
            [one] => expression_begins_with(name, one),
            _ => false,
        },
        // A sign is not part of the expression which the IR keeps: `+X` is `X` there, and `-X` and B-NOT are no beginning.
        "base" => match kids.as_slice() {
            [one] => expression_begins_with(name, one),
            [sign, atom] if sign.is_node_named("pos") => expression_begins_with(name, atom),
            _ => false,
        },
        // SET X TO X parses the value as a name.
        "identifier" | "name" => first_word(node, &[]).is_some_and(|w| w == name),
        _ => false,
    }
}

/// Whether the value in `value` is the index itself or begins with it.
fn begins_with(model: &Model, owner: ProgramId, index: usize, value: &Tree) -> bool {
    let name = model.programs[owner].indexes[index].name.to_uppercase();
    expression_begins_with(&name, value)
}

/// Whether the use is a use of the index which happens before the step gives it a value: the FROM of a PERFORM VARYING and the
/// value after TO of SET.
fn before_giving(u: &Use) -> bool {
    let mut at = Some(u.node.clone());
    while let Some(n) = at {
        let name = n.name().unwrap_or_default();
        if name == "from" {
            if let Some(p) = n.parent() {
                if p.is_node_named("varying") || p.is_node_named("after") {
                    return true;
                }
            }
        }
        if n.is_node_named("setStatement") {
            if let Some(to) = n.child_named("to") {
                return inside(&u.node, &to);
            }
            return false;
        }
        if matches!(name, "statement" | "performStatement") {
            break;
        }
        at = n.parent();
    }
    false
}

/// The flow step of the statement node, if it is in the flow.
fn step_of(flow: &Flow, node: &Rc<Tree>) -> Option<StepId> {
    flow.steps.iter().position(|s| matches!(&s.kind, StepKind::Statement(x) if Rc::ptr_eq(x, node)))
}

/// What a giving value of the index means in this use: the step which gives it.
fn giving_step(model: &Model, owner: ProgramId, index: usize, u: &Use, flow: &Flow) -> Option<StepId> {
    if let Some(phrase) = varying_phrase(u) {
        let perform = ancestor(&phrase, "performStatement")?;
        let step = step_of(flow, &perform)?;
        // FROM is evaluated once at the start; without FROM nothing is given.
        let from = phrase.child_named("from")?;
        return (!begins_with(model, owner, index, &from)).then_some(step);
    }
    if u.access == Access::Write {
        if u.implicit {
            // SEARCH ALL gives the index the element it finds.
            return u.step;
        }
        if let Some(set) = ancestor(&u.node, "setStatement") {
            let to = set.child_named("to");
            if let Some(to) = to {
                return (!begins_with(model, owner, index, &to)).then(|| u.step).flatten();
            }
        }
        // Any other write of an index-name is no way of giving it a value which the pages name.
        return Some(u.step?);
    }
    None
}

/// Whether a use of the index can be reached from an entry before a step gave the index a value.
fn is_looked_at(model: &Model, id: ProgramId, index: usize, uses: &[&Use], flow: &Flow) -> bool {
    let mut giving: HashSet<StepId> = HashSet::new();
    let mut by_step: Vec<(StepId, &Use)> = Vec::new();
    for &u in uses {
        if u.program != id {
            continue;
        }
        let Some(step) = u.step else { continue };
        if let Some(g) = giving_step(model, id, index, u, flow) {
            giving.insert(g);
        }
        if is_use(model, id, index, u) {
            by_step.push((step, u));
        }
    }
    if by_step.is_empty() {
        return false;
    }
    struct Frame {
        last: Option<usize>,
        seen: Vec<bool>,
        returned: bool,
        waiting: Vec<(usize, StepId)>,
    }
    let mut frames: Vec<Frame> = vec![Frame { last: None, seen: vec![false; flow.steps.len()], returned: false, waiting: Vec::new() }];
    let mut numbers: std::collections::HashMap<(usize, usize), usize> = std::collections::HashMap::new();
    let mut todo: Vec<(usize, StepId)> = Vec::new();
    let mut used = false;
    let go = |frames: &mut Vec<Frame>, todo: &mut Vec<(usize, StepId)>, frame: usize, step: StepId| {
        if step < flow.steps.len() && !frames[frame].seen[step] {
            frames[frame].seen[step] = true;
            todo.push((frame, step));
        }
    };
    for &e in &flow.entries {
        go(&mut frames, &mut todo, 0, e);
    }
    while let Some((frame, step)) = todo.pop() {
        if used {
            break;
        }
        let gives = giving.contains(&step);
        for &(at, u) in &by_step {
            if at == step && (!gives || before_giving(u)) {
                used = true;
                break;
            }
        }
        if used || gives {
            continue;
        }
        match &flow.steps[step].kind {
            StepKind::Perform { first, last } => {
                let f = match numbers.get(&(*first, *last)) {
                    Some(&f) => f,
                    None => {
                        let f = frames.len();
                        frames.push(Frame { last: Some(*last), seen: vec![false; flow.steps.len()], returned: false, waiting: Vec::new() });
                        numbers.insert((*first, *last), f);
                        let start = flow.procedures[*first].0;
                        go(&mut frames, &mut todo, f, start);
                        f
                    }
                };
                frames[f].waiting.push((frame, step));
                if frames[f].returned {
                    let waiters = std::mem::take(&mut frames[f].waiting);
                    for (caller, at) in waiters {
                        for &n in &flow.steps[at].next {
                            go(&mut frames, &mut todo, caller, n);
                        }
                    }
                }
            }
            StepKind::End(p) if frames[frame].last == Some(*p) => {
                if !frames[frame].returned {
                    frames[frame].returned = true;
                    let waiters = std::mem::take(&mut frames[frame].waiting);
                    for (caller, at) in waiters {
                        for &n in &flow.steps[at].next {
                            go(&mut frames, &mut todo, caller, n);
                        }
                    }
                }
            }
            _ => {
                for &n in &flow.steps[step].next {
                    go(&mut frames, &mut todo, frame, n);
                }
            }
        }
    }
    used
}

#[cfg(test)]
mod tests {
    use super::*;
    use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};

    fn parsed(statement: &str) -> Rc<Tree> {
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
             01 TB. 05 E PIC 9 OCCURS 5 INDEXED BY X.\n01 Y PIC 9.\n\
             PROCEDURE DIVISION.\n{statement}.\nSTOP RUN.\n"
        );
        let config = ParserConfig { format: SourceFormat::FREE, ..Default::default() };
        let results = CobolParser::new(config).unwrap().parse_string(&source);
        assert!(results.valid, "{:?}\n{source}", results.errors);
        results.tree.unwrap()
    }

    fn find(node: &Rc<Tree>, name: &str) -> Option<Rc<Tree>> {
        if node.is_node_named(name) {
            return Some(node.clone());
        }
        node.children().into_iter().filter(|c| c.is_node()).find_map(|c| find(&c, name))
    }

    /// The parse shapes of SET and PERFORM VARYING begin with X as the IR expression does (T1350): `SET X TO X` is a name,
    /// `SET X TO +X` is a base with pos, and a sign or an operator is no beginning.
    #[test]
    fn begins_with_as_the_ir() {
        for statement in [
            "SET X TO X",
            "SET X TO +X",
            "SET X TO X+1",
            "SET X TO X - 1",
            "SET X TO X + Y",
            "PERFORM VARYING X FROM X BY 1 UNTIL X > 2 DISPLAY E(X) END-PERFORM",
        ] {
            let part = if statement.starts_with("PERFORM") { "from" } else { "to" };
            let tree = parsed(statement);
            let node = find(&tree, part).unwrap_or_else(|| panic!("no {part} in {statement}"));
            assert!(expression_begins_with("X", &node), "{statement}");
        }
        for statement in ["SET X TO -X", "SET X TO Y", "SET X TO X * 2", "SET X TO 2"] {
            let tree = parsed(statement);
            let node = find(&tree, "to").unwrap_or_else(|| panic!("no to in {statement}"));
            assert!(!expression_begins_with("X", &node), "{statement}");
        }
    }
}
