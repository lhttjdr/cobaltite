//! [MF] CONSTANT, REDEFINES and names of level 78 where the pages forbid them (design/data-descriptions.md, "Constants, REDEFINES and
//! names of level 78 which the pages forbid"). What is told here is an error of the program, so nothing of it runs.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_rules::unspecified::registry;

use crate::build::name_of_item;
use crate::constant_expressions::{entries_in, items_measured, named_item, names_in};
use crate::overlaps::{bytes, is_whole};
use crate::picture::Category;
use crate::syntax::{counts, first_below, is_unit, name_of, text_of};
use crate::uses::{access, path, Access, Use};
use crate::{ids, Certainty, DataItem, Definition, ItemId, Model, Outcome, Program, ProgramId, Section, Usage};

/// What is wrong, and where.
struct Found {
    id: &'static str,
    node: Rc<Tree>,
    text: String,
    /// The point of the registry which decides whether it is an error.
    point: Option<&'static str>,
}

impl Found {
    fn new(id: &'static str, node: &Rc<Tree>, text: String) -> Found {
        Found { id, node: node.clone(), text, point: None }
    }

    fn of_point(point: &'static str, id: &'static str, node: &Rc<Tree>, text: String) -> Found {
        Found { id, node: node.clone(), text, point: Some(point) }
    }
}

fn is_for(p: &Program) -> bool {
    p.settings.rules.forbids_constants_which_change() && !p.settings.acu && !p.is_object
}

/// Tells one thing at a node: a second one there is dropped. Beside a gap nothing is sure, as the missing text can have what is
/// asked for, and no point is asked.
fn tell(p: &mut Program, has_gap: bool, found: Found) {
    const OURS: [&str; 3] = [ids::DATA_CONSTANT_ITEM, ids::DATA_LEVEL_78, ids::DATA_REDEFINES];
    if p.issues.iter().any(|i| OURS.contains(&i.id) && Rc::ptr_eq(&i.node, &found.node)) {
        return;
    }
    let Found { id, node, text, point } = found;
    if has_gap || !p.gaps.is_empty() {
        return p.issue(Certainty::Unsure, id, &node, text);
    }
    let policy = &p.settings.rules.unspecified;
    let decided = match point {
        None => return p.issue(Certainty::Sure, id, &node, text),
        Some("UDT073") => registry().decide("UDT073", policy).noted(),
        Some("UDT074") => registry().decide("UDT074", policy).noted(),
        Some("UDT075") => registry().decide("UDT075", policy).noted(),
        Some(code) => unreachable!("{code} is no point of these rules"),
    };
    // With a value the program does what it does without the rule.
    if let Err(refusal) = decided {
        p.issue(Certainty::Sure, id, &node, refusal.with(&text));
    }
}

/// Whether the source has an entry for the item: not one which its type gives it, nor one which is made up.
fn is_written(item: &DataItem) -> bool {
    item.copy_of.is_none() && item.node.is_node_named("dataDescriptionEntry")
}

/// CONSTANT is a word of the entry, and no clause. It is none in a comment within the entry, nor right behind the level-number of an
/// entry without a name: there it is the name, as it is no reserved word without ISO2002 (HRLHLHARES01U005).
fn is_constant(item: &DataItem) -> bool {
    if !item.node.is_node_named("dataDescriptionEntry") {
        return false;
    }
    let has_name = item.node.has_child("entryName");
    let words = item.node.child_tokens();
    let is_word = |t: &&cobaltite_core::data::TokenRef| counts(t);
    let is_first = |t: &cobaltite_core::data::TokenRef| {
        let children = item.node.children();
        let behind = children.iter().filter(|c| !c.is_node_named("levelNumber")).find(|c| c.is_node() || c.token().is_some_and(|t| counts(&t)));
        behind.and_then(|c| c.token()).is_some_and(|first| first.text() == t.text())
    };
    words.iter().filter(is_word).any(|t| t.text().eq_ignore_ascii_case("CONSTANT") && (has_name || !is_first(t)))
}

/// All items in a group in the order of the source, without level 66 and what Pro*COBOL makes of VARYING.
fn below(p: &Program, id: ItemId) -> Vec<ItemId> {
    let mut out = Vec::new();
    for &c in &p.items[id].children {
        if p.items[c].level != 66 && !p.items[c].is_varying_part() {
            out.push(c);
            out.extend(below(p, c));
        }
    }
    out
}

/// The item and the groups around it, the nearest one first.
fn with_groups(p: &Program, id: ItemId) -> impl Iterator<Item = ItemId> + '_ {
    std::iter::successors(Some(id), |&i| p.items[i].parent)
}

// -- the descriptions alone --------------------------------------------------

/// Once the items are laid out: what CONSTANT cannot be on, REDEFINES behind other storage, and what a level 78 measures.
pub(crate) fn check(p: &mut Program) {
    if !is_for(p) {
        return;
    }
    let mut found = Vec::new();
    for id in (0..p.items.len()).filter(|&i| is_written(&p.items[i])) {
        found.extend(constant_entry(p, id));
        found.extend(redefinition(p, id));
    }
    measured_too_early(p, &mut found);
    for f in found {
        tell(p, false, f);
    }
}

/// CONSTANT beside what the page excludes, and REDEFINES of an item with CONSTANT.
fn constant_entry(p: &Program, id: ItemId) -> Option<Found> {
    const PAGE: &str = "GUID-7F6B6B3B";
    let item = &p.items[id];
    let name = name_of_item(item);
    let at_entry = |text: String| Some(Found::new(ids::DATA_CONSTANT_ITEM, &item.node, text));
    if let Some(of) = item.redefines.map(|r| &p.items[r]).filter(|r| is_constant(r)) {
        let text = format!("{name} cannot redefine {}, which is described with CONSTANT ({PAGE}): leave out one of the two clauses", name_of_item(of));
        return at_entry(text);
    }
    if !is_constant(item) {
        return None;
    }
    let of_entry = if item.level != 1 {
        Some(("it is not of level 01", "describe it at level 01, or leave CONSTANT out"))
    } else if item.node.has_child("threadLocalClause") {
        Some(("it has THREAD-LOCAL", "leave CONSTANT out"))
    } else if item.node.ancestor("threadLocalStorageSection").is_some() {
        Some(("it is in the THREAD-LOCAL-STORAGE SECTION", "leave CONSTANT out"))
    } else if !matches!(item.section, Section::WorkingStorage | Section::Linkage) {
        Some(("it is not in the WORKING-STORAGE or LINKAGE SECTION", "describe it there, or leave CONSTANT out"))
    } else if item.node.has_child("redefinesClause") {
        Some(("it has REDEFINES", "leave out one of the two clauses"))
    } else {
        None
    };
    if let Some((why, what)) = of_entry {
        return at_entry(format!("{name} cannot have CONSTANT, as {why} ({PAGE}): {what}"));
    }
    let (why, page, what) = std::iter::once(id).chain(below(p, id)).find_map(|part| unfit_part(p, id, part))?;
    at_entry(format!("{name} cannot have CONSTANT, as {why} ({page}): {what}"))
}

/// Why `part`, the item `id` with CONSTANT or one in it, does not let it have CONSTANT; the page, and what to do.
fn unfit_part(p: &Program, id: ItemId, part: ItemId) -> Option<(String, &'static str, &'static str)> {
    const PAGE: &str = "GUID-7F6B6B3B";
    let item = &p.items[part];
    let is_itself = part == id;
    let name = name_of_item(item);
    let is_elementary = below(p, part).is_empty();
    let who = if is_itself { "it".to_string() } else { format!("{name} in it") };
    let of = |what: &str| if is_itself { format!("its {what}") } else { format!("the {what} of {name} in it") };
    if item.node.has_child("externalFormClause") {
        return Some((format!("{who} has EXTERNAL-FORM"), PAGE, "leave CONSTANT out"));
    }
    if let Some(usage) = excluded_usage(&item.usage).filter(|_| is_elementary) {
        return Some((format!("{} is {usage}", of("USAGE")), PAGE, "leave CONSTANT out"));
    }
    let is_boolean = item.usage == Usage::Bit || item.picture.as_ref().is_some_and(|x| x.category == Category::Boolean);
    if is_elementary && is_boolean {
        return Some((format!("{} is that of a boolean item", of("picture")), PAGE, "describe it with PIC X, or leave CONSTANT out"));
    }
    if let Some(index) = p.indexes.iter().find(|x| x.item == part) {
        return Some((format!("{who} has the index-name {}", index.name), PAGE, "leave INDEXED BY out and use a subscript"));
    }
    // The page of the clause of a later edition has the sentence among its general rules.
    if item.occurs.is_some() && with_groups(p, part).skip(1).any(|g| p.items[g].occurs.is_some()) {
        return Some((format!("{who} is a table in a table"), "bfc1742953038379", "describe it as one table, as one level of OCCURS is allowed"));
    }
    let has_value = with_groups(p, part).any(|i| p.items[i].value_clause.is_some());
    if is_elementary && !has_value && needs_value(p, id, part) {
        return Some((format!("{who} has no VALUE"), PAGE, "give it VALUE, or leave CONSTANT out"));
    }
    None
}

/// The word for the USAGE of floating point or of "any pointer type" (HRLHLHPDF40Q), which an item with CONSTANT cannot have.
/// `Usage::is_pointer` has only those with the storage of an address.
fn excluded_usage(usage: &Usage) -> Option<&str> {
    const POINTERS: [&str; 8] =
        ["POINTER-32", "FUNCTION-POINTER", "PROGRAM-POINTER", "EVENT-POINTER", "MONITOR-POINTER", "MUTEX-POINTER", "SEMAPHORE-POINTER", "THREAD-POINTER"];
    match usage {
        Usage::Float => Some("COMP-1"),
        Usage::Double | Usage::Decimal => Some("COMP-2"),
        Usage::Pointer => Some("POINTER"),
        Usage::ProcedurePointer => Some("PROCEDURE-POINTER"),
        Usage::Other(text) => text.split_whitespace().next().filter(|w| POINTERS.contains(w)),
        _ => None,
    }
}

/// Whether the page asks for VALUE: not for EXTERNAL, which excludes it (HRLHLHPDF409), in the Linkage Section, for a TYPEDEF, and for
/// an item with a type, which can have none (HRLHLHPDF40P, HRLHLHPDF40Q).
fn needs_value(p: &Program, record: ItemId, part: ItemId) -> bool {
    let k = &p.items[record];
    let has_type = with_groups(p, part).any(|i| p.items[i].type_of.is_some());
    k.section == Section::WorkingStorage && !k.external && !k.is_type() && !has_type
}

/// REDEFINES with an entry between it and its object which defines new character positions (HRLHLHPDF40K).
fn redefinition(p: &Program, id: ItemId) -> Option<Found> {
    let item = &p.items[id];
    let clause = item.node.child_named("redefinesClause")?;
    let target = item.redefines?;
    if item.section == Section::Communication {
        return None;
    }
    let file = p.items[target].file;
    let defines_storage = |x: &DataItem| {
        let is_beside = x.parent == item.parent && x.section == item.section;
        // The records of a file redefine each other.
        let is_of_same_file = x.parent.is_none() && file.is_some() && x.file == file;
        is_beside && x.level != 66 && !x.node.has_child("redefinesClause") && !x.is_type() && !is_of_same_file
    };
    let between = p.items.get(target + 1..id)?.iter().find(|x| defines_storage(x))?;
    let (name, of, other) = (name_of_item(item), name_of_item(&p.items[target]), name_of_item(between));
    if item.section == Section::Linkage && item.parent.is_none() {
        let text = format!(
            "not supported: {name} redefines {of}, and the record {other} of the LINKAGE SECTION is between the two (HRLHLHPDF40K): put {name} right behind {of}"
        );
        return Some(Found::of_point("UDT074", ids::DATA_REDEFINES, &clause, text));
    }
    let text = format!("{name} cannot redefine {of}, as {other}, which is between the two, has storage of its own (HRLHLHPDF40K): put {name} right behind {of}");
    Some(Found::new(ids::DATA_REDEFINES, &clause, text))
}

/// LENGTH, SIZE and START in a level 78 of an item which is described later, or of a group which is not complete (HRLHLHPDF40R).
fn measured_too_early(p: &Program, found: &mut Vec<Found>) {
    let clauses: Vec<_> = p.constants.iter().filter_map(|c| Some((c, written_expression(c)?))).collect();
    if clauses.is_empty() {
        return;
    }
    let mut entries = Vec::new();
    entries_in(&p.node, &mut entries);
    let places: HashMap<*const Tree, usize> = entries.iter().enumerate().map(|(i, e)| (Rc::as_ptr(e), i)).collect();
    let place = |node: &Rc<Tree>| places.get(&Rc::as_ptr(node)).copied();
    for (constant, clause) in clauses {
        let Some(here) = place(&constant.node) else { continue };
        for (word, name) in items_measured(&clause) {
            let Some(named) = named_item(p, &name) else { continue };
            // What a type gives an item is where that item is written.
            let written = with_groups(p, named.item).find(|&i| is_written(&p.items[i]));
            let Some((item, there)) = written.and_then(|i| Some((i, place(&p.items[i].node)?))) else { continue };
            let text = if there > here {
                format!("{} has {word} OF {name}, which is described only after it (HRLHLHPDF40R): put the level 78 behind {name}", constant.name)
            } else if word != "START" && named.item == item && is_incomplete(p, item, &entries[there + 1..here]) {
                format!(
                    "{} has {word} OF {name}, a group which is not complete there (HRLHLHPDF40R): put the level 78 behind the next item of the same or a lower level number, or describe such an item between the two",
                    constant.name
                )
            } else {
                continue;
            };
            found.push(Found::new(ids::DATA_LEVEL_78, &constant.node, text));
            break;
        }
    }
}

/// The value of a level 78 entry. The constant of a directive has none.
fn written_expression(constant: &crate::Constant) -> Option<Rc<Tree>> {
    constant.node.child_named("constantValueClause").filter(|_| constant.node.is_node_named("constantEntry"))
}

/// Whether more items of the group can follow behind the entries `between`: "the appearance of another data item with the same or
/// lower level number" completes it. Nothing can follow in a group whose items all come from its type (HRLHLHPDF40Q).
fn is_incomplete(p: &Program, group: ItemId, between: &[Rc<Tree>]) -> bool {
    let level = |n: u32| if n == 77 { 1 } else { n };
    let own = level(p.items[group].level);
    let completes = |entry: &Rc<Tree>| {
        let number = entry.child_named("levelNumber").and_then(|n| text_of(&n).trim().parse().ok());
        entry.is_node_named("dataDescriptionEntry") && number.is_some_and(|n: u32| !matches!(n, 66 | 88) && level(n) <= own)
    };
    below(p, group).iter().any(|&i| is_written(&p.items[i])) && !between.iter().any(completes)
}

// -- constants before their entries ------------------------------------------

/// The nodes of a program in the order of the source, without those of the programs in it.
fn nodes_of(unit: &Rc<Tree>) -> Vec<Rc<Tree>> {
    fn walk(node: &Rc<Tree>, out: &mut Vec<Rc<Tree>>) {
        for c in node.children().into_iter().filter(|c| c.is_node() && !is_unit(c)) {
            out.push(c.clone());
            walk(&c, out);
        }
    }
    let mut out = vec![unit.clone()];
    walk(unit, &mut out);
    out
}

/// A constant is described before it is used (HRLHLHCLANU014F005): once the names are resolved, and the constants of XDs checked.
pub(crate) fn names_before_their_entries(model: &mut Model) {
    for id in 0..model.programs.len() {
        let p = &model.programs[id];
        if !is_for(p) || !p.constants.iter().any(|c| c.node.is_node_named("constantEntry")) {
            continue;
        }
        let (found, clauses) = used_too_early(model, id);
        // The missing text of a program around can have a constant of the name.
        let has_gap = std::iter::successors(p.parent, |&i| model.programs[i].parent).any(|i| !model.programs[i].gaps.is_empty());
        let p = &mut model.programs[id];
        // The other issues of such a PICTURE would only say that it is wrong.
        let is_in = |n: &Rc<Tree>| std::iter::successors(Some(n.clone()), |n| n.parent()).any(|n| clauses.contains(&Rc::as_ptr(&n)));
        if !clauses.is_empty() {
            p.issues.retain(|i| !is_in(&i.node));
        }
        let is_within = |n: &Rc<Tree>, around: &Rc<Tree>| std::iter::successors(Some(n.clone()), |n| n.parent()).any(|n| Rc::ptr_eq(&n, around));
        for f in found {
            // A constant of another place than the XD it is used in has to be described there (HRLHLHXMLS16), and not before it.
            let is_of_xd = p.issues.iter().any(|i| i.id == ids::DATA_XD_CONSTANT && is_within(&i.node, &f.node));
            if !is_of_xd {
                tell(p, has_gap, f);
            }
        }
    }
}

/// What is told, and the PICTURE clauses in which it is.
fn used_too_early(model: &Model, id: ProgramId) -> (Vec<Found>, HashSet<*const Tree>) {
    let p = &model.programs[id];
    let nodes = nodes_of(&p.node);
    let places: HashMap<*const Tree, usize> = nodes.iter().enumerate().map(|(i, n)| (Rc::as_ptr(n), i)).collect();
    let place = |node: &Rc<Tree>| places.get(&Rc::as_ptr(node)).copied();
    // Whether the name has entries, and all are behind `here` or are the one there. A constant of a directive is before all.
    let is_later = |name: &str, here: usize| {
        let mut all = p.constants.iter().filter(|c| c.name == name).peekable();
        all.peek().is_some() && all.all(|c| c.node.is_node_named("constantEntry") && place(&c.node).is_some_and(|there| there >= here))
    };
    let told = |name: &str, node: &Rc<Tree>, what: &str| {
        Found::new(ids::DATA_LEVEL_78, node, format!("{name} is used before it has been described (HRLHLHCLANU014F005): {what}"))
    };
    let mut found = Vec::new();
    for r in &p.references {
        let Outcome::Resolved(target) = &r.outcome else { continue };
        let Definition::Constant(c) = target.definition else { continue };
        // A constant in ASSIGN has its own refusal (HRLHLHPDF209).
        if target.program != id || r.node.ancestor("assignClause").is_some() {
            continue;
        }
        let entry = &p.constants[c].node;
        let is_behind = place(entry).zip(place(&r.node)).is_some_and(|(there, here)| there > here);
        if is_behind && entry.is_node_named("constantEntry") {
            found.push(told(&r.name, &r.node, what_to_do(&r.node)));
        }
    }
    let mut clauses = HashSet::new();
    for (here, clause) in nodes.iter().enumerate().filter(|(_, n)| n.is_node_named("pictureClause")) {
        let Some(string) = first_below(clause, "pictureString") else { continue };
        let text = name_of(&string);
        // Before the entry a constant of a program around has the name.
        if let Some(name) = names_in_picture(&text).into_iter().find(|n| is_later(n, here) && !is_given_around(model, id, n)) {
            found.push(told(name, &string, what_to_do(&string)));
            clauses.insert(Rc::as_ptr(clause));
        }
    }
    for constant in &p.constants {
        let Some((clause, here)) = written_expression(constant).zip(place(&constant.node)) else { continue };
        if let Some(name) = names_in(&clause).into_iter().find(|n| is_later(n, here)) {
            let is_own = name == constant.name;
            let what = if is_own { format!("write a value which does not need {name}") } else { what_to_do(&constant.node).to_string() };
            found.push(told(&name, &constant.node, &what));
        }
    }
    (found, clauses)
}

/// The names in the parentheses of a picture, as in `X(LEN)`.
fn names_in_picture(text: &str) -> Vec<&str> {
    let inside = text.split('(').skip(1).filter_map(|rest| rest.split_once(')')).map(|(inside, _)| inside.trim());
    inside.filter(|n| n.parse::<u64>().is_err()).collect()
}

/// Whether a program around has a constant of the name which this one can use.
fn is_given_around(model: &Model, id: ProgramId, name: &str) -> bool {
    let mut around = std::iter::successors(model.programs[id].parent, |&i| model.programs[i].parent).map(|i| &model.programs[i]);
    around.any(|p| p.constants.iter().any(|c| (c.global || p.is_object) && c.name == name))
}

fn what_to_do(node: &Rc<Tree>) -> &'static str {
    if node.ancestor("environmentDivision").is_some() {
        "write its value here, as no level 78 entry can stand before the ENVIRONMENT DIVISION"
    } else if node.ancestor("fileSection").is_some() {
        "write its value here, or put its level 78 entry in a WORKING-STORAGE SECTION before the FILE SECTION"
    } else {
        "put its level 78 entry before this one, or write its value here"
    }
}

// -- what the statements do with constants -----------------------------------

/// An item whose TYPEDEF has CONSTANT.
struct OfType {
    item: ItemId,
    /// The name of the type.
    name: String,
    /// The type is a group: the point UDT075.
    is_group: bool,
}

/// The constants of a program.
struct Constants {
    /// The items of level 01 with the word.
    records: HashSet<ItemId>,
    by_type: Vec<OfType>,
}

impl Constants {
    fn of(model: &Model, p: &Program) -> Constants {
        if !is_for(p) {
            return Constants { records: HashSet::new(), by_type: Vec::new() };
        }
        let records = (0..p.items.len()).filter(|&i| p.items[i].parent.is_none() && is_constant(&p.items[i])).collect();
        let of_type = |item: ItemId| {
            let ty = constant_type(model, &p.items[item])?;
            Some(OfType { item, name: name_of_item(ty).to_string(), is_group: ty.is_group() })
        };
        Constants { records, by_type: (0..p.items.len()).filter_map(of_type).collect() }
    }

    fn is_empty(&self) -> bool {
        self.records.is_empty() && self.by_type.is_empty()
    }

    fn type_of(&self, item: ItemId) -> Option<&OfType> {
        self.by_type.iter().find(|t| t.item == item)
    }

    /// The item is a constant by its own entry or by that of an elementary type.
    fn has(&self, item: ItemId) -> bool {
        self.records.contains(&item) || self.type_of(item).is_some_and(|t| !t.is_group)
    }
}

/// The TYPEDEF with CONSTANT which an item has by its USAGE, also through another type.
fn constant_type<'m>(model: &'m Model, item: &DataItem) -> Option<&'m DataItem> {
    let of = |(program, item): (ProgramId, ItemId)| model.programs.get(program).map(|p| &p.items[item]);
    let first = item.type_of.or_else(|| item.copy_of.and_then(of).and_then(|i| i.type_of));
    std::iter::successors(first.and_then(of), |t| t.type_of.and_then(of)).find(|t| t.is_type() && is_constant(t))
}

/// In which program something is told, and whether that of the item has a gap.
type Told = (ProgramId, bool, Found);

/// Once the uses are known: a constant which a statement gives a value, or whose address it gives away or sets.
pub(crate) fn check_uses(model: &mut Model) {
    let constants: Vec<Constants> = model.programs.iter().map(|p| Constants::of(model, p)).collect();
    if constants.iter().all(Constants::is_empty) {
        return;
    }
    let mut found: Vec<Told> = Vec::new();
    for (p, of) in model.programs.iter().zip(&constants).filter(|(_, c)| !c.is_empty()) {
        for u in p.uses.iter().filter(|u| gives_value(model, p, u)) {
            found.extend(changed(p, of, u).map(|f| (u.program, !p.gaps.is_empty(), f)));
        }
    }
    addresses(model, &constants, &mut found);
    for (program, has_gap, f) in found {
        tell(&mut model.programs[program], has_gap, f);
    }
}

/// Not the record which READ or RETURN fills: the page forbids "an operand that the statement could modify" (bfc1742953038379) and names
/// neither files nor records, and the statement names the file.
fn gives_value(model: &Model, p: &Program, u: &Use) -> bool {
    if u.implicit && p.items[u.item].file.is_some() {
        return false;
    }
    match u.access {
        Access::Write | Access::Update | Access::ReadWrite => true,
        Access::Any => surely_gives_value(model, p, u),
        Access::Read | Access::Length => false,
    }
}

/// The places where `uses` does not tell what happens, and the page or the statement makes the change certain.
fn surely_gives_value(model: &Model, p: &Program, u: &Use) -> bool {
    if u.implicit {
        return false;
    }
    let statement = path(&u.node).into_iter().next();
    let is_in = |name: &str| statement.as_ref().is_some_and(|s| s.is_node_named(name));
    // RETURNING and GIVING.
    if is_in("callStatement") || is_in("invokeStatement") {
        let is_one = |r: &crate::Reference| Rc::ptr_eq(&r.node, &u.node) && matches!(r.outcome, Outcome::Resolved(_));
        return access(&u.node) == Access::Write && model.programs[u.program].references.iter().any(is_one);
    }
    // The contents of the argument are "moved to data-name-1" of USING, if that is not in the Linkage Section (rxe1765796229471,
    // HRLHLHPDF902).
    let is_of_header = || u.step.is_none() && u.node.ancestor("using").is_some_and(|n| n.ancestor("header").is_some());
    (is_in("entryStatement") || is_of_header()) && p.items[u.item].section == Section::WorkingStorage
}

/// Whether the statement names a part of the item with a reference modification.
fn is_part(u: &Use) -> bool {
    std::iter::successors(u.node.parent(), |n| n.parent()).take_while(|n| !n.is_node_named("statement")).any(|n| n.has_child("referenceModifier"))
}

/// For INITIALIZE of a group: the items in it which surely get a value. FILLER, redefinitions and index data items keep theirs
/// (HRLHLHPDF90B). With a phrase which chooses by category `uses` has the items themselves.
fn initialized_in_group(p: &Program, u: &Use) -> Option<Vec<ItemId>> {
    let statement = path(&u.node).into_iter().next().filter(|s| s.is_node_named("initializeStatement") && p.items[u.item].is_group())?;
    Some(crate::initialize::initialized(p, u.item, &statement).into_iter().filter(|(_, is_sure)| *is_sure).map(|(i, _)| i).collect())
}

/// What is told of a constant which gets a value at `u`: the first which holds.
fn changed(p: &Program, constants: &Constants, u: &Use) -> Option<Found> {
    const PAGE: &str = "HRLHLHPDF40Q";
    let (item, name) = (u.item, name_of_item(&p.items[u.item]));
    let record = p.record_of(item);
    let sure = |text: String| Some(Found::new(ids::DATA_CONSTANT_ITEM, &u.node, text));
    if constants.records.contains(&record) {
        let why = if record == item { "it is".to_string() } else { format!("{}, which it is in, is", name_of_item(&p.items[record])) };
        return sure(format!(
            "{name} cannot be given a value, as {why} described with CONSTANT (GUID-7F6B6B3B): leave CONSTANT out, or move {name} to another item and change that"
        ));
    }
    if constants.by_type.is_empty() {
        return None;
    }
    // The items whose storage changes, and those in `item` which change with it.
    let (targets, inside) = match initialized_in_group(p, u) {
        Some(all) => {
            let inside = all.iter().flat_map(|&i| with_groups(p, i).take_while(|&g| g != item)).collect();
            (all, inside)
        }
        None => (vec![item], if is_part(u) { Vec::new() } else { below(p, item) }),
    };
    let own: Vec<_> = if is_whole(p, u) { targets.iter().filter_map(|&i| bytes(p, i)).collect() } else { Vec::new() };
    let shares = |other: ItemId| {
        let Some((its, b)) = bytes(p, other) else { return false };
        other != item && own.iter().any(|(storage, a)| *storage == its && a.0 < b.1 && b.0 < a.1)
    };
    for is_group in [false, true] {
        let of_kind = || constants.by_type.iter().filter(move |t| t.is_group == is_group);
        if let Some(t) = with_groups(p, item).find_map(|i| of_kind().find(|t| t.item == i)) {
            if is_group {
                let what = if t.item == item { "it is an item of" } else { "it is in an item of" };
                return Some(of_group_type(u, &format!("{name} is given a value, and {what}"), &t.name));
            }
            return sure(format!(
                "{name} cannot be given a value, as its type {} is described with CONSTANT ({PAGE}): leave CONSTANT out of the type, or move {name} to another item and change that",
                t.name
            ));
        }
        let within = of_kind().find(|t| inside.contains(&t.item));
        let Some(t) = within.or_else(|| of_kind().find(|t| shares(t.item))) else { continue };
        let other = name_of_item(&p.items[t.item]);
        if is_group {
            return Some(of_group_type(u, &format!("{name} is given a value, and {other}, which would change, is an item of"), &t.name));
        }
        let (where_it_is, remedy) = match within {
            Some(_) => ("in it, whose", format!("change the other items of {name}")),
            None => ("which shares its storage and whose", format!("change items beside {other}")),
        };
        let comma = if within.is_some() { "" } else { "," };
        return sure(format!(
            "{name} cannot be given a value, as {other}{comma} {where_it_is} type {} is described with CONSTANT, would change ({PAGE}): leave CONSTANT out of the type, or {remedy}",
            t.name
        ));
    }
    None
}

/// The point UDT075: whether the item of a group type has the CONSTANT of the type.
fn of_group_type(u: &Use, what: &str, name: &str) -> Found {
    let text = format!("not supported: {what} the group type {name}, which is described with CONSTANT (HRLHLHPDF40Q): leave CONSTANT out of the type");
    Found::of_point("UDT075", ids::DATA_CONSTANT_ITEM, &u.node, text)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Sender,
    Receiver,
}

/// Where a name stands in `SET ADDRESS OF receiver TO ADDRESS OF sender`. A name in a subscript or a modifier is only read.
fn side_of_set(node: &Rc<Tree>) -> Option<Side> {
    let path = path(node);
    let second = path.get(1).filter(|_| path[0].is_node_named("setStatement"))?;
    let at = path.iter().position(|n| n.is_node_named("addressOf"))?;
    if path[at..].iter().any(|n| n.is_node_named("subscript") || n.is_node_named("referenceModifier")) {
        return None;
    }
    match at {
        1 => Some(Side::Receiver),
        _ if second.is_node_named("to") => Some(Side::Sender),
        _ => None,
    }
}

/// The address of a constant which another item gets (COBCH1966), and ADDRESS OF a constant which is set: the point UDT073.
fn addresses(model: &Model, constants: &[Constants], found: &mut Vec<Told>) {
    let all = || model.programs.iter().zip(constants).flat_map(|(p, c)| p.uses.iter().map(move |u| (p, c, u)));
    let in_set = all().filter(|(_, _, u)| u.access == Access::Any && !u.implicit).filter_map(|(p, c, u)| Some((side_of_set(&u.node)?, p, c, u)));
    let (senders, receivers): (Vec<_>, Vec<_>) = in_set.partition(|(side, ..)| *side == Side::Sender);
    for &(_, p, of, u) in &senders {
        let name = name_of_item(&p.items[u.item]);
        let record = p.record_of(u.item);
        let why = if of.records.contains(&record) {
            let which = if record == u.item { name.to_string() } else { format!("{}, which it is in,", name_of_item(&p.items[record])) };
            format!("{which} is described with CONSTANT and could")
        } else if let Some(t) = of.type_of(u.item).filter(|t| !t.is_group) {
            format!("its type {} is described with CONSTANT and it could", t.name)
        } else {
            continue;
        };
        let is_open = |c: &Constants, r: &Use| r.program == u.program && r.step == u.step && !c.has(r.item) && c.type_of(r.item).is_none();
        if let Some(&(_, q, _, r)) = receivers.iter().find(|(_, _, c, r)| is_open(c, r)) {
            let to = name_of_item(&q.items[r.item]);
            let text = format!("the address of {name} cannot be given to {to}, as {why} be changed through {to} (COBCH1966): move {name} to another item and take the address of that");
            found.push((u.program, !p.gaps.is_empty() || !q.gaps.is_empty(), Found::new(ids::DATA_CONSTANT_ITEM, &u.node, text)));
        }
    }
    let of_commands = all().filter(|(_, _, u)| u.new_address.is_some());
    for (p, of, u) in receivers.iter().map(|&(_, p, c, u)| (p, c, u)).chain(of_commands).filter(|(_, c, u)| c.has(u.item)) {
        let name = name_of_item(&p.items[u.item]);
        let (who, whose) = match of.type_of(u.item).filter(|_| !of.records.contains(&u.item)) {
            Some(t) => (format!("its type {}", t.name), "the type"),
            None => (name.to_string(), name),
        };
        let text = format!("not supported: the address of {name} is set, and {who} is described with CONSTANT (bfc1742953038379): leave CONSTANT out of {whose}");
        found.push((u.program, !p.gaps.is_empty(), Found::of_point("UDT073", ids::DATA_CONSTANT_ITEM, &u.node, text)));
    }
}
