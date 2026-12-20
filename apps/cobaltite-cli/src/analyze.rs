//! `cobaltite analyze`: the graph of the programs of a project, control flow and data flow, as
//! JSON lines for a graph database (docs/graph-export.md).

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use cobaltite_backend::CobaltiteBackend;
use cobaltite_project::Workspace;
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};

use crate::index_cache;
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
    match write(&workspace, &root, &out) {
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

fn write(workspace: &Workspace, root: &Path, out: &Path) -> std::io::Result<()> {
    if out.exists() {
        std::fs::remove_dir_all(out)?;
    }
    std::fs::create_dir_all(out.join("units"))?;
    let backend = CobaltiteBackend::new();
    let tool = index_cache::tool();
    let mut jobs = workspace.jobs(&workspace.programs());
    jobs.sort_by(|a, b| a.file.cmp(&b.file));
    let (mut nodes, mut edges) = (Vec::new(), Vec::new());
    let mut units = Map::new();
    for job in &jobs {
        let unit = relative(root, Path::new(&job.file));
        let (lines, read) = backend.graph(job, root, &unit);
        let key = index_cache::key_of(job, &read, &tool, out).map(|k| {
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
        let (lines, errors) = match lines {
            Ok(lines) => (lines, Vec::new()),
            Err(e) => {
                eprintln!("{unit}: {e}");
                (Vec::new(), vec![e.to_string()])
            }
        };
        let mut programs = Vec::new();
        let mut text = String::new();
        for line in &lines {
            text.push_str(line);
            text.push('\n');
            let v: Value = serde_json::from_str(line).unwrap_or_default();
            if v["type"] == "node" {
                if v["labels"][0] == "Program" {
                    programs.push(v["id"].clone());
                }
                nodes.push(line.clone());
            } else {
                edges.push(line.clone());
            }
        }
        let file = format!("units/{unit}.jsonl");
        let target = out.join(&file);
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&target, text)?;
        units.insert(unit.clone(), json!({"key": key, "programs": programs, "inputs": inputs, "file": file, "errors": errors}));
    }
    let mut graph = String::new();
    for line in nodes.iter().chain(&edges) {
        graph.push_str(line);
        graph.push('\n');
    }
    std::fs::write(out.join("graph.ndjson"), graph)?;
    let manifest = json!({
        "format": cobaltite_graph::FORMAT,
        "cobaltite": format!("{}+{}", env!("CARGO_PKG_VERSION"), tool),
        "layer": "base",
        "base": null,
        "units": units,
    });
    std::fs::write(out.join("manifest.json"), serde_json::to_string_pretty(&manifest)? + "\n")
}
