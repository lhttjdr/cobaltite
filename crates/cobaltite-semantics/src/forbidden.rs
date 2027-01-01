//! [MF] CONSTANT, REDEFINES, VALUE, EXTERNAL and names of level 78 where the pages forbid them (design/data-descriptions.md, "Constants, REDEFINES
//! and names of level 78 which the pages forbid"). What is told here is an error of the program, so nothing of it runs.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_rules::libraries::AddressUse;
use cobaltite_rules::unspecified::registry;

use crate::build::name_of_item;
use crate::constant_expressions::{entries_in, items_measured, named_item, names_in};
use crate::flow::StepKind;
use crate::given::address_by_routine;
use crate::overlaps::{bytes, is_whole};
use crate::picture::Category;
use crate::pointer_coercion::gets_address;
use crate::syntax::{counts, first_below, is_unit, name_of, text_of};
use crate::uses::{access, path, Access, Use};
use crate::{ids, Certainty, DataItem, Definition, ItemId, Model, Outcome, Program, ProgramId, Section, Target, Usage};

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
/// asked for, and no point is asked. Gives whether the registry has a value for the point, so that nothing is told.
fn tell(p: &mut Program, has_gap: bool, found: Found) -> bool {
    const OURS: [&str; 5] = [ids::DATA_CONSTANT_ITEM, ids::DATA_LEVEL_78, ids::DATA_REDEFINES, ids::DATA_VALUE_PLACE, ids::DATA_EXTERNAL_PLACE];
    if p.issues.iter().any(|i| OURS.contains(&i.id) && Rc::ptr_eq(&i.node, &found.node)) {
        return false;
    }
    let Found { id, node, text, point } = found;
    if has_gap || !p.gaps.is_empty() {
        p.issue(Certainty::Unsure, id, &node, text);
        return false;
    }
    let policy = &p.settings.rules.unspecified;
    let decided = match point {
        None => {
            p.issue(Certainty::Sure, id, &node, text);
            return false;
        }
        Some("UDT073") => registry().decide("UDT073", policy).noted(),
        Some("UDT074") => registry().decide("UDT074", policy).noted(),
        Some("UDT075") => registry().decide("UDT075", policy).noted(),
        Some("UDT077") => registry().decide("UDT077", policy).noted(),
        Some(code) => unreachable!("{code} is no point of these rules"),
    };
    match decided {
        Err(refusal) => {
            p.issue(Certainty::Sure, id, &node, refusal.with(&text));
            false
        }
        Ok(_) => true,
    }
}

/// Whether the source has an entry for the item: not one which its type gives it, nor one which is made up.
fn is_written(item: &DataItem) -> bool {
    item.copy_of.is_none() && item.node.is_node_named("dataDescriptionEntry")
}

/// CONSTANT is a word of the entry, and no clause node. It is none in a comment within the entry, nor right behind the level-number of an
/// entry without a name: there it is the name, which comes first (HRLHLHPDF402, HRLHLHPDF408), as the word is not reserved without ISO2002
/// (HRLHLHARES01U005). The parser takes it for the clause.
fn is_constant(item: &DataItem) -> bool {
    if !item.node.is_node_named("dataDescriptionEntry") {
        return false;
    }
    behind_level_number(item).filter(is_word_constant).count() > usize::from(has_constant_for_a_name(item))
}

/// The entry has CONSTANT right behind its level-number.
fn has_constant_for_a_name(item: &DataItem) -> bool {
    item.node.is_node_named("dataDescriptionEntry") && behind_level_number(item).next().as_ref().is_some_and(is_word_constant)
}

fn is_word_constant(c: &Rc<Tree>) -> bool {
    c.token().is_some_and(|t| t.text().eq_ignore_ascii_case("CONSTANT"))
}

fn behind_level_number(item: &DataItem) -> impl Iterator<Item = Rc<Tree>> {
    item.node.children().into_iter().filter(|c| c.is_node() || c.token().is_some_and(counts)).filter(|c| !c.is_node_named("levelNumber"))
}

/// [MF] Why an item with the name CONSTANT is not found: the tables of reserved words of Visual COBOL 10.0 to 12.0 have the word from
/// level 21 on (fac1742952204520), so its entry has no name, and the clause.
pub(crate) fn why_no_name_constant(p: &Program, name: &str) -> Option<String> {
    let rules = &p.settings.rules;
    let is_reserved = rules.mf_constant_is_reserved();
    let item = p.items.iter().find(|i| i.copy_of.is_none() && has_constant_for_a_name(i)).filter(|_| is_reserved && name == "CONSTANT")?;
    Some(format!(
        "the word is reserved from level 21 on (fac1742952204520), so {:02} CONSTANT is an item without a name: give the item another name, or write $SET REMOVE\"CONSTANT\" before the program",
        item.level
    ))
}

/// [MF] Why a name which is not defined is one of the eight words which 9.0 reserves and 2.3 Update 2 does not, or
/// the `TO` of `MOVE FREE TO X` (where 9.0 reads `MOVE` and `FREE TO X`): the rest of the message after
/// `"{name} is not defined: "`. The words and the remedies are those of ppu1743704978514
/// (design/mf-9-names.md, texts 2 and 3). The dialect is that of the program with the directives from outside the
/// source and those of the source, as the parser applies them.
pub fn why_reserved_word(model: &Model, p: &Program, node: &Tree, name: &str) -> Option<String> {
    let rules = &p.settings.rules;
    let dialect = rules.read_as.as_deref().or(rules.syntax.as_deref()).and_then(cobaltite_parser::Dialect::from_name)?;
    let dialect = dialect.with_outside(&model.directives).ok()?;
    if dialect.name != "MF" {
        return None;
    }
    let root = p.node.root();
    let dialect = dialect.with_source_directives(&root);
    if node.ancestor("procedureName").is_some() {
        return None;
    }
    let title = dialect.full_title();
    if dialect.reserves_a_word_new_in_9(name) && dialect.reserves(name) == Some(true) {
        return Some(format!(
            "{name} is a reserved word of {title}. Give it another name, or declare it and put $SET REMOVE\"{name}\" or $SET MFLEVEL\"18\" at the start of the source (ppu1743704978514)."
        ));
    }
    // `MOVE FREE TO X` and `ADD FREE TO X`: FREE starts its statement, so TO is its operand, not the one of MOVE.
    // Both FREE and TO must be reserved in the dialect, as the message says that FREE is (RAD-118, RAD-148).
    let free = node.ancestor("freeStatement")?;
    let verb = free.start_token()?;
    let v = verb.text().trim();
    if !dialect.reserves_a_word_new_in_9(v) || dialect.reserves(v) != Some(true) || dialect.reserves(name) != Some(true) {
        return None;
    }
    let statement = free.parent()?;
    let sentence = statement.parent()?;
    let mut previous = None;
    let mut before = None;
    for c in sentence.children().into_iter().filter(|c| c.is_node()) {
        if Rc::ptr_eq(&c, &statement) {
            before = previous;
            break;
        }
        previous = Some(c);
    }
    let bare = before.filter(|s| s.is_node_named("statement"))?;
    let verbs: Vec<Rc<Tree>> = bare.children().into_iter().filter(|c| c.is_node()).collect();
    if verbs.len() != 1 || !verbs[0].is_node_named("verb") {
        return None;
    }
    let prev = text_of(&verbs[0]);
    Some(format!(
        "{v} is a reserved word of {title} and starts a {v} statement, so {prev} has no operand. To use {v} as a name, give it another name, or declare {v} and put $SET REMOVE\"{v}\" at the start of the source (ppu1743704978514)."
    ))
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

/// Once the items are laid out: what CONSTANT cannot be on, REDEFINES behind other storage, VALUE and EXTERNAL where they cannot be, and what a level 78
/// measures.
pub(crate) fn check(p: &mut Program) {
    if !is_for(p) {
        return;
    }
    let mut found = Vec::new();
    for id in (0..p.items.len()).filter(|&i| is_written(&p.items[i])) {
        found.extend(constant_entry(p, id));
        found.extend(redefinition(p, id));
        found.extend(value(p, id));
        found.extend(external_clause(p, id));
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
    let (why, page, what) = unfit_entry(p, id)?;
    at_entry(format!("{name} cannot have CONSTANT, as {why} ({page}): {what}"))
}

/// Why the item `id` cannot have CONSTANT, the page, and what to do.
fn unfit_entry(p: &Program, id: ItemId) -> Option<(String, &'static str, &'static str)> {
    let item = &p.items[id];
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
    let of_entry = of_entry.map(|(why, what)| (why.to_string(), "GUID-7F6B6B3B", what));
    of_entry.or_else(|| std::iter::once(id).chain(below(p, id)).find_map(|part| unfit_part(p, id, part)))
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
    let is_boolean = item.picture.as_ref().is_some_and(|x| x.category == Category::Boolean);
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

/// The item which the REDEFINES clause of `id` names. The record behind a CD, which redefines its area, has no such clause.
fn redefined(p: &Program, id: ItemId) -> Option<ItemId> {
    p.items[id].redefines.filter(|_| p.items[id].node.has_child("redefinesClause"))
}

/// VALUE, of the entry or of its type, in an entry which cannot have it. The clause of a condition-name is none of the item. What is in a type
/// is told there (HRLHLHPDF40P), and VALUE beside such a type or in an XD where the item is built.
fn value(p: &Program, id: ItemId) -> Option<Found> {
    let item = &p.items[id];
    if item.value_clause.is_none() || p.is_in_type(id) {
        return None;
    }
    let own = item.node.child_named("valueClause");
    let at = own.as_ref().unwrap_or(&item.node);
    if p.issues.iter().any(|i| [ids::DATA_XD, ids::TYPES_REFUSED].contains(&i.id) && Rc::ptr_eq(&i.node, at)) {
        return None;
    }
    let (why, page, what) = unfit_value(p, id)?;
    let from = if own.is_some() { "" } else { " of its type" };
    Some(Found::new(ids::DATA_VALUE_PLACE, at, format!("{} cannot have VALUE, as {why} ({page}): leave VALUE out{from}{what}", name_of_item(item))))
}

/// Why the item `id` cannot have VALUE, the pages, and what to do instead.
fn unfit_value(p: &Program, id: ItemId) -> Option<(String, &'static str, String)> {
    let in_it = |g: ItemId| if g == id { "it".to_string() } else { format!("{}, which it is in,", name_of_item(&p.items[g])) };
    // "In a data description entry that contains a REDEFINES clause or in an entry that is subordinate to" one (HRLHLHPDF40R).
    let mut redefinitions = with_groups(p, id).filter_map(|g| Some((g, redefined(p, g)?)));
    if let Some((group, of)) = redefinitions.next() {
        let outermost = redefinitions.last().map_or(of, |(_, of)| of);
        let first = std::iter::successors(Some(outermost), |&i| redefined(p, i)).last().unwrap_or(outermost);
        let why = format!("{} redefines {}", in_it(group), name_of_item(&p.items[of]));
        return Some((why, "HRLHLHPDF40K, HRLHLHPDF40R", in_place_of_value(p, id, first)));
    }
    if let Some((why, page)) = external(p, id) {
        return Some((why, page, by_statement(p, id)));
    }
    // "The VALUE clause cannot be specified at subordinate levels within this group" (HRLHLHPDF40R).
    let groups: Vec<ItemId> = with_groups(p, id).skip(1).filter(|&g| p.items[g].value_clause.is_some()).collect();
    let outermost = name_of_item(&p.items[*groups.last()?]);
    let names = groups.iter().map(|&g| name_of_item(&p.items[g])).collect::<Vec<_>>().join(" and ");
    Some((format!("{} has one", in_it(groups[0])), "HRLHLHPDF40R", format!(", or leave it out of {names} and give the other items in {outermost} a VALUE of their own")))
}

/// How the item `id` gets its value without VALUE.
fn by_statement(p: &Program, id: ItemId) -> String {
    let item = &p.items[id];
    if item.name.is_none() {
        return ", give the item a name, and the value with a statement, such as MOVE".to_string();
    }
    let statement = if item.usage.is_pointer() || item.usage == Usage::Index { "SET" } else { "MOVE" };
    format!(", and give the value with a statement, such as {statement}")
}

/// Why the item `id` is external, and the pages: by "any data description entry that includes, or is subordinate to an entry that includes, the
/// EXTERNAL clause" (HRLHLHPDF409). The entries of a record are "subordinate to an FD or SD entry" (HRLHLHPDF40D).
fn external(p: &Program, id: ItemId) -> Option<(String, &'static str)> {
    if let Some(group) = with_groups(p, id).find(|&g| p.items[g].node.has_child("externalClause")) {
        let why = if group == id { "it is EXTERNAL".to_string() } else { format!("{}, which it is in, is EXTERNAL", name_of_item(&p.items[group])) };
        return Some((why, "HRLHLHPDF409"));
    }
    let file = &p.files[p.items[p.record_of(id)].file?];
    let is_external = file.description.as_ref().is_some_and(|d| first_below(d, "externalClause").is_some());
    is_external.then(|| (format!("its file {} is EXTERNAL", file.name), "HRLHLHPDF409, HRLHLHPDF40D"))
}

/// What to do with the VALUE of the item `id`, in a redefinition of `first`, which redefines nothing itself. An item of `first` can only have it
/// where it is the same bytes described alike, as VALUE fills other bytes for another kind of item, or is not allowed there.
fn in_place_of_value(p: &Program, id: ItemId, first: ItemId) -> String {
    let around = p.items[first].parent;
    // The item and the groups around it which are in `first` or in its redefinition.
    let within = |i: ItemId| with_groups(p, i).take_while(move |&g| Some(g) != around);
    let has_value = |i: ItemId| p.items[i].value_clause.is_some();
    // The layout of an item in a table is that of its first occurrence.
    let is_in_table = |i: ItemId| within(i).skip(1).any(|g| p.items[g].occurs.is_some());
    let range = |i: ItemId| bytes(p, i).map(|(_, range)| range);
    let described: Vec<ItemId> = std::iter::once(first).chain(below(p, first)).filter(|&i| within(i).all(|g| redefined(p, g).is_none())).collect();

    let whole = within(id).filter(|&g| p.items[g].occurs.is_some()).last().unwrap_or(id);
    let above = with_groups(p, first).skip(1).find(|&g| has_value(g));
    let with_value = above.into_iter().chain(described.iter().copied().filter(|&i| has_value(i) && !is_in_table(i)));
    if range(whole).is_some_and(|r| is_covered(r, with_value.filter_map(range).collect())) {
        return format!(", as the storage has the first value of {}", name_of_item(&p.items[above.unwrap_or(first)]));
    }
    // Beside a type or EXTERNAL there can be none (HRLHLHPDF40Q, HRLHLHPDF409), nor beside another VALUE around it or in it.
    let can_have = |i: ItemId| {
        let item = &p.items[i];
        is_written(item) && item.name.is_some() && item.type_of.is_none() && item.usage != Usage::Index && external(p, i).is_none() && !with_groups(p, i).chain(below(p, i)).any(has_value)
    };
    let is_same = |i: ItemId| !is_in_table(id) && !is_in_table(i) && range(i).is_some_and(|r| Some(r) == range(id)) && is_alike(p, id, i);
    match described.iter().find(|&&i| can_have(i) && is_same(i)) {
        Some(&i) => format!(", and give it to {}", name_of_item(&p.items[i])),
        None => by_statement(p, id),
    }
}

/// Whether the ranges together have all bytes of `range`.
fn is_covered(range: (u64, u64), mut ranges: Vec<(u64, u64)>) -> bool {
    ranges.sort_unstable();
    ranges.into_iter().fold(range.0, |to, (from, end)| if from <= to { to.max(end) } else { to }) >= range.1
}

/// Whether a VALUE fills the same bytes in the same way for both items: characters, or two elementary items of one description.
fn is_alike(p: &Program, a: ItemId, b: ItemId) -> bool {
    // "All data items subordinate to an alphanumeric group item" with VALUE are DISPLAY, and none is JUSTIFIED or SYNCHRONIZED (HRLHLHPDF40R).
    let is_plain = |i: &DataItem| i.usage == Usage::Display && !i.national_group && !i.bit_group;
    let is_text = |i: ItemId| {
        let item = &p.items[i];
        if item.is_group() {
            return is_plain(item) && below(p, i).into_iter().map(|c| &p.items[c]).all(|c| is_plain(c) && !c.justified && !c.synchronized_itself);
        }
        // Without PICTURE the literal has one with X implied (HRLHLHPDF402).
        is_plain(item) && item.picture.as_ref().map_or(item.value_clause.is_some(), |x| x.category == Category::Alphanumeric)
    };
    let (x, y) = (&p.items[a], &p.items[b]);
    if x.occurs.is_some() || y.occurs.is_some() {
        return false;
    }
    if is_text(a) && is_text(b) {
        return true;
    }
    let number = |i: &DataItem| i.picture.as_ref().filter(|x| x.category == Category::Numeric).map(|x| (x.digits, x.scale, x.signed));
    let has_same_picture = x.picture == y.picture || number(x).is_some_and(|n| Some(n) == number(y));
    !x.is_group() && !y.is_group() && x.usage == y.usage && x.sign == y.sign && has_same_picture
}

/// EXTERNAL in an entry which cannot have it. Beside TYPEDEF, in an XD and in the Thread-Local-Storage Section it is told where the item is built.
fn external_clause(p: &Program, id: ItemId) -> Option<Found> {
    let item = &p.items[id];
    let clause = item.node.child_named("externalClause")?;
    let is_told = p.issues.iter().any(|i| [ids::DATA_XD, ids::TYPES_BESIDE_TYPEDEF].contains(&i.id) && Rc::ptr_eq(&i.node, &clause));
    if is_told || clause.ancestor("threadLocalStorageSection").is_some() {
        return None;
    }
    let (why, page, what) = unfit_external(p, id)?;
    Some(Found::new(ids::DATA_EXTERNAL_PLACE, &clause, format!("{} cannot be EXTERNAL, as {why} ({page}): {what}", name_of_item(item))))
}

/// Why the item `id` cannot have EXTERNAL, the pages, and what to do: "only in data description entries in the Working-Storage Section whose
/// level-number is 01", with a name, and not with REDEFINES or THREAD-LOCAL (HRLHLHPDF402). What to do has all of it which the entry lacks.
fn unfit_external(p: &Program, id: ItemId) -> Option<(String, &'static str, String)> {
    let item = &p.items[id];
    if let Some(number) = p.items[p.record_of(id)].file {
        let file = &p.files[number];
        let why = if item.parent.is_none() { format!("it is a record of the file {}", file.name) } else { format!("it is in a record of the file {}", file.name) };
        // An SD has no such clause, and with it no record of the file has a VALUE (HRLHLHPDF409).
        let has_value = (0..p.items.len()).any(|i| p.items[i].value_clause.is_some() && p.items[p.record_of(i)].file == Some(number));
        let what = if file.is_sort_file || has_value { "leave EXTERNAL out" } else { "give EXTERNAL to the FD, or leave it out" };
        return Some((why, "HRLHLHPDF402, HRLHLHPDF409", what.to_string()));
    }
    if let Some(of) = redefined(p, id) {
        let first = std::iter::successors(Some(of), |&i| redefined(p, i)).last().unwrap_or(of);
        let name = name_of_item(&p.items[first]);
        let is_free = unfit_external(p, first).is_none() && !std::iter::once(first).chain(below(p, first)).any(|i| p.items[i].value_clause.is_some());
        let what = if external(p, first).is_some() {
            format!("leave EXTERNAL out, as {name} has it for the same storage")
        } else if is_free {
            format!("leave EXTERNAL out, and give it to {name} if the storage has to be external")
        } else {
            "leave EXTERNAL out".to_string()
        };
        return Some((format!("it redefines {}", name_of_item(&p.items[of])), "HRLHLHPDF402", what));
    }
    let is_threads = item.node.has_child("threadLocalClause");
    let (why, page, place) = match item.section {
        Section::WorkingStorage if item.level != 1 => (format!("it is of level {:02} and not 01", item.level), "HRLHLHPDF402", ""),
        Section::WorkingStorage if item.name.is_none() => ("it has no name".to_string(), "HRLHLHPDF402", ""),
        Section::WorkingStorage if is_threads => return Some(("it has THREAD-LOCAL".to_string(), "HRLHLHPDF402", "leave out one of the two clauses".to_string())),
        Section::WorkingStorage => return None,
        Section::LocalStorage => ("it is in the LOCAL-STORAGE SECTION".to_string(), "HRLHLHPDF306, HRLHLHPDF402", " in the WORKING-STORAGE SECTION"),
        _ => ("it is not in the WORKING-STORAGE SECTION".to_string(), "HRLHLHPDF402, HRLHLHPDF409", " there"),
    };
    let level = if item.level != 1 { " at level 01" } else { "" };
    let name = if item.name.is_none() { " with a name" } else { "" };
    let threads = if is_threads { " without THREAD-LOCAL" } else { "" };
    Some((why, page, format!("describe it{place}{level}{name}{threads}, or leave EXTERNAL out")))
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
            } else if word != "START" && is_incomplete(p, item, &entries[there + 1..here]) {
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
        entry.is_node_named("dataDescriptionEntry") && number.is_some_and(|n: u32| level(n) <= own)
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
        let found = used_too_early(model, id);
        // The missing text of a program around can have a constant of the name.
        let has_gap = std::iter::successors(p.parent, |&i| model.programs[i].parent).any(|i| !model.programs[i].gaps.is_empty());
        let p = &mut model.programs[id];
        for Early { found, picture, around } in found {
            // The other issues of such a PICTURE would only say that it is wrong. With a constant of the program around it is not.
            if let Some(clause) = picture.filter(|_| around.is_none()) {
                p.issues.retain(|i| !is_within(&i.node, &clause));
            }
            let node = found.node.clone();
            if tell(p, has_gap, found) {
                for r in p.references.iter_mut().filter(|r| Rc::ptr_eq(&r.node, &node)) {
                    r.outcome = around.map_or_else(|| r.outcome.clone(), Outcome::Resolved);
                }
            }
        }
    }
}

fn is_within(node: &Rc<Tree>, around: &Rc<Tree>) -> bool {
    std::iter::successors(Some(node.clone()), |n| n.parent()).any(|n| Rc::ptr_eq(&n, around))
}

/// A use of a constant before its entry.
struct Early {
    found: Found,
    /// The PICTURE clause it is in.
    picture: Option<Rc<Tree>>,
    /// The constant of that name in a program around, which is the one described at this place.
    around: Option<Target>,
}

fn used_too_early(model: &Model, id: ProgramId) -> Vec<Early> {
    let p = &model.programs[id];
    let nodes = nodes_of(&p.node);
    let places: HashMap<*const Tree, usize> = nodes.iter().enumerate().map(|(i, n)| (Rc::as_ptr(n), i)).collect();
    let place = |node: &Rc<Tree>| places.get(&Rc::as_ptr(node)).copied();
    // Whether the name has entries, and all are behind `here` or are the one there. A constant of a directive is before all.
    let is_later = |name: &str, here: usize| {
        let mut all = p.constants.iter().filter(|c| c.name == name).peekable();
        all.peek().is_some() && all.all(|c| c.node.is_node_named("constantEntry") && place(&c.node).is_some_and(|there| there >= here))
    };
    let mut out = Vec::new();
    // `at`: where it is told.
    let mut add = |name: &str, at: &Rc<Tree>, what: &str, picture: Option<&Rc<Tree>>| {
        // A constant of another place than the XD it is used in has to be described there (HRLHLHXMLS16), and not before it.
        let of_xd = format!("the level 78 {name} ");
        if p.issues.iter().any(|i| i.id == ids::DATA_XD_CONSTANT && i.text.contains(&of_xd) && is_within(&i.node, at)) {
            return;
        }
        let around = constant_around(model, id, name);
        let found = match around {
            None => Found::new(ids::DATA_LEVEL_78, at, format!("{name} is used before it has been described (HRLHLHCLANU014F005): {what}")),
            // "Not before it is described" speaks for the outer one, the scope of names for the own one, and no page of constant-names.
            Some(_) => Found::of_point(
                "UDT077",
                ids::DATA_LEVEL_78,
                at,
                format!("not supported: {name} is used before its level 78 entry, and a program around has a constant {name} too (HRLHLHCLANU014F005, HRLHLHCLANU909): {what}, or give the later one another name"),
            ),
        };
        out.push(Early { found, picture: picture.cloned(), around });
    };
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
            add(&r.name, &r.node, what_to_do(&r.node), None);
        }
    }
    for (here, clause) in nodes.iter().enumerate().filter(|(_, n)| n.is_node_named("pictureClause")) {
        let Some(string) = first_below(clause, "pictureString") else { continue };
        let text = name_of(&string);
        if let Some(name) = names_in_picture(&text).into_iter().find(|n| is_later(n, here)) {
            add(name, &string, what_to_do(&string), Some(clause));
        }
    }
    for constant in &p.constants {
        let Some((clause, here)) = written_expression(constant).zip(place(&constant.node)) else { continue };
        if let Some(name) = names_in(&clause).into_iter().find(|n| is_later(n, here)) {
            let is_own = name == constant.name;
            let what = if is_own { format!("write a value which does not need {name}") } else { what_to_do(&constant.node).to_string() };
            add(&name, &constant.node, &what, None);
        }
    }
    out
}

/// The names in the parentheses of a picture, as in `X(LEN)`.
fn names_in_picture(text: &str) -> Vec<&str> {
    let inside = text.split('(').skip(1).filter_map(|rest| rest.split_once(')')).map(|(inside, _)| inside.trim());
    inside.filter(|n| n.parse::<u64>().is_err()).collect()
}

/// The constant of the name in the nearest program around which has one that this one can use.
fn constant_around(model: &Model, id: ProgramId, name: &str) -> Option<Target> {
    std::iter::successors(model.programs[id].parent, |&i| model.programs[i].parent).find_map(|program| {
        let p = &model.programs[program];
        let constant = p.constants.iter().rposition(|c| (c.global || p.is_object) && c.name == name)?;
        Some(Target { program, definition: Definition::Constant(constant) })
    })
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

/// Marks the items which INITIALIZE of a group leaves out, as their elementary type has CONSTANT ([`DataItem::keeps_constant`]).
pub(crate) fn mark_constants(model: &mut Model) {
    let constants: Vec<Constants> = model.programs.iter().map(|p| Constants::of(model, p)).collect();
    for (p, of) in model.programs.iter_mut().zip(constants) {
        for t in of.by_type.iter().filter(|t| !t.is_group) {
            p.items[t.item].keeps_constant = true;
        }
    }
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
            found.extend(changed(model, p, of, u).map(|f| (u.program, !p.gaps.is_empty(), f)));
        }
    }
    addresses(model, &constants, &mut found);
    for (program, has_gap, f) in found {
        tell(&mut model.programs[program], has_gap, f);
    }
}

/// Whether `node` is inside `ancestor`.
fn inside(node: &Rc<Tree>, ancestor: &Rc<Tree>) -> bool {
    std::iter::successors(Some(node.clone()), |n| n.parent()).any(|n| Rc::ptr_eq(&n, ancestor))
}

/// The items which SUPPRESS of JSON PARSE names: the direct identifier children of the SUPPRESS
/// phrase, not the ON EXCEPTION phrase behind it and not a subscript of a name.
fn suppressed_by_json_parse(model: &Model, p: &Program, statement: &Rc<Tree>) -> std::collections::HashSet<ItemId> {
    let mut out = std::collections::HashSet::new();
    if !statement.is_node_named("jsonParseStatement") {
        return out;
    }
    let pid = model.programs.iter().position(|x| std::ptr::eq(x, p)).unwrap_or(0);
    let in_subscript = |node: &Rc<Tree>, ancestor: &Rc<Tree>| {
        let mut at = Some(node.clone());
        while let Some(n) = at.filter(|n| !Rc::ptr_eq(n, ancestor)) {
            if n.is_node_named("subscript") || n.is_node_named("referenceModifier") {
                return true;
            }
            at = n.parent();
        }
        false
    };
    let mut on = false;
    for c in statement.children() {
        if c.token().is_some_and(|t| t.text().eq_ignore_ascii_case("SUPPRESS")) {
            on = true;
            continue;
        }
        if !on {
            continue;
        }
        if let Some(t) = c.token() {
            if counts(&t) && t.text().chars().any(|ch| ch.is_alphabetic()) {
                break;
            }
            continue;
        }
        if !c.is_node_named("identifier") {
            break;
        }
        for r in p.references.iter().filter(|r| inside(&r.node, &c) && !in_subscript(&r.node, &c)) {
            match &r.outcome {
                Outcome::Resolved(t) if t.program == pid => {
                    if let Definition::Item(i) = t.definition {
                        out.insert(i);
                    }
                }
                Outcome::Ambiguous(ts) => {
                    for t in ts.iter().filter(|t| t.program == pid) {
                        if let Definition::Item(i) = t.definition {
                            out.insert(i);
                        }
                    }
                }
                _ => {}
            }
        }
    }
    out
}

fn gives_value(model: &Model, p: &Program, u: &Use) -> bool {
    if u.told_only || is_filled_record(model, p, u) || is_left_by_initialize(u) {
        return false;
    }
    match u.access {
        Access::Write | Access::Update | Access::ReadWrite => true,
        Access::Any => surely_gives_value(model, p, u),
        Access::Read | Access::Length => false,
    }
}

/// A record which READ or RETURN of its file fills, or which is cleared after WRITE or OPEN (FDCLEAR). The page forbids "an operand that the
/// statement could modify" (bfc1742953038379) and names neither files nor records, and the operand is the file. Ours: a data item of FILE
/// STATUS, CRT STATUS or a screen is named to be written, and stays refused, also where it is in a record.
fn is_filled_record(model: &Model, p: &Program, u: &Use) -> bool {
    const STATEMENTS: [&str; 4] = ["readStatement", "returnStatement", "writeStatement", "openStatement"];
    let item = &p.items[u.item];
    // The use is at the name in the record's own entry, and not where a statement or a clause names it.
    let is_at_itself = Rc::ptr_eq(&u.node, item.name_node.as_ref().unwrap_or(&item.node));
    let statement = u.step.and_then(|s| model.programs[u.program].flow.steps.get(s));
    let is_of_file = statement.is_some_and(|s| matches!(&s.kind, StepKind::Statement(n) if STATEMENTS.iter().any(|k| n.has_child(k))));
    is_at_itself && is_of_file
}

/// An item to which INITIALIZE does not surely give a value (HRLHLHPDF90B): ALL TO VALUE leaves one without a VALUE in its own entry.
fn is_left_by_initialize(u: &Use) -> bool {
    u.may_keep && path(&u.node).first().is_some_and(|s| s.is_node_named("initializeStatement"))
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
    // The contents of the argument are "moved to data-name-1" of USING, if that is "in the File Section or Working-Storage Section"
    // (rxe1765796229471, HRLHLHPDF902).
    let is_of_header = || u.step.is_none() && u.node.ancestor("using").is_some_and(|n| n.ancestor("header").is_some());
    (is_in("entryStatement") || is_of_header()) && matches!(p.items[u.item].section, Section::File | Section::WorkingStorage)
}

/// Whether the statement names a part of the item with a reference modification.
fn is_part(u: &Use) -> bool {
    std::iter::successors(u.node.parent(), |n| n.parent()).take_while(|n| !n.is_node_named("statement")).any(|n| n.has_child("referenceModifier"))
}

/// For INITIALIZE of a group: the items in it which surely get a value. FILLER, redefinitions, index data items and those of a type
/// with CONSTANT keep theirs (HRLHLHPDF90B). With a phrase which chooses by category `uses` has the items themselves.
fn initialized_in_group(p: &Program, u: &Use) -> Option<Vec<ItemId>> {
    let statement = path(&u.node).into_iter().next().filter(|s| s.is_node_named("initializeStatement") && p.items[u.item].is_group())?;
    Some(crate::initialize::initialized(p, u.item, &statement).into_iter().filter(|(_, is_sure)| *is_sure).map(|(i, _)| i).collect())
}

/// What is told of a constant which gets a value at `u`: the first which holds.
fn changed(model: &Model, p: &Program, constants: &Constants, u: &Use) -> Option<Found> {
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
    // The items which SUPPRESS of JSON PARSE leaves out of the assignment (SC27-8713-03, p. 389):
    // the group's write does not count them.
    let suppressed = path(&u.node).into_iter().next().map(|s| suppressed_by_json_parse(model, p, &s)).unwrap_or_default();
    let is_suppressed = |i: ItemId| suppressed.contains(&i) || suppressed.iter().any(|&g| below(p, g).contains(&i));
    if is_suppressed(item) {
        return None;
    }
    // The items whose storage changes, and those in `item` which change with it.
    let (mut targets, mut inside) = match initialized_in_group(p, u) {
        Some(all) => {
            let inside = all.iter().flat_map(|&i| with_groups(p, i).take_while(|&g| g != item)).collect();
            (all, inside)
        }
        None => (vec![item], if is_part(u) { Vec::new() } else { below(p, item) }),
    };
    targets.retain(|i| !is_suppressed(*i));
    inside.retain(|i| !is_suppressed(*i));
    let own: Vec<_> = if is_whole(p, u) { targets.iter().filter_map(|&i| bytes(p, i)).collect() } else { Vec::new() };
    // By REDEFINES or a level 66, and not as records of one file, or of files with SAME RECORD AREA: no page calls that a change of the item.
    let described = |i: ItemId| std::iter::successors(Some(p.record_of(i)), |&r| p.items[r].redefines).last();
    let shares = |other: ItemId| {
        if is_suppressed(other) { return false; }
        let Some((its, b)) = bytes(p, other) else { return false };
        other != item && described(other) == described(item) && own.iter().any(|(storage, a)| *storage == its && a.0 < b.1 && b.0 < a.1)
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

/// Where a name stands in `SET ADDRESS OF receiver TO ADDRESS OF sender`, and in the MOVE which does the same. A name in a subscript or a modifier is only read.
fn side_of_set(node: &Rc<Tree>) -> Option<Side> {
    let path = path(node);
    let second = path.get(1).filter(|_| ["setStatement", "moveStatement"].iter().any(|n| path[0].is_node_named(n)))?;
    let at = path.iter().position(|n| n.is_node_named("addressOf"))?;
    if is_of_program(&path[at]) {
        return None;
    }
    if path[at..].iter().any(|n| n.is_node_named("subscript") || n.is_node_named("referenceModifier")) {
        return None;
    }
    match at {
        1 if gets_address(&path[at]) => Some(Side::Receiver),
        _ if ["to", "sending"].iter().any(|n| second.is_node_named(n)) => Some(Side::Sender),
        _ => None,
    }
}

/// ADDRESS OF PROGRAM: the item has the name of a program, and is only read (HRLHLHCLANU045F012).
fn is_of_program(address: &Rc<Tree>) -> bool {
    address.child_tokens().iter().any(|t| ["PROGRAM", "PROCEDURE", "FUNCTION"].iter().any(|w| t.text().eq_ignore_ascii_case(w)))
}

/// ADDRESS OF an item to which a routine of the library gives an address, as CBL_ALLOC_MEM does.
fn is_given_by_routine(model: &Model, u: &Use) -> bool {
    let is_address = || u.node.ancestor("callStatement").is_some() && u.node.ancestor("addressOf").is_some_and(|a| !is_of_program(&a));
    u.access == Access::Any && !u.implicit && is_address() && matches!(address_by_routine(&model.programs[u.program], &u.node), Some((_, AddressUse::Given)))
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
    let of_commands = all().filter(|(_, c, u)| c.has(u.item) && (u.new_address.is_some() || is_given_by_routine(model, u)));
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
