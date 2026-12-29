//! What one call of a program leaves for the next one.
//!
//! A program without INITIAL is in the state in which it was last left when it is called again, and so are the programs in it
//! (HRLHLHPDF804). LOCAL-STORAGE is new in every call. A record of the linkage section is what the caller passes, or keeps the
//! address which SET gave it, unless each call unlinks it (STICKY-LINKAGE, HRCDRHCDIR6S). An EXTERNAL record is of the run unit,
//! so INITIAL does not renew it (HRLHLHPDF409).

use std::collections::{HashMap, HashSet};

use cobaltite_core::trees::Tree;
use cobaltite_semantics::calls::{parameters, Local};
use cobaltite_semantics::flow::{StepId, StepKind};
use cobaltite_semantics::{Model, Program, Section};

use crate::control::{Cfg, Node};

/// Which programs of a source file are called again.
pub(crate) struct Again {
    /// By a program of another file, after which nothing else is known.
    from_outside: Vec<bool>,
    by_any: Vec<bool>,
    /// The source does not tell it, but it may be.
    maybe: Vec<bool>,
    /// Its data is new in every call.
    is_new: Vec<bool>,
    /// The records which are passed for each entry.
    parameters: Vec<HashMap<StepId, HashSet<usize>>>,
}

impl Again {
    pub fn new(model: &Model, cfgs: &[Cfg], calls: &[Vec<Local>]) -> Again {
        let programs = &model.programs;
        let is_top = |p: &Program| p.parent.is_none_or(|o| programs[o].is_object);
        let from_outside: Vec<bool> = programs.iter().map(|p| is_top(p) && is_called(p)).collect();
        // The CALLs which can go to each program: the caller and the step. One whose program is not known can go to those in
        // the caller.
        let mut sites: Vec<Vec<(usize, StepId)>> = vec![Vec::new(); programs.len()];
        for (caller, calls) in calls.iter().enumerate() {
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
        // One which never goes back is not called again.
        let mut maybe: Vec<bool> = programs.iter().zip(cfgs).map(|(p, cfg)| is_top(p) && !cfg.leaves.is_empty()).collect();
        // What is called by a program which is called again.
        for all in [&mut by_any, &mut maybe] {
            while let Some(q) = (0..programs.len()).find(|&q| !all[q] && sites[q].iter().any(|&(caller, _)| all[caller])) {
                all[q] = true;
            }
        }
        by_any.iter().zip(&mut maybe).filter(|(known, _)| **known).for_each(|(_, m)| *m = false);
        // INITIAL counts for the programs in it as well.
        let is_new = |q: usize| std::iter::successors(Some(q), |&q| programs[q].parent).any(|q| programs[q].is_initial);
        Again { from_outside, by_any, maybe, is_new: (0..programs.len()).map(is_new).collect(), parameters: programs.iter().map(parameters).collect() }
    }

    pub fn is_called(&self, program: usize) -> bool {
        self.by_any[program]
    }

    pub fn is_called_from_outside(&self, program: usize) -> bool {
        self.from_outside[program]
    }

    pub fn may_be_called(&self, program: usize) -> bool {
        self.maybe[program]
    }

    pub fn is_new(&self, program: usize) -> bool {
        self.is_new[program]
    }

    /// Whether the storage of an item stays from one call of its program to the next one, of an entry.
    pub fn is_kept(&self, model: &Model, owner: usize, item: usize, entry: StepId) -> bool {
        let p = &model.programs[owner];
        match p.items[item].section {
            Section::LocalStorage | Section::Block => false,
            Section::Linkage => self.keeps_link(model, owner, item, entry),
            _ => p.items[item].external || !self.is_new[owner],
        }
    }

    /// Whether a record of the linkage section still has its address in the next call of an entry. With STICKY-LINKAGE"1" only
    /// the parameters of the entry which is called are unlinked, with "2" none.
    pub fn keeps_link(&self, model: &Model, program: usize, record: usize, entry: StepId) -> bool {
        let settings = &model.programs[program].settings;
        let is_passed = || self.parameters[program].get(&entry).is_some_and(|all| all.contains(&record));
        settings.keeps_all_links || settings.keeps_links != Some(false) && !is_passed()
    }
}

/// Whether the source tells that a program is called by others: it has an ENTRY statement, parameters or RETURNING. Not
/// those which CICS passes to a program which it starts, with new data.
fn is_called(p: &Program) -> bool {
    let by_cics = ["DFHEIBLK", "DFHCOMMAREA"];
    let has_parameters = |e: &cobaltite_semantics::calls::Entry| {
        e.returned.is_some() || e.parameters.as_ref().is_none_or(|all| all.iter().any(|x| !by_cics.iter().any(|n| x.name.eq_ignore_ascii_case(n))))
    };
    p.flow.entries.len() > 1 || p.entries.iter().filter(|e| !e.by_cics).any(has_parameters)
}

/// Whether a program can be called while it is running, and what it does then can leave the file: a CALL of a program which is not
/// known, or an INVOKE, in the program itself or in one of the file which it calls.
pub(crate) fn may_come_round(model: &Model, q: usize, calls: &[Vec<Local>]) -> bool {
    let p = &model.programs[q];
    let says_recursive = || {
        let paragraph = crate::sql::below(&p.node, "programIdParagraph");
        paragraph.is_some_and(|t: std::rc::Rc<Tree>| t.all_text().to_uppercase().split(|c: char| !c.is_alphanumeric()).any(|w| w == "RECURSIVE"))
    };
    let leaves = |q: usize| !leaves_file(&model.programs[q], &calls[q]).is_empty();
    let reached = crate::shared::reached(calls, calls[q].iter());
    std::iter::once(q).chain(reached).any(leaves) && (p.items.iter().any(|i| i.section == Section::LocalStorage) || says_recursive())
}

/// The statements of a program from which what is not known can be done, and come back to a program or method of the file: a CALL of
/// a program which is not in it, but for the calls of IBM MQ, and the invocation of a method or the creation of an object.
pub(crate) fn leaves_file(p: &Program, calls: &[Local]) -> HashSet<StepId> {
    let is_mq = |c: &Local| !c.names.is_empty() && c.names.iter().all(|n| crate::mq::call(n).is_some());
    let mut out: HashSet<StepId> = calls.iter().filter(|c| c.elsewhere && !is_mq(c)).map(|c| c.step).collect();
    out.extend(p.flow.steps.iter().enumerate().filter(|(_, s)| matches!(&s.kind, StepKind::Statement(t) if invokes(t))).map(|(step, _)| step));
    out
}

/// Whether a statement invokes a method: INVOKE, `NEW C(...)`, or `OB::"m"(...)` in an expression.
fn invokes(t: &std::rc::Rc<Tree>) -> bool {
    // The statements in this one are steps of their own.
    fn within(node: &std::rc::Rc<Tree>) -> bool {
        node.children().iter().any(|c| match () {
            _ if c.is_node_named("statement") => false,
            _ if c.is_node_named("creation") && crate::words(c).first().is_some_and(|w| w.eq_ignore_ascii_case("NEW")) => true,
            _ if c.is_node_named("memberAccess") && c.has_child("managedArguments") => true,
            _ => within(c),
        })
    }
    t.has_child("invokeStatement") || within(t)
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
