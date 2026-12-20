//! `cobaltite analyze`: the graph of the programs of a project, control flow and data flow, as
//! JSON lines for a graph database (docs/graph-export.md).

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use cobaltite_backend::CobaltiteBackend;
use cobaltite_project::Workspace;
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};

use crate::index_cache;
use cobaltite_cli::scan::on_threads;
use crate::Options;

/// The vertex types of the graph, for schema.sql.
const VERTEX_TYPES: [&str; 13] = ["Program", "Section", "Paragraph", "Statement", "BasicBlock", "DataItem", "FileDescription", "File", "Table", "Column", "Copybook", "Container", "Transaction"];
/// The edge types of the graph.
const EDGE_TYPES: [&str; 19] = [
    "CONTAINS", "HAS_BLOCK", "FLOWS_TO", "PERFORMS", "DEFINES", "HAS_PART", "HAS_RECORD", "REDEFINES", "OVERLAPS", "USES", "REACHES", "READS", "WRITES", "ASSIGNED_TO", "COPIES", "CALLS", "PASSES", "STARTS", "RUNS",
];
/// The vertex types of a unit: those deleted by `DELETE FROM <type> WHERE unit = ...`.
const UNIT_TYPES: [&str; 7] = ["Program", "Section", "Paragraph", "Statement", "BasicBlock", "DataItem", "FileDescription"];

pub fn cmd_analyze(o: &Options) -> ExitCode {
    let Some(out) = o.output.clone() else {
        eprintln!("analyze needs -o <folder>.");
        return ExitCode::from(2);
    };
    let root = o.project.clone().unwrap_or_else(|| PathBuf::from("."));
    let workspace = match Workspace::open(&root) {
        Ok(w) => w,
        Err(e) => {
            eprintln!("{}: {e}", root.display());
            return ExitCode::from(2);
        }
    };
    let root = workspace.project().root().to_path_buf();
    let result = match &o.base {
        Some(base) => write_upper(base, &workspace, &root, &out, o.jobs, o.whole_callers),
        None => write_base(&workspace, &root, &out, o.jobs),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{}: {e}", out.display());
            ExitCode::from(3)
        }
    }
}

/// A path relative to the project, with `/`.
fn relative(root: &Path, path: &Path) -> String {
    let absolute = |p: &Path| std::path::absolute(p).unwrap_or_else(|_| p.to_path_buf());
    let (p, root) = (absolute(path), absolute(root));
    p.strip_prefix(&root).unwrap_or(&p).to_string_lossy().replace('\\', "/")
}

fn sha256_of(path: &Path) -> Value {
    std::fs::read(path).map_or(Value::Null, |b| json!(index_cache::hex(&Sha256::digest(&b))))
}

/// A reason in the list `unknown` of a vertex, as a line of JSON with the keys as they are.
fn add_unknown(line: &str, reason: &str) -> String {
    let quoted = format!("\"{reason}\"");
    let line = line.trim_end_matches('\r');
    if let Some(at) = line.find("\"unknown\":[") {
        let start = at + "\"unknown\":[".len();
        if line[start..].starts_with(&quoted) || line[start..].starts_with(&format!("{quoted},")) {
            return line.to_string();
        }
        return format!("{}{quoted},{}", &line[..start], &line[start..]);
    }
    let end = line.rfind("}}").unwrap_or(line.len());
    format!("{},\"unknown\":[{quoted}]{}", &line[..end], &line[end..])
}

/// What one unit gives, before the files are written.
struct Analyzed {
    unit: String,
    key: Option<String>,
    inputs: Vec<Value>,
    lines: Vec<String>,
    interface: Vec<Value>,
    errors: Vec<String>,
    message: Option<String>,
}

fn analyze_unit(job: &cobaltite_api::IndexJob, backend: &CobaltiteBackend, root: &Path, kept: &Path, tool: &str) -> Analyzed {
    let unit = relative(root, Path::new(&job.file));
    let (lines, read) = backend.graph(job, root, &unit);
    let key = index_cache::key_of(job, &read, tool, kept).map(|k| {
        let mut h = Sha256::new();
        h.update(k.as_bytes());
        h.update(cobaltite_graph::FORMAT.to_le_bytes());
        index_cache::hex(&h.finalize())
    });
    let mut inputs = vec![json!({"path": unit, "sha256": sha256_of(Path::new(&job.file))})];
    let mut files: Vec<&String> = read.files.iter().collect();
    files.sort();
    files.dedup();
    files.retain(|f| relative(root, Path::new(f)) != unit);
    inputs.extend(files.into_iter().map(|f| json!({"path": relative(root, Path::new(f)), "sha256": sha256_of(Path::new(f))})));
    let (lines, interface, errors, message) = match lines {
        Ok(u) => (u.lines, u.interface, Vec::new(), None),
        Err(e) => (Vec::new(), Vec::new(), vec![e.to_string()], Some(format!("{unit}: {e}"))),
    };
    Analyzed { unit, key, inputs, lines, interface, errors, message }
}

/// A unit after the links are known: its lines with `not-found` in the statements whose CALL names
/// no program of the project.
struct Unit {
    unit: String,
    key: Option<String>,
    inputs: Vec<Value>,
    lines: Vec<String>,
    errors: Vec<String>,
    interface_hash: String,
    programs: Vec<Value>,
}

/// All the units of the project, and the links and shared vertices.
struct Analysis {
    units: Vec<Unit>,
    links: Vec<String>,
    shared: Vec<String>,
}

impl Analysis {
    /// The manifest entry of a unit.
    fn entry(&self, unit: &Unit) -> Value {
        json!({
            "key": unit.key,
            "programs": unit.programs,
            "inputs": unit.inputs,
            "interface": unit.interface_hash,
            "file": format!("units/{}.jsonl", unit.unit),
            "errors": unit.errors,
        })
    }
}

fn analyze_all(workspace: &Workspace, root: &Path, threads: Option<usize>) -> Result<Analysis, String> {
    let tool = index_cache::tool();
    let kept = root.join(".cobaltite-analyze");
    let mut jobs = workspace.jobs(&workspace.programs());
    jobs.sort_by(|a, b| a.file.cmp(&b.file));
    let n = jobs.len();
    let workers = threads.unwrap_or_else(|| std::thread::available_parallelism().map_or(1, |n| n.get())).min(n).max(1);
    let shared = if let Some(first) = jobs.first() {
        let mut cache = cobaltite_backend::grammars::GrammarCache::default();
        match cache.get(&first.settings) {
            Ok(set) => Some((set, first.settings.clone())),
            Err(e) => {
                eprintln!("{e}");
                return Err(e.to_string());
            }
        }
    } else {
        None
    };
    let mut analyzed: Vec<Option<Analyzed>> = (0..n).map(|_| None).collect();
    let stopped = on_threads(
        workers,
        n,
        || match &shared {
            Some((set, settings)) => CobaltiteBackend::with_grammars(set.clone(), settings).map_err(|e| (e.to_string(), 2)),
            None => Ok(CobaltiteBackend::new()),
        },
        |backend, i| analyze_unit(&jobs[i], backend, root, &kept, &tool),
        |i, found| {
            if i >= n {
                if let Err((e, _)) = found {
                    eprintln!("{e}");
                }
                return Some(ExitCode::from(2));
            }
            match found {
                Ok(unit) => analyzed[i] = Some(unit),
                Err((e, code)) => {
                    eprintln!("{e}");
                    return Some(ExitCode::from(code));
                }
            }
            None
        },
    );
    if stopped.is_some() {
        return Err("the threads could not start".into());
    }
    let mut units: Vec<Analyzed> = analyzed.into_iter().flatten().collect();
    units.sort_by(|a, b| a.unit.cmp(&b.unit));
    let mut summaries = Vec::new();
    for a in &mut units {
        if let Some(message) = &a.message {
            eprintln!("{message}");
        }
        summaries.extend(a.interface.clone());
    }
    let shared = cobaltite_graph::shared(&summaries);
    let (links, not_found) = cobaltite_graph::links(&summaries, &workspace.project().config().cics.transactions);
    let not_found: HashSet<String> = not_found.into_iter().collect();
    let mut out_units = Vec::new();
    for a in units {
        let mut programs = Vec::new();
        let mut lines = Vec::new();
        for line in &a.lines {
            let v: Value = serde_json::from_str(line).unwrap_or_default();
            if v["type"] == "node" && v["labels"][0] == "Program" {
                programs.push(v["id"].clone());
            }
            if v["type"] == "node" && v["labels"][0] == "Statement" && not_found.contains(v["id"].as_str().unwrap_or("")) {
                lines.push(add_unknown(line, "not-found"));
            } else {
                lines.push(line.clone());
            }
        }
        let interface_hash = index_cache::hex(&Sha256::digest(serde_json::to_string(&a.interface).map_err(|e| e.to_string())?.as_bytes()));
        out_units.push(Unit { unit: a.unit, key: a.key, inputs: a.inputs, lines, errors: a.errors, interface_hash, programs });
    }
    Ok(Analysis { units: out_units, links, shared })
}

/// The lines of the units, links and shared files into vertices and edges for `graph.ndjson`.
fn split_graph(analysis: &Analysis) -> (Vec<String>, Vec<String>) {
    let (mut nodes, mut edges) = (Vec::new(), Vec::new());
    for unit in &analysis.units {
        for line in &unit.lines {
            if line.starts_with("{\"type\":\"node\"") {
                nodes.push(line.clone());
            } else {
                edges.push(line.clone());
            }
        }
    }
    for line in &analysis.links {
        if line.starts_with("{\"type\":\"node\"") {
            nodes.push(line.clone());
        } else {
            edges.push(line.clone());
        }
    }
    for line in &analysis.shared {
        nodes.push(line.clone());
    }
    (nodes, edges)
}

/// `schema.sql`: the types, the unique index on `id`, and the index on `unit`.
fn schema_sql() -> String {
    let mut s = String::from("-- The types and the indexes of the graph of `cobaltite analyze` (docs/graph-export.md).\n");
    for t in VERTEX_TYPES {
        s.push_str(&format!("CREATE VERTEX TYPE {t} IF NOT EXISTS;\n"));
        s.push_str(&format!("CREATE PROPERTY {t}.id IF NOT EXISTS STRING;\n"));
        s.push_str(&format!("CREATE INDEX IF NOT EXISTS ON {t} (id) UNIQUE;\n"));
        s.push_str(&format!("CREATE PROPERTY {t}.unit IF NOT EXISTS STRING;\n"));
        s.push_str(&format!("CREATE INDEX IF NOT EXISTS ON {t} (unit) NOTUNIQUE;\n"));
    }
    for t in EDGE_TYPES {
        s.push_str(&format!("CREATE EDGE TYPE {t} IF NOT EXISTS;\n"));
        s.push_str(&format!("CREATE PROPERTY {t}.id IF NOT EXISTS STRING;\n"));
        s.push_str(&format!("CREATE INDEX IF NOT EXISTS ON {t} (id) UNIQUE;\n"));
        s.push_str(&format!("CREATE PROPERTY {t}.unit IF NOT EXISTS STRING;\n"));
        s.push_str(&format!("CREATE INDEX IF NOT EXISTS ON {t} (unit) NOTUNIQUE;\n"));
    }
    s
}

fn write_base(workspace: &Workspace, root: &Path, out: &Path, threads: Option<usize>) -> Result<(), String> {
    let analysis = analyze_all(workspace, root, threads)?;
    if out.exists() {
        std::fs::remove_dir_all(out).map_err(|e| e.to_string())?;
    }
    std::fs::create_dir_all(out.join("units")).map_err(|e| e.to_string())?;
    let mut units = Map::new();
    for unit in &analysis.units {
        let target = out.join(format!("units/{}.jsonl", unit.unit));
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        std::fs::write(&target, unit.lines.iter().map(|l| format!("{l}\n")).collect::<String>()).map_err(|e| e.to_string())?;
        units.insert(unit.unit.clone(), analysis.entry(unit));
    }
    std::fs::write(out.join("links.jsonl"), analysis.links.iter().map(|l| format!("{l}\n")).collect::<String>()).map_err(|e| e.to_string())?;
    std::fs::write(out.join("shared.jsonl"), analysis.shared.iter().map(|l| format!("{l}\n")).collect::<String>()).map_err(|e| e.to_string())?;
    let (nodes, edges) = split_graph(&analysis);
    let mut graph = String::new();
    for line in nodes.iter().chain(&edges) {
        graph.push_str(line);
        graph.push('\n');
    }
    std::fs::write(out.join("graph.ndjson"), graph).map_err(|e| e.to_string())?;
    std::fs::write(out.join("schema.sql"), schema_sql()).map_err(|e| e.to_string())?;
    let tool = index_cache::tool();
    let manifest = json!({
        "format": cobaltite_graph::FORMAT,
        "cobaltite": format!("{}+{}", env!("CARGO_PKG_VERSION"), tool),
        "layer": "base",
        "base": null,
        "units": units,
        "links": {"file": "links.jsonl"},
        "shared": {"file": "shared.jsonl"},
    });
    std::fs::write(out.join("manifest.json"), serde_json::to_string_pretty(&manifest).map_err(|e| e.to_string())? + "\n").map_err(|e| e.to_string())
}

fn read_lines(path: &Path) -> Vec<String> {
    std::fs::read_to_string(path).map(|t| t.lines().map(|l| l.trim_end_matches('\r').to_string()).filter(|l| !l.is_empty()).collect()).unwrap_or_default()
}

fn same_lines(a: &[String], b: &[String]) -> bool {
    let mut a: Vec<&String> = a.iter().collect();
    let mut b: Vec<&String> = b.iter().collect();
    a.sort();
    b.sort();
    a == b
}

fn label_of(v: &Value) -> String {
    if v["type"] == "node" {
        v["labels"][0].as_str().unwrap_or_default().to_string()
    } else {
        v["label"].as_str().unwrap_or_default().to_string()
    }
}

/// Program ids (`program:X`), without the prefix, by the unit which has them, longest first.
fn program_units(units: &[(String, Vec<Value>)]) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for (unit, programs) in units {
        for p in programs {
            if let Some(id) = p.as_str() {
                out.push((id.trim_start_matches("program:").to_string(), unit.clone()));
            }
        }
    }
    out.sort_by_key(|(p, _)| std::cmp::Reverse(p.len()));
    out
}

/// The unit of a vertex id in a links edge (`statement:P/...#1`, `program:P`, `data:P/R...`).
fn unit_of_id(id: &str, program_units: &[(String, String)]) -> Option<String> {
    let body = id.split_once(':').map(|(_, b)| b).unwrap_or(id);
    for (program, unit) in program_units {
        if body == program || body.starts_with(&format!("{program}/")) || body.starts_with(&format!("{program}#")) {
            return Some(unit.clone());
        }
    }
    None
}

fn sql_string(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

fn sql_value(v: &Value) -> String {
    match v {
        Value::Null => "null".into(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => sql_string(s),
        Value::Array(a) => format!("[{}]", a.iter().map(sql_value).collect::<Vec<_>>().join(", ")),
        Value::Object(_) => sql_string(&v.to_string()),
    }
}

fn sql_props(props: &Map<String, Value>) -> String {
    props.iter().map(|(k, v)| format!("`{k}` = {}", sql_value(v))).collect::<Vec<_>>().join(", ")
}

/// `apply.sql` for the delete entries and the upsert lines.
fn apply_sql(deletes: &[Value], upserts: &[String]) -> String {
    let mut s = String::from("-- Apply the upper layer: first delete.jsonl, then upsert.jsonl (docs/graph-export.md).\nBEGIN;\n");
    for d in deletes {
        if let Some(unit) = d["unit"].as_str() {
            for t in UNIT_TYPES {
                s.push_str(&format!("DELETE FROM {t} WHERE unit = {};\n", sql_string(unit)));
            }
        } else if let (Some(id), Some(label)) = (d["id"].as_str(), d["label"].as_str()) {
            s.push_str(&format!("DELETE FROM {label} WHERE id = {};\n", sql_string(id)));
        }
    }
    for line in upserts {
        let v: Value = serde_json::from_str(line).unwrap_or_default();
        let props = v["properties"].as_object().cloned().unwrap_or_default();
        let label = label_of(&v);
        if v["type"] == "node" {
            let id = v["id"].as_str().unwrap_or_default();
            s.push_str(&format!("UPDATE {label} SET {} UPSERT WHERE id = {};\n", sql_props(&props), sql_string(id)));
        } else {
            let from_label = v["start"]["labels"][0].as_str().unwrap_or_default();
            let to_label = v["end"]["labels"][0].as_str().unwrap_or_default();
            let from = v["start"]["id"].as_str().unwrap_or_default();
            let to = v["end"]["id"].as_str().unwrap_or_default();
            s.push_str(&format!(
                "CREATE EDGE {label} FROM (SELECT FROM {from_label} WHERE id = {}) TO (SELECT FROM {to_label} WHERE id = {}) SET {};\n",
                sql_string(from),
                sql_string(to),
                sql_props(&props)
            ));
        }
    }
    s.push_str("COMMIT;\n");
    s
}

fn write_upper(base_path: &Path, workspace: &Workspace, root: &Path, out: &Path, threads: Option<usize>, whole_callers: bool) -> Result<(), String> {
    let base_bytes = std::fs::read(base_path).map_err(|e| format!("{}: {e}", base_path.display()))?;
    let base: Value = serde_json::from_slice(&base_bytes).map_err(|e| format!("{}: {e}", base_path.display()))?;
    let base_dir = base_path.parent().unwrap_or_else(|| Path::new("."));
    let base_units: BTreeMap<String, Value> = base["units"].as_object().map(|m| m.iter().map(|(k, v)| (k.clone(), v.clone())).collect()).unwrap_or_default();
    let base_links_path = base_dir.join(base["links"]["file"].as_str().unwrap_or("links.jsonl"));
    let base_shared_path = base_dir.join(base["shared"]["file"].as_str().unwrap_or("shared.jsonl"));

    let analysis = analyze_all(workspace, root, threads)?;
    let current: BTreeMap<String, &Unit> = analysis.units.iter().map(|u| (u.unit.clone(), u)).collect();

    let mut added: BTreeSet<String> = BTreeSet::new();
    let mut changed: BTreeSet<String> = BTreeSet::new();
    let mut removed: BTreeSet<String> = BTreeSet::new();
    for unit in current.keys() {
        match base_units.get(unit) {
            None => {
                added.insert(unit.clone());
            }
            Some(old) => {
                let u = current[unit];
                let entry = analysis.entry(u);
                let old_file = base_dir.join(old["file"].as_str().unwrap_or_default());
                let old_lines = read_lines(&old_file);
                let key_same = old["key"] == entry["key"];
                let fields_same = old["programs"] == entry["programs"] && old["inputs"] == entry["inputs"] && old["interface"] == entry["interface"] && old["errors"] == entry["errors"];
                if !key_same || !fields_same || !same_lines(&old_lines, &u.lines) {
                    changed.insert(unit.clone());
                }
            }
        }
    }
    for unit in base_units.keys() {
        if !current.contains_key(unit) {
            removed.insert(unit.clone());
        }
    }

    // Links and shared vertices, by id, with their lines as written.
    let indexed = |lines: &[String]| -> BTreeMap<String, (Value, String)> {
        lines
            .iter()
            .filter_map(|l| {
                let v: Value = serde_json::from_str(l).ok()?;
                let id = v["id"].as_str()?.to_string();
                Some((id, (v, l.clone())))
            })
            .collect()
    };
    let base_links = indexed(&read_lines(&base_links_path));
    let base_shared = indexed(&read_lines(&base_shared_path));
    let cur_links = indexed(&analysis.links);
    let cur_shared = indexed(&analysis.shared);
    let is_edge = |v: &Value| v["type"] == "relationship";
    type Diff = (BTreeSet<String>, BTreeSet<String>, BTreeSet<String>);
    let changed_of = |base: &BTreeMap<String, (Value, String)>, cur: &BTreeMap<String, (Value, String)>| -> Diff {
        let (mut new, mut changed, mut gone) = (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
        for (id, (v, _)) in cur {
            match base.get(id) {
                None => {
                    new.insert(id.clone());
                }
                Some((old, _)) if old != v => {
                    changed.insert(id.clone());
                }
                _ => {}
            }
        }
        for id in base.keys() {
            if !cur.contains_key(id) {
                gone.insert(id.clone());
            }
        }
        (new, changed, gone)
    };
    let (links_new, links_changed, links_gone) = changed_of(&base_links, &cur_links);
    let (shared_new, shared_changed, shared_gone) = changed_of(&base_shared, &cur_shared);

    // With --whole-callers: units with a changed link, written whole.
    let mut forced: BTreeSet<String> = BTreeSet::new();
    if whole_callers {
        let cur_pu = program_units(&current.iter().map(|(u, x)| (u.clone(), x.programs.clone())).collect::<Vec<_>>());
        let base_pu = program_units(&base_units.iter().map(|(u, e)| (u.clone(), e["programs"].as_array().cloned().unwrap_or_default())).collect::<Vec<_>>());
        let changed_edges: BTreeSet<String> = links_new.union(&links_changed).chain(links_gone.iter()).cloned().collect();
        for id in changed_edges {
            let v = cur_links.get(&id).map(|x| &x.0).or_else(|| base_links.get(&id).map(|x| &x.0));
            let Some(v) = v.filter(|v| is_edge(v)) else { continue };
            for end in ["start", "end"] {
                if let Some(eid) = v[end]["id"].as_str() {
                    for unit in [unit_of_id(eid, &cur_pu), unit_of_id(eid, &base_pu)].into_iter().flatten() {
                        if current.contains_key(&unit) && !added.contains(&unit) && !changed.contains(&unit) {
                            forced.insert(unit);
                        }
                    }
                }
            }
        }
    }
    let changed_all: BTreeSet<String> = changed.union(&forced).cloned().collect();
    let touched_units: BTreeSet<String> = added.union(&changed_all).cloned().collect();
    let touched_programs: Vec<(String, String)> = program_units(&touched_units.iter().filter_map(|u| current.get(u).map(|x| (u.clone(), x.programs.clone()))).collect::<Vec<_>>());

    // delete.jsonl
    let mut deletes: Vec<Value> = Vec::new();
    let mut unit_deletes: BTreeSet<String> = touched_units.clone();
    unit_deletes.extend(removed.iter().cloned());
    for unit in &unit_deletes {
        deletes.push(json!({"type": "delete", "unit": unit}));
    }
    let mut id_deletes: BTreeMap<String, String> = BTreeMap::new();
    for id in shared_gone.iter().chain(shared_changed.iter()) {
        id_deletes.insert(id.clone(), label_of(&base_shared[id].0));
    }
    for id in links_gone.iter().chain(links_changed.iter()) {
        id_deletes.insert(id.clone(), label_of(&base_links[id].0));
    }
    for (id, label) in &id_deletes {
        deletes.push(json!({"type": "delete", "id": id, "label": label}));
    }

    // upsert.jsonl: vertices first, then edges.
    let (mut up_nodes, mut up_edges): (Vec<String>, Vec<String>) = (Vec::new(), Vec::new());
    for unit in &touched_units {
        if let Some(u) = current.get(unit) {
            for line in &u.lines {
                if line.starts_with("{\"type\":\"node\"") {
                    up_nodes.push(line.clone());
                } else {
                    up_edges.push(line.clone());
                }
            }
        }
    }
    for id in shared_new.iter().chain(shared_changed.iter()) {
        if let Some((_, line)) = cur_shared.get(id) {
            up_nodes.push(line.clone());
        }
    }
    let mut link_edges_up: BTreeSet<String> = BTreeSet::new();
    for id in links_new.iter().chain(links_changed.iter()) {
        if let Some((v, line)) = cur_links.get(id) {
            if is_edge(v) {
                link_edges_up.insert(id.clone());
            } else {
                up_nodes.push(line.clone());
            }
        }
    }
    for (id, (v, _)) in &cur_links {
        if !is_edge(v) || link_edges_up.contains(id) {
            continue;
        }
        let touches = ["start", "end"].iter().any(|end| v[end]["id"].as_str().and_then(|eid| unit_of_id(eid, &touched_programs)).is_some());
        if touches {
            link_edges_up.insert(id.clone());
        }
    }
    for id in &link_edges_up {
        if let Some((_, line)) = cur_links.get(id) {
            up_edges.push(line.clone());
        }
    }
    let mut upserts = up_nodes;
    upserts.extend(up_edges);

    let list = |units: &BTreeSet<String>, from_current: bool| -> Vec<Value> {
        units
            .iter()
            .map(|u| {
                let programs = if from_current {
                    current.get(u).map(|x| x.programs.clone()).unwrap_or_default()
                } else {
                    base_units.get(u).and_then(|e| e["programs"].as_array().cloned()).unwrap_or_default()
                };
                json!({"unit": u, "programs": programs})
            })
            .collect()
    };
    let changes = json!({
        "added": list(&added, true),
        "changed": list(&changed_all, true),
        "removed": list(&removed, false),
    });

    // manifest.json: the base with the upper layer applied.
    let mut manifest = base.clone();
    manifest["layer"] = json!("upper");
    manifest["base"] = json!(index_cache::hex(&Sha256::digest(&base_bytes)));
    let mut units = base_units.clone();
    for u in &removed {
        units.remove(u);
    }
    for u in &touched_units {
        if let Some(unit) = current.get(u) {
            units.insert(u.clone(), analysis.entry(unit));
        }
    }
    manifest["units"] = Value::Object(units.into_iter().collect::<Map<String, Value>>());

    // Write the upper folder.
    if out.exists() {
        std::fs::remove_dir_all(out).map_err(|e| e.to_string())?;
    }
    std::fs::create_dir_all(out.join("units")).map_err(|e| e.to_string())?;
    for u in &touched_units {
        if let Some(unit) = current.get(u) {
            let target = out.join(format!("units/{}.jsonl", unit.unit));
            if let Some(parent) = target.parent() {
                std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            std::fs::write(&target, unit.lines.iter().map(|l| format!("{l}\n")).collect::<String>()).map_err(|e| e.to_string())?;
        }
    }
    std::fs::write(out.join("changes.json"), serde_json::to_string_pretty(&changes).map_err(|e| e.to_string())? + "\n").map_err(|e| e.to_string())?;
    std::fs::write(out.join("delete.jsonl"), deletes.iter().map(|d| format!("{d}\n")).collect::<String>()).map_err(|e| e.to_string())?;
    std::fs::write(out.join("upsert.jsonl"), upserts.iter().map(|l| format!("{l}\n")).collect::<String>()).map_err(|e| e.to_string())?;
    std::fs::write(out.join("apply.sql"), apply_sql(&deletes, &upserts)).map_err(|e| e.to_string())?;
    std::fs::write(out.join("manifest.json"), serde_json::to_string_pretty(&manifest).map_err(|e| e.to_string())? + "\n").map_err(|e| e.to_string())
}
