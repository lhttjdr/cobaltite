//! Between programs: the interface summary of each program (its entries with their USING, and
//! the CALLs and CICS LINK and XCTL it makes, with their arguments), and from the summaries of
//! all programs the links: `CALLS` and `PASSES`, in the unit `links`.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_semantics::calls::{finds_any_file, is_run_time_routine, name_without_as, Passing};
use cobaltite_semantics::given;
use cobaltite_semantics::letters::{found, Letters, Readings, Stored, Wanted};
use cobaltite_semantics::{Definition, Outcome, Program, ResultOfCall, Section};
use serde_json::{json, Map, Value};

use super::Graph;

/// The statement node a node is in, as the flow has it.
fn statement_of(node: &Rc<Tree>) -> Option<Rc<Tree>> {
    let mut at = Some(node.clone());
    while let Some(n) = at {
        if n.is_node_named("statement") {
            return Some(n);
        }
        at = n.parent();
    }
    None
}

/// For each CALL, LINK and XCTL whose program is not known: `call-target`, or `cics-dynamic` for
/// CICS; by the statement.
pub(crate) fn unknowns(p: &Program) -> HashMap<*const Tree, Vec<&'static str>> {
    let mut out: HashMap<*const Tree, Vec<&'static str>> = HashMap::new();
    for c in &p.calls {
        if c.is_transaction || (c.unknown.is_none() && !c.to.is_empty()) {
            continue;
        }
        if let Some(s) = statement_of(&c.place) {
            let reason = if c.by_cics { "cics-dynamic" } else { "call-target" };
            let all = out.entry(Rc::as_ptr(&s)).or_default();
            if !all.contains(&reason) {
                all.push(reason);
            }
        }
    }
    out
}

/// The statements of a class whose data by WITH DATA is not known (HRLHLHOOXT02) which use a name that may be in it:
/// `inherited-data`.
pub(crate) fn inherited_unknown(p: &Program) -> HashMap<*const Tree, Vec<&'static str>> {
    if !cobaltite_semantics::inherited::lacks_data(&p.node) {
        return HashMap::new();
    }
    let is_data = |node: &Rc<Tree>| !node.is_node_named("procedureName") && node.ancestor("procedureName").is_none();
    let names = p.references.iter().filter(|r| matches!(r.outcome, Outcome::Undefined) && is_data(&r.node));
    names.filter_map(|r| Some((Rc::as_ptr(&statement_of(&r.node)?), vec!["inherited-data"]))).collect()
}

/// The data item a node names, with its program.
fn item_at(node: &Rc<Tree>, refs: &HashMap<*const Tree, (usize, usize)>) -> Option<(usize, usize)> {
    refs.get(&Rc::as_ptr(node)).copied().or_else(|| node.children().iter().find_map(|c| item_at(c, refs)))
}

/// The same, as the id of its program's item.
fn item_in(node: &Rc<Tree>, refs: &HashMap<*const Tree, (usize, usize)>, data_ids: &[Vec<String>]) -> Option<String> {
    let (program, item) = item_at(node, refs)?;
    data_ids.get(program)?.get(item).cloned()
}

/// [MF] The statements which use a part of an item of LINKAGE that goes beyond the item, or can (HRLHLHEXAM04): which bytes
/// these are, no name of the program tells. `linkage-memory`, as for what gives storage away ([`links`]).
pub(crate) fn beyond_linkage(programs: &[Program], q: usize) -> HashMap<*const Tree, Vec<&'static str>> {
    let p = &programs[q];
    let mut out = HashMap::new();
    for owner in programs {
        for u in owner.uses.iter().filter(|u| u.program == q && p.goes_beyond_linkage(owner, u)) {
            if let Some(s) = statement_of(&u.node) {
                out.insert(Rc::as_ptr(&s), vec![LINKAGE_MEMORY]);
            }
        }
    }
    out
}

/// The reason in `unknown` of what is done with bytes behind an item of LINKAGE, or may be done with those beside an item whose
/// storage is given away.
pub const LINKAGE_MEMORY: &str = "linkage-memory";

/// [MF] What the program gives away (HRLHLHEXAM04, design/mf-linkage-parts.md), for [`links`], into its summary: `gives`, each statement
/// with the item, and the routine of the library which is proved to stay in it, if one is; `given`, by the item its `storage` and what
/// `shares` a byte with it; `storages`, the items of each. Only where something else is in the storage.
fn gives(programs: &[Program], index: usize, statement_ids: &HashMap<*const Tree, String>, data_ids: &[Vec<String>], all: &mut Value) {
    let (mut gives, mut given, mut storages) = (BTreeSet::new(), Map::new(), Map::new());
    // Those with nothing beside them.
    let mut whole = BTreeSet::new();
    for g in &programs[index].gives_away {
        let Some(statement) = statement_of(&g.place).and_then(|s| statement_ids.get(&Rc::as_ptr(&s))) else { continue };
        let (p, ids) = (&programs[g.owner], &data_ids[g.owner]);
        let id = &ids[g.item];
        if whole.contains(id) {
            continue;
        }
        if !given.contains_key(id) {
            let beside = given::beside(p, g.item);
            if beside.is_empty() {
                whole.insert(id.clone());
                continue;
            }
            let root = crate::data::storage_root(p, g.item);
            let of_storage: Vec<usize> = (0..p.items.len()).filter(|&i| crate::data::storage_root(p, i) == root).collect();
            let shares: Vec<&String> = of_storage.iter().filter(|i| beside.binary_search(i).is_err()).map(|&i| &ids[i]).collect();
            given.insert(id.clone(), json!({"storage": ids[root], "shares": shares}));
            storages.entry(ids[root].clone()).or_insert_with(|| of_storage.iter().map(|&i| json!(ids[i])).collect());
        }
        gives.insert((statement.clone(), id.clone(), g.kept_by.clone()));
    }
    if !gives.is_empty() {
        all["gives"] = gives.into_iter().map(|(statement, item, kept_by)| json!([statement, item, kept_by])).collect();
        all["given"] = Value::Object(given);
        all["storages"] = Value::Object(storages);
    }
}

fn passing(p: Passing) -> &'static str {
    match p {
        Passing::Reference => "reference",
        Passing::Content => "content",
        Passing::Value => "value",
    }
}

/// A name with its letters in a summary: both where it is open (UCA082).
fn shown_letters(letters: &Letters) -> Value {
    match letters.as_written == letters.in_capitals {
        true => json!(letters.as_written),
        false => json!([letters.as_written, letters.in_capitals]),
    }
}

fn read_letters(v: &Value) -> Option<Letters> {
    let text = |v: &Value| v.as_str().map(str::to_string);
    match v.as_array() {
        Some(both) => Some(Letters::new(text(both.first()?)?, Some(text(both.get(1)?)?))),
        None => Some(Letters::new(text(v)?, None)),
    }
}

/// What the summary has of an entry beside its name in capitals, which is left out where it says no more than that: `entry` for an ENTRY, `case` where the
/// letters count by the rules of its file, and `letters`, null where any letters do.
fn tell_stored(entry: &mut Value, name: &str, stored: &Stored) {
    if stored.is_entry {
        entry["entry"] = json!(true);
    }
    if stored.has_case {
        entry["case"] = json!(true);
    }
    if stored.letters != Some(Letters::new(name.to_string(), None)) {
        entry["letters"] = stored.letters.as_ref().map_or(Value::Null, shown_letters);
    }
}

fn read_stored(entry: &Value, is_micro_focus: bool) -> Stored {
    let letters = entry.get("letters").unwrap_or(&entry["name"]);
    Stored { is_micro_focus, is_entry: entry["entry"] == json!(true), has_case: entry["case"] == json!(true), letters: read_letters(letters) }
}

/// What the summary has of what a CALL looks for by a name in capitals, left out in the same way: null where the letters are not known.
fn shown_wanted(name: &str, wanted: Option<&Wanted>) -> Option<Value> {
    let Some(wanted) = wanted else { return Some(Value::Null) };
    let mut out = Map::new();
    if wanted.letters != [Letters::new(name.to_string(), None)] {
        out.insert("letters".into(), wanted.letters.iter().map(shown_letters).collect());
    }
    // It counts only for a program of another dialect.
    if !wanted.is_micro_focus && wanted.written.as_deref() != Some(name) {
        out.insert("written".into(), json!(wanted.written));
    }
    match wanted.readings {
        Readings::Either => {}
        Readings::WrittenFirst => drop(out.insert("readings".into(), json!("written-first"))),
        Readings::Written => drop(out.insert("readings".into(), json!("written"))),
    }
    (!out.is_empty()).then_some(Value::Object(out))
}

/// What a CALL looks for by a name, each of its spellings.
fn read_all_wanted(call: &Value, name: &str, is_micro_focus: bool) -> Vec<Option<Wanted>> {
    match call["wanted"].get(name) {
        Some(Value::Array(all)) => all.iter().map(|told| read_wanted(call, name, Some(told), is_micro_focus)).collect(),
        told => vec![read_wanted(call, name, told, is_micro_focus)],
    }
}

/// `None` for a command of CICS and where the letters are not known.
fn read_wanted(call: &Value, name: &str, told: Option<&Value>, is_micro_focus: bool) -> Option<Wanted> {
    if call["via"] != json!("call") || told.is_some_and(Value::is_null) {
        return None;
    }
    let of = |key: &str| told.and_then(|t| t.get(key));
    let letters = of("letters").map_or_else(|| vec![Letters::new(name.to_string(), None)], |all| all.as_array().into_iter().flatten().filter_map(read_letters).collect());
    let written = of("written").map_or_else(|| Some(name.to_string()), |w| w.as_str().map(str::to_string));
    let readings = match of("readings").and_then(Value::as_str) {
        Some("written") => Readings::Written,
        Some("written-first") => Readings::WrittenFirst,
        _ => Readings::Either,
    };
    Some(Wanted { is_micro_focus, letters, written, readings })
}

/// The interface summary of a program, which the links are made from.
pub(crate) fn summary(
    programs: &[Program],
    prog: &str,
    statement_ids: &HashMap<*const Tree, String>,
    data_ids: &[Vec<String>],
    index: usize,
    parse_sql: &dyn Fn(&str) -> Option<Rc<Tree>>,
) -> Value {
    let p = &programs[index];
    let mut refs: HashMap<*const Tree, (usize, usize)> = HashMap::new();
    for r in &p.references {
        if let Outcome::Resolved(t) = &r.outcome {
            if let Definition::Item(i) = t.definition {
                refs.insert(Rc::as_ptr(&r.node), (t.program, i));
            }
        }
    }
    // A formal parameter: the item of level 01 or 77 of that name in the linkage section, or [MF] in another one, which gets
    // a copy (HRLHLHDPF602).
    let parameter_item = |name: &str| {
        let in_section = |is_linkage: bool| {
            p.items
                .iter()
                .position(|x| x.parent.is_none() && matches!(x.section, Section::Linkage) == is_linkage && x.name.as_deref().is_some_and(|n| n.eq_ignore_ascii_case(name)))
        };
        in_section(true).or_else(|| in_section(false)).map(|i| (i, !matches!(p.items[i].section, Section::Linkage)))
    };
    let parameter = |name: &str| parameter_item(name).map(|(i, is_copy)| (data_ids[index][i].clone(), is_copy));
    let mut seen = std::collections::HashSet::new();
    let entries: Vec<Value> = p
        .entries
        .iter()
        // With CASE an ENTRY can have the name of its program in other letters.
        .filter(|e| seen.insert((e.name.to_uppercase(), e.by_cics, e.stored.letters.clone())))
        .map(|e| {
            let items = e.parameters.as_ref().map(|ps| ps.iter().map(|x| parameter(&x.name)).collect::<Vec<_>>());
            // Those which get a copy, so that nothing goes back to the argument.
            let copied: Vec<&String> = items.iter().flatten().flatten().filter(|x| x.1).map(|x| &x.0).collect();
            let using = items.as_ref().map(|all| all.iter().map(|x| x.as_ref().map_or(Value::Null, |x| json!(x.0))).collect::<Vec<_>>());
            let mut entry = json!({"name": e.name.to_uppercase(), "cics": e.by_cics, "using": using});
            tell_stored(&mut entry, &e.name.to_uppercase(), &e.stored);
            if !copied.is_empty() {
                entry["copied"] = json!(copied);
            }
            // The item of RETURNING is no copy.
            let returned = e.returned.as_ref().and_then(|x| parameter(&x.name)).filter(|x| !x.1);
            if let (Some((id, _)), Some(first)) = (returned, e.returning_is_first) {
                entry["returning"] = json!({"data": id, "first": first});
            }
            let result = e.gives.as_ref().map(|name| parameter(name).filter(|x| !x.1));
            if let Some(Some((id, _))) = &result {
                entry["result"] = json!(id);
            }
            // The convention of one without `returning`, for a CALL which has it.
            if p.settings.rules.result_of_call() == ResultOfCall::Storage && !e.by_cics && entry.get("returning").is_none() {
                entry["first"] = json!(e.returning_is_first);
            }
            // The item after RETURNING or GIVING is no record of the linkage section of this program: what is done with that of the CALL is
            // not known.
            if e.returns_elsewhere || result.is_some_and(|x| x.is_none()) {
                entry["returns_elsewhere"] = json!(true);
            }
            // The header is a COPY of a missing copybook: neither the parameters nor the result are known. `using: null` alone does not say
            // it: a header of ANY or REPEATED, and one which the translator of CICS writes, have it too.
            if e.is_missing {
                entry["header_missing"] = json!(true);
            }
            entry
        })
        .collect();
    let mut calls = Vec::new();
    for c in &p.calls {
        if c.is_transaction {
            continue;
        }
        let Some(statement) = statement_of(&c.place) else { continue };
        let Some(sid) = statement_ids.get(&Rc::as_ptr(&statement)) else { continue };
        let words: Vec<String> = statement.tokens().iter().map(|t| t.text().to_uppercase()).filter(|w| !w.trim().is_empty()).take(3).collect();
        let via = if !c.by_cics {
            "call"
        } else {
            match words.get(2).map(String::as_str) {
                Some("LINK") => "link",
                Some("XCTL") => "xctl",
                _ => continue,
            }
        };
        let arguments = c.arguments.as_ref().map(|all| {
            all.iter()
                .map(|a| {
                    let data = if a.is_omitted { None } else { item_in(&a.place, &refs, data_ids) };
                    let how = if c.by_cics { "commarea" } else { passing(a.passing) };
                    json!({"data": data, "passing": how})
                })
                .collect::<Vec<_>>()
        });
        let text = c.text.trim();
        let mut call = json!({
            "statement": sid,
            "to": c.to.iter().map(|t| t.to_uppercase()).collect::<Vec<_>>(),
            "via": via,
            "static": text.starts_with('"') || text.starts_with('\'') || !c.to.is_empty() && text.contains(['"', '\'']),
            "arguments": arguments,
        });
        // The routines of the library which Cobaltite does not have: `own` for one which is before a program of that name.
        let of_library: Map<String, Value> = c
            .to
            .iter()
            .filter_map(|name| p.library_routine(c, name).map(|(r, own)| (name.to_uppercase(), json!({"kind": r.library.kind(), "page": r.page, "book": r.book, "own": own, "executed": p.executes_routine(c, r)}))))
            .collect();
        if !of_library.is_empty() {
            call["library"] = Value::Object(of_library);
        }
        // A list for a name which an item has in several spellings.
        let looked_for = |name: &String| {
            let key = name.to_uppercase();
            let all: Vec<&Wanted> = c.wanted.iter().filter(|(n, _)| n == name).map(|(_, w)| w).collect();
            let shown = match &all[..] {
                [] => shown_wanted(&key, None)?,
                [one] => shown_wanted(&key, Some(one))?,
                several => several.iter().map(|w| shown_wanted(&key, Some(w)).unwrap_or_else(|| json!({}))).collect(),
            };
            Some((key, shown))
        };
        let wanted: Map<String, Value> = c.to.iter().filter(|_| !c.by_cics).filter_map(looked_for).collect();
        if !wanted.is_empty() {
            call["wanted"] = Value::Object(wanted);
        }
        if let (Some(id), Some(first)) = (c.returned.as_ref().and_then(|n| item_in(n, &refs, data_ids)), c.returning_is_first) {
            call["returning"] = json!({"data": id, "first": first});
        } else if let Some(id) = result_of(&statement).and_then(|n| item_in(&n, &refs, data_ids)) {
            call["result"] = json!(id);
        }
        if given::is_kept(c) {
            call["kept"] = json!(true);
        }
        calls.push(call);
    }
    let files: Vec<Value> = p
        .files
        .iter()
        .filter(|f| !f.is_sort_file)
        .map(|f| {
            let fd = format!("fd:{prog}/{}", f.name.to_uppercase());
            let assign = crate::data::assign_of(p, f);
            match assign {
                Some(crate::data::Assign::Literal(name)) => json!({"fd": fd, "name": name}),
                _ => json!({"fd": fd, "name": null}),
            }
        })
        .collect();
    let tables: Vec<Value> = crate::sql::tables_of_program(p, parse_sql)
        .iter()
        .map(|t| json!({"name": t.name, "columns": t.columns.iter().map(|(c, _)| c.clone()).collect::<Vec<_>>()}))
        .collect();
    let mut containers = Vec::new();
    let mut transactions = Vec::new();
    for (_, _, used) in crate::cics::analyze_program(p) {
        for (channel, name, _, _) in used.containers {
            if !containers.iter().any(|c: &Value| c["channel"] == json!(channel) && c["name"] == json!(name)) {
                containers.push(json!({"channel": channel, "name": name}));
            }
        }
        for t in used.transactions {
            if !transactions.contains(&t) {
                transactions.push(t);
            }
        }
    }
    let mut all = json!({"program": format!("program:{prog}"), "entries": entries, "calls": calls, "files": files, "tables": tables, "containers": containers, "transactions": transactions, "results": p.settings.rules.result_of_call().name()});
    if p.gives_storage_around_items() {
        all["micro_focus"] = json!(true);
        // The name of its file, by which a CALL finds it too, and whether a CALL in it finds a file in any letters.
        if let Some(file) = &p.file_name {
            all["file"] = json!(file);
        }
        // Those tell only which of several programs of one name a CALL finds: the file of one without PROGRAM-ID, and its name without AS.
        if let Some(file) = &p.file_without_id {
            all["file_without_id"] = json!(file);
        }
        if let Some(name) = name_without_as(p) {
            all["without_as"] = json!(name);
        }
        if finds_any_file(p) {
            all["any_file"] = json!(true);
        }
        if p.can_leave {
            all["can_leave"] = json!(true);
        }
        gives(programs, index, statement_ids, data_ids, &mut all);
    }
    all
}

/// The item after GIVING or RETURNING of a CALL, in every dialect. What comes back is told by [`joins`].
fn result_of(statement: &Rc<Tree>) -> Option<Rc<Tree>> {
    statement.child_named("callStatement")?.child_named("giving")?.child_named("identifier")
}

/// The ways between the item after RETURNING of a CALL and that of the header of the program called.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Joins {
    Both,
    /// From the program to the CALL.
    Back,
    Nothing,
    /// What the item gets is not known: `parameter`.
    Unknown,
}

/// `call`, which has the item, and `entry`: of the summaries; `ways`: the `results` of the two programs (design/returning-item-flow.md).
fn joins(call: &Value, entry: &Value, ways: (&Value, &Value)) -> Joins {
    // No page tells of a CALL between two dialects which do it otherwise.
    if entry["returns_elsewhere"] == json!(true) || ways.0 != ways.1 {
        return Joins::Unknown;
    }
    let has_item = entry["result"].is_string();
    match ways.0.as_str() {
        // [MF] One storage (HRLHLHDPF602), if both have one call convention: else no page tells what the program gets (HRLHLHPDF804).
        Some("storage") => {
            let (given, wanted) = (&call["returning"], &entry["returning"]);
            if given.is_object() && wanted.is_object() && given["first"] == wanted["first"] {
                Joins::Both
            } else if !has_item && given["first"] == json!(false) && entry["first"] == json!(false) {
                // The item gets the system area.
                Joins::Nothing
            } else {
                Joins::Unknown
            }
        }
        // [RM] If only one side has the phrase it "is ignored" (RM/COBOL Language Reference 12, pp. 190, 283).
        Some("argument") => if has_item { Joins::Both } else { Joins::Nothing },
        // An ENTRY has no such phrase, and the header "must specify" it (Enterprise COBOL 6.4 Language Reference SC27-8713-03, pp. 264, 323).
        Some("back") if has_item && entry["entry"] != json!(true) => Joins::Back,
        _ => Joins::Unknown,
    }
}

/// What [`links`] finds between the programs.
pub struct Links {
    pub lines: Vec<String>,
    /// The statements whose CALL names a program which no unit has, or only one which it cannot name ([`Scopes`]).
    pub not_found: Vec<String>,
    /// The statements which pass an item to a parameter, or have one after RETURNING for that of the header, which is no record of the program
    /// called: an item of a program around it, a name which is not defined, or none of level 01 or 77. And those of which it is not known what
    /// the item after RETURNING gets ([`joins`]). What is done with the item is not known, and there is no `PASSES`.
    pub unknown_parameters: Vec<String>,
    /// [MF] The vertices with [`LINKAGE_MEMORY`] because something in the project can leave an item of LINKAGE: each statement which
    /// gives away an item with others in its storage, and those others.
    pub linkage_memory: Vec<String>,
}

/// Where a CALL can enter a program: the id of the program, the entry of its summary, whether that is for CICS, and its name for the system.
type Entered<'a> = (String, &'a Value, bool, Stored);

/// The scope of the names of programs (HRLHLHCLANU008): the programs of the project which are in another one, by their ids, from
/// `within` of their summaries, with that one, whether they have COMMON, and whether they are found by themselves and by what is in them;
/// and [MF] the programs of Micro Focus, with their summaries.
struct Scopes<'a>(HashMap<&'a str, (&'a str, bool, bool)>, HashMap<&'a str, &'a Value>);

impl<'a> Scopes<'a> {
    fn new(summaries: &'a [Value]) -> Self {
        let of = |s: &'a Value| Some((s["program"].as_str()?, (s["within"]["program"].as_str()?, s["within"]["common"] == json!(true), s["within"]["seen_inside"] == json!(true))));
        let micro_focus = summaries.iter().filter(|s| s["micro_focus"] == json!(true)).filter_map(|s| Some((s["program"].as_str()?, s)));
        Scopes(summaries.iter().filter_map(of).collect(), micro_focus.collect())
    }

    /// The program which has a program in it.
    fn around(&self, program: &str) -> Option<&'a str> {
        self.0.get(program).map(|x| x.0)
    }

    /// Which of the programs with a name, `named`, a CALL in the program `from` gets to: those in `from` itself, else in the next
    /// program around it which has one that can be named there, else those which are in no other one (HRLHLHPDF804). More than one only
    /// where the same program has them, or none has. [MF] An ENTRY is found only if no program there has the name, as `run` does it: the pages give no order;
    /// for the other dialects `run` has no ENTRY, and both are told. A contained program has no entry for CICS, which knows none of them. As
    /// `programs_named` and `find_entry` of `cobaltite_runtime::programs`.
    ///
    /// `wanted`: what the CALL looks for among the programs which are in no other one ([`found`]): what either reading of UCA082 finds is told. A
    /// contained program has its name in any letters (HRLHLHPDFX02).
    fn reached<'e>(&self, from: &str, named: Option<&'e Vec<Entered<'a>>>, by_cics: bool, wanted: Option<&Wanted>) -> Vec<&'e Entered<'a>> {
        let around = std::iter::successors(Some(from), |at| self.around(at));
        let all_in = |scope: Option<&str>| -> Vec<&'e Entered<'a>> {
            let mut all: Vec<&'e Entered<'a>> = named.into_iter().flatten().filter(|t| t.2 == by_cics && self.around(&t.0) == scope && self.can_name(from, &t.0)).collect();
            if scope.is_none() {
                let [written, in_capitals] = found(wanted, &all.iter().map(|t| &t.3).collect::<Vec<_>>());
                let is_found = |i: usize| written.contains(&i) || in_capitals.contains(&i);
                let found = all.into_iter().enumerate().filter(|(i, _)| is_found(*i)).map(|(_, t)| t).collect();
                return if by_cics { found } else { self.ranked(from, wanted, found) };
            }
            if !by_cics && self.1.contains_key(from) && all.iter().any(|t| !t.3.is_entry) {
                all.retain(|t| !t.3.is_entry);
            }
            all
        };
        around.map(Some).chain([None]).map(all_in).find(|found| !found.is_empty()).unwrap_or_default()
    }

    /// [MF] Of several programs in no other one which a CALL finds by one PROGRAM-ID, that in the file of the name: as `ranked` of
    /// cobaltite_runtime::programs. Else all of them.
    fn ranked<'e>(&self, from: &str, wanted: Option<&Wanted>, found: Vec<&'e Entered<'a>>) -> Vec<&'e Entered<'a>> {
        let (Some(caller), Some(wanted)) = (self.1.get(from), wanted.filter(|w| w.is_micro_focus && found.len() > 1)) else { return found };
        let file = |t: &Entered| self.1.get(t.0.as_str()).and_then(|s| s["file"].as_str().or(s["file_without_id"].as_str()));
        let own = |t: &Entered| {
            let without_as = self.1.get(t.0.as_str()).and_then(|s| s["without_as"].as_str());
            without_as.map(str::to_string).or(t.3.letters.as_ref().map(|l| l.as_written.clone()))
        };
        if !found.iter().all(|t| !t.3.is_entry && file(t).is_some() && own(t) == own(found[0])) {
            return found;
        }
        let is_any = caller["any_file"] == json!(true);
        let has_name = |file: &str| wanted.letters.iter().any(|l| l.as_written == file || is_any && l.as_written.to_uppercase() == file.to_uppercase());
        let one: Vec<&'e Entered<'a>> = found.iter().copied().filter(|t| file(t).is_some_and(has_name)).collect();
        if one.len() == 1 { one } else { found }
    }

    /// Whether the program `from`, which is `around` or in it, can name the program `to` which is directly in `around`: that itself can, and
    /// what is in it if `to` has COMMON. What is in `to`, and `to` itself, names it only if it is recursive (HRLHLHCLANU008).
    fn can_name(&self, from: &str, to: &str) -> bool {
        let Some(&(around, is_common, is_seen_inside)) = self.0.get(to) else { return true };
        let is_inside = || std::iter::successors(Some(from), |at| self.around(at)).any(|at| at == to);
        from == around || (is_common || from == to) && (is_seen_inside || !is_inside())
    }
}

/// [MF] The programs whose file has the name of a CALL of the program with this summary, which nothing else has: as `by_file` of
/// cobaltite_runtime::programs. Several where the run ends, as which one is loaded depends on where the files are.
fn by_file<'e, 'a>(caller: &Value, name: &str, wanted: Option<&Wanted>, files: &'e BTreeMap<String, Vec<(&str, Entered<'a>)>>) -> Vec<&'e Entered<'a>> {
    let Some(wanted) = wanted.filter(|w| w.is_micro_focus && !is_run_time_routine(name)) else { return Vec::new() };
    let is_any = caller["any_file"] == json!(true);
    let has_name = |file: &str| is_any || wanted.letters.iter().any(|l| l.as_written == file);
    files.get(name).into_iter().flatten().filter(|(file, _)| has_name(file)).map(|(_, entered)| entered).collect()
}

/// See [`Links::linkage_memory`]. `is_there`: whether a statement of a program, by the summary, gets to a program of the project by a name.
fn linkage_memory(summaries: &[Value], is_there: &dyn Fn(&Value, &str, &str) -> bool) -> Vec<String> {
    let mut out: BTreeSet<&str> = BTreeSet::new();
    for s in summaries {
        let mut items: BTreeSet<&str> = BTreeSet::new();
        for g in s["gives"].as_array().into_iter().flatten() {
            let (Some(statement), Some(item)) = (g[0].as_str(), g[1].as_str()) else { continue };
            if g[2].as_str().is_some_and(|routine| !is_there(s, statement, routine)) {
                continue;
            }
            out.insert(statement);
            items.insert(item);
        }
        for given in items.into_iter().map(|item| &s["given"][item]) {
            let shares: BTreeSet<&str> = given["shares"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
            let of_storage = s["storages"][given["storage"].as_str().unwrap_or_default()].as_array();
            out.extend(of_storage.into_iter().flatten().filter_map(Value::as_str).filter(|i| !shares.contains(i)));
        }
    }
    out.into_iter().map(str::to_string).collect()
}

/// The shared vertices: the files that programs assign to, each once, in the unit `shared`.
pub fn shared(summaries: &[Value]) -> Vec<String> {
    let mut names = std::collections::BTreeSet::new();
    let mut tables: std::collections::BTreeMap<String, std::collections::BTreeSet<String>> = std::collections::BTreeMap::new();
    let mut containers: std::collections::BTreeSet<(String, String)> = std::collections::BTreeSet::new();
    let mut transactions: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    let mut copybooks: std::collections::BTreeMap<String, Map<String, Value>> = std::collections::BTreeMap::new();
    for s in summaries {
        for f in s["files"].as_array().into_iter().flatten() {
            if let Some(name) = f["name"].as_str() {
                names.insert(name.to_string());
            }
        }
        for t in s["tables"].as_array().into_iter().flatten() {
            let name = t["name"].as_str().unwrap_or_default().to_string();
            let entry = tables.entry(name).or_default();
            for c in t["columns"].as_array().into_iter().flatten().filter_map(Value::as_str) {
                entry.insert(c.to_string());
            }
        }
        for c in s["containers"].as_array().into_iter().flatten() {
            containers.insert((c["channel"].as_str().unwrap_or_default().to_string(), c["name"].as_str().unwrap_or_default().to_string()));
        }
        for t in s["transactions"].as_array().into_iter().flatten().filter_map(Value::as_str) {
            transactions.insert(t.to_string());
        }
        for c in s["copybooks"].as_array().into_iter().flatten() {
            let (Some(id), Some(props)) = (c["id"].as_str(), c.as_object()) else { continue };
            let mut props = props.clone();
            props.remove("id");
            props.insert("unit".into(), json!("shared"));
            copybooks.entry(id.to_string()).or_insert(props);
        }
    }
    let mut g = Graph::default();
    for (id, props) in &copybooks {
        g.node("Copybook", id, props.clone());
    }
    for (channel, name) in &containers {
        let mut props = Map::new();
        props.insert("channel".into(), json!(channel));
        props.insert("name".into(), json!(name));
        props.insert("unit".into(), json!("shared"));
        g.node("Container", &format!("container:{channel}/{name}"), props);
    }
    for t in &transactions {
        let mut props = Map::new();
        props.insert("name".into(), json!(t));
        props.insert("unit".into(), json!("shared"));
        g.node("Transaction", &format!("transaction:{t}"), props);
    }
    for name in names {
        let mut props = Map::new();
        props.insert("name".into(), json!(name));
        props.insert("unit".into(), json!("shared"));
        g.node("File", &format!("file:{name}"), props);
    }
    for (name, columns) in &tables {
        let (schema, table) = name.rsplit_once('.').map_or((None, name.as_str()), |(s, t)| (Some(s), t));
        let mut props = Map::new();
        props.insert("name".into(), json!(table));
        if let Some(schema) = schema {
            props.insert("schema".into(), json!(schema));
        }
        props.insert("unit".into(), json!("shared"));
        g.node("Table", &format!("table:{name}"), props);
        for column in columns {
            let mut props = Map::new();
            props.insert("name".into(), json!(column));
            props.insert("unit".into(), json!("shared"));
            g.node("Column", &format!("column:{name}.{column}"), props);
        }
    }
    g.lines().collect()
}

/// The links between the programs of all units, from their summaries: `CALLS` from a statement to
/// each program it can call by the scope of names ([`Scopes`]), `PASSES` from each argument to the parameter in its place, both ways
/// for BY REFERENCE and a COMMAREA. A program called that no unit has, or none which the caller can name, is a `Program` with
/// `found: false`; its calls are not joined, and the statements of them are returned, for their
/// `unknown` of `not-found`. Its id is `program:<name>`, or `missing:<name>` where a program which is there has that id and no CALL
/// finds it: one with a name after AS by its own name (HRLHLHPDFX02), a call prototype (HRLHLHPDF601), one without a PROCEDURE DIVISION.
pub fn links(summaries: &[Value], transactions: &std::collections::BTreeMap<String, String>, routine: &dyn Fn(&str) -> Option<&'static str>) -> Links {
    let mut g = Graph::default();
    let unit = || {
        let mut m = Map::new();
        m.insert("unit".into(), json!("links"));
        m
    };
    // The programs that each name enters, with that entry.
    let mut by_name: BTreeMap<String, Vec<Entered>> = BTreeMap::new();
    // The programs by their ids without `@<unit>` (docs/ai/graph-export/README.md#ids): a CICS transaction
    // names a program by its PROGRAM-ID.
    let mut programs: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut copied: BTreeSet<String> = BTreeSet::new();
    for s in summaries {
        let program = s["program"].as_str().unwrap_or_default();
        if !program.is_empty() {
            let plain = s["plain"].as_str().unwrap_or(program);
            programs.entry(plain.to_string()).or_default().push(program.to_string());
        }
        for e in s["entries"].as_array().into_iter().flatten() {
            let name = e["name"].as_str().unwrap_or_default().to_string();
            let stored = read_stored(e, s["micro_focus"] == json!(true));
            by_name.entry(name).or_default().push((program.to_string(), e, e["cics"].as_bool().unwrap_or(false), stored));
            copied.extend(e["copied"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_string));
        }
    }
    let results: HashMap<&str, &Value> = summaries.iter().filter_map(|s| Some((s["program"].as_str()?, &s["results"]))).collect();
    // [MF] The programs whose file has a name of its own, by that in capitals, with their own entry.
    let mut files_named: BTreeMap<String, Vec<(&str, Entered)>> = BTreeMap::new();
    for s in summaries {
        let (Some(file), Some(program)) = (s["file"].as_str(), s["program"].as_str()) else { continue };
        let own = s["entries"].as_array().into_iter().flatten().find(|e| e["cics"] != json!(true) && e["entry"] != json!(true));
        if let Some(e) = own {
            files_named.entry(file.to_uppercase()).or_default().push((file, (program.to_string(), e, false, read_stored(e, true))));
        }
    }
    let present: BTreeSet<&str> = summaries.iter().filter_map(|s| s["program"].as_str()).collect();
    let missing_id = |name: &str| {
        let id = format!("program:{name}");
        if present.contains(id.as_str()) { format!("missing:{name}") } else { id }
    };
    let mut missing = BTreeSet::new();
    let mut routines: BTreeMap<String, &'static str> = BTreeMap::new();
    let mut library_routines: BTreeMap<String, Value> = BTreeMap::new();
    let mut not_found = BTreeSet::new();
    let mut unknown_parameters = BTreeSet::new();
    // [MF] A program can leave an item of LINKAGE, or one which is not in the project gets storage and can do so.
    let mut can_leave = summaries.iter().any(|s| s["can_leave"] == json!(true));
    let scopes = Scopes::new(summaries);
    let mut passes: BTreeMap<(String, String), Vec<Map<String, Value>>> = BTreeMap::new();
    let mut calls = BTreeSet::new();
    let mut ambiguous: BTreeSet<(String, String)> = BTreeSet::new();
    for s in summaries {
        for c in s["calls"].as_array().into_iter().flatten() {
            let statement = c["statement"].as_str().unwrap_or_default();
            let goes_out = s["micro_focus"] == json!(true) && c["kept"] != json!(true);
            can_leave |= goes_out && c["to"].as_array().is_none_or(Vec::is_empty);
            let names = c["to"].as_array().into_iter().flatten().filter_map(Value::as_str);
            for (name, wanted) in names.flat_map(|n| read_all_wanted(c, n, s["micro_focus"] == json!(true)).into_iter().map(move |w| (n, w))) {
                let via_s = c["via"].as_str().unwrap_or_default();
                let of_library = &c["library"][name];
                let is_own = of_library["own"] == json!(true);
                let caller = s["program"].as_str().unwrap_or_default();
                let mut targets = scopes.reached(caller, by_name.get(name).filter(|_| !is_own), via_s != "call", wanted.as_ref());
                if targets.is_empty() && via_s == "call" && !of_library.is_object() {
                    targets = by_file(s, name, wanted.as_ref(), &files_named);
                }
                // The storage goes to a program which is not in the project, or to none of it that this one can name.
                can_leave |= goes_out && targets.is_empty();
                if targets.is_empty() {
                    // A routine of the run-time system, such as MFU_ASSERT_FAIL_Z: no program of the
                    // project, and not missing either.
                    if let Some(kind) = routine(name).or_else(|| crate::mq::call(name).map(|_| "mq")).filter(|_| via_s == "call") {
                        routines.insert(name.to_string(), kind);
                        calls.insert((statement.to_string(), "Routine", format!("routine:{name}"), c["static"].as_bool().unwrap_or(false), via_s.to_string()));
                        continue;
                    }
                    // One of the library of the compiler, which Cobaltite does not have.
                    if of_library.is_object() {
                        library_routines.insert(name.to_string(), of_library.clone());
                        calls.insert((statement.to_string(), "Routine", format!("routine:{name}"), c["static"].as_bool().unwrap_or(false), via_s.to_string()));
                        continue;
                    }
                    missing.insert(name.to_string());
                    not_found.insert(statement.to_string());
                }
                // More than one program enters by this name in the scope which has it: two programs of one PROGRAM-ID in the
                // files of the project (`NAME@<unit>`), or an ENTRY of more than one. Which one a
                // run unit loads depends on how it is built and loaded, which the source does not
                // tell, so each is joined, and the edges say that the call is ambiguous.
                if targets.iter().map(|t| &t.0).collect::<BTreeSet<_>>().len() > 1 {
                    for (program, ..) in &targets {
                        ambiguous.insert((statement.to_string(), program.clone()));
                    }
                }
                for (program, entry, ..) in targets {
                    calls.insert((statement.to_string(), "Program", program.clone(), c["static"].as_bool().unwrap_or(false), c["via"].as_str().unwrap_or_default().to_string()));
                    // A header which is a COPY of a missing copybook tells neither its parameters nor its result: what the CALL passes
                    // or gets is not known, and nothing else is asked of this entry (design/returning-item-flow.md).
                    if entry["header_missing"] == json!(true) {
                        let result = c["returning"]["data"].is_string() || c["result"].is_string();
                        let item_arg = c["arguments"].as_array().is_some_and(|all| all.iter().any(|a| a["data"].is_string()));
                        if result || item_arg {
                            unknown_parameters.insert(statement.to_string());
                        }
                        continue;
                    }
                    if let Some(item) = c["returning"]["data"].as_str().or(c["result"].as_str()) {
                        let how = joins(c, entry, (&s["results"], results.get(program.as_str()).copied().unwrap_or(&Value::Null)));
                        let mut props = unit();
                        props.insert("order".into(), json!(0));
                        props.insert("passing".into(), json!("returning"));
                        props.insert("statement".into(), json!(statement));
                        let result = entry["result"].as_str().unwrap_or_default();
                        if how == Joins::Both {
                            passes.entry((item.to_string(), result.to_string())).or_default().push(props.clone());
                        }
                        if matches!(how, Joins::Both | Joins::Back) {
                            props.insert("back".into(), json!(true));
                            passes.entry((result.to_string(), item.to_string())).or_default().push(props);
                        }
                        if how == Joins::Unknown {
                            unknown_parameters.insert(statement.to_string());
                        }
                    }
                    let (Some(args), Some(params)) = (c["arguments"].as_array(), entry["using"].as_array()) else { continue };
                    for (n, (a, p)) in args.iter().zip(params).enumerate() {
                        // Not for a literal, nor for DFHEIBLK, which neither program describes.
                        let Some(from) = a["data"].as_str() else { continue };
                        let Some(to) = p.as_str() else {
                            unknown_parameters.insert(statement.to_string());
                            continue;
                        };
                        let how = a["passing"].as_str().unwrap_or_default();
                        let mut props = unit();
                        props.insert("order".into(), json!(n + 1));
                        props.insert("passing".into(), json!(how));
                        props.insert("statement".into(), json!(statement));
                        passes.entry((from.to_string(), to.to_string())).or_default().push(props.clone());
                        if matches!(how, "reference" | "commarea") && !copied.contains(to) {
                            props.insert("back".into(), json!(true));
                            passes.entry((to.to_string(), from.to_string())).or_default().push(props);
                        }
                    }
                }
            }
        }
    }
    for name in &missing {
        let mut props = unit();
        props.insert("name".into(), json!(name));
        props.insert("found".into(), json!(false));
        props.insert("analysed".into(), json!(false));
        g.node("Program", &missing_id(name), props);
    }
    for (name, kind) in &routines {
        let mut props = unit();
        props.insert("name".into(), json!(name));
        props.insert("kind".into(), json!(kind));
        // A call of the MQI: the page of the IBM MQ reference which it rests on.
        if let Some(mqi) = crate::mq::call(name).filter(|_| *kind == "mq") {
            props.insert("page".into(), json!(mqi.page));
        }
        g.node("Routine", &format!("routine:{name}"), props);
    }
    for (name, r) in &library_routines {
        let mut props = unit();
        props.insert("name".into(), json!(name));
        props.insert("kind".into(), r["kind"].clone());
        props.insert("page".into(), r["page"].clone());
        props.insert("book".into(), r["book"].clone());
        props.insert("executed".into(), r["executed"].clone());
        g.node("Routine", &format!("routine:{name}"), props);
    }
    for (statement, label, target, is_static, via) in calls {
        let mut props = unit();
        props.insert("static".into(), json!(is_static));
        props.insert("via".into(), json!(via));
        props.insert("ambiguous".into(), json!(ambiguous.contains(&(statement.clone(), target.clone()))));
        g.edge("CALLS", ("Statement", &statement), (label, &target), props);
    }
    for ((from, to), mut all) in passes {
        // A CALL that can go to two entries of one program joins the same two items twice.
        let mut seen = BTreeSet::new();
        all.retain(|props| seen.insert(Value::Object(props.clone()).to_string()));
        for props in &all {
            let label = if all.len() > 1 {
                // A program that passes its own parameter to itself has both ways between the same two ends.
                let back = if from == to && props.contains_key("back") { "<" } else { "" };
                format!("PASSES[{}#{}{back}]", props["statement"].as_str().unwrap_or_default(), props["order"])
            } else {
                "PASSES".to_string()
            };
            g.edge_as("PASSES", &label, ("DataItem", &from), ("DataItem", &to), props.clone());
        }
    }
    // RUNS: a transaction to the program which the project's [cics] transactions table names.
    let mut runs: BTreeMap<(String, String), ()> = BTreeMap::new();
    for (transaction, program) in transactions {
        let t = transaction.to_uppercase();
        let p = format!("program:{}", program.to_uppercase());
        runs.insert((t, p), ());
    }
    for (t, p) in runs.keys() {
        let targets = programs.get(p).cloned().unwrap_or_default();
        let absent = missing_id(p.trim_start_matches("program:"));
        if targets.is_empty() {
            let mut props = Map::new();
            props.insert("name".into(), json!(p.trim_start_matches("program:")));
            props.insert("found".into(), json!(false));
            props.insert("analysed".into(), json!(false));
            props.insert("unit".into(), json!("links"));
            // The node may already be there from a missing CALL.
            if !g.nodes.iter().any(|l| l.contains(&format!("\"id\":\"{absent}\""))) {
                g.node("Program", &absent, props);
            }
        }
        // Two programs of the transaction's PROGRAM-ID in the files of the project: each, ambiguous,
        // as for CALLS.
        let ends = if targets.is_empty() { vec![absent] } else { targets.clone() };
        for end in &ends {
            let mut props = Map::new();
            props.insert("unit".into(), json!("links"));
            props.insert("ambiguous".into(), json!(ends.len() > 1));
            g.edge("RUNS", ("Transaction", &format!("transaction:{t}")), ("Program", end), props);
        }
    }
    let is_there = |s: &Value, statement: &str, name: &str| {
        let of_statement = |c: &&Value| c["statement"] == json!(statement) && c["to"].as_array().is_some_and(|to| to.iter().any(|n| n == name));
        let call = s["calls"].as_array().into_iter().flatten().find(of_statement);
        let wanted = call.map_or_else(|| vec![None], |c| read_all_wanted(c, name, s["micro_focus"] == json!(true)));
        let is_of_library = call.is_some_and(|c| c["library"][name].is_object());
        let has_file = |w: Option<&Wanted>| !is_of_library && !by_file(s, name, w, &files_named).is_empty();
        wanted.iter().any(|w| !scopes.reached(s["program"].as_str().unwrap_or_default(), by_name.get(name), false, w.as_ref()).is_empty() || has_file(w.as_ref()))
    };
    let linkage_memory = if can_leave { linkage_memory(summaries, &is_there) } else { Vec::new() };
    Links { lines: g.lines().collect(), not_found: not_found.into_iter().collect(), unknown_parameters: unknown_parameters.into_iter().collect(), linkage_memory }
}
