//! What one call of a program leaves for the next one.
//!
//! A program without INITIAL is in the state in which it was last left when it is called again, and so are the programs in it
//! (HRLHLHPDF804). LOCAL-STORAGE is new in every call. A record of the linkage section is what the caller passes, or keeps the
//! address which SET gave it, unless each call unlinks it (STICKY-LINKAGE, HRCDRHCDIR6S). An EXTERNAL record is of the run unit,
//! so INITIAL does not renew it (HRLHLHPDF409).

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_semantics::calls::{parameters, Local};
use cobaltite_semantics::flow::{StepId, StepKind};
use cobaltite_semantics::{Definition, Model, Outcome, Program, Section};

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
    /// The statements from which what is not known can be done ([`leaves_file`]).
    leaving: Vec<HashSet<StepId>>,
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
        Again { from_outside, by_any, maybe, is_new: (0..programs.len()).map(is_new).collect(), parameters: programs.iter().enumerate().map(|(id, p)| parameters(p, id)).collect(), leaving: leaves_file(model, calls) }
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

    /// The statements of a program from which what is not known can be done, and come back to a program or method of the file.
    pub fn leaving(&self, program: usize) -> &HashSet<StepId> {
        &self.leaving[program]
    }

    /// Whether the storage of an item stays from one call of its program to the next one, of an entry.
    pub fn is_kept(&self, model: &Model, owner: usize, item: usize, entry: StepId) -> bool {
        let p = &model.programs[owner];
        // An index of each call is not kept from one call to the next, whichever section its table is in (T1350).
        if let Some(i) = p.indexes.iter().position(|x| Rc::ptr_eq(&x.name_node, &p.items[item].node)) {
            return !p.index_is_of_each_call(i);
        }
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
    // Without a list in the source, those which are not known are the two which the translator of CICS adds (SC34-7401-00, p. 89).
    let header = p.node.child_named("programDefinition").and_then(|d| d.child_named("procedureDivision")).and_then(|d| d.child_named("header"));
    let is_plain = header.is_none_or(|h| !h.has_child("using") && !h.has_child("copyStatement"));
    let has_parameters = |e: &cobaltite_semantics::calls::Entry| {
        e.gives.is_some() || e.parameters.as_ref().map_or(!is_plain, |all| all.iter().any(|x| !by_cics.iter().any(|n| x.name.eq_ignore_ascii_case(n))))
    };
    p.flow.entries.len() > 1 || p.entries.iter().filter(|e| !e.by_cics).any(has_parameters)
}

/// Whether a program can be called while it is running, and what it does then can leave the file: a CALL of a program which is not
/// known, or an INVOKE, in the program itself or in one of the file which it calls.
pub(crate) fn may_come_round(model: &Model, q: usize, calls: &[Vec<Local>], again: &Again) -> bool {
    let p = &model.programs[q];
    // Not in the name, as MY-RECURSIVE.
    let says_recursive = || crate::sql::below(&p.node, "programIdParagraph").is_some_and(|t| crate::shared::keywords(&t).iter().any(|w| w == "RECURSIVE"));
    let reached = crate::shared::reached(calls, calls[q].iter());
    std::iter::once(q).chain(reached).any(|q| !again.leaving(q).is_empty()) && (p.items.iter().any(|i| i.section == Section::LocalStorage) || says_recursive())
}

/// For each program its statements from which what is not known can be done, and come back to a program or method of the file: a
/// CALL of a program which is not in it, but for the calls of IBM MQ, the invocation of a method or a property, and the creation of
/// an object.
fn leaves_file(model: &Model, calls: &[Vec<Local>]) -> Vec<HashSet<StepId>> {
    let is_mq = |c: &Local| !c.names.is_empty() && c.names.iter().all(|n| crate::mq::call(n).is_some());
    let members = Members::new(model);
    let of = |(p, calls): (&Program, &Vec<Local>)| {
        let mut out: HashSet<StepId> = calls.iter().filter(|c| c.elsewhere && !is_mq(c)).map(|c| c.step).collect();
        out.extend(p.flow.steps.iter().enumerate().filter(|(_, s)| matches!(&s.kind, StepKind::Statement(t) if members.invokes(t))).map(|(step, _)| step));
        out
    };
    model.programs.iter().zip(calls).map(of).collect()
}

/// The statements of a program with a name after `::`, or before OF, of a class which is named by its name (`TYPE C::N`, `C::N`,
/// GUID-CF8F85BD), if that is neither an item found nor a method or property of the file: `member`. It may be a STATIC item, whose
/// use is not in the graph.
pub(crate) fn members_unknown(model: &Model, q: usize) -> HashMap<*const Tree, Vec<&'static str>> {
    let p = &model.programs[q];
    let around: HashSet<&str> = std::iter::successors(Some(q), |&up| model.programs[up].parent).filter(|&up| ["classDefinition", "valueTypeDefinition"].iter().any(|n| model.programs[up].node.has_child(n))).map(|up| model.programs[up].name.trim()).collect();
    let is_class = |r: &&cobaltite_semantics::Reference| match &r.outcome {
        Outcome::Resolved(t) => matches!(t.definition, Definition::Other(i) if model.programs[t.program].others[i].kind == "class"),
        _ => false,
    };
    let classes: HashSet<*const Tree> = p.references.iter().filter(is_class).map(|r| Rc::as_ptr(&r.node)).collect();
    let items: HashSet<*const Tree> = p.references.iter().filter(|r| matches!(&r.outcome, Outcome::Resolved(t) if matches!(t.definition, Definition::Item(_)))).map(|r| Rc::as_ptr(&r.node)).collect();
    // The class the statement is in can be named without a paragraph which has it (HRLHLHCLANU911).
    let names_class = |n: &Rc<Tree>| classes.contains(&Rc::as_ptr(n)) || !items.contains(&Rc::as_ptr(n)) && around.contains(crate::source_words(n).concat().to_uppercase().as_str());
    // With whether it is after `::`: only there a method without parentheses is taken as invoked ([`Members::invokes`]).
    let of_class = |node: &Rc<Tree>| match node.name().unwrap_or_default() {
        "managedExpression" => {
            let is_class = node.has_child("type") || node.child_named("identifier_format2").and_then(|b| crate::sql::below(&b, "dataName")).is_some_and(|n| names_class(&n));
            node.children_named("memberAccess").last().filter(|m| is_class && !m.has_child("managedArguments"))?.child_named("memberName").map(|n| (n, true))
        }
        "qualifiedDataName" => {
            let is_class = node.child_named("qualifier").is_some_and(|q| q.children_named("dataName").iter().any(names_class));
            let by_word = node.children_named("qualifier").iter().any(|q| q.child_tokens().iter().any(|w| ["OF", "IN"].iter().any(|o| w.text().eq_ignore_ascii_case(o))));
            node.child_named("dataName").filter(|_| is_class).map(|n| (n, !by_word))
        }
        _ => None,
    };
    let mut found: Vec<(&Rc<Tree>, (Rc<Tree>, bool))> = Vec::new();
    for s in &p.flow.steps {
        let StepKind::Statement(t) = &s.kind else { continue };
        let mut todo = vec![t.clone()];
        while let Some(node) = todo.pop() {
            found.extend(of_class(&node).map(|name| (t, name)));
            // The statements in this one are steps of their own.
            todo.extend(node.children().into_iter().filter(|c| c.is_node() && !c.is_node_named("statement")));
        }
    }
    if found.is_empty() {
        return HashMap::new();
    }
    let members = Members::new(model);
    let is_method = |name: &str| model.programs.iter().any(|m| m.node.is_node_named("methodDefinition") && cobaltite_semantics::is_member_called(m, name));
    let is_told = |(name, may_invoke): &(Rc<Tree>, bool)| {
        let text = crate::source_words(name).concat().to_uppercase();
        let text = text.trim_matches(['"', '\'']);
        !members.data.contains(&Rc::as_ptr(name)) && !members.properties.contains(text) && !(*may_invoke && is_method(text))
    };
    found.into_iter().filter(|(_, name)| is_told(name)).map(|(t, _)| (Rc::as_ptr(t), vec!["member"])).collect()
}

/// What the names after `::` in a file stand for.
struct Members {
    /// The names which are resolved to data: `G::X` is also X of the group G (HRLHLHCLANU045F001).
    data: HashSet<*const Tree>,
    /// The properties which have statements: the methods with GET PROPERTY or SET PROPERTY (HRLHLHPDFX06) and those of
    /// PROPERTY-ID, whose statements are executed whenever the property is accessed (GUID-DC9A6B61).
    properties: HashSet<String>,
}

impl Members {
    fn new(model: &Model) -> Members {
        let programs = &model.programs;
        let resolved = programs.iter().flat_map(|p| &p.references).filter(|r| matches!(r.outcome, Outcome::Resolved(_))).map(|r| Rc::as_ptr(&r.node));
        let dereferenced = programs.iter().flat_map(|p| &p.dereferences).map(|d| Rc::as_ptr(&d.node));
        let is_property = |p: &&Program| {
            let words = |id: &str| crate::sql::below(&p.node, id).map(|h| crate::shared::keywords(&h)).unwrap_or_default();
            p.node.is_node_named("propertyDefinition") || p.node.is_node_named("methodDefinition") && words("methodIdParagraph").iter().any(|w| w == "PROPERTY")
        };
        Members {
            data: resolved.chain(dereferenced).collect(),
            properties: programs.iter().filter(is_property).map(|p| p.name.trim().to_uppercase()).collect(),
        }
    }

    /// Whether a statement invokes a method: INVOKE, `NEW C(...)`, or `OB::"m"(...)` and `OB::Prop` in an expression.
    fn invokes(&self, t: &Rc<Tree>) -> bool {
        t.has_child("invokeStatement") || self.within(t)
    }

    fn within(&self, node: &Rc<Tree>) -> bool {
        // The statements in this one are steps of their own.
        node.children().iter().filter(|c| !c.is_node_named("statement")).any(|c| self.is_invocation(c) || self.within(c))
    }

    fn is_invocation(&self, node: &Rc<Tree>) -> bool {
        let is_data = |name: &Option<Rc<Tree>>| name.as_ref().is_some_and(|n| self.data.contains(&Rc::as_ptr(n)));
        let text = |name: &Rc<Tree>| crate::source_words(name).concat().to_uppercase();
        match node.name().unwrap_or_default() {
            "creation" => crate::words(node).first().is_some_and(|w| w.eq_ignore_ascii_case("NEW")),
            "managedExpression" => {
                // `A(1)::B(2)` with subscripts and `SELF::N` have the last name resolved to an item.
                node.children_named("memberAccess").last().is_some_and(|m| !is_data(&m.child_named("memberName")))
            }
            // `OB::Prop` and `Prop OF OB`. A name after `::` which is no property here can be one of the class of OB.
            "qualifiedDataName" => {
                let (Some(qualifier), name) = (node.child_named("qualifier"), node.child_named("dataName")) else { return false };
                let Some(name) = name.filter(|n| !self.data.contains(&Rc::as_ptr(n))) else { return false };
                qualifier.child_tokens().iter().any(|t| t.text() == ":") || self.properties.contains(&text(&name))
            }
            _ => false,
        }
    }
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
