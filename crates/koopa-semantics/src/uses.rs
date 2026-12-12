//! Fifth pass: where data items are given a value, and where it is used.
//!
//! Each [`Reference`] to an item, or to a condition name of one, gives a
//! [`Use`], classified by the statement it is in. Others come from what a
//! statement does without naming the item, such as setting the FILE STATUS.
//! From these follow the values which are never used, and the items which are
//! used without one.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use koopa_core::trees::Tree;

use crate::flow::{StepId, StepKind};
use crate::picture::Category;
use crate::syntax::*;
use crate::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    /// Its value is used.
    Read,
    /// It is given a value, which does not depend on the one before.
    Write,
    /// It is given a value which depends on the one before, as by ADD 1 TO.
    Update,
    /// Its value is used, and then it is given another one.
    ReadWrite,
    /// Only how long it is matters, not its value.
    Length,
    /// It depends on something else than the statement, such as the program
    /// which is called with it; or its address or length is used.
    Any,
}

/// A place where a data item is used; by its own name or that of one of its
/// condition names.
#[derive(Clone, Debug)]
pub struct Use {
    pub item: ItemId,
    pub access: Access,
    /// The name, or the text it is in.
    pub node: Rc<Tree>,
    /// The program it is in: that of the item, or one which that contains.
    pub program: ProgramId,
    /// The statement, as a step of that program's [`Flow`].
    pub step: Option<StepId>,
    /// The statement does not name it, but something in the data or the
    /// environment division does, or it is SQLCODE.
    pub implicit: bool,
}

pub(crate) fn analyze(model: &mut Model, options: Options) {
    let mut found: Vec<Vec<Use>> = model.programs.iter().map(|_| Vec::new()).collect();
    let mut files = HashMap::new();
    for id in 0..model.programs.len() {
        Finder::new(model, id, &mut found, &mut files).run();
    }
    let complete: Vec<bool> = model.programs.iter().map(|p| p.flow.complete && p.gaps.is_empty()).collect();
    let all_complete = complete.iter().all(|&c| c);
    for (id, uses) in found.into_iter().enumerate() {
        let p = &mut model.programs[id];
        p.uses = uses;
        if complete[id] && !p.flow.entries.is_empty() {
            let remarks = Judge::new(p, id, all_complete, options).remarks();
            for (node, text) in remarks {
                p.issue(Certainty::Remark, &node, text);
            }
        }
    }
}

// -- finding the uses --------------------------------------------------------

/// The items which something sets or looks at without naming them.
#[derive(Default)]
struct Behind {
    /// By SQL statements.
    sqlcode: Vec<Named>,
    /// By ACCEPT: the CRT STATUS, and the CURSOR.
    accept: Vec<(Named, Access)>,
}

/// The same for the statements of a file.
#[derive(Default)]
struct OfFile {
    status: Vec<Named>,
    /// With the name of the file, for the operating system.
    at_open: Vec<Named>,
    /// The relative key, the length of a record and so on. Whether it is set
    /// or used depends on how the file is read and written.
    others: Vec<Named>,
}

type Named = (Target, Rc<Tree>);

struct Finder<'a> {
    model: &'a Model,
    id: ProgramId,
    found: &'a mut Vec<Vec<Use>>,
    /// Also of the programs before this one, which may contain it.
    files: &'a mut HashMap<(ProgramId, usize), OfFile>,
    behind: Behind,
    references: HashMap<*const Tree, &'a Outcome>,
    /// The same, as there can be several names in a token of HTML.
    by_name: HashMap<(*const Tree, &'a str), &'a Outcome>,
    /// Those of the statements.
    steps: HashMap<*const Tree, StepId>,
    /// For PERFORM: what comes after each round.
    rounds: HashMap<StepId, StepId>,
    /// Where SQL cursors are opened.
    opened: HashMap<String, Vec<StepId>>,
}

/// Where we are.
#[derive(Clone, Copy, Default)]
struct Place<'t> {
    step: Option<StepId>,
    /// The file, in its SELECT statement or description.
    file: Option<usize>,
    clause: &'t str,
}

impl<'a> Finder<'a> {
    fn new(
        model: &'a Model,
        id: ProgramId,
        found: &'a mut Vec<Vec<Use>>,
        files: &'a mut HashMap<(ProgramId, usize), OfFile>,
    ) -> Finder<'a> {
        let p = &model.programs[id];
        let references = p.references.iter().map(|r| (Rc::as_ptr(&r.node), &r.outcome)).collect();
        let by_name = p.references.iter().map(|r| ((Rc::as_ptr(&r.node), r.name.as_str()), &r.outcome)).collect();
        let (mut steps, mut rounds, mut opened) = (HashMap::new(), HashMap::new(), HashMap::new());
        for (i, s) in p.flow.steps.iter().enumerate() {
            if let StepKind::Round(of) = s.kind {
                rounds.insert(of, i);
            }
            if let StepKind::Statement(n) = &s.kind {
                steps.insert(Rc::as_ptr(n), i);
                if let Some(cursor) = n.child_named("execSQLStatement").and_then(|e| embedded::opened_cursor(&e)) {
                    opened.entry(cursor).or_insert_with(Vec::new).push(i);
                }
            }
        }
        Finder { model, id, found, files, behind: Behind::default(), references, by_name, steps, rounds, opened }
    }

    fn run(&mut self) {
        let sizes: Vec<usize> = self.found.iter().map(|f| f.len()).collect();
        for name in ["SQLCA", "SQLCODE", "SQLSTATE", "ORACA"] {
            self.behind.sqlcode.extend(self.named(name));
        }
        let unit = self.model.programs[self.id].node.clone();
        self.walk(&unit, Place::default());
        for (found, from) in self.found.iter_mut().zip(sizes) {
            counters(found, from);
        }
    }

    /// The items with a name, in this program or those which contain it.
    fn named(&self, name: &str) -> Vec<Named> {
        let mut out = Vec::new();
        let mut program = Some(self.id);
        while let Some(id) = program {
            let p = &self.model.programs[id];
            for &definition in p.names.get(name).into_iter().flatten() {
                if let (Definition::Item(_), Some(node)) = (definition, p.name_node(definition)) {
                    out.push((Target { program: id, definition }, node.clone()));
                }
            }
            program = p.parent;
        }
        out
    }

    fn walk(&mut self, node: &Rc<Tree>, place: Place) {
        for c in node.children().into_iter().filter(|c| c.is_node()) {
            if let Some(&outcome) = self.references.get(&Rc::as_ptr(&c)) {
                // Qualifiers only say which item is meant; unless it is an
                // object, of which the property is used.
                if !node.is_node_named("qualifier") || self.is_object(outcome) {
                    self.reference(&c, outcome, place);
                }
                continue;
            }
            let mut place = place;
            let p = &self.model.programs[self.id];
            let name = c.name().unwrap_or_default().to_string();
            match name.as_str() {
                "identificationDivision" => continue,
                _ if is_unit(&c) => continue,
                // These say where an item is, and how a table is sorted.
                "redefinesClause" | "renamesClause" | "keyIs" | "indexedBy" => continue,
                // These say which items of a group JSON or XML has, and how.
                "naming" | "typing" | "suppression" => continue,
                "statement" => {
                    place.step = self.steps.get(&Rc::as_ptr(&c)).copied().or(place.step);
                }
                // Evaluated after the first round, when the loop may have set it.
                "by" if matches!(node.name(), Some("varying" | "after")) => place.step = self.round(place.step),
                "until" if tests_after(&c) => place.step = self.round(place.step),
                "selectStatement" => {
                    place.file = p.files.iter().position(|f| f.select.as_ref().is_some_and(|s| Rc::ptr_eq(s, &c)));
                }
                "fdFileDescriptionEntry" | "sdFileDescriptionEntry" => {
                    let described = |f: &File| f.description.as_ref().is_some_and(|d| Rc::ptr_eq(d, &c) || Rc::ptr_eq(d, node));
                    place.file = p.files.iter().position(described);
                }
                "fileStatusClause" | "assignClause" | "crtStatusIs" | "cursorIs" | "occursClause" | "reportSection" => {
                    place.clause = &name;
                }
                "execSQLStatement" | "execCICSStatement" | "execHTMLStatement" => {
                    self.embedded(&c, place);
                    continue;
                }
                "acceptScreenFormat" | "acceptFromWindow" | "acceptFromOther" => {
                    let items: Vec<(Named, Access)> =
                        self.behind.accept.iter().map(|((t, n), a)| ((*t, n.clone()), *a)).collect();
                    for (item, access) in items {
                        self.implicit(&[item], access, place.step);
                    }
                }
                _ => {}
            }
            self.walk(&c, place);
        }
    }

    fn round(&self, perform: Option<StepId>) -> Option<StepId> {
        perform.map(|p| self.rounds.get(&p).copied().unwrap_or(p))
    }

    fn is_object(&self, outcome: &Outcome) -> bool {
        matches!(outcome, Outcome::Resolved(Target { program, definition: Definition::Item(i) })
            if self.model.programs[*program].items[*i].usage == Usage::ObjectReference)
    }

    fn reference(&mut self, node: &Rc<Tree>, outcome: &Outcome, place: Place) {
        let (targets, certain): (&[Target], bool) = match outcome {
            Outcome::Resolved(t) => (std::slice::from_ref(t), true),
            Outcome::Ambiguous(all) => (all, false),
            _ => return,
        };
        for &t in targets {
            if place.step.is_some() {
                self.file_of(t, node, place.step);
                let known = certain && !self.is_argument(node);
                match self.corresponding(t, node) {
                    Some(items) if known => {
                        for (item, access) in items {
                            self.add(Target { program: t.program, definition: Definition::Item(item) }, access, node, place.step);
                        }
                    }
                    _ => self.add(t, if known { access(node) } else { Access::Any }, node, place.step),
                }
                continue;
            }
            let named = (t, node.clone());
            match (place.clause, place.file) {
                // The table's length is taken from it wherever the table is used.
                ("occursClause" | "reportSection", _) => self.add(t, Access::Read, node, None),
                ("crtStatusIs", _) => self.behind.accept.push((named, Access::Write)),
                ("cursorIs", _) => self.behind.accept.push((named, Access::ReadWrite)),
                (clause, Some(f)) => {
                    let of_file = self.files.entry((self.id, f)).or_default();
                    match clause {
                        "fileStatusClause" => of_file.status.push(named),
                        "assignClause" => of_file.at_open.push(named),
                        _ => of_file.others.push(named),
                    }
                }
                _ => self.add(t, Access::Any, node, None),
            }
        }
    }

    /// For a group of which a CORRESPONDING phrase uses only the items which
    /// the other group has as well: these. `None` for other names; also if it
    /// is not known what the other group is, see [`access`].
    fn corresponding(&self, t: Target, node: &Rc<Tree>) -> Option<Vec<(ItemId, Access)>> {
        let path = path(node);
        let (s, top) = (path.first()?, path.get(1)?);
        let sending = s.child_named("corresponding")?;
        if !is_corresponding(&path) {
            return None;
        }
        let Definition::Item(group) = t.definition else { return None };
        let is_move = s.is_node_named("moveStatement");
        let is_sending = Rc::ptr_eq(top, &sending);
        let others: Vec<Rc<Tree>> = match is_sending {
            true => s.children().into_iter().filter(|c| c.name().is_some_and(|n| RECEIVING.contains(&n))).collect(),
            false => vec![sending],
        };
        let mut out: Vec<(ItemId, Access)> = Vec::new();
        for other in others {
            let Target { program, definition: Definition::Item(i) } = self.first_reference(&other)? else { return None };
            let (own, its) = (&self.model.programs[t.program], &self.model.programs[program]);
            let mut pairs = Vec::new();
            correspond((own, group), (its, i), is_move, &mut pairs);
            for item in pairs {
                let access = match (is_sending, is_move) {
                    (true, _) => Access::Read,
                    (false, true) => Access::Write,
                    (false, false) => Access::Update,
                };
                if !out.contains(&(item, access)) {
                    out.push((item, access));
                }
            }
        }
        Some(out)
    }

    /// What the first name in a node stands for.
    fn first_reference(&self, node: &Rc<Tree>) -> Option<Target> {
        if let Some(outcome) = self.references.get(&Rc::as_ptr(node)) {
            return if let Outcome::Resolved(t) = outcome { Some(*t) } else { None };
        }
        node.children().into_iter().filter(|c| c.is_node()).find_map(|c| self.first_reference(&c))
    }

    /// Whether a name is an argument of a function of the user, which gets it by
    /// reference, and can change it.
    fn is_argument(&self, node: &Rc<Tree>) -> bool {
        let mut at = node.clone();
        while let Some(parent) = at.parent() {
            match parent.name().unwrap_or_default() {
                "dataName" | "qualifiedDataName" | "identifier_format2" | "identifier" | "directSubscript" => at = parent,
                // `F(A)` looks like an item in a table.
                "subscript" => {
                    let function = parent.parent().and_then(|q| q.child_named("dataName"));
                    let outcome = function.and_then(|f| self.references.get(&Rc::as_ptr(&f)).copied());
                    return matches!(outcome, Some(Outcome::Resolved(Target { program, definition: Definition::Other(i) }))
                        if self.model.programs[*program].others[*i].kind == "function");
                }
                "argument" => {
                    let function = parent.parent().and_then(|f| f.child_named("functionName"));
                    return function.is_some_and(|f| !functions::is_intrinsic(&name_of(&f)));
                }
                _ => return false,
            }
        }
        false
    }

    /// If a statement does something to a file: what comes with that.
    fn file_of(&mut self, t: Target, node: &Rc<Tree>, step: Option<StepId>) {
        let path = path(node);
        let Some(statement) = path.first() else { return };
        let file = match t.definition {
            Definition::File(f) => f,
            // WRITE record
            Definition::Item(i) if path.iter().any(|n| n.is_node_named("recordName")) => {
                let p = &self.model.programs[t.program];
                let Some(f) = p.items[p.record_of(i)].file else { return };
                f
            }
            _ => return,
        };
        let Some(f) = self.files.get(&(t.program, file)) else { return };
        let copy = |names: &[Named]| names.iter().map(|(t, n)| (*t, n.clone())).collect::<Vec<_>>();
        let (status, others) = (copy(&f.status), copy(&f.others));
        let opens = ["openStatement", "sortStatement", "mergeStatement", "deleteFileStatement"];
        let at_open = if opens.iter().any(|n| statement.is_node_named(n)) { copy(&f.at_open) } else { Vec::new() };
        self.implicit(&at_open, Access::Read, step);
        self.implicit(&others, Access::Any, step);
        self.implicit(&status, Access::Write, step);
    }

    /// Embedded statements.
    fn embedded(&mut self, exec: &Rc<Tree>, place: Place) {
        // What a cursor looks for is taken from the variables when it is opened.
        let steps: Vec<Option<StepId>> = match embedded::declared_cursor(exec) {
            Some(cursor) => self.opened.get(&cursor).into_iter().flatten().map(|&s| Some(s)).collect(),
            None => vec![place.step],
        };
        for n in embedded::names(exec).iter().filter(|n| !n.is_procedure) {
            let targets: Vec<Target> = match self.by_name.get(&(Rc::as_ptr(&n.node), n.name.clone().unwrap_or_else(|| name_of(&n.node)).as_str())) {
                Some(Outcome::Resolved(t)) => vec![*t],
                Some(Outcome::Ambiguous(all)) => all.clone(),
                _ => continue,
            };
            for &t in &targets {
                for &step in &steps {
                    self.add(t, if targets.len() == 1 { n.access } else { Access::Any }, &n.node, step);
                }
            }
        }
        if embedded::sets_sqlcode(exec) {
            let items = std::mem::take(&mut self.behind.sqlcode);
            self.implicit(&items, Access::Write, place.step);
            self.behind.sqlcode = items;
        }
        if let Some((record, access)) = embedded::map_record(exec) {
            self.implicit(&self.named(&record), access, place.step);
        }
    }

    fn add(&mut self, t: Target, access: Access, node: &Rc<Tree>, step: Option<StepId>) {
        self.push(t, access, node, step, false);
    }

    fn implicit(&mut self, items: &[Named], access: Access, step: Option<StepId>) {
        for (t, node) in items {
            self.push(*t, access, node, step, true);
        }
    }

    fn push(&mut self, t: Target, access: Access, node: &Rc<Tree>, step: Option<StepId>, implicit: bool) {
        let item = match t.definition {
            Definition::Item(i) => i,
            Definition::Condition(i) => self.model.programs[t.program].conditions[i].item,
            _ => return,
        };
        self.found[t.program].push(Use { item, access, node: node.clone(), program: self.id, step, implicit });
    }
}

/// `COMPUTE X = X + 1` is an update, as `ADD 1 TO X` is. But in
/// `COMPUTE X Y = X + 1` the value of X is used for more than that.
fn counters(uses: &mut Vec<Use>, from: usize) {
    let mut by_step: HashMap<(ProgramId, StepId), Vec<usize>> = HashMap::new();
    for (i, u) in uses.iter().enumerate().skip(from) {
        if let Some(step) = u.step {
            by_step.entry((u.program, step)).or_default().push(i);
        }
    }
    let mut dropped = HashSet::new();
    for of_step in by_step.values() {
        let written: Vec<usize> = of_step.iter().copied().filter(|&i| uses[i].access == Access::Write).collect();
        for &w in &written {
            let item = uses[w].item;
            let same: Vec<usize> =
                of_step.iter().copied().filter(|&i| uses[i].item == item && uses[i].access == Access::Read).collect();
            if !same.is_empty() && is_assignment(&uses[w].node) {
                uses[w].access = Access::Update;
                if written.len() == 1 {
                    dropped.extend(same);
                }
            }
        }
    }
    let mut i = 0;
    uses.retain(|_| {
        i += 1;
        !dropped.contains(&(i - 1))
    });
}

/// Whether a statement uses the value before it sets the same item.
fn reads_first(u: &Use) -> bool {
    u.access == Access::ReadWrite
        || is_assignment(&u.node)
        || path(&u.node).first().and_then(|k| k.name().map(|n| n.starts_with("exec"))).unwrap_or_default()
}

/// Whether all that a statement reads is read before it writes anything.
fn is_assignment(node: &Rc<Tree>) -> bool {
    const KINDS: [&str; 6] =
        ["moveStatement", "computeStatement", "addStatement", "subtractStatement", "multiplyStatement", "divideStatement"];
    path(node).first().is_some_and(|k| KINDS.iter().any(|n| k.is_node_named(n)))
}

/// The nodes from the kind of statement, such as `moveStatement`, down to a
/// node in it. Empty outside of statements.
fn path(node: &Rc<Tree>) -> Vec<Rc<Tree>> {
    let mut out = vec![node.clone()];
    while let Some(parent) = out[out.len() - 1].parent() {
        if parent.is_node_named("statement") {
            out.reverse();
            return out;
        }
        out.push(parent);
    }
    Vec::new()
}

/// Whether a PERFORM has its condition, in `until`, WITH TEST AFTER.
fn tests_after(until: &Rc<Tree>) -> bool {
    let is_after = |n: &Rc<Tree>| n.child_named("testPosition").is_some_and(|t| says(&t, "AFTER"));
    // For VARYING it comes before that, also for what varies AFTER.
    let mut at = Some(until.clone());
    while let Some(n) = at.filter(|n| !n.is_node_named("performStatement")) {
        if is_after(&n) {
            return true;
        }
        at = n.parent();
    }
    false
}

/// The nodes with what is set by a CORRESPONDING phrase.
const RECEIVING: [&str; 3] = ["identifier", "to", "from"];

/// Whether a path leads to one of the groups of a CORRESPONDING phrase.
fn is_corresponding(path: &[Rc<Tree>]) -> bool {
    let is = |n: &Rc<Tree>, names: &[&str]| n.name().is_some_and(|x| names.contains(&x));
    path.len() > 1
        && path[0].has_child("corresponding")
        && (path[1].is_node_named("corresponding") || is(&path[1], &RECEIVING))
        && !path.iter().any(|n| is(n, &["subscript", "referenceModifier"]))
}

/// The items in the first group which correspond to those in the second one:
/// with the same name, and those of the groups they are in up to these. Of
/// the two at least one is not a group; for arithmetic both are numbers.
fn correspond(own: (&Program, ItemId), its: (&Program, ItemId), is_move: bool, out: &mut Vec<ItemId>) {
    let takes_part = |p: &Program, i: ItemId| {
        let x = &p.items[i];
        x.name.is_some()
            && x.redefines.is_none()
            && x.occurs.is_none()
            && x.renames.is_none()
            && !matches!(x.usage, Usage::Index | Usage::Pointer | Usage::ProcedurePointer | Usage::ObjectReference)
    };
    for &a in own.0.items[own.1].children.iter().filter(|&&a| takes_part(own.0, a)) {
        let x = &own.0.items[a];
        for &b in its.0.items[its.1].children.iter().filter(|&&b| takes_part(its.0, b)) {
            let y = &its.0.items[b];
            if x.name != y.name {
                continue;
            }
            match (x.is_group(), y.is_group()) {
                (true, true) => correspond((own.0, a), (its.0, b), is_move, out),
                (false, false) if is_move || is_number(x) && is_number(y) => out.push(a),
                (true, false) | (false, true) if is_move => out.push(a),
                _ => {}
            }
        }
    }
}

fn is_number(item: &DataItem) -> bool {
    match &item.picture {
        Some(p) => matches!(p.category, Category::Numeric | Category::ExternalFloat),
        None => matches!(
            item.usage,
            Usage::Binary | Usage::NativeBinary | Usage::CompX | Usage::Packed | Usage::Float | Usage::Double
        ),
    }
}

/// How the statement it is in uses a name.
fn access(node: &Rc<Tree>) -> Access {
    use Access::*;
    let path = path(node);
    let names: Vec<&str> = path.iter().map(|n| n.name().unwrap_or_default()).collect();
    let within = |wanted: &[&str]| names.iter().any(|n| wanted.contains(n));
    if measures(node) {
        return Length;
    }
    if within(&["addressOf", "pointedAt"]) {
        return Any;
    }
    let [kind, top, ..] = names.as_slice() else { return Any };
    let (kind, top, second) = (*kind, *top, names.get(2).copied().unwrap_or_default());
    let s = &path[0];
    if is_corresponding(&path) {
        return Any; // It depends on the other group, which is not known.
    }
    if kind == "performStatement" {
        return match top {
            _ if within(&["from", "by", "until", "times", "subscript", "referenceModifier"]) => Read,
            "varying" => Write,
            _ => Any,
        };
    }
    if kind == "enterStatement" {
        // By reference, unless it is an expression.
        let sole = |n: &&Rc<Tree>| {
            let parts: Vec<Rc<Tree>> = n.children().into_iter().filter(|c| c.is_node()).collect();
            n.is_node_named("arithmeticExpression") && matches!(parts.as_slice(), [p] if p.is_node_named("identifierAtom"))
        };
        return match path.iter().find(sole) {
            Some(_) if !within(&["subscript", "referenceModifier"]) => Any,
            _ if within(&["arithmeticExpression"]) => Read,
            _ => Write,
        };
    }
    const VALUES: [&str; 9] = [
        "subscript",
        "referenceModifier",
        "function",
        "functionWithoutKeyword",
        "arithmeticExpression",
        "booleanExpression",
        "condition",
        "subject",
        "object",
    ];
    if within(&VALUES) {
        return Read;
    }
    match (kind, top) {
        ("moveStatement", "sending") => Read,
        ("moveStatement", "identifier") => Write,
        ("addStatement" | "subtractStatement" | "multiplyStatement" | "divideStatement", _) => match top {
            "giving" | "remainder" => Write,
            "to" | "from" | "by" | "into" if !s.has_child("giving") => Update,
            _ => Read,
        },
        ("computeStatement", "qualifiedDataName") => Write,
        ("acceptStatement", "acceptFromOther") if second != "identifier_format2" => Read,
        ("acceptStatement", "acceptScreenFormat") if second != "identifier" => Read,
        ("acceptStatement", "acceptScreenFormat") if says(&path[1], "UPDATE") => ReadWrite,
        ("acceptStatement", "acceptFromWindow") => Any,
        ("acceptStatement", _) => Write,
        ("displayStatement", "identifier") => Read,
        ("displayStatement", "positionSpecification" | "dtAtPositioning" | "dtLineColPositioning" | "screenEntryPhrase") => Read,
        ("callStatement", "programName") | ("cancelStatement" | "chainStatement" | "exhibitStatement", "identifier") => Read,
        ("callStatement", "using") if matches!(second, "byContent" | "byValue") => Read,
        ("callStatement", "giving") => Write,
        ("initializeStatement", "identifier") => Write,
        ("initializeStatement", "replacing") => Read,
        ("inspectStatement", "identifier") if s.has_child("convertingPhrase") || s.has_child("replacingPhrase") => Update,
        ("inspectStatement", "tallyingPhrase") if second == "qualifiedDataName" => Update,
        ("inspectStatement", _) => Read,
        ("stringStatement", "identifier") => match keywords_before(s, &path[1]).as_str() {
            k if k.contains(" POINTER") => ReadWrite,
            k if k.contains(" INTO") => Write,
            _ => Read,
        },
        ("unstringStatement", "identifier") => match keywords_before(s, &path[1]).as_str() {
            k if k.contains(" TALLYING") => Update,
            k if k.contains(" POINTER") => ReadWrite,
            k if k.contains(" INTO") => Write,
            _ => Read,
        },
        ("setStatement", "to" | "up" | "down") => Read,
        ("setStatement", "identifier" | "qualifiedDataName") => {
            let after = s.children().into_iter().skip(path[1].child_index() as usize);
            match after.into_iter().find_map(|c| c.name().filter(|n| matches!(*n, "to" | "up" | "down")).map(String::from)) {
                Some(n) if n == "to" => Write,
                Some(_) => Update,
                None => Any,
            }
        }
        ("readStatement", "identifier_format2") | ("returnStatement", "into") => Write,
        ("readStatement", "qualifiedDataName") | ("startStatement", _) => Read,
        // The value FROM the other item is moved to the record first.
        ("writeStatement" | "rewriteStatement" | "releaseStatement", "recordName") if has_keyword(s, "FROM") => Write,
        ("writeStatement" | "rewriteStatement" | "releaseStatement", "recordName") => Read,
        // The table. What follows VARYING is increased along with its index.
        ("searchStatement", "identifier") if keywords_before(s, &path[1]).contains(" VARYING") => Update,
        ("searchStatement", "identifier") => Read,
        // The records or the table itself, and what they are sorted by.
        ("sortStatement", "qualifiedDataName") => Update,
        ("sortStatement" | "mergeStatement", "key") => Read,
        ("receiveStatement", "identifier") if s.has_child("cdName") => Write,
        ("sendStatement", "identifier") if keywords_before(s, &path[1]).contains(" RECEIVING") => Write,
        ("sendStatement", "identifier" | "dataName") => Read,
        ("writeStatement" | "rewriteStatement" | "releaseStatement", "identifier") => Read,
        ("examineStatement", "identifier") if has_keyword(s, "REPLACING") => Update,
        ("examineStatement", "identifier") => Read,
        ("transformStatement", "identifier") if keywords_before(s, &path[1]).contains(" FROM") => Read,
        ("transformStatement", "identifier") => Update,
        ("xmlGenerateStatement" | "jsonGenerateStatement", "identifier") => match keywords_before(s, &path[1]).as_str() {
            k if k.contains(" NAMESPACE") => Read,
            k if k.contains(" COUNT") => Write,
            k if k.contains(" FROM") => Read,
            _ => Write,
        },
        ("jsonParseStatement", "identifier") if keywords_before(s, &path[1]).contains(" INTO") => Write,
        ("xmlParseStatement" | "jsonParseStatement", "identifier") => Read,
        ("invokeStatement", _) => {
            let words = keywords_before(s, &path[1]);
            match words.split(' ').rev().find(|w| ["GIVING", "RETURNING", "VALUE", "CONTENT", "REFERENCE", "USING"].contains(w)) {
                Some("GIVING" | "RETURNING") => Write,
                // By reference, unless it says something else.
                Some("REFERENCE" | "USING") => Any,
                _ => Read,
            }
        }
        ("goToStatement", "dependingOn") => Read,
        ("execDLIStatement", _) => match names.get(3).copied().unwrap_or_default() {
            "into" => Write,
            "from" | "using" | "segment" | "where" => Read,
            _ => Any,
        },
        ("exitStatement" | "gobackStatement" | "stopStatement", _) => Read,
        _ => Any,
    }
}

/// Whether a name comes after LENGTH OF.
fn measures(node: &Rc<Tree>) -> bool {
    let mut at = node.clone();
    while let Some(parent) = at.parent().filter(|p| !p.is_node_named("statement")) {
        match parent.name().unwrap_or_default() {
            "subscript" | "referenceModifier" => return false,
            "lengthOf" | "byteLengthOf" => return true,
            _ => {}
        }
        let words = keywords_before(&parent, &at);
        if at.is_node_named("identifier") && ["LENGTH", "LENGTH OF", "BYTE-LENGTH", "BYTE-LENGTH OF"].iter().any(|w| words.ends_with(&format!(" {w}"))) {
            return true;
        }
        at = parent;
    }
    false
}

/// Whether a word is in the statement itself, not only in a node in it.
fn has_keyword(statement: &Rc<Tree>, word: &str) -> bool {
    statement.children().iter().filter_map(|c| c.token()).any(|t| t.text().eq_ignore_ascii_case(word))
}

/// The words of a statement itself which come before one of its nodes.
fn keywords_before(statement: &Rc<Tree>, node: &Rc<Tree>) -> String {
    let mut out = String::new();
    for c in statement.children() {
        if Rc::ptr_eq(&c, node) {
            break;
        }
        if let Some(t) = c.token().filter(|t| counts(t)) {
            out.push(' ');
            out.push_str(&t.text().to_uppercase());
        }
    }
    out
}

// -- what is wrong with them -------------------------------------------------

/// Items which have a value in the copybooks of CICS and MQ, but not in those
/// which come with Koopa: the documentation does not give it, or only says that
/// it depends on the platform.
const CONSTANTS: [&str; 6] = ["DFHAID", "DFHBMSCA", "MQAT-DEFAULT", "MQENC-NATIVE", "MQ-MCA-USER-ID-LENGTH", "MQMD-ENCODING"];

struct Judge<'a> {
    p: &'a Program,
    id: ProgramId,
    all_complete: bool,
    options: Options,
    /// For each item, the first one of the records which share its storage.
    roots: Vec<ItemId>,
    items: HashMap<ItemId, Vec<ItemId>>,
    /// Indices of the uses.
    uses: HashMap<ItemId, Vec<usize>>,
    /// For each section or paragraph, the PERFORMs which end with it.
    returns: HashMap<usize, Vec<StepId>>,
    /// The steps which return to the program which called this one.
    leaves: HashSet<StepId>,
}

impl<'a> Judge<'a> {
    fn new(p: &'a Program, id: ProgramId, all_complete: bool, options: Options) -> Judge<'a> {
        let roots: Vec<ItemId> = (0..p.items.len()).map(|i| first_there(p, p.record_of(i))).collect();
        let (mut items, mut uses, mut returns) = (HashMap::new(), HashMap::new(), HashMap::new());
        for (i, &r) in roots.iter().enumerate() {
            items.entry(r).or_insert_with(Vec::new).push(i);
        }
        for (i, u) in p.uses.iter().enumerate() {
            uses.entry(roots[u.item]).or_insert_with(Vec::new).push(i);
        }
        for (i, s) in p.flow.steps.iter().enumerate() {
            if let StepKind::Perform { last, .. } = s.kind {
                returns.entry(last).or_insert_with(Vec::new).push(i);
            }
        }
        let leaves = p.flow.steps.iter().enumerate().filter(|(_, s)| gives_back(&s.kind)).map(|(i, _)| i).collect();
        Judge { p, id, all_complete, options, roots, items, uses, returns, leaves }
    }

    fn remarks(&self) -> Vec<(Rc<Tree>, String)> {
        let p = self.p;
        let reach = p.flow.reach();
        let mut out = Vec::new();
        let mut unused: Vec<ItemId> = Vec::new();
        let mut seen = HashSet::new();
        for item in p.uses.iter().map(|u| u.item) {
            if !seen.insert(item) || !self.is_own(item) {
                continue;
            }
            // FILLER has uses only by its condition names.
            let of_condition = || p.uses.iter().find(|u| u.item == item).map(|u| name_of(&u.node));
            let name = p.items[item].name.clone().or_else(of_condition).unwrap_or_default();
            let others = self.sharing(item);
            // Those in this program which say what they do with it.
            let own = |wanted: &'static [Access]| {
                let is = move |u: &&Use| {
                    u.item == item && u.program == self.id && !u.implicit && wanted.contains(&u.access)
                };
                p.uses.iter().filter(is).filter_map(|u| Some((u, u.step?)))
            };
            let (mut sets, mut gets) = (
                own(&[Access::Write, Access::Update]),
                own(&[Access::Read, Access::Update, Access::ReadWrite]),
            );
            if others.iter().all(|o| matches!(o.access, Access::Write | Access::Update | Access::Length)) {
                if let (Some((u, _)), false) = (sets.next(), unused.iter().any(|&i| self.contains(i, item))) {
                    out.push((u.node.clone(), format!("{name} is given a value, but it is never used")));
                }
                unused.push(item);
                continue;
            }
            if self.options.initialized || self.has_value(item) {
                continue;
            }
            // After the others it has a value only if it had one before.
            let sources: Vec<&Use> =
                others.into_iter().filter(|o| matches!(o.access, Access::Write | Access::Any)).collect();
            if sources.is_empty() {
                if let Some((u, _)) = gets.find(|&(_, step)| reach.steps[step]) {
                    out.push((u.node.clone(), format!("{name} is used, but never given a value")));
                }
            } else if !p.flow.asynchronous && sources.iter().all(|s| s.program == self.id && s.step.is_some()) {
                let from: Vec<StepId> = sources.iter().filter_map(|s| s.step).collect();
                let after = self.after(&from, p.items[item].section != Section::LocalStorage && !p.is_initial);
                let too_early = |&(u, step): &(&Use, StepId)| {
                    reach.steps[step] && !after[step] && (!from.contains(&step) || reads_first(u))
                };
                if let Some((u, _)) = gets.find(too_early) {
                    out.push((u.node.clone(), format!("{name} is used before it is given a value")));
                }
            }
        }
        out
    }

    /// Whether only the program itself can use the item.
    fn is_own(&self, item: ItemId) -> bool {
        let p = self.p;
        let root = self.roots[item];
        matches!(p.items[item].section, Section::WorkingStorage | Section::LocalStorage)
            && p.items[item].layout.is_some()
            && !matches!(
                p.items[item].usage,
                Usage::Index | Usage::Pointer | Usage::ProcedurePointer | Usage::ObjectReference | Usage::Other(_)
            )
            && self.items[&root].iter().all(|&i| {
                let x = &p.items[i];
                !x.external && !x.incomplete && (!x.global || self.all_complete)
            })
    }

    /// The uses of items which share storage with one.
    fn sharing(&self, item: ItemId) -> Vec<&Use> {
        let uses = self.uses.get(&self.roots[item]).into_iter().flatten().map(|&i| &self.p.uses[i]);
        uses.filter(|u| self.overlap(u.item, item)).collect()
    }

    /// Whether it, or a part of it, has one from the start.
    fn has_value(&self, item: ItemId) -> bool {
        let items = &self.items[&self.roots[item]];
        items.iter().any(|&i| (self.p.items[i].value.is_some() || self.is_constant(i)) && self.overlap(i, item))
    }

    fn is_constant(&self, item: ItemId) -> bool {
        self.p.items[item].name.as_deref().is_some_and(|n| CONSTANTS.contains(&n))
    }

    fn contains(&self, group: ItemId, item: ItemId) -> bool {
        let mut at = self.p.items[item].parent;
        while let Some(i) = at {
            if i == group {
                return true;
            }
            at = self.p.items[i].parent;
        }
        false
    }

    /// For two items with the same root.
    fn overlap(&self, a: ItemId, b: ItemId) -> bool {
        if self.p.items[a].level == 66 || self.p.items[b].level == 66 {
            return true;
        }
        let up = |mut i: ItemId| {
            let mut out = vec![i];
            while let Some(p) = self.p.items[i].parent {
                out.push(p);
                i = p;
            }
            out.reverse();
            out
        };
        let (a, b) = (up(a), up(b));
        match a.iter().zip(&b).find(|(x, y)| x != y) {
            // One contains the other.
            None => true,
            Some((&x, &y)) => first_there(self.p, x) == first_there(self.p, y),
        }
    }

    /// The steps which can be executed at some time after one of these. If the
    /// data is kept, also those in the next call of the program.
    fn after(&self, from: &[StepId], is_kept: bool) -> Vec<bool> {
        let flow = &self.p.flow;
        let mut seen = vec![false; flow.steps.len()];
        let mut todo = from.to_vec();
        while let Some(i) = todo.pop() {
            let mut go = |n: StepId| {
                if !std::mem::replace(&mut seen[n], true) {
                    todo.push(n);
                }
            };
            if is_kept && self.leaves.contains(&i) {
                flow.entries.iter().for_each(|&e| go(e));
            }
            match flow.steps[i].kind {
                StepKind::Perform { first, .. } => go(flow.procedures[first].0),
                StepKind::End(p) => {
                    flow.steps[i].next.iter().for_each(|&n| go(n));
                    for &r in self.returns.get(&p).into_iter().flatten() {
                        flow.steps[r].next.iter().for_each(|&n| go(n));
                    }
                }
                _ => flow.steps[i].next.iter().for_each(|&n| go(n)),
            }
        }
        seen
    }
}

/// Whether a step returns to the caller, if there is one.
pub(crate) fn gives_back(step: &StepKind) -> bool {
    let StepKind::Statement(s) = step else { return matches!(step, StepKind::Finish) };
    let Some(kind) = s.children().into_iter().find(|c| c.is_node()) else { return false };
    kind.is_node_named("gobackStatement")
        || (kind.is_node_named("exitStatement")
            && kind.child_named("endpoint").is_some_and(|e| matches!(name_of(&e).as_str(), "PROGRAM" | "METHOD" | "FUNCTION")))
}

/// The item of which one redefines the storage, or itself.
fn first_there(p: &Program, mut item: ItemId) -> ItemId {
    while let Some(i) = p.items[item].redefines {
        item = i;
    }
    item
}
