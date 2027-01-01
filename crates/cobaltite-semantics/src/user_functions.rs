//! [MF] Functions of the user: what `FUNCTION-ID` defines, and what is a reference to one (design/mf-user-functions.md).
//!
//! - [`Program::activations`] has each reference with its arguments. Nobody else looks for the name of a function in a tree.
//! - What a page forbids is an error of the source, `check.functions.…`.
//! - What is not built is refused by one gate: lists of what is **taken**. What is on none of them is refused with the name of the
//!   function and of the form, so that a form which nobody thought of is refused too.
//!
//! Where a function can go beyond a parameter, and what it can change beside a reference, needs places: `cobaltite_ir` asks that
//! (`activations.rs` there).

use std::collections::{BTreeSet, HashMap, HashSet};
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_rules::unspecified::registry;

use crate::storage::Usage;
use crate::syntax::{all_below, first_below, has_own_text, has_text, is_unit, name_of, own_name, says, text_of};
use crate::{ids, Category, Certainty, DataItem, Definition, ItemId, Model, Options, Outcome, Program, ProgramId, Section, Target};

/// One reference to a function of the user, in the order in which the source has them.
#[derive(Clone, Debug)]
pub struct Activation {
    /// The reference: `qualifiedDataName`, `functionWithoutKeyword` or `function`, as the parser does not know the name.
    pub node: Rc<Tree>,
    /// The statement it stands in, the innermost one.
    pub statement: Rc<Tree>,
    pub function: ProgramId,
    /// Upper case.
    pub name: String,
    pub arguments: Vec<Argument>,
    /// `(2:3)` behind the arguments.
    pub modifier: Option<Rc<Tree>>,
    /// The function has a CALL, or refers to a function which has one: a program can run before it comes back.
    pub can_call: bool,
    /// The function writes only its `RETURNING` item, uses no volatile name, and every function it refers to does the same
    /// (design/mf-user-functions.md, "`EVALUATE` without points").
    pub computes_only: bool,
    /// The simple condition, subject, object or statement in which only one reference can do more than compute.
    pub(crate) unit: usize,
}

#[derive(Clone, Debug)]
pub struct Argument {
    pub node: Rc<Tree>,
    pub way: Way,
    /// The record in [`Program::items`] of the function.
    pub parameter: ItemId,
}

/// How an argument is passed (HRLHLHPDF620S004, HRLHLHPDF620S005).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// It can receive a value: one storage.
    Reference,
    /// A copy described as the parameter, filled as by COMPUTE or MOVE.
    Content,
}

/// The parameters and the returning item of a function, in [`Program::items`]. `None` for what is not there or not described.
#[derive(Clone, Debug, Default)]
pub struct Header {
    pub parameters: Vec<Parameter>,
    pub returning: Option<(Rc<Tree>, Option<ItemId>)>,
}

#[derive(Clone, Debug)]
pub struct Parameter {
    pub name: String,
    pub node: Rc<Tree>,
    pub item: Option<ItemId>,
    pub by_value: bool,
    pub is_optional: bool,
}

/// The most parameters of a function (HRLHLHDPF602).
pub const MOST_PARAMETERS: usize = 62;

/// The statements which a function can have, by the names of the grammar.
pub const TAKEN_IN_FUNCTION: [&str; 23] = [
    "addStatement",
    "alterStatement",
    "callStatement",
    "computeStatement",
    "continueStatement",
    "displayStatement",
    "divideStatement",
    "evaluateStatement",
    "exitStatement",
    "goToStatement",
    "gobackStatement",
    "ifStatement",
    "initializeStatement",
    "inspectStatement",
    "moveStatement",
    "multiplyStatement",
    "performStatement",
    "searchStatement",
    "setStatement",
    "stopStatement",
    "stringStatement",
    "subtractStatement",
    "unstringStatement",
];

/// The statements which can have a reference, conditions and `EVALUATE` included; the gate and `receivers` use it.
pub const TAKEN_WITH_REFERENCE: [&str; 11] = [
    "addStatement",
    "computeStatement",
    "displayStatement",
    "divideStatement",
    "evaluateStatement",
    "ifStatement",
    "moveStatement",
    "multiplyStatement",
    "performStatement",
    "searchStatement",
    "subtractStatement",
];

/// The nodes between a statement and a reference which is a sent operand, or a part of an arithmetic expression or of a simple condition.
const TAKEN_AROUND: &[&str] = &[
    "sending",
    "identifier",
    "identifier_format1",
    "identifier_format2",
    "operand",
    "arithmeticExpression",
    "expression",
    "term",
    "factor",
    "base",
    "nested",
    "add",
    "subtract",
    "multiply",
    "divide",
    "power",
    "neg",
    "pos",
    "identifierAtom",
    "to",
    "from",
    "by",
    "into",
    "giving",
    "condition",
    "disjunction",
    "conjunction",
    "negation",
    "parenthesizedCondition",
    "relationCondition",
    "relationSubject",
    "relationObject",
    "abbreviatedDisjunction",
    "abbreviatedConjunction",
    "abbreviatedNegation",
    "classCondition",
    "abbreviatedClassCondition",
    "signCondition",
    "abbreviatedSignCondition",
    "conditionNameCondition",
    "rangeExpression",
    "subject",
    "when",
    "whenOther",
    "object",
    "until",
    "argument",
    "subscript",
    "directSubscript",
];

/// Whether the rules have functions of the user as those of Micro Focus.
fn has_functions(p: &Program) -> bool {
    p.settings.rules.dialect().user_functions
}

/// Whether the unit defines a function.
pub fn is_function(p: &Program) -> bool {
    p.node.has_child("functionDefinition")
}

fn is_statement(node: &Tree) -> bool {
    node.name().is_some_and(|n| n.ends_with("Statement"))
}

/// The functions which the source defines, of Micro Focus.
fn functions(model: &Model) -> Vec<ProgramId> {
    (0..model.programs.len()).filter(|&id| is_function(&model.programs[id]) && has_functions(&model.programs[id])).collect()
}

/// The functionSpecifiers of REPOSITORY in a unit, without those of the units in it.
fn specifiers(p: &Program) -> Vec<Rc<Tree>> {
    fn collect(node: &Rc<Tree>, out: &mut Vec<Rc<Tree>>) {
        for c in node.children().iter().filter(|c| c.is_node() && !is_unit(c) && !c.is_node_named("procedureDivision")) {
            if c.is_node_named("functionSpecifier") {
                out.push(c.clone());
            } else {
                collect(c, out);
            }
        }
    }
    let mut out = Vec::new();
    collect(&p.node, &mut out);
    out
}

/// The unit and those around it.
fn scopes(model: &Model, id: ProgramId) -> impl Iterator<Item = ProgramId> + '_ {
    std::iter::successors(Some(id), |&i| model.programs[i].parent)
}

/// Whether a name is that of a function of the user in this unit: it is the function itself, or REPOSITORY of the unit or of one around
/// it names it without INTRINSIC (HRLHLHCLANU013). A function of the source can have the name of an intrinsic one (HRLHLHEXAM05).
pub(crate) fn is_known(model: &Model, id: ProgramId, name: &str) -> bool {
    scopes(model, id).any(|i| model.programs[i].others.iter().any(|o| o.kind == "function" && o.name == name))
}

/// Which entries of REPOSITORY are functions of the user, before the names are resolved; the name of a function is known in itself
/// without an entry.
pub(crate) fn names(model: &mut Model) {
    let defined: HashSet<String> = functions(model).iter().map(|&id| model.programs[id].name.clone()).collect();
    if defined.is_empty() {
        return;
    }
    for p in model.programs.iter_mut().filter(|p| has_functions(p)) {
        for o in p.others.iter_mut().filter(|o| o.kind == "intrinsic function" && defined.contains(&o.name)) {
            if !o.name_node.ancestor("functionSpecifier").is_some_and(|s| says(&s, "INTRINSIC")) {
                o.kind = "function";
            }
        }
        if is_function(p) && !p.others.iter().any(|o| o.kind == "function" && o.name == p.name) {
            if let Some(name) = first_below(&p.node, "functionIdParagraph").and_then(|i| first_below(&i, "name")) {
                p.other(&name, "function");
            }
        }
    }
}

/// The USING and RETURNING phrases of the header of a unit.
pub fn header(p: &Program) -> Header {
    let mut out = Header::default();
    let header = p.node.child_named("functionDefinition").and_then(|d| d.child_named("procedureDivision")).and_then(|d| d.child_named("header"));
    let Some(header) = header else { return out };
    let item_called = |name: &str| {
        p.names.get(name).into_iter().flatten().find_map(|d| match d {
            Definition::Item(i) if p.items[*i].parent.is_none() => Some(*i),
            _ => None,
        })
    };
    for group in header.children_named("using").iter().flat_map(|u| u.children()).filter(|c| c.is_node()) {
        for arg in all_below(&group, "arg") {
            let Some(name) = first_below(&arg, "dataName") else { continue };
            let item = item_called(&name_of(&name));
            out.parameters.push(Parameter { name: name_of(&name), item, by_value: group.is_node_named("byValue"), is_optional: arg.has_child("optional"), node: name });
        }
    }
    if let Some(name) = header.child_named("returning").and_then(|r| first_below(&r, "dataName")) {
        let item = item_called(&name_of(&name));
        out.returning = Some((name, item));
    }
    out
}

/// What the header of a function has beside USING with items BY REFERENCE or BY VALUE and RETURNING with one.
fn other_phrase(p: &Program) -> Option<Rc<Tree>> {
    let header = p.node.child_named("functionDefinition")?.child_named("procedureDivision")?.child_named("header")?;
    let own = |n: &Rc<Tree>| n.children().into_iter().filter(|c| c.is_node() && has_text(c)).collect::<Vec<_>>();
    for phrase in own(&header) {
        let is_using = phrase.is_node_named("using") && says(&phrase, "USING") && !says(&phrase, "DELIMITED");
        if !is_using && !phrase.is_node_named("returning") {
            return Some(phrase);
        }
        if !is_using {
            match own(&phrase).into_iter().find(|c| !c.is_node_named("dataName")) {
                None => continue,
                other => return other,
            }
        }
        for group in own(&phrase) {
            let arguments = own(&group);
            let is_taken = (group.is_node_named("byReference") || group.is_node_named("byValue")) && arguments.iter().all(|a| a.is_node_named("arg") && first_below(a, "dataName").is_some());
            if !is_taken {
                return Some(group);
            }
        }
    }
    None
}

/// What a statement stores into: the operand, and whether its value is used too, as that of `X` in `ADD 1 TO X`. Only of the statements of
/// [`TAKEN_WITH_REFERENCE`], and of STRING.
pub fn receivers(statement: &Rc<Tree>) -> Vec<(Rc<Tree>, bool)> {
    let is_operand = |c: &Rc<Tree>| c.is_node_named("identifier") || c.is_node_named("qualifiedDataName");
    let below = |name: &str| -> Vec<Rc<Tree>> {
        fn operands(node: &Rc<Tree>, out: &mut Vec<Rc<Tree>>) {
            for c in node.children().iter().filter(|c| c.is_node()) {
                match c.name() {
                    Some("identifier" | "qualifiedDataName") => out.push(c.clone()),
                    _ => operands(c, out),
                }
            }
        }
        let mut out = Vec::new();
        for phrase in statement.children_named(name) {
            operands(&phrase, &mut out);
        }
        out
    };
    // The identifiers behind a word of the statement itself.
    let after = |word: &str| -> Vec<Rc<Tree>> {
        let mut is_behind = false;
        let mut out = Vec::new();
        for c in statement.children() {
            if c.token().is_some_and(|t| t.text().trim().eq_ignore_ascii_case(word)) {
                is_behind = true;
            } else if is_behind && is_operand(&c) {
                out.push(c);
            }
        }
        out
    };
    let only_stored = |all: Vec<Rc<Tree>>| all.into_iter().map(|n| (n, false)).collect::<Vec<_>>();
    let arithmetic = |phrase: &str| {
        let giving = only_stored(below("giving"));
        if giving.is_empty() { below(phrase).into_iter().map(|n| (n, true)).collect() } else { giving }
    };
    match statement.name().unwrap_or_default() {
        "moveStatement" => only_stored(after("TO")),
        "stringStatement" => only_stored(after("INTO")),
        "computeStatement" => only_stored(statement.children().into_iter().take_while(|c| !c.is_node_named("arithmeticExpression")).filter(is_operand).collect()),
        "addStatement" => arithmetic("to"),
        "subtractStatement" => arithmetic("from"),
        "multiplyStatement" => arithmetic("by"),
        "divideStatement" => {
            let mut all: Vec<(Rc<Tree>, bool)> = arithmetic("into");
            all.extend(only_stored(below("remainder")));
            all
        }
        _ => Vec::new(),
    }
}

/// Errors and refusals, and the references. Before the uses of the data, which ask for the references.
pub(crate) fn check(model: &mut Model, options: &Options) {
    let functions = functions(model);
    let mut found = Found::default();
    let outcomes: Vec<HashMap<*const Tree, usize>> =
        model.programs.iter().map(|p| p.references.iter().enumerate().map(|(n, r)| (Rc::as_ptr(&r.node), n)).collect()).collect();
    let has_directive = !functions.is_empty() && model.tree.as_ref().is_some_and(|t| crate::options::names_repository(t, &options.directives));
    for id in 0..model.programs.len() {
        if !has_functions(&model.programs[id]) {
            continue;
        }
        let mut unit = Unit { model: &*model, outcomes: &outcomes[id], functions: &functions, id, found: &mut found };
        if functions.contains(&id) {
            unit.definition(has_directive);
        } else {
            unit.is_no_function();
        }
        if !functions.is_empty() {
            unit.repository();
        }
        unit.references();
    }
    // A function stands in front of the units which refer to it, so its own answer is there when it is asked for.
    // [MF] What each function can leave of its parameters and of its returning item (design/mf-user-functions.md, slice 2b).
    let mut leaves: HashMap<ProgramId, (BTreeSet<ItemId>, bool)> = HashMap::new();
    for &f in &functions {
        let p = &model.programs[f];
        let mut parameters: BTreeSet<ItemId> = BTreeSet::new();
        let mut returning_left = false;
        let returning = header(p).returning.as_ref().and_then(|(_, i)| *i);
        for r in p.references.iter().filter(|r| r.node.ancestor("statement").is_some()) {
            let Outcome::Resolved(Target { program, definition: Definition::Item(item) }) = &r.outcome else { continue };
            if *program != f {
                continue;
            }
            let Some(owner) = crate::parts::owner_of(p, *item) else { continue };
            if !crate::parts::use_leaves(p, p, *item, &r.node, owner) {
                continue;
            }
            if returning == Some(owner) {
                returning_left = true;
            } else {
                parameters.insert(owner);
            }
        }
        // Through a function which receives the parameter: `G` stands before `f`, so its answer is known.
        for (_, a) in found.activations.iter().filter(|(id, _)| *id == f) {
            let Some((callee_leaves, _)) = leaves.get(&a.function) else { continue };
            for argument in a.arguments.iter().filter(|x| x.way == Way::Reference) {
                if !callee_leaves.contains(&argument.parameter) {
                    continue;
                }
                let item = p.references.iter().find_map(|r| match &r.outcome {
                    Outcome::Resolved(Target { program, definition: Definition::Item(i) }) if *program == f && is_below(&r.node, &argument.node) => Some(*i),
                    _ => None,
                });
                if let Some(item) = item {
                    if let Some(owner) = crate::parts::owner_of(p, item) {
                        if returning != Some(owner) {
                            parameters.insert(owner);
                        }
                    }
                }
            }
        }
        leaves.insert(f, (parameters, returning_left));
    }
    for (&f, (parameters, returning_left)) in &leaves {
        model.programs[f].leaves_parameters = parameters.clone();
        model.programs[f].leaves_returning = *returning_left;
    }
    let mut computes_only: HashMap<ProgramId, bool> = HashMap::new();
    for &f in &functions {
        let own_ok = computes_only_function(model, f);
        let refers_ok = found.activations.iter().all(|(id, a)| *id != f || computes_only.get(&a.function) == Some(&true));
        computes_only.insert(f, own_ok && refers_ok);
    }
    for id in 0..model.programs.len() {
        one_in_each_unit(id, &computes_only, &mut found);
    }
    // An error of the source goes before the gate.
    let has_error = !found.issues.is_empty();
    for (id, node, kind, text) in found.issues {
        model.programs[id].issue(Certainty::Sure, kind, &node, text);
    }
    if !has_error {
        for (id, node, text) in found.refused {
            model.programs[id].refused.push((node, text));
        }
    }
    for (id, name) in found.told {
        let starts = [format!("{name} is not defined"), format!("{name} is ambiguous")];
        model.programs[id].issues.retain(|i| !([ids::NAMES_UNDEFINED, ids::NAMES_AMBIGUOUS].contains(&i.id) && starts.iter().any(|s| i.text.starts_with(s))));
    }
    let mut can_call: HashMap<ProgramId, bool> = HashMap::new();
    for &f in &functions {
        let mut has_call = false;
        own(&model.programs[f].node, &mut |n| has_call |= n.is_node_named("callStatement"));
        let refers = found.activations.iter().any(|(id, a)| *id == f && can_call.get(&a.function) == Some(&true));
        can_call.insert(f, has_call || refers);
    }
    for (id, activation) in found.activations {
        let can_call = can_call.get(&activation.function) == Some(&true);
        let computes_only = computes_only.get(&activation.function) == Some(&true);
        model.programs[id].activations.push(Activation { can_call, computes_only, ..activation });
    }
}

/// Two references of one unit of `id` whose functions both do more than compute, neither in the other, which has a refusal of its own: no page
/// tells their order. Beside one which only computes it cannot be seen (design/mf-user-functions.md, "Functions beside operands and each
/// other", rule 2).
fn one_in_each_unit(id: ProgramId, computes_only: &HashMap<ProgramId, bool>, found: &mut Found) {
    let do_more: Vec<&Activation> = found.activations.iter().filter(|(i, a)| *i == id && computes_only.get(&a.function) != Some(&true)).map(|(_, a)| a).collect();
    for (n, b) in do_more.iter().enumerate() {
        let Some(a) = do_more[..n].iter().find(|a| a.unit == b.unit) else { continue };
        let is_told = |node: &Rc<Tree>| found.refused.iter().any(|(i, at, _)| *i == id && Rc::ptr_eq(at, node));
        if is_told(&b.node) || is_told(&a.node) || is_told(&a.statement) {
            continue;
        }
        let text = format!("not supported yet: the functions {} and {} in one statement; MOVE the result of the first to an item in a statement before, and use the item", a.name, b.name);
        found.refused.push((id, a.statement.clone(), text));
    }
}

/// A parameter of a function with STICKY-LINKAGE"2": the function, and the record of the parameter. Where a reference leaves it out it is
/// still the argument of one before (HRCDRHCDIR6S), which no operand of the statement names.
pub type Link = (ProgramId, ItemId);

/// Why a reference can read a link.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reads {
    /// This parameter is left out, by the reference or by one in its function.
    LeftOut(Link),
    /// Its function calls a program, itself or inside.
    Calls,
}

/// What a reference does with links.
#[derive(Clone, Debug, Default)]
pub struct Links {
    /// `None` only where it is proven that no link is read.
    pub reads: Option<Reads>,
    /// The parameters which it gives, itself and in its function.
    pub writes: BTreeSet<Link>,
}

/// The links of the function of `a` which `a` leaves out.
fn left_out<'a>(model: &'a Model, a: &'a Activation) -> impl Iterator<Item = Link> + 'a {
    let f = &model.programs[a.function];
    let parameters = if f.settings.keeps_all_links { header(f).parameters } else { Vec::new() };
    parameters.into_iter().filter_map(|q| q.item).filter(|i| !a.arguments.iter().any(|x| x.parameter == *i)).map(|i| (a.function, i))
}

/// What a reference does with links. **It reads one unless it is proven not to:** it gives an argument for each parameter, its function has no
/// CALL, and the same is true of each reference in its function. A parameter which is left out counts whether the function uses it or not, and a
/// CALL counts whatever it calls. A source without a function with STICKY-LINKAGE"2" has no links.
pub fn links(model: &Model, a: &Activation) -> Links {
    let mut out = Links::default();
    if !functions(model).iter().any(|&f| model.programs[f].settings.keeps_all_links) {
        return out;
    }
    let mut seen: BTreeSet<ProgramId> = BTreeSet::new();
    let mut to_do = vec![a];
    while let Some(b) = to_do.pop() {
        if let (None, Some(link)) = (out.reads, left_out(model, b).next()) {
            out.reads = Some(Reads::LeftOut(link));
        }
        if model.programs[b.function].settings.keeps_all_links {
            out.writes.extend(b.arguments.iter().map(|x| (b.function, x.parameter)));
        }
        if seen.insert(b.function) {
            to_do.extend(model.programs[b.function].activations.iter().rev());
        }
    }
    // `can_call` has the CALLs inside too.
    if out.reads.is_none() && a.can_call {
        out.reads = Some(Reads::Calls);
    }
    out
}

/// Each parameter which some reference of the source leaves out, in every unit, methods too.
pub fn links_read(model: &Model) -> BTreeSet<Link> {
    model.programs.iter().flat_map(|p| &p.activations).flat_map(|a| left_out(model, a)).collect()
}

/// Whether a function writes only its `RETURNING` item and uses no volatile name (design/mf-user-functions.md, "`EVALUATE` without points").
fn computes_only_function(model: &Model, f: ProgramId) -> bool {
    let p = &model.programs[f];
    if !p.leaves_parameters.is_empty() || p.leaves_returning {
        return false;
    }
    let Some((_, Some(returning))) = header(p).returning else { return false };
    let outcomes: HashMap<*const Tree, usize> = p.references.iter().enumerate().map(|(n, r)| (Rc::as_ptr(&r.node), n)).collect();
    // `dataName` | `functionName` references which are registers or intrinsic names with a changing value.
    const VOLATILE: [&str; 16] = [
        "CURRENT-DATE",
        "FORMATTED-CURRENT-DATE",
        "FORMATTED-DATETIME",
        "FORMATTED-TIME",
        "LOCALE-DATE",
        "LOCALE-TIME",
        "RANDOM",
        "SECONDS-FROM-FORMATTED-TIME",
        "SECONDS-PAST-MIDNIGHT",
        "WHEN-COMPILED",
        "UUID4",
        "TIME",
        "DATE",
        "DAY",
        "DAY-OF-WEEK",
        "TIMER",
    ];
    let mut volatile = false;
    own(&p.node, &mut |n| {
        if !matches!(n.name(), Some("dataName" | "functionName")) {
            return;
        }
        // The name behind FUNCTION is no reference to data; a data name is the register only if it resolves to it.
        let is_built_in = n.is_node_named("functionName") || outcomes.get(&Rc::as_ptr(n)).is_some_and(|&r| p.references[r].outcome == Outcome::BuiltIn);
        let name = name_of(n);
        if is_built_in && VOLATILE.iter().any(|v| name.eq_ignore_ascii_case(v)) {
            volatile = true;
        }
    });
    if volatile {
        return false;
    }
    let resolves_returning = |receiver: &Rc<Tree>| -> bool {
        let mut names = Vec::new();
        base_names(receiver, &mut names);
        !names.is_empty()
            && names.iter().all(|name| {
                outcomes.get(&Rc::as_ptr(name)).is_some_and(|&r| {
                    matches!(&p.references[r].outcome, Outcome::Resolved(Target { program, definition: Definition::Item(i) }) if *program == f && std::iter::successors(Some(*i), |&i| p.items[i].parent).any(|i| i == returning))
                })
            })
    };
    let mut ok = true;
    own(&p.node, &mut |n| {
        if !ok || n.ancestor("procedureDivision").is_none() || !is_statement(n) || n.is_node_named("copyStatement") {
            return;
        }
        match n.name().unwrap_or_default() {
            "moveStatement" | "addStatement" | "subtractStatement" | "multiplyStatement" | "divideStatement" | "computeStatement" => {
                let stored = receivers(n);
                // A form whose receiver is not found proves nothing.
                ok &= !stored.is_empty();
                for (receiver, _) in stored {
                    if !resolves_returning(&receiver) {
                        ok = false;
                        return;
                    }
                }
            }
            "initializeStatement" => {
                ok &= n.children().iter().any(|c| c.is_node_named("identifier"));
                for c in n.children() {
                    if c.is_node_named("replacing") {
                        break;
                    }
                    if c.is_node_named("identifier") && !resolves_returning(&c) {
                        ok = false;
                        return;
                    }
                }
            }
            "ifStatement" | "evaluateStatement" | "continueStatement" | "gobackStatement" | "exitStatement" => {}
            "performStatement" => {
                if n.children().iter().any(|c| c.is_node_named("varying") || c.is_node_named("varyingThrough")) {
                    ok = false;
                }
            }
            _ => ok = false,
        }
    });
    ok
}

/// The `dataName` nodes of a receiver, without those of its subscripts and reference modification.
fn base_names(node: &Rc<Tree>, out: &mut Vec<Rc<Tree>>) {
    match node.name().unwrap_or_default() {
        "qualifiedDataName" => {
            if let Some(d) = node.child_named("dataName") {
                out.push(d);
            }
        }
        "dataName" => out.push(node.clone()),
        "subscript" | "referenceModifier" | "function" | "functionWithoutKeyword" => {}
        _ => {
            for c in node.children().iter().filter(|c| c.is_node()) {
                base_names(c, out);
            }
        }
    }
}

/// `CALL` and `CANCEL` of the name of a function (the point UCA079), and one name for a program and a function (UCA080).
pub(crate) fn check_programs(model: &mut Model) {
    let functions = functions(model);
    if functions.is_empty() {
        return;
    }
    let mut refused = Vec::new();
    for &f in &functions {
        let name = &model.programs[f].name;
        let twin = (0..model.programs.len()).find(|&i| i != f && model.programs[i].node.has_child("programDefinition") && model.programs[i].name.eq_ignore_ascii_case(name));
        if let Some(i) = twin {
            let p = &model.programs[i];
            let place = format!("not supported: {name} is a program and a function of this source; give one of them another name");
            if let Err(r) = registry().decide("UCA080", &p.settings.rules.unspecified).noted() {
                refused.push((i, p.node.clone(), r.with(&place)));
            }
        }
    }
    let is_one = |p: &Program, text: &str| crate::calls::name_in(p, text).is_some_and(|n| functions.iter().any(|&f| model.programs[f].name.eq_ignore_ascii_case(n.trim())));
    for (id, p) in model.programs.iter().enumerate() {
        let mut statements = Vec::new();
        own(&p.node, &mut |n| {
            if n.is_node_named("callStatement") || n.is_node_named("cancelStatement") {
                statements.push(n.clone());
            }
        });
        for s in statements {
            let (verb, literals) = match s.child_named("programName") {
                Some(name) if s.is_node_named("callStatement") => ("CALL", all_below(&name, "alphanumericLiteral")),
                _ if s.is_node_named("cancelStatement") => ("CANCEL", s.children().iter().filter(|c| c.is_node() && !c.is_node_named("identifier")).flat_map(|c| all_below(c, "alphanumericLiteral")).collect()),
                _ => continue,
            };
            for l in literals.iter().filter(|l| is_one(p, &text_of(l))) {
                let place = format!("not supported: {verb} {}, which is a function of this source; refer to it as in MOVE F (X) TO Y", text_of(l));
                if let Err(r) = registry().decide("UCA079", &p.settings.rules.unspecified).noted() {
                    refused.push((id, l.clone(), r.with(&place)));
                }
            }
        }
    }
    for (id, node, text) in refused {
        model.programs[id].refused.push((node, text));
    }
}

/// Each node of a unit, without the units in it.
fn own(node: &Rc<Tree>, each: &mut dyn FnMut(&Rc<Tree>)) {
    for c in node.children().iter().filter(|c| c.is_node() && !is_unit(c)) {
        each(c);
        own(c, each);
    }
}

#[derive(Default)]
struct Found {
    issues: Vec<(ProgramId, Rc<Tree>, &'static str, String)>,
    refused: Vec<(ProgramId, Rc<Tree>, String)>,
    /// Names whose issue "is not defined" or "is ambiguous" has a better one here.
    told: Vec<(ProgramId, String)>,
    activations: Vec<(ProgramId, Activation)>,
}

struct Unit<'a> {
    model: &'a Model,
    /// The references of the unit, by the node of the name.
    outcomes: &'a HashMap<*const Tree, usize>,
    functions: &'a [ProgramId],
    id: ProgramId,
    found: &'a mut Found,
}

/// Where the walk through a statement is.
#[derive(Clone, Default)]
struct At {
    statement: Option<Rc<Tree>>,
    /// Why no reference can stand here, whatever is around it: the end of "not supported yet: the function F …".
    never: Option<String>,
    /// The innermost thing around it which takes no reference.
    around: Option<String>,
    /// In the subscript or the reference modification of a receiver.
    of_receiver: Option<&'static str>,
    /// Below a receiver, and in no subscript and no reference modification of it.
    is_receiver: bool,
}

/// A reference as it is written.
struct Written {
    name: String,
    name_node: Rc<Tree>,
    arguments: Vec<Rc<Tree>>,
    has_bracket: bool,
    has_keyword: bool,
    modifier: Option<Rc<Tree>>,
}

/// The name, the arguments and the reference modifier of what can be a reference: the parser gives one in four shapes. `F (X Y)` is a
/// data name with subscripts, `F ("AB" X)` a function without the word, `FUNCTION F (X Y)` a function, and `F` alone a data name.
fn written(node: &Rc<Tree>) -> Option<Written> {
    let has_bracket = node.child_tokens().iter().any(|t| t.text().trim() == "(");
    match node.name()? {
        "qualifiedDataName" if !node.has_child("qualifier") => {
            let name = node.child_named("dataName")?;
            let modifier = node.parent().filter(|p| p.is_node_named("identifier_format2")).and_then(|p| p.child_named("referenceModifier"));
            Some(Written { name: name_of(&name), name_node: name, arguments: node.children_named("subscript"), has_bracket, has_keyword: false, modifier })
        }
        "functionWithoutKeyword" => {
            let name = node.child_named("functionName")?;
            Some(Written { name: name_of(&name), name_node: name, arguments: node.children_named("argument"), has_bracket, has_keyword: false, modifier: node.child_named("referenceModifier") })
        }
        "function" => {
            let name = node.child_named("functionName")?;
            let arguments = node.children().into_iter().filter(|c| c.is_node_named("argument") || c.is_node_named("omitted")).collect();
            let modifier = node.parent().and_then(|p| p.child_named("referenceModifier"));
            Some(Written { name: name_of(&name), name_node: name, arguments, has_bracket, has_keyword: true, modifier })
        }
        _ => None,
    }
}

/// What a sent operand is, below the nodes which only hold it.
pub fn alone(node: &Rc<Tree>) -> Rc<Tree> {
    let mut n = node.clone();
    while !n.is_node_named("identifier") && !has_own_text(&n) {
        let inner: Vec<Rc<Tree>> = n.children().into_iter().filter(|c| c.is_node() && has_text(c)).collect();
        let [one] = inner.as_slice() else { break };
        n = one.clone();
    }
    n
}

/// The words of a statement for a refusal: its verb, and the phrase which would have the function.
fn verb_of(statement: &Rc<Tree>) -> String {
    let words = text_of(statement).to_uppercase();
    let verb = words.split_whitespace().next().unwrap_or_default().to_string();
    match statement.name().unwrap_or_default() {
        "writeStatement" | "rewriteStatement" | "releaseStatement" if says(statement, "FROM") => format!("{verb} FROM"),
        "callStatement" => format!("{verb} USING"),
        "gobackStatement" => format!("{verb} RETURNING"),
        "stopStatement" => "STOP RUN RETURNING".into(),
        name if name.starts_with("exec") => words.split_whitespace().take(2).collect::<Vec<_>>().join(" "),
        _ => verb,
    }
}

/// A level 01 item as its description is written, for a message.
fn description(i: &DataItem) -> String {
    let mut out = match &i.picture {
        _ if i.is_group() => "a group".to_string(),
        Some(p) => format!("PIC {}", p.text),
        None => String::new(),
    };
    let usage = with_bytes(i);
    if !usage.is_empty() && !i.is_group() {
        out = format!("{out} {usage}").trim().to_string();
    }
    // Also one which the item has from its group or from SPECIAL-NAMES, so that two descriptions which differ in it are shown so.
    if let Some(sign) = crate::prototypes::own_sign(i).filter(|s| has_sign_clause(i) || s.leading || s.separate) {
        out += if sign.leading { " SIGN LEADING" } else { " SIGN TRAILING" };
        out += if sign.separate { " SEPARATE" } else { "" };
    }
    out += if i.justified { " JUSTIFIED" } else { "" };
    out += if i.blank_when_zero { " BLANK WHEN ZERO" } else { "" };
    if out.is_empty() { "no PICTURE and no USAGE".into() } else { out }
}

/// Whether SIGN is written: [`DataItem::sign`] has where the sign is without it too.
fn has_sign_clause(i: &DataItem) -> bool {
    i.node.has_child("signClause")
}

/// The usage with the number of bytes, if it has one: `COMP (4)`.
fn with_bytes(i: &DataItem) -> String {
    let usage = usage_text(&i.usage);
    i.usage_bytes.map_or_else(|| usage.clone(), |bytes| format!("{usage} ({bytes})"))
}

/// `COMP` and the others; nothing for DISPLAY.
pub(crate) fn usage_text(usage: &Usage) -> String {
    match usage {
        Usage::Display => "",
        Usage::Display1 => "DISPLAY-1",
        Usage::National => "NATIONAL",
        Usage::Binary => "COMP",
        Usage::NativeBinary => "COMP-5",
        Usage::CompX => "COMP-X",
        Usage::Packed => "COMP-3",
        Usage::Float => "COMP-1",
        Usage::Double | Usage::Decimal => "COMP-2",
        Usage::Unpacked => "COMP with COMP\"UNPACKED\"",
        Usage::Index => "INDEX",
        Usage::Pointer => "POINTER",
        Usage::ProcedurePointer => "PROCEDURE-POINTER",
        Usage::ObjectReference => "OBJECT REFERENCE",
        Usage::Bit => "BIT",
        Usage::Other(other) => return other.clone(),
    }
    .to_string()
}

/// What keeps a record from being a parameter or the returning item: "a group", "COMP-1" and so on.
fn kind_refused(p: &Program, item: ItemId) -> Option<String> {
    let i = &p.items[item];
    let of = |text: &str| Some(text.to_string());
    if i.section != Section::Linkage {
        return of("not in LINKAGE");
    }
    if !matches!(i.level, 1 | 77) {
        return Some(format!("of level {:02}", i.level));
    }
    if i.node.has_child("anyLengthClause") {
        return of("ANY LENGTH");
    }
    if i.is_group() {
        return of("a group");
    }
    if i.occurs.is_some() {
        return of("a table");
    }
    if i.usage.is_pointer() {
        return of("a pointer");
    }
    match &i.usage {
        Usage::Index => return of("an index"),
        Usage::ObjectReference => return of("an object reference"),
        Usage::National => return of("national"),
        _ => {}
    }
    match i.picture.as_ref().map(|p| p.category) {
        Some(Category::NumericEdited | Category::AlphanumericEdited | Category::NationalEdited | Category::ExternalFloat) => return of("edited"),
        Some(Category::National | Category::Dbcs) => return of("national"),
        Some(Category::Alphabetic) => return of("alphabetic"),
        Some(Category::Boolean) => return of("boolean"),
        Some(Category::Numeric | Category::Alphanumeric) => {}
        None if matches!(i.usage, Usage::Display) => return of("without a PICTURE"),
        None => {}
    }
    // A number of any binary or packed usage; PIC X(2) COMP-X is one too.
    let is_taken = i.usage == Usage::Display || p.is_number(item) && !matches!(i.usage, Usage::Float | Usage::Double | Usage::Decimal);
    (!is_taken).then(|| with_bytes(i))
}

/// The same of the returning item, which can be a group, whatever is in it: but for those named here. A pointer in it is told by the gate for
/// the data of the function.
fn result_refused(p: &Program, item: ItemId) -> Option<String> {
    let i = &p.items[item];
    if !i.is_group() || i.section != Section::Linkage || i.level != 1 {
        return kind_refused(p, item);
    }
    let has_bit = |x: usize| p.items[x].usage == Usage::Bit && p.record_of(x) == item;
    match () {
        _ if i.national_group => Some("a national group".into()),
        _ if i.bit_group || (0..p.items.len()).any(has_bit) => Some("a group with BIT".into()),
        _ if p.is_unbounded(item) => Some("a group with OCCURS UNBOUNDED".into()),
        _ => None,
    }
}

/// The clauses which keep it from being one.
fn clause_refused(i: &DataItem) -> Option<&'static str> {
    match () {
        _ if i.justified => Some("is JUSTIFIED"),
        _ if has_sign_clause(i) => Some("has SIGN"),
        _ if i.blank_when_zero => Some("has BLANK WHEN ZERO"),
        _ => None,
    }
}

/// The record at the start of a chain of REDEFINES.
fn first_of(p: &Program, item: ItemId) -> ItemId {
    let mut at = item;
    while let Some(before) = p.items[at].redefines.filter(|&b| b < at) {
        at = before;
    }
    at
}

/// The remedy where the place of a reference is not taken.
pub const REMEDY: &str = "MOVE its result to an item in a statement before, and use the item";

impl Unit<'_> {
    fn p(&self) -> &Program {
        &self.model.programs[self.id]
    }

    fn wrong(&mut self, node: &Rc<Tree>, id: &'static str, text: String) {
        self.found.issues.push((self.id, node.clone(), id, text));
    }

    /// The gate: "not supported yet: the function F …".
    fn not_yet(&mut self, node: &Rc<Tree>, name: &str, what: &str, remedy: &str) {
        let more = if remedy.is_empty() { String::new() } else { format!("; {remedy}") };
        self.found.refused.push((self.id, node.clone(), format!("not supported yet: the function {name} {what}{more}")));
    }

    // -- the definition ------------------------------------------------------

    fn definition(&mut self, has_directive: bool) {
        let p = &self.model.programs[self.id];
        let name = p.name.clone();
        let Some(definition) = p.node.child_named("functionDefinition") else { return };
        let Some(heading) = first_below(&definition, "functionIdParagraph") else { return };
        if header(p).returning.is_none() {
            let text = format!("the function {name} has no RETURNING in its procedure division header, which a function has to have (HRLHLHDPF602): add RETURNING and an item of LINKAGE, or define a program with PROGRAM-ID");
            self.wrong(&heading, ids::FUNCTIONS_HEADER, text);
        }
        self.returning_is_apart();
        if has_directive {
            self.not_yet(&heading, &name, "with the directive REPOSITORY", "no external repository is written or read: leave the directive out, as a function of the same source needs none");
        }
        if says(&heading, "AS") {
            self.not_yet(&heading, &name, "has AS in FUNCTION-ID", "give it one name");
        }
        for word in ["ENTRY-NAME", "ENTRY-INTERFACE"] {
            if says(&heading, word) {
                self.not_yet(&heading, &name, &format!("has {word}"), "it is documentary: leave it out");
            }
        }
        if p.settings.mf_dialect == "ENTCOBOL" && !p.settings.rules.dialect().user_functions_with_entcobol {
            self.not_yet(&heading, &name, "with DIALECT\"ENTCOBOL\", which takes functions of the user from 9.0 on", "leave DIALECT\"ENTCOBOL\" out in front of it");
        }
        if let Some(end) = definition.child_named("name").filter(|n| name_of(n) != name) {
            self.not_yet(&end, &name, &format!("ends with END FUNCTION {}", name_of(&end)), "give it the name of FUNCTION-ID");
        }
        if let Some(&first) = self.functions.iter().find(|&&f| f != self.id && self.model.programs[f].name == name) {
            if first < self.id {
                self.not_yet(&heading, &name, "is defined twice in the source", "leave one of them out, or give it another name");
            }
        }
        self.header_of(&name);
        self.data_of(&definition, &name);
        self.statements_of(&definition, &name);
    }

    /// "The data description entry for data-name-3 must not contain a REDEFINES clause", and it "must not be the same as data-name-1 or
    /// data-name-2" (HRLHLHDPF602).
    fn returning_is_apart(&mut self) {
        let p = &self.model.programs[self.id];
        let header = header(p);
        let Some((node, Some(item))) = &header.returning else { return };
        let name = name_of(node);
        if header.parameters.iter().any(|q| q.item == Some(*item)) {
            self.wrong(node, ids::FUNCTIONS_HEADER, format!("{name} is the returning item and a parameter, which has to be another item (HRLHLHDPF602): describe one of its own"));
        } else if p.items[*item].redefines.is_some() || p.items[*item].node.has_child("redefinesClause") {
            self.wrong(node, ids::FUNCTIONS_HEADER, format!("the returning item {name} has REDEFINES, which its description must not have (HRLHLHDPF602): describe it with a PICTURE of its own"));
        }
    }

    /// The parameters and the returning item which are taken.
    fn header_of(&mut self, name: &str) {
        let p = &self.model.programs[self.id];
        let header = header(p);
        if let Some(node) = other_phrase(p) {
            self.not_yet(&node, name, &format!("has {} in its procedure division header", text_of(&node)), "USING with parameters by reference and RETURNING are taken");
        }
        let division = p.node.child_named("functionDefinition").and_then(|d| d.child_named("procedureDivision")).and_then(|d| d.child_named("header"));
        if let Some(node) = division.filter(|h| p.settings_at(h).default_returning_first == Some(true)) {
            self.not_yet(&node, name, "with the call convention 1024 of DEFAULTCALLS", "give $SET DEFAULTCALLS\"0\" in front of the function");
        }
        if header.parameters.len() > MOST_PARAMETERS {
            let node = header.parameters[MOST_PARAMETERS].node.clone();
            self.not_yet(&node, name, "has more than 62 parameters", "put them into fewer items");
        }
        for (n, q) in header.parameters.iter().enumerate() {
            if q.by_value {
                self.not_yet(&q.node, name, &format!("has the parameter {} BY VALUE", q.name), "give it BY REFERENCE, and an expression as the argument");
            }
            if q.is_optional {
                self.not_yet(&q.node, name, &format!("has the parameter {} with OPTIONAL", q.name), "leave the word out: the last arguments can be missing without it");
            }
            if header.parameters[..n].iter().any(|b| b.name == q.name) {
                self.not_yet(&q.node, name, &format!("has the parameter {} twice", q.name), "give each a name of its own");
                continue;
            }
            // The name has an error of its own if it is none.
            let Some(item) = q.item else { continue };
            let i = &p.items[item];
            if let Some(kind) = kind_refused(p, item) {
                let what = if kind == "a group" { format!("with the group {}", q.name) } else { format!("with {}, which is {kind}", q.name) };
                self.not_yet(&q.node, name, &what, "describe the parameter as an elementary number or as PIC X in LINKAGE");
            } else if let Some(clause) = clause_refused(i) {
                self.not_yet(&q.node, name, &format!("with {}, which {clause}", q.name), "describe the parameter without the clause");
            }
        }
        let known: Vec<(&Parameter, ItemId)> = header.parameters.iter().filter_map(|q| Some((q, q.item?))).collect();
        let returning = header.returning.as_ref().and_then(|(n, i)| Some((n.clone(), (*i)?)));
        let Some((node, r)) = returning else { return };
        let i = &p.items[r];
        let own = name_of(&node);
        let is_level_88 = p.conditions.iter().any(|c| p.record_of(c.item) == r);
        let twin = p.items.iter().enumerate().find(|(v, i)| *v != r && i.parent.is_none() && i.redefines.is_some() && first_of(p, *v) == first_of(p, r) && !known.iter().any(|(_, k)| k == v));
        if let Some(kind) = result_refused(p, r) {
            self.not_yet(&node, name, &format!("gives back {own}, which is {kind}"), "describe the returning item as a number, as PIC X or as a group");
        } else if let Some(clause) = clause_refused(i).filter(|_| !i.is_group()) {
            self.not_yet(&node, name, &format!("gives back {own}, which {clause}"), "describe the returning item without the clause");
        } else if is_level_88 {
            self.not_yet(&node, name, &format!("gives back {own}, which has a level 88"), "compare it with the values");
        } else if let Some((_, v)) = twin {
            let v = v.name.clone().unwrap_or_else(|| "a record without a name".into());
            self.not_yet(&node, name, &format!("gives back {own}, which {v} redefines"), "use an item of WORKING-STORAGE, and MOVE it to the returning item");
        }
    }

    fn data_of(&mut self, definition: &Rc<Tree>, name: &str) {
        let p = &self.model.programs[self.id];
        if let Some(data) = definition.child_named("dataDivision") {
            for section in data.children().iter().filter(|c| c.is_node()) {
                let kind = section.name().unwrap_or_default();
                if !kind.ends_with("Section") || matches!(kind, "workingStorageSection" | "linkageSection" | "fileSection") || !has_text(section) {
                    continue;
                }
                let words = text_of(section).to_uppercase();
                let words = words.split_whitespace().next().unwrap_or_default().to_string();
                self.not_yet(section, name, &format!("has a {words} SECTION"), "keep its data in WORKING-STORAGE");
            }
        }
        let file = p.files.first().map(|f| f.select.clone().unwrap_or_else(|| f.name_node.clone())).or_else(|| first_below(definition, "fileSection"));
        if let Some(node) = file {
            self.not_yet(&node, name, "has a file", "read and write it in the program");
        }
        for i in &p.items {
            let own = i.name.clone().unwrap_or_else(|| "without a name".into());
            if i.parent.is_none() && i.external {
                self.not_yet(&i.node, name, &format!("has the EXTERNAL item {own}"), "pass it as an argument");
            } else if i.parent.is_none() && i.global {
                self.not_yet(&i.node, name, &format!("has the GLOBAL item {own}"), "leave GLOBAL out");
            } else if i.usage.is_pointer() || i.usage == Usage::ObjectReference {
                let is_told = i.parent.is_none() && i.section == Section::Linkage;
                if !is_told {
                    let kind = if i.usage.is_pointer() { "pointer" } else { "object reference" };
                    self.not_yet(&i.node, name, &format!("has the {kind} {own}"), "keep it in the program, and pass the data as an argument");
                }
            }
        }
    }

    fn statements_of(&mut self, definition: &Rc<Tree>, name: &str) {
        let p = &self.model.programs[self.id];
        let mut nodes = Vec::new();
        own(definition, &mut |n| nodes.push(n.clone()));
        let mut registers = HashSet::new();
        for n in &nodes {
            let kind = n.name().unwrap_or_default();
            match kind {
                "declaratives" => self.not_yet(n, name, "has DECLARATIVES", "leave them out"),
                "addressOf" | "dataAddressIdentifier" => self.not_yet(n, name, "has ADDRESS OF", "do it in the program, and pass the data as an argument"),
                "pointerDereference" => self.not_yet(n, name, &format!("has {}", text_of(n)), "do it in the program, and pass the data as an argument"),
                "sectionParameters" => self.not_yet(n, name, "has a section with parameters", "write it as a function of its own"),
                "dataName" | "functionName" => {
                    let is_register = self.outcomes.get(&Rc::as_ptr(n)).is_some_and(|&r| p.references[r].outcome == Outcome::BuiltIn);
                    let register = name_of(n);
                    let is_intrinsic = crate::functions::is_intrinsic(&register);
                    if is_register && (!is_intrinsic || register == "WHEN-COMPILED") && registers.insert(register.clone()) {
                        self.not_yet(n, name, &format!("uses {register}"), "pass the value as an argument, or give it back as the result");
                    }
                }
                _ if n.ancestor("procedureDivision").is_none() && !kind.starts_with("exec") => {}
                _ if !is_statement(n) || n.is_node_named("copyStatement") => {}
                _ if !TAKEN_IN_FUNCTION.contains(&kind) => {
                    // What stands in EXEC SQL has statements of its own.
                    if n.parent().is_some_and(|up| is_inside_exec(&up)) {
                        continue;
                    }
                    let words = text_of(n).to_uppercase();
                    let count = if kind.starts_with("exec") || kind == "nextSentenceStatement" { 2 } else { 1 };
                    let verb = words.split_whitespace().take(count).collect::<Vec<_>>().join(" ");
                    self.not_yet(n, name, &format!("has {verb}"), "do it in the program");
                }
                "stopStatement" if text_of(n).to_uppercase() != "STOP RUN" => {
                    self.not_yet(n, name, &format!("has {}", text_of(n).to_uppercase()), "STOP RUN without a value is taken");
                }
                "exitStatement" => {
                    let words = text_of(n).to_uppercase();
                    let is_program = n.child_named("endpoint").is_some_and(|e| says(&e, "PROGRAM"));
                    if is_program || n.has_child("returningPhrase") {
                        self.not_yet(n, name, &format!("has {words}"), "EXIT FUNCTION and GOBACK end a function, and its value is that of the returning item");
                    }
                }
                "gobackStatement" if text_of(n).to_uppercase() != "GOBACK" => {
                    let words = text_of(n).to_uppercase();
                    self.not_yet(n, name, &format!("has {words}"), "EXIT FUNCTION and GOBACK end a function, and its value is that of the returning item");
                }
                "setStatement" => {
                    let target = own_name(n).and_then(|d| self.outcomes.get(&Rc::as_ptr(&d)).map(|&r| p.references[r].outcome.clone()));
                    let is_taken = matches!(target, Some(Outcome::Resolved(Target { definition: Definition::Index(_) | Definition::Condition(_), .. })) | Some(Outcome::Undefined | Outcome::Ambiguous(_)));
                    let has_address = first_below(n, "addressOf").is_some() || first_below(n, "dataAddressIdentifier").is_some();
                    if !is_taken && !has_address {
                        self.not_yet(n, name, &format!("has {}", text_of(n)), "SET of an index or of a condition is taken");
                    }
                }
                "displayStatement" => {
                    let is_console = |c: &Rc<Tree>| match c.name().unwrap_or_default() {
                        "literal" | "identifier" | "withNoAdvancing" | "end" => true,
                        "uponClause" => c.child_named("environmentName").is_some_and(|e| name_of(&e) == "CONSOLE"),
                        _ => !has_text(c),
                    };
                    if let Some(other) = n.children().iter().filter(|c| c.is_node()).find(|c| !is_console(c)) {
                        self.not_yet(n, name, &format!("has DISPLAY with {}", text_of(other)), "DISPLAY on the console is taken");
                    }
                }
                _ => {}
            }
        }
    }

    // -- a unit which is no function -----------------------------------------

    /// EXIT FUNCTION "must be specified only in a function Procedure Division" (HRLHLHPDF907). A prototype is not taken.
    fn is_no_function(&mut self) {
        let p = &self.model.programs[self.id];
        let mut exits = Vec::new();
        own(&p.node, &mut |n| {
            if n.is_node_named("exitStatement") && n.child_named("endpoint").is_some_and(|e| says(&e, "FUNCTION")) {
                exits.push(n.clone());
            }
        });
        for n in exits {
            self.wrong(&n, ids::FUNCTIONS_PLACE, "EXIT FUNCTION can only stand in a function (HRLHLHPDF907); GOBACK ends a program".into());
        }
        if p.node.has_child("functionPrototype") {
            let name = p.name.clone();
            let node = first_below(&p.node, "functionPrototypeIdParagraph").unwrap_or_else(|| p.node.clone());
            self.not_yet(&node, &name, "is a prototype", "define the function in front of the program");
        }
    }

    /// The entries of REPOSITORY for the functions of the source.
    fn repository(&mut self) {
        let p = &self.model.programs[self.id];
        let mut before: HashSet<String> = HashSet::new();
        let all: Vec<(ProgramId, String)> = self.functions.iter().map(|&f| (f, self.model.programs[f].name.clone())).collect();
        for s in specifiers(p) {
            let names = s.children_named("functionName");
            if names.is_empty() {
                // One which was put behind it is no function here.
                let own = all.iter().find(|(f, n)| *f < self.id && crate::functions::is_intrinsic(n));
                if let Some((_, name)) = own.cloned() {
                    self.not_yet(&s, &name, "beside ALL INTRINSIC", "name the intrinsic functions which the program uses, each with INTRINSIC");
                }
                continue;
            }
            for n in names {
                let name = name_of(&n);
                if !all.iter().any(|(_, f)| *f == name) {
                    continue;
                }
                if says(&s, "INTRINSIC") {
                    self.not_yet(&n, &name, "is named INTRINSIC in REPOSITORY", "leave the entry without INTRINSIC, or give the function another name");
                } else if s.has_child("literal") {
                    self.not_yet(&n, &name, "has AS in REPOSITORY", "name it by the name of FUNCTION-ID");
                } else if !before.insert(name.clone()) {
                    self.found.told.push((self.id, name.clone()));
                    self.not_yet(&n, &name, "is named twice in REPOSITORY", "name it once");
                }
            }
        }
        // A name of the unit which is that of a function it knows.
        for (_, name) in all {
            if !is_known(self.model, self.id, &name) {
                continue;
            }
            let other = p.names.get(&name).into_iter().flatten().find_map(|d| match d {
                Definition::Item(i) => Some((p.items[*i].name_node.clone().unwrap_or_else(|| p.items[*i].node.clone()), "a data item")),
                Definition::Condition(i) => Some((p.conditions[*i].name_node.clone(), "a data item")),
                Definition::Index(i) => Some((p.indexes[*i].name_node.clone(), "a data item")),
                Definition::Constant(i) => Some((p.constants[*i].name_node.clone(), "a constant")),
                Definition::File(i) => Some((p.files[*i].name_node.clone(), "a file")),
                // Below: they have names of their own.
                Definition::Procedure(_) => None,
                Definition::Other(i) => (p.others[*i].kind != "function").then(|| (p.others[*i].name_node.clone(), "something else")),
            });
            let other = other.or_else(|| p.procedures.iter().find(|q| q.name.eq_ignore_ascii_case(&name)).map(|q| (q.name_node.clone(), "a section or paragraph")));
            if let Some((node, what)) = other {
                self.found.told.push((self.id, name.clone()));
                self.not_yet(&node, &name, &format!("has the name of {what}"), "give one of them another name");
            }
        }
    }

    // -- the references ------------------------------------------------------

    fn references(&mut self) {
        let p = &self.model.programs[self.id];
        let mut divisions = Vec::new();
        fn find(node: &Rc<Tree>, out: &mut Vec<Rc<Tree>>) {
            for c in node.children().iter().filter(|c| c.is_node() && !is_unit(c)) {
                if c.is_node_named("procedureDivision") {
                    out.push(c.clone());
                } else {
                    find(c, out);
                }
            }
        }
        find(&p.node, &mut divisions);
        let known: HashSet<String> = scopes(self.model, self.id).flat_map(|i| &self.model.programs[i].others).filter(|o| o.kind == "function").map(|o| o.name.clone()).collect();
        if self.functions.is_empty() && known.is_empty() {
            return;
        }
        let mut sorts = false;
        own(&p.node, &mut |n| sorts |= n.is_node_named("sortStatement") || n.is_node_named("mergeStatement"));
        for d in divisions {
            for c in d.children().iter().filter(|c| c.is_node() && !c.is_node_named("header")) {
                let never = match () {
                    _ if c.is_node_named("declaratives") => Some("in DECLARATIVES".to_string()),
                    _ if sorts => Some("in a program with SORT".to_string()),
                    _ => None,
                };
                self.walk(c, &At { never, ..At::default() }, &known);
            }
        }
    }

    /// The unit of a reference, from the inside out: an object of a relation (the first one with the written subject), the simple condition
    /// under the nearest combinator, the subject or object of a value of `EVALUATE`, or the whole statement.
    fn unit_of(&self, statement: &Rc<Tree>, node: &Rc<Tree>) -> usize {
        let kind = statement.name().unwrap_or_default();
        let has_conditions = matches!(kind, "ifStatement" | "performStatement" | "searchStatement" | "evaluateStatement");
        if let Some(unit) = self.object_unit(node, statement).filter(|_| has_conditions) {
            return unit;
        }
        let direct = |target: &Rc<Tree>, st: &Rc<Tree>| -> Option<Rc<Tree>> {
            let mut at = target.clone();
            loop {
                let p = at.parent()?;
                if Rc::ptr_eq(&p, st) {
                    return Some(at);
                }
                at = p;
            }
        };
        let under_until = {
            let mut under = false;
            let mut at = Some(node.clone());
            while let Some(n) = at {
                if Rc::ptr_eq(&n, statement) {
                    break;
                }
                if n.is_node_named("until") {
                    under = true;
                }
                at = n.parent();
            }
            under
        };
        match kind {
            "ifStatement" => self.atom_unit(node, statement),
            "performStatement" => match under_until {
                true => self.atom_unit(node, statement),
                false => Rc::as_ptr(statement) as usize,
            },
            "searchStatement" => match direct(node, statement).as_ref().is_some_and(|c| c.is_node_named("when")) {
                true => self.atom_unit(node, statement),
                false => Rc::as_ptr(statement) as usize,
            },
            "evaluateStatement" => {
                let Some(top) = direct(node, statement) else { return Rc::as_ptr(statement) as usize };
                if top.is_node_named("subject") {
                    return match self.subject_kind(&top) {
                        SubjectKind::Condition => self.atom_unit(node, statement),
                        _ => Rc::as_ptr(&top) as usize,
                    };
                }
                let object = if top.is_node_named("when") {
                    match direct(node, &top) {
                        Some(o) if o.is_node_named("object") => o,
                        _ => return Rc::as_ptr(statement) as usize,
                    }
                } else {
                    return Rc::as_ptr(statement) as usize;
                };
                let index = top.children_named("object").iter().position(|o| Rc::ptr_eq(o, &object));
                let Some(subject) = index.and_then(|i| statement.children_named("subject").get(i).cloned()) else {
                    return Rc::as_ptr(&object) as usize;
                };
                match self.subject_kind(&subject) {
                    SubjectKind::Condition | SubjectKind::Truth => self.atom_unit(node, statement),
                    SubjectKind::Value => Rc::as_ptr(&object) as usize,
                }
            }
            _ => Rc::as_ptr(statement) as usize,
        }
    }

    /// The unit which a `relationObject` around a reference makes: its own, or for the first object of a relation that of the
    /// written subject. `None` for a reference in no object of a relation.
    fn object_unit(&self, node: &Rc<Tree>, statement: &Rc<Tree>) -> Option<usize> {
        let mut at = Some(node.clone());
        let mut object = None;
        while let Some(n) = at {
            if Rc::ptr_eq(&n, statement) {
                return object.map(|o: Rc<Tree>| Rc::as_ptr(&o) as usize);
            }
            if n.is_node_named("relationCondition") {
                let object = object?;
                let is_first = all_below(&n, "relationObject").first().is_some_and(|f| Rc::ptr_eq(f, &object));
                return Some(if is_first { Rc::as_ptr(&n) as usize } else { Rc::as_ptr(&object) as usize });
            }
            if object.is_none() && n.is_node_named("relationObject") {
                object = Some(n.clone());
            }
            at = n.parent();
        }
        None
    }

    /// The simple-condition atom under the nearest condition combinator.
    fn atom_unit(&self, node: &Rc<Tree>, statement: &Rc<Tree>) -> usize {
        let mut child = node.clone();
        let mut at = Some(node.clone());
        while let Some(n) = at {
            if Rc::ptr_eq(&n, statement) {
                break;
            }
            if is_combinator(&n) {
                return Rc::as_ptr(&child) as usize;
            }
            child = n.clone();
            at = n.parent();
        }
        Rc::as_ptr(statement) as usize
    }

    /// Whether the subject of an `EVALUATE` is `TRUE`/`FALSE`, a condition or a value.
    fn subject_kind(&self, subject: &Rc<Tree>) -> SubjectKind {
        let kids = nodes_of(subject);
        let [inner] = kids.as_slice() else { return SubjectKind::Value };
        if !inner.is_node_named("condition") {
            return SubjectKind::Value;
        }
        if self.parenthesized_value(inner) {
            return SubjectKind::Value;
        }
        match nodes_of(inner).as_slice() {
            [n] if n.is_node_named("true") || n.is_node_named("false") => SubjectKind::Truth,
            [n] if self.is_value_node(n) => SubjectKind::Value,
            _ => SubjectKind::Condition,
        }
    }

    fn parenthesized_value(&self, inner: &Rc<Tree>) -> bool {
        let mut written = match nodes_of(inner).as_slice() {
            [n] if inner.is_node_named("condition") => n.clone(),
            _ => inner.clone(),
        };
        if !written.is_node_named("parenthesizedCondition") {
            return false;
        }
        while written.is_node_named("parenthesizedCondition") {
            let kids = nodes_of(&written);
            let [one] = kids.as_slice() else { return false };
            written = one.clone();
        }
        self.is_value_node(&written)
    }

    fn is_value_node(&self, node: &Rc<Tree>) -> bool {
        if !node.is_node_named("conditionNameCondition") {
            return false;
        }
        let kids = nodes_of(node);
        let [_one] = kids.as_slice() else { return false };
        let Some(name) = first_below(node, "dataName") else { return true };
        let Some(&r) = self.outcomes.get(&Rc::as_ptr(&name)) else { return true };
        !match &self.p().references[r].outcome {
            Outcome::Resolved(Target { definition: Definition::Condition(_), .. }) => true,
            Outcome::Resolved(Target { definition: Definition::Other(i), .. }) => self.p().others[*i].kind == "switch condition",
            _ => false,
        }
    }

    fn walk(&mut self, node: &Rc<Tree>, at: &At, known: &HashSet<String>) {
        if is_unit(node) || !node.is_node() {
            return;
        }
        if is_statement(node) && !at.statement.as_ref().is_some_and(is_inside_exec) {
            let at = At { statement: Some(node.clone()), never: at.never.clone().filter(|n| n == "in DECLARATIVES" || n == "in a program with SORT"), ..At::default() };
            return self.statement(node, &at, known);
        }
        self.inside(node, at, known);
    }

    /// The operands of a statement, but not those of the statements in it.
    fn statement(&mut self, statement: &Rc<Tree>, at: &At, known: &HashSet<String>) {
        let kind = statement.name().unwrap_or_default();
        let receivers = receivers(statement);
        let has_size_error = statement.has_child("onSizeError") || statement.has_child("notOnSizeError");
        let verb = verb_of(statement);
        let is_all_search = statement.children().iter().filter_map(|c| c.token()).any(|t| t.text().eq_ignore_ascii_case("ALL"));
        for c in statement.children().iter().filter(|c| c.is_node()) {
            let mut own = at.clone();
            let name = c.name().unwrap_or_default();
            let what = match kind {
                "evaluateStatement" if matches!(name, "subject" | "when" | "whenOther") => None,
                "evaluateStatement" => Some("in EVALUATE".into()),
                "searchStatement" if name == "when" => match is_all_search {
                    true => Some("in SEARCH ALL, as the number of its tests is not told".into()),
                    false => None,
                },
                "searchStatement" if name == "atEnd" => None,
                "searchStatement" => Some("in SEARCH".into()),
                "performStatement" if name == "until" => None,
                "performStatement" if name == "times" => Some("in PERFORM TIMES".into()),
                "performStatement" if name == "varying" => Some("in PERFORM VARYING FROM".into()),
                "stringStatement" => None,
                _ if !TAKEN_WITH_REFERENCE.contains(&kind) => Some(format!("in {verb}")),
                _ if has_size_error => Some("in a statement with ON SIZE ERROR".into()),
                _ if name == "corresponding" => Some(format!("in {verb} CORRESPONDING")),
                _ => None,
            };
            own.never = own.never.or(what);
            self.operand(c, &own, &receivers, known);
        }
    }

    /// Down to the receivers of the statement, and what is beside them.
    fn operand(&mut self, node: &Rc<Tree>, at: &At, receivers: &[(Rc<Tree>, bool)], known: &HashSet<String>) {
        let is_string = at.statement.as_ref().is_some_and(|s| s.is_node_named("stringStatement"));
        if receivers.iter().any(|(r, _)| Rc::ptr_eq(r, node)) {
            return self.inside(node, &At { is_receiver: true, ..at.clone() }, known);
        }
        let holds_one = |n: &Rc<Tree>| receivers.iter().any(|(r, _)| is_below(r, n));
        if holds_one(node) {
            for c in node.children().iter().filter(|c| c.is_node()) {
                self.operand(c, at, receivers, known);
            }
            return;
        }
        let mut at = at.clone();
        if is_string && at.never.is_none() {
            at.never = Some("in STRING".into());
        }
        self.walk(node, &at, known);
    }

    fn inside(&mut self, node: &Rc<Tree>, at: &At, known: &HashSet<String>) {
        let name = node.name().unwrap_or_default();
        let until = name == "until" && at.never.as_deref() == Some("in PERFORM VARYING FROM");
        let at = &if until { At { never: None, ..at.clone() } } else { at.clone() };
        let children = || node.children().into_iter().filter(|c| c.is_node()).collect::<Vec<_>>();
        let Some(w) = written(node) else {
            let around = match name {
                "referenceModifier" => Some("in a reference modification".to_string()),
                "lengthOf" | "byteLengthOf" => Some("in LENGTH OF".into()),
                "numericLiteral" => Some("in LENGTH OF".into()),
                // A name alone as the subject or an object of `EVALUATE` parses as that of a condition, and is a value.
                "conditionName" if !is_evaluate_value(node) => Some("as the name of a condition".into()),
                "conditionName" => None,
                _ if at.around.is_none() && at.statement.is_some() && !TAKEN_AROUND.contains(&name) && !name.is_empty() && at.never.is_none() && !is_statement(node) && !holds_statements(node) => {
                    at.statement.as_ref().map(|s| format!("in {} of {}", text_of(node).split_whitespace().next().unwrap_or_default(), verb_of(s)))
                }
                _ => None,
            };
            let of_receiver = if at.is_receiver && name == "referenceModifier" { Some("in the reference modification of a receiver") } else { at.of_receiver };
            let is_receiver = at.is_receiver && name != "referenceModifier";
            let at = At { around: around.or_else(|| at.around.clone()), of_receiver, is_receiver, ..at.clone() };
            for c in children() {
                self.walk(&c, &at, known);
            }
            return;
        };
        let function = self.function_of(node, &w, known);
        let is_named = known.contains(&w.name);
        if is_named && function.is_none() && self.is_told_missing(node, &w) {
            return;
        }
        if let Some(function) = function {
            self.reference(node, &w, function, at);
        }
        let around = match () {
            _ if function.is_some() => Some(format!("in an argument of {}", w.name)),
            _ if node.is_node_named("qualifiedDataName") => Some("in a subscript".to_string()),
            _ => Some(format!("in an argument of the intrinsic function {}", w.name)),
        };
        let of_receiver = if at.is_receiver && node.is_node_named("qualifiedDataName") && function.is_none() { Some("in the subscript of a receiver") } else { at.of_receiver };
        for c in children() {
            if matches!(c.name(), Some("dataName" | "functionName" | "qualifier")) {
                continue;
            }
            let around = if c.is_node_named("referenceModifier") { Some("in a reference modification".to_string()) } else { around.clone() };
            self.walk(&c, &At { around, of_receiver, is_receiver: false, ..at.clone() }, known);
        }
    }

    /// The function which a reference names, or `None` for anything else. A name which has to stand in REPOSITORY is told.
    fn function_of(&mut self, node: &Rc<Tree>, w: &Written, known: &HashSet<String>) -> Option<ProgramId> {
        let front = self.functions.iter().copied().filter(|&f| f <= self.id && self.model.programs[f].name == w.name).last();
        if known.contains(&w.name) {
            return front;
        }
        let any = self.functions.iter().any(|&f| self.model.programs[f].name == w.name);
        if !any {
            return None;
        }
        let is_entcobol = self.p().settings.mf_dialect == "ENTCOBOL";
        let is_intrinsic = crate::functions::is_intrinsic(&w.name);
        let name = &w.name;
        if is_entcobol && w.has_keyword {
            if is_intrinsic {
                self.not_yet(node, name, "has the name of an intrinsic function", &format!("write REPOSITORY. FUNCTION {name}. in the configuration section, if the function of the source is meant"));
                return None;
            }
            if front.is_none() {
                self.is_behind(node, name);
            }
            return front;
        }
        // Without an entry it is the intrinsic function, or an item of the unit.
        if is_intrinsic || !w.has_keyword && node.is_node_named("qualifiedDataName") && !self.is_undefined(&w.name_node) {
            return None;
        }
        let word = if w.has_keyword || !is_entcobol { String::new() } else { format!(", or write FUNCTION in front of {name}, as DIALECT\"ENTCOBOL\" takes it so (qve1742953075164)") };
        let text = format!(
            "{name} is a function of this source, but REPOSITORY does not name it, which it has to (HRLHLHCLANU013): write CONFIGURATION SECTION. REPOSITORY. FUNCTION {name}. in the environment division{word}"
        );
        self.found.told.push((self.id, name.clone()));
        self.wrong(node, ids::FUNCTIONS_NAME, text);
        None
    }

    fn is_undefined(&self, name: &Rc<Tree>) -> bool {
        self.outcomes.get(&Rc::as_ptr(name)).is_none_or(|&r| self.p().references[r].outcome == Outcome::Undefined)
    }

    fn is_behind(&mut self, node: &Rc<Tree>, name: &str) {
        // With a prototype in front it may stand behind (HRLHLHPDFX08); the prototype is what is not taken yet (`is_no_function`).
        if self.model.programs.iter().any(|p| p.node.has_child("functionPrototype") && p.name == name) {
            self.found.told.push((self.id, name.to_string()));
            return;
        }
        let text = format!("the function {name} is defined behind this program; it has to stand in front of it in the source (HRLHLHPDF206): move FUNCTION-ID to END FUNCTION {name} there");
        self.found.told.push((self.id, name.to_string()));
        self.wrong(node, ids::FUNCTIONS_NAME, text);
    }

    /// A name of REPOSITORY which no unit in front has. Whether something was told.
    fn is_told_missing(&mut self, node: &Rc<Tree>, w: &Written) -> bool {
        if self.functions.iter().any(|&f| self.model.programs[f].name == w.name) {
            self.is_behind(node, &w.name);
            return true;
        }
        if crate::functions::is_intrinsic(&w.name) || self.model.programs.iter().any(|p| p.node.has_child("functionPrototype") && p.name == w.name) {
            return false;
        }
        // An item of the unit which has the name is one.
        let is_item = self.outcomes.get(&Rc::as_ptr(&w.name_node)).is_some_and(|&r| {
            matches!(self.p().references[r].outcome, Outcome::Resolved(Target { program, definition: Definition::Other(o) }) if self.model.programs[program].others[o].kind != "function")
                || matches!(self.p().references[r].outcome, Outcome::Resolved(Target { definition: Definition::Item(_) | Definition::Procedure(_) | Definition::Constant(_), .. }))
        });
        if !is_item {
            self.not_yet(node, &w.name, "is named in REPOSITORY and not defined in the source, and the external repository is not built", "put its definition in front of the program, as by COPY");
        }
        !is_item
    }

    /// One reference: its place, then its arguments.
    fn reference(&mut self, node: &Rc<Tree>, w: &Written, function: ProgramId, at: &At) {
        let Some(statement) = at.statement.clone() else { return };
        let name = &w.name;
        if at.is_receiver {
            let text = format!("the function {name} is a receiver here, which a function must not be (HRLHLHCLANU045F004): store into an item");
            self.wrong(node, ids::FUNCTIONS_PLACE, text);
            return;
        }
        let refused_before = self.found.refused.len() + self.found.issues.len();
        if function == self.id {
            self.not_yet(node, name, "refers to itself, and so has several activations at once", "write it as a loop");
        } else if let Some(what) = at.of_receiver {
            self.not_yet(node, name, what, REMEDY);
        } else if let Some(what) = &at.never {
            self.not_yet(node, name, what, REMEDY);
        } else if let Some(what) = &at.around {
            self.not_yet(node, name, what, REMEDY);
        }
        let arguments = self.arguments(node, w, function);
        self.result(node, w, function, &statement, refused_before);
        let unit = self.unit_of(&statement, node);
        self.found.activations.push((self.id, Activation { node: node.clone(), statement, function, name: name.clone(), arguments, modifier: w.modifier.clone(), can_call: false, computes_only: false, unit }));
    }

    /// The class of the result where it stands.
    fn result(&mut self, node: &Rc<Tree>, w: &Written, function: ProgramId, statement: &Rc<Tree>, refused_before: usize) {
        let f = &self.model.programs[function];
        let is_number = header(f).returning.and_then(|(_, i)| i).is_some_and(|i| f.is_number(i));
        if !is_number || self.found.refused.len() + self.found.issues.len() != refused_before {
            return;
        }
        if w.modifier.is_some() {
            self.not_yet(node, &w.name, "with a reference modifier, and a numeric result", REMEDY);
        } else if statement.is_node_named("displayStatement") {
            let text = format!(
                "not supported: DISPLAY of the function {}, which gives a number: a numeric function \"can only be used in an arithmetic expression\" (HRLHLHCLANU045F004); {REMEDY}",
                w.name
            );
            self.found.refused.push((self.id, node.clone(), text));
        }
    }

    fn arguments(&mut self, node: &Rc<Tree>, w: &Written, function: ProgramId) -> Vec<Argument> {
        let f = &self.model.programs[function];
        let header = header(f);
        let name = &w.name;
        if header.parameters.is_empty() && (w.has_bracket || w.modifier.is_some()) {
            self.not_yet(node, name, "with a bracket, as it has no parameters", "write the name alone");
            return Vec::new();
        }
        if w.arguments.is_empty() && w.modifier.is_some() {
            self.not_yet(node, name, "with a reference modifier, and no arguments", REMEDY);
        }
        if w.arguments.len() > header.parameters.len() {
            let extra = w.arguments[header.parameters.len()].clone();
            self.not_yet(&extra, name, "has more arguments than parameters", "leave out those which have none");
        }
        let mut out = Vec::new();
        for (a, q) in w.arguments.iter().zip(&header.parameters) {
            let Some(parameter) = q.item else { continue };
            let is_taken = kind_refused(f, parameter).is_none() && !q.by_value;
            if let Some(way) = self.argument(a, name, function, q, parameter, is_taken) {
                out.push(Argument { node: a.clone(), way, parameter });
            } else {
                // The others would be given to the wrong parameters.
                break;
            }
        }
        out
    }

    /// How an argument is passed. `is_taken`: whether the gate takes the parameter; if not, the argument is only looked at.
    fn argument(&mut self, a: &Rc<Tree>, name: &str, function: ProgramId, q: &Parameter, parameter: ItemId, is_taken: bool) -> Option<Way> {
        let f = &self.model.programs[function];
        let is_number = f.is_number(parameter);
        let written_as = |n: &Rc<Tree>| text_of(n).to_uppercase();
        let one = alone(a);
        let kind = one.name().unwrap_or_default();
        if a.is_node_named("omitted") {
            self.not_yet(a, name, "with OMITTED as argument", "leave out the last arguments, or give a value which stands for none");
            return None;
        }
        let is_literal = matches!(kind, "literal" | "literalValue" | "numericLiteral" | "alphanumericLiteral" | "figurativeConstant" | "zero" | "integerLiteral" | "decimal" | "integer" | "numeric" | "nationalStringLiteral")
            || a.has_child("literal") && first_below(a, "lengthOf").is_none();
        let has_length_of = ["LENGTH", "ADDRESS"].iter().any(|w| written_as(&one).split_whitespace().next() == Some(w)) && !one.is_node_named("identifier");
        if has_length_of {
            self.not_yet(a, name, &format!("with {} as argument", text_of(a)), "MOVE it to an item, and give the item");
            return None;
        }
        if is_literal {
            let text = written_as(&one);
            // H"0A" and B"1" are numbers.
            let is_text = text.contains(['"', '\'']) && !["H\"", "H'", "B\"", "B'"].iter().any(|n| text.starts_with(n)) || ["SPACE", "SPACES", "HIGH-VALUE", "HIGH-VALUES", "LOW-VALUE", "LOW-VALUES", "QUOTE", "QUOTES"].contains(&text.as_str());
            if is_text && is_number && is_taken {
                self.wrong(a, ids::FUNCTIONS_ARGUMENT, format!("{} is no number, and the parameter {} of {name} is one ({}): it cannot be computed for it (HRLHLHPDF620S005); give a number", text_of(a), q.name, description(&f.items[parameter])));
                return None;
            }
            return Some(Way::Content);
        }
        if !one.is_node_named("identifier") {
            // An arithmetic expression, or `X - 1` in the place of a subscript.
            let is_expression = first_below(a, "expression").is_some() || first_below(a, "term").is_some() || first_below(a, "factor").is_some() || a.has_child("relativeSubscript") || first_below(a, "nested").is_some() || first_below(a, "neg").is_some() || first_below(a, "pos").is_some();
            if text_of(a).to_uppercase() == "ALL" {
                self.not_yet(a, name, "with ALL in an argument", "give one item");
                return None;
            }
            if !is_expression {
                self.not_yet(a, name, &format!("with {} as argument", text_of(a)), "MOVE it to an item, and give the item");
                return None;
            }
            if !is_number && is_taken {
                self.wrong(a, ids::FUNCTIONS_ARGUMENT, format!("{} is an arithmetic expression, and the parameter {} of {name} is no number ({}): it cannot be computed for it (HRLHLHPDF620S005); MOVE it to an item described as the parameter, and give that", text_of(a), q.name, description(&f.items[parameter])));
                return None;
            }
            return Some(Way::Content);
        }
        // An item, a function, or what has a name without being an item.
        let Some(w) = first_below(&one, "qualifiedDataName").filter(|_| one.has_child("identifier_format2")) else {
            let is_function = one.has_child("identifier_format1") || one.has_child("functionWithoutKeyword");
            if !is_function {
                self.not_yet(a, name, &format!("with {} as argument", text_of(a)), "MOVE it to an item, and give the item");
                return None;
            }
            return Some(Way::Content);
        };
        let Some(data_name) = w.child_named("dataName") else { return None };
        let own = name_of(&data_name);
        if own == "CONTENT-OF" {
            self.found.told.push((self.id, own.clone()));
            self.not_yet(a, name, "with CONTENT-OF", "MOVE it to an item, and give the item");
            return None;
        }
        let outcome = self.outcomes.get(&Rc::as_ptr(&data_name)).map(|&r| self.model.programs[self.id].references[r].outcome.clone());
        let target = match outcome {
            Some(Outcome::Resolved(t)) => t,
            Some(Outcome::BuiltIn) if crate::functions::is_intrinsic(&own) => return Some(Way::Content),
            Some(Outcome::BuiltIn) => {
                self.not_yet(a, name, &format!("with {own} as argument"), "MOVE it to an item, and give the item");
                return None;
            }
            // The name has an issue.
            _ => return None,
        };
        let owner = &self.model.programs[target.program];
        let item = match target.definition {
            Definition::Item(i) => i,
            Definition::Constant(_) => return Some(Way::Content),
            Definition::Other(o) if owner.others[o].kind == "function" || owner.others[o].kind == "intrinsic function" => return Some(Way::Content),
            _ => {
                self.not_yet(a, name, &format!("with {own} as argument, which is no data item"), "SET an item to it, and give the item");
                return None;
            }
        };
        if one.descendant(&["identifier_format2", "referenceModifier"]).is_some() {
            self.not_yet(a, name, &format!("with {} as argument", text_of(&one)), "MOVE the part to an item, and give the item");
            return None;
        }
        if w.children_named("subscript").iter().any(|s| text_of(s).to_uppercase() == "ALL") {
            self.not_yet(a, name, "with ALL in an argument", "give one element");
            return None;
        }
        let i = &owner.items[item];
        let record = &owner.items[owner.record_of(item)];
        if is_taken && i.node.has_child("anyLengthClause") && !f.items[parameter].node.has_child("anyLengthClause") {
            let text = format!(
                "{own} has ANY LENGTH, and the parameter {} of {name} has not, which an argument BY REFERENCE needs (HRLHLHPDF620S004); MOVE it to an item described as the parameter, and give that",
                q.name
            );
            self.wrong(a, ids::FUNCTIONS_ARGUMENT, text);
            return None;
        }
        if is_taken && !crate::prototypes::has_same_definition(self.model, (target.program, item), (function, parameter), true) {
            // What has no layout has an issue of its own.
            let text = format!(
                "{own} is described as {}, and the parameter {} of {name} as {}: an argument BY REFERENCE has the PICTURE, USAGE, SIGN, JUSTIFIED and BLANK clauses of its parameter (HRLHLHPDF620S004); {}",
                description(i),
                q.name,
                description(&f.items[parameter]),
                if is_number && owner.is_number(item) { "give an expression, as in (X + 0), or MOVE it to an item described as the parameter" } else { "MOVE it to an item described as the parameter, and give that" }
            );
            self.wrong(a, ids::FUNCTIONS_ARGUMENT, text);
            return None;
        }
        let place = match record.section {
            _ if record.external => Some(" but EXTERNAL"),
            _ if target.program != self.id => Some(" of this program"),
            _ if record.global => Some(" but GLOBAL"),
            Section::WorkingStorage => None,
            Section::Linkage => Some(" but in LINKAGE"),
            Section::File => Some(" but in the FILE SECTION"),
            _ => Some(""),
        };
        if let Some(place) = place {
            self.not_yet(a, name, &format!("with {own} as argument, which is not in WORKING-STORAGE{place}"), "MOVE it to an item of WORKING-STORAGE, and give that");
            return None;
        }
        Some(Way::Reference)
    }
}

/// Whether `node` stands in `around`, or is it.
pub fn is_below(node: &Rc<Tree>, around: &Rc<Tree>) -> bool {
    let mut at = Some(node.clone());
    while let Some(n) = at {
        if Rc::ptr_eq(&n, around) {
            return true;
        }
        at = n.parent();
    }
    false
}

/// Whether a node is an EXEC statement, or in one.
fn is_inside_exec(node: &Rc<Tree>) -> bool {
    let is_exec = |n: &Tree| n.name().is_some_and(|n| n.starts_with("exec") && n.ends_with("Statement"));
    let mut at = Some(node.clone());
    while let Some(n) = at {
        if is_exec(&n) {
            return true;
        }
        at = n.parent();
    }
    false
}

fn holds_statements(node: &Rc<Tree>) -> bool {
    matches!(node.name(), Some("nestedStatements" | "statement" | "thenBranch" | "elseBranch" | "sentence" | "paragraph" | "section")) || node.children().iter().any(|c| c.is_node_named("nestedStatements"))
}

/// The child nodes, without empty ones.
fn nodes_of(node: &Rc<Tree>) -> Vec<Rc<Tree>> {
    node.children().into_iter().filter(|c| c.is_node() && has_text(c)).collect()
}

/// The condition combinators under which a simple condition is a unit of its own.
fn is_combinator(node: &Rc<Tree>) -> bool {
    matches!(
        node.name(),
        Some(
            "condition"
                | "disjunction"
                | "conjunction"
                | "negation"
                | "parenthesizedCondition"
                | "abbreviatedDisjunction"
                | "abbreviatedConjunction"
                | "abbreviatedNegation"
        )
    )
}

/// Whether a `conditionName` is all of a subject or of an object of `EVALUATE`, also behind NOT or in parentheses.
fn is_evaluate_value(node: &Rc<Tree>) -> bool {
    let mut at = node.parent().filter(|p| p.is_node_named("conditionNameCondition")).and_then(|p| p.parent());
    while let Some(n) = at {
        match n.name() {
            Some("subject" | "object") => return true,
            Some("condition" | "negation" | "parenthesizedCondition") if nodes_of(&n).len() == 1 => at = n.parent(),
            _ => return false,
        }
    }
    false
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SubjectKind {
    Truth,
    Condition,
    Value,
}

/// An object of `EVALUATE` without the parentheses around it, and whether it had them: the grammar has `(` object `)`.
pub fn without_parentheses(object: &Rc<Tree>) -> (Rc<Tree>, bool) {
    let mut inner = object.clone();
    let mut opened = false;
    loop {
        let kids = nodes_of(&inner);
        match kids.as_slice() {
            [one] if one.is_node_named("object") => (inner, opened) = (one.clone(), true),
            _ => return (inner, opened),
        }
    }
}

/// The node of an object which is a partial expression: one which begins with a relational operator, or a sign or class condition
/// without its operand (HRLHLHPDF903, syntax rule 7). A class-name alone is one too, which only the lowering can tell.
pub fn partial_expression(object: &Rc<Tree>) -> Option<Rc<Tree>> {
    match nodes_of(object).as_slice() {
        [n] if matches!(n.name(), Some("relationObject" | "abbreviatedDisjunction" | "abbreviatedConjunction" | "abbreviatedNegation" | "abbreviatedSignCondition" | "abbreviatedClassCondition")) => Some(n.clone()),
        _ => None,
    }
}
