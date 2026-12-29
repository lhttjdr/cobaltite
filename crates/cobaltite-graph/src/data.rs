//! Data: the data items and files of each program (`DataItem`, `FileDescription`, `DEFINES`,
//! `HAS_PART`, `HAS_RECORD`, `REDEFINES`, `OVERLAPS`), the items each statement reads and writes
//! (`USES`, from `Program::uses`), and which writes may reach which reads (`Definitions`,
//! `DEFINES_INTO`, `REACHES`), over the control flow between the statements of the blocks.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_semantics::assigned::FileName;
use cobaltite_semantics::dataflow::files_by_step;
use cobaltite_semantics::flow::{StepId, StepKind};
use cobaltite_semantics::{first_there, leaves_its_table, share_storage, Access, Model, Program, Section, Use};
use serde_json::json;

use super::{Graph, Places};
use crate::control::{Cfg, Node};

/// `with_reaches` false leaves out the reaching definitions (`Definitions`, `DEFINES_INTO`, `REACHES`),
/// which nothing else here needs: the control level of `analyze` has none of them. `sizes` false where the storage
/// rules are not known (`Source::storage_unknown`, T0436): no data item then has an offset or a length ([`layout`]).
#[allow(clippy::too_many_arguments)]
pub(crate) fn build(g: &mut Graph, places: &Places, model: &Model, ids: &[String], cfgs: &[Cfg], data_ids: &[Vec<String>], parse_sql: &dyn Fn(&str) -> Option<Rc<Tree>>, with_reaches: bool, sizes: bool, (calls, shared, addresses): (&[Vec<cobaltite_semantics::calls::Local>], &crate::shared::Shared, &crate::address::Addresses)) -> BTreeSet<usize> {
    for (i, p) in model.programs.iter().enumerate() {
        items(g, places, p, &ids[i], &data_ids[i], sizes, &|item| {
            let is_record = p.items[item].parent.is_none() && p.items[item].level != 66;
            let is_external = is_record && (crate::shared::is_external(p, item) || crate::shared::is_open(p, item));
            let is_static = cobaltite_semantics::static_in_copies(&model.programs, i, item).is_some();
            [(is_external, "external"), (is_static, "static")].into_iter().filter(|(is, _)| *is).map(|(_, reason)| reason).collect()
        });
        files(g, places, p, &ids[i], &data_ids[i]);
    }
    // The uses of each program's statements, with the program of the item.
    let mut by_program: Vec<Vec<(usize, &Use)>> = model.programs.iter().map(|_| Vec::new()).collect();
    for (owner, p) in model.programs.iter().enumerate() {
        for u in &p.uses {
            if u.step.is_some() && u.program < by_program.len() {
                by_program[u.program].push((owner, u));
            }
        }
    }
    // The ids of the sets of writes are told apart across all programs of the unit: the item of a
    // GLOBAL item read in a nested program is of the program that has it.
    let mut sets = Sets::default();
    let again = crate::again::Again::new(model, cfgs, calls);
    // The programs for which what is there in a later call is not told.
    let mut left: BTreeSet<usize> = BTreeSet::new();
    let mut between = if with_reaches { crate::shared::reaches(model, cfgs, &by_program, data_ids, shared, (&again, calls), &mut left) } else { Vec::new() };
    for (q, list) in by_program.iter().enumerate() {
        uses(g, places, model, &cfgs[q], list, data_ids);
        if with_reaches {
            let pairs = |is_called: bool| reaches(model, q, &cfgs[q], list, (shared, addresses), &again, is_called);
            let found = pairs(again.is_called(q));
            if again.may_be_called(q) && pairs(true) != found || crate::again::may_come_round(model, q, calls, &again) && has_kept(model, q, &again) {
                left.insert(q);
            }
            // Each read of an item, with the writes that reach it.
            let mut into: Into = std::mem::take(&mut between[q]);
            for (from_node, node, owner, item) in found {
                if let (Some(from), Some(to)) = (cfgs[q].of_node(cfgs[q].nodes[from_node]), cfgs[q].of_node(cfgs[q].nodes[node])) {
                    into.entry((&data_ids[owner][item], to)).or_default().insert(from);
                }
            }
            definitions(g, places, into, &mut sets);
        }
    }
    for (q, p) in model.programs.iter().enumerate() {
        sql_edges(g, places, p, &cfgs[q], &data_ids[q], parse_sql);
        file_edges(g, places, model, q, ids, &cfgs[q]);
    }
    left
}

/// Whether an item of a program whose storage stays from one call to the next is written and read, by it or by one in it.
fn has_kept(model: &Model, q: usize, again: &crate::again::Again) -> bool {
    let p = &model.programs[q];
    let kept = |reads: bool| -> BTreeSet<usize> {
        let is = |a: Access| if reads { !matches!(a, Access::Write | Access::Length) } else { !matches!(a, Access::Read | Access::Length) };
        let roots = p.uses.iter().filter(|u| u.step.is_some() && is(u.access)).map(|u| storage_root(p, u.item));
        roots.filter(|&root| p.flow.entries.iter().any(|&e| again.is_kept(model, q, root, e))).collect()
    };
    !kept(true).is_disjoint(&kept(false))
}

/// The ids of the items of each program.
pub(crate) fn item_ids_all(model: &Model, ids: &[String]) -> Vec<Vec<String>> {
    model.programs.iter().zip(ids).map(|(p, prog)| item_ids(p, prog)).collect()
}

/// `data:PROG/REC.ITEM`; a FILLER is `FILLER~n`, the n-th FILLER of its group, from 1.
fn item_ids(p: &Program, prog: &str) -> Vec<String> {
    let mut own: Vec<String> = vec![String::new(); p.items.len()];
    let mut fillers: HashMap<Option<usize>, usize> = HashMap::new();
    for (i, item) in p.items.iter().enumerate() {
        own[i] = match &item.name {
            Some(n) => n.to_uppercase(),
            None => {
                let n = fillers.entry(item.parent).or_insert(0);
                *n += 1;
                format!("FILLER~{n}")
            }
        };
    }
    let mut seen: HashMap<String, usize> = HashMap::new();
    (0..p.items.len())
        .map(|i| {
            let mut path = vec![own[i].clone()];
            let mut at = i;
            while let Some(up) = p.items[at].parent {
                path.push(own[up].clone());
                at = up;
            }
            path.reverse();
            let id = format!("data:{prog}/{}", path.join("."));
            // Two items of one name, such as in two blocks: the later ones get `~k`.
            let n = seen.entry(id.clone()).or_insert(0);
            *n += 1;
            if *n == 1 { id } else { format!("{id}~{n}") }
        })
        .collect()
}

fn section(s: &Section) -> &'static str {
    match s {
        Section::File => "file",
        Section::WorkingStorage => "working-storage",
        Section::LocalStorage => "local-storage",
        Section::Linkage => "linkage",
        Section::Communication => "communication",
        Section::Other => "other",
        Section::Block => "block",
    }
}

/// `NativeBinary` as `native-binary`.
fn kebab(debug: &str) -> String {
    let name = debug.split(['(', ' ', '{']).next().unwrap_or_default();
    let mut out = String::new();
    for (i, c) in name.chars().enumerate() {
        if c.is_uppercase() && i > 0 {
            out.push('-');
        }
        out.extend(c.to_lowercase());
    }
    out
}

fn items(g: &mut Graph, places: &Places, p: &Program, prog: &str, ids: &[String], sizes: bool, unknown: &dyn Fn(usize) -> Vec<&'static str>) {
    let program = format!("program:{prog}");
    for (i, item) in p.items.iter().enumerate() {
        let mut props = places.of(&item.node);
        props.insert("name".into(), json!(item.name.as_deref().map(str::to_uppercase).unwrap_or_else(|| "FILLER".into())));
        props.insert("level".into(), json!(item.level));
        props.insert("section".into(), json!(section(&item.section)));
        if let Some(pic) = &item.picture {
            props.insert("picture".into(), json!(pic.text));
        }
        props.insert("usage".into(), json!(kebab(&format!("{:?}", item.usage))));
        if let Some(o) = &item.occurs {
            if let Some(max) = o.max {
                props.insert("occurs".into(), json!(max));
            }
            if o.variable {
                props.insert("occurs_depending".into(), json!(true));
            }
        }
        if let Some(r) = item.redefines {
            props.insert("redefines".into(), json!(ids[r]));
        }
        layout(&mut props, item, sizes, (p.is_after_unbounded(i), p.is_unbounded_group(i)));
        for reason in unknown(i) {
            let all = props.entry("unknown").or_insert_with(|| json!([]));
            all.as_array_mut().expect("a list").push(json!(reason));
        }
        g.node("DataItem", &ids[i], props);
        // Level 66 belongs to its record, which qualifies it, but is no part of it.
        match item.parent.filter(|_| item.level != 66) {
            None => g.edge("DEFINES", ("Program", &program), ("DataItem", &ids[i]), places.unit()),
            Some(up) => {
                let mut props = places.unit();
                let order = p.items[up].children.iter().position(|&c| c == i).map_or(0, |n| n + 1);
                props.insert("order".into(), json!(order));
                g.edge("HAS_PART", ("DataItem", &ids[up]), ("DataItem", &ids[i]), props);
            }
        }
        if let Some(r) = item.redefines {
            g.edge("REDEFINES", ("DataItem", &ids[i]), ("DataItem", &ids[r]), places.unit());
            g.edge("OVERLAPS", ("DataItem", &ids[i]), ("DataItem", &ids[r]), places.unit());
        }
        // Level 66: the outermost items of those it renames.
        if let Some((first, last)) = item.renames {
            let (a, b) = (first.min(last), first.max(last));
            for x in a..=b {
                if p.items[x].parent.is_none_or(|up| up < a || up > b) {
                    g.edge("OVERLAPS", ("DataItem", &ids[i]), ("DataItem", &ids[x]), places.unit());
                }
            }
        }
    }
}

/// Where an item is in its record, as `cobaltite layout` shows it (`Program::items`, its layout):
/// `offset` from the start of the level 01 or 77 item, of the first occurrence in a table, and
/// `length`, the bytes of one occurrence. `offset_varies` is the `~` of `layout`: an OCCURS
/// DEPENDING ON before the item moves it, and the offset is that for the most occurrences.
/// `assumed` has `layout` for its `!`: rules which are only assumed decide it. Where it cannot be
/// told, its `?`, `unknown` has `layout`. Where the storage rules of the version are not known (`sizes`
/// false, T0436), as `layout` refuses such a version, none of this is told: `unknown` has `storage-rules`, and
/// the program has the reason as `storage_unknown`.
fn layout(props: &mut serde_json::Map<String, serde_json::Value>, item: &cobaltite_semantics::DataItem, sizes: bool, (is_after_unbounded, is_unbounded_group): (bool, bool)) {
    match item.layout {
        _ if !sizes => {
            props.insert("unknown".into(), json!(["storage-rules"]));
        }
        Some(l) => {
            // Neither has a greatest number: it is not unknown, but there is none.
            if is_after_unbounded || is_unbounded_group || item.occurs.is_some_and(|o| o.unbounded) {
                props.insert("unbounded".into(), json!(true));
            }
            if !is_after_unbounded {
                props.insert("offset".into(), json!(l.offset));
            }
            // A group with OCCURS UNBOUNDED in it has no greatest length.
            if !is_unbounded_group {
                props.insert("length".into(), json!(l.size));
            }
            if l.moves {
                props.insert("offset_varies".into(), json!(true));
            }
            if l.assumed {
                props.insert("assumed".into(), json!(["layout"]));
            }
        }
        None => {
            props.insert("unknown".into(), json!(["layout"]));
        }
    }
}

/// The first node of a name below a node.
fn find(node: &Rc<Tree>, name: &str) -> Option<Rc<Tree>> {
    for c in node.children() {
        if c.is_node_named(name) {
            return Some(c);
        }
        if let Some(found) = find(&c, name) {
            return Some(found);
        }
    }
    None
}

fn words(node: &Rc<Tree>) -> Vec<String> {
    node.tokens()
        .iter()
        .filter(|t| !t.has_tag(cobaltite_core::data::Tag::COMMENT))
        .map(|t| t.text().to_string())
        .filter(|w| !w.trim().is_empty())
        .collect()
}

/// The external name that SELECT gives a file, or that only the run, or nothing, tells it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Assign {
    Literal(String),
    Item,
}

/// By the rule with which the lowering opens the file (`Program::name_of_file`). `None` without a clause.
pub(crate) fn assign_of(p: &Program, file: &cobaltite_semantics::File) -> Option<Assign> {
    Some(match p.name_of_file(file)? {
        FileName::Literal(raw) => Assign::Literal(raw.trim().trim_matches('"').trim_matches('\'').replace("\"\"", "\"").replace("''", "'")),
        FileName::Word(name) => Assign::Literal(name),
        FileName::Unknown => Assign::Item,
    })
}

fn files(g: &mut Graph, places: &Places, p: &Program, prog: &str, ids: &[String]) {
    let program = format!("program:{prog}");
    for file in &p.files {
        let fd = fd_id(prog, &file.name);
        let at = file.select.as_ref().or(file.description.as_ref()).unwrap_or(&file.name_node);
        let mut props = places.of(at);
        props.insert("name".into(), json!(file.name.to_uppercase()));
        props.insert("sort".into(), json!(file.is_sort_file));
        if let Some(select) = &file.select {
            let organization = find(select, "organizationClause")
                .map(|c| words(&c).iter().map(|w| w.to_lowercase()).filter(|w| w != "organization" && w != "is").collect::<Vec<_>>().join("-"))
                .unwrap_or_else(|| "sequential".into());
            let access = find(select, "accessModeClause")
                .and_then(|c| words(&c).iter().map(|w| w.to_lowercase()).find(|w| !matches!(w.as_str(), "access" | "mode" | "is")))
                .unwrap_or_else(|| "sequential".into());
            props.insert("organization".into(), json!(organization));
            props.insert("access".into(), json!(access));
            if let Some(assign) = find(select, "assignClause") {
                // As written: `DISK-1`, not `DISK- 1` (crate::source_words).
                let w = crate::source_words(&assign);
                let skip = w.iter().take_while(|x| matches!(x.to_uppercase().as_str(), "ASSIGN" | "TO" | "USING")).count();
                props.insert("assign".into(), json!(w[skip..].join(" ")));
            }
            // The SD of a work file of SORT names no file which is opened, and has no File (crate::calls).
            match Some(file).filter(|f| !f.is_sort_file).and_then(|f| assign_of(p, f)) {
                Some(Assign::Literal(name)) => {
                    g.edge("ASSIGNED_TO", ("FileDescription", &fd), ("File", &format!("file:{name}")), places.unit());
                }
                Some(Assign::Item) => {
                    props.insert("unknown".into(), json!(["assign"]));
                }
                None => {}
            }
        }
        g.node("FileDescription", &fd, props);
        g.edge("DEFINES", ("Program", &program), ("FileDescription", &fd), places.unit());
        for &r in &file.records {
            g.edge("HAS_RECORD", ("FileDescription", &fd), ("DataItem", &ids[r]), places.unit());
            if let Some(first) = file.first_record.filter(|&first| first != r && p.items[r].redefines.is_none()) {
                g.edge("OVERLAPS", ("DataItem", &ids[r]), ("DataItem", &ids[first]), places.unit());
            }
        }
    }
}

/// `READS` and `WRITES` from a statement to the files which it takes records from and puts them in; a GLOBAL file is of the
/// program which describes it. What is not known is told by [`files_unknown`].
fn file_edges(g: &mut Graph, places: &Places, model: &Model, q: usize, ids: &[String], cfg: &Cfg) {
    for (step, of_step) in files_by_step(&model.programs, q) {
        let Some(sid) = cfg.statements.get(&step) else { continue };
        for ((owner, f), (reads, writes)) in of_step.files {
            let fd = fd_id(&ids[owner], &model.programs[owner].files[f].name);
            for (label, _) in [("READS", reads), ("WRITES", writes)].into_iter().filter(|x| x.1) {
                g.edge(label, ("Statement", sid), ("FileDescription", &fd), places.unit());
            }
        }
    }
}

/// The statements for files of which one is not known: its name, or that of a record or a report, does not tell it.
pub(crate) fn files_unknown(programs: &[Program], q: usize) -> HashMap<*const Tree, Vec<&'static str>> {
    let steps = &programs[q].flow.steps;
    let of_statement = |(step, of_step): (usize, cobaltite_semantics::dataflow::StepFiles)| match &steps[step].kind {
        StepKind::Statement(t) if of_step.is_unknown => Some((Rc::as_ptr(t), vec!["file"])),
        _ => None,
    };
    files_by_step(programs, q).into_iter().filter_map(of_statement).collect()
}

/// The statements with a subscript which can lead outside its table (`leaves_its_table`): they can use another item of its record.
pub(crate) fn subscripts_unknown(programs: &[Program], q: usize) -> HashMap<*const Tree, Vec<&'static str>> {
    let uses = programs.iter().flat_map(|p| p.uses.iter().filter(|u| u.program == q && leaves_its_table(p, u)));
    let of_use = |u: &Use| match &programs[q].flow.steps[u.step?].kind {
        StepKind::Statement(t) => Some((Rc::as_ptr(t), vec!["subscript"])),
        _ => None,
    };
    uses.filter_map(of_use).collect()
}

/// [MF] The reasons `pointer`, for the storage at an address which is not known, and `option`, for a FDCLEAR which is refused:
/// the statement may clear the record area.
pub(crate) fn storage_unknown(programs: &[Program], q: usize) -> HashMap<*const Tree, Vec<&'static str>> {
    let p = &programs[q];
    let of_step = |s: &cobaltite_semantics::flow::Step| match &s.kind {
        StepKind::Statement(t) => Some(Rc::as_ptr(t)),
        _ => None,
    };
    let statements: HashSet<*const Tree> = p.flow.steps.iter().filter_map(of_step).collect();
    let mut out: HashMap<*const Tree, Vec<&'static str>> = HashMap::new();
    for d in &p.unknown_dereferences {
        let mut around = std::iter::successors(Some(d.node.clone()), |n| n.parent()).map(|n| Rc::as_ptr(&n));
        if let Some(at) = around.find(|at| statements.contains(at)) {
            out.insert(at, vec!["pointer"]);
        }
    }
    for owner in programs {
        let clears = |u: &&Use| u.program == q && u.implicit && u.may_keep && owner.items[owner.record_of(u.item)].file.is_some();
        for u in owner.uses.iter().filter(clears) {
            let Some(StepKind::Statement(t)) = u.step.map(|s| &p.flow.steps[s].kind) else { continue };
            let is = |name: &str| t.child_named(name).is_some();
            if is("writeStatement") && p.may_clear.after_write || is("openStatement") && p.may_clear.after_open {
                let all = out.entry(Rc::as_ptr(t)).or_default();
                if !all.contains(&"option") {
                    all.push("option");
                }
            }
        }
    }
    out
}

fn fd_id(prog: &str, file: &str) -> String {
    format!("fd:{prog}/{}", file.to_uppercase())
}

/// `READS` and `WRITES` from an EXEC SQL statement to its tables and columns.
fn sql_edges(g: &mut Graph, places: &Places, p: &Program, cfg: &Cfg, data_ids: &[String], parse_sql: &dyn Fn(&str) -> Option<Rc<Tree>>) {
    for (step, s) in p.flow.steps.iter().enumerate() {
        let Some(exec) = crate::sql::exec_sql(&s.kind) else { continue };
        let Some(sid) = cfg.statements.get(&step) else { continue };
        let hosts = crate::sql::hosts(p, step, true, data_ids);
        let mut props = places.unit();
        if !hosts.is_empty() {
            props.insert("host".into(), json!(hosts.iter().map(|h| h.0.clone()).collect::<Vec<_>>()));
            let into: Vec<&String> = hosts.iter().filter(|h| h.2).map(|h| &h.0).collect();
            if !into.is_empty() {
                props.insert("into".into(), json!(into));
            }
            let from: Vec<&String> = hosts.iter().filter(|h| h.1).map(|h| &h.0).collect();
            if !from.is_empty() {
                props.insert("from".into(), json!(from));
            }
        }
        for table in crate::sql::analyze(&exec, parse_sql) {
            let read = table.verb == "SELECT";
            let label = if read { "READS" } else { "WRITES" };
            let tid = format!("table:{}", table.name);
            g.edge(label, ("Statement", sid), ("Table", &tid), props.clone());
            for (column, written) in &table.columns {
                let label = if *written { "WRITES" } else { "READS" };
                let cid = format!("column:{}.{column}", table.name);
                g.edge(label, ("Statement", sid), ("Column", &cid), props.clone());
            }
        }
    }
}

/// `read`, `write`, `update`; `length` where only the length is used, `any` where its address is.
fn access(u: &Use) -> &'static str {
    match u.access {
        Access::Read => "read",
        Access::Write => "write",
        Access::Update | Access::ReadWrite => "update",
        // Passed by reference, or to a stored procedure: what is called may read and write it.
        Access::Any if u.argument.is_some() || u.in_out => "update",
        Access::Any => "any",
        Access::Length => "length",
    }
}

/// An argument passed by reference in a call of the MQI whose parameters are known: the
/// parameter and its direction.
fn mq_parameter(model: &Model, u: &Use) -> Option<(&'static str, crate::mq::Direction)> {
    let argument = u.argument.filter(|_| u.access == Access::Any)?;
    crate::mq::parameter(model.programs.get(u.program)?, argument)
}

/// [MF] The same for a call of a routine of the library which is executed, as CBL_TOUPPER: what its page tells, unless a
/// program or an entry point of the file has its name.
fn library_direction(model: &Model, u: &Use) -> Option<crate::mq::Direction> {
    let argument = u.argument.filter(|_| u.access == Access::Any)?;
    let done = cobaltite_semantics::calls::of_executed_routine(model, u.program, argument)?;
    Some(match (done.reads, done.writes) {
        (true, true) => crate::mq::Direction::InputOutput,
        (false, true) => crate::mq::Direction::Output,
        _ => crate::mq::Direction::Input,
    })
}

/// The items in an argument of a call of the MQI that lie in a known field of the structure it is
/// passed as (`crate::mq::fields_passed`).
fn mq_fields(model: &Model, owner: usize, u: &Use) -> Vec<crate::mq::FieldUse> {
    let (Some(argument), Some(caller), Some(p)) = (u.argument.filter(|_| u.access == Access::Any), model.programs.get(u.program), model.programs.get(owner)) else { return Vec::new() };
    crate::mq::fields_passed(caller, argument, p, u.item)
}

/// The `USES` of one statement and item with one access: whether all its uses are implicit, the
/// parameters of the MQI it is passed as, and the least Version of the structure from which a
/// call uses it where every use is of a field used only from a later Version than 1.
struct Found {
    implicit: bool,
    parameters: BTreeSet<String>,
    version: Option<u32>,
}

fn uses(g: &mut Graph, places: &Places, model: &Model, cfg: &Cfg, list: &[(usize, &Use)], data_ids: &[Vec<String>]) {
    let mut found: BTreeMap<(String, String), BTreeMap<&'static str, Found>> = BTreeMap::new();
    let new = || Found { implicit: true, parameters: BTreeSet::new(), version: Some(u32::MAX) };
    for (owner, u) in list {
        let Some(sid) = u.step.and_then(|s| cfg.statement(s)) else { continue };
        let mq = mq_parameter(model, u);
        let how = mq.map(|(_, d)| d).or_else(|| library_direction(model, u)).map_or_else(|| access(u), |d| d.access());
        let entry = found.entry((sid.clone(), data_ids[*owner][u.item].clone())).or_default().entry(how).or_insert_with(new);
        entry.implicit &= u.implicit;
        entry.version = None;
        if let Some((name, _)) = mq {
            entry.parameters.insert(name.to_string());
        }
        // The items in a structure of the MQI passed whole that lie in one of its known fields
        // (MQOD for ObjDesc, the option structures): used as the field details give the field.
        // The statement does not name them: implicit.
        for f in mq_fields(model, *owner, u) {
            let entry = found.entry((sid.clone(), data_ids[*owner][f.item].clone())).or_default().entry(f.direction.access()).or_insert_with(new);
            entry.version = entry.version.map(|v| v.min(f.version)).filter(|v| *v > 1);
            entry.parameters.insert(f.name);
        }
    }
    for ((sid, item), all) in found {
        for (access, f) in &all {
            let mut props = places.unit();
            props.insert("access".into(), json!(access));
            props.insert("implicit".into(), json!(f.implicit));
            props.insert("mq_parameters".into(), json!(f.parameters));
            if let Some(version) = f.version {
                props.insert("mq_version".into(), json!(version));
            }
            let label = if all.len() > 1 { format!("USES[{access}]") } else { "USES".to_string() };
            g.edge_as("USES", &label, ("Statement", &sid), ("DataItem", &item), props);
        }
    }
}

/// The statements which always give what they write a value: MOVE, INITIALIZE, SET, PERFORM VARYING
/// one item, and the arithmetic statements without ON SIZE ERROR. Others may leave it as it was: READ INTO and
/// ACCEPT when they fail, STRING and UNSTRING for the positions they do not reach, a size error.
fn always_stores(statement: &Rc<Tree>) -> bool {
    let Some(inner) = statement.children().into_iter().find(|c| c.is_node()) else { return false };
    match inner.name().unwrap_or_default() {
        "moveStatement" | "initializeStatement" | "setStatement" => true,
        // What it writes are the items which it varies, FROM, before its test.
        "performStatement" => inner.has_child("varying"),
        "computeStatement" | "addStatement" | "subtractStatement" | "multiplyStatement" | "divideStatement" => {
            find(&inner, "onSizeError").is_none() && find(&inner, "notOnSizeError").is_none()
        }
        _ => false,
    }
}

/// Whether a write gives the whole item a value: not one element of a table, nor a part by
/// reference modification.
fn whole(p: &Program, u: &Use) -> bool {
    let mut at = Some(u.item);
    while let Some(i) = at {
        if p.items[i].occurs.is_some() {
            return false;
        }
        at = p.items[i].parent;
    }
    let mut node = u.node.parent();
    while let Some(n) = node {
        if n.is_node_named("statement") {
            break;
        }
        if (n.is_node_named("identifier") || n.is_node_named("identifier_format2")) && find(&n, "referenceModifier").is_some() {
            return false;
        }
        node = n.parent();
    }
    true
}

/// Where each item of a program is in a walk of its records from the top: `(first, end)`, so
/// that the items inside an item, by their parents, and the item itself are those whose
/// `first` is in `first..end`: whether one item is another or a group around it, as a
/// comparison of numbers.
fn spans(p: &Program) -> Vec<(usize, usize)> {
    let mut below: Vec<Vec<usize>> = vec![Vec::new(); p.items.len()];
    let mut tops = Vec::new();
    for (i, item) in p.items.iter().enumerate() {
        match item.parent {
            Some(up) => below[up].push(i),
            None => tops.push(i),
        }
    }
    let mut out = vec![(0, 0); p.items.len()];
    let mut at = 0;
    // (item, whether its insides are done)
    let mut todo: Vec<(usize, bool)> = tops.iter().rev().map(|&i| (i, false)).collect();
    while let Some((i, done)) = todo.pop() {
        if done {
            out[i].1 = at;
            continue;
        }
        out[i].0 = at;
        at += 1;
        todo.push((i, true));
        todo.extend(below[i].iter().rev().map(|&c| (c, false)));
    }
    out
}

/// The item whose storage an item is in: its level 01 or 77 item, or the one which that
/// redefines, or the first record of the record area. Two items can share storage ([`share_storage`]) only if this is the same.
pub(crate) fn storage_root(p: &Program, item: usize) -> usize {
    first_there(p, p.record_of(item))
}

/// The bytes of an item in its record; `by`: those of the item of the linkage section there which has its address
/// ([`Def::by`]). None if they are not known.
fn bytes(model: &Model, owner: usize, item: usize, by: Option<(usize, usize, bool)>) -> Option<(u64, u64)> {
    let at = crate::shared::range(&model.programs[owner], item)?;
    match by {
        None => Some(at),
        Some((_, _, true)) => None,
        Some((owner, item, false)) => crate::shared::range(&model.programs[owner], item).map(|(from, to)| (at.0 + from, at.0 + to)),
    }
}

/// Clears the bits `from..to`.
fn clear_bits(bits: &mut [u64], from: usize, to: usize) {
    let mut i = from;
    while i < to {
        if i % 64 == 0 && i + 64 <= to {
            bits[i / 64] = 0;
            i += 64;
        } else {
            bits[i / 64] &= !(1 << (i % 64));
            i += 1;
        }
    }
}

/// A write which may reach reads.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Def {
    pub owner: usize,
    pub root: usize,
    pub first: usize,
    pub node: usize,
    pub item: usize,
    pub kills: bool,
    /// Written by the name of an item of the linkage section, for which the storage from `item` on is after SET ADDRESS OF:
    /// its program, the item, and whether it is not known where in the record it begins.
    pub by: Option<(usize, usize, bool)>,
}

/// The reads of a program, by the item and the statement, with the writes which reach them.
pub(crate) type Into<'a> = BTreeMap<(&'a String, &'a String), BTreeSet<&'a String>>;

pub(crate) fn node_index(cfg: &Cfg) -> HashMap<Node, usize> {
    cfg.nodes.iter().enumerate().map(|(i, n)| (*n, i)).collect()
}

/// The writes of the statements of a program, and its reads: the node, the program of the item and the item. Both in
/// order, each once.
pub(crate) fn events(model: &Model, q: usize, cfg: &Cfg, list: &[(usize, &Use)], spans_of: &mut HashMap<usize, Vec<(usize, usize)>>) -> (Vec<Def>, Vec<(usize, usize, usize)>) {
    let flow = &model.programs[q].flow;
    let stores = |u: &Use| match u.step.map(|s| &flow.steps[s].kind) {
        // The item which a PERFORM varies the most often, before its test.
        Some(StepKind::Round(_)) => u.access == Access::Update && !u.may_keep,
        Some(StepKind::Statement(t)) => always_stores(t) || (u.implicit && u.access == Access::Write && crate::sql::below(t, "execSQLStatement").is_some()),
        _ => false,
    };
    let index = node_index(cfg);
    let node_of = |u: &Use| u.step.and_then(|s| index.get(&if cfg.rounds.contains_key(&s) { Node::Round(s) } else { Node::Statement(s) }).copied());
    // The conditions of a PERFORM VARYING are read at its test. The FROM value of an item after AFTER is read first, and again
    // when the item before it has changed (HRLHLHPDFB01).
    let tested = |u: &Use, n: usize| {
        let test = match cfg.nodes[n] {
            Node::Statement(s) if cfg.tests.contains(&s) => index.get(&Node::Test(s)).copied(),
            _ => None,
        };
        let within = |name: &str| u.node.ancestor(name).is_some();
        match test {
            Some(test) if within("until") => (test, None),
            Some(test) if within("after") => (n, Some(test)),
            _ => (n, None),
        }
    };
    let mut defs: Vec<Def> = Vec::new();
    let mut reads: Vec<(usize, usize, usize)> = Vec::new();
    // The records which WRITE and REWRITE FROM fill: the keys in them are read after that, so no earlier write reaches these.
    let mut filled: HashMap<Option<usize>, Vec<(usize, usize)>> = HashMap::new();
    for (owner, u) in list.iter().filter(|(_, u)| !u.implicit && u.access == Access::Write) {
        let Some(StepKind::Statement(t)) = u.step.map(|s| &flow.steps[s].kind) else { continue };
        if t.children().iter().any(|c| c.is_node_named("writeStatement") || c.is_node_named("rewriteStatement")) {
            filled.entry(u.step).or_default().push((*owner, u.item));
        }
    }
    for (owner, u) in list {
        let Some(n) = node_of(u) else { continue };
        let (n, again) = tested(u, n);
        if u.implicit && u.access == Access::Read && filled.get(&u.step).into_iter().flatten().any(|&(o, i)| o == *owner && share_storage(&model.programs[o], i, u.item)) {
            continue;
        }
        // An argument of the MQI or of a routine of the library is read, written or both as its parameter's direction says;
        // a call may still leave it (it ends no earlier write).
        let (access, by_reference) = match mq_parameter(model, u).map(|(_, d)| d).or_else(|| library_direction(model, u)) {
            Some(crate::mq::Direction::Input) => (Access::Read, false),
            Some(crate::mq::Direction::Output) => (Access::Write, false),
            Some(crate::mq::Direction::InputOutput) => (Access::Update, false),
            None => (u.access, u.access == Access::Any && (u.argument.is_some() || u.in_out)),
        };
        let p = &model.programs[*owner];
        if matches!(access, Access::Write | Access::Update | Access::ReadWrite) || by_reference {
            let kills = !by_reference && (stores(u) && whole(p, u) || (u.implicit && access == Access::Write && !u.may_keep));
            let first = spans_of.entry(*owner).or_insert_with(|| spans(p))[u.item].0;
            defs.push(Def { owner: *owner, root: storage_root(p, u.item), first, node: n, item: u.item, kills, by: None });
        }
        if matches!(access, Access::Read | Access::Update | Access::ReadWrite) || by_reference {
            reads.extend(std::iter::once(n).chain(again).map(|n| (n, *owner, u.item)));
        }
        // A known field of a structure of the MQI passed whole, which the call reads: what
        // reaches the call reaches it under the item in that field too. The writes of the call
        // are those of the argument, above.
        for f in mq_fields(model, *owner, u) {
            if f.direction != crate::mq::Direction::Output {
                reads.push((n, *owner, f.item));
            }
        }
    }
    defs.sort();
    defs.dedup();
    reads.sort();
    reads.dedup();
    (defs, reads)
}

/// Reaching definitions: a write reaches a read of storage it shares if some path between them
/// has no write that gives all of the written item a value.
///
/// The writes are ordered by the storage they are in (program, then [`storage_root`]), and in
/// it by [`spans`], so that the writes of one storage are a range of bits and those that a write
/// of all of an item replaces are a range inside it. The data flow runs over the nodes in
/// reverse postorder, and a read looks only at the bits of its own storage.
/// Gives the node of the write, that of the read, and the program and the number of the item read. `is_called`: the program is
/// called again, so what it leaves is there at its entries.
fn reaches(model: &Model, q: usize, cfg: &Cfg, list: &[(usize, &Use)], (shared, addresses): (&crate::shared::Shared, &crate::address::Addresses), again: &crate::again::Again, is_called: bool) -> BTreeSet<(usize, usize, usize, usize)> {
    let index = node_index(cfg);
    let mut spans_of: HashMap<usize, Vec<(usize, usize)>> = HashMap::new();
    let (mut defs, mut reads) = events(model, q, cfg, list, &mut spans_of);
    // What other programs can name is done for all programs together.
    defs.retain(|d| !shared.has(d.owner, d.root));
    reads.retain(|&(_, owner, item)| !shared.has(owner, storage_root(&model.programs[owner], item)));
    // What is written by the name of an item of the linkage section is also in the items whose address it has: it goes on
    // there when that name gets another address.
    let standing = addresses.places(q, cfg, &|record, entry| is_called && again.keeps_link(model, q, record, entry));
    let stands_for = |node: usize, record: (usize, usize)| standing.get(&(cfg.nodes[node], record)).into_iter().flatten().copied();
    let through: Vec<Def> = defs
        .iter()
        .flat_map(|d| {
            stands_for(d.node, (d.owner, d.root)).map(|x| {
                let root = storage_root(&model.programs[x.owner], x.item);
                Def { owner: x.owner, root, first: usize::MAX, node: d.node, item: x.item, kills: false, by: Some((d.owner, d.item, x.moved)) }
            })
        })
        .collect();
    defs.extend(through);
    defs.sort();
    if defs.is_empty() || reads.is_empty() {
        return BTreeSet::new();
    }
    // The range of the writes of each storage.
    let mut storage: HashMap<(usize, usize), (usize, usize)> = HashMap::new();
    for (d, def) in defs.iter().enumerate() {
        storage.entry((def.owner, def.root)).and_modify(|r| r.1 = d + 1).or_insert((d, d + 1));
    }
    // The last nodes are from the end of one call to the start of the next, one for each entry.
    let next_calls: Vec<(usize, StepId)> = model.programs[q].flow.entries.iter().enumerate().map(|(i, &e)| (cfg.nodes.len() + i, e)).collect();
    let n = cfg.nodes.len() + next_calls.len();
    let mut gen: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut kill: Vec<Vec<(usize, usize)>> = vec![Vec::new(); n];
    for (d, def) in defs.iter().enumerate() {
        gen[def.node].push(d);
        if def.kills {
            // The writes of the item and of the items in it. Those of the same node are in
            // `gen` as well, which wins.
            let (lo, hi) = storage[&(def.owner, def.root)];
            let end = spans_of[&def.owner][def.item].1;
            let range = &defs[lo..hi];
            let from = lo + range.partition_point(|e| e.first < def.first);
            let to = lo + range.partition_point(|e| e.first < end);
            kill[def.node].push((from, to));
        }
    }
    for (node, x) in cfg.nodes.iter().enumerate() {
        let Node::Statement(step) = *x else { continue };
        for (lo, hi) in addresses.renewed(q, step).filter_map(|record| storage.get(&record)) {
            kill[node].push((*lo, lo + defs[*lo..*hi].partition_point(|e| e.first < usize::MAX)));
        }
    }
    for &(next_call, entry) in &next_calls {
        kill[next_call].extend(storage.iter().filter(|((owner, root), _)| !again.is_kept(model, *owner, *root, entry)).map(|(_, range)| *range));
    }
    let mut preds: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut succs: Vec<Vec<usize>> = vec![Vec::new(); n];
    for (a, b) in &cfg.edges {
        if let (Some(&x), Some(&y)) = (index.get(a), index.get(b)) {
            preds[y].push(x);
            succs[x].push(y);
        }
    }
    if is_called {
        let of = |nodes: &mut dyn Iterator<Item = &Node>| nodes.filter_map(|x| index.get(x).copied()).collect::<BTreeSet<usize>>();
        for &(next_call, entry) in &next_calls {
            for x in of(&mut cfg.leaves.iter()) {
                preds[next_call].push(x);
                succs[x].push(next_call);
            }
            for x in of(&mut cfg.entries.get(&entry).into_iter().flatten()) {
                preds[x].push(next_call);
                succs[next_call].push(x);
            }
        }
    }
    // Reverse postorder, from the nodes nothing leads to, then from any not reached.
    let mut order: Vec<usize> = Vec::with_capacity(n);
    let mut seen = vec![false; n];
    let starts = (0..n).filter(|&x| preds[x].is_empty()).chain(0..n).collect::<Vec<_>>();
    for start in starts {
        if std::mem::replace(&mut seen[start], true) {
            continue;
        }
        let mut stack = vec![(start, 0usize)];
        while let Some(top) = stack.last_mut() {
            let (x, next) = *top;
            if let Some(&s) = succs[x].get(next) {
                top.1 += 1;
                if !std::mem::replace(&mut seen[s], true) {
                    stack.push((s, 0));
                }
            } else {
                order.push(x);
                stack.pop();
            }
        }
    }
    order.reverse();
    let mut rank = vec![0usize; n];
    for (i, &x) in order.iter().enumerate() {
        rank[x] = i;
    }
    let words = defs.len().div_ceil(64);
    let set = |bits: &mut [u64], i: usize| bits[i / 64] |= 1 << (i % 64);
    let mut out: Vec<Vec<u64>> = (0..n)
        .map(|x| {
            let mut bits = vec![0u64; words];
            gen[x].iter().for_each(|&d| set(&mut bits, d));
            bits
        })
        .collect();
    let mut queued = vec![true; n];
    let mut scratch = vec![0u64; words];
    // Whole passes in this order, until nothing changes. A node behind waits for the next pass:
    // the end of a paragraph which thousands of statements perform is computed once in a pass,
    // not once for each of them.
    let mut again = true;
    while std::mem::take(&mut again) {
        for (r, &x) in order.iter().enumerate() {
            if !std::mem::take(&mut queued[x]) {
                continue;
            }
            scratch.iter_mut().for_each(|w| *w = 0);
            for &p in &preds[x] {
                for (w, v) in scratch.iter_mut().zip(&out[p]) {
                    *w |= v;
                }
            }
            for &(from, to) in &kill[x] {
                clear_bits(&mut scratch, from, to);
            }
            gen[x].iter().for_each(|&d| set(&mut scratch, d));
            if scratch != out[x] {
                std::mem::swap(&mut out[x], &mut scratch);
                for &s in &succs[x] {
                    queued[s] = true;
                    again |= rank[s] <= r;
                }
            }
        }
    }
    let statement = |node: usize| cfg.of_node(cfg.nodes[node]);
    let mut share: HashMap<(usize, usize, usize), bool> = HashMap::new();
    let mut pairs: BTreeSet<(usize, usize, usize, usize)> = BTreeSet::new();
    for &(node, owner, item) in &reads {
        if statement(node).is_none() {
            continue;
        }
        let p = &model.programs[owner];
        let root = storage_root(p, item);
        // Its own storage, and that of the items whose address it has.
        for place in std::iter::once(None).chain(stands_for(node, (owner, root)).map(Some)) {
            let at = place.map_or((owner, root), |x| (x.owner, storage_root(&model.programs[x.owner], x.item)));
            let Some(&(lo, hi)) = storage.get(&at) else { continue };
            for w in lo / 64..hi.div_ceil(64) {
                let mut bits = preds[node].iter().fold(0u64, |acc, &x| acc | out[x][w]);
                while bits != 0 {
                    let d = w * 64 + bits.trailing_zeros() as usize;
                    bits &= bits - 1;
                    if d < lo || d >= hi {
                        continue;
                    }
                    let def = &defs[d];
                    let meets = match (place, def.by) {
                        (None, None) => *share.entry((owner, def.item, item)).or_insert_with(|| share_storage(p, def.item, item)),
                        _ => {
                            let written = bytes(model, def.owner, def.item, def.by);
                            let read = bytes(model, at.0, place.map_or(item, |x| x.item), place.map(|x| (owner, item, x.moved)));
                            !matches!((written, read), (Some(a), Some(b)) if a.1 <= b.0 || b.1 <= a.0)
                        }
                    };
                    if meets {
                        pairs.insert((def.node, node, owner, item));
                    }
                }
            }
        }
    }
    pairs
}

/// The sets of writes of a unit which have an id: each id with the item and the writes, sorted,
/// of its set. Kept across the programs of the unit, so that two sets with the same hash are told
/// apart wherever they are: the sets of a GLOBAL item come from the programs that read it.
#[derive(Default)]
struct Sets {
    taken: HashMap<String, (String, Vec<String>)>,
}

impl Sets {
    /// The id of the set of `item` with `writes` (sorted), `<base>#<hash>`, and whether it is new.
    /// Two sets with the same hash, which 64 bits make unlikely: the later one, in the order of
    /// the programs and the reads, takes the next salt. The same set again has its id.
    fn claim(&mut self, base: &str, item: &str, writes: Vec<String>, hash: impl Fn(u32) -> u64) -> (String, bool) {
        let mut salt = 0u32;
        loop {
            let id = format!("{base}#{:016x}", hash(salt));
            match self.taken.get(&id) {
                None => {
                    self.taken.insert(id.clone(), (item.to_string(), writes));
                    return (id, true);
                }
                Some((it, ws)) if it == item && *ws == writes => return (id, false),
                Some(_) => salt += 1,
            }
        }
    }
}

/// The REACHES of the reads, through shared sets of writes (format 12): a read of an item gets the
/// `Definitions` vertex of the item and of the set of the writes which reach it, the writes go
/// to it by `DEFINES_INTO`, and it goes to the read by `REACHES`. Reads of one item that the
/// same writes reach share the vertex. A write reaches a read for an item exactly when the write
/// `DEFINES_INTO` the set that `REACHES` the read and the set is of that item.
///
/// The id of a set is `definitions:<item id without data:>#<hash>`, the hash ([`set_hash`]) of
/// the ids of its writes, sorted: the same writes give the same id in every run, whatever else
/// changed in the program. A set whose id another set of the unit has (in this program or an
/// earlier one) takes the next salt; one which is the same set as that one shares its vertex.
fn definitions(g: &mut Graph, places: &Places, into: Into, sets: &mut Sets) {
    let mut ids: HashMap<(&String, &BTreeSet<&String>), String> = HashMap::new();
    for ((item, read), writes) in &into {
        let id = match ids.get(&(*item, writes)) {
            Some(id) => id.clone(),
            None => {
                let base = format!("definitions:{}", item.strip_prefix("data:").unwrap_or(item));
                let list: Vec<String> = writes.iter().map(|w| (*w).clone()).collect();
                let (id, new) = sets.claim(&base, item, list, |salt| set_hash(writes, salt));
                if new {
                    let mut props = places.unit();
                    props.insert("item".into(), json!(item));
                    g.node("Definitions", &id, props);
                    for w in writes {
                        g.edge("DEFINES_INTO", ("Statement", w), ("Definitions", &id), places.unit());
                    }
                }
                ids.insert((*item, writes), id.clone());
                id
            }
        };
        g.edge("REACHES", ("Definitions", &id), ("Statement", read), places.unit());
    }
}

/// 64 bits of FNV-1a of the ids of the writes, sorted, each ended by a newline; a salt other than
/// 0 is hashed first.
fn set_hash(writes: &BTreeSet<&String>, salt: u32) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    let mut eat = |bytes: &[u8]| {
        for b in bytes {
            h ^= u64::from(*b);
            h = h.wrapping_mul(0x100000001b3);
        }
    };
    if salt > 0 {
        eat(format!("{salt}\n").as_bytes());
    }
    for w in writes {
        eat(w.as_bytes());
        eat(b"\n");
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The ids of the sets are told apart across the programs of a unit (T0166 review): with a
    /// hash that is always the same, a second set of a GLOBAL item (the same item id, other
    /// writes, as from a nested program) takes salt 1, and a set seen again keeps its id and is
    /// not new, so its vertex is written once.
    #[test]
    fn set_ids_unique_across_programs() {
        let mut sets = Sets::default();
        let same = |salt: u32| u64::from(salt);
        let w = |ids: &[&str]| ids.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let (base, item) = ("definitions:OUTER/FLAG", "data:OUTER/FLAG");
        let outer = sets.claim(base, item, w(&["statement:OUTER/MAIN#1"]), same);
        assert_eq!(outer, (format!("{base}#0000000000000000"), true));
        let inner = sets.claim(base, item, w(&["statement:OUTER/INNER/MAIN#1"]), same);
        assert_eq!(inner, (format!("{base}#0000000000000001"), true));
        assert_eq!(sets.claim(base, item, w(&["statement:OUTER/INNER/MAIN#1"]), same), (inner.0.clone(), false));
        assert_eq!(sets.claim(base, item, w(&["statement:OUTER/MAIN#1"]), same), (outer.0.clone(), false));
    }
}
