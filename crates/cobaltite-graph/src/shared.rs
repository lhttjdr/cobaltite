//! `REACHES` between the programs of one source file, for the storage which more than one of them can name: the items with
//! GLOBAL and the records with EXTERNAL. The storage of a program which can call itself is taken in the same way: the calls
//! of it which are open at one time share it.
//!
//! A CALL is taken as what the entry it goes to does to that storage ([`Effect`]): the writes which are there when the program
//! comes back, and those from before the CALL which are still there. So what one caller wrote does not come back to
//! another one. The reads of a called program get what is there at any of the CALLs of it.
//!
//! The data of a class, a class object or an object stays between the invocations of its methods (HRLHLHOOXT04 to HRLHLHOOXT06),
//! and which method is invoked next is not known. So what is there where a method goes back, or where it does something from
//! which another method can be invoked ([`Again::leaving`]), is there at the start of every method, and after each
//! such statement. The objects of one class are not told apart.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_semantics::calls::{external_name, Local};
use cobaltite_semantics::flow::{StepId, StepKind};
use cobaltite_semantics::picture::Category;
use cobaltite_semantics::{share_storage, Access, Model, Moved, Program, Section, Usage, Use};

use crate::again::Again;
use crate::control::Cfg;
use crate::data::{events, node_index, storage_root, Def, Into, Read};
use crate::moved::{covers, Count, Spot};
use crate::pieces::{meet, Bytes, Cuts};

/// The storage of an item which other programs of the run unit can name.
#[derive(Clone, PartialEq, Eq, Hash)]
enum Storage {
    /// Of the program and the first item there: with GLOBAL, of a program which can call itself, or of a class or an object.
    Global(usize, usize),
    /// Of a record.
    External(String),
    /// Of the records of a file, by its name.
    ExternalFile(String),
}

/// Which items of the programs of a source file others can name. Empty for a file with one program.
pub(crate) struct Shared {
    storage: Vec<HashMap<usize, Storage>>,
}

impl Shared {
    pub fn new(model: &Model, calls: &[Vec<Local>]) -> Shared {
        let is_alone = model.programs.len() < 2;
        let of = |(owner, p): (usize, &Program)| {
            let mut out = HashMap::new();
            let calls_itself = reached(calls, calls[owner].iter()).contains(&owner);
            if is_alone && !calls_itself {
                return out;
            }
            for (i, item) in p.items.iter().enumerate().filter(|(_, item)| item.parent.is_none()) {
                let root = storage_root(p, i);
                let file = item.file.map(|f| &p.files[f]);
                let external_file = file.and_then(|f| external_name(&p.settings, f.description.as_ref()?, &f.name));
                if let Some(name) = external_file {
                    out.insert(root, Storage::ExternalFile(name.to_uppercase()));
                } else if item.external {
                    let name = item.name.as_deref().unwrap_or_default();
                    out.insert(root, Storage::External(external_name(&p.settings, &item.node, name).unwrap_or_else(|| name.to_uppercase())));
                } else if item.global || file.is_some_and(|f| f.global) || (calls_itself || p.is_object) && !matches!(item.section, Section::LocalStorage | Section::Linkage | Section::Block) {
                    out.entry(root).or_insert(Storage::Global(owner, root));
                }
            }
            out
        };
        Shared { storage: model.programs.iter().enumerate().map(of).collect() }
    }

    /// Whether other programs can name the storage which has an item as its first one.
    pub fn has(&self, owner: usize, root: usize) -> bool {
        self.storage[owner].contains_key(&root)
    }

    fn of(&self, model: &Model, owner: usize, item: usize) -> Option<&Storage> {
        self.storage[owner].get(&storage_root(&model.programs[owner], item))
    }

    /// The CALLs of a program which pass an item by reference to a program which also uses that storage by a name of its
    /// own, or calls one which does: `alias`. What is done there by one of the two names is not told of the other.
    pub fn aliases(&self, model: &Model, calls: &[Vec<Local>], q: usize) -> HashMap<*const Tree, Vec<&'static str>> {
        let mut out = HashMap::new();
        if self.storage.iter().all(HashMap::is_empty) {
            return out;
        }
        for c in &calls[q] {
            let passed: Vec<&Storage> = model
                .programs
                .iter()
                .enumerate()
                .flat_map(|(owner, p)| p.uses.iter().map(move |u| (owner, u)))
                .filter(|(_, u)| u.program == q && u.step == Some(c.step) && u.argument.is_some() && u.access == Access::Any)
                .filter_map(|(owner, u)| self.of(model, owner, u.item))
                .collect();
            if passed.is_empty() {
                continue;
            }
            let called = reached(calls, std::iter::once(c));
            let uses = |(owner, p): (usize, &Program)| p.uses.iter().any(|u| u.step.is_some() && called.contains(&u.program) && u.access != Access::Length && self.of(model, owner, u.item).is_some_and(|s| passed.contains(&s)));
            if let (true, StepKind::Statement(t)) = (model.programs.iter().enumerate().any(uses), &model.programs[q].flow.steps[c.step].kind) {
                out.insert(Rc::as_ptr(t), vec!["alias"]);
            }
        }
        out
    }
}

/// The CALLs and INVOKEs of a program which pass one storage by reference at two places, `USING A A`: `alias`. What is written
/// there by one parameter is read by the other (HRLHLHPDF804), and only the caller knows it. So do the parentheses after a
/// method, `OB::M(A A)`, also in another statement (HRLHLHCLANU045F009). Not for parts which literals say to be apart, `T(1) T(2)`.
pub(crate) fn twice(model: &Model, (shared, addresses): (&Shared, &crate::address::Addresses), calls: &[Vec<Local>], q: usize) -> HashMap<*const Tree, Vec<&'static str>> {
    let is_mq = |c: &Local| !c.names.is_empty() && c.names.iter().all(|n| crate::mq::call(n).is_some());
    let mut passed: BTreeMap<StepId, Vec<(usize, &Use)>> = BTreeMap::new();
    for (owner, p) in model.programs.iter().enumerate() {
        for u in p.uses.iter().filter(|u| u.program == q && u.access == Access::Any && (u.argument.is_some() || u.in_out)) {
            if let Some(step) = u.step {
                passed.entry(step).or_default().push((owner, u));
            }
        }
    }
    let mut out = HashMap::new();
    for (step, all) in passed {
        let StepKind::Statement(t) = &model.programs[q].flow.steps[step].kind else { continue };
        if calls[q].iter().any(|c| c.step == step && is_mq(c)) {
            continue;
        }
        // What one invocation gets: that of the statement, or that of the parentheses the item is in.
        let is_call = t.has_child("callStatement") || t.has_child("invokeStatement");
        let all: Vec<(usize, &Use, Option<Rc<Tree>>)> = all.into_iter().map(|(owner, u)| (owner, u, parentheses(&u.node))).filter(|(_, _, by)| is_call || by.is_some()).collect();
        let is_one = |a: &Option<Rc<Tree>>, b: &Option<Rc<Tree>>| match (a, b) {
            (Some(a), Some(b)) => Rc::ptr_eq(a, b),
            (None, None) => true,
            _ => false,
        };
        let shares = |(k, (owner, u, by)): (usize, &(usize, &Use, Option<Rc<Tree>>))| {
            all[k + 1..].iter().any(|(other, v, of)| {
                is_one(by, of) && !Rc::ptr_eq(&u.node, &v.node) && !(owner == other && are_apart(&model.programs[*owner], u, v)) && addresses.may_share(model, (*owner, u.item), (*other, v.item))
            })
        };
        // The data of an object which a method of it gets as a parameter and also uses by its name.
        let is_used = |(owner, u, by): &(usize, &Use, Option<Rc<Tree>>)| {
            let owner = *owner;
            let root = storage_root(&model.programs[owner], u.item);
            let name = by.as_ref().map_or_else(|| message(t), member_before);
            let gets = |m: usize| is_method_of(model, m, owner) && name.as_ref().is_none_or(|name| cobaltite_semantics::is_member_called(&model.programs[m], name));
            let uses = |x: &Use| x.step.is_some() && x.access != Access::Length && storage_root(&model.programs[owner], x.item) == root && gets(x.program);
            (by.is_some() || t.has_child("invokeStatement")) && model.programs[owner].is_object && shared.has(owner, root) && model.programs[owner].uses.iter().any(uses)
        };
        if all.iter().enumerate().any(shares) || all.iter().any(is_used) {
            out.insert(Rc::as_ptr(t), vec!["alias"]);
        }
    }
    out
}

/// [MF] The parentheses after a method which a name is in, `OB::M(A)`, if it is not in a subscript there.
fn parentheses(name: &Rc<Tree>) -> Option<Rc<Tree>> {
    let mut at = name.parent()?;
    while !at.is_node_named("statement") {
        if at.is_node_named("managedArguments") {
            return Some(at);
        }
        at = at.parent()?;
    }
    None
}

/// The name before the parentheses of [`parentheses`], if it is that of a member.
fn member_before(parentheses: &Rc<Tree>) -> Option<String> {
    let member = parentheses.parent().filter(|p| p.is_node_named("memberAccess"))?.child_named("memberName")?;
    Some(member.all_text().trim().trim_matches(['"', '\'']).to_string())
}

/// Whether two uses in one program are of parts of one record which have no byte in common, as literals say: the elements
/// `T(1)` and `T(2)`, the parts `A(1:4)` and `A(5:4)`.
fn are_apart(p: &Program, a: &Use, b: &Use) -> bool {
    match (part(p, a), part(p, b)) {
        (Some(x), Some(y)) => storage_root(p, a.item) == storage_root(p, b.item) && (x.1 <= y.0 || y.1 <= x.0),
        _ => false,
    }
}

/// The first byte of what a use names and the one after its last, in its record, if literals say which: with a subscript for
/// each OCCURS, and with the part by a reference modifier.
pub(crate) fn part(p: &Program, u: &Use) -> Option<(u64, u64)> {
    let number = |n: &Rc<Tree>| n.all_text().trim().parse::<u64>().ok().filter(|&k| k > 0);
    let mut name = u.node.clone();
    while !name.is_node_named("identifier_format2") {
        name = name.parent().filter(|n| !n.is_node_named("statement") && !n.is_node_named("managedExpression"))?;
    }
    let own = p.items[u.item].layout.filter(|l| !l.moves && !l.assumed && l.bits.is_none())?;
    let mut tables: Vec<usize> = std::iter::successors(Some(u.item), |&i| p.items[i].parent).filter(|&i| p.items[i].occurs.is_some()).collect();
    tables.reverse();
    let subscripts: Vec<u64> = name.child_named("qualifiedDataName")?.children_named("subscript").iter().map(number).collect::<Option<_>>()?;
    if subscripts.len() != tables.len() {
        return None;
    }
    let mut from = own.offset;
    for (&table, &k) in tables.iter().zip(&subscripts) {
        let entry = p.items[table].layout?;
        // Without a check of its range a subscript past the table names something after it.
        if k > entry.occurrences {
            return None;
        }
        from = (k - 1).checked_mul(entry.size)?.checked_add(from)?;
    }
    let to = from.checked_add(own.size)?;
    let Some(modifier) = name.child_named("referenceModifier") else { return Some((from, to)) };
    // Only there a character is a byte.
    let item = &p.items[u.item];
    if item.usage != Usage::Display || !item.picture.as_ref().is_none_or(|x| matches!(x.category, Category::Alphabetic | Category::Alphanumeric)) {
        return None;
    }
    let numbers = modifier.children_named("arithmeticExpression");
    let first = from.checked_add(number(numbers.first()?)? - 1)?;
    match numbers.get(1) {
        Some(length) => Some((first, first.checked_add(number(length)?)?)),
        None => Some((first, to)).filter(|_| first < to),
    }
}

/// Whether a program is a method of a class or an object, or in one.
fn is_method_of(model: &Model, method: usize, object: usize) -> bool {
    std::iter::successors(model.programs[method].parent, |&up| model.programs[up].parent).any(|up| up == object)
}

/// The name of the method which an INVOKE has, if it is a literal.
fn message(t: &Rc<Tree>) -> Option<String> {
    let invoke = t.child_named("invokeStatement")?;
    let children = invoke.children();
    let mut before = children.iter().take_while(|c| !c.token().is_some_and(|w| w.text().eq_ignore_ascii_case("USING")));
    let literal = before.find(|c| c.is_node_named("literal"))?;
    Some(literal.all_text().trim().trim_matches(['"', '\'']).to_string())
}

/// The programs which some CALLs go to, and those which these call.
pub(crate) fn reached<'a>(calls: &'a [Vec<Local>], from: impl Iterator<Item = &'a Local>) -> BTreeSet<usize> {
    let mut out: BTreeSet<usize> = BTreeSet::new();
    let mut todo: Vec<usize> = from.flat_map(|c| c.to.iter().map(|t| t.0)).collect();
    while let Some(q) = todo.pop() {
        if out.insert(q) {
            todo.extend(calls[q].iter().flat_map(|c| c.to.iter().map(|t| t.0)));
        }
    }
    out
}

/// Whether the entry of a record in the data division, or of its file, has EXTERNAL.
pub(crate) fn is_external(p: &Program, record: usize) -> bool {
    let of_file = |f: usize| p.files[f].description.as_ref().is_some_and(|d| external_name(&p.settings, d, &p.files[f].name).is_some());
    p.items[record].external || p.items[record].file.is_some_and(of_file)
}

/// Whether methods which are not of this class can use a record of a class or an object: it is a property or not private, or it is
/// inherited data (DATA IS PROTECTED, WITH DATA: HRLHLHOOXT02), of which each class of the file has a description of its own.
pub(crate) fn is_open(p: &Program, record: usize) -> bool {
    let is_open = |i: usize| {
        let node = &p.items[i].node;
        if keywords(node).iter().any(|w| matches!(w.as_str(), "PROPERTY" | "PUBLIC" | "PROTECTED" | "INTERNAL")) {
            return true;
        }
        let Some(class) = node.ancestor("classDefinition").filter(|_| node.ancestor("objectStorageSection").is_some()) else { return false };
        let words = crate::sql::below(&class, "classIdParagraph").map(|h| keywords(&h)).unwrap_or_default();
        let data: Vec<usize> = (0..words.len()).filter(|&i| words[i] == "DATA").collect();
        let is_shared = |&i: &usize| words[i + 1..].iter().find(|w| *w != "IS").is_some_and(|w| w == "PROTECTED" || w == "RESTRICTED");
        let gets = data.iter().any(|&i| i > 0 && words[i - 1] == "WITH");
        data.iter().any(is_shared) || gets && !is_within(node, &class)
    };
    let root = storage_root(p, record);
    p.is_object && (0..p.items.len()).filter(|&i| p.items[i].parent.is_none() && storage_root(p, i) == root).any(is_open)
}

/// The words of an entry or a heading which are not in names, as PUBLIC-N, in upper case.
pub(crate) fn keywords(node: &Rc<Tree>) -> Vec<String> {
    let of = |c: &Rc<Tree>| match c.token() {
        Some(t) => vec![t.text().trim().to_uppercase()],
        None if c.is_node_named("cobolWord") => Vec::new(),
        None => keywords(c),
    };
    node.children().iter().flat_map(of).filter(|w| !w.is_empty()).collect()
}

/// Whether an entry is written in a class. One which WITH DATA copied into it has the place in the source it is from.
fn is_within(entry: &Tree, class: &Tree) -> bool {
    let (Some(at), Some(start), Some(end)) = (entry.start_position(), class.start_position(), class.end_position()) else { return false };
    let line = (at.linenumber, at.position_in_line);
    at.resource_name() == start.resource_name() && (start.linenumber, start.position_in_line) <= line && line <= (end.linenumber, end.position_in_line)
}

type Bits = Vec<u64>;

fn set(bits: &mut Bits, i: usize) {
    bits[i / 64] |= 1 << (i % 64);
}

fn add(to: &mut Bits, from: &Bits) {
    to.iter_mut().zip(from).for_each(|(a, b)| *a |= b);
}

/// What the program does from an entry until it goes back: the writes it leaves, and which of those before it
/// can still be there.
#[derive(Clone, PartialEq, Eq)]
struct Effect {
    leaves: Bits,
    keeps: Bits,
}

/// A CALL in a program: the numbers of the entries it can go to, and whether it may also do nothing that is known here.
struct Called {
    to: Vec<usize>,
    only_these: bool,
}

/// The flow of one program, with its writes and its CALLs by the node.
struct Body {
    before: Vec<Vec<usize>>,
    after: Vec<Vec<usize>>,
    writes: Vec<Vec<usize>>,
    calls: Vec<Vec<Called>>,
    /// Where the methods of the file can be invoked, by what is not known.
    invokes: Vec<bool>,
    leaves: Vec<usize>,
}

struct Solver<'a> {
    bodies: Vec<Body>,
    /// For each write which ends earlier ones: which.
    ends: Vec<Option<Bits>>,
    effects: Vec<Effect>,
    /// The program and the first nodes of each entry.
    entries: Vec<(usize, &'a [usize])>,
    /// The writes of the data of objects which are there when a method starts.
    of_objects: Bits,
    words: usize,
}

impl Solver<'_> {
    fn none(&self) -> Bits {
        vec![0; self.words]
    }

    /// What is there after a node, from what is there before it. `new` false: without the writes that happen there.
    fn after(&self, body: &Body, node: usize, before: &Bits, new: bool) -> Bits {
        let mut bits = before.clone();
        for &d in &body.writes[node] {
            if let Some(ended) = &self.ends[d] {
                bits.iter_mut().zip(ended).for_each(|(b, e)| *b &= !e);
            }
        }
        for call in &body.calls[node] {
            let mut back = if call.only_these { self.none() } else { bits.clone() };
            for &e in &call.to {
                let effect = &self.effects[e];
                back.iter_mut().zip(&bits).zip(&effect.keeps).for_each(|((b, x), k)| *b |= x & k);
                if new {
                    add(&mut back, &effect.leaves);
                }
            }
            bits = back;
        }
        if new && body.invokes[node] {
            add(&mut bits, &self.of_objects);
        }
        if new {
            body.writes[node].iter().for_each(|&d| set(&mut bits, d));
        }
        bits
    }

    /// What is there before and after each node, if `start` is there before the first nodes of the entries. `only` the
    /// nodes which can be reached from these.
    fn run(&self, q: usize, start: &[(&[usize], &Bits)], new: bool, only: bool) -> (Vec<Bits>, Vec<Bits>) {
        let body = &self.bodies[q];
        let n = body.before.len();
        let mut todo: BTreeSet<usize> = if only { start.iter().flat_map(|(nodes, _)| nodes.iter().copied()).collect() } else { (0..n).collect() };
        let mut reached = vec![!only; n];
        if only {
            let mut stack: Vec<usize> = todo.iter().copied().collect();
            while let Some(x) = stack.pop() {
                if !std::mem::replace(&mut reached[x], true) {
                    stack.extend(&body.after[x]);
                }
            }
            todo = (0..n).filter(|&x| reached[x]).collect();
        }
        let (mut before, mut after) = (vec![self.none(); n], vec![self.none(); n]);
        for (nodes, bits) in start {
            nodes.iter().for_each(|&x| add(&mut before[x], bits));
        }
        let given = before.clone();
        while let Some(x) = todo.pop_first() {
            let mut bits = given[x].clone();
            body.before[x].iter().filter(|&&p| reached[p]).for_each(|&p| add(&mut bits, &after[p]));
            let next = self.after(body, x, &bits, new);
            before[x] = bits;
            if next != after[x] {
                after[x] = next;
                todo.extend(&body.after[x]);
            }
        }
        (before, after)
    }

    fn effect(&self, e: usize) -> Effect {
        let (q, nodes) = self.entries[e];
        let body = &self.bodies[q];
        let at_end = |start: &Bits, new: bool| {
            let (_, after) = self.run(q, &[(nodes, start)], new, true);
            // A program without a statement goes back at once.
            let mut out = if nodes.is_empty() { start.clone() } else { self.none() };
            body.leaves.iter().for_each(|&x| add(&mut out, &after[x]));
            out
        };
        Effect { leaves: at_end(&self.none(), true), keeps: at_end(&vec![u64::MAX; self.words], false) }
    }
}

/// The first byte of an item and the one after its last, in its record, if they are known: of an item in a table those of the
/// whole table. Not where they depend on a rule which is only assumed.
pub(crate) fn range(p: &Program, item: usize) -> Option<(u64, u64)> {
    let mut of = item;
    let mut at = Some(item);
    while let Some(i) = at {
        if p.items[i].occurs.is_some() {
            of = i;
        }
        at = p.items[i].parent;
    }
    let l = p.items[of].layout?;
    (!l.moves && !l.assumed && l.bits.is_none()).then(|| (l.offset, l.offset + l.total()))
}

/// The counts which change somewhere in the file, or can be changed by what is not in it: each counts as changed since each write (design/dataflow.md). `written`:
/// what the statements of all programs write.
fn changing_counts(model: &Model, (shared, addresses, moved): (&Shared, &crate::address::Addresses, &[HashMap<usize, Moved>]), again: &Again, written: &BTreeSet<(usize, usize, Option<Bytes>)>) -> BTreeSet<Count> {
    let counts: BTreeSet<Count> = moved.iter().flat_map(HashMap::values).flat_map(|m| m.counts.iter().copied()).collect();
    let changes = |&(owner, item): &Count| {
        let p = &model.programs[owner];
        let root = storage_root(p, item);
        let bytes = range(p, item);
        let is_written = |&(o, i, at): &(usize, usize, Option<Bytes>)| o == owner && share_storage(p, i, item) && !matches!((at, bytes), (Some(a), Some(b)) if !meet(a, b));
        // By the name of an item of the linkage section which stands for it, or for whose storage it stands.
        let is_other = |&(o, i, _): &(usize, usize, Option<Bytes>)| (o, storage_root(&model.programs[o], i)) != (owner, root) && addresses.may_share(model, (o, i), (owner, item));
        // By another description of it in another program, or by one which is not here. So the data of an object, by a method of another class.
        let is_shared = || matches!(shared.of(model, owner, item), Some(Storage::External(_) | Storage::ExternalFile(_))) || shared.has(owner, root) && p.is_object;
        let is_given = || model.programs.iter().enumerate().any(|(q, of)| (0..of.flow.steps.len()).any(|step| addresses.given_at(q, step).any(|record| record == (owner, root))));
        // The next call of its program has another one, or its VALUE again.
        let is_new = || again.is_called(owner) && p.flow.entries.iter().any(|&e| !again.is_kept(model, owner, root, e) || p.items[root].section == Section::Linkage);
        written.iter().any(|w| is_written(w) || is_other(w)) || is_shared() || is_given() || is_new()
    };
    counts.into_iter().filter(changes).collect()
}

/// For each program its reads of shared storage, with the writes that reach them. `left` gets the programs for which it is not
/// known whether they are called again, if what they leave would reach a read then.
pub(crate) fn reaches<'a>(model: &Model, cfgs: &'a [Cfg], by_program: &[Vec<(usize, &Use)>], data_ids: &'a [Vec<String>], (shared, addresses, moved): (&Shared, &crate::address::Addresses, &[HashMap<usize, Moved>]), (again, calls): (&Again, &[Vec<Local>]), left: &mut BTreeSet<usize>) -> Vec<Into<'a>> {
    let mut out: Vec<Into> = model.programs.iter().map(|_| BTreeMap::new()).collect();
    if shared.storage.iter().all(HashMap::is_empty) {
        return out;
    }
    // Every write of shared storage: its program and what it is there.
    let mut defs: Vec<(usize, Def)> = Vec::new();
    let mut reads: Vec<(usize, Read)> = Vec::new();
    let mut written: BTreeSet<(usize, usize, Option<Bytes>)> = BTreeSet::new();
    let mut spans: HashMap<usize, Vec<(usize, usize)>> = HashMap::new();
    for (q, list) in by_program.iter().enumerate() {
        // The order in a statement is not looked at here.
        let (writes, gets) = events(model, q, &cfgs[q], list, &mut spans, false);
        written.extend(writes.iter().map(|d| (d.owner, d.item, d.at)));
        defs.extend(writes.into_iter().filter(|d| shared.has(d.owner, d.root)).map(|d| (q, d)));
        reads.extend(gets.into_iter().filter(|&(_, owner, item, ..)| shared.has(owner, storage_root(&model.programs[owner], item))).map(|read| (q, read)));
    }
    if defs.is_empty() || reads.is_empty() {
        return out;
    }
    let storage = |owner: usize, item: usize| &shared.storage[owner][&storage_root(&model.programs[owner], item)];
    let changing = changing_counts(model, (shared, addresses, moved), again, &written);
    let has_changed = |a: &Spot, b: &Spot| a.counts.iter().chain(&b.counts).any(|c| changing.contains(c));
    let spot = |owner: usize, item: usize, at: Option<Bytes>| Spot::new(model, moved, (owner, item), at, None);
    // Cut into pieces, so that a write ends each piece of another one either whole or not at all.
    let mut sure: HashMap<&Storage, Vec<Bytes>> = HashMap::new();
    for (_, def) in defs.iter().filter(|(_, d)| d.sets) {
        sure.entry(storage(def.owner, def.item)).or_default().extend(def.at);
    }
    let cuts: HashMap<&Storage, Cuts> = sure.into_iter().map(|(of, all)| (of, Cuts::new(all.into_iter()))).collect();
    // What each write ends is with its first piece: all pieces of one are at one node.
    let mut pieces: Vec<(usize, Def)> = Vec::new();
    let mut writes: Vec<Option<Def>> = Vec::new();
    for (q, def) in defs {
        match (def.at, cuts.get(storage(def.owner, def.item))) {
            (Some(at), Some(cuts)) => {
                let (first, end) = cuts.sections(at);
                pieces.extend((first..end).map(|section| (q, Def { at: Some(cuts.within(section, at)), ..def })));
            }
            _ => pieces.push((q, def)),
        }
        writes.push(Some(def));
        writes.resize(pieces.len(), None);
    }
    let defs = pieces;
    let mut of_storage: HashMap<&Storage, Vec<usize>> = HashMap::new();
    for (d, (_, def)) in defs.iter().enumerate() {
        of_storage.entry(storage(def.owner, def.item)).or_default().push(d);
    }
    let words = defs.len().div_ceil(64);
    let ends = writes
        .iter()
        .map(|write| {
            write.filter(|d| d.kills || d.sets).map(|d| {
                let mut bits = vec![0; words];
                let p = &model.programs[d.owner];
                let by = spot(d.owner, d.item, d.at);
                // An item which a count moves can be somewhere else than before.
                if has_changed(&by, &by) {
                    return bits;
                }
                for &e in &of_storage[storage(d.owner, d.item)] {
                    let other = &defs[e].1;
                    let of = spot(other.owner, other.item, other.at);
                    if !(by.counts.is_empty() && of.counts.is_empty()) && other.owner == d.owner {
                        if other.root == d.root && covers(model, &spans[&d.owner], &d, &by, other.at, &of) {
                            set(&mut bits, e);
                        }
                        continue;
                    }
                    // Another description of an EXTERNAL record: what a count moves in it is anywhere in its room.
                    let at = if of.counts.is_empty() { other.at } else { Some(of.room) };
                    let is_in_its_bytes = d.sets && by.counts.is_empty() && matches!((d.at, at), (Some(a), Some(b)) if a.0 <= b.0 && b.1 <= a.1);
                    let ended = if is_in_its_bytes {
                        true
                    } else if !d.kills {
                        false
                    } else if other.owner == d.owner {
                        // Where the bytes are not known: the item and the items in it.
                        !(d.sets && other.at.is_some()) && other.root == d.root && (d.first..spans[&d.owner][d.item].1).contains(&other.first)
                    } else {
                        // Another description of an EXTERNAL record: a write of all of the record.
                        p.items[d.item].parent.is_none() && p.items[d.item].redefines.is_none() && p.items[d.item].file.is_none()
                    };
                    if ended {
                        set(&mut bits, e);
                    }
                }
                bits
            })
        })
        .collect();
    let index: Vec<_> = cfgs.iter().map(node_index).collect();
    let mut entries: Vec<(usize, Vec<usize>)> = Vec::new();
    let mut entry_of: HashMap<(usize, StepId), usize> = HashMap::new();
    for (q, p) in model.programs.iter().enumerate() {
        for &step in &p.flow.entries {
            entry_of.insert((q, step), entries.len());
            let nodes = cfgs[q].entries.get(&step).into_iter().flatten().filter_map(|n| index[q].get(n).copied()).collect();
            entries.push((q, nodes));
        }
    }
    let mut bodies: Vec<Body> = Vec::new();
    for (q, cfg) in cfgs.iter().enumerate() {
        let n = cfg.nodes.len();
        let mut body = Body {
            before: vec![Vec::new(); n],
            after: vec![Vec::new(); n],
            writes: vec![Vec::new(); n],
            calls: (0..n).map(|_| Vec::new()).collect(),
            invokes: vec![false; n],
            leaves: cfg.leaves.iter().filter_map(|x| index[q].get(x).copied()).collect(),
        };
        for (a, b) in &cfg.edges {
            if let (Some(&x), Some(&y)) = (index[q].get(a), index[q].get(b)) {
                body.after[x].push(y);
                body.before[y].push(x);
            }
        }
        for c in &calls[q] {
            if let Some(&x) = index[q].get(&crate::control::Node::Statement(c.step)) {
                let to: Vec<usize> = c.to.iter().filter_map(|e| entry_of.get(e).copied()).collect();
                let only_these = c.only_these && to.len() == c.to.len();
                body.calls[x].push(Called { to, only_these });
            }
        }
        for &step in again.leaving(q) {
            if let Some(&x) = index[q].get(&crate::control::Node::Statement(step)) {
                body.invokes[x] = true;
            }
        }
        bodies.push(body);
    }
    for (d, (q, def)) in defs.iter().enumerate() {
        bodies[*q].writes[def.node].push(d);
    }
    let none = vec![0; words];
    let effects = vec![Effect { leaves: none.clone(), keeps: none.clone() }; entries.len()];
    let entries: Vec<(usize, &[usize])> = entries.iter().map(|(q, nodes)| (*q, &nodes[..])).collect();
    let mut solver = Solver { bodies, ends, effects, entries, of_objects: none.clone(), words };
    // Programs can call each other in a round: from nothing up to what does not change any more. Both parts only grow.
    let settle = |solver: &mut Solver| {
        let mut changed = true;
        while changed {
            changed = false;
            for e in 0..solver.entries.len() {
                let effect = solver.effect(e);
                if effect != solver.effects[e] {
                    solver.effects[e] = effect;
                    changed = true;
                }
            }
        }
    };
    settle(&mut solver);
    // What an INITIAL program has of its own, GLOBAL or not, is new in every call.
    let is_new = |q: usize, d: usize| {
        let inside = |owner: usize| std::iter::successors(Some(owner), |&o| model.programs[o].parent).any(|o| o == q);
        matches!(storage(defs[d].1.owner, defs[d].1.item), Storage::Global(owner, _) if again.is_new(q) && inside(*owner))
    };
    let stays: Vec<Bits> = (0..cfgs.len())
        .map(|q| {
            let mut bits = none.clone();
            (0..defs.len()).filter(|&d| !is_new(q, d)).for_each(|d| set(&mut bits, d));
            bits
        })
        .collect();
    let not_new = |q: usize, bits: &Bits| -> Bits { bits.iter().zip(&stays[q]).map(|(b, s)| b & s).collect() };
    // What is there before each node, and what each program leaves at its end, if `at_entry` is there when each entry is
    // called. `new`: with what is written on the way.
    let spread = |solver: &Solver, mut at_entry: Vec<Bits>, new: bool| -> (Vec<Vec<Bits>>, Vec<Bits>) {
        let mut before: Vec<Vec<Bits>> = vec![Vec::new(); cfgs.len()];
        let mut at_end: Vec<Bits> = vec![none.clone(); cfgs.len()];
        let mut todo: BTreeSet<usize> = (0..cfgs.len()).collect();
        while let Some(q) = todo.pop_first() {
            let start: Vec<(&[usize], &Bits)> = solver.entries.iter().zip(&at_entry).filter(|((of, _), _)| *of == q).map(|((_, nodes), bits)| (*nodes, bits)).collect();
            let (at, after) = solver.run(q, &start, new, false);
            let mut end = none.clone();
            solver.bodies[q].leaves.iter().for_each(|&x| add(&mut end, &after[x]));
            let end = not_new(q, &end);
            let mut goes_to = |e: usize, bits: &Bits| {
                let of = solver.entries[e].0;
                let mut all = at_entry[e].clone();
                add(&mut all, &not_new(of, bits));
                if all != at_entry[e] {
                    at_entry[e] = all;
                    todo.insert(of);
                }
            };
            // What is there at the end is there when a program of another file calls it again.
            if again.is_called_from_outside(q) {
                (0..solver.entries.len()).filter(|&e| solver.entries[e].0 == q).for_each(|e| goes_to(e, &end));
            }
            for (x, calls) in solver.bodies[q].calls.iter().enumerate() {
                calls.iter().flat_map(|c| &c.to).for_each(|&e| goes_to(e, &at[x]));
            }
            before[q] = at;
            at_end[q] = end;
        }
        (before, at_end)
    };
    // The writes of the data of objects, and the methods which can use some.
    let mut all_of_objects = none.clone();
    let is_of_object = |def: &Def| matches!(storage(def.owner, def.item), Storage::Global(owner, _) if model.programs[*owner].is_object);
    defs.iter().enumerate().filter(|(_, (_, def))| is_of_object(def)).for_each(|(d, _)| set(&mut all_of_objects, d));
    let is_method = |q: usize| std::iter::successors(model.programs[q].parent, |&up| model.programs[up].parent).any(|up| model.programs[up].is_object);
    let (before, at_end) = loop {
        let start = solver.entries.iter().map(|&(q, _)| if is_method(q) { solver.of_objects.clone() } else { none.clone() }).collect();
        let (before, at_end) = spread(&solver, start, true);
        let mut there = solver.of_objects.clone();
        at_end.iter().for_each(|bits| add(&mut there, bits));
        for (body, at) in solver.bodies.iter().zip(&before) {
            at.iter().zip(&body.invokes).filter(|(_, invokes)| **invokes).for_each(|(bits, _)| add(&mut there, bits));
        }
        there.iter_mut().zip(&all_of_objects).for_each(|(b, of)| *b &= of);
        if there == solver.of_objects {
            break (before, at_end);
        }
        // More can be there after what a program does as well.
        solver.of_objects = there;
        settle(&mut solver);
    };
    for (q, end) in at_end.iter().enumerate() {
        if model.programs[q].parent.is_some() || !again.may_be_called(q) || *end == none {
            continue;
        }
        let start = solver.entries.iter().map(|(of, _)| if *of == q { end.clone() } else { none.clone() }).collect();
        let (then, _) = spread(&solver, start, false);
        let is_read = |&(of, (node, owner, item, ..)): &(usize, Read)| {
            let there = |d: usize| then[of][node][d / 64] & (1 << (d % 64)) != 0;
            of_storage.get(storage(owner, item)).into_iter().flatten().any(|&d| there(d))
        };
        if reads.iter().any(is_read) {
            left.insert(q);
        }
    }
    let statement = |q: usize, node: usize| cfgs[q].of_node(cfgs[q].nodes[node]);
    for (q, (node, owner, item, read, _)) in reads {
        let Some(to) = statement(q, node) else { continue };
        let reader = spot(owner, item, read);
        for &d in of_storage.get(storage(owner, item)).into_iter().flatten() {
            if before[q][node][d / 64] & (1 << (d % 64)) == 0 {
                continue;
            }
            let (from, def) = &defs[d];
            // Items of one table can lie between each other, so that their bytes alone do not tell.
            let of = spot(def.owner, def.item, def.at);
            if !(of.counts.is_empty() && reader.counts.is_empty()) {
                let is_there = of.shares(model, &reader) && of.is_still_in(def.at, &reader) || has_changed(&of, &reader) && meet(of.room_of(def.at), reader.room);
                if let Some(from) = statement(*from, def.node).filter(|_| is_there) {
                    out[q].entry((&data_ids[owner][item], to)).or_default().insert(from);
                }
                continue;
            }
            let shares = !matches!((def.at, read), (Some(a), Some(b)) if !meet(a, b)) && (def.owner != owner || share_storage(&model.programs[owner], def.item, item));
            if let Some(from) = statement(*from, def.node).filter(|_| shares) {
                out[q].entry((&data_ids[owner][item], to)).or_default().insert(from);
            }
        }
    }
    out
}
