//! The graph of the programs of a source file: typed vertices and edges, written as the JSON
//! lines of the APOC export of Neo4j, which the Neo4j importer of ArcadeDB reads. The format,
//! the ids and the positions are those of `docs/ai/graph-export/README.md`.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Component, Path, PathBuf};
use std::rc::Rc;

use cobaltite_core::data::{Position, Token};
use cobaltite_core::password::in_statement;
use cobaltite_core::sources::SourceBytes;
use cobaltite_core::trees::Tree;
use cobaltite_semantics::flow::StepKind;
use cobaltite_semantics::Model;
use serde_json::{json, Map, Value};

mod address;
mod again;
mod calls;
mod cics;
mod control;
mod data;
mod handles;
mod pieces;
mod shared;
pub mod mq;
mod returns;
mod ids;
mod sql;
pub use ids::program_ids;
pub use calls::{links, shared, Links, LINKAGE_MEMORY};
use control::{control, Cfg};

/// The version of the format, part of the key of a unit. It rises when a shape or a value is new, not when a result is
/// corrected: the key has the hash of the executable too.
pub const FORMAT: u32 = 25;

/// How the path of a copybook which comes with cobaltite begins, as `<builtin>/oracle/SQLCA.cpy`.
const BUILT_IN: &str = "<builtin>";

/// The longest `text` of a statement, in characters.
const TEXT_LENGTH: usize = 200;

/// Vertices and edges, each a line of JSON.
#[derive(Default, Debug)]
pub struct Graph {
    pub nodes: Vec<String>,
    pub edges: Vec<String>,
    /// The interface summary of each program, which the links are made from ([`links`]).
    pub interface: Vec<Value>,
}

/// A short key for the APOC id of an edge, from our id: 64 bits of FNV-1a as hex.
pub fn edge_key(id: &str) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in id.as_bytes() {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("e{h:016x}")
}

/// The properties without those whose value is empty: an empty list, empty string or false.
fn without_empty(properties: Map<String, Value>) -> Map<String, Value> {
    properties
        .into_iter()
        .filter(|(k, v)| !matches!(v, Value::Null) && !(matches!(v, Value::Bool(false)) && k != "found" && k != "analysed") && !v.as_array().is_some_and(|a| a.is_empty()) && !v.as_str().is_some_and(|s| s.is_empty()))
        .collect()
}

impl Graph {
    /// The lines, vertices first, as an APOC export has them.
    pub fn lines(&self) -> impl Iterator<Item = String> + '_ {
        self.nodes.iter().chain(&self.edges).cloned()
    }

    // IMPORT DATABASE of ArcadeDB takes a file for one of Neo4j only when it holds `"type":"node","id":"`
    // (tried on the container of tools/arcadedb.sh), so the keys are written in the order of APOC, not
    // sorted. A vertex has no property `id`: the importer puts the APOC id there itself.

    fn node(&mut self, label: &str, id: &str, properties: Map<String, Value>) {
        self.nodes.push(format!("{{\"type\":\"node\",\"id\":{},\"labels\":{},\"properties\":{}}}", json!(id), json!([label]), Value::Object(without_empty(properties))));
    }

    /// A reason in `unknown` of a vertex which is there already.
    fn tell(&mut self, id: &str, reason: &str) {
        let start = format!("{{\"type\":\"node\",\"id\":{},", json!(id));
        let Some(line) = self.nodes.iter_mut().find(|l| l.starts_with(&start)) else { return };
        let at = line.find("\"properties\":").expect("a vertex has properties") + 13;
        let mut properties: Map<String, Value> = serde_json::from_str(&line[at..line.len() - 1]).expect("it was written here");
        let all = properties.entry("unknown").or_insert_with(|| json!([]));
        all.as_array_mut().expect("a list").push(json!(reason));
        line.replace_range(at.., &format!("{}}}", Value::Object(properties)));
    }

    fn edge(&mut self, label: &str, from: (&str, &str), to: (&str, &str), properties: Map<String, Value>) {
        self.edge_as(label, label, from, to, properties)
    }

    /// An edge whose id has `in_id` for the label, such as `FLOWS_TO[false]` where two edges of
    /// one label join the same vertices.
    fn edge_as(&mut self, label: &str, in_id: &str, from: (&str, &str), to: (&str, &str), properties: Map<String, Value>) {
        let id = format!("{} {in_id} {}", from.1, to.1);
        let mut p = Map::new();
        p.insert("id".into(), json!(id));
        p.extend(properties);
        let end = |(l, i): (&str, &str)| format!("{{\"id\":{},\"labels\":{}}}", json!(i), json!([l]));
        // The APOC id of an edge is only its local key: ArcadeDB keeps our id from properties.id.
        let local = edge_key(&id);
        self.edges.push(format!(
            "{{\"type\":\"relationship\",\"id\":{},\"label\":{},\"start\":{},\"end\":{},\"properties\":{}}}",
            json!(local),
            json!(label),
            end(from),
            end(to),
            Value::Object(without_empty(p))
        ));
    }
}

/// What a unit gives: its lines, and the interface summary of each of its programs.
pub struct Unit {
    pub lines: Vec<String>,
    pub interface: Vec<Value>,
    /// The bytes of the source and of what it includes which are no character of the encoding, which
    /// the graph reads as U+FFFD: filled in by whoever parsed the source.
    pub bad_bytes: Vec<BadBytes>,
    /// The warnings and errors of what was read which the graph does not show, such as a line which is not supported or
    /// a point of behaviour no manual settles which was accepted: filled in by whoever parsed the source.
    pub warnings: Vec<Warning>,
    /// Why the lines are not all of the file: the source could not be parsed, `warnings` has the errors of the parser, and
    /// the programs after the place of the error are missing. One which the error cut has `cut`.
    pub failed: Option<String>,
    /// The source is a copybook which cannot be read alone: no fault, but the lines are not all of the file either.
    pub is_only_part: bool,
}

/// A warning or error of what was read for a unit, at its place; `line` and `column` are `None` where only
/// the file is known (a preprocessing problem which no statement of the source tells).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Warning {
    /// `error` rather than `warning`, as `check --json` has it.
    pub is_error: bool,
    /// `info`, which `analyze` does not tell on standard error.
    pub is_info: bool,
    pub file: String,
    pub line: Option<u32>,
    pub column: Option<u32>,
    /// The line and column of its end, where it is about a word.
    pub end: Option<(u32, u32)>,
    /// The COPY statements which the word came through, the outermost first: file, line and column.
    pub copy: Vec<(String, u32, u32)>,
    /// As `check --json` names it: the code of the point (`USR001`), the ID of the warning
    /// (`check.source.lone-cr`), `check.preprocessing.problem`, or that of a message of the parser.
    pub id: String,
    /// As `check --json` has it: `unspecified` for a point, else the kind of the warning (`source`,
    /// `preprocessing`, `problem`, `uncertain`, `syntax`, `dialect`).
    pub kind: String,
    /// Of a point: its name, its class, the level which accepted it and, with `measured`, the source as name and
    /// version; `None` otherwise.
    pub name: Option<String>,
    pub class: Option<String>,
    pub level: Option<String>,
    pub source: Option<(String, String)>,
    pub text: String,
}

/// Bytes which are no character of the encoding, where the parser has their U+FFFD.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BadBytes {
    pub file: String,
    pub line: u32,
    pub column: u32,
    /// The message of the parser, `bytes X'..' are no character of ...`.
    pub text: String,
    /// In a comment, which does not change what runs, rather than in program text.
    pub in_comment: bool,
}

/// The unit of one source file, with every edge.
pub fn unit(tree: &Rc<Tree>, model: &Model, source: &Source) -> Unit {
    unit_with(tree, model, source, true)
}

/// The unit of one source file; `with_reaches` false leaves out the reaching definitions and does not
/// compute them (the control and summary levels of `analyze`). The other lines are those of
/// [`unit`], in the same order.
pub fn unit_with(tree: &Rc<Tree>, model: &Model, source: &Source, with_reaches: bool) -> Unit {
    let g = build_with(tree, model, source, with_reaches);
    Unit { lines: g.lines().collect(), interface: g.interface, bad_bytes: Vec::new(), warnings: Vec::new(), failed: None, is_only_part: false }
}

/// Where the source file is.
pub struct Source<'a> {
    /// The unit: the path of the file, relative to the project, with `/`.
    pub unit: &'a str,
    /// The root of the project, which paths are relative to.
    pub root: &'a Path,
    /// The source file.
    pub file: &'a Path,
    /// Parses an SQL statement as it would be in a program, for the literal text of PREPARE and
    /// EXECUTE IMMEDIATE.
    pub parse_sql: &'a dyn Fn(&str) -> Option<Rc<Tree>>,
    /// The ids of the programs of this file which are in no other program ([`top_program_ids`]) and
    /// which another file of the project has too: their ids get `@<unit>` after that name, and so do
    /// all ids under them (docs/ai/graph-export/README.md#ids). Empty where no other file has one of them.
    pub shared_names: &'a [String],
    /// Why the storage rules of the dialect at its version are not known, where they are not (T0415, T0436,
    /// `cobaltite_project::storage_unknown`): the data items then have no `offset` or `length`, a group
    /// parameter of a method no size in its id, and each program has this as `storage_unknown`.
    pub storage_unknown: Option<&'a str>,
    /// The source could not be parsed to its end: the programs which the text read does not end are cut ([`cut_programs`]).
    pub is_broken: bool,
}

/// The programs of a source which could not be parsed to its end whose END PROGRAM was not read: the last one, and in it the
/// last one, as far as they have none. What they have after the place of the error is missing. One without END PROGRAM
/// which was whole is among them, as the text which could not be read may have been part of it.
fn cut_programs(model: &Model) -> HashSet<usize> {
    let is_ended = |node: &Rc<Tree>| {
        let has_end = |t: &Rc<Tree>| t.children().iter().any(|c| c.is_token() && c.text().eq_ignore_ascii_case("END"));
        has_end(node) || node.children().iter().any(|c| c.is_node() && c.name().is_some_and(|n| n.ends_with("Definition")) && has_end(c))
    };
    let mut cut = HashSet::new();
    let mut within = None;
    while let Some(last) = model.programs.iter().rposition(|p| p.parent == within).filter(|&i| !is_ended(&model.programs[i].node)) {
        cut.insert(last);
        within = Some(last);
    }
    cut
}

/// The graph of the programs of one source file.
pub fn build(tree: &Rc<Tree>, model: &Model, source: &Source) -> Graph {
    build_with(tree, model, source, true)
}

/// The graph of the programs of one source file, without the reaching definitions when `with_reaches`
/// is false.
pub fn build_with(tree: &Rc<Tree>, model: &Model, source: &Source, with_reaches: bool) -> Graph {
    let mut g = Graph::default();
    // An index-name is a vertex as an item is, with a storage of its own.
    let with_indexes = cobaltite_semantics::with_index_names(model);
    let model = with_indexes.as_ref().unwrap_or(model);
    let places = Places::new(tree, source, &model.source_bytes);
    let sizes = source.storage_unknown.is_none();
    let ids = program_ids_in_sized(model, source.unit, source.shared_names, sizes);
    // The own name of each, the last part of its id: names have no `/` ([`program_ids`]).
    let owns: Vec<String> = ids::program_ids_sized(model, sizes).iter().map(|id| id.rsplit('/').next().unwrap_or(id).to_string()).collect();
    let mut nested: HashMap<usize, usize> = HashMap::new();
    let mut cfgs = Vec::new();
    let data_ids = data::item_ids_all(model, &ids);
    let cut = if source.is_broken { cut_programs(model) } else { HashSet::new() };
    let calls = cobaltite_semantics::calls::within(model);
    let shared = shared::Shared::new(model, &calls);
    let addresses = address::Addresses::new(model, &shared);
    for (i, p) in model.programs.iter().enumerate() {
        // The COPY statements of a program are not those of the programs in it.
        let inner: HashSet<*const Tree> = model.programs.iter().filter(|q| q.parent == Some(i)).map(|q| Rc::as_ptr(&q.node)).collect();
        cfgs.push(program(&mut g, &places, model, i, (&ids[i], &owns[i], cut.contains(&i)), source, &data_ids, &inner, (&calls, &shared, &addresses)));
        if let Some(parent) = p.parent {
            let mut props = places.unit();
            let n = nested.entry(parent).or_insert(0);
            *n += 1;
            props.insert("order".into(), json!(*n));
            g.edge("CONTAINS", ("Program", &format!("program:{}", ids[parent])), ("Program", &format!("program:{}", ids[i])), props);
        }
    }
    let left = data::build(&mut g, &places, model, &ids, &cfgs, &data_ids, source.parse_sql, with_reaches, sizes, (&calls, &shared, &addresses));
    for q in left {
        g.tell(&format!("program:{}", ids[q]), "next-call");
    }
    g
}

/// The names of the programs of a model in their ids ([`program_ids`]), where those of `shared_names`
/// (programs in no other one whose id another file of the project has too) are `NAME@<unit>`, and the
/// programs in them are under that: `NAME@<unit>/INNER`. `~n` counts within one file, `@<unit>` tells
/// files apart: `T@src/t.cbl`, `T~2`, `T@src/t2.cbl` (docs/ai/graph-export/README.md, "Names of programs").
pub fn program_ids_in(model: &Model, unit: &str, shared_names: &[String]) -> Vec<String> {
    program_ids_in_sized(model, unit, shared_names, true)
}

/// [`program_ids_in`]; `sizes` false where the storage rules are not known ([`Source::storage_unknown`]): a group
/// parameter of a method is then `G?` ([`ids::program_ids_sized`]).
fn program_ids_in_sized(model: &Model, unit: &str, shared_names: &[String], sizes: bool) -> Vec<String> {
    let plain = ids::program_ids_sized(model, sizes);
    let mut ids: Vec<String> = Vec::with_capacity(plain.len());
    for (p, id) in model.programs.iter().zip(&plain) {
        let id = match p.parent {
            // The plain id of a program in another begins with that of the other and `/`.
            Some(parent) => format!("{}{}", ids[parent], &id[plain[parent].len()..]),
            None if shared_names.contains(id) => format!("{id}@{unit}"),
            None => id.clone(),
        };
        ids.push(id);
    }
    ids
}

/// The ids, without `program:`, of the programs of a file which are in no other program, as they
/// are without `@<unit>`: `analyze` compares them between the files of a project to find the
/// [`Source::shared_names`] of each, and `run --coverage` does the same.
pub fn top_program_ids(model: &Model) -> Vec<String> {
    model.programs.iter().zip(program_ids(model)).filter(|(p, _)| p.parent.is_none()).map(|(_, id)| id).collect()
}

/// The names which more than one unit has among its [`top_program_ids`], for each unit that has
/// one of them: the [`Source::shared_names`] of that unit. A name twice in one unit is `NAME~2`
/// there already, so only other units count.
pub fn shared_names<'a>(units: impl IntoIterator<Item = (&'a str, &'a [String])>) -> BTreeMap<String, Vec<String>> {
    let units: Vec<(&str, &[String])> = units.into_iter().collect();
    let mut by_name: BTreeMap<&str, std::collections::BTreeSet<&str>> = BTreeMap::new();
    for (unit, names) in &units {
        for n in names.iter() {
            by_name.entry(n.as_str()).or_default().insert(*unit);
        }
    }
    let mut out: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (unit, names) in &units {
        let mut shared: Vec<String> = names.iter().filter(|n| by_name.get(n.as_str()).is_some_and(|u| u.len() > 1)).cloned().collect();
        shared.sort();
        shared.dedup();
        if !shared.is_empty() {
            out.insert(unit.to_string(), shared);
        }
    }
    out
}

/// The id of a program without `program:` and without the `@<unit>` of its outermost program;
/// `None` where it has none.
fn plain_id(prog: &str, source: &Source) -> Option<String> {
    let suffix = format!("@{}", source.unit);
    let at = prog.find(&suffix)?;
    let rest = &prog[at + suffix.len()..];
    (rest.is_empty() || rest.starts_with('/')).then(|| format!("{}{rest}", &prog[..at]))
}

/// A name as an id has it: in upper case, a literal without its quotes.
fn name(text: &str) -> String {
    text.trim().trim_matches(|c| c == '"' || c == '\'').to_uppercase()
}

/// The COPY statements under a node, not in the nodes of `skip`, in the order of the text. Not
/// those of resources (COPY RESOURCE of ACUCOBOL-GT), which bring in no text.
fn copy_statements(node: &Rc<Tree>, skip: &HashSet<*const Tree>, out: &mut Vec<Rc<Tree>>) {
    for c in node.children() {
        if skip.contains(&Rc::as_ptr(&c)) {
            continue;
        }
        if c.is_node_named("copyStatement") && !c.has_child("copyResource") {
            out.push(c.clone());
        }
        copy_statements(&c, skip, out);
    }
}

/// The Copybook vertex of a COPY statement: its id and properties. A copybook which was found is
/// `copybook:<path>`; one which was not is `copybook:?<NAME>`, or `copybook:?<LIBRARY>/<NAME>`.
fn copybook_of(places: &Places, copy: &Rc<Tree>) -> (String, Map<String, Value>) {
    let mut props = Map::new();
    if let Some(book) = copy.copybook() {
        let path = places.relative(book);
        props.insert("path".into(), json!(path));
        props.insert("found".into(), json!(true));
        if path.starts_with(BUILT_IN) {
            props.insert("builtin".into(), json!(true));
        }
        return (format!("copybook:{path}"), props);
    }
    let text = |n: &str| copy.child_named(n).map(|t| name(&t.all_text())).filter(|t| !t.is_empty());
    let book = text("textName").unwrap_or_default();
    props.insert("name".into(), json!(book));
    props.insert("found".into(), json!(false));
    let id = match text("libraryName") {
        Some(library) => {
            props.insert("library".into(), json!(library));
            format!("copybook:?{library}/{book}")
        }
        None => format!("copybook:?{book}"),
    };
    (id, props)
}

/// The names of the sections and paragraphs of a program in their ids: the second and later sections of one name, and paragraphs of one
/// name in the same section or in none, are `NAME~n`, from 2. Such paragraphs are valid if no statement names them (HRLHLHCLANU045F001). Each is given with its
/// name in capitals, whether it is a section, and the number of the section which it is in.
pub fn procedure_names(procedures: impl Iterator<Item = (String, bool, Option<usize>)>) -> Vec<String> {
    let mut seen: HashMap<(String, bool, Option<usize>), usize> = HashMap::new();
    procedures
        .map(|(name, is_section, section)| {
            let n = seen.entry((name.clone(), is_section, section.filter(|_| !is_section))).or_insert(0);
            *n += 1;
            if *n > 1 { format!("{name}~{n}") } else { name }
        })
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn program(g: &mut Graph, places: &Places, model: &Model, index: usize, (prog, own, is_cut): (&str, &str, bool), source: &Source, data_ids: &[Vec<String>], inner: &HashSet<*const Tree>, (calls, shared, addresses): (&[Vec<cobaltite_semantics::calls::Local>], &shared::Shared, &address::Addresses)) -> Cfg {
    let p = &model.programs[index];
    let id = format!("program:{prog}");
    let mut program_props = places.of(&p.node);
    program_props.insert("name".into(), json!(own));
    program_props.insert("source".into(), json!(source.unit));
    program_props.insert("analysed".into(), json!(true));
    // What it has after the place where its source could not be read is missing.
    program_props.insert("cut".into(), json!(is_cut));
    // Why none of its data items has an offset or a length (T0436).
    if let Some(why) = source.storage_unknown {
        program_props.insert("storage_unknown".into(), json!(why));
    }
    if !p.refused_options.is_empty() {
        program_props.insert("refused_options".into(), json!(p.refused_options));
    }
    if p.return_code.handed_on {
        program_props.insert("hands_on_return_code".into(), json!(true));
    }
    let sets_return_code: HashSet<*const Tree> = p.return_code.calls.iter().map(Rc::as_ptr).collect();
    let mut unknown = calls::unknowns(p);
    for (node, reasons) in cics::unknowns(p).into_iter().chain(sql::unknowns(p, source.parse_sql)).chain(mq::unknowns(p)).chain(data::files_unknown(&model.programs, index)).chain(data::subscripts_unknown(&model.programs, index)).chain(data::storage_unknown(&model.programs, index)).chain(data::return_code_unknown(p)).chain(control::use_global_unknown(&model.programs, index)).chain(shared.aliases(model, calls, index)).chain(shared::twice(model, (shared, addresses), calls, index)).chain(addresses.unknowns(model, index)).chain(calls::beyond_linkage(&model.programs, index)).chain(calls::inherited_unknown(p)).chain(again::members_unknown(model, index)) {
        let all = unknown.entry(node).or_default();
        for reason in reasons {
            if !all.contains(&reason) {
                all.push(reason);
            }
        }
    }
    // ALTER of a procedure that is not known.
    let procedures: std::collections::HashSet<String> = p.procedures.iter().map(|x| name(&x.name)).collect();
    for s in &p.flow.steps {
        let StepKind::Statement(t) = &s.kind else { continue };
        let Some(alter) = t.children().into_iter().find(|c| c.is_node_named("alterStatement")) else { continue };
        fn any(node: &Rc<Tree>, procedures: &std::collections::HashSet<String>) -> bool {
            if node.is_node_named("procedureName") {
                return !procedures.contains(&name(&node.all_text()));
            }
            node.children().iter().any(|c| any(c, procedures))
        }
        let missing = any(&alter, &procedures);
        if missing {
            let all = unknown.entry(Rc::as_ptr(t)).or_default();
            if !all.contains(&"alter") {
                all.push("alter");
            }
        }
    }

    // Sections and paragraphs.
    let names = procedure_names(p.procedures.iter().map(|x| (name(&x.name), x.is_section, x.section)));
    let section_name = |i: usize| names[i].as_str();
    let mut procedure_ids = Vec::new();
    let mut children: HashMap<String, usize> = HashMap::new();
    for (i, proc) in p.procedures.iter().enumerate() {
        let (label, pid, parent) = if proc.is_section {
            ("Section", format!("section:{prog}/{}", section_name(i)), ("Program", id.clone()))
        } else {
            let section = proc.section.map(section_name).unwrap_or_default();
            let parent = match proc.section {
                Some(s) => ("Section", format!("section:{prog}/{}", section_name(s))),
                None => ("Program", id.clone()),
            };
            ("Paragraph", format!("paragraph:{prog}/{section}/{}", names[i]), parent)
        };
        let mut props = places.of(&proc.node);
        props.insert("name".into(), json!(name(&proc.name)));
        if proc.is_section {
            props.insert("declarative".into(), json!(proc.node.ancestor("declaratives").is_some()));
        }
        g.node(label, &pid, props);
        // From 1 among those of the same section or program.
        let n = children.entry(parent.1.clone()).or_insert(0);
        *n += 1;
        let mut order = places.unit();
        order.insert("order".into(), json!(*n));
        g.edge("CONTAINS", (parent.0, &parent.1), (label, &pid), order);
        procedure_ids.push((label, pid));
    }

    // Statements, numbered in each section or paragraph in the order of the text.
    let mut by_procedure: HashMap<Option<usize>, Vec<Rc<Tree>>> = HashMap::new();
    let mut seen = std::collections::HashSet::new();
    for step in &p.flow.steps {
        if let StepKind::Statement(s) = &step.kind {
            if seen.insert(Rc::as_ptr(s)) {
                by_procedure.entry(step.procedure).or_default().push(s.clone());
            }
        }
    }
    let mq_calls = mq::of_program(p);
    let mut keys: Vec<Option<usize>> = by_procedure.keys().copied().collect();
    keys.sort();
    // The id of each statement, and what has it.
    let mut statement_ids: HashMap<*const Tree, (String, (&str, String))> = HashMap::new();
    for at in keys {
        let mut statements = by_procedure.remove(&at).unwrap_or_default();
        statements.sort_by_key(|s| places.order(s));
        // The name of the paragraph which the ids of the statements have, and what has them.
        let (paragraph, parent) = match at {
            None => (format!("{prog}//"), ("Program", id.clone())),
            Some(i) if p.procedures[i].is_section => (format!("{prog}/{}/", section_name(i)), procedure_ids[i].clone()),
            Some(i) => (procedure_ids[i].1.trim_start_matches("paragraph:").to_string(), procedure_ids[i].clone()),
        };
        for (n, s) in statements.iter().enumerate() {
            let sid = format!("statement:{paragraph}#{}", n + 1);
            let mut props = places.of(s);
            let words = words(s);
            props.insert("verb".into(), json!(verb(&words)));
            let source = source_words(s).join(" ");
            let shown = without_passwords(s, &source);
            props.insert("text".into(), json!(text(&shown)));
            // Those of a text with a password would have the password too.
            if let Some(bytes) = text_bytes(s, places.codes).filter(|_| shown == source) {
                props.insert("bytes".into(), json!(bytes));
            }
            if let Some(end) = ends(&words) {
                props.insert("ends".into(), json!(end));
            }
            if sets_return_code.contains(&Rc::as_ptr(s)) {
                props.insert("sets_return_code".into(), json!(true));
            }
            if let Some(m) = mq_calls.get(&Rc::as_ptr(s)) {
                props.insert("mqi".into(), json!(m.mqi.name));
            }
            if let Some(why) = unknown.get(&Rc::as_ptr(s)) {
                props.insert("unknown".into(), json!(why));
            }
            g.node("Statement", &sid, props);
            let mut order = places.unit();
            order.insert("order".into(), json!(n + 1));
            g.edge("CONTAINS", (parent.0, &parent.1), ("Statement", &sid), order);
            statement_ids.insert(Rc::as_ptr(s), (sid, parent.clone()));
        }
    }
    let by_node: HashMap<*const Tree, String> = statement_ids.iter().map(|(k, v)| (*k, v.0.clone())).collect();
    let step_ids: HashMap<usize, String> = p
        .flow
        .steps
        .iter()
        .enumerate()
        .filter_map(|(i, s)| match &s.kind {
            StepKind::Statement(t) => statement_ids.get(&Rc::as_ptr(t)).map(|x| (i, x.0.clone())),
            _ => None,
        })
        .collect();
    cics::edges(g, places, p, &step_ids);
    let summary = calls::summary(&model.programs, prog, &by_node, data_ids, index, source.parse_sql);
    // The entries, and the USING of the program's own one: that of its name, or the first.
    let entries: Vec<Value> = summary["entries"].as_array().cloned().unwrap_or_default();
    let mut seen_entries = std::collections::HashSet::new();
    let entry_names: Vec<Value> = entries.iter().map(|e| e["name"].clone()).filter(|n| seen_entries.insert(n.clone())).collect();
    program_props.insert("entries".into(), json!(entry_names));
    let called = cobaltite_semantics::calls::outside_name(p).map_or_else(|| own.to_string(), |n| n.to_uppercase());
    if let Some(main) = entries.iter().find(|e| e["name"] == json!(called) && e["cics"] == json!(false)).or(entries.first()) {
        if !main["using"].is_null() {
            program_props.insert("using".into(), main["using"].clone());
        }
    }
    g.node("Program", &id, program_props);
    // COPIES: from the program to each copybook which one of its COPY statements names, also one
    // in a copybook, with where the COPY statement is.
    let mut copies = Vec::new();
    copy_statements(&p.node, inner, &mut copies);
    let mut by_book: BTreeMap<String, (Map<String, Value>, Vec<Map<String, Value>>)> = BTreeMap::new();
    for copy in &copies {
        let (book, props) = copybook_of(places, copy);
        by_book.entry(book).or_insert_with(|| (props, Vec::new())).1.push(places.of(copy));
    }
    let mut summary = summary;
    // The id without `@<unit>`, by which a CICS transaction names the program (`RUNS`).
    if let Some(plain) = plain_id(prog, source) {
        summary["plain"] = json!(format!("program:{plain}"));
    }
    if let Some(around) = p.parent.and_then(|_| prog.strip_suffix(own)?.strip_suffix('/')) {
        let (common, seen_inside) = (cobaltite_semantics::calls::is_common(p), cobaltite_semantics::calls::is_seen_inside(model, p));
        summary["within"] = json!({"program": format!("program:{around}"), "common": common, "seen_inside": seen_inside});
    }
    if is_cut {
        summary["cut"] = json!(true);
    }
    summary["copybooks"] = Value::Array(by_book.iter().map(|(book, (props, _))| {
        let mut v = props.clone();
        v.insert("id".into(), json!(book));
        Value::Object(v)
    }).collect());
    for (book, (_, at)) in &by_book {
        for place in at {
            let in_id = if at.len() > 1 {
                format!("COPIES[{}:{}:{}]", place["file"].as_str().unwrap_or_default(), place["line"], place["column"])
            } else {
                "COPIES".to_string()
            };
            g.edge_as("COPIES", &in_id, ("Program", &id), ("Copybook", book), place.clone());
        }
    }
    g.interface.push(summary);
    control(g, places, p, index, &id, &procedure_ids, &statement_ids)
}

/// Whether a token is program text: not a comment, not a compiler directive, not skipped text,
/// and not the sequence number, indicator or identification area of fixed format (the tokens of
/// a comment line between the lines of a statement are in the statement).
fn is_program_text(t: &cobaltite_core::data::TokenRef) -> bool {
    use cobaltite_core::data::Tag;
    !t.has_any_tag(&[
        Tag::COMMENT,
        Tag::SKIPPED,
        Tag::COMPILER_DIRECTIVE,
        Tag::SOURCE_FORMAT_DIRECTIVE,
        Tag::SOURCE_LISTING_DIRECTIVE,
        Tag::SEQUENCE_NUMBER_AREA,
        Tag::INDICATOR_AREA,
        Tag::IDENTIFICATION_AREA,
    ])
}

/// The words of a statement, its tokens without comments and the areas of fixed format.
fn words(s: &Tree) -> Vec<String> {
    s.tokens()
        .iter()
        .filter(|t| is_program_text(t))
        .map(|t| t.text().to_string())
        .filter(|w| !w.trim().is_empty())
        .collect()
}

fn verb(words: &[String]) -> String {
    let up = |i: usize| words.get(i).map(|w| w.to_uppercase()).unwrap_or_default();
    match up(0).as_str() {
        "EXEC" | "EXECUTE" => format!("EXEC {}", up(1)),
        w => w.to_string(),
    }
}

/// The text of a node as it is written, from its tokens in order: each run of spaces, line ends,
/// comments and the areas of fixed format between them is one space, and tokens with nothing
/// between them stay together (`G-1`, `A-1B`, `+1.5`, `('RATES')`). Skipped tokens, which
/// continuation leaves (the line end, the indicator `-` and the quote that opens the rest of a
/// literal), are nothing, so a continued word or literal is one piece (`ABC-DEFGHIJ`,
/// `"HELLO WORLD"`). The tokens put in by COPY REPLACING or REPLACE are where the replaced ones
/// were: `(TAG)-WEEK` by `PAYROLL` is `PAYROLL-WEEK`. Joining every token with a space instead
/// split a name like `G-1`, which the tokenizer reads as more than one token, into `G- 1`; joining
/// by source positions split continued and replaced text.
pub(crate) fn source_words(s: &Tree) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut gap = true;
    for t in s.tokens() {
        if t.has_tag(cobaltite_core::data::Tag::SKIPPED) {
            continue;
        }
        if !is_program_text(&t) || t.text().trim().is_empty() {
            gap = true;
            continue;
        }
        match out.last_mut() {
            Some(word) if !gap => word.push_str(t.text()),
            _ => out.push(t.text().to_string()),
        }
        gap = false;
    }
    out
}

/// `source`, the text of the statement `s`, with `***` for the passwords of each statement of EXEC SQL in it: the statement
/// itself, or one in a branch or a phrase of it, as those of IF, EVALUATE and READ. To be asked for the whole text, before it is
/// cut: the cut may be within a CONNECT.
fn without_passwords(s: &Rc<Tree>, source: &str) -> String {
    fn hidden(node: &Rc<Tree>, out: &mut Vec<(String, String)>) {
        if node.is_node_named("execSQLStatement") || node.is_node_named("execTextDataStatement") {
            let own = source_words(node).join(" ");
            let shown = in_statement(&own);
            if *shown != *own {
                out.push((own.clone(), shown.into_owned()));
            }
            return;
        }
        for c in node.children() {
            hidden(&c, out);
        }
    }
    let mut connects = Vec::new();
    hidden(s, &mut connects);
    // The text of a node is a part of that of the statement around it, as both come from `source_words`. The longest first, so
    // that one which begins as another does is not taken for it.
    connects.sort_by_key(|(own, _)| std::cmp::Reverse(own.len()));
    connects.iter().fold(source.to_string(), |text, (own, shown)| text.replace(own.as_str(), shown))
}

/// `all`, the text of a statement, cut to [`TEXT_LENGTH`].
fn text(all: &str) -> String {
    match all.char_indices().nth(TEXT_LENGTH) {
        Some((at, _)) => all[..at].to_string(),
        None => all.to_string(),
    }
}

/// The bytes of the `text` of a statement in the encodings of its files, as hex (`bytes` of a
/// `Statement`), where one of its characters which the encoding has more than one code for has in
/// the source another code than the one which encoding the text back gives: ≒ X'8790' (NEC row 13)
/// of Shift_JIS, not X'81E0' (JIS X 0208). For Micro Focus these are two characters
/// (HRLHLHDBCS0ZU902; docs/using/input/README.md), but the text of both is the same. `None` where the text
/// tells the bytes, and where the code of one of its characters is not known (the text was not read
/// from a file, or the reader did not see the bytes of a character).
fn text_bytes(s: &Tree, codes: &SourceBytes) -> Option<String> {
    if codes.is_empty() {
        return None;
    }
    // The bytes of each character of the text, as `source_words` and `text` make it.
    let mut chars: Vec<(Vec<u8>, bool)> = Vec::new();
    let mut gap = true;
    for t in s.tokens() {
        if t.has_tag(cobaltite_core::data::Tag::SKIPPED) {
            continue;
        }
        if !is_program_text(&t) || t.text().trim().is_empty() {
            gap = true;
            continue;
        }
        if gap && !chars.is_empty() {
            chars.push((vec![b' '], false));
        }
        gap = false;
        chars.extend(token_bytes(&t, codes)?);
        if chars.len() >= TEXT_LENGTH {
            // The rest is not in the text.
            break;
        }
    }
    chars.truncate(TEXT_LENGTH);
    if !chars.iter().any(|(_, other)| *other) {
        return None;
    }
    Some(chars.iter().flat_map(|(b, _)| b).map(|b| format!("{b:02X}")).collect())
}

/// The bytes of each character of a token in the encoding of its file, those which the encoding has
/// more than one code for as the source has them, one for one in order, each with whether it is
/// another code than the one which encoding the character gives. `None` where they are not known.
fn token_bytes(t: &Token, codes: &SourceBytes) -> Option<Vec<(Vec<u8>, bool)>> {
    let file = codes.of(t.ranges().first()?.start.resource_name())?;
    let encoding = file.encoding();
    let mut recorded = Vec::new();
    for (at, bytes) in codes.codes_in(t) {
        // Characters of a file in another encoding than that of the token's first are not known.
        if codes.of(at.resource_name())?.encoding() != encoding || bytes.is_empty() {
            return None;
        }
        let decoded = cobaltite_core::util::decode_strict_with(bytes, encoding).ok()?;
        let mut cs = decoded.chars();
        let (Some(c), None) = (cs.next(), cs.next()) else { return None };
        let other = cobaltite_core::util::encoder_bytes(c, encoding).as_deref() != Some(bytes);
        recorded.push((c, bytes, other));
    }
    let mut next = recorded.into_iter();
    let mut out = Vec::with_capacity(t.text().len());
    for c in t.text().chars() {
        match cobaltite_core::util::encode_with(c.encode_utf8(&mut [0; 4]), encoding) {
            Ok(bytes) => out.push((bytes, false)),
            Err(_) => match next.next() {
                Some((r, bytes, other)) if r == c => out.push((bytes.to_vec(), other)),
                _ => return None,
            },
        }
    }
    // A code left over belongs to no character of the text.
    next.next().is_none().then_some(out)
}

/// How a statement ends the run unit or the program, if it does.
fn ends(words: &[String]) -> Option<&'static str> {
    let up: Vec<String> = words.iter().take(2).map(|w| w.to_uppercase()).collect();
    match (up.first().map(String::as_str), up.get(1).map(String::as_str)) {
        (Some("STOP"), Some("RUN")) => Some("stop-run"),
        (Some("GOBACK"), _) => Some("goback"),
        (Some("EXIT"), Some("PROGRAM")) => Some("exit-program"),
        _ => None,
    }
}

/// What positions are written with: the order of the nodes in the text, and the COPY statements.
struct Places<'a> {
    source: &'a Source<'a>,
    /// The codes of the characters which the encoding of their file has more than one code for.
    codes: &'a SourceBytes,
    order: HashMap<*const Tree, usize>,
    /// The COPY statements which brought text in, in the order of the text: where they are, and
    /// the copybook, relative to the project.
    copies: Vec<(usize, String, Position)>,
}

impl<'a> Places<'a> {
    fn new(tree: &Rc<Tree>, source: &'a Source<'a>, codes: &'a SourceBytes) -> Places<'a> {
        let mut places = Places { source, codes, order: HashMap::new(), copies: Vec::new() };
        let mut stack = vec![tree.clone()];
        while let Some(t) = stack.pop() {
            let n = places.order.len();
            places.order.insert(Rc::as_ptr(&t), n);
            if t.is_node_named("copyStatement") && (t.is_applied() || t.has_child("copyResource")) {
                if let (Some(book), Some(at)) = (t.copybook(), t.start_position()) {
                    places.copies.push((n, places.relative(book), at));
                }
            }
            let children = t.children();
            stack.extend(children.into_iter().rev());
        }
        places
    }

    fn order(&self, t: &Rc<Tree>) -> usize {
        self.order.get(&Rc::as_ptr(t)).copied().unwrap_or(usize::MAX)
    }

    /// A path relative to the project, with `/`.
    fn relative(&self, path: &Path) -> String {
        let absolute = |p: &Path| -> PathBuf {
            let p = if p.is_absolute() { p.to_path_buf() } else { std::env::current_dir().unwrap_or_default().join(p) };
            let mut out = PathBuf::new();
            for c in p.components() {
                match c {
                    Component::CurDir => {}
                    Component::ParentDir => {
                        out.pop();
                    }
                    c => out.push(c),
                }
            }
            out
        };
        let (p, root) = (absolute(path), absolute(self.source.root));
        // A copybook which comes with cobaltite: the same name on every machine.
        if let Some(name) = cobaltite_copybooks::built_in_name(&p) {
            return format!("{BUILT_IN}/{name}");
        }
        p.strip_prefix(&root).unwrap_or(&p).to_string_lossy().replace('\\', "/")
    }

    /// The file of a position, relative to the project.
    fn file_of(&self, p: &Position) -> String {
        match p.resource_name() {
            Some(r) => self.relative(Path::new(r)),
            None => self.source.unit.to_string(),
        }
    }

    fn unit(&self) -> Map<String, Value> {
        let mut m = Map::new();
        m.insert("unit".into(), json!(self.source.unit));
        m
    }

    /// The properties of the position of a node, with `unit`.
    fn of(&self, t: &Rc<Tree>) -> Map<String, Value> {
        let mut m = self.unit();
        let Some(start) = t.start_position() else { return m };
        let file = self.file_of(&start);
        m.insert("file".into(), json!(file));
        m.insert("line".into(), json!(start.linenumber));
        m.insert("column".into(), json!(start.position_in_line));
        if let Some(end) = t.end_position().filter(|e| self.file_of(e) == file) {
            m.insert("end_line".into(), json!(end.linenumber));
            m.insert("end_column".into(), json!(end.position_in_line));
        }
        m.insert("copy".into(), json!(self.chain(self.order(t), file)));
        m
    }

    /// The COPY statements which brought in text of `file` at `at`, outermost first.
    fn chain(&self, mut at: usize, mut file: String) -> Vec<String> {
        let mut out = Vec::new();
        while file != self.source.unit {
            let Some((n, _, p)) = self.copies.iter().rev().find(|(n, book, _)| *n < at && *book == file) else { break };
            let outer = self.file_of(p);
            out.push(format!("{outer}:{}:{}", p.linenumber, p.position_in_line));
            if out.len() > 64 {
                break;
            }
            (at, file) = (*n, outer);
        }
        out.reverse();
        out
    }
}
