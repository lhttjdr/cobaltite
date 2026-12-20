//! `cobaltite analyze`: the graph export of docs/graph-export.md. Each project in `tests/graph/`
//! has `expected.jsonl`, the lines of `graph.jsonl`, sorted. With COBALTITE_WRITE_GRAPH=1 the
//! test writes them, to be read before they are kept.

use std::path::{Path, PathBuf};
use std::process::Command;

/// A copy of a project of `tests/graph`, in a folder of its own.
fn copy_of(name: &str, test: &str) -> PathBuf {
    let from = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/graph").join(name);
    let root = std::env::temp_dir().join(format!("cobaltite-graph-{test}-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    copy(&from, &root);
    root
}

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap().flatten() {
        let (p, name) = (e.path(), e.file_name());
        if p.is_dir() {
            copy(&p, &to.join(name));
        } else if name != "expected.jsonl" {
            std::fs::copy(&p, to.join(name)).unwrap();
        }
    }
}

fn analyze(root: &Path, out: &Path) {
    let run = Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg("analyze").arg("--project").arg(root).arg("-o").arg(out).output().unwrap();
    assert_eq!(run.status.code(), Some(0), "{}", String::from_utf8_lossy(&run.stderr));
}

/// The graph of a project against its `expected.jsonl`.
fn check(name: &str) {
    let root = copy_of(name, "check");
    let out = root.join("out");
    analyze(&root, &out);
    let graph = std::fs::read_to_string(out.join("graph.jsonl")).unwrap();
    // Vertices before edges, as the importer reads them.
    let first_edge = graph.lines().position(|l| l.contains("\"type\":\"relationship\"")).unwrap_or(usize::MAX);
    assert!(graph.lines().skip(first_edge).all(|l| l.contains("\"type\":\"relationship\"")), "a vertex after an edge");
    let mut lines: Vec<&str> = graph.lines().collect();
    lines.sort();
    let got = lines.join("\n") + "\n";
    let expected_file = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/graph").join(name).join("expected.jsonl");
    if std::env::var_os("COBALTITE_WRITE_GRAPH").is_some() {
        std::fs::write(&expected_file, &got).unwrap();
    }
    let expected = std::fs::read_to_string(&expected_file).unwrap_or_default().replace("\r\n", "\n");
    assert_eq!(got, expected, "{name}: graph.jsonl is not expected.jsonl");
    let _ = std::fs::remove_dir_all(&root);
}

/// Programs, a nested one, sections, paragraphs and statements, with their ids, positions and
/// the chain of COPY statements of a copybook copied by a copybook.
#[test]
fn structure() {
    check("structure");
}

/// The manifest: the unit, its programs, and the files read for it.
#[test]
fn manifest() {
    let root = copy_of("structure", "manifest");
    let out = root.join("out");
    analyze(&root, &out);
    let manifest: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(out.join("manifest.json")).unwrap()).unwrap();
    assert_eq!(manifest["format"], 1);
    assert_eq!(manifest["layer"], "base");
    let unit = &manifest["units"]["src/main.cbl"];
    assert_eq!(unit["programs"], serde_json::json!(["program:MAIN", "program:MAIN/INNER"]));
    assert_eq!(unit["file"], "units/src/main.cbl.jsonl");
    assert_eq!(unit["key"].as_str().map(str::len), Some(64));
    let inputs: Vec<&str> = unit["inputs"].as_array().unwrap().iter().filter_map(|i| i["path"].as_str()).collect();
    for path in ["src/main.cbl", "copy/STEPS.cpy", "copy/MORE.cpy"] {
        assert!(inputs.contains(&path), "{path} not in {inputs:?}");
    }
    assert!(out.join("units/src/main.cbl.jsonl").exists());
    let _ = std::fs::remove_dir_all(&root);
}
