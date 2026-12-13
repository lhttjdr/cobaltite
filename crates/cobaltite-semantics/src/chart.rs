//! The flow of control between sections and paragraphs, summed up from the
//! statements in [`Flow`](crate::Flow), for drawing.

use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

use cobaltite_core::trees::Tree;

use crate::flow::{StepId, StepKind};
use crate::uses::gives_back;
use crate::Program;

#[derive(Debug, Default)]
pub struct Chart {
    /// In source order.
    pub nodes: Vec<ChartNode>,
    pub links: Vec<ChartLink>,
}

#[derive(Debug)]
pub struct ChartNode {
    /// In [`Program::procedures`]. `None` for the statements before any
    /// section or paragraph.
    pub procedure: Option<usize>,
    /// Its first statement, if any.
    pub first: Option<Rc<Tree>>,
    /// Whether it can be executed. Always so if the flow is not complete.
    pub reached: bool,
    /// The program can be entered here.
    pub entry: bool,
    /// The run-time system performs it (declaratives).
    pub declarative: bool,
    /// The program can end here.
    pub ends: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum LinkKind {
    /// Up to the end of this node, which is not the target after THRU.
    Perform { last: usize },
    GoTo,
    /// Without a statement which says so: what is next in the source.
    FallThrough,
}

#[derive(Debug)]
pub struct ChartLink {
    /// Indices into [`Chart::nodes`].
    pub from: usize,
    pub to: usize,
    pub kind: LinkKind,
    /// The statements, none for [`LinkKind::FallThrough`].
    pub statements: Vec<Rc<Tree>>,
    /// Whether one of them can be executed. Always so if the flow is not
    /// complete.
    pub reached: bool,
}

impl Program {
    /// The flow of control between its sections and paragraphs.
    pub fn chart(&self) -> Chart {
        let flow = &self.flow;
        let reach = flow.reach();
        let is_reached = |s: StepId| !flow.complete || reach.steps[s];

        let mut nodes: Vec<ChartNode> = Vec::new();
        let before = flow.steps.iter().any(|s| s.procedure.is_none() && matches!(s.kind, StepKind::Statement(_)));
        for procedure in before.then_some(None).into_iter().chain((0..self.procedures.len()).map(Some)) {
            let declarative = procedure.is_some_and(|i| flow.declaratives.contains(&i));
            nodes.push(ChartNode { procedure, first: None, reached: !flow.complete, entry: false, declarative, ends: false });
        }
        let number = |p: Option<usize>| p.map_or(0, |i| i + usize::from(before));
        for &e in &flow.entries {
            nodes[number(flow.steps[e].procedure)].entry = true;
        }

        // The statements which perform something: the steps for that follow them.
        let mut performs: HashMap<StepId, Rc<Tree>> = HashMap::new();
        for s in &flow.steps {
            let StepKind::Statement(statement) = &s.kind else { continue };
            let mut todo = s.next.clone();
            while let Some(n) = todo.pop() {
                if matches!(flow.steps[n].kind, StepKind::Perform { .. }) {
                    performs.insert(n, statement.clone());
                    todo.extend(&flow.steps[n].next);
                }
            }
        }

        let mut links: BTreeMap<(usize, usize, LinkKind), (Vec<Rc<Tree>>, bool)> = BTreeMap::new();
        let mut link = |from, to, kind, statement: Option<&Rc<Tree>>, reached| {
            let found = links.entry((from, number(Some(to)), kind)).or_default();
            found.0.extend(statement.cloned());
            found.1 |= reached;
        };
        let leads_to_end = |p: usize| flow.steps.iter().any(|s| s.next.contains(&flow.procedures[p].1));
        for (id, step) in flow.steps.iter().enumerate() {
            let from = number(step.procedure);
            let reached = is_reached(id);
            let mut falls = Vec::new();
            match &step.kind {
                StepKind::Finish => continue,
                StepKind::End(p) => {
                    // From code which is never executed, control would go on as well.
                    let would = !reach.steps[flow.procedures[*p].0] && leads_to_end(*p);
                    if !reach.falls_through[*p] && !would {
                        continue;
                    }
                    // From a section it is the last paragraph which goes on.
                    if !self.procedures.iter().any(|x| x.section == Some(*p)) {
                        falls.extend(&step.next);
                    }
                }
                StepKind::Statement(s) => {
                    let node = &mut nodes[from];
                    node.first.get_or_insert_with(|| s.clone());
                    let kind = s.children().into_iter().find(|c| c.is_node());
                    let goes = kind.as_ref().is_some_and(|k| k.is_node_named("goToStatement"));
                    let jumps = goes
                        || kind.is_some_and(|k| {
                            ["resumeStatement", "execSQLStatement", "execCICSStatement"].iter().any(|n| k.is_node_named(n))
                        });
                    node.ends |= reached && (step.next.is_empty() && !goes || gives_back(&step.kind));
                    // An embedded statement also goes to what is next.
                    let next = (0..self.procedures.len())
                        .find(|&i| self.procedures[i].section == step.procedure && !flow.declaratives.contains(&i));
                    for &n in &step.next {
                        match flow.steps[n].kind {
                            StepKind::Start(to) if goes || jumps && next != Some(to) => link(from, to, LinkKind::GoTo, Some(s), reached),
                            _ => falls.push(n),
                        }
                    }
                }
                StepKind::Perform { first, last } => {
                    let last = number(Some(*last));
                    link(from, *first, LinkKind::Perform { last }, performs.get(&id), reached);
                    falls.extend(&step.next);
                }
                StepKind::Start(_) | StepKind::Round(_) => falls.extend(&step.next),
            }
            // To what is next, through the ends of sections.
            while let Some(n) = falls.pop() {
                // What is after a PERFORM is not, if it does not return.
                let reached = reached && is_reached(n);
                match flow.steps[n].kind {
                    StepKind::Start(to) => link(from, to, LinkKind::FallThrough, None, reached),
                    StepKind::Finish => nodes[from].ends |= reached,
                    StepKind::End(p) if step.procedure != Some(p) && reach.falls_through[p] => falls.extend(&flow.steps[n].next),
                    _ => {}
                }
            }
        }

        for (id, step) in flow.steps.iter().enumerate() {
            if !matches!(step.kind, StepKind::Finish) {
                nodes[number(step.procedure)].reached |= is_reached(id);
            }
        }
        let links = links.into_iter().map(|((from, to, kind), (statements, reached))| ChartLink { from, to, kind, statements, reached });
        Chart { links: links.collect(), nodes }
    }
}
