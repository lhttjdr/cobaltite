//! [MF] Storage which a program gives away, so that what gets it can reach the items beside the one which is named
//! (design/mf-linkage-parts.md, "Check, lint and graph"). Which of them it reaches is not followed.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_rules::libraries::{self, AddressUse, Library};

use crate::calls::{named, resolved, text_in, Argument, Call, Passing};
use crate::syntax::{first_below, is_unit, name_of, own_part, text_of};
use crate::types::{characters_in, integer};
use crate::uses::{invoke_phrase, is_function, keywords_before, measures, member_after, name_of_function, VALUES};
use crate::{first_there, Access, Definition, ItemId, Model, Outcome, Program, ProgramId, Section, Target};

/// An item whose storage a statement of a program gives away.
#[derive(Clone, Debug)]
pub struct Given {
    /// The program which has the item: the one with the statement, or one around it.
    pub owner: ProgramId,
    pub item: ItemId,
    /// The name in the statement.
    pub place: Rc<Tree>,
    pub to: Receiver,
    /// The routine of the library which is proved to stay in the item, or which only sets its address ([`stays_in`], [`sets_address`]). Nothing is given away then, unless a program among
    /// the sources has that name.
    pub kept_by: Option<String>,
}

/// What gets the storage of an item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Receiver {
    /// The programs of a CALL, a LINK or an XCTL; none if their names are not known.
    Programs(Vec<String>),
    /// A section with parameters.
    Section(String),
    /// A function of the user.
    Function(String),
    /// A method, by its name if that is a literal.
    Method(Option<String>),
    /// Whoever has the address, which the statement takes.
    Address,
}

/// One way to the storage of an item, for the words of a remark: through which item, and what gets that. `to` is `None` for its
/// address.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Way {
    pub(crate) item: ItemId,
    pub(crate) name: String,
    pub(crate) to: Option<String>,
    /// See [`Given::kept_by`].
    pub(crate) kept_by: Option<String>,
}

/// The arguments of a CALL, by their places, in which the routine `name` of the library is proved to stay, by the table of
/// `cobaltite_rules::libraries`: its address is not given out, and it uses no more bytes than the item has, which for a number of bytes
/// has to be known before the run. `None` if the table does not have the routine, and for one of SQLLIB in a program without Pro*COBOL, where
/// the run takes its name for that of a program.
pub(crate) fn stays_in(model: &Model, library: Option<Library>, targets: &HashMap<*const Tree, Target>, name: &str, arguments: &[Argument]) -> Option<Vec<usize>> {
    let parameters = libraries::parameters(library, name)?;
    if libraries::executed(library, name).is_none() && !fits_answered(model, name, parameters, arguments) {
        return None;
    }
    let stays = |a: usize| {
        let of = libraries::gives_address(library, name, a).zip(libraries::reaches_behind(library, name, a));
        match of {
            Some((false, None)) => true,
            Some((false, Some(count))) if count.size.is_none() => {
                let bytes = arguments.get(count.argument).and_then(|n| number_before_the_run(model, targets, &n.place));
                bytes.zip(bytes_of(model, targets, &arguments[a].place)).is_some_and(|(bytes, all)| bytes <= all)
            }
            _ => false,
        }
    };
    Some((0..arguments.len()).filter(|&a| stays(a)).collect())
}

/// Whether the run answers a CALL of a routine of SQLLIB or of the unit tests with these arguments: `misused` looks only at those of the
/// libraries. An omitted argument does not count, but for SQLROWIDGET, whose runtime context can be a null address (4-27).
fn fits_answered(model: &Model, name: &str, parameters: &[libraries::Parameter], arguments: &[Argument]) -> bool {
    if !libraries::is_of_sqllib(name) {
        // The length BY VALUE, and the message not (GUID-4F11D926).
        let fits = |(p, a): (&libraries::Parameter, &Argument)| !a.is_omitted && (p.usage == libraries::Usage::Length) == (a.passing == Passing::Value);
        return arguments.len() == parameters.len() && parameters.iter().zip(arguments).all(fits);
    }
    let counts = |a: &&Argument| !a.is_omitted || name.trim().eq_ignore_ascii_case("SQLROWIDGET");
    model.pro_cobol && arguments.iter().filter(counts).count() == parameters.len()
}

/// The number in an argument if it is known before the run: a literal, a constant of level 78, or LENGTH OF an item whose size does not
/// vary.
fn number_before_the_run(model: &Model, targets: &HashMap<*const Tree, Target>, place: &Rc<Tree>) -> Option<u64> {
    if let Some(of) = place.child_named("lengthOf") {
        return bytes_of(model, targets, &of);
    }
    if let Some(literal) = place.child_named("literal") {
        return text_of(&literal).trim().parse().ok();
    }
    match named(targets, &place.child_named("identifier")?)?.1 {
        Target { program, definition: Definition::Constant(i) } => model.programs[program].constants[i].value.trim().parse().ok(),
        _ => None,
    }
}

/// The bytes of the item which a node names, or of the part of it, if they are always the same.
fn bytes_of(model: &Model, targets: &HashMap<*const Tree, Target>, node: &Rc<Tree>) -> Option<u64> {
    let (_, Target { program, definition: Definition::Item(i) }) = named(targets, node)? else { return None };
    let p = &model.programs[program];
    // Of a table without a subscript it is not told here, nor of characters of two bytes with a part.
    if p.is_unbounded(i) || crate::calls::varies(p, i) || p.items[i].occurs.is_some() && first_below(node, "subscript").is_none() {
        return None;
    }
    let size = p.items[i].layout?.size;
    let Some(part) = own_part(node) else { return Some(size) };
    let bounds = part.children_named("arithmeticExpression");
    let [start, length] = bounds.as_slice() else { return None };
    let (start, length) = (integer(start)?, integer(length)?);
    let is_within = characters_in(p, i) == Some(size) && start > 0 && start.saturating_add(length) <= size + 1;
    is_within.then_some(length)
}

/// The routine of the library which gives the item of `ADDRESS OF` an address, or ends the one it has, if the node is such an argument of a
/// CALL which fits the page of the routine: then nothing is given away ([`Given::kept_by`]).
fn sets_address(p: &Program, node: &Rc<Tree>) -> Option<String> {
    address_by_routine(p, node).filter(|(_, of)| matches!(of, AddressUse::Given | AddressUse::Ended)).map(|(name, _)| name)
}

/// The routine of the library which a CALL gives the argument the node is in, and what it does with the address, by its page.
pub(crate) fn address_by_routine(p: &Program, node: &Rc<Tree>) -> Option<(String, AddressUse)> {
    let place = node.ancestor("arg")?;
    p.calls.iter().find_map(|call| {
        let a = call.arguments.iter().flatten().position(|a| Rc::ptr_eq(&a.place, &place))?;
        let name = call.to.first().filter(|_| call.stays_in.is_some())?;
        Some((name.clone(), libraries::parameters(p.library(), name)?.get(a)?.address))
    })
}

/// The arguments of a CALL in which a routine of the library is proved to stay.
fn kept<P>(call: &Call<P>) -> Option<&Vec<usize>> {
    call.stays_in.as_ref().filter(|_| call.to.len() == 1 && !call.by_cics)
}

/// Whether a routine of the library which a CALL goes to is proved to stay in all of its arguments.
pub fn is_kept<P>(call: &Call<P>) -> bool {
    let is_given = |a: &Argument<P>| a.passing == Passing::Reference && !a.is_omitted;
    let mut given = call.arguments.iter().flatten().enumerate().filter(|(_, a)| is_given(a));
    kept(call).is_some_and(|kept| given.all(|(a, _)| kept.contains(&a)))
}

/// For each program: what it gives away, in the order of its text, and whether something in it can leave an item of LINKAGE: a part, or
/// a method, as it is not looked up which one an INVOKE gets. What its CALLs do is only known with the other sources.
pub(crate) fn find(model: &Model) -> Vec<(Vec<Given>, bool)> {
    collect(model, &Program::gives_storage_around_items)
}

/// [IBM, MF] For each program, the storage of its own which a statement of the model gives away, by the first item there ([`first_there`]):
/// what gets it can call this program with it, or keep its address, so that a parameter or an item at an address can be that storage. A
/// routine of the library counts as any program, as one of another source can have its name (design/shared-storage.md, "Given away").
pub fn reachable(model: &Model) -> Vec<BTreeSet<ItemId>> {
    let mut out = vec![BTreeSet::new(); model.programs.len()];
    for (gives, _) in collect(model, &|p| p.settings.overlapping_operands().is_some()) {
        for g in gives {
            let p = &model.programs[g.owner];
            out[g.owner].insert(first_there(p, p.record_of(g.item)));
        }
    }
    for p in model.programs.iter().filter(|p| p.settings.overlapping_operands().is_some()) {
        for (program, item) in of_do_call(p) {
            let owner = &model.programs[program];
            out[program].insert(first_there(owner, owner.record_of(item)));
        }
    }
    out
}

/// Pro*COBOL: the items which WHENEVER ... DO CALL passes. The precompiler writes a CALL for it, which passes its parameters BY REFERENCE
/// (Programmer's Guide 10.2, 8-13). It is the one CALL of COBOL in a statement of another language, which [`walk`] passes by.
fn of_do_call(p: &Program) -> impl Iterator<Item = (ProgramId, ItemId)> + '_ {
    p.references.iter().filter_map(|r| match r.outcome {
        Outcome::Resolved(Target { program, definition: Definition::Item(item) }) if r.node.ancestor("doCall").is_some() => Some((program, item)),
        _ => None,
    })
}

/// [MF] One storage, by the program which has it and its first item: a record with all which redefine it, and all records of a file.
pub type Storage = (ProgramId, ItemId);

/// The storage which an item is in.
pub fn storage_of(model: &Model, program: ProgramId, item: ItemId) -> Storage {
    let p = &model.programs[program];
    (program, first_there(p, p.record_of(item)))
}

/// [MF] What the outermost unit around a unit, or one contained in that, gives away: a program which was called with it, or got its address,
/// can change it later (design/mf-user-functions.md, "What a function which can call reaches").
#[derive(Clone, Debug, Default)]
pub struct Kept {
    pub storages: HashSet<Storage>,
    /// The names of its registers, as RETURN-CODE, which are given away ([`others_given`]).
    pub registers: HashSet<String>,
    /// The indexes of tables, in [`Program::indexes`] of their program.
    pub indexes: HashSet<(ProgramId, usize)>,
}

/// The outermost unit around `id`, and all units contained in that: a GLOBAL item is one storage for them.
pub fn family(model: &Model, id: ProgramId) -> Vec<ProgramId> {
    let outermost = |id: ProgramId| std::iter::successors(Some(id), |&i| model.programs[i].parent).last();
    let own = outermost(id);
    (0..model.programs.len()).filter(|&i| outermost(i) == own).collect()
}

/// See [`Kept`].
pub fn kept_in_family(model: &Model, id: ProgramId) -> Kept {
    let mut out = Kept::default();
    for unit in family(model, id) {
        let p = &model.programs[unit];
        let items = p.gives_away.iter().filter(|g| is_kept_from(model, unit, g)).map(|g| (g.owner, g.item));
        out.storages.extend(items.chain(of_do_call(p)).map(|(program, item)| storage_of(model, program, item)));
        others_given(model, unit, &mut out);
    }
    out
}

/// What a unit gives away that has storage and is no item, so that [`Program::gives_away`] does not have it. These are all kinds of names whose
/// place in the lowering has no item:
/// - an index of a table, by its number;
/// - what has no entry in the source, by its name: the special registers (RETURN-CODE, SORT-RETURN, TALLY, those of JSON, XML and debugging, LIN and
///   COL), the counters of LINAGE and of reports, SUM counters, and the fields of the EIB, the DIB and the SQLCA.
///
/// A file, a condition-name, a constant, a procedure and a mnemonic-name have no storage of their own to give.
///
/// The ways are those of an item, each once: an argument BY REFERENCE of CALL and DO CALL, the COMMAREA of LINK and XCTL, what is after RETURNING or
/// GIVING of a CALL, an argument of PERFORM of a section, of INVOKE and of a method, and ADDRESS OF. A function of the user takes none of them.
fn others_given(model: &Model, unit: ProgramId, out: &mut Kept) {
    let p = &model.programs[unit];
    let targets = resolved(p);
    let of_sections = crate::registers::by_reference(p, &crate::registers::parameterized(p, unit));
    let is_argument = |name: &Rc<Tree>| {
        let mut arguments = p.calls.iter().filter(|c| !c.is_transaction).flat_map(|c| c.arguments.iter().flatten().enumerate().map(move |(a, argument)| (c, a, argument)));
        arguments.any(|(call, a, argument)| {
            let stays = kept(call).is_some_and(|k| k.contains(&a)) && !call.to.iter().any(|name| is_in_source(model, name));
            argument.passing == Passing::Reference && !argument.is_omitted && !stays && crate::user_functions::is_below(name, &argument.place) && is_the_item(name, &argument.place)
        })
    };
    let is_given = |name: &Rc<Tree>| {
        let is_operand = |of: &Rc<Tree>| is_the_item(name, of);
        let invoked = || {
            let statement = name.ancestor("invokeStatement")?;
            let operand = std::iter::successors(Some(name.clone()), |n| n.parent()).find(|n| n.parent().is_some_and(|up| Rc::ptr_eq(&up, &statement)))?;
            let phrase = invoke_phrase(&statement, &operand);
            Some(is_operand(&statement) && matches!(phrase, Some("USING" | "REFERENCE" | "RETURNING" | "GIVING")))
        };
        let address = ["addressOf", "dataAddressIdentifier"].iter().find_map(|n| name.ancestor(n));
        match () {
            _ if name.ancestor("doCall").is_some() => true,
            _ if address.is_some() => address.is_some_and(|a| !gets_address(&a) && !is_compared(&a)),
            _ if name.ancestor("sectionArgument").is_some_and(|a| of_sections.contains_key(&Rc::as_ptr(&a)) && is_operand(&a)) => true,
            _ if name.ancestor("managedArguments").is_some_and(|a| is_operand(&a)) => true,
            _ if name.ancestor("giving").is_some_and(|g| is_operand(&g) && g.parent().is_some_and(|up| up.is_node_named("callStatement"))) => true,
            _ => is_argument(name) || invoked() == Some(true),
        }
    };
    let mut names = Vec::new();
    names_in(&p.node, &mut names);
    for name in names.iter().filter(|n| is_given(n)) {
        match targets.get(&Rc::as_ptr(name)) {
            Some(Target { definition: Definition::Item(_), .. }) => {}
            Some(&Target { program, definition: Definition::Index(i) }) => {
                out.indexes.insert((program, i));
            }
            // A name without storage is never asked for.
            _ => {
                out.registers.insert(register_name(name));
            }
        }
    }
}

/// The names of data in the statements of a unit, and those which have nodes of their own: the counters, and what a command of CICS names.
fn names_in(node: &Rc<Tree>, out: &mut Vec<Rc<Tree>>) {
    for c in node.children().iter().filter(|c| c.is_node() && !is_unit(c)) {
        match c.name().unwrap_or_default() {
            "dataName" | "cobolWord" | "qualifiedLinageCounter" | "qualifiedReportCounter" | "bareHostParameterName" => out.push(c.clone()),
            "dataDivision" | "environmentDivision" => {}
            _ => names_in(c, out),
        }
    }
}

/// `LINAGE-COUNTER` of `LINAGE-COUNTER OF F`.
fn register_name(name: &Rc<Tree>) -> String {
    text_of(name).split_whitespace().next().unwrap_or_default().to_uppercase()
}

/// [MF] Whether a function of the user gives the storage of its parameter `parameter` to a program or takes its address.
pub fn passes_on(model: &Model, function: ProgramId, parameter: ItemId) -> bool {
    let of_parameter = storage_of(model, function, parameter);
    model.programs[function].gives_away.iter().any(|g| storage_of(model, g.owner, g.item) == of_parameter && is_kept_from(model, function, g))
}

/// Whether what gets the storage which the program `unit` gives away can keep its address: a routine of the library which stays in it cannot, and
/// a function of the user only by passing its parameter on. A function stands in front of the units which refer to it, so this ends.
fn is_kept_from(model: &Model, unit: ProgramId, g: &Given) -> bool {
    if g.kept_by.as_ref().is_some_and(|name| !is_in_source(model, name)) {
        return false;
    }
    if !matches!(g.to, Receiver::Function(_)) {
        return true;
    }
    let holds = |argument: &&crate::user_functions::Argument| crate::user_functions::is_below(&g.place, &argument.node);
    let found = model.programs[unit].activations.iter().find_map(|a| a.arguments.iter().find(holds).map(|argument| (a.function, argument)));
    // One which is not known is refused elsewhere.
    found.is_none_or(|(function, argument)| argument.way == crate::user_functions::Way::Reference && (function >= unit || passes_on(model, function, argument.parameter)))
}

/// Whether a program or an entry point of the source has the name, so that a CALL does not go to the routine of the library.
fn is_in_source(model: &Model, name: &str) -> bool {
    model.programs.iter().any(|p| p.name.eq_ignore_ascii_case(name) || p.entries.iter().any(|e| e.name.eq_ignore_ascii_case(name)))
}

/// What the programs give away for which `is_asked` holds, as [`find`] has it.
fn collect(model: &Model, is_asked: &dyn Fn(&Program) -> bool) -> Vec<(Vec<Given>, bool)> {
    let mut out: Vec<(Vec<Given>, bool)> = model.programs.iter().map(|_| (Vec::new(), false)).collect();
    if !model.programs.iter().any(is_asked) {
        return out;
    }
    let mut methods: Vec<Vec<(ProgramId, ItemId, Rc<Tree>)>> = vec![Vec::new(); model.programs.len()];
    for (owner, p) in model.programs.iter().enumerate() {
        for u in p.uses.iter().filter(|u| is_asked(&model.programs[u.program])) {
            if p.items[u.item].section == Section::Linkage && !out[u.program].1 {
                out[u.program].1 = model.programs[u.program].goes_beyond_linkage(p, u);
            }
            if u.in_out && u.step.is_some() || takes_address_for_cics(u) {
                methods[u.program].push((owner, u.item, u.node.clone()));
            }
        }
    }
    for (id, of_uses) in methods.into_iter().enumerate() {
        let p = &model.programs[id];
        if !is_asked(p) {
            continue;
        }
        let targets = resolved(p);
        let (gives, can_leave) = &mut out[id];
        of_calls(p, &targets, gives);
        of_sections(p, id, gives);
        *can_leave |= of_functions(model, p, &targets, gives);
        for (owner, item, place) in of_uses {
            let to = if place.ancestor("execCICSStatement").is_some() { Some(Receiver::Address) } else { method(&place).map(Receiver::Method) };
            gives.extend(to.map(|to| Given { owner, item, place, to, kept_by: None }));
        }
        let mut found = Vec::new();
        walk(&p.node, &mut found);
        for node in found {
            match node.name().unwrap_or_default() {
                _ if node.ancestor("statement").is_none() => {}
                "invokeStatement" => *can_leave = true,
                "managedArguments" => *can_leave |= !is_after_item(&node, &targets),
                "functionName" => *can_leave |= is_of_user(p, &node),
                _ if is_of_program(&node) || gets_address(&node) || is_compared(&node) => {}
                _ => gives.extend(item_named(&targets, &node).map(|(owner, item, place)| Given { owner, item, place, to: Receiver::Address, kept_by: sets_address(p, &node) })),
            }
        }
        if gives.len() > 1 {
            let wanted: HashSet<*const Tree> = gives.iter().map(|g| Rc::as_ptr(&g.place)).collect();
            let mut order = HashMap::new();
            number(&p.node, &wanted, &mut order);
            gives.sort_by_key(|g| order.get(&Rc::as_ptr(&g.place)).copied().unwrap_or(usize::MAX));
        }
    }
    out
}

/// The item which a node names, with its program and its name there: the last one of `G::X`.
fn item_named(targets: &HashMap<*const Tree, Target>, node: &Rc<Tree>) -> Option<(ProgramId, ItemId, Rc<Tree>)> {
    let (name, target) = named(targets, node)?;
    let (name, target) = member_after(&name).and_then(|last| Some((last.clone(), *targets.get(&Rc::as_ptr(&last))?))).unwrap_or((name, target));
    match target.definition {
        Definition::Item(item) => Some((target.program, item, name)),
        _ => None,
    }
}

/// The arguments of CALL by reference, its item after RETURNING, and the COMMAREA of LINK and XCTL. START and RETURN pass a copy.
fn of_calls(p: &Program, targets: &HashMap<*const Tree, Target>, out: &mut Vec<Given>) {
    for call in p.calls.iter().filter(|c| !c.is_transaction) {
        let kept = kept(call);
        for (a, argument) in call.arguments.iter().flatten().enumerate() {
            let name = match call.by_cics {
                true => argument.place.child_named("cobolWord").filter(|w| targets.contains_key(&Rc::as_ptr(w))),
                false => argument.name.clone().filter(|n| is_the_item(n, &argument.place)),
            };
            let kept_by = call.to.first().filter(|_| kept.is_some_and(|k| k.contains(&a))).cloned();
            let found = name.and_then(|n| item_named(targets, &n));
            out.extend(found.map(|(owner, item, place)| Given { owner, item, place, to: Receiver::Programs(call.to.clone()), kept_by }));
        }
        let returned = call.returned.as_ref().and_then(|n| item_named(targets, n));
        out.extend(returned.map(|(owner, item, place)| Given { owner, item, place, to: Receiver::Programs(call.to.clone()), kept_by: None }));
    }
}

/// The arguments of PERFORM which a section gets by reference.
fn of_sections(p: &Program, id: ProgramId, out: &mut Vec<Given>) {
    let sections = crate::registers::parameterized(p, id);
    if sections.is_empty() {
        return;
    }
    let given = crate::registers::by_reference(p, &sections);
    for r in &p.references {
        let Outcome::Resolved(Target { program, definition: Definition::Item(item) }) = r.outcome else { continue };
        let Some(argument) = r.node.ancestor("sectionArgument") else { continue };
        let Some(&section) = given.get(&Rc::as_ptr(&argument)) else { continue };
        if is_the_item(&r.node, &argument) && member_after(&r.node).is_none() {
            out.push(Given { owner: program, item, place: r.node.clone(), to: Receiver::Section(p.procedures[section].name.clone()), kept_by: None });
        }
    }
}

/// The arguments of the functions of the user, which get an item by reference (HRLHLHDPF602) and a copy of an expression. Whether the
/// parameter is BY VALUE is not looked at. Gives whether a statement has the name of such a function where a table could be: which
/// function that gets is not looked up. The names which can only be those of functions are looked at in [`find`].
fn of_functions(model: &Model, p: &Program, targets: &HashMap<*const Tree, Target>, out: &mut Vec<Given>) -> bool {
    let mut is_used = false;
    let is_in_text = |n: &Rc<Tree>| n.ancestor("statement").is_some() && !EMBEDDED.iter().any(|e| n.ancestor(e).is_some());
    for r in p.references.iter().filter(|r| is_in_text(&r.node)) {
        let Outcome::Resolved(t) = r.outcome else { continue };
        is_used |= is_function(model, &t);
        let Definition::Item(item) = t.definition else { continue };
        let Some((name, is_certain)) = name_of_function(&r.node) else { continue };
        let is_given = if is_certain { is_of_user(p, &name) } else { targets.get(&Rc::as_ptr(&name)).is_some_and(|t| is_function(model, t)) };
        if is_given {
            out.push(Given { owner: t.program, item, place: r.node.clone(), to: Receiver::Function(name_of(&name)), kept_by: None });
        }
    }
    is_used
}

/// Whether the name of a function is that of one of the user, and not of an intrinsic one or of a section which is used as one: that
/// gets copies, as BY REFERENCE is refused there (GUID-B798A606).
fn is_of_user(p: &Program, name: &Rc<Tree>) -> bool {
    let text = name_of(name);
    let is_section = || p.procedures.iter().any(|x| x.is_section && x.name == text);
    !crate::functions::is_intrinsic(&text) && !(name.parent().is_some_and(|f| f.is_node_named("functionWithoutKeyword")) && is_section())
}

/// Whether a name in an argument is what is passed, and not one of its subscripts or qualifiers, or in an expression.
fn is_the_item(name: &Rc<Tree>, argument: &Rc<Tree>) -> bool {
    const OTHERS: [&str; 6] = ["qualifier", "addressOf", "dataAddressIdentifier", "pointedAt", "lengthOf", "byteLengthOf"];
    let around = std::iter::successors(name.parent(), |n| n.parent()).take_while(|n| !Rc::ptr_eq(n, argument));
    !measures(name) && !around.into_iter().any(|n| VALUES.iter().chain(&OTHERS).any(|k| n.is_node_named(k)))
}

/// The method which gets an item, if one does: its name if that is a literal, `Some(None)` for another one.
fn method(place: &Rc<Tree>) -> Option<Option<String>> {
    let literal = |n: Rc<Tree>| text_in(crate::text_of(&n).trim());
    let around = std::iter::successors(place.parent(), |n| n.parent()).take_while(|n| !n.is_node_named("statement"));
    for n in around {
        if n.is_node_named("managedArguments") || n.is_node_named("index") {
            // `OB::"M"(A)`.
            let name = n.parent().filter(|up| up.is_node_named("memberAccess")).and_then(|up| up.child_named("memberName"));
            return Some(name.and_then(literal));
        }
        if n.is_node_named("invokeStatement") {
            let children = n.children();
            let mut before = children.iter().take_while(|c| !c.token().is_some_and(|w| ["USING", "RETURNING", "GIVING"].iter().any(|k| w.text().eq_ignore_ascii_case(k))));
            return Some(before.find(|c| c.is_node_named("literal")).cloned().and_then(literal));
        }
    }
    None
}

/// Whether a use is `ADDRESS OF` an item in a command of CICS which only takes the address, as `ADDRESS SET(P) USING(ADDRESS OF A)`.
/// FREEMAIN ends the storage at the address.
fn takes_address_for_cics(u: &crate::Use) -> bool {
    if u.access != Access::Any || u.new_address.is_some() || u.argument.is_some() || u.node.ancestor("execCICSStatement").is_none() {
        return false;
    }
    if u.node.ancestor("cicsStatement").and_then(|s| s.child_named("command")).is_some_and(|c| name_of(&c) == "FREEMAIN") {
        return false;
    }
    let Some(value) = u.node.parent() else { return false };
    let before = value.children().into_iter().take_while(|c| !Rc::ptr_eq(c, &u.node)).filter(|c| c.is_node()).map(|c| name_of(&c));
    let words: Vec<String> = before.collect();
    matches!(&words[..], [.., address, of] if address == "ADDRESS" && of == "OF") || words.last().is_some_and(|w| w == "ADDRESS")
}

/// The statements of another language, whose trees have nodes of the same names, as `functionName` of NVL in SQL. Which items a command
/// of CICS gives away its uses tell.
const EMBEDDED: [&str; 5] = ["execSQLStatement", "execCICSStatement", "execDLIStatement", "execHTMLStatement", "execTextDataStatement"];

/// The nodes of a program which [`find`] looks at, but not those of the programs in it.
fn walk(node: &Rc<Tree>, out: &mut Vec<Rc<Tree>>) {
    for c in node.children() {
        if !c.is_node() || is_unit(&c) || EMBEDDED.iter().any(|e| c.is_node_named(e)) {
            continue;
        }
        if ["invokeStatement", "managedArguments", "addressOf", "dataAddressIdentifier", "functionName"].iter().any(|n| c.is_node_named(n)) {
            out.push(c.clone());
        }
        walk(&c, out);
    }
}

/// The place of each of `wanted` in the text.
fn number(node: &Rc<Tree>, wanted: &HashSet<*const Tree>, out: &mut HashMap<*const Tree, usize>) {
    for c in node.children() {
        if out.len() == wanted.len() {
            return;
        }
        if c.is_node() && !is_unit(&c) {
            if wanted.contains(&Rc::as_ptr(&c)) {
                out.insert(Rc::as_ptr(&c), out.len());
            }
            number(&c, wanted, out);
        }
    }
}

/// Whether the parentheses have the subscripts of an item, as in `SELF::T(I)`, and not the arguments of a method.
fn is_after_item(arguments: &Rc<Tree>, targets: &HashMap<*const Tree, Target>) -> bool {
    let Some(owner) = arguments.parent() else { return false };
    let before = owner.children().into_iter().take_while(|c| !Rc::ptr_eq(c, arguments)).filter(|c| c.is_node()).last();
    let name = before.and_then(|b| if owner.is_node_named("memberAccess") || targets.contains_key(&Rc::as_ptr(&b)) { Some(b) } else { first_below(&b, "dataName") });
    name.and_then(|n| targets.get(&Rc::as_ptr(&n)).copied()).is_some_and(|t| matches!(t.definition, Definition::Item(_) | Definition::Condition(_)))
}

/// `ADDRESS OF PROGRAM`, where an item only has the name.
fn is_of_program(node: &Rc<Tree>) -> bool {
    let is_word = |c: &Rc<Tree>| c.token().is_some_and(|t| ["PROGRAM", "PROCEDURE", "FUNCTION"].iter().any(|w| t.text().eq_ignore_ascii_case(w)));
    node.children().iter().any(is_word)
}

/// Whether `ADDRESS OF` an item is only compared (HRLHLHPDF60E): in a condition, but not in an argument there.
fn is_compared(node: &Rc<Tree>) -> bool {
    let around = std::iter::successors(node.parent(), |n| n.parent()).take_while(|n| !["statement", "argument", "subscript", "managedArguments"].iter().any(|k| n.is_node_named(k)));
    around.into_iter().any(|n| n.is_node_named("condition"))
}

/// Whether `ADDRESS OF` an item gets an address: before TO, UP or DOWN in SET, after TO in MOVE, and after RETURNING or GIVING. Its own is not taken then.
fn gets_address(node: &Rc<Tree>) -> bool {
    let mut at = node.clone();
    while let Some(up) = at.parent().filter(|n| !n.is_node_named("statement")) {
        match up.name().unwrap_or_default() {
            "to" | "up" | "down" | "sending" | "sectionArgument" | "managedArgument" => return false,
            "setStatement" | "moveStatement" | "giving" => return true,
            "invokeStatement" => return matches!(invoke_phrase(&up, &at), Some("GIVING" | "RETURNING")),
            "sectionArguments" => return keywords_before(&up, &at).ends_with(" RETURNING"),
            _ => at = up,
        }
    }
    false
}

/// The ways to the storage of the items of each program, in the order of the text.
pub(crate) fn ways(model: &Model) -> Vec<Vec<Way>> {
    let mut out: Vec<Vec<Way>> = model.programs.iter().map(|_| Vec::new()).collect();
    for g in model.programs.iter().flat_map(|p| &p.gives_away) {
        let receivers = match &g.to {
            Receiver::Programs(names) if names.is_empty() => vec![Some("the called program".to_string())],
            Receiver::Programs(names) => names.iter().cloned().map(Some).collect(),
            Receiver::Section(name) | Receiver::Function(name) => vec![Some(name.clone())],
            Receiver::Method(Some(name)) => vec![Some(format!("the method \"{name}\""))],
            Receiver::Method(None) => vec![Some("the invoked method".to_string())],
            Receiver::Address => vec![None],
        };
        let name = model.programs[g.owner].items[g.item].name.clone().unwrap_or_default();
        for to in receivers {
            let way = Way { item: g.item, name: name.clone(), to, kept_by: g.kept_by.clone() };
            if !out[g.owner].contains(&way) {
                out[g.owner].push(way);
            }
        }
    }
    out
}

/// What stands behind the text of a remark on an item which can be reached in these ways, in their order: the first two, with the first
/// two receivers of each.
pub(crate) fn unless<'a>(ways: impl Iterator<Item = &'a Way>) -> String {
    let mut entries: Vec<(&Way, Vec<&str>)> = Vec::new();
    for way in ways {
        let at = entries.iter().position(|(w, _)| w.item == way.item && w.to.is_none() == way.to.is_none());
        let at = at.unwrap_or_else(|| {
            entries.push((way, Vec::new()));
            entries.len() - 1
        });
        let to = way.to.as_deref().filter(|to| !entries[at].1.contains(to));
        entries[at].1.extend(to);
    }
    let texts: Vec<String> = entries
        .iter()
        .take(2)
        .map(|(way, to)| match &to[..] {
            [] => format!("the address of {}", way.name),
            [one] => format!("{}, which {one} gets", way.name),
            [one, two] => format!("{}, which {one} or {two} gets", way.name),
            [one, two, ..] => format!("{}, which {one}, {two} or others gets", way.name),
        })
        .collect();
    match entries.len() {
        0 => String::new(),
        1 | 2 => format!(", unless it is reached through {}", texts.join(", or ")),
        _ => format!(", unless it is reached through {}, or in another way", texts.join(", or ")),
    }
}

// -- which bytes -------------------------------------------------------------

/// The most runs of bytes which are looked at for one item. With more, its bytes count as not known.
const MOST_RUNS: u64 = 4096;

/// The bytes of all occurrences of an item in its record, in their order. `None` if they are not known.
fn runs(p: &Program, item: ItemId) -> Option<Vec<(u64, u64)>> {
    let own = p.items[item].layout?;
    if own.moves || own.assumed || own.bits.is_some() || p.is_unbounded(item) {
        return None;
    }
    let mut runs = vec![(own.offset, own.offset + own.size)];
    // The tables around it, from the inner one on, with the item itself.
    for table in std::iter::successors(Some(item), |&i| p.items[i].parent).filter(|&i| p.items[i].occurs.is_some()) {
        let entry = p.items[table].layout.filter(|_| !p.is_unbounded(table))?;
        // The elements stand next to each other.
        if matches!(runs[..], [(from, to)] if to - from == entry.size) {
            runs = vec![(runs[0].0, runs[0].0 + entry.total())];
            continue;
        }
        if (runs.len() as u64).saturating_mul(entry.occurrences) > MOST_RUNS {
            return None;
        }
        runs = (0..entry.occurrences).flat_map(|n| runs.iter().map(move |&(from, to)| (from + n * entry.size, to + n * entry.size)).collect::<Vec<_>>()).collect();
    }
    Some(runs)
}

/// The items of the storage of one which share no byte with it, in the order of the source: those which something can only reach beside
/// it. Where the bytes are not known the item is one of them, unless one of the two is in the other.
pub fn beside(p: &Program, item: ItemId) -> Vec<ItemId> {
    let root = |i: ItemId| first_there(p, p.record_of(i));
    let of = root(item);
    let own = runs(p, item);
    (0..p.items.len()).filter(|&i| root(i) == of && !shares(p, (item, &own), i)).collect()
}

/// Whether two items of one storage have a byte in common, as far as that is known.
pub(crate) fn share_byte(p: &Program, a: ItemId, b: ItemId) -> bool {
    shares(p, (a, &runs(p, a)), b)
}

fn shares(p: &Program, (a, own): (ItemId, &Option<Vec<(u64, u64)>>), b: ItemId) -> bool {
    let is_in = |inner: ItemId, outer: ItemId| std::iter::successors(Some(inner), |&i| p.items[i].parent).any(|i| i == outer);
    if is_in(a, b) || is_in(b, a) {
        return true;
    }
    let (Some(own), Some(other)) = (own, runs(p, b)) else { return false };
    let (mut i, mut k) = (0, 0);
    while let (Some(x), Some(y)) = (own.get(i), other.get(k)) {
        if x.0 < y.1 && y.0 < x.1 {
            return true;
        }
        if x.1 <= y.0 { i += 1 } else { k += 1 }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn way(item: ItemId, name: &str, to: Option<&str>) -> Way {
        Way { item, name: name.to_string(), to: to.map(str::to_string), kept_by: None }
    }

    /// The table "The words" of design/mf-linkage-parts.md (LKP-133).
    #[test]
    fn words_of_the_ways() {
        let words = |ways: &[Way]| unless(ways.iter());
        let (a_to_t, a_to_u, b_to_u) = (way(1, "A", Some("T")), way(1, "A", Some("U")), way(2, "B", Some("U")));
        assert_eq!(words(&[]), "");
        assert_eq!(words(&[a_to_t.clone()]), ", unless it is reached through A, which T gets");
        assert_eq!(words(&[a_to_t.clone(), a_to_u.clone(), a_to_t.clone()]), ", unless it is reached through A, which T or U gets");
        assert_eq!(words(&[a_to_t.clone(), a_to_u, way(1, "A", Some("V"))]), ", unless it is reached through A, which T, U or others gets");
        assert_eq!(words(&[a_to_t.clone(), b_to_u.clone()]), ", unless it is reached through A, which T gets, or B, which U gets");
        assert_eq!(words(&[way(1, "A", None)]), ", unless it is reached through the address of A");
        assert_eq!(words(&[a_to_t, b_to_u, way(1, "A", None)]), ", unless it is reached through A, which T gets, or B, which U gets, or in another way");
    }
}
