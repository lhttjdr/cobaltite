//! What one call of a program leaves for the next one.
//!
//! A program without INITIAL is in the state in which it was last left when it is called again, and so are the programs in it
//! (HRLHLHPDF804). Only LOCAL-STORAGE is new in every call, and the linkage section is what the caller passes.

use std::collections::{HashMap, HashSet};

use cobaltite_semantics::calls::within;
use cobaltite_semantics::flow::StepId;
use cobaltite_semantics::{Model, Program, Section};

use crate::control::{Cfg, Node};

/// The programs of a source file which can be called again.
pub(crate) struct Again {
    /// By a program of another file, after which nothing else is known.
    from_outside: Vec<bool>,
    by_any: Vec<bool>,
}

impl Again {
    pub fn new(model: &Model, cfgs: &[Cfg]) -> Again {
        let programs = &model.programs;
        let from_outside: Vec<bool> = programs.iter().map(|p| p.parent.is_none_or(|o| programs[o].is_object) && is_called(p)).collect();
        // The CALLs which can go to each program: the caller and the step. One whose program is not known can go to those in
        // the caller.
        let mut sites: Vec<Vec<(usize, StepId)>> = vec![Vec::new(); programs.len()];
        for (caller, calls) in within(model).iter().enumerate() {
            for c in calls {
                let inside = programs.iter().enumerate().filter(|(_, p)| c.names.is_empty() && p.parent == Some(caller)).map(|(q, _)| q);
                let to: HashSet<usize> = c.to.iter().map(|&(q, _)| q).chain(inside).collect();
                to.into_iter().for_each(|q| sites[q].push((caller, c.step)));
            }
        }
        let twice = |s: &Vec<(usize, StepId)>| match s.first() {
            Some(first) if s.iter().all(|x| x.0 == first.0) => comes_again(&cfgs[first.0], s),
            _ => s.len() > 1,
        };
        let mut by_any: Vec<bool> = from_outside.iter().zip(&sites).map(|(&o, s)| o || twice(s)).collect();
        // What is called by a program which is called again.
        while let Some(q) = (0..programs.len()).find(|&q| !by_any[q] && sites[q].iter().any(|&(caller, _)| by_any[caller])) {
            by_any[q] = true;
        }
        // INITIAL counts for the programs in it as well.
        let is_new = |q: usize| std::iter::successors(Some(q), |&q| programs[q].parent).any(|q| programs[q].is_initial);
        let kept = |all: Vec<bool>| all.into_iter().enumerate().map(|(q, x)| x && !is_new(q)).collect();
        Again { from_outside: kept(from_outside), by_any: kept(by_any) }
    }

    pub fn is_called(&self, program: usize) -> bool {
        self.by_any[program]
    }

    pub fn is_called_from_outside(&self, program: usize) -> bool {
        self.from_outside[program]
    }
}

/// Whether the source tells that a program is called by others: it has an ENTRY statement, parameters or RETURNING. Not the
/// parameters of a program for CICS, which starts it with new data.
fn is_called(p: &Program) -> bool {
    let has_parameters = |e: &cobaltite_semantics::calls::Entry| e.returned.is_some() || e.parameters.as_ref().is_none_or(|all| !all.is_empty());
    let for_cics = crate::sql::below(&p.node, "execCICSStatement").is_some();
    p.flow.entries.len() > 1 || !for_cics && p.entries.iter().filter(|e| !e.by_cics).any(has_parameters)
}

/// Whether the flow of a program comes from one of some statements to another one of them, or back to it.
fn comes_again(cfg: &Cfg, sites: &[(usize, StepId)]) -> bool {
    let mut after: HashMap<Node, Vec<Node>> = HashMap::new();
    for &(a, b) in &cfg.edges {
        after.entry(a).or_default().push(b);
    }
    let mut seen: HashSet<Node> = HashSet::new();
    let mut todo: Vec<Node> = sites.iter().map(|&(_, step)| Node::Statement(step)).collect();
    while let Some(x) = todo.pop() {
        todo.extend(after.get(&x).into_iter().flatten().filter(|&&next| seen.insert(next)));
    }
    sites.iter().any(|&(_, step)| seen.contains(&Node::Statement(step)))
}

/// Whether the storage of an item stays from one call to the next.
pub(crate) fn is_kept(p: &Program, item: usize) -> bool {
    !matches!(p.items[item].section, Section::LocalStorage | Section::Linkage | Section::Block)
}
