//! `cobaltite analyze`: the graph of the programs of a project, control flow and data flow, as
//! JSON lines for a graph database (docs/graph-export.md).

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use cobaltite_backend::CobaltiteBackend;
use cobaltite_project::Workspace;
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};

use crate::index_cache;
use crate::on_threads;
use crate::Options;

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
    match write(&workspace, &root, &out, o.jobs) {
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

fn analyze_unit(job: &cobaltite_api::IndexJob, backend: &CobaltiteBackend, root: &Path, out: &Path, tool: &str) -> Analyzed {
    let unit = relative(root, Path::new(&job.file));
    let (lines, read) = backend.graph(job, root, &unit);
    let key = index_cache::key_of(job, &read, tool, out).map(|k| {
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

fn write(workspace: &Workspace, root: &Path, out: &Path, threads: Option<usize>) -> Result<(), String> {
    if out.exists() {
        std::fs::remove_dir_all(out).map_err(|e| e.to_string())?;
    }
    std::fs::create_dir_all(out.join("units")).map_err(|e| e.to_string())?;
    let tool = index_cache::tool();
    let mut jobs = workspace.jobs(&workspace.programs());
    jobs.sort_by(|a, b| a.file.cmp(&b.file));
    let n = jobs.len();
    let workers = threads.unwrap_or_else(|| std::thread::available_parallelism().map_or(1, |n| n.get())).min(n).max(1);
    let mut analyzed: Vec<Option<Analyzed>> = (0..n).map(|_| None).collect();
    let stopped = on_threads(
        workers,
        n,
        || Ok(CobaltiteBackend::new()),
        |backend, i| analyze_unit(&jobs[i], backend, root, out, &tool),
        |i, found| {
            if i >= n {
                if let Err(e) = found {
                    eprintln!("{e}");
                }
                return Some(ExitCode::from(2));
            }
            match found {
                Ok(unit) => analyzed[i] = Some(unit),
                Err(e) => {
                    eprintln!("{e}");
                    return Some(ExitCode::from(2));
                }
            }
            None
        },
    );
    if stopped.is_some() {
        return Err("the threads could not start".into());
    }
    let mut units = Map::new();
    let mut summaries = Vec::new();
    let mut pending: Vec<(String, Vec<String>)> = Vec::new();
    for a in analyzed.into_iter().flatten() {
        if let Some(message) = &a.message {
            eprintln!("{message}");
        }
        let interface_hash = index_cache::hex(&Sha256::digest(serde_json::to_string(&a.interface).map_err(|e| e.to_string())?.as_bytes()));
        summaries.extend(a.interface);
        let mut programs = Vec::new();
        for line in &a.lines {
            let v: Value = serde_json::from_str(line).unwrap_or_default();
            if v["type"] == "node" && v["labels"][0] == "Program" {
                programs.push(v["id"].clone());
            }
        }
        let file = format!("units/{}.jsonl", a.unit);
        pending.push((file.clone(), a.lines));
        units.insert(a.unit.clone(), json!({"key": a.key, "programs": programs, "inputs": a.inputs, "interface": interface_hash, "file": file, "errors": a.errors}));
    }
    // Between the programs of all units.
    let links_unit = cobaltite_graph::shared(&summaries);
    let (links, not_found) = cobaltite_graph::links(&summaries, &workspace.project().config().cics.transactions);
    // A statement of a unit whose CALL names no program of the project: the reason is in the
    // unit, beside the statement.
    let not_found: std::collections::HashSet<String> = not_found.into_iter().collect();
    let (mut nodes, mut edges) = (Vec::new(), Vec::new());
    for (file, lines) in &pending {
        let mut text = String::new();
        for line in lines {
            let mut line = line.clone();
            let v: Value = serde_json::from_str(&line).unwrap_or_default();
            if v["type"] == "node" && v["labels"][0] == "Statement" && not_found.contains(v["id"].as_str().unwrap_or("")) {
                line = add_unknown(&line, "not-found");
            }
            let v: Value = serde_json::from_str(&line).unwrap_or_default();
            if v["type"] == "node" {
                nodes.push(line.clone());
            } else {
                edges.push(line.clone());
            }
            text.push_str(&line);
            text.push('\n');
        }
        let target = out.join(file);
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        std::fs::write(target, text).map_err(|e| e.to_string())?;
    }
    let mut text = String::new();
    for line in &links {
        text.push_str(line);
        text.push('\n');
        if line.starts_with("{\"type\":\"node\"") {
            nodes.push(line.clone());
        } else {
            edges.push(line.clone());
        }
    }
    std::fs::write(out.join("links.jsonl"), text).map_err(|e| e.to_string())?;
    for line in &links_unit {
        nodes.push(line.clone());
    }
    std::fs::write(out.join("shared.jsonl"), links_unit.iter().map(|l| format!("{l}\n")).collect::<String>()).map_err(|e| e.to_string())?;
    let mut graph = String::new();
    for line in nodes.iter().chain(&edges) {
        graph.push_str(line);
        graph.push('\n');
    }
    std::fs::write(out.join("graph.ndjson"), graph).map_err(|e| e.to_string())?;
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
