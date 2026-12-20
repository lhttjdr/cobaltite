//! `cobaltite analyze`: the graph export of docs/graph-export.md. Each project in `tests/graph/`
//! has `expected.jsonl`, the lines of `graph.ndjson`, sorted. With COBALTITE_WRITE_GRAPH=1 the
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
    let graph = std::fs::read_to_string(out.join("graph.ndjson")).unwrap();
    // The keys in the order of APOC, by which ArcadeDB knows the format; no property `id` on a
    // vertex, as the importer puts the APOC id there.
    for line in graph.lines() {
        assert!(line.starts_with("{\"type\":\"node\",\"id\":\"") || line.starts_with("{\"type\":\"relationship\",\"id\":\""), "{line}");
        let v: serde_json::Value = serde_json::from_str(line).unwrap();
        if v["type"] == "node" {
            assert!(v["properties"].get("id").is_none(), "{line}");
        } else {
            assert_eq!(v["properties"]["id"], v["id"], "{line}");
        }
    }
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
    assert_eq!(got, expected, "{name}: graph.ndjson is not expected.jsonl");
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
    assert_eq!(unit["interface"].as_str().map(str::len), Some(64));
    assert_eq!(manifest["links"]["file"], "links.jsonl");
    assert_eq!(manifest["shared"]["file"], "shared.jsonl");
    assert!(out.join("links.jsonl").exists() && out.join("shared.jsonl").exists());
    let inputs: Vec<&str> = unit["inputs"].as_array().unwrap().iter().filter_map(|i| i["path"].as_str()).collect();
    for path in ["src/main.cbl", "copy/STEPS.cpy", "copy/MORE.cpy"] {
        assert!(inputs.contains(&path), "{path} not in {inputs:?}");
    }
    assert!(out.join("units/src/main.cbl.jsonl").exists());
    let _ = std::fs::remove_dir_all(&root);
}

/// A command of SQL of ArcadeDB on the server of COBALTITE_ARCADEDB, by its HTTP API: `server`
/// for one of the server, else `command` or `query` of the database `db`. The result, or a panic
/// with the error.
fn arcadedb(what: &str, db: &str, sql: &str) -> serde_json::Value {
    let at = std::env::var("COBALTITE_ARCADEDB").expect("COBALTITE_ARCADEDB is the server, see tools/arcadedb.sh");
    let (url, body) = match what {
        "server" => (format!("{at}/api/v1/server"), serde_json::json!({"command": sql})),
        _ => (format!("{at}/api/v1/{what}/{db}"), serde_json::json!({"language": "sql", "command": sql})),
    };
    let o = Command::new("curl").args(["-s", "-w", "\n%{http_code}", "-X", "POST", "-H", "Content-Type: application/json", "--data-binary"]).arg(body.to_string()).arg(&url).output().unwrap();
    let text = String::from_utf8_lossy(&o.stdout);
    let (answer, code) = text.rsplit_once('\n').unwrap_or((&text, ""));
    assert_eq!(code, "200", "{sql}: {answer}");
    serde_json::from_str(answer).unwrap_or_else(|_| panic!("{sql}: {answer}"))
}

/// The values of `column` of the rows of a query, sorted.
fn values(db: &str, sql: &str, column: &str) -> Vec<String> {
    let answer = arcadedb("query", db, sql);
    let mut v: Vec<String> = answer["result"].as_array().unwrap().iter().map(|r| match &r[column] {
        serde_json::Value::String(s) => s.clone(),
        other => other.to_string(),
    }).collect();
    v.sort();
    v
}

/// The base layer goes into ArcadeDB by IMPORT DATABASE as the doc tells: every vertex and edge,
/// each type its own, with our id, the positions and the chain of COPY statements, and edges
/// between the vertices of their ids.
#[test]
#[ignore = "needs ArcadeDB: set COBALTITE_ARCADEDB and COBALTITE_ARCADEDB_IMPORT, see tools/arcadedb-test.sh"]
fn arcadedb_imports_the_base() {
    let import = PathBuf::from(std::env::var("COBALTITE_ARCADEDB_IMPORT").expect("COBALTITE_ARCADEDB_IMPORT is the folder /import of the server"));
    let root = copy_of("structure", "arcadedb");
    let out = root.join("out");
    analyze(&root, &out);
    let graph = std::fs::read_to_string(out.join("graph.ndjson")).unwrap();
    let db = format!("graph{}", std::process::id());
    std::fs::write(import.join(format!("{db}.ndjson")), &graph).unwrap();
    let _ = Command::new("curl").args(["-s", "-X", "POST", "--data-binary"]).arg(serde_json::json!({"command": format!("drop database {db}")}).to_string()).arg(format!("{}/api/v1/server", std::env::var("COBALTITE_ARCADEDB").unwrap())).output();
    arcadedb("server", "", &format!("create database {db}"));
    arcadedb("command", &db, &format!("IMPORT DATABASE file:///import/{db}.ndjson"));

    // Each vertex and edge of the file, by type.
    let mut by_type = std::collections::BTreeMap::<String, Vec<String>>::new();
    for line in graph.lines() {
        let v: serde_json::Value = serde_json::from_str(line).unwrap();
        let label = if v["type"] == "node" { v["labels"][0].as_str().unwrap() } else { v["label"].as_str().unwrap() };
        by_type.entry(label.to_string()).or_default().push(v["id"].as_str().unwrap().to_string());
    }
    for (label, mut ids) in by_type {
        ids.sort();
        assert_eq!(values(&db, &format!("SELECT id FROM `{label}`"), "id"), ids, "{label}");
    }
    // Edges from and to the vertices of their ids.
    assert_eq!(
        values(&db, "SELECT expand(out('CONTAINS')) FROM Program WHERE id = 'program:MAIN'", "id"),
        ["program:MAIN/INNER", "section:MAIN/FIRST-SECTION", "section:MAIN/LAST-SECTION", "statement:MAIN//#1"]
    );
    assert_eq!(
        values(&db, "SELECT expand(in('CONTAINS')) FROM Statement WHERE id = 'statement:MAIN/FIRST-SECTION/STEP-TWO#2'", "id"),
        ["paragraph:MAIN/FIRST-SECTION/STEP-TWO"]
    );
    // Properties of a vertex, with the chain of COPY statements as a list, and of an edge.
    let row = &arcadedb("query", &db, "SELECT file, line, copy FROM Statement WHERE id = 'statement:MAIN/FIRST-SECTION/STEP-TWO#2'")["result"][0];
    assert_eq!(row["file"], "copy/MORE.cpy");
    assert_eq!(row["line"], 1);
    assert_eq!(row["copy"], serde_json::json!(["src/main.cbl:16:5", "copy/STEPS.cpy:3:5"]));
    assert_eq!(values(&db, "SELECT `order` FROM CONTAINS WHERE id = 'program:MAIN CONTAINS section:MAIN/LAST-SECTION'", "order"), ["2"]);

    arcadedb("server", "", &format!("drop database {db}"));
    let _ = std::fs::remove_file(import.join(format!("{db}.ndjson")));
    let _ = std::fs::remove_dir_all(&root);
}

/// Blocks and the cases of FLOWS_TO: IF, EVALUATE with WHENs that share statements, PERFORM
/// with THRU, TIMES, UNTIL, VARYING and TEST AFTER, inline PERFORM, the phrases AT END,
/// INVALID KEY, SIZE ERROR, OVERFLOW, EXCEPTION and their NOT phrases, GO TO, GO TO DEPENDING
/// ON, ALTER, a paragraph with no statement, STOP RUN, GOBACK and EXIT PROGRAM.
#[test]
fn control() {
    check("control");
}

/// EXEC SQL through WHENEVER, as GO TO and as DO PERFORM; EXEC CICS HANDLE CONDITION; and the
/// USE procedures for errors of a file named and of the files opened OUTPUT.
#[test]
fn embedded() {
    check("embedded");
}

/// Data items with groups, FILLER, REDEFINES, RENAMES and OCCURS; files; what each statement
/// reads and writes (MOVE, MOVE CORRESPONDING, INITIALIZE, ACCEPT, READ INTO, WRITE FROM, CALL
/// BY REFERENCE, CONTENT and VALUE, the FILE STATUS); and which writes reach which reads,
/// through a branch, through a PERFORM, through a REDEFINES and a table element.
#[test]
fn data() {
    check("data");
}

/// Between programs: CALL of a literal, with BY REFERENCE, CONTENT and VALUE, to a program of
/// another unit and to an ENTRY of it; CALL of a data item (`call-target`); and of a program the
/// project does not have (`found: false`).
#[test]
fn calls() {
    check("calls");
}

/// Files: ASSIGN literals share a File vertex in the shared unit (ASSIGNED_TO), and ASSIGN to a
/// data item is unknown `assign`.
#[test]
fn files() {
    check("files");
    let root = copy_of("files", "files");
    let out = root.join("out");
    analyze(&root, &out);
    let shared = std::fs::read_to_string(out.join("shared.jsonl")).unwrap();
    assert_eq!(shared.lines().count(), 1, "{shared}");
    assert!(shared.contains("\"id\":\"file:SHARED.DAT\""), "{shared}");
    let _ = std::fs::remove_dir_all(&root);
}

/// SQL: READs and WRITEs from an EXEC SQL statement to its tables and columns, with the host
/// variables in host, into and from; Table and Column vertices in the shared unit.
#[test]
fn sql() {
    check("sql");
    let root = copy_of("sql", "sql");
    let out = root.join("out");
    analyze(&root, &out);
    let shared = std::fs::read_to_string(out.join("shared.jsonl")).unwrap();
    for id in ["table:EMP", "column:EMP.NAME", "column:EMP.SALARY"] {
        assert!(shared.contains(&format!("\"id\":\"{id}\"")), "{id} not in {shared}");
    }
    let _ = std::fs::remove_dir_all(&root);
}

/// CICS: PUT and GET CONTAINER are WRITES and READS of a Container; LINK and XCTL with a
/// COMMAREA are CALLS (via link, xctl) and PASSES commarea to DFHCOMMAREA; START and RETURN
/// TRANSID are STARTS of a Transaction; RUNS from [cics.transactions]; a name that is a data
/// item is unknown cics-dynamic.
#[test]
fn cics() {
    check("cics");
}

/// The files of a folder, with their bytes, sorted by path.
fn folder(dir: &Path) -> Vec<(String, Vec<u8>)> {
    fn walk(base: &Path, dir: &Path, out: &mut Vec<(String, Vec<u8>)>) {
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(base, &p, out);
            } else {
                let rel = p.strip_prefix(base).unwrap().to_string_lossy().replace('\\', "/");
                out.push((rel, std::fs::read(&p).unwrap()));
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, dir, &mut out);
    out.sort();
    out
}

/// The output of `analyze` is the same with any number of threads (`--jobs`).
#[test]
fn jobs_same_output() {
    let root = copy_of("calls", "jobs");
    let mut outs = Vec::new();
    for jobs in ["1", "4", "32"] {
        let out = root.join(format!("out-{jobs}"));
        let run = Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg("analyze").arg("--project").arg(&root).arg("-o").arg(&out).arg("--jobs").arg(jobs).output().unwrap();
        assert_eq!(run.status.code(), Some(0), "{}", String::from_utf8_lossy(&run.stderr));
        outs.push(out);
    }
    let one = folder(&outs[0]);
    assert!(one.iter().any(|(name, _)| name == "graph.ndjson"));
    for out in &outs[1..] {
        assert_eq!(folder(out), one, "{}", out.display());
    }
    let _ = std::fs::remove_dir_all(&root);
}
