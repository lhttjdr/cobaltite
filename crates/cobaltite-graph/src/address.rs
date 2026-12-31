//! Which items an item of the linkage section stands for after SET ADDRESS OF (formats 3 and 4 of SET, HRLHLHPDFC03).
//!
//! What an item stands for at a statement is what the SET statements which can come before it give it. For the pointers the
//! order does not count: one holds every address which the programs of the file give it anywhere. Where a pointer gets a value
//! in another way, as from the caller, it is not known.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_semantics::flow::{StepId, StepKind};
use cobaltite_semantics::pointer_coercion::{address_moves, End, From};
use cobaltite_semantics::{share_storage, text_of, Access, Definition, Model, Outcome, Program, Section, Usage, Use};

use crate::control::{Cfg, Node};
use crate::data::storage_root;
use crate::shared::Shared;

/// Where an address points: at the start of an item, or `moved`: somewhere in its record.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(crate) struct Place {
    pub owner: usize,
    pub item: usize,
    pub moved: bool,
}

/// For a node and a record, by the program and the first item, what the record can stand for there.
pub(crate) type Places = HashMap<(Node, (usize, usize)), BTreeSet<Place>>;

/// What an address can be.
#[derive(Clone, Default, PartialEq, Eq)]
struct Value {
    places: BTreeSet<Place>,
    /// Something else as well.
    unknown: bool,
}

/// What holds an address: a pointer, or the special register ADDRESS OF of a record. The program and the item.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Holder {
    Pointer(usize, usize),
    Address(usize, usize),
}

#[derive(Clone, Copy)]
enum Source {
    AddressOf(Place),
    Pointer(usize, usize),
    /// UP and DOWN BY: the new address is in the same record.
    Moved,
    Null,
    Unknown,
}

/// A SET of one holder.
struct Given {
    program: usize,
    step: StepId,
    to: Holder,
    from: Source,
}

/// A record of the linkage section after a SET ADDRESS OF: the program and its first item, and what it stands for.
struct Record {
    record: (usize, usize),
    value: Value,
}

#[derive(Default)]
pub(crate) struct Addresses {
    values: BTreeMap<Holder, Value>,
    /// The records which each statement gives another address, by the program and the step: the program and the first item,
    /// with what they stand for then.
    given: BTreeMap<(usize, StepId), Vec<Record>>,
    /// The statements which give an address that is not known.
    unknown: BTreeSet<(usize, StepId)>,
}

impl Addresses {
    pub fn new(model: &Model, shared: &Shared) -> Addresses {
        let mut all: Vec<Given> = Vec::new();
        for q in 0..model.programs.len() {
            sets(model, q, &mut all);
        }
        let mut out = Addresses::default();
        // The records whose address a statement other than SET can change.
        for (owner, p) in model.programs.iter().enumerate() {
            for u in p.uses.iter().filter(|u| takes_address(u)) {
                let root = storage_root(p, u.item);
                if p.items[root].section != Section::Linkage {
                    continue;
                }
                out.values.entry(Holder::Address(owner, root)).or_default();
                // After a condition which HANDLE or IGNORE CONDITION takes, the record has the address from before.
                if let (Some(true), Some(step), false) = (u.new_address, u.step, takes_conditions(&model.programs[u.program])) {
                    let value = Value { places: BTreeSet::new(), unknown: true };
                    out.given.entry((u.program, step)).or_default().push(Record { record: (owner, root), value });
                }
            }
        }
        if out.values.is_empty() && !all.iter().any(|g| matches!(g.to, Holder::Address(..))) {
            return out;
        }
        for g in &all {
            out.values.entry(g.to).or_default();
            if let Source::Pointer(owner, item) = g.from {
                out.values.entry(Holder::Pointer(owner, item)).or_default();
            }
        }
        let set_at: BTreeSet<(usize, StepId)> = all.iter().map(|g| (g.program, g.step)).collect();
        let mut passed: Vec<(usize, StepId)> = Vec::new();
        for (holder, value) in out.values.iter_mut() {
            value.unknown = match *holder {
                Holder::Pointer(owner, item) => {
                    let p = &model.programs[owner];
                    let root = storage_root(p, item);
                    let elsewhere = |u: &&Use| share_storage(p, u.item, item) && gives_another(model, u, &set_at);
                    p.items[root].section == Section::Linkage || p.items[root].external || p.uses.iter().any(|u| elsewhere(&u))
                }
                Holder::Address(owner, root) => {
                    let p = &model.programs[owner];
                    let mut uses = p.uses.iter().filter(|u| storage_root(p, u.item) == root && takes_address(u)).peekable();
                    let is_passed = uses.peek().is_some();
                    passed.extend(uses.filter_map(|u| Some((u.program, u.step?))));
                    // What other programs can name is followed in another way (`shared`), without this.
                    is_passed || shared.has(owner, root)
                }
            };
        }
        out.unknown.extend(passed);
        let mut changed = true;
        while changed {
            changed = false;
            for g in &all {
                let mut value = out.value_of(model, &g.from, g.to);
                if value.places.iter().any(|x| shared.has(x.owner, storage_root(&model.programs[x.owner], x.item))) {
                    value.unknown = true;
                }
                if value.unknown && matches!(g.to, Holder::Address(..)) {
                    out.unknown.insert((g.program, g.step));
                }
                let known = out.values.entry(g.to).or_default();
                let before = (known.places.len(), known.unknown);
                known.places.extend(value.places);
                known.unknown |= value.unknown;
                changed |= before != (known.places.len(), known.unknown);
            }
        }
        for g in &all {
            if let Holder::Address(owner, root) = g.to {
                let value = out.value_of(model, &g.from, g.to);
                out.given.entry((g.program, g.step)).or_default().push(Record { record: (owner, root), value });
            }
        }
        out
    }

    fn value_of(&self, model: &Model, from: &Source, to: Holder) -> Value {
        let held = |h: Holder| match h {
            Holder::Address(..) => self.values.get(&h).cloned().unwrap_or_default(),
            // Pointers which share storage, as with REDEFINES, hold what any of them got.
            Holder::Pointer(owner, item) => {
                let mut value = Value::default();
                for (other, v) in &self.values {
                    if matches!(*other, Holder::Pointer(o, i) if o == owner && share_storage(&model.programs[owner], i, item)) {
                        value.places.extend(&v.places);
                        value.unknown |= v.unknown;
                    }
                }
                value
            }
        };
        match *from {
            Source::Null => Value::default(),
            Source::Unknown => Value { places: BTreeSet::new(), unknown: true },
            Source::Pointer(owner, item) => held(Holder::Pointer(owner, item)),
            Source::Moved => {
                let value = held(to);
                Value { places: value.places.into_iter().map(|x| Place { moved: true, ..x }).collect(), unknown: value.unknown }
            }
            Source::AddressOf(place) => {
                // The address of an item in the linkage section can be that of what it stands for.
                let p = &model.programs[place.owner];
                let root = storage_root(p, place.item);
                let mut value = held(Holder::Address(place.owner, root));
                let moved = place.moved || place.item != root;
                value.places = value.places.into_iter().map(|x| Place { moved: x.moved || moved, ..x }).collect();
                value.places.insert(place);
                value
            }
        }
    }

    /// What the records of the linkage section can stand for right before each node of the flow of a program: from each SET
    /// ADDRESS OF on, up to the next one for the same record. `stays`: whether a record still has its address in the next call of
    /// an entry.
    pub fn places(&self, q: usize, cfg: &Cfg, stays: &dyn Fn(usize, StepId) -> bool) -> Places {
        let mut out: Places = HashMap::new();
        if self.given.is_empty() {
            return out;
        }
        let mut after: HashMap<Node, Vec<Node>> = HashMap::new();
        for &(a, b) in &cfg.edges {
            after.entry(a).or_default().push(b);
        }
        for (&(_, step), records) in self.given.range((q, 0)..(q + 1, 0)) {
            for Record { record, value } in records {
                let mut seen = HashSet::new();
                let mut todo = vec![Node::Statement(step)];
                let next_call: Vec<Node> = cfg.entries.iter().filter(|(entry, _)| stays(record.1, **entry)).flat_map(|(_, nodes)| nodes.iter().copied()).collect();
                while let Some(x) = todo.pop() {
                    let again = if cfg.leaves.contains(&x) { &next_call[..] } else { &[] };
                    for &next in after.get(&x).into_iter().flatten().chain(again).filter(|&&n| seen.insert(n)) {
                        let places = value.places.iter().filter(|x| (x.owner, x.item) != *record);
                        out.entry((next, *record)).or_default().extend(places);
                        let again = matches!(next, Node::Statement(s) if self.given.get(&(q, s)).is_some_and(|r| r.iter().any(|r| r.record == *record)));
                        if !again {
                            todo.push(next);
                        }
                    }
                }
            }
        }
        out
    }

    /// The records which stand for something else after a statement, so that what was written by their names before is not
    /// what they name now. Not where that something is not known, nor where another item can stand for the record.
    pub fn renewed(&self, program: usize, step: StepId) -> impl Iterator<Item = (usize, usize)> + '_ {
        let stands = |record: (usize, usize)| self.values.values().any(|v| v.places.iter().any(|x| (x.owner, x.item) == record));
        self.given.get(&(program, step)).into_iter().flatten().filter(move |r| !r.value.unknown && !stands(r.record)).map(|r| r.record)
    }

    /// The records which a statement gives another address, known or not.
    pub fn given_at(&self, program: usize, step: StepId) -> impl Iterator<Item = (usize, usize)> + '_ {
        self.given.get(&(program, step)).into_iter().flatten().map(|r| r.record)
    }

    /// Whether two items can be the same storage, one or both of them in a record of the linkage section after SET ADDRESS OF.
    pub fn may_share(&self, model: &Model, a: (usize, usize), b: (usize, usize)) -> bool {
        let stands_for = |(owner, item): (usize, usize)| {
            let p = &model.programs[owner];
            let held = self.values.get(&Holder::Address(owner, storage_root(p, item)));
            held.into_iter().flat_map(|v| &v.places).map(|x| (x.owner, storage_root(&model.programs[x.owner], x.item))).collect::<BTreeSet<_>>()
        };
        if a.0 == b.0 && share_storage(&model.programs[a.0], a.1, b.1) {
            return true;
        }
        let own = |(owner, item): (usize, usize)| (owner, storage_root(&model.programs[owner], item));
        let (of_a, of_b) = (stands_for(a), stands_for(b));
        of_a.contains(&own(b)) || of_b.contains(&own(a)) || !of_a.is_disjoint(&of_b)
    }

    /// `address` for the statements which give an item an address that is not known.
    pub fn unknowns(&self, model: &Model, q: usize) -> HashMap<*const Tree, Vec<&'static str>> {
        let of = |&(program, step): &(usize, StepId)| match &model.programs[program].flow.steps[step].kind {
            StepKind::Statement(t) if program == q => Some((Rc::as_ptr(t), vec!["address"])),
            _ => None,
        };
        self.unknown.iter().filter_map(of).collect()
    }
}

/// Whether a use of a pointer gives it an address which is not known here, as EXEC CICS GETMAIN does. INITIALIZE gives NULL.
fn gives_another(model: &Model, u: &Use, set_at: &BTreeSet<(usize, StepId)>) -> bool {
    let writes = !matches!(u.access, Access::Read | Access::Length);
    let Some(step) = u.step else { return false };
    let StepKind::Statement(t) = &model.programs[u.program].flow.steps[step].kind else { return writes };
    writes && !set_at.contains(&(u.program, step)) && !t.has_child("initializeStatement")
}

/// Whether a program goes on after a CICS command which failed: HANDLE CONDITION, IGNORE CONDITION.
fn takes_conditions(p: &Program) -> bool {
    p.flow.steps.iter().any(|s| match &s.kind {
        StepKind::Statement(t) => crate::sql::below(t, "cicsStatement").and_then(|c| c.child_named("command")).is_some_and(|c| {
            let word = c.all_text().trim().to_uppercase();
            word.starts_with("HANDLE") || word.starts_with("IGNORE") || word.starts_with("PUSH") || word.starts_with("POP")
        }),
        _ => false,
    })
}

/// Whether a statement other than SET can change ADDRESS OF an item: a CALL or INVOKE which passes it, not BY CONTENT or BY
/// VALUE, or an EXEC CICS which gives it.
fn takes_address(u: &Use) -> bool {
    let is = |n: &str| u.node.ancestor(n).is_some();
    u.new_address.is_some() || u.access == Access::Any && u.argument.is_none() && is("addressOf") && (is("callStatement") || is("invokeStatement")) && !is("byContent") && !is("byValue")
}

/// The SET and MOVE statements of a program which give addresses.
fn sets(model: &Model, q: usize, out: &mut Vec<Given>) {
    let p = &model.programs[q];
    let mut refs: HashMap<*const Tree, (usize, usize)> = HashMap::new();
    for r in &p.references {
        if let Outcome::Resolved(t) = &r.outcome {
            if let Definition::Item(i) = t.definition {
                refs.insert(Rc::as_ptr(&r.node), (t.program, i));
            }
        }
    }
    let is_pointer = |(owner, item): (usize, usize)| model.programs[owner].items[item].usage == Usage::Pointer;
    for (step, s) in p.flow.steps.iter().enumerate() {
        let StepKind::Statement(t) = &s.kind else { continue };
        let Some(statement) = ["setStatement", "moveStatement"].iter().find_map(|n| t.child_named(n)) else { continue };
        for of in address_moves(&statement) {
            let targets = of.receivers.iter().filter_map(|r| match item_in(&r.node, &refs)? {
                (owner, item) if r.node.is_node_named("addressOf") => Some(Holder::Address(owner, storage_root(&model.programs[owner], item))),
                i if is_pointer(i) => Some(Holder::Pointer(i.0, i.1)),
                _ => None,
            });
            let targets: Vec<Holder> = targets.collect();
            if targets.is_empty() {
                continue;
            }
            let from = match of.from {
                From::Moved => Source::Moved,
                From::Value(End { node: x, .. }) if is_null(&x) => Source::Null,
                // [MF] The address of a program, not of the item with its name.
                From::Value(End { node: x, .. }) if cobaltite_semantics::is_program_address(&x) => Source::Unknown,
                From::Value(End { node: x, .. }) if ["addressOf", "dataAddressIdentifier"].iter().any(|n| x.is_node_named(n)) || x.has_child("dataAddressIdentifier") => match item_in(&x, &refs) {
                    Some((owner, item)) => {
                        let moved = ["subscript", "referenceModifier"].iter().any(|n| crate::sql::below(&x, n).is_some()) || in_table(&model.programs[owner], item);
                        Source::AddressOf(Place { owner, item, moved })
                    }
                    None => Source::Unknown,
                },
                From::Value(End { node: x, .. }) => match item_in(&x, &refs).filter(|&i| is_pointer(i)) {
                    Some((owner, item)) if !x.is_node_named("arithmeticExpression") => Source::Pointer(owner, item),
                    _ => Source::Unknown,
                },
            };
            out.extend(targets.iter().map(|&to| Given { program: q, step, to, from }));
        }
    }
}

/// NULL, as SET and as MOVE have it.
fn is_null(x: &Rc<Tree>) -> bool {
    x.is_node_named("null") || ["NULL", "NULLS"].iter().any(|n| text_of(x).eq_ignore_ascii_case(n))
}

/// Whether an item is in a table, so that its address is that of one of several.
fn in_table(p: &Program, item: usize) -> bool {
    std::iter::successors(Some(item), |&i| p.items[i].parent).any(|i| p.items[i].occurs.is_some())
}

/// The item which a node names, not one of its subscripts.
fn item_in(node: &Rc<Tree>, refs: &HashMap<*const Tree, (usize, usize)>) -> Option<(usize, usize)> {
    if let Some(&found) = refs.get(&Rc::as_ptr(node)) {
        return Some(found);
    }
    let inside = |c: &&Rc<Tree>| !c.is_node_named("subscript") && !c.is_node_named("referenceModifier");
    node.children().iter().filter(inside).find_map(|c| item_in(c, refs))
}
