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
use cobaltite_semantics::{counted_from_outside, first_there, leaves_its_table, share_storage, Access, Definition, Model, Moved, Outcome, Program, Section, Target, Use};
use serde_json::json;

use super::{Graph, Places};
use crate::control::{Cfg, Node};
use crate::moved::{Order, When};
use crate::pieces::{counted_from, initialized_runs, is_one_place, meet, named, Bytes, Cuts};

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
            [(is_external, "external"), (is_static, "static"), (p.from_outside.contains(&item), "register")].into_iter().filter(|(is, _)| *is).map(|(_, reason)| reason).collect()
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
    let never = if with_reaches { never_executed(model, cfgs) } else { HashSet::new() };
    let moved = if with_reaches { cobaltite_semantics::moved(model) } else { model.programs.iter().map(|_| HashMap::new()).collect() };
    let mut between = if with_reaches { crate::shared::reaches(model, cfgs, &by_program, data_ids, (shared, addresses, &moved), (&again, calls), &mut left) } else { Vec::new() };
    for (q, list) in by_program.iter().enumerate() {
        uses(g, places, model, &cfgs[q], list, data_ids);
        if with_reaches {
            let pairs = |is_called: bool| reaches(model, q, &cfgs[q], list, (shared, addresses, &moved, &calls[q]), &again, is_called);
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
            // What is never executed gives nothing to what can be.
            into.retain(|(_, to), writes| {
                if !never.contains(to) {
                    writes.retain(|from| !never.contains(from));
                }
                !writes.is_empty()
            });
            definitions(g, places, into, &mut sets);
        }
    }
    for (q, p) in model.programs.iter().enumerate() {
        sql_edges(g, places, p, &cfgs[q], &data_ids[q], parse_sql);
        file_edges(g, places, model, q, ids, &cfgs[q]);
    }
    left
}

/// The statements which no way leads to from the entries of their program, its declaratives or a HANDLE of CICS. None of a program
/// whose flow is not known as a whole.
fn never_executed<'a>(model: &Model, cfgs: &'a [Cfg]) -> HashSet<&'a String> {
    let mut out = HashSet::new();
    for (p, cfg) in model.programs.iter().zip(cfgs).filter(|(p, _)| p.flow.complete && p.gaps.is_empty() && !p.flow.entries.is_empty()) {
        let reach = p.flow.reach();
        out.extend(cfg.statements.iter().filter(|(&step, _)| reach.steps.get(step) == Some(&false)).map(|(_, id)| id));
    }
    out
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
    let first_index = p.items.len() - p.indexes.len().min(p.items.len());
    for (i, item) in p.items.iter().enumerate() {
        // A special register: no text describes it, so it has no place, level, section or offset.
        let register = p.registers.iter().find(|r| r.item == i).map(|r| (r.name.as_str(), r.is_untold));
        if let Some((name, is_untold)) = register.or((p.return_code.item == Some(i)).then_some(("RETURN-CODE", p.return_code.is_shared_untold))) {
            let mut props = places.unit();
            props.insert("name".into(), json!(name));
            props.insert("special_register".into(), json!(true));
            if is_untold {
                props.insert("unknown".into(), json!(["register"]));
            }
            g.node("DataItem", &ids[i], props);
            g.edge("DEFINES", ("Program", &program), ("DataItem", &ids[i]), places.unit());
            continue;
        }
        let mut props = places.of(&item.node);
        // An index-name: with its table, and without what only an entry has.
        if let Some(index) = p.indexes.get(i.wrapping_sub(first_index)).filter(|x| Rc::ptr_eq(&x.name_node, &item.node)) {
            props.insert("name".into(), json!(index.name.to_uppercase()));
            props.insert("section".into(), json!(section(&item.section)));
            props.insert("usage".into(), json!("index-name"));
            props.insert("index_of".into(), json!(ids[index.item]));
            g.node("DataItem", &ids[i], props);
            g.edge("DEFINES", ("Program", &program), ("DataItem", &ids[i]), places.unit());
            continue;
        }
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
        layout(&mut props, item, sizes, p.untold_layout(i), (p.is_after_unbounded(i), p.is_unbounded_group(i)));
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
/// `assumed` has `layout` for its `!`: rules which are only assumed, or a point which no manual settles, decide it. Where it cannot be
/// told, its `?`, `unknown` has `layout`. Where the storage rules of the version are not known (`sizes`
/// false, T0436), as `layout` refuses such a version, none of this is told: `unknown` has `storage-rules`, and
/// the program has the reason as `storage_unknown`.
/// `untold`: whether the offset and whether the length are not told, as the size of an address is not (`Program::untold_layout`).
/// `unbounded`: whether it is after OCCURS UNBOUNDED, and whether it is a group with it.
fn layout(
    props: &mut serde_json::Map<String, serde_json::Value>,
    item: &cobaltite_semantics::DataItem,
    sizes: bool,
    untold: (bool, bool),
    (is_after_unbounded, is_unbounded_group): (bool, bool),
) {
    match item.layout {
        _ if !sizes => {
            props.insert("unknown".into(), json!(["storage-rules"]));
        }
        Some(l) => {
            // Neither has a greatest number: it is not unknown, but there is none.
            if is_after_unbounded || is_unbounded_group || item.occurs.is_some_and(|o| o.unbounded) {
                props.insert("unbounded".into(), json!(true));
            }
            if !is_after_unbounded && !untold.0 {
                props.insert("offset".into(), json!(l.offset));
            }
            // A group with OCCURS UNBOUNDED in it has no greatest length.
            if !is_unbounded_group && !untold.1 {
                props.insert("length".into(), json!(l.size));
            }
            if untold.0 && !is_after_unbounded || untold.1 && !is_unbounded_group {
                props.insert("unknown".into(), json!(["layout"]));
            }
            if l.moves && !untold.0 {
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

/// Whether `node` is inside the statement `wrapper`, not in a statement nested in it.
fn inside_statement(node: &Rc<Tree>, wrapper: &Rc<Tree>) -> bool {
    let mut at = node.parent();
    while let Some(n) = at {
        if Rc::ptr_eq(&n, wrapper) {
            return true;
        }
        if n.is_node_named("statement") {
            return false;
        }
        at = n.parent();
    }
    false
}

/// Whether a node is inside an embedded statement, whose reasons are its own.
fn inside_embedded(node: &Rc<Tree>, wrapper: &Rc<Tree>) -> bool {
    let mut at = Some(node.clone());
    while let Some(n) = at {
        if Rc::ptr_eq(&n, wrapper) {
            return false;
        }
        if ["execSQLStatement", "execCICSStatement", "execHTMLStatement"].iter().any(|e| n.is_node_named(e)) {
            return true;
        }
        at = n.parent();
    }
    false
}

/// Whether the grammar skipped text with a word or a number in the node: a node `unknown` which has one.
/// An empty group has none.
fn skipped_with_text(node: &Rc<Tree>) -> bool {
    for c in node.children() {
        if c.is_node_named("statement")
            || ["execSQLStatement", "execCICSStatement", "execHTMLStatement"].iter().any(|e| c.is_node_named(e))
        {
            continue;
        }
        if c.is_node_named("unknown") {
            if c.tokens().iter().any(|t| t.text().chars().any(|ch| ch.is_alphanumeric())) {
                return true;
            }
        } else if c.is_node() && skipped_with_text(&c) {
            return true;
        }
    }
    false
}

/// The statements with a name no place has decided, with skipped text, or a WRITE or REWRITE FILE
/// whose record the name of the file does not tell: `form` in `unknown` (design/reads.md, "`form`").
pub(crate) fn forms_unknown(p: &Program) -> HashMap<*const Tree, Vec<&'static str>> {
    let mut out = HashMap::new();
    for s in &p.flow.steps {
        let StepKind::Statement(t) = &s.kind else { continue };
        // The kind of the statement is the node inside the `statement` wrapper.
        let Some(kind) = t.children().into_iter().find(|c| c.is_node()) else { continue };
        let kname = kind.name().unwrap_or_default().to_string();
        if ["execSQLStatement", "execCICSStatement", "execHTMLStatement"].contains(&kname.as_str()) {
            continue;
        }
        let mut form = false;
        for r in &p.references {
            if !inside_statement(&r.node, t) || inside_embedded(&r.node, t) {
                continue;
            }
            // A name which is no place of the grammar (a file, a screen, a communication
            // description) is not one which the walk asks `by_place` for.
            let is_place = std::iter::successors(Some(r.node.clone()), |n| n.parent())
                .take_while(|n| !Rc::ptr_eq(n, t))
                .any(|n| n.name().is_some_and(cobaltite_semantics::is_name_kind));
            if !is_place {
                continue;
            }
            if cobaltite_semantics::by_place(&cobaltite_semantics::place(&r.node)).is_none() {
                form = true;
                break;
            }
        }
        if !form && skipped_with_text(&kind) {
            form = true;
        }
        if !form
            && matches!(kname.as_str(), "writeStatement" | "rewriteStatement")
            && kind.children().iter().any(|c| c.token().is_some_and(|t| counts_graph(&t) && t.text().eq_ignore_ascii_case("FILE")))
        {
            form = true;
        }
        if form {
            out.insert(Rc::as_ptr(t), vec!["form"]);
        }
    }
    out
}

/// Whether a token is text of the source, not skippable whitespace or a comment.
fn counts_graph(t: &cobaltite_core::data::TokenRef) -> bool {
    use cobaltite_core::data::Tag;
    t.has_tag(Tag::PROGRAM_TEXT_AREA) && !t.has_any_tag(&[Tag::COMMENT, Tag::SKIPPED]) && (t.has_tag(Tag::STRING) || !t.text().trim().is_empty())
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

/// The CALLs of which it is not known whether, or to what, they set RETURN-CODE: `return-code`; and what is not known of the areas
/// of Pro*COBOL: `address`, `oraca-text`; and the statements which perform a USE BEFORE REPORTING: `use-reporting`; and those
/// which refer to a function of the user of Micro Focus: `user-function`.
pub(crate) fn return_code_unknown(p: &Program) -> HashMap<*const Tree, Vec<&'static str>> {
    let mut out: HashMap<*const Tree, Vec<&'static str>> = HashMap::new();
    for (t, reason) in p.return_code.untold.iter().map(|t| (t, "return-code")).chain(p.untold.iter().map(|(t, reason)| (t, *reason))) {
        out.entry(Rc::as_ptr(t)).or_default().push(reason);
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
/// program or an entry point of the file has its name. `Some(None)`: the routine does not look at it, as byte-count and the
/// buffer of CBL_READ_FILE with the literal 128 for flags (HRCLRHCALL3K).
fn library_direction(model: &Model, u: &Use) -> Option<Option<crate::mq::Direction>> {
    let argument = u.argument.filter(|_| u.access == Access::Any)?;
    let done = cobaltite_semantics::calls::of_executed_routine(model, u.program, argument)?;
    Some(match (done.reads, done.writes) {
        (true, true) => Some(crate::mq::Direction::InputOutput),
        (false, true) => Some(crate::mq::Direction::Output),
        (true, false) => Some(crate::mq::Direction::Input),
        (false, false) => None,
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
        let direction = mq.map(|(_, d)| Some(d)).or_else(|| library_direction(model, u));
        if direction == Some(None) {
            continue;
        }
        let how = direction.flatten().map_or_else(|| access(u), |d| d.access());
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

/// The nearest statement around a name.
fn own_statement(node: &Rc<Tree>) -> Option<*const Tree> {
    std::iter::successors(node.parent(), |n| n.parent()).find(|n| n.is_node_named("statement")).map(|n| Rc::as_ptr(&n))
}

/// The names of items which the statements of a program have and do not write, by the statement, the program of the item and the item.
fn names_beside(model: &Model, q: usize, list: &[(usize, &Use)]) -> HashMap<(Option<*const Tree>, usize, usize), Vec<Rc<Tree>>> {
    let written: HashSet<*const Tree> = list.iter().filter(|(_, u)| matches!(u.access, Access::Write | Access::Update | Access::ReadWrite)).map(|(_, u)| Rc::as_ptr(&u.node)).collect();
    let mut out: HashMap<(Option<*const Tree>, usize, usize), Vec<Rc<Tree>>> = HashMap::new();
    for r in model.programs[q].references.iter().filter(|r| !written.contains(&Rc::as_ptr(&r.node))) {
        if let Outcome::Resolved(Target { program, definition: Definition::Item(item) }) = r.outcome {
            out.entry((own_statement(&r.node), program, item)).or_default().push(r.node.clone());
        }
    }
    out
}

/// The statements which always give what they write a value: MOVE, INITIALIZE, SET, PERFORM VARYING
/// one item, and the arithmetic statements without ON SIZE ERROR. Others may leave it as it was: READ INTO and
/// ACCEPT when they fail, STRING and UNSTRING for the positions they do not reach, a size error.
fn always_stores(statement: &Rc<Tree>) -> bool {
    let Some(inner) = statement.children().into_iter().find(|c| c.is_node()) else { return false };
    match inner.name().unwrap_or_default() {
        "moveStatement" | "initializeStatement" | "setStatement" => true,
        // WAIT: STATUS always gets a value; RETURNING may keep it (may_keep of its use, DFL-1014, DFL-1052).
        "waitStatement" => true,
        // What it writes are the items which it varies, FROM, before its test.
        "performStatement" => inner.has_child("varying"),
        // The index of the table, whose value from before is ignored (HRLHLHPDFC01).
        "searchStatement" => inner.child_tokens().iter().any(|t| t.text().eq_ignore_ascii_case("ALL")),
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

/// The bytes `at` of a record of the linkage section, in the record of the item which has its address: `item`, or something in
/// it (`moved`). None if they are not known.
fn bytes_there(p: &Program, item: usize, moved: bool, at: Option<Bytes>) -> Option<Bytes> {
    let (start, _) = crate::shared::range(p, item).filter(|_| !moved)?;
    at.map(|(from, to)| (start + from, start + to))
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
    /// It gives all of the item a value.
    pub kills: bool,
    /// The bytes which it writes, if they are known.
    pub at: Option<Bytes>,
    /// It gives all of these bytes a value.
    pub sets: bool,
    /// Written by the name of an item of the linkage section, for which the storage from `item` on is after SET ADDRESS OF:
    /// its program, the item, and whether it is not known where in the record it begins.
    pub by: Option<(usize, usize, bool)>,
    /// When in its statement, for an item which a count moves ([`crate::moved`]).
    pub when: When,
}

/// A read: the node, the program of the item, the item, the bytes, if they are known, and when in its statement.
pub(crate) type Read = (usize, usize, usize, Option<Bytes>, When);

/// The reads of a program, by the item and the statement, with the writes which reach them.
pub(crate) type Into<'a> = BTreeMap<(&'a String, &'a String), BTreeSet<&'a String>>;

pub(crate) fn node_index(cfg: &Cfg) -> HashMap<Node, usize> {
    cfg.nodes.iter().enumerate().map(|(i, n)| (*n, i)).collect()
}

/// The writes of the statements of a program, and its reads. Both in order, each once.
pub(crate) fn events(model: &Model, q: usize, cfg: &Cfg, list: &[(usize, &Use)], spans_of: &mut HashMap<usize, Vec<(usize, usize)>>, is_ordered: bool) -> (Vec<Def>, Vec<Read>) {
    let flow = &model.programs[q].flow;
    let stores = |u: &Use| match u.step.map(|s| &flow.steps[s].kind) {
        // What a statement sets after the procedures it performs, and the item which a PERFORM varies the most often, before its
        // test.
        Some(StepKind::Round(of)) => !u.may_keep && (u.access == Access::Update || matches!(&flow.steps[*of].kind, StepKind::Statement(t) if always_stores(t))),
        Some(StepKind::Statement(t)) => !u.may_keep && (always_stores(t) || u.implicit && u.access == Access::Write && crate::sql::below(t, "execSQLStatement").is_some()),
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
    let counted = std::cell::OnceCell::new();
    let beside = std::cell::OnceCell::new();
    let mut defs: Vec<Def> = Vec::new();
    let mut reads: Vec<Read> = Vec::new();
    let mut order = Order::new(is_ordered);
    // The names which each step writes.
    let mut written: HashMap<StepId, Vec<Rc<Tree>>> = HashMap::new();
    if is_ordered {
        for (_, u) in list.iter().filter(|(_, u)| !u.implicit && !matches!(u.access, Access::Read | Access::Length)) {
            if let Some(step) = u.step {
                written.entry(step).or_default().push(u.node.clone());
            }
        }
    }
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
        let (access, by_reference) = match mq_parameter(model, u).map(|(_, d)| Some(d)).or_else(|| library_direction(model, u)) {
            Some(None) => continue,
            Some(Some(crate::mq::Direction::Input)) => (Access::Read, false),
            Some(Some(crate::mq::Direction::Output)) => (Access::Write, false),
            Some(Some(crate::mq::Direction::InputOutput)) => (Access::Update, false),
            None => (u.access, u.access == Access::Any && (u.argument.is_some() || u.in_out)),
        };
        let (read_when, write_when) = u.step.map_or((When::Free, When::Free), |step| order.of(&flow.steps[step], u, &|| written.get(&step).cloned().unwrap_or_default()));
        let p = &model.programs[*owner];
        let all = crate::shared::range(p, u.item).filter(|(from, to)| from < to);
        // What is called gets the address, and can go to the other elements.
        let (at, is_part) = if by_reference || access != u.access { (all, false) } else { named(p, u) };
        if matches!(access, Access::Write | Access::Update | Access::ReadWrite) || by_reference {
            let is_whole = whole(p, u);
            let is_set = !by_reference && u.implicit && access == Access::Write && !u.may_keep;
            let is_stored = !by_reference && stores(u);
            let kills = is_stored && is_whole || is_set;
            let sets = at.is_some() && (is_stored && (is_whole || is_part) || is_set && is_whole);
            let first = spans_of.entry(*owner).or_insert_with(|| spans(p))[u.item].0;
            let def = Def { owner: *owner, root: storage_root(p, u.item), first, node: n, item: u.item, kills, at, sets, by: None, when: write_when };
            let runs = at.filter(|_| sets).and_then(|at| initialized_runs(p, &model.programs[q], u, at));
            let is_group = |t: &Rc<Tree>| t.has_child("initializeStatement") && p.items[u.item].is_group();
            // Not a part by reference modification.
            let is_all = |&(from, to): &Bytes| p.items[u.item].layout.is_some_and(|l| l.size == to - from);
            match (runs, u.step.map(|s| &flow.steps[s].kind)) {
                (Some(runs), _) => {
                    // All of the group in one run: that is a write of the group as any other.
                    let is_all = matches!(runs[..], [(run, true)] if Some(run) == at);
                    defs.extend(runs.into_iter().map(|(run, is_sure)| Def { kills: kills && is_all, at: Some(run), sets: is_sure, ..def }));
                }
                // An INITIALIZE of which it is not known what it leaves.
                (None, Some(StepKind::Statement(t))) if is_group(t) => defs.push(Def { kills: false, sets: false, ..def }),
                _ => match counted.get_or_init(|| counted_from_outside(model)).get(&(*owner, u.item)).zip(at).filter(|(_, at)| sets && is_all(at)) {
                    // The occurrences which DEPENDING ON does not count keep what they have.
                    Some((tables, at)) => {
                        let from = counted_from(p, u.item, tables, at);
                        let runs = [((at.0, from), true), ((from, at.1), false)].into_iter().filter(|((from, to), _)| from < to);
                        defs.extend(runs.map(|(run, is_sure)| Def { kills: false, at: Some(run), sets: is_sure, ..def }));
                    }
                    None => defs.push(def),
                },
            }
        }
        if matches!(access, Access::Read | Access::Update | Access::ReadWrite) || by_reference {
            let places = match access {
                Access::Read => vec![at],
                _ if is_one_place(u) => vec![at],
                // `MOVE T(1) TO T(2)`: what is read is named beside what is written.
                Access::Update if access == u.access => beside.get_or_init(|| names_beside(model, q, list)).get(&(own_statement(&u.node), *owner, u.item)).map_or(vec![all], |names| {
                    let places: Option<Vec<_>> = names.iter().map(|node| named(p, &Use { node: node.clone(), ..(*u).clone() })).map(|(at, is_part)| is_part.then_some(at)).collect();
                    places.unwrap_or_else(|| vec![all])
                }),
                _ => vec![all],
            };
            for at in places {
                reads.extend(std::iter::once(n).chain(again).map(|n| (n, *owner, u.item, at, read_when)));
            }
        }
        // A known field of a structure of the MQI passed whole, which the call reads: what
        // reaches the call reaches it under the item in that field too. The writes of the call
        // are those of the argument, above.
        for f in mq_fields(model, *owner, u) {
            if f.direction != crate::mq::Direction::Output {
                reads.push((n, *owner, f.item, crate::shared::range(p, f.item).filter(|(from, to)| from < to), When::Free));
            }
        }
    }
    defs.sort();
    defs.dedup();
    reads.sort();
    reads.dedup();
    (defs, reads)
}

/// What the flow of data in one program asks of the others: the storage which they can name, the addresses, the items which a count moves, and the CALLs.
type Around<'a> = (&'a crate::shared::Shared, &'a crate::address::Addresses, &'a [HashMap<usize, Moved>], &'a [cobaltite_semantics::calls::Local]);

/// Reaching definitions: a write reaches a read of storage it shares if some path between them
/// leaves some of the bytes which both have as that write made them.
///
/// Each write is cut into pieces ([`Bits`]), one bit each. They are ordered by the storage they are in (program, then
/// [`storage_root`]), and in it by the place, so that the pieces of one storage are a range of bits and those that a write
/// replaces are a range inside it. The data flow runs over the nodes in reverse postorder, for some of the bits at a time, as a
/// program with large records has many. A read looks only at the bits of its own storage.
/// Gives the node of the write, that of the read, and the program and the number of the item read. `is_called`: the program is
/// called again, so what it leaves is there at its entries.
fn reaches(model: &Model, q: usize, cfg: &Cfg, list: &[(usize, &Use)], (shared, addresses, moved, calls): Around, again: &crate::again::Again, is_called: bool) -> BTreeSet<(usize, usize, usize, usize)> {
    let index = node_index(cfg);
    let mut spans_of: HashMap<usize, Vec<(usize, usize)>> = HashMap::new();
    let is_ordered = moved.iter().any(|m| !m.is_empty());
    let (mut defs, mut reads) = events(model, q, cfg, list, &mut spans_of, is_ordered);
    // The changes of a count are asked for before its storage is left out here.
    let of_all = if is_ordered { defs.clone() } else { Vec::new() };
    // What other programs can name is done for all programs together.
    defs.retain(|d| !shared.has(d.owner, d.root));
    reads.retain(|&(_, owner, item, _, _)| !shared.has(owner, storage_root(&model.programs[owner], item)));
    // What is written by the name of an item of the linkage section is also in the items whose address it has: it goes on
    // there when that name gets another address.
    let standing = addresses.places(q, cfg, &|record, entry| is_called && again.keeps_link(model, q, record, entry));
    let stands_for = |node: usize, record: (usize, usize)| standing.get(&(cfg.nodes[node], record)).into_iter().flatten().copied();
    let through: Vec<Def> = defs
        .iter()
        .flat_map(|d| {
            stands_for(d.node, (d.owner, d.root)).map(|x| {
                let root = storage_root(&model.programs[x.owner], x.item);
                Def { owner: x.owner, root, first: usize::MAX, node: d.node, item: x.item, kills: false, at: bytes_there(&model.programs[x.owner], x.item, x.moved, d.at), sets: false, by: Some((d.owner, d.item, x.moved)), when: d.when }
            })
        })
        .collect();
    defs.extend(through);
    defs.sort();
    if defs.is_empty() || reads.is_empty() {
        return BTreeSet::new();
    }
    // The last nodes are from the end of one call to the start of the next, one for each entry.
    let next_calls: Vec<(usize, StepId)> = model.programs[q].flow.entries.iter().enumerate().map(|(i, &e)| (cfg.nodes.len() + i, e)).collect();
    let n = cfg.nodes.len() + next_calls.len();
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
    let statement = |node: usize| cfg.of_node(cfg.nodes[node]);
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
    let mut pairs: BTreeSet<(usize, usize, usize, usize)> = BTreeSet::new();
    let moving: BTreeSet<(usize, usize)> = {
        let of_reads = reads.iter().map(|&(_, owner, item, ..)| (owner, item));
        let of_defs = defs.iter().flat_map(|d| [Some((d.owner, d.item)), d.by.map(|b| (b.0, b.1))]).flatten();
        // Of an item by whose name another storage is used, that too.
        let own = |(owner, item): (usize, usize)| (owner, storage_root(&model.programs[owner], item));
        let by_name = defs.iter().filter(|d| d.by.is_some_and(|b| moved[b.0].contains_key(&b.1))).map(|d| (d.owner, d.root));
        let by_read = reads.iter().filter(|r| moved[r.1].contains_key(&r.2)).flat_map(|r| stands_for(r.0, own((r.1, r.2))).map(|x| own((x.owner, x.item))).collect::<Vec<_>>());
        of_reads.chain(of_defs).filter(|(owner, item)| moved[*owner].contains_key(item)).map(own).chain(by_name).chain(by_read).collect()
    };
    if !moving.is_empty() {
        let first_nodes: HashSet<usize> = cfg.entries.values().flatten().filter_map(|x| index.get(x).copied()).collect();
        let ways = crate::moved::Ways { preds: &preds, succs: &succs, order: &order, entries: &first_nodes };
        let changes = changes_of_counts(model, q, cfg, (shared, addresses, moved, calls), again, (&of_all, &defs), &stands_for, if is_called { &next_calls } else { &[] });
        for &(owner, root) in &moving {
            let p = &model.programs[owner];
            let own: Vec<Def> = defs.iter().filter(|d| (d.owner, d.root) == (owner, root)).copied().collect();
            let mut readers = Vec::new();
            for read in reads.iter().filter(|r| statement(r.0).is_some()) {
                let (node, of, item, at, _) = *read;
                let record = (of, storage_root(&model.programs[of], item));
                if record == (owner, root) {
                    readers.push(crate::moved::reader(model, moved, *read, at, None));
                }
                for x in stands_for(node, record).filter(|x| (x.owner, storage_root(&model.programs[x.owner], x.item)) == (owner, root)) {
                    readers.push(crate::moved::reader(model, moved, *read, bytes_there(p, x.item, x.moved, at), Some((x.owner, x.item))));
                }
            }
            let mut renewed: Vec<(usize, crate::moved::Renewed)> = next_calls.iter().filter(|(_, entry)| !again.is_kept(model, owner, root, *entry)).map(|x| (x.0, crate::moved::Renewed::All)).collect();
            renewed.extend(cfg.nodes.iter().enumerate().filter(|(_, x)| matches!(x, Node::Statement(step) if addresses.renewed(q, *step).any(|r| r == (owner, root)))).map(|(node, _)| (node, crate::moved::Renewed::OwnNames)));
            let of_storage: BTreeSet<crate::moved::Count> = moved[owner].iter().filter(|(&i, _)| storage_root(p, i) == root).flat_map(|(_, m)| m.counts.iter().copied())
                .chain(own.iter().filter_map(|d| d.by).filter_map(|b| moved[b.0].get(&b.1)).flat_map(|m| m.counts.iter().copied()))
                .chain(readers.iter().flat_map(|r| r.spot.counts.iter().copied())).collect();
            let changes = of_storage.into_iter().filter_map(|c| Some((c, changes.get(&c)?.iter().copied().collect()))).collect();
            let spans = spans_of.entry(owner).or_insert_with(|| spans(p));
            let storage = crate::moved::Storage { model, moved, spans, defs: own, reads: readers, changes, renewed };
            pairs.extend(crate::moved::reaches(&storage, &ways, MOST_WORDS));
        }
        defs.retain(|d| !moving.contains(&(d.owner, d.root)));
        if defs.is_empty() {
            return pairs;
        }
    }
    let pieces = Bits::new(&defs);
    let storage = &pieces.storage;
    let mut gen: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut kill: Vec<Vec<(usize, usize)>> = vec![Vec::new(); n];
    for (bit, &(d, _)) in pieces.list.iter().enumerate() {
        gen[defs[d].node].push(bit);
    }
    // Those of the same node are in `gen` as well, which wins.
    for def in &defs {
        pieces.ended(&defs, def, &spans_of, &mut kill[def.node]);
    }
    for (node, x) in cfg.nodes.iter().enumerate() {
        let Node::Statement(step) = *x else { continue };
        for range in addresses.renewed(q, step).filter_map(|record| storage.get(&record)) {
            runs_of((range.from..range.to).filter(|&bit| defs[pieces.list[bit].0].by.is_none()), &mut kill[node]);
        }
    }
    for &(next_call, entry) in &next_calls {
        kill[next_call].extend(storage.iter().filter(|((owner, root), _)| !again.is_kept(model, *owner, *root, entry)).map(|(_, range)| (range.from, range.to)));
    }
    let words = pieces.list.len().div_ceil(64);
    let most = (MOST_WORDS / n.max(1)).max(1);
    let mut share: HashMap<(usize, usize, usize), bool> = HashMap::new();
    for chunk in (0..words).step_by(most) {
        let words = most.min(words - chunk);
        // The bits of this round, counted from its first one.
        let (first_bit, last_bit) = (chunk * 64, (chunk + words) * 64);
        let gen: Vec<Vec<usize>> = gen.iter().map(|all| all.iter().filter(|&&b| (first_bit..last_bit).contains(&b)).map(|b| b - first_bit).collect()).collect();
        let kill: Vec<Vec<(usize, usize)>> = kill
            .iter()
            .map(|all| all.iter().map(|&(from, to)| (from.max(first_bit), to.min(last_bit))).filter(|(from, to)| from < to).map(|(from, to)| (from - first_bit, to - first_bit)).collect())
            .collect();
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
        for &(node, owner, item, read, _) in &reads {
            if statement(node).is_none() {
                continue;
            }
            let p = &model.programs[owner];
            let root = storage_root(p, item);
            // Its own storage, and that of the items whose address it has.
            for place in std::iter::once(None).chain(stands_for(node, (owner, root)).map(Some)) {
                let at = place.map_or((owner, root), |x| (x.owner, storage_root(&model.programs[x.owner], x.item)));
                let read = place.map_or(read, |x| bytes_there(&model.programs[x.owner], x.item, x.moved, read));
                for (lo, hi) in pieces.of_read(at, read) {
                    let (lo, hi) = (lo.max(first_bit), hi.min(last_bit));
                    if lo >= hi {
                        continue;
                    }
                    for w in lo / 64..hi.div_ceil(64) {
                        let mut bits = preds[node].iter().fold(0u64, |acc, &x| acc | out[x][w - chunk]);
                        while bits != 0 {
                            let bit = w * 64 + bits.trailing_zeros() as usize;
                            bits &= bits - 1;
                            if bit < lo || bit >= hi {
                                continue;
                            }
                            let (d, written) = pieces.list[bit];
                            let def = &defs[d];
                            // Items of one table can lie between each other, so that their bytes alone do not tell.
                            let shares = place.is_some() || def.by.is_some() || *share.entry((owner, def.item, item)).or_insert_with(|| share_storage(p, def.item, item));
                            if shares && !matches!((written, read), (Some(a), Some(b)) if !meet(a, b)) {
                                pairs.insert((def.node, node, owner, item));
                            }
                        }
                    }
                }
            }
        }
    }
    pairs
}

/// Where each count of a table changes in a program (design/dataflow.md, "The nodes which change a count"). `defs`: the writes by the names in the
/// program, those of shared storage too, and those with what an item of the linkage section stands for; `next_calls`: the nodes from the end of a call to
/// the next one.
#[allow(clippy::too_many_arguments)]
fn changes_of_counts<P: Iterator<Item = crate::address::Place>>(model: &Model, q: usize, cfg: &Cfg, (shared, addresses, moved, calls): Around, again: &crate::again::Again, (own, all): (&[Def], &[Def]), stands_for: &dyn Fn(usize, (usize, usize)) -> P, next_calls: &[(usize, StepId)]) -> crate::moved::Changes {
    let counts: BTreeSet<crate::moved::Count> = moved.iter().flat_map(HashMap::values).flat_map(|m| m.counts.iter().copied()).collect();
    let mut out: crate::moved::Changes = HashMap::new();
    for (owner, item) in counts {
        let p = &model.programs[owner];
        let root = storage_root(p, item);
        let bytes = crate::shared::range(p, item);
        let mut nodes: BTreeSet<(usize, When)> = BTreeSet::new();
        for d in own.iter().chain(all.iter().filter(|d| d.by.is_some())) {
            let is_same = d.owner == owner && share_storage(p, d.item, item) && !matches!((d.at, bytes), (Some(a), Some(b)) if !meet(a, b));
            // The count is in a record of the linkage section which stands for what is written.
            let stands = || d.node < cfg.nodes.len() && stands_for(d.node, (owner, root)).any(|x| (x.owner, storage_root(&model.programs[x.owner], x.item)) == (d.owner, d.root));
            if is_same || stands() {
                nodes.insert((d.node, d.when));
            }
        }
        for (node, x) in cfg.nodes.iter().enumerate() {
            let Node::Statement(step) = *x else { continue };
            let is_given = addresses.given_at(q, step).any(|record| record == (owner, root));
            // What is called can change it by its own name.
            let is_called = shared.has(owner, root) && (calls.iter().any(|c| c.step == step) || again.leaving(q).contains(&step));
            if is_given || is_called {
                nodes.insert((node, When::Free));
            }
        }
        for &(node, entry) in next_calls {
            if !stays_until_next_call(model, shared, again, (owner, item), entry) {
                nodes.insert((node, When::Free));
            }
        }
        if !nodes.is_empty() {
            out.insert((owner, item), nodes);
        }
    }
    out
}

/// Whether a count has the same value at the start of the next call of its program: it is in WORKING-STORAGE or in a file of the program, no other one
/// can name it, and it is not new in each call, as in an INITIAL program.
pub(crate) fn stays_until_next_call(model: &Model, shared: &crate::shared::Shared, again: &crate::again::Again, (owner, item): (usize, usize), entry: StepId) -> bool {
    let p = &model.programs[owner];
    let root = storage_root(p, item);
    matches!(p.items[root].section, Section::WorkingStorage | Section::File) && !shared.has(owner, root) && again.is_kept(model, owner, root, entry)
}

/// The most words of bits which the data flow holds at a time, over all nodes: 256 MB.
const MOST_WORDS: usize = 1 << 25;

/// Adds numbers, which go up, as ranges.
fn runs_of(numbers: impl Iterator<Item = usize>, out: &mut Vec<(usize, usize)>) {
    let mut run: Option<(usize, usize)> = None;
    for i in numbers {
        match &mut run {
            Some((_, to)) if *to == i => *to += 1,
            _ => out.extend(run.replace((i, i + 1))),
        }
    }
    out.extend(run);
}

/// The bits of one storage: first the pieces of writes with known bytes, by their section ([`Cuts`]), then, from `unknown` on,
/// the writes of which the bytes are not known, by [`Def::first`].
struct Range {
    from: usize,
    unknown: usize,
    to: usize,
    cuts: Cuts,
    /// Where each section begins, and at last `unknown`.
    sections: Vec<usize>,
}

/// The writes cut into pieces, a bit each: the number of the write, and the bytes of the piece.
struct Bits {
    list: Vec<(usize, Option<Bytes>)>,
    storage: HashMap<(usize, usize), Range>,
}

impl Bits {
    /// `defs`: sorted.
    fn new(defs: &[Def]) -> Bits {
        let (mut list, mut storage) = (Vec::new(), HashMap::new());
        let mut start = 0;
        for all in defs.chunk_by(|a, b| (a.owner, a.root) == (b.owner, b.root)) {
            let from = list.len();
            let cuts = Cuts::new(all.iter().filter(|d| d.sets).filter_map(|d| d.at));
            let mut known: Vec<(usize, usize, Bytes)> = Vec::new();
            for (i, def) in all.iter().enumerate() {
                if let Some(at) = def.at {
                    let (first, end) = cuts.sections(at);
                    known.extend((first..end).map(|section| (section, start + i, cuts.within(section, at))));
                }
            }
            known.sort_unstable();
            let last = known.last().map_or(0, |k| k.0 + 1);
            let sections = (0..=last).map(|section| from + known.partition_point(|k| k.0 < section)).collect();
            list.extend(known.into_iter().map(|(_, d, bytes)| (d, Some(bytes))));
            let unknown = list.len();
            list.extend(all.iter().enumerate().filter(|(_, d)| d.at.is_none()).map(|(i, _)| (start + i, None)));
            storage.insert((all[0].owner, all[0].root), Range { from, unknown, to: list.len(), cuts, sections });
            start += all.len();
        }
        Bits { list, storage }
    }

    /// The bits of the pieces with some of these bytes. A piece of the first or the last section may have others.
    fn sections(range: &Range, at: Bytes) -> (usize, usize) {
        let (first, end) = range.cuts.sections(at);
        let of = |section: usize| range.sections.get(section).copied().unwrap_or(range.unknown);
        (of(first), of(end))
    }

    /// The bits which a read of these bytes looks at.
    fn of_read(&self, storage: (usize, usize), at: Option<Bytes>) -> Vec<(usize, usize)> {
        let Some(range) = self.storage.get(&storage) else { return Vec::new() };
        match at {
            Some(at) => vec![Bits::sections(range, at), (range.unknown, range.to)],
            None => vec![(range.from, range.to)],
        }
    }

    /// The bits which a write ends: the pieces in its bytes, if it gives all of them a value; and what is written to the item
    /// and the items in it at bytes which are not known, if it gives all of the item one.
    fn ended(&self, defs: &[Def], def: &Def, spans_of: &HashMap<usize, Vec<(usize, usize)>>, out: &mut Vec<(usize, usize)>) {
        let range = &self.storage[&(def.owner, def.root)];
        if let Some(at) = def.at.filter(|_| def.sets) {
            out.push(Bits::sections(range, at));
        }
        if !def.kills {
            return;
        }
        let end = spans_of[&def.owner][def.item].1;
        let unknown = &self.list[range.unknown..range.to];
        let below = |first: usize| range.unknown + unknown.partition_point(|&(d, _)| defs[d].first < first);
        out.push((below(def.first), below(end)));
        if !def.sets {
            let inside = |&bit: &usize| {
                let e = &defs[self.list[bit].0];
                e.by.is_none() && (def.first..end).contains(&e.first)
            };
            runs_of((range.from..range.unknown).filter(inside), out);
        }
    }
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
