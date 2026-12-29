//! Control flow: basic blocks, `HAS_BLOCK`, `FLOWS_TO` with its case, and `PERFORMS`, from the
//! flow of `cobaltite_semantics::flow`, whose links carry the case they are for.
//!
//! The steps of the flow which are no statements are gone through: the start and end of a
//! procedure, a `Perform` (into its procedure, `perform`), a `Round` (the test of a loop, `loop`
//! and `loop-exit`). The end of the procedure that a PERFORM performs goes back to what follows
//! the PERFORM, `return` ([`super::returns`]). A paragraph with no statement is a block of its own, `#0`.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_semantics::flow::{Case, Flow, Step, StepId, StepKind};
use cobaltite_semantics::Program;
use serde_json::json;

use super::handles::{Edges, Handles, Ways};
use super::returns::{Call, Frames};
use super::{Graph, Places};

/// A statement, or a procedure with no statement; for the data, also what a PERFORM does after each round.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub(crate) enum Node {
    Statement(StepId),
    Empty(usize),
    Round(StepId),
    /// The conditions which a PERFORM VARYING tests before a round: [`Cfg::tests`].
    Test(StepId),
}

/// The control flow of a program between statements, as the blocks are made of it.
#[derive(Default)]
pub(crate) struct Cfg {
    /// The id of the statement of each step that is one.
    pub statements: HashMap<StepId, String>,
    /// Every node, and the edges between them, for what happens to the data: with the rounds.
    pub nodes: Vec<Node>,
    pub edges: Vec<(Node, Node)>,
    /// The PERFORM of each step that is a round of it.
    pub rounds: HashMap<StepId, StepId>,
    /// The PERFORM VARYING and TIMES statements whose conditions are a node of their own, [`Node::Test`]: the item gets its
    /// FROM value once, before that, as the count of TIMES is read, and a round comes back to the conditions only.
    pub tests: HashSet<StepId>,
    /// The nodes with which each entry of the program ([`Flow::entries`]) begins.
    pub entries: HashMap<StepId, Vec<Node>>,
    /// The nodes after which the program goes back to the one that called it.
    pub leaves: Vec<Node>,
}

impl Cfg {
    /// The id of the statement which a step is of: a round is of its PERFORM.
    pub fn statement(&self, step: StepId) -> Option<&String> {
        self.statements.get(self.rounds.get(&step).unwrap_or(&step))
    }

    /// The id of the statement which a node is of.
    pub fn of_node(&self, node: Node) -> Option<&String> {
        match node {
            Node::Statement(s) | Node::Round(s) | Node::Test(s) => self.statement(s),
            Node::Empty(_) => None,
        }
    }
}

struct Walk<'a> {
    flow: &'a Flow,
    empty: &'a [bool],
    /// Whether a round is a node, or gone through.
    rounds: bool,
}

impl Walk<'_> {
    /// The nodes that a step leads to for `case`, and the procedures whose end it goes through.
    fn follow(&self, step: StepId, case: Case, seen: &mut HashSet<(StepId, Case)>, out: &mut Vec<(Node, Case)>, ends: &mut Vec<usize>) {
        if !seen.insert((step, case.clone())) {
            return;
        }
        let s = &self.flow.steps[step];
        match &s.kind {
            StepKind::Statement(_) => out.push((Node::Statement(step), case)),
            StepKind::Start(p) if self.empty[*p] => out.push((Node::Empty(*p), case)),
            StepKind::Start(_) => {
                for (t, _) in &s.cases {
                    self.follow(*t, case.clone(), seen, out, ends);
                }
            }
            StepKind::End(q) => {
                ends.push(*q);
                for (t, _) in &s.cases {
                    self.follow(*t, case.clone(), seen, out, ends);
                }
            }
            StepKind::Perform { first, .. } => {
                // The case of a WHENEVER stays; a PERFORM and what follows a return perform.
                let case = if matches!(case, Case::Next | Case::Return) { Case::Perform } else { case };
                self.follow(self.flow.procedures[*first].0, case, seen, out, ends);
            }
            StepKind::Round(_) if self.rounds => out.push((Node::Round(step), case)),
            StepKind::Round(_) => {
                for (t, c) in &s.cases {
                    // The round of an inline TIMES keeps how it was come to.
                    let c = if matches!(c, Case::Next) { case.clone() } else { c.clone() };
                    self.follow(*t, c, seen, out, ends);
                }
            }
            StepKind::Finish => {}
        }
    }

    /// The nodes which control comes to first from the start of a step.
    fn from(&self, step: StepId) -> Vec<Node> {
        let (mut out, mut ends, mut seen) = (Vec::new(), Vec::new(), HashSet::new());
        self.follow(step, Case::Next, &mut seen, &mut out, &mut ends);
        out.into_iter().map(|(n, _)| n).collect()
    }

    /// The procedures whose end is on the way from some steps to the next nodes, and whether the end of the procedure division
    /// is.
    fn ends_from(&self, steps: &[(StepId, Case)]) -> (Vec<usize>, bool) {
        let (mut out, mut ends, mut seen) = (Vec::new(), Vec::new(), HashSet::new());
        for (t, _) in steps {
            self.follow(*t, Case::Next, &mut seen, &mut out, &mut ends);
        }
        (ends, seen.iter().any(|(s, _)| matches!(self.flow.steps[*s].kind, StepKind::Finish)))
    }

    /// What follows a node, with the procedures whose end it goes through.
    fn successors(&self, node: Node) -> (Vec<(Node, Case)>, Vec<usize>) {
        let (mut out, mut ends, mut seen) = (Vec::new(), Vec::new(), HashSet::new());
        let step = match node {
            Node::Statement(s) | Node::Round(s) | Node::Test(s) => s,
            Node::Empty(p) => self.flow.procedures[p].0,
        };
        for (t, c) in &self.flow.steps[step].cases {
            self.follow(*t, c.clone(), &mut seen, &mut out, &mut ends);
        }
        (out, ends)
    }
}

/// The edges between nodes, with their cases.
fn edges_of(walk: &Walk, frames: &Frames, declaratives: &[(StepId, usize)], nodes: &[Node]) -> Edges {
    let mut edges = Edges::new();
    let mut direct: HashMap<usize, Vec<Node>> = HashMap::new();
    for &n in nodes {
        let (next, ends) = walk.successors(n);
        for (to, case) in next {
            edges.entry((n, to)).or_default().insert(case.name());
        }
        for q in ends {
            direct.entry(q).or_default().push(n);
        }
    }
    // The USE procedures for errors of files: from an I/O statement into the section.
    for &(statement, section) in declaratives {
        let (mut into, mut ends, mut seen) = (Vec::new(), Vec::new(), HashSet::new());
        walk.follow(walk.flow.procedures[section].0, Case::Event("declarative"), &mut seen, &mut into, &mut ends);
        for (to, case) in into {
            edges.entry((Node::Statement(statement), to)).or_default().insert(case.name());
        }
    }
    // Back from the end of what is performed, by a PERFORM or for an I/O statement.
    let after = |c: &Call| {
        let (mut next, mut ends, mut seen) = (Vec::new(), Vec::new(), HashSet::new());
        for (t, case) in &c.then {
            walk.follow(*t, case.clone(), &mut seen, &mut next, &mut ends);
        }
        (next, ends)
    };
    let (next, ends): (Vec<_>, Vec<_>) = frames.calls.iter().map(after).unzip();
    let step_of = |n: Node| match n {
        Node::Statement(s) | Node::Round(s) | Node::Test(s) => s,
        Node::Empty(p) => walk.flow.procedures[p].0,
    };
    for (next, from) in next.iter().zip(frames.exits(&direct, &ends, step_of)) {
        for (to, case) in next {
            for &x in &from {
                edges.entry((x, *to)).or_default().insert(case.name());
            }
        }
    }
    edges
}

/// The ways of CICS to the labels of HANDLE, from the commands instead of the HANDLE ([`super::handles`]). Gives the edges
/// of the flow with them; `None` if it has no labels.
fn with_handles(flow: &mut Flow, empty: &[bool], declaratives: &[(StepId, usize)], nodes: &[Node]) -> Option<Edges> {
    let handles = Handles::take(flow)?;
    let mut phase = 0;
    loop {
        let (edges, entries, labels) = {
            let walk = Walk { flow, empty, rounds: false };
            let first = |step: StepId| {
                let mut out = Vec::new();
                walk.follow(step, Case::Next, &mut HashSet::new(), &mut out, &mut Vec::new());
                out.into_iter().map(|x| x.0).collect::<Vec<Node>>()
            };
            let mut entries: Vec<Node> = flow.entries.iter().flat_map(|&e| first(e)).collect();
            entries.sort();
            entries.dedup();
            let labels = handles.label_steps().into_iter().map(|l| (l, first(l))).collect();
            (edges_of(&walk, &Frames::new(flow, declaratives), declaratives, nodes), entries, labels)
        };
        let ways = Ways { nodes, entries: &entries, edges: &edges, labels };
        // Without further ways the edges stay.
        while !handles.link(flow, &ways, phase) {
            if phase == 2 {
                return Some(edges);
            }
            phase += 1;
        }
    }
}

pub(crate) fn control(
    g: &mut Graph,
    places: &Places,
    p: &Program,
    index: usize,
    program_id: &str,
    procedure_ids: &[(&str, String)],
    statement_ids: &HashMap<*const Tree, (String, (&str, String))>,
) -> Cfg {
    let mut flow = with_uses_of_sort(p, index);
    // The procedures with no statement: those of a section are in its paragraphs.
    let mut empty = vec![true; p.procedures.len()];
    for s in &flow.steps {
        if let (StepKind::Statement(_), Some(i)) = (&s.kind, s.procedure) {
            empty[i] = false;
            if let Some(section) = p.procedures[i].section {
                empty[section] = false;
            }
        }
    }
    let declaratives = declaratives(p, index, &flow.steps);
    let mut nodes: Vec<Node> = Vec::new();
    for (i, s) in flow.steps.iter().enumerate() {
        if matches!(&s.kind, StepKind::Statement(t) if statement_ids.contains_key(&Rc::as_ptr(t))) {
            nodes.push(Node::Statement(i));
        }
    }
    nodes.extend((0..empty.len()).filter(|&i| empty[i]).map(Node::Empty));
    let edges = with_handles(&mut flow, &empty, &declaratives, &nodes);
    let flow = &flow;
    let walk = Walk { flow, empty: &empty, rounds: false };

    let statement = |step: StepId| match &flow.steps[step].kind {
        StepKind::Statement(t) => statement_ids.get(&Rc::as_ptr(t)),
        _ => None,
    };
    let id_of = |n: Node| -> String {
        match n {
            Node::Statement(s) => statement(s).map(|x| x.0.trim_start_matches("statement:").to_string()).unwrap_or_default(),
            Node::Round(_) | Node::Test(_) => String::new(),
            Node::Empty(i) if p.procedures[i].is_section => format!("{}/#0", procedure_ids[i].1.trim_start_matches("section:")),
            Node::Empty(i) => format!("{}#0", procedure_ids[i].1.trim_start_matches("paragraph:")),
        }
    };
    let container = |n: Node| -> (&str, String) {
        match n {
            Node::Statement(s) => statement(s).map(|x| x.1.clone()).unwrap_or(("Program", program_id.to_string())),
            Node::Round(_) | Node::Test(_) => ("Program", program_id.to_string()),
            Node::Empty(i) => procedure_ids[i].clone(),
        }
    };
    // Statements and procedures in the order of the text.
    let order = |n: Node| match n {
        Node::Statement(s) => match &flow.steps[s].kind {
            StepKind::Statement(t) => (places.order(t), 1),
            _ => (usize::MAX, 1),
        },
        Node::Round(_) | Node::Test(_) => (usize::MAX, 1),
        Node::Empty(i) => (places.order(&p.procedures[i].node), 0),
    };
    nodes.sort_by_key(|&n| order(n));

    let frames = Frames::new(flow, &declaratives);
    let edges = edges.unwrap_or_else(|| edges_of(&walk, &frames, &declaratives, &nodes));

    // Blocks: a node starts one unless it has one node before it, of the same procedure, which
    // goes on to it alone and for `next`.
    let mut before: HashMap<Node, Vec<Node>> = HashMap::new();
    let mut after: HashMap<Node, Vec<Node>> = HashMap::new();
    for &(a, b) in edges.keys() {
        before.entry(b).or_default().push(a);
        after.entry(a).or_default().push(b);
    }
    let procedure = |n: Node| match n {
        Node::Statement(s) | Node::Round(s) | Node::Test(s) => flow.steps[s].procedure,
        Node::Empty(i) => Some(i),
    };
    let entries: HashSet<StepId> = flow.entries.iter().copied().collect();
    let goes_on = |a: Node, b: Node| -> bool {
        matches!(b, Node::Statement(_))
            && matches!(a, Node::Statement(_))
            && a != b
            && after.get(&a).map(Vec::as_slice) == Some(&[b][..])
            && before.get(&b).map(Vec::as_slice) == Some(&[a][..])
            && edges.get(&(a, b)).is_some_and(|c| c.len() == 1 && c.contains("next"))
            && procedure(a) == procedure(b)
            && !matches!(b, Node::Statement(s) if entries.contains(&s))
    };
    let mut block_of: HashMap<Node, usize> = HashMap::new();
    let mut blocks: Vec<Vec<Node>> = Vec::new();
    for &n in &nodes {
        if block_of.contains_key(&n) {
            continue;
        }
        let starts = match before.get(&n).map(Vec::as_slice) {
            Some(&[a]) => !goes_on(a, n),
            _ => true,
        };
        if !starts {
            continue;
        }
        let mut block = vec![n];
        block_of.insert(n, blocks.len());
        let mut at = n;
        while let Some(&[b]) = after.get(&at).map(Vec::as_slice) {
            if !goes_on(at, b) || block_of.contains_key(&b) {
                break;
            }
            block_of.insert(b, blocks.len());
            block.push(b);
            at = b;
        }
        blocks.push(block);
    }
    // A round of statements with nothing before it.
    for &n in &nodes {
        if !block_of.contains_key(&n) {
            let mut block = vec![n];
            block_of.insert(n, blocks.len());
            let mut at = n;
            while let Some(&[b]) = after.get(&at).map(Vec::as_slice) {
                if !goes_on(at, b) || block_of.contains_key(&b) {
                    break;
                }
                block_of.insert(b, blocks.len());
                block.push(b);
                at = b;
            }
            blocks.push(block);
        }
    }

    let block_id = |b: usize| format!("block:{}", id_of(blocks[b][0]));
    for (b, block) in blocks.iter().enumerate() {
        let bid = block_id(b);
        let mut props = places.unit();
        let statements: Vec<String> = block
            .iter()
            .filter(|n| matches!(n, Node::Statement(_)))
            .map(|&n| format!("statement:{}", id_of(n)))
            .collect();
        props.insert("statements".into(), json!(statements));
        g.node("BasicBlock", &bid, props);
        let (label, owner) = container(block[0]);
        g.edge("HAS_BLOCK", (label, &owner), ("BasicBlock", &bid), places.unit());
    }
    // Between blocks: from the last node of one to the first of another.
    let mut flows: BTreeMap<(usize, usize), BTreeSet<String>> = BTreeMap::new();
    for ((a, b), cases) in &edges {
        let (x, y) = (block_of[a], block_of[b]);
        if blocks[x].last() == Some(a) && blocks[y].first() == Some(b) {
            flows.entry((x, y)).or_default().extend(cases.iter().cloned());
        }
    }
    for ((x, y), cases) in flows {
        let (from, to) = (block_id(x), block_id(y));
        for case in &cases {
            let mut props = places.unit();
            props.insert("case".into(), json!(case));
            let label = if cases.len() > 1 { format!("FLOWS_TO[{case}]") } else { "FLOWS_TO".to_string() };
            g.edge_as("FLOWS_TO", &label, ("BasicBlock", &from), ("BasicBlock", &to), props);
        }
    }

    performs(g, places, p, procedure_ids, &statement);
    let statements = nodes
        .iter()
        .filter_map(|n| match n {
            Node::Statement(s) => statement(*s).map(|x| (*s, x.0.clone())),
            Node::Empty(_) | Node::Round(_) | Node::Test(_) => None,
        })
        .collect();
    // What a PERFORM reads and sets after each round happens there, not where it starts.
    let rounds: HashMap<StepId, StepId> = flow
        .steps
        .iter()
        .enumerate()
        .filter_map(|(i, s)| match s.kind {
            StepKind::Round(of) if statement(of).is_some() => Some((i, of)),
            _ => None,
        })
        .collect();
    nodes.extend(rounds.keys().map(|&s| Node::Round(s)));
    nodes.sort_by_key(|&n| match n {
        Node::Round(s) => (order(Node::Statement(rounds[&s])), 1),
        n => (order(n), 0),
    });
    let walk = Walk { rounds: true, ..walk };
    let edges = edges_of(&walk, &frames, &declaratives, &nodes);
    let varies = |s: StepId| match &flow.steps[s].kind {
        StepKind::Statement(t) => t.child_named("performStatement").is_some_and(|t| t.has_child("varying") || t.has_child("times")),
        _ => false,
    };
    let tests: HashSet<StepId> = rounds.values().copied().filter(|&s| varies(s)).collect();
    let last = |n: Node| match n {
        Node::Statement(s) if tests.contains(&s) => Node::Test(s),
        n => n,
    };
    let split = |(a, b): (Node, Node)| match (a, b) {
        (Node::Round(r), Node::Statement(s)) if rounds.get(&r) == Some(&s) => (a, last(b)),
        _ => (last(a), b),
    };
    let mut edges: Vec<(Node, Node)> = edges.into_keys().map(split).collect();
    edges.extend(tests.iter().map(|&s| (Node::Statement(s), Node::Test(s))));
    edges.sort();
    let entries = flow.entries.iter().map(|&e| (e, walk.from(e))).collect();
    let leaves = leaves_of(&walk, &frames, &nodes).into_iter().map(last).collect();
    nodes.extend(tests.iter().map(|&s| Node::Test(s)));
    nodes.sort_by_key(|&n| match n {
        Node::Test(s) => (order(Node::Statement(s)), 1),
        Node::Round(s) => (order(Node::Statement(rounds[&s])), 2),
        n => (order(n), 0),
    });
    Cfg { statements, edges, nodes, rounds, tests, entries, leaves }
}

/// The nodes after which the program goes back to its caller: GOBACK and the like, and those from which it comes to
/// the end of the procedure division, also from the end of what a PERFORM or a USE procedure performs. What is only performed
/// goes back to its PERFORM, also where nothing comes after it in the text.
fn leaves_of(walk: &Walk, frames: &Frames, nodes: &[Node]) -> Vec<Node> {
    let mut out: BTreeSet<Node> = BTreeSet::new();
    let mut direct: HashMap<usize, Vec<Node>> = HashMap::new();
    let contexts = frames.contexts(&walk.flow.entries);
    let finishes = |step: StepId, ends: &[usize]| contexts.iter().any(|c| c.has(step) && c.last.is_none_or(|last| !ends.contains(&last)));
    let step_of = |n: Node| match n {
        Node::Statement(s) | Node::Round(s) | Node::Test(s) => s,
        Node::Empty(q) => walk.flow.procedures[q].0,
    };
    for &n in nodes {
        let step = step_of(n);
        let (ends, is_last) = walk.ends_from(&walk.flow.steps[step].cases);
        if is_last && finishes(step, &ends) || cobaltite_semantics::flow::gives_back(&walk.flow.steps[step].kind) {
            out.insert(n);
        }
        ends.into_iter().for_each(|q| direct.entry(q).or_default().push(n));
    }
    let (ends, is_last): (Vec<_>, Vec<_>) = frames.calls.iter().map(|c| walk.ends_from(&c.then)).unzip();
    for (i, from) in frames.exits(&direct, &ends, step_of).into_iter().enumerate() {
        if is_last[i] && finishes(frames.calls[i].at, &ends[i]) {
            out.extend(from);
        }
    }
    out.into_iter().collect()
}

/// The statements for which a USE procedure can be executed when they are. SORT and MERGE have it in the flow:
/// [`with_uses_of_sort`].
const IO: [&str; 9] = [
    "openStatement",
    "closeStatement",
    "readStatement",
    "writeStatement",
    "rewriteStatement",
    "deleteStatement",
    "deleteFileStatement",
    "startStatement",
    "unlockStatement",
];

const MODES: [&str; 4] = ["INPUT", "OUTPUT", "I-O", "EXTEND"];

/// The files of a program `owner` that the names in a program mean, also by a record: each is one of its own, or a GLOBAL one of a
/// program around it.
type Targets = HashMap<*const Tree, Vec<usize>>;

fn targets_of(p: &Program, (owner, index): (&Program, usize)) -> Targets {
    use cobaltite_semantics::{Definition, Outcome};
    let mut targets = Targets::new();
    for r in &p.references {
        let all = match &r.outcome {
            Outcome::Resolved(t) => std::slice::from_ref(t),
            Outcome::Ambiguous(all) => all.as_slice(),
            _ => continue,
        };
        let files: Vec<usize> = all
            .iter()
            .filter(|t| t.program == index)
            .filter_map(|t| match t.definition {
                Definition::File(f) => Some(f),
                Definition::Item(i) => owner.files.iter().position(|f| f.records.contains(&i)),
                _ => None,
            })
            .collect();
        if !files.is_empty() {
            targets.insert(Rc::as_ptr(&r.node), files);
        }
    }
    targets
}

/// The files a node names, with the mode of OPEN before each, not in the statements in it.
fn files_in(node: &Rc<Tree>, targets: &Targets, mode: &mut String, out: &mut Vec<(usize, String)>) {
    if let Some(fs) = targets.get(&Rc::as_ptr(node)) {
        out.extend(fs.iter().map(|&f| (f, mode.clone())));
        return;
    }
    if !node.is_node() {
        let word = node.text().to_uppercase();
        match word.as_str() {
            w if MODES.contains(&w) => *mode = word,
            // As SORT and MERGE open them.
            "USING" => *mode = "INPUT".to_string(),
            "GIVING" => *mode = "OUTPUT".to_string(),
            _ => {}
        }
        return;
    }
    for c in node.children() {
        if !matches!(c.name().unwrap_or_default(), "nestedStatements" | "statement") {
            files_in(&c, targets, mode, out);
        }
    }
}

fn files_named(node: &Rc<Tree>, targets: &Targets) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    files_in(node, targets, &mut String::new(), &mut out);
    out
}

/// A USE section for errors of files: it names a mode, or files.
struct Handler {
    section: usize,
    mode: Option<String>,
    files: Vec<usize>,
}

fn handlers(p: &Program, targets: &Targets) -> Vec<Handler> {
    let handler = |&section: &usize| {
        let clause = p.procedures[section].node.descendant(&["sentence", "statement", "useStatement", "errorDeclarative"])?;
        let mode = clause.tokens().iter().map(|t| t.text().to_uppercase()).find(|w| MODES.contains(&w.as_str()));
        Some(Handler { section, mode, files: files_named(&clause, targets).into_iter().map(|x| x.0).collect() })
    };
    p.flow.declaratives.iter().filter_map(handler).collect()
}

/// The I/O statements of a program, by their step, with the USE section for errors of files which
/// can be executed for each: the section names the file, or the mode that the program opens it
/// in. GLOBAL declaratives of an outer program are not followed, which [`use_global_unknown`] tells.
fn declaratives(p: &Program, index: usize, steps: &[Step]) -> Vec<(StepId, usize)> {
    let targets = targets_of(p, (p, index));
    let (mut io, mut returns) = (Vec::new(), Vec::new());
    // The modes each file is opened in, and the files which a MERGE reads for each file of an SD.
    let mut modes: HashMap<usize, BTreeSet<String>> = HashMap::new();
    let mut merged: HashMap<usize, Vec<usize>> = HashMap::new();
    for (i, s) in steps.iter().enumerate() {
        let StepKind::Statement(t) = &s.kind else { continue };
        let Some(inner) = t.children().into_iter().find(|c| c.is_node()) else { continue };
        let kind = inner.name().unwrap_or_default();
        let own = inner.child_named("fileName").and_then(|n| files_named(&n, &targets).first().map(|x| x.0));
        match (kind, own) {
            ("mergeStatement", Some(own)) => {
                let read = files_named(&inner, &targets).into_iter().filter(|(_, m)| m == "INPUT").map(|x| x.0);
                merged.entry(own).or_default().extend(read);
            }
            ("returnStatement", Some(own)) => returns.push((i, own)),
            _ if IO.contains(&kind) => {
                let files = files_named(&inner, &targets);
                if kind == "openStatement" {
                    for (f, m) in files.iter().filter(|(_, m)| !m.is_empty()) {
                        modes.entry(*f).or_default().insert(m.clone());
                    }
                }
                io.push((i, files));
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    for h in handlers(p, &targets) {
        for (step, files) in &io {
            let applies = files.iter().any(|(f, _)| match &h.mode {
                Some(m) => modes.get(f).is_some_and(|ms| ms.contains(m)),
                None => h.files.contains(f),
            });
            if applies {
                out.push((*step, h.section));
            }
        }
        // A RETURN asks a MERGE for the next record, which it reads from its USING files ([MF] HRLHLHPDFA01).
        for (step, own) in &returns {
            if merged.get(own).into_iter().flatten().any(|f| h.is_for(*f, "INPUT")) {
                out.push((*step, h.section));
            }
        }
    }
    out
}

/// The reason `use-global`: an I/O statement which has no USE procedure for errors in its own program, but one with GLOBAL in a program
/// around it (HRLHLHPDFC0C), which is not followed.
pub(crate) fn use_global_unknown(programs: &[Program], q: usize) -> HashMap<*const Tree, Vec<&'static str>> {
    let p = &programs[q];
    let is_global = |outer: &Program, h: &Handler| {
        let clause = outer.procedures[h.section].node.descendant(&["sentence", "statement", "useStatement"]);
        clause.is_some_and(|c| c.tokens().iter().any(|t| t.text().eq_ignore_ascii_case("GLOBAL")))
    };
    let mut global: Vec<(Targets, Vec<Handler>)> = Vec::new();
    for up in std::iter::successors(p.parent, |&up| programs[up].parent) {
        let outer = &programs[up];
        let all: Vec<Handler> = handlers(outer, &targets_of(outer, (outer, up))).into_iter().filter(|h| is_global(outer, h)).collect();
        if !all.is_empty() {
            global.push((targets_of(p, (outer, up)), all));
        }
    }
    if global.is_empty() {
        return HashMap::new();
    }
    let handled: HashSet<StepId> = declaratives(p, q, &p.flow.steps).into_iter().map(|x| x.0).collect();
    let of_step = |(i, s): (usize, &Step)| {
        let StepKind::Statement(t) = &s.kind else { return None };
        let inner = t.children().into_iter().find(|c| c.is_node())?;
        let kind = inner.name().unwrap_or_default();
        if handled.contains(&i) || !IO.contains(&kind) && !["sortStatement", "mergeStatement", "returnStatement"].contains(&kind) {
            return None;
        }
        // One for a mode is for each file which is open in it.
        let applies = |(targets, all): &(Targets, Vec<Handler>)| {
            let files = files_named(&inner, targets);
            all.iter().any(|h| h.mode.is_some() || files.iter().any(|(f, _)| h.files.contains(f)))
        };
        global.iter().any(applies).then(|| (Rc::as_ptr(t), vec!["use-global"]))
    };
    p.flow.steps.iter().enumerate().filter_map(of_step).collect()
}

impl Handler {
    /// Whether it can be executed for a file which is open in a mode.
    fn is_for(&self, file: usize, mode: &str) -> bool {
        self.mode.as_ref().map_or(self.files.contains(&file), |m| m == mode)
    }
}

/// The flow of a program in which SORT and MERGE perform the USE procedures for their own files where they open, read,
/// write and close them ([MF] HRLHLHPDFC04, HRLHLHPDFA01). USING, as opened INPUT: before the output procedure, for MERGE
/// after it too, where it closes them. GIVING, as opened OUTPUT: after the input procedure, for SORT also after all of
/// USING. A section can be executed more than once: for each file, and when a file is opened, read or written, and closed.
fn with_uses_of_sort(p: &Program, index: usize) -> Flow {
    let mut flow = p.flow.clone();
    let targets = targets_of(p, (p, index));
    let handlers = handlers(p, &targets);
    if handlers.is_empty() {
        return flow;
    }
    fn link(flow: &mut Flow, from: StepId, to: StepId, case: Case) {
        let s = &mut flow.steps[from];
        if !s.next.contains(&to) {
            s.next.push(to);
        }
        s.cases.push((to, case));
    }
    // Performs the sections between two steps, any number of times; then those which come `later`.
    fn between(flow: &mut Flow, from: StepId, to: StepId, sections: &[usize], later: &[StepId]) -> Vec<StepId> {
        let procedure = flow.steps[from].procedure;
        let first = flow.steps.len();
        flow.steps.extend(sections.iter().map(|&s| Step { kind: StepKind::Perform { first: s, last: s }, procedure, next: Vec::new(), cases: Vec::new(), after: None }));
        let own: Vec<StepId> = (first..flow.steps.len()).collect();
        for &at in &own {
            link(flow, at, to, Case::Return);
            for &next in own.iter().chain(later) {
                link(flow, at, next, Case::Event("declarative"));
            }
        }
        for &next in &own {
            link(flow, from, next, Case::Event("declarative"));
        }
        own
    }
    for step in 0..p.flow.steps.len() {
        let (StepKind::Statement(t), Some(after)) = (&p.flow.steps[step].kind, p.flow.steps[step].after) else { continue };
        let Some(inner) = t.children().into_iter().find(|c| c.is_node()) else { continue };
        let is_merge = inner.is_node_named("mergeStatement");
        if !is_merge && !inner.is_node_named("sortStatement") {
            continue;
        }
        let files = files_named(&inner, &targets);
        let sections = |mode: &str| -> Vec<usize> {
            let is_for = |h: &&Handler| files.iter().any(|(f, m)| m == mode && h.is_for(*f, mode));
            handlers.iter().filter(is_for).map(|h| h.section).collect()
        };
        let (using, giving) = (sections("INPUT"), sections("OUTPUT"));
        // With USING or GIVING it has one procedure at most: that of the other side.
        let procedure = p.flow.steps[step].next.iter().copied().find(|&t| matches!(p.flow.steps[t].kind, StepKind::Perform { .. }));
        match procedure {
            Some(output) if inner.has_child("using") => {
                between(&mut flow, step, output, &using, &[]);
                if is_merge {
                    between(&mut flow, output, after, &using, &[]);
                }
            }
            Some(input) => {
                between(&mut flow, input, after, &giving, &[]);
            }
            None if is_merge => {
                let mut both = using;
                both.extend(giving);
                both.sort_unstable();
                both.dedup();
                between(&mut flow, step, after, &both, &[]);
            }
            None => {
                let later = between(&mut flow, step, after, &giving, &[]);
                between(&mut flow, step, after, &using, &later);
            }
        }
    }
    flow
}

/// `PERFORMS`: from a statement to the procedure that it performs, by PERFORM, SORT, MERGE,
/// XML PARSE or WHENEVER ... DO PERFORM.
fn performs<'a>(
    g: &mut Graph,
    places: &Places,
    p: &Program,
    procedure_ids: &[(&str, String)],
    statement: &dyn Fn(StepId) -> Option<&'a (String, (&'a str, String))>,
) {
    let flow = &p.flow;
    let mut found: BTreeMap<(String, String), Vec<(Option<String>, &'static str, &'static str)>> = BTreeMap::new();
    for (i, s) in flow.steps.iter().enumerate() {
        let StepKind::Statement(tree) = &s.kind else { continue };
        let Some((sid, _)) = statement(i) else { continue };
        let (loop_kind, test) = loop_of(tree);
        // The Perform steps, one after another for SORT with two procedures.
        let mut at: Vec<StepId> = s.cases.iter().map(|(t, _)| *t).filter(|&t| matches!(flow.steps[t].kind, StepKind::Perform { .. })).collect();
        let mut seen = HashSet::new();
        while let Some(t) = at.pop() {
            if !seen.insert(t) {
                continue;
            }
            let StepKind::Perform { first, last } = flow.steps[t].kind else { continue };
            let thru = (last != first).then(|| procedure_ids[last].1.clone());
            found.entry((sid.clone(), procedure_ids[first].1.clone())).or_default().push((thru, loop_kind, test));
            at.extend(flow.steps[t].cases.iter().map(|(u, _)| *u).filter(|&u| matches!(flow.steps[u].kind, StepKind::Perform { .. })));
        }
    }
    let label_of = |id: &str| procedure_ids.iter().find(|x| x.1 == id).map_or("Paragraph", |x| x.0);
    for ((from, to), mut all) in found {
        all.sort();
        all.dedup();
        for (thru, loop_kind, test) in &all {
            let mut props = places.unit();
            if let Some(t) = thru {
                props.insert("thru".into(), json!(t));
            }
            props.insert("loop".into(), json!(loop_kind));
            if !test.is_empty() {
                props.insert("test".into(), json!(test));
            }
            let label = match (all.len() > 1, thru) {
                (true, Some(t)) => format!("PERFORMS[{t}]"),
                _ => "PERFORMS".to_string(),
            };
            g.edge_as("PERFORMS", &label, ("Statement", &from), (label_of(&to), &to), props);
        }
    }
}

/// The loop of a PERFORM statement: `once`, `times`, `until` or `varying`, and its test,
/// `before` or `after`, or none for `once`.
fn loop_of(statement: &Rc<Tree>) -> (&'static str, &'static str) {
    let Some(perform) = statement.children().into_iter().find(|c| c.is_node_named("performStatement")) else {
        return ("once", "");
    };
    let kinds = [("times", "times"), ("until", "until"), ("varying", "varying"), ("varyingThrough", "varying"), ("usingResource", "until")];
    let Some((phrase, kind)) = kinds.iter().find_map(|(n, k)| perform.child_named(n).map(|c| (c, *k))) else {
        return ("once", "");
    };
    if kind == "times" {
        return ("times", "before");
    }
    let after = phrase.child_named("testPosition").is_some_and(|t| t.tokens().iter().any(|w| w.text().eq_ignore_ascii_case("AFTER")));
    (kind, if after { "after" } else { "before" })
}
