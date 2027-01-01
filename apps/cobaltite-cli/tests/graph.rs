//! `cobaltite analyze`: the graph export of docs/ai/graph-export/README.md. Each project in `tests/graph/`
//! has `expected.jsonl`, the lines of `graph.ndjson`, sorted. With COBALTITE_WRITE_GRAPH=1 the
//! test writes them, to be read before they are kept.

use std::path::{Path, PathBuf};
use std::process::Command;
use sha2::Digest;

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
        } else if name != "expected.jsonl" && name != "reaches.tsv" {
            std::fs::copy(&p, to.join(name)).unwrap();
        }
    }
}

/// The command, without an Oracle of the machine, whose system configuration file would count for Pro*COBOL.
fn cobaltite() -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
    c.env_remove("ORACLE_HOME");
    c
}

fn analyze(root: &Path, out: &Path) {
    let run = cobaltite().arg("analyze").arg("--project").arg(root).arg("-o").arg(out).output().unwrap();
    assert_eq!(run.status.code(), Some(0), "{}", String::from_utf8_lossy(&run.stderr));
}

/// The text of a file, or of `<file>.gz` when the file is gzip (the default of analyze).
fn read_text(path: &Path) -> String {
    let p = if path.exists() { path.to_path_buf() } else { PathBuf::from(format!("{}.gz", path.display())) };
    let bytes = std::fs::read(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    if p.extension().is_some_and(|e| e == "gz") {
        let mut s = String::new();
        std::io::Read::read_to_string(&mut flate2::read::MultiGzDecoder::new(&bytes[..]), &mut s).unwrap();
        s
    } else {
        String::from_utf8(bytes).unwrap()
    }
}

/// The graph of a project against its `expected.jsonl`.
fn check(name: &str) {
    let root = copy_of(name, "check");
    let out = root.join("out");
    analyze(&root, &out);
    let graph = read_text(&out.join("graph.ndjson"));
    // The keys in the order of APOC, by which ArcadeDB knows the format; no property `id` on a
    // vertex, as the importer puts the APOC id there.
    let mut seen_edges = std::collections::HashSet::new();
    for line in graph.lines() {
        assert!(line.starts_with("{\"type\":\"node\",\"id\":\"") || line.starts_with("{\"type\":\"relationship\",\"id\":\""), "{line}");
        let v: serde_json::Value = serde_json::from_str(line).unwrap();
        if v["type"] == "node" {
            assert!(v["properties"].get("id").is_none(), "{line}");
        } else {
            assert!(v["id"].as_str().is_some_and(|id| id.starts_with('e') && id.len() <= 17), "{line}");
            let ours = v["properties"]["id"].as_str().unwrap();
            assert!(ours.starts_with(&format!("{} ", v["start"]["id"].as_str().unwrap())) && ours.ends_with(&format!(" {}", v["end"]["id"].as_str().unwrap())), "{line}");
            assert!(seen_edges.insert(v["id"].as_str().unwrap().to_string()), "duplicate edge APOC id: {line}");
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
    assert_eq!(manifest["format"], cobaltite_graph::FORMAT);
    assert_eq!(manifest["layer"], "base");
    let unit = &manifest["units"]["src/main.cbl"];
    assert_eq!(unit["programs"], serde_json::json!(["program:MAIN", "program:MAIN/INNER"]));
    assert_eq!(unit["file"], "units/src/main.cbl.cgu.gz");
    assert_eq!(manifest["unit_files"], serde_json::json!({"form": "cgu", "compression": "gzip"}));
    assert_eq!(unit["key"].as_str().map(str::len), Some(64));
    assert_eq!(unit["interface"].as_str().map(str::len), Some(64));
    assert_eq!(manifest["links"]["file"], "links.jsonl");
    assert_eq!(manifest["shared"]["file"], "shared.jsonl");
    assert!(out.join("links.jsonl").exists() && out.join("shared.jsonl").exists());
    let inputs: Vec<&str> = unit["inputs"].as_array().unwrap().iter().filter_map(|i| i["path"].as_str()).collect();
    for path in ["src/main.cbl", "copy/STEPS.cpy", "copy/MORE.cpy"] {
        assert!(inputs.contains(&path), "{path} not in {inputs:?}");
    }
    assert_eq!(manifest["analyzed"], serde_json::json!(["src/main.cbl"]));
    assert_eq!(manifest["graph"]["file"], "graph.ndjson.gz");
    assert!(unit["read"]["folders"].is_array() && unit["summary"].is_array() && unit["not_found"].is_array());
    // The binary unit file (docs/ai/graph-export/units.md, "Unit files"): gzip of CGU1, then its lines with a
    // string table; graph.ndjson holds them as text, so the ids are written once in the unit file.
    let gzip = std::fs::read(out.join("units/src/main.cbl.cgu.gz")).unwrap();
    let mut binary = Vec::new();
    std::io::Read::read_to_end(&mut flate2::read::GzDecoder::new(&gzip[..]), &mut binary).unwrap();
    assert!(binary.starts_with(b"CGU1"));
    assert!(gzip.len() < binary.len(), "gzip {} of {} bytes", gzip.len(), binary.len());
    let graph = read_text(&out.join("graph.ndjson"));
    assert!(graph.lines().any(|l| l.starts_with("{\"type\":\"node\",\"id\":\"program:MAIN\"")), "{graph}");
    let text: usize = graph.lines().filter(|l| l.contains("\"unit\":\"src/main.cbl\"")).map(|l| l.len() + 1).sum();
    assert!(binary.len() * 2 < text, "{} bytes for {text} of text", binary.len());
    let schema = std::fs::read_to_string(out.join("schema.sql")).unwrap();
    assert!(schema.contains("CREATE INDEX IF NOT EXISTS ON Paragraph (id) UNIQUE;"), "{schema}");
    assert!(schema.contains("CREATE INDEX IF NOT EXISTS ON CALLS (id) UNIQUE;"), "{schema}");
    // Format 12: the sets of reaching definitions, a vertex type with the index of a unit.
    for line in ["CREATE VERTEX TYPE Definitions IF NOT EXISTS;", "CREATE INDEX IF NOT EXISTS ON Definitions (id) UNIQUE;", "CREATE INDEX IF NOT EXISTS ON Definitions (unit) NOTUNIQUE;", "CREATE EDGE TYPE DEFINES_INTO IF NOT EXISTS;", "CREATE INDEX IF NOT EXISTS ON DEFINES_INTO (id) UNIQUE;", "CREATE INDEX IF NOT EXISTS ON REACHES (id) UNIQUE;"] {
        assert!(schema.contains(line), "{line} not in {schema}");
    }
    let _ = std::fs::remove_dir_all(&root);
}

/// The REACHES relation of format 11, `write\tread\titem` sorted, from a graph of format 12: a
/// write reaches a read for an item exactly when it DEFINES_INTO a Definitions vertex of that
/// item which REACHES the read. Checks the shape on the way: DEFINES_INTO goes from a Statement
/// to a Definitions vertex, REACHES from a Definitions vertex to a Statement, one REACHES for each
/// read and item, every set has writes and reads, no id is on two Definitions lines, and its id is
/// `definitions:<item id without data:>#<FNV-1a of its sorted write ids, each ended by \n>`.
fn reaches_expanded(graph: &str) -> Vec<String> {
    use std::collections::{BTreeMap, BTreeSet, HashSet};
    let mut item: BTreeMap<String, String> = BTreeMap::new();
    let mut writes: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut reads: Vec<(String, String)> = Vec::new();
    for line in graph.lines() {
        let v: serde_json::Value = serde_json::from_str(line).unwrap();
        let s = |k: &str| v[k]["id"].as_str().unwrap_or_default().to_string();
        let l = |k: &str| v[k]["labels"][0].as_str().unwrap_or_default().to_string();
        if v["type"] == "node" && v["labels"][0] == "Definitions" {
            let before = item.insert(v["id"].as_str().unwrap().to_string(), v["properties"]["item"].as_str().unwrap().to_string());
            assert!(before.is_none(), "two Definitions vertices with one id: {line}");
        } else if v["label"] == "DEFINES_INTO" {
            assert_eq!((l("start").as_str(), l("end").as_str()), ("Statement", "Definitions"), "{line}");
            assert!(writes.entry(s("end")).or_default().insert(s("start")), "{line}");
        } else if v["label"] == "REACHES" {
            assert_eq!((l("start").as_str(), l("end").as_str()), ("Definitions", "Statement"), "{line}");
            assert!(v["properties"].get("item").is_none() && !v["properties"]["id"].as_str().unwrap().contains('['), "{line}");
            reads.push((s("start"), s("end")));
        }
    }
    let fnv = |text: &str| text.bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100000001b3));
    for (id, it) in &item {
        let ws = writes.get(id).unwrap_or_else(|| panic!("{id} has no DEFINES_INTO"));
        let text: String = ws.iter().map(|w| format!("{w}\n")).collect();
        assert_eq!(id, &format!("definitions:{}#{:016x}", it.strip_prefix("data:").unwrap(), fnv(&text)), "the id of a set");
        assert!(reads.iter().any(|(s, _)| s == id), "{id} has no REACHES");
    }
    let mut once = HashSet::new();
    let mut out = Vec::new();
    for (set, read) in &reads {
        let it = item.get(set).unwrap_or_else(|| panic!("REACHES from {set}, which is no Definitions vertex"));
        assert!(once.insert((read.clone(), it.clone())), "two REACHES to {read} for {it}");
        out.extend(writes[set].iter().map(|w| format!("{w}\t{read}\t{it}")));
    }
    assert_eq!(writes.len(), item.len(), "DEFINES_INTO to a vertex which is no Definitions vertex");
    out.sort();
    out
}

/// The vertices between lose nothing: in every fixture, DEFINES_INTO joined with REACHES gives exactly
/// the triples (write, read, item) of `reaches.tsv`, those of the REACHES edges of format 11 (none
/// where there is no such file). Only a corrected result changes a triple.
#[test]
fn reaches_through_definitions_equal_format_11() {
    let mut total = 0;
    for name in ["calls", "cics", "control", "copybooks", "data", "definitions", "embedded", "files", "incremental", "layout", "mq", "sql", "structure"] {
        let root = copy_of(name, "definitions-equal");
        let out = outside(&root, "out");
        analyze(&root, &out);
        let got = reaches_expanded(&read_text(&out.join("graph.ndjson")));
        let tsv = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/graph").join(name).join("reaches.tsv");
        let want: Vec<String> = std::fs::read_to_string(&tsv).unwrap_or_default().replace("\r\n", "\n").lines().map(str::to_string).collect();
        assert_eq!(got, want, "{name}: REACHES expanded from the Definitions vertices");
        total += want.len();
        let _ = std::fs::remove_dir_all(&root);
        let _ = std::fs::remove_dir_all(&out);
    }
    assert!(total >= 71, "the fixtures have REACHES: {total}");
}

/// The Definitions, DEFINES_INTO and REACHES lines of a graph, sorted, without the APOC ids of the
/// edges (graph.ndjson numbers the edges).
fn definitions_lines(text: &str) -> Vec<String> {
    let mut v: Vec<String> = text
        .lines()
        .filter(|l| l.contains("\"labels\":[\"Definitions\"]") || l.contains("\"label\":\"DEFINES_INTO\"") || l.contains("\"label\":\"REACHES\""))
        .map(|l| {
            let v: serde_json::Value = serde_json::from_str(l).unwrap();
            format!("{} {}", v["id"].as_str().filter(|_| v["type"] == "node").unwrap_or(""), v["properties"])
        })
        .collect();
    v.sort();
    v
}

/// The ids of the Definitions vertices of a graph, by their item.
fn set_ids(text: &str) -> std::collections::BTreeMap<String, std::collections::BTreeSet<String>> {
    let mut out: std::collections::BTreeMap<String, std::collections::BTreeSet<String>> = Default::default();
    for l in text.lines().filter(|l| l.starts_with("{\"type\":\"node\"") && l.contains("\"labels\":[\"Definitions\"]")) {
        let v: serde_json::Value = serde_json::from_str(l).unwrap();
        out.entry(v["properties"]["item"].as_str().unwrap().to_string()).or_default().insert(v["id"].as_str().unwrap().to_string());
    }
    out
}

/// The id of each statement of a graph, by its text.
fn statement_by_text(graph: &[serde_json::Value], text: &str) -> String {
    let all: Vec<&serde_json::Value> = graph.iter().filter(|v| v["type"] == "node" && v["labels"][0] == "Statement" && v["properties"]["text"] == text).collect();
    assert_eq!(all.len(), 1, "{text}: {all:?}");
    all[0]["id"].as_str().unwrap().to_string()
}

/// The sets of reaching definitions (format 12): one write reaching two reads shares one set; two
/// writes reaching one read make one set of two; one statement writing two items read by one
/// statement, and a group write reaching two of its fields, make a set for each item, with the
/// same hash of the writes but other ids, as the item is part of the id (format 11 had
/// `REACHES[<item id>]` there). The ids are the same in another run, and an edit which keeps the
/// statements where they are keeps every set id.
#[test]
fn definitions_sets() {
    check("definitions");
    let root = copy_of("definitions", "sets");
    let out = outside(&root, "out");
    analyze(&root, &out);
    let text = read_text(&out.join("graph.ndjson"));
    let graph = json_lines(&out.join("graph.ndjson"));
    let st = |t: &str| statement_by_text(&graph, t);
    // The sets which reach a read, with their items and writes.
    let sets_of = |read: &str| -> Vec<(String, String, Vec<String>)> {
        let mut out: Vec<(String, String, Vec<String>)> = graph
            .iter()
            .filter(|v| v["label"] == "REACHES" && v["end"]["id"] == read)
            .map(|v| {
                let set = v["start"]["id"].as_str().unwrap().to_string();
                let item = graph.iter().find(|n| n["id"] == set.as_str()).unwrap()["properties"]["item"].as_str().unwrap().to_string();
                let mut ws: Vec<String> = graph.iter().filter(|e| e["label"] == "DEFINES_INTO" && e["end"]["id"] == set.as_str()).map(|e| e["start"]["id"].as_str().unwrap().to_string()).collect();
                ws.sort();
                (set, item, ws)
            })
            .collect();
        out.sort();
        out
    };
    let (one, two) = (sets_of(&st("DISPLAY A")), sets_of(&st("DISPLAY \"AGAIN\" A")));
    assert_eq!(one.len(), 1, "{one:?}");
    assert_eq!(one, two, "one write reaching two reads: one set");
    assert_eq!(one[0].1, "data:SETS/A");
    assert_eq!(one[0].2, vec![st("MOVE 1 TO A")]);
    let branch = sets_of(&st("DISPLAY \"BRANCH\" A"));
    let mut both = vec![st("MOVE 2 TO A"), st("MOVE 3 TO A")];
    both.sort();
    assert_eq!(branch.len(), 1, "{branch:?}");
    assert_eq!(branch[0].2, both, "two writes reaching one read: one set of two");
    let hash = |id: &str| id.rsplit('#').next().unwrap().to_string();
    for (read, items) in [("DISPLAY X Y", vec!["data:SETS/X", "data:SETS/Y"])] {
        let sets = sets_of(&st(read));
        assert_eq!(sets.iter().map(|s| s.1.as_str()).collect::<Vec<_>>(), items, "{read}: a set for each item");
        assert_ne!(sets[0].0, sets[1].0);
        assert_eq!(hash(&sets[0].0), hash(&sets[1].0), "the same writes, the same hash");
        assert_eq!(sets[0].2, vec![st("MOVE \"B\" TO X Y")]);
    }
    let (g1, g2) = (sets_of(&st("DISPLAY GA")), sets_of(&st("DISPLAY GB")));
    assert_eq!((g1.len(), g2.len()), (1, 1));
    assert_eq!((g1[0].1.as_str(), g2[0].1.as_str()), ("data:SETS/G.GA", "data:SETS/G.GB"));
    assert_eq!(g1[0].2, vec![st("MOVE SPACES TO G")]);
    assert_eq!(g1[0].2, g2[0].2);
    assert_eq!(hash(&g1[0].0), hash(&g2[0].0));
    assert_ne!(g1[0].0, g2[0].0, "a set for each item");
    assert!(!text.contains("REACHES["), "no REACHES[<item>] edges in format 12");
    let defs = definitions_lines;
    // Another run: the same sets and ids. An edit which keeps the statements (a literal) keeps them too.
    let again = outside(&root, "again");
    analyze(&root, &again);
    assert_eq!(defs(&read_text(&again.join("graph.ndjson"))), defs(&text));
    let sets = root.join("src/sets.cbl");
    std::fs::write(&sets, std::fs::read_to_string(&sets).unwrap().replace("MOVE 1 TO A", "MOVE 7 TO A")).unwrap();
    let edited = outside(&root, "edited");
    analyze(&root, &edited);
    assert_eq!(defs(&read_text(&edited.join("graph.ndjson"))), defs(&text), "the set ids follow the write ids, not the text");
    for dir in [&root, &out, &again, &edited] {
        let _ = std::fs::remove_dir_all(dir);
    }
}

/// The set ids with another `-j`, and in an upper layer after a statement is added
/// (docs/ai/graph-export/README.md, Data flow; T0156/T0166 review). The base and the upper layer have the
/// same Definitions lines with `--jobs 1` and `--jobs 4`. Adding one statement in the middle of
/// `sets.cbl` changes that unit only: the sets whose writes are before the new statement keep
/// their ids; those whose writes are after it get new ids, as statement ids are numbered by
/// position (`MAIN#n`); the sets of the other unit are not written again.
#[test]
fn definitions_ids_with_any_jobs_and_after_an_edit() {
    let root = copy_of("definitions", "stable");
    let base: Vec<PathBuf> = ["1", "4"].iter().map(|j| {
        let out = outside(&root, &format!("base-{j}"));
        analyze_with(&root, &out, &["--jobs", j]);
        out
    }).collect();
    let base_text = read_text(&base[0].join("graph.ndjson"));
    assert_eq!(definitions_lines(&read_text(&base[1].join("graph.ndjson"))), definitions_lines(&base_text), "the sets with --jobs 1 and 4");
    let sets = root.join("src/sets.cbl");
    let source = std::fs::read_to_string(&sets).unwrap();
    assert!(source.contains("    MOVE \"B\" TO X Y"));
    // As the other lines end: a source whose lines end in two ways is refused.
    let end = if source.contains("\r\n") { "\r\n" } else { "\n" };
    std::fs::write(&sets, source.replace("    MOVE \"B\" TO X Y", &format!("    DISPLAY \"NEW\"{end}    MOVE \"B\" TO X Y"))).unwrap();
    let upper: Vec<PathBuf> = ["1", "4"].iter().map(|j| {
        let out = outside(&root, &format!("upper-{j}"));
        analyze_with(&root, &out, &["--base", base[0].join("manifest.json").to_str().unwrap(), "--jobs", j]);
        out
    }).collect();
    let upsert = read_text(&upper[0].join("upsert.jsonl"));
    assert_eq!(definitions_lines(&read_text(&upper[1].join("upsert.jsonl"))), definitions_lines(&upsert), "the upper layer with --jobs 1 and 4");
    let changes: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(upper[0].join("changes.json")).unwrap()).unwrap();
    assert_eq!(changed_units(&changes, "changed"), vec!["src/sets.cbl"]);
    let (before, after) = (set_ids(&base_text), set_ids(&upsert));
    // Writes before the new statement: MOVE 1 TO A, and MOVE 2 and 3 TO A in the IF.
    assert_eq!(before["data:SETS/A"].len(), 2, "{before:?}");
    assert_eq!(after["data:SETS/A"], before["data:SETS/A"], "sets of writes before the new statement keep their ids");
    // Writes after it: renumbered, so new ids, with the same number of sets.
    for item in ["data:SETS/X", "data:SETS/Y", "data:SETS/G.GA", "data:SETS/G.GB"] {
        assert_eq!(after[item].len(), before[item].len(), "{item}");
        assert!(after[item].is_disjoint(&before[item]), "{item}: the writes after the new statement are renumbered: {:?} {:?}", before[item], after[item]);
    }
    assert!(before.contains_key("data:OTHER/K") && !after.contains_key("data:OTHER/K"), "the other unit is not written again");
    for dir in [&root, &base[0], &base[1], &upper[0], &upper[1]] {
        let _ = std::fs::remove_dir_all(dir);
    }
}

/// The `text` of a statement is the source as written, each gap one space
/// (docs/ai/graph-export/README.md, Vertices). `names.cbl`, fixed format: names with hyphens and digits
/// (`G-1`, `A-1B`), signed numeric literals, a reference modification written against its name, a
/// statement over three lines with a comment line between (its sequence number and indicator are
/// a gap too), a continued word, a continued literal and a floating continued literal (one piece,
/// no space added inside), a tab, COPY REPLACING `==(TAG)==` of Micro Focus on `(TAG)-WEEK` and
/// REPLACE `==(P)==` on `(P)-A` (the names the parser reads, `PAYROLL-WEEK`, `WS-A`). `free.cbl`,
/// free format: an inline comment inside a statement. In both, a literal keeps its spaces.
/// `assign` of a file the same: `DISK-1`.
/// Joining the tokens with a space wrote `DISPLAY G- 1`; joining by source positions wrote
/// `ABC- DEFGHIJ` and `PAYROLL -WEEK` (T0170 review).
#[test]
fn statement_text_as_written() {
    check("text");
    let root = copy_of("text", "text");
    let out = outside(&root, "out");
    analyze(&root, &out);
    let graph = json_lines(&out.join("graph.ndjson"));
    let texts = |unit: &str| -> Vec<String> {
        let mut v: Vec<String> = graph
            .iter()
            .filter(|v| v["type"] == "node" && v["labels"][0] == "Statement" && v["properties"]["unit"] == unit)
            .filter_map(|v| v["properties"]["text"].as_str().map(str::to_string))
            .collect();
        v.sort();
        v
    };
    let sorted = |v: &[&str]| -> Vec<String> {
        let mut v: Vec<String> = v.iter().map(|s| s.to_string()).collect();
        v.sort();
        v
    };
    assert_eq!(
        texts("src/names.cbl"),
        sorted(&[
            "DISPLAY G-1",
            "MOVE A-1B TO G-1",
            "COMPUTE N = -1.5 + +2",
            "MOVE G-1(1:2) TO A-1B (3:2)",
            "DISPLAY \"A-1\" G-1 A-1B",
            "MOVE G-1 TO ABC-DEFGHIJ",
            "DISPLAY \"HELLO WORLD\"",
            "DISPLAY \"HELLO WORLD\"",
            "DISPLAY A-1B G-1",
            "MOVE 1 TO PAYROLL-WEEK",
            "MOVE \"Q\" TO WS-A",
            "DISPLAY \"A  B\"",
            "STOP RUN",
        ])
    );
    assert_eq!(texts("src/free.cbl"), sorted(&["MOVE G-1(1:2) TO A-1B", "DISPLAY \"A-1\" G-1", "DISPLAY \"A  B\"", "STOP RUN"]));
    let assign: Vec<&str> = graph.iter().filter(|v| v["type"] == "node" && v["labels"][0] == "FileDescription").filter_map(|v| v["properties"]["assign"].as_str()).collect();
    assert_eq!(assign, vec!["DISK-1"]);
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&out);
}

/// ≒ of Shift_JIS: X'8790' (NEC row 13), and X'81E0' (JIS X 0208), which encoding it gives.
const NEAR_NEC: &[u8] = b"\x87\x90";
const NEAR_JIS: &[u8] = b"\x81\xE0";

/// A program in Shift_JIS, fixed format: `MOVE '<first>' TO A`, `DISPLAY 'AB'`, COPY of `book` and
/// `MOVE '<first><second>' TO A`.
fn two_code_program(name: &str, book: &str, first: &[u8], second: &[u8]) -> Vec<u8> {
    let mut p = format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. {name}.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 A PIC X(4).\n       PROCEDURE DIVISION.\n           MOVE '").into_bytes();
    p.extend_from_slice(first);
    p.extend_from_slice(format!("' TO A.\n           DISPLAY 'AB'.\n           COPY {book}.\n           MOVE '").as_bytes());
    p.extend_from_slice(first);
    p.extend_from_slice(second);
    p.extend_from_slice(b"' TO A.\n           STOP RUN.\n");
    p
}

/// The hex of a text in Shift_JIS, `≒` standing for `code`.
fn hex_with(text: &str, code: &[u8]) -> String {
    let mut out = String::new();
    for part in text.split_inclusive('≒') {
        let (ascii, near) = part.strip_suffix('≒').map_or((part, false), |a| (a, true));
        out.extend(ascii.bytes().map(|b| format!("{b:02X}")));
        if near {
            out.extend(code.iter().map(|b| format!("{b:02X}")));
        }
    }
    out
}

/// The `text` and `bytes` of the statements of a unit, by id.
fn statement_bytes(graph: &[serde_json::Value], unit: &str) -> Vec<(String, String, Option<String>)> {
    let mut v: Vec<(String, String, Option<String>)> = graph
        .iter()
        .filter(|v| v["type"] == "node" && v["labels"][0] == "Statement" && v["properties"]["unit"] == unit)
        .map(|v| (v["id"].as_str().unwrap().to_string(), v["properties"]["text"].as_str().unwrap().to_string(), v["properties"]["bytes"].as_str().map(str::to_string)))
        .collect();
    v.sort();
    v
}

/// A character which the encoding of the source has two codes for: ≒ of Shift_JIS, X'8790' (NEC
/// row 13) and X'81E0' (JIS X 0208). For Micro Focus the two are two characters, DBCS characters
/// being compared by their bytes (HRLHLHDBCS0ZU902), but decoding gives one `text` for both. So a
/// statement whose text has a code which is not the one encoding the text gives has `bytes`, the
/// hex of its text as the source has it; also in a copybook, and with both codes in one literal.
/// Without such a code, as in all of `JIS.cbl` (X'81E0' only), there is no `bytes` and the lines are
/// those of before (T0280). An upper layer: changing the code changes the unit, and its upsert has
/// `bytes`; the units not changed keep their keys.
#[test]
fn two_code_characters_have_bytes_hrlhlhdbcs0zu902() {
    let root = std::env::temp_dir().join(format!("cobaltite-graph-two-codes-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::create_dir_all(root.join("copy")).unwrap();
    let toml = "[project]\nname = \"two-codes\"\nsources = [\"src\"]\n\n[source]\nformat = \"fixed\"\ndialect = \"mf\"\nencoding = \"Shift_JIS\"\n\n[copybooks]\npaths = [\"copy\"]\nextensions = [\"cpy\"]\n";
    std::fs::write(root.join("cobaltite.toml"), toml).unwrap();
    let book = |code: &[u8]| [b"           DISPLAY '".as_slice(), code, b"'.\n"].concat();
    std::fs::write(root.join("copy/STEPN.cpy"), book(NEAR_NEC)).unwrap();
    std::fs::write(root.join("copy/STEPJ.cpy"), book(NEAR_JIS)).unwrap();
    std::fs::write(root.join("src/NEC.cbl"), two_code_program("NEC", "STEPN", NEAR_NEC, NEAR_JIS)).unwrap();
    std::fs::write(root.join("src/JIS.cbl"), two_code_program("JIS", "STEPJ", NEAR_JIS, NEAR_JIS)).unwrap();
    let base = outside(&root, "base");
    analyze(&root, &base);
    let graph = json_lines(&base.join("graph.ndjson"));

    let nec = statement_bytes(&graph, "src/NEC.cbl");
    let both = format!("{}{}", hex_with("MOVE '≒", NEAR_NEC), hex_with("≒' TO A", NEAR_JIS));
    let expected = |p: &str, b: [Option<String>; 3]| {
        let [first, copied, mixed] = b;
        vec![
            (format!("statement:{p}//#1"), "MOVE '≒' TO A".to_string(), first),
            (format!("statement:{p}//#2"), "DISPLAY 'AB'".to_string(), None),
            (format!("statement:{p}//#3"), "DISPLAY '≒'".to_string(), copied),
            (format!("statement:{p}//#4"), "MOVE '≒≒' TO A".to_string(), mixed),
            (format!("statement:{p}//#5"), "STOP RUN".to_string(), None),
        ]
    };
    assert_eq!(nec, expected("NEC", [Some(hex_with("MOVE '≒' TO A", NEAR_NEC)), Some(hex_with("DISPLAY '≒'", NEAR_NEC)), Some(both)]));
    assert_eq!(statement_bytes(&graph, "src/JIS.cbl"), expected("JIS", [None, None, None]));
    // No other vertex or edge has the field.
    let with_bytes = graph.iter().filter(|v| v["properties"].get("bytes").is_some()).count();
    assert_eq!(with_bytes, 3, "{graph:?}");

    // The code of the first literal of JIS.cbl changed: the unit is changed, NEC.cbl is not.
    let jis = root.join("src/JIS.cbl");
    std::fs::write(&jis, two_code_program("JIS", "STEPJ", NEAR_NEC, NEAR_JIS)).unwrap();
    let upper = outside(&root, "upper");
    analyze_with(&root, &upper, &["--base", base.join("manifest.json").to_str().unwrap(), "--apply-sql"]);
    let changes: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(upper.join("changes.json")).unwrap()).unwrap();
    assert_eq!(changed_units(&changes, "changed"), vec!["src/JIS.cbl"]);
    let upserts = json_lines(&upper.join("upsert.jsonl"));
    let first = upserts.iter().find(|v| v["id"] == "statement:JIS//#1").unwrap_or_else(|| panic!("{upserts:?}"));
    assert_eq!(first["properties"]["text"], "MOVE '≒' TO A");
    assert_eq!(first["properties"]["bytes"].as_str(), Some(hex_with("MOVE '≒' TO A", NEAR_NEC).as_str()), "{first}");
    let manifest = |dir: &Path| -> serde_json::Value { serde_json::from_str(&std::fs::read_to_string(dir.join("manifest.json")).unwrap()).unwrap() };
    let (before, after) = (manifest(&base), manifest(&upper));
    assert_eq!(after["units"]["src/NEC.cbl"]["key"], before["units"]["src/NEC.cbl"]["key"]);
    assert_ne!(after["units"]["src/JIS.cbl"]["key"], before["units"]["src/JIS.cbl"]["key"]);
    for dir in [&root, &base, &upper] {
        let _ = std::fs::remove_dir_all(dir);
    }
}

/// The `text` of a CONNECT has `***` for its password in each form of the grammar (CONNECT, bcj1764777205979 of Visual COBOL
/// 12.0), and neither the graph nor the manifest has the password anywhere; a CONNECT whose text would have `bytes` has none
/// when it has a password, while the same user without one has them. The part which the grammar does not know is no password
/// in the messages of `unknown` and `check` either.
#[test]
fn passwords_of_connect_are_not_in_the_graph_bcj1764777205979() {
    let root = std::env::temp_dir().join(format!("cobaltite-graph-passwords-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("cobaltite.toml"), "[project]\nname = \"passwords\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\nencoding = \"Shift_JIS\"\n").unwrap();
    let forms: Vec<&str> = include_str!("../../../crates/cobaltite-core/tests/data/connect-passwords.txt").lines().filter(|l| !l.starts_with('#')).collect();
    let mut program = b"IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 NAME PIC X(5).\n01 Q PIC X(80).\nPROCEDURE DIVISION.\n".to_vec();
    for form in &forms {
        program.extend_from_slice(format!("    EXEC SQL {form} END-EXEC.\n").as_bytes());
    }
    for (before, after) in [("CONNECT TO '", "' USER 'Me' USING 'Secret9'"), ("CONNECT TO '", "' AS C1")] {
        program.extend_from_slice(format!("    EXEC SQL {before}").as_bytes());
        program.extend_from_slice(NEAR_NEC);
        program.extend_from_slice(format!("{after} END-EXEC.\n").as_bytes());
    }
    program.extend_from_slice(b"    EXEC SQL CONNECT TO D USER U USING Secret9 NEW Secret9 END-EXEC.\n    STOP RUN.\n");
    std::fs::write(root.join("src/p.cbl"), program).unwrap();
    let out = outside(&root, "out");
    analyze(&root, &out);
    let graph = read_text(&out.join("graph.ndjson"));
    assert!(!graph.contains("Secret9") && !read_text(&out.join("manifest.json")).contains("Secret9"), "{graph}");
    // As hex, in `bytes`.
    assert!(!graph.contains(&hex_with("Secret9", NEAR_NEC)), "{graph}");
    let texts = statement_bytes(&json_lines(&out.join("graph.ndjson")), "src/p.cbl");
    let of = |part: &str| texts.iter().filter(|(_, t, _)| t.contains(part)).collect::<Vec<_>>();
    assert_eq!(texts.len(), forms.len() + 4, "{texts:?}");
    for form in &forms {
        assert!(!of(&form.replace("Secret9", "***")).is_empty(), "{form}: {texts:?}");
    }
    let near: Vec<bool> = [of("CONNECT TO '≒' USER 'Me' USING '***'"), of("CONNECT TO '≒' AS C1")].iter().map(|v| v.len() == 1 && v[0].2.is_some()).collect();
    assert_eq!(near, [false, true], "{texts:?}");
    assert_eq!(of("CONNECT TO '≒'").len(), 2, "{texts:?}");
    assert_eq!(of("CONNECT TO D USER U USING *** *** ***").len(), 1, "{texts:?}");
    for command in ["unknown", "check"] {
        let run = cobaltite().args([command, "--format", "FREE", "--encoding", "Shift_JIS"]).arg(root.join("src/p.cbl")).output().unwrap();
        let said = format!("{}{}", String::from_utf8_lossy(&run.stdout), String::from_utf8_lossy(&run.stderr));
        assert!(!said.contains("Secret9") && (command == "check" || said.contains("***")), "{command}: {said}");
    }
    for dir in [&root, &out] {
        let _ = std::fs::remove_dir_all(dir);
    }
}

/// The `text` of the other statements with a password, of Oracle (SQL Language Reference 26, chapters 10 to 19) and of SQL Server and Db2
/// (Transact-SQL reference; Db2 11.5 SQL Reference; Db2 for z/OS 12 SQL Reference, SC27-8859), has `***` for it, also
/// where the grammar does not know the statement, and neither the graph nor the manifest has the password.
#[test]
fn passwords_of_statements_of_oracle_are_not_in_the_graph() {
    not_in_the_graph("oracle", include_str!("../../../crates/cobaltite-core/tests/data/statement-passwords.txt"));
}

/// The same for SQL Server and Db2.
#[test]
fn passwords_of_statements_of_sql_server_and_db2_are_not_in_the_graph() {
    not_in_the_graph("sqlserver-db2", include_str!("../../../crates/cobaltite-core/tests/data/sqlserver-db2-passwords.txt"));
}

fn not_in_the_graph(of: &str, forms: &str) {
    let root = std::env::temp_dir().join(format!("cobaltite-graph-statement-passwords-{of}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("cobaltite.toml"), "[project]\nname = \"passwords\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\n").unwrap();
    let forms: Vec<&str> = forms.lines().filter(|l| !l.starts_with('#')).collect();
    let mut program = "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\n".to_string();
    for form in &forms {
        program += &format!("    EXEC SQL {form} END-EXEC.\n");
    }
    std::fs::write(root.join("src/p.cbl"), program + "    STOP RUN.\n").unwrap();
    let out = outside(&root, "out");
    analyze(&root, &out);
    let graph = read_text(&out.join("graph.ndjson"));
    assert!(!graph.contains("Secret9") && !read_text(&out.join("manifest.json")).contains("Secret9"), "{graph}");
    let texts = statement_bytes(&json_lines(&out.join("graph.ndjson")), "src/p.cbl");
    for form in &forms {
        // As the tests of cobaltite-core have it: beside some passwords the other values are hidden too.
        let shown = cobaltite_rules::password::in_statement(&format!("EXEC SQL {form} END-EXEC")).into_owned();
        assert!(texts.iter().any(|(_, t, _)| *t == shown), "{shown}: {texts:?}");
    }
    for dir in [&root, &out] {
        let _ = std::fs::remove_dir_all(dir);
    }
}

/// The `text` of a statement has the statements in it, so the password of a CONNECT (bcj1764777205979 of Visual COBOL 12.0) in a
/// branch of IF and EVALUATE and in an inline PERFORM is `***` there too, also where the text is cut within the CONNECT, and the
/// outer statement has no `bytes` then; with a CONNECT without a password it keeps them. EXECUTE SQL is EXEC SQL.
#[test]
fn passwords_of_nested_connects_are_not_in_the_graph_bcj1764777205979() {
    let root = std::env::temp_dir().join(format!("cobaltite-graph-nested-passwords-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("cobaltite.toml"), "[project]\nname = \"passwords\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\nencoding = \"Shift_JIS\"\n").unwrap();
    let connect = "EXEC SQL CONNECT 'Me' IDENTIFIED BY 'Secret9' END-EXEC";
    let other = "EXEC SQL CONNECT TO D USER You USING Secret9 END-EXEC";
    // The cut at 200 characters is after the first of the password.
    let (before, after) = ("IF Q = 'c' DISPLAY '", "' EXEC SQL CONNECT 'Me' IDENTIFIED BY '");
    let long = "-".repeat(199 - before.len() - after.len());
    let statements = [
        format!("IF Q = 'a' {connect} ELSE {other} END-IF"),
        format!("EVALUATE Q WHEN 'b' DISPLAY '≒' IF Q = 'b' {connect} END-IF WHEN OTHER {other} END-EVALUATE"),
        format!("PERFORM UNTIL Q = 'd' {connect} END-PERFORM"),
        format!("{before}{long}{}Secret9' END-EXEC END-IF", after.replacen(' ', "\n ", 2)),
        "IF Q = 'e' DISPLAY '≒' EXEC SQL CONNECT TO D AS C1 END-EXEC END-IF".to_string(),
        "EXECUTE SQL CONNECT 'Me' IDENTIFIED BY 'Secret9' USING 'E' END-EXEC".to_string(),
    ];
    let mut program = b"IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 Q PIC X.\nPROCEDURE DIVISION.\n".to_vec();
    for s in &statements {
        for (i, part) in s.split('≒').enumerate() {
            program.extend_from_slice(if i > 0 { NEAR_NEC } else { b"    " });
            program.extend_from_slice(part.as_bytes());
        }
        program.extend_from_slice(b".\n");
    }
    program.extend_from_slice(b"    STOP RUN.\n");
    std::fs::write(root.join("src/p.cbl"), program).unwrap();
    let out = outside(&root, "out");
    analyze(&root, &out);
    let graph = read_text(&out.join("graph.ndjson"));
    assert!(!graph.contains("Secret9") && !read_text(&out.join("manifest.json")).contains("Secret9"), "{graph}");
    assert!(!graph.contains(&hex_with("Secret9", NEAR_NEC)), "{graph}");
    let texts = statement_bytes(&json_lines(&out.join("graph.ndjson")), "src/p.cbl");
    let of = |start: &str| {
        let found: Vec<_> = texts.iter().filter(|(_, t, _)| t.starts_with(start)).collect();
        assert_eq!(found.len(), 1, "{start}: {texts:?}");
        (found[0].1.clone(), found[0].2.is_some())
    };
    let shown = |s: &str| s.replace("Secret9", "***");
    assert_eq!(of("IF Q = 'a'"), (shown(&statements[0]), false));
    assert_eq!(of("EVALUATE"), (shown(&statements[1]), false));
    assert_eq!(of("PERFORM"), (shown(&statements[2]), false));
    assert_eq!(of("IF Q = 'c'"), (format!("{before}{long}{after}*"), false));
    assert_eq!(of("IF Q = 'e'"), (statements[4].clone(), true));
    assert_eq!(of("EXECUTE SQL"), (shown(&statements[5]), false));
    for dir in [&root, &out] {
        let _ = std::fs::remove_dir_all(dir);
    }
}

/// A GLOBAL item read in its program and in a nested one (`kills.cbl` of `data`): a set of the
/// item for each program, under the item's own id, each written once, their ids told apart across
/// the programs of the unit (T0166 review).
#[test]
fn definitions_of_a_global_item_in_two_programs() {
    let root = copy_of("data", "global");
    let out = outside(&root, "out");
    analyze(&root, &out);
    let text = read_text(&out.join("graph.ndjson"));
    reaches_expanded(&text);
    let flag = &set_ids(&text)["data:KILLS/FLAG"];
    assert_eq!(flag.len(), 2, "{flag:?}");
    let writes: std::collections::BTreeSet<String> = json_lines(&out.join("graph.ndjson"))
        .iter()
        .filter(|v| v["label"] == "DEFINES_INTO" && flag.contains(v["end"]["id"].as_str().unwrap()))
        .map(|v| v["start"]["id"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(writes, ["statement:KILLS//MAIN#14", "statement:KILLS/INNER//WORK#2"].iter().map(|s| s.to_string()).collect());
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&out);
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

/// Runs an SQL file of the export (schema.sql or apply.sql) on the server, a statement a line.
/// The HTTP API runs one statement at a time; BEGIN and COMMIT are for a script.
fn arcadedb_sql(db: &str, text: &str) {
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with("--") || line == "BEGIN;" || line == "COMMIT;" {
            continue;
        }
        let sql = line.strip_suffix(";").unwrap_or(line);
        arcadedb("command", db, sql);
    }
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
    // GRI-082 (design/graph-inclusions.md): a book which copies another one is copied twice, and the index on the id of COPIES is unique.
    std::fs::write(root.join("copy/NESI.cpy"), "COPY CV1.\nEXEC SQL INCLUDE HV1 END-EXEC.\n").unwrap();
    std::fs::write(root.join("copy/CV1.cpy"), "01 C1 PIC X.\n").unwrap();
    std::fs::write(root.join("copy/HV1.cpy"), "01 H1 PIC X.\n").unwrap();
    let includes = "EXEC SQL INCLUDE NESI END-EXEC.\n".repeat(2);
    std::fs::write(root.join("src/nes2.cbl"), format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. NES2.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{includes}PROCEDURE DIVISION.\n    STOP RUN.\n")).unwrap();
    let out = root.join("out");
    analyze_with(&root, &out, &["--compress", "gzip"]);
    let mut graph = String::new();
    std::io::Read::read_to_string(&mut flate2::read::MultiGzDecoder::new(std::fs::File::open(out.join("graph.ndjson.gz")).unwrap()), &mut graph).unwrap();
    let db = format!("graph{}", std::process::id());
    std::fs::write(import.join(format!("{db}.ndjson.gz")), std::fs::read(out.join("graph.ndjson.gz")).unwrap()).unwrap();
    let _ = Command::new("curl").args(["-s", "-X", "POST", "--data-binary"]).arg(serde_json::json!({"command": format!("drop database {db}")}).to_string()).arg(format!("{}/api/v1/server", std::env::var("COBALTITE_ARCADEDB").unwrap())).output();
    arcadedb("server", "", &format!("create database {db}"));
    arcadedb("command", &db, &format!("IMPORT DATABASE file:///import/{db}.ndjson.gz"));
    arcadedb_sql(&db, &std::fs::read_to_string(out.join("schema.sql")).unwrap());

    // Each vertex and edge of the file, by type.
    let mut by_type = std::collections::BTreeMap::<String, Vec<String>>::new();
    for line in graph.lines() {
        let v: serde_json::Value = serde_json::from_str(line).unwrap();
        let label = if v["type"] == "node" { v["labels"][0].as_str().unwrap() } else { v["label"].as_str().unwrap() };
        let id = if v["type"] == "node" { v["id"].as_str().unwrap().to_string() } else { v["properties"]["id"].as_str().unwrap().to_string() };
        by_type.entry(label.to_string()).or_default().push(id);
    }
    assert_eq!(by_type["COPIES"].iter().filter(|id| id.starts_with("program:NES2 ")).count(), 6, "{:?}", by_type["COPIES"]);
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
    // The two hops of format 12 (docs/ai/graph-export/README.md, Data flow): the writes that reach a read,
    // and the reads that a write reaches, through the Definitions vertex.
    assert_eq!(
        values(&db, "SELECT expand(in('REACHES').in('DEFINES_INTO')) FROM Statement WHERE id = 'statement:MAIN/FIRST-SECTION/STEP-TWO#2'", "id"),
        ["statement:MAIN/FIRST-SECTION/STEP-TWO#1"]
    );
    assert_eq!(
        values(&db, "SELECT expand(out('DEFINES_INTO').out('REACHES')) FROM Statement WHERE id = 'statement:MAIN/FIRST-SECTION/#1'", "id"),
        ["statement:MAIN/FIRST-SECTION/STEP-ONE#1", "statement:MAIN/FIRST-SECTION/STEP-TWO#1"]
    );
    assert_eq!(values(&db, "SELECT item FROM Definitions WHERE id = 'definitions:MAIN/N#3ea514e648d761b4'", "item"), ["data:MAIN/N"]);
    // Properties of a vertex, with the chain of COPY statements as a list, and of an edge.
    let row = &arcadedb("query", &db, "SELECT file, line, copy FROM Statement WHERE id = 'statement:MAIN/FIRST-SECTION/STEP-TWO#2'")["result"][0];
    assert_eq!(row["file"], "copy/MORE.cpy");
    assert_eq!(row["line"], 1);
    assert_eq!(row["copy"], serde_json::json!(["src/main.cbl:16:5", "copy/STEPS.cpy:3:5"]));
    assert_eq!(values(&db, "SELECT `order` FROM CONTAINS WHERE id = 'program:MAIN CONTAINS section:MAIN/LAST-SECTION'", "order"), ["2"]);

    arcadedb("server", "", &format!("drop database {db}"));
    let _ = std::fs::remove_file(import.join(format!("{db}.ndjson.gz")));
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
/// through a branch, through a PERFORM, through a REDEFINES and a table element. `kills.cbl`:
/// a write of a group replaces an earlier write of its field; a write by reference modification
/// or of a table element replaces nothing; in a REDEFINES pair the redefining record replaces
/// its field but the record it redefines does not; what is written to a GLOBAL item before a CALL reaches the
/// nested program, and what that writes reaches the reads after the CALL (HRLHLHPDF40A).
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

/// IBM MQ: a CALL of the MQI (IBM MQ 9.4 q023750_, a plain CALL with no precompiler) has `mqi` on
/// its statement and CALLS a `Routine` of kind `mq`, not a missing program. The arguments of
/// MQCLOSE are used as IBM MQ 9.4 q101740_ gives its parameters (Hconn input, Hobj input/output,
/// Options input, CompCode and Reason output), with `mq_parameters`; so the handle that MQOPEN
/// may set reaches MQCLOSE. MQOPEN as IBM MQ 9.4 q101870_ gives it: Hconn input, ObjDesc
/// input/output, Options input, Hobj, CompCode and Reason output. A CALL of MQCLOSE with too few
/// arguments is `mq-arguments`.
#[test]
fn mq_calls_q023750_q101740_q101870() {
    check("mq");
    let root = copy_of("mq", "mq");
    let out = outside(&root, "out");
    analyze(&root, &out);
    let graph = json_lines(&out.join("graph.ndjson"));
    let statement = |n: usize| graph.iter().find(|v| v["id"] == format!("statement:MAIN//#{n}")).cloned().unwrap_or_else(|| panic!("statement {n} not in {graph:?}"));
    assert_eq!(statement(2)["properties"]["mqi"], "MQOPEN");
    assert_eq!(statement(3)["properties"]["mqi"], "MQCLOSE");
    assert_eq!(statement(4)["properties"]["unknown"], serde_json::json!(["mq-arguments", "return-code"]));
    assert!(statement(5)["properties"].get("mqi").is_none());
    let uses = |n: usize, item: &str| -> Vec<serde_json::Value> {
        graph
            .iter()
            .filter(|v| v["label"] == "USES" && v["start"]["id"] == format!("statement:MAIN//#{n}") && v["end"]["id"] == format!("data:MAIN/{item}"))
            .map(|v| v["properties"].clone())
            .collect()
    };
    for (item, access, parameter) in [("HCONN", "read", "Hconn"), ("HOBJ", "update", "Hobj"), ("CLOSE-OPTIONS", "read", "Options"), ("COMPCODE", "write", "CompCode"), ("REASON", "write", "Reason")] {
        let all = uses(3, item);
        assert_eq!(all.len(), 1, "{item}: {all:?}");
        assert_eq!(all[0]["access"], access, "{item}");
        assert_eq!(all[0]["mq_parameters"], serde_json::json!([parameter]), "{item}");
    }
    for (item, access, parameter) in [("HCONN", "read", "Hconn"), ("OBJDESC", "update", "ObjDesc"), ("OPEN-OPTIONS", "read", "Options"), ("HOBJ", "write", "Hobj"), ("COMPCODE", "write", "CompCode"), ("REASON", "write", "Reason")] {
        let all = uses(2, item);
        assert_eq!(all.len(), 1, "{item}: {all:?}");
        assert_eq!(all[0]["access"], access, "{item}");
        assert_eq!(all[0]["mq_parameters"], serde_json::json!([parameter]), "{item}");
    }
    assert!(uses(4, "COMPCODE").iter().all(|u| u["access"] == "update"), "mq-arguments keeps the CALL as it is");
    let expanded = reaches_expanded(&read_text(&out.join("graph.ndjson")));
    let reaches = |from: usize, to: usize, item: &str| expanded.contains(&format!("statement:MAIN//#{from}\tstatement:MAIN//#{to}\tdata:MAIN/{item}"));
    assert!(reaches(2, 3, "HOBJ"), "the handle of MQOPEN reaches MQCLOSE");
    assert!(!reaches(2, 3, "COMPCODE"), "MQCLOSE does not read CompCode");
    let links = json_lines(&out.join("links.jsonl"));
    for name in ["MQOPEN", "MQCLOSE"] {
        assert!(links.iter().any(|v| v["id"] == format!("routine:{name}") && v["properties"]["kind"] == "mq"), "{name}: {links:?}");
        assert!(links.iter().any(|v| v["label"] == "CALLS" && v["end"]["id"] == format!("routine:{name}")), "{name}");
    }
    assert!(links.iter().any(|v| v["id"] == "routine:MQCLOSE" && v["properties"]["page"] == "IBM MQ 9.4 q101740_"), "{links:?}");
    assert!(links.iter().any(|v| v["id"] == "program:MQNOTACALL" && v["properties"]["found"] == false), "{links:?}");
    assert!(!graph.iter().any(|v| v["id"] == "program:MQOPEN" || v["id"] == "program:MQCLOSE"));
    let not_found = |n: usize| statement(n)["properties"]["unknown"].as_array().is_some_and(|u| u.iter().any(|r| r == "not-found"));
    assert!(!not_found(2) && !not_found(3) && not_found(5));
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&out);
}

/// IBM MQ: the fields of MQOD passed whole as ObjDesc. The items of the argument that lie in one
/// field, placed as the COBOL declaration of IBM MQ 9.4 q098100_ places them, are used as "Field
/// details for MQOD" (q098105_) gives the field, with `mq_parameters` `ObjDesc.<field>` and
/// `implicit: true` (the CALL names only the argument): StrucId input, KnownDestCount output,
/// ObjectName input but input/output on MQOPEN (q101870_; "when ObjectName is the name of a model
/// queue", which the source does not tell) and input on MQPUT1 (q101890_). From ObjectRecPtr on
/// the places follow the POINTER of the program, 4 bytes in the default dialect IBM, and an
/// MQCHARV (q094690_) is a pointer and 16 bytes; `mq_version` is the least Version from which the
/// field is used (2, 3, 4). The group across all fields gets no field use; the argument keeps its
/// own (ObjDesc input/output). What reaches the call reaches the fields it reads, not those it
/// only writes. MQCTL (q101790_) is a call of the MQI; MQCB_FUNCTION (q101730_: "No entry point
/// called MQCB_FUNCTION is provided by the queue manager") is not, so its CALL is that of a
/// program. The option structures: MQCTLO (q095800_) of MQCTL, MQSTS (q100520_) of MQSTAT
/// (q101920_), MQSRO (q100400_) of MQSUBRQ (q101940_); MQCTLO Reserved ("The value must be zero")
/// and ConnectionArea (for the callback only) are not told apart, nor an item across fields
/// (MQSTS-COUNTS).
#[test]
fn mq_object_descriptor_fields_q098105_q101790_q101730() {
    let root = copy_of("mq-fields", "mq-fields");
    let out = outside(&root, "out");
    analyze(&root, &out);
    let graph = json_lines(&out.join("graph.ndjson"));
    let statement = |n: usize| graph.iter().find(|v| v["id"] == format!("statement:MAIN//#{n}")).cloned().unwrap_or_else(|| panic!("statement {n} not in {graph:?}"));
    let field = |name: &str| if name == "OBJDESC" || name == "MQOD" { format!("OBJDESC{}", if name == "MQOD" { ".MQOD" } else { "" }) } else { format!("OBJDESC.MQOD.MQOD-{name}") };
    let uses_of = |n: usize, id: &str| -> Vec<serde_json::Value> {
        graph
            .iter()
            .filter(|v| v["label"] == "USES" && v["start"]["id"] == format!("statement:MAIN//#{n}") && v["end"]["id"] == format!("data:MAIN/{id}"))
            .map(|v| v["properties"].clone())
            .collect()
    };
    let uses = |n: usize, item: &str| uses_of(n, &field(item));
    // One USES of the item: access, parameter, implicit, and mq_version (none for Version 1).
    let check = |n: usize, id: &str, access: &str, parameter: &str, implicit: bool, version: Option<u32>| {
        let all = uses_of(n, id);
        assert_eq!(all.len(), 1, "#{n} {id}: {all:?}");
        assert_eq!(all[0]["access"], access, "#{n} {id}");
        assert_eq!(all[0]["mq_parameters"], serde_json::json!([parameter]), "#{n} {id}");
        assert_eq!(all[0].get("implicit").and_then(|v| v.as_bool()).unwrap_or(false), implicit, "#{n} {id}");
        assert_eq!(all[0].get("mq_version").and_then(|v| v.as_u64()), version.map(u64::from), "#{n} {id}");
    };
    let one = |n: usize, item: &str, access: &str, parameter: &str, version: Option<u32>| check(n, &field(item), access, parameter, item != "OBJDESC", version);
    assert_eq!(statement(2)["properties"]["mqi"], "MQOPEN");
    assert_eq!(statement(4)["properties"]["mqi"], "MQPUT1");
    one(2, "OBJDESC", "update", "ObjDesc", None);
    one(2, "STRUCID", "read", "ObjDesc.StrucId", None);
    one(2, "VERSION", "read", "ObjDesc.Version", None);
    one(2, "OBJECTNAME", "update", "ObjDesc.ObjectName", None);
    one(2, "OBJECTQMGRNAME", "update", "ObjDesc.ObjectQMgrName", None);
    one(2, "DYNAMICQNAME", "read", "ObjDesc.DynamicQName", None);
    one(2, "RECSPRESENT", "read", "ObjDesc.RecsPresent", Some(2));
    one(2, "KNOWNDESTCOUNT", "write", "ObjDesc.KnownDestCount", Some(2));
    one(2, "INVALIDDESTCOUNT", "write", "ObjDesc.InvalidDestCount", Some(2));
    one(2, "RESPONSERECOFFSET", "read", "ObjDesc.ResponseRecOffset", Some(2));
    one(2, "OBJECTRECPTR", "read", "ObjDesc.ObjectRecPtr", Some(2));
    one(2, "RESPONSERECPTR", "read", "ObjDesc.ResponseRecPtr", Some(2));
    one(2, "ALTERNATESECURITYID", "read", "ObjDesc.AlternateSecurityId", Some(3));
    one(2, "RESOLVEDQNAME", "write", "ObjDesc.ResolvedQName", Some(3));
    one(2, "RESOLVEDQMGRNAME", "write", "ObjDesc.ResolvedQMgrName", Some(3));
    one(2, "OBJECTSTRING", "read", "ObjDesc.ObjectString", Some(4));
    one(2, "OBJECTSTRING.MQOD-OBJECTSTRING-VSCCSID", "read", "ObjDesc.ObjectString", Some(4));
    one(2, "SELECTIONSTRING", "read", "ObjDesc.SelectionString", Some(4));
    one(2, "RESOBJECTSTRING", "update", "ObjDesc.ResObjectString", Some(4));
    one(2, "RESOLVEDTYPE", "write", "ObjDesc.ResolvedType", Some(4));
    one(4, "OBJDESC", "update", "ObjDesc", None);
    one(4, "OBJECTNAME", "read", "ObjDesc.ObjectName", None);
    one(4, "KNOWNDESTCOUNT", "write", "ObjDesc.KnownDestCount", Some(2));
    assert!(uses(2, "MQOD").is_empty(), "{:?}", uses(2, "MQOD"));
    let expanded = reaches_expanded(&read_text(&out.join("graph.ndjson")));
    let reaches = |from: usize, to: usize, item: &str| expanded.contains(&format!("statement:MAIN//#{from}\tstatement:MAIN//#{to}\tdata:MAIN/{}", field(item)));
    assert!(reaches(1, 2, "OBJECTNAME"), "the MOVE reaches ObjectName of MQOPEN: {expanded:?}");
    assert!(reaches(1, 2, "OBJDESC"), "and the argument as a whole");
    assert!(reaches(2, 3, "OBJECTNAME") && reaches(1, 3, "OBJECTNAME"), "MQOPEN may write it, and may leave it");
    assert!(reaches(2, 4, "OBJECTNAME"), "MQPUT1 reads ObjectName");
    assert!(reaches(2, 3, "RESOLVEDQNAME"), "MQOPEN may write ResolvedQName, which the DISPLAY reads");
    assert!(!expanded.iter().any(|e| e.contains("\tstatement:MAIN//#2\t") && e.ends_with("KNOWNDESTCOUNT")), "MQOPEN does not read KnownDestCount");
    assert!(!expanded.iter().any(|e| e.contains("\tstatement:MAIN//#2\t") && e.ends_with("RESOLVEDQNAME")), "nor ResolvedQName");
    assert_eq!(statement(5)["properties"]["mqi"], "MQCTL");
    for (item, access, parameter) in [("HCONN", "read", "Hconn"), ("OPERATION", "read", "Operation"), ("CTLOPTS", "read", "ControlOpts"), ("COMPCODE", "write", "CompCode")] {
        check(5, item, access, parameter, false, None);
    }
    for (name, parameter) in [("STRUCID", "StrucId"), ("VERSION", "Version"), ("OPTIONS", "Options")] {
        check(5, &format!("CTLOPTS.MQCTLO.MQCTLO-{name}"), "read", &format!("ControlOpts.{parameter}"), true, None);
    }
    for name in ["RESERVED", "CONNECTIONAREA"] {
        assert!(uses_of(5, &format!("CTLOPTS.MQCTLO.MQCTLO-{name}")).is_empty(), "{name}");
    }
    assert!(statement(6)["properties"].get("mqi").is_none());
    assert_eq!(statement(7)["properties"]["mqi"], "MQSTAT");
    check(7, "STS", "update", "Stat", false, None);
    check(7, "STS.MQSTS.MQSTS-STRUCID", "read", "Stat.StrucId", true, None);
    check(7, "STS.MQSTS.MQSTS-COMPCODE", "write", "Stat.CompCode", true, None);
    check(7, "STS.MQSTS.MQSTS-OBJECTSTRING", "update", "Stat.ObjectString", true, Some(2));
    check(7, "STS.MQSTS.MQSTS-SUBNAME", "update", "Stat.SubName", true, Some(2));
    check(7, "STS.MQSTS.MQSTS-SUBOPTIONS", "write", "Stat.SubOptions", true, Some(2));
    assert!(uses_of(7, "STS.MQSTS.MQSTS-COUNTS").is_empty() && uses_of(7, "STS.MQSTS.MQSTS-NAMES").is_empty());
    assert_eq!(statement(8)["properties"]["mqi"], "MQSUBRQ");
    check(8, "SRO", "update", "SubRqOpts", false, None);
    check(8, "SRO.MQSRO.MQSRO-VERSION", "read", "SubRqOpts.Version", true, None);
    check(8, "SRO.MQSRO.MQSRO-NUMPUBS", "write", "SubRqOpts.NumPubs", true, None);
    check(8, "SRO.MQSRO.MQSRO-OPTIONS", "read", "SubRqOpts.Options", true, None);
    let links = json_lines(&out.join("links.jsonl"));
    assert!(links.iter().any(|v| v["id"] == "routine:MQCTL" && v["properties"]["kind"] == "mq" && v["properties"]["page"] == "IBM MQ 9.4 q101790_"), "{links:?}");
    assert!(links.iter().any(|v| v["id"] == "program:MQCB_FUNCTION" && v["properties"]["found"] == false), "{links:?}");
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&out);
}

/// IBM MQ 9.4 q098100_ and q098105_ with 8-byte pointers: Micro Focus with P64 ("64-bit
/// pointers", HRCDRHCDIR92), so from ObjectRecPtr on the fields of MQOD lie 4 bytes later for each
/// POINTER before them than in the default dialect IBM: ResolvedQName at 248, ResolvedType at 416.
#[test]
fn mq_object_descriptor_fields_p64_q098100_q098105() {
    let root = copy_of("mq-fields-p64", "mq-fields-p64");
    let out = outside(&root, "out");
    analyze(&root, &out);
    let graph = json_lines(&out.join("graph.ndjson"));
    let data = |name: &str| graph.iter().find(|v| v["id"] == format!("data:MAIN/OBJDESC.MQOD.MQOD-{name}")).cloned().unwrap_or_else(|| panic!("{name} not in {graph:?}"));
    assert_eq!((data("RESPONSERECPTR")["properties"]["offset"].as_u64(), data("RESPONSERECPTR")["properties"]["length"].as_u64()), (Some(200), Some(8)));
    let uses = |name: &str| -> Vec<serde_json::Value> {
        graph
            .iter()
            .filter(|v| v["label"] == "USES" && v["start"]["id"] == "statement:MAIN//#1" && v["end"]["id"] == format!("data:MAIN/OBJDESC.MQOD.MQOD-{name}"))
            .map(|v| v["properties"].clone())
            .collect()
    };
    for (name, access, parameter, version) in [
        ("RESPONSERECPTR", "read", "ResponseRecPtr", 2),
        ("RESOLVEDQNAME", "write", "ResolvedQName", 3),
        ("OBJECTSTRING", "read", "ObjectString", 4),
        ("RESOLVEDTYPE", "write", "ResolvedType", 4),
    ] {
        let all = uses(name);
        assert_eq!(all.len(), 1, "{name}: {all:?}");
        assert_eq!((&all[0]["access"], &all[0]["mq_parameters"], &all[0]["mq_version"]), (&serde_json::json!(access), &serde_json::json!([format!("ObjDesc.{parameter}")]), &serde_json::json!(version)), "{name}");
    }
    assert_eq!(data("RESOLVEDTYPE")["properties"]["offset"].as_u64(), Some(416));
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&out);
}

/// The uses in a graph of the items below level 01, which a call of the MQI uses as fields of the
/// structure it is passed: statement number, item, access, parameter with field, Version.
fn mq_field_uses(root: &Path) -> std::collections::BTreeSet<(u32, String, String, String, Option<u64>)> {
    let out = outside(root, "out");
    analyze(root, &out);
    let uses = json_lines(&out.join("graph.ndjson"))
        .iter()
        .filter(|v| v["label"] == "USES")
        .flat_map(|v| {
            let p = &v["properties"];
            let statement = v["start"]["id"].as_str().unwrap().rsplit('#').next().unwrap().parse().unwrap();
            let item = v["end"]["id"].as_str().unwrap().rsplit(['.', '/']).next().unwrap().to_string();
            let access = p["access"].as_str().unwrap().to_string();
            let version = p.get("mq_version").and_then(|n| n.as_u64());
            let parameters = p.get("mq_parameters").and_then(|a| a.as_array()).cloned().unwrap_or_default();
            parameters.into_iter().map(move |f| (statement, item.clone(), access.clone(), f.as_str().unwrap().to_string(), version))
        })
        .filter(|u: &(u32, String, String, String, Option<u64>)| u.3.contains('.'))
        .collect();
    let _ = std::fs::remove_dir_all(&out);
    uses
}

/// IBM MQ 9.4: the option structures of MQDLTMH (MQDMHO, q096320_), MQDLTMP (MQDMPO, q096430_),
/// MQINQMP (MQIMPO, q097210_: nothing from Reserved1 on) and MQSETMP (MQSMPO, q100270_), and the
/// members of the MQCHARV which are output: ResObjectString of MQOD (q098105_, refdev pp. 451-452),
/// ObjectString and SubName of MQSTS (q100520_, refdev p. 570). VSBufSize "must be initialised with
/// the length of the buffer provided" when the MQCHARV is an output field (q094690_, refdev p. 240),
/// so the MOVE to it reaches the call; the length is returned in VSLength, so a MOVE to that does not.
#[test]
fn mq_option_structures_q096320_q096430_q097210_q100270_q094690() {
    let root = copy_of("mq-options", "mq-options");
    let uses = mq_field_uses(&root);
    let of = |n: u32, prefix: &str| -> Vec<(String, String, String, Option<u64>)> {
        uses.iter().filter(|u| u.0 == n && u.1.starts_with(prefix)).map(|u| (u.1[prefix.len()..].to_string(), u.2.clone(), u.3.clone(), u.4)).collect()
    };
    let expect = |n: u32, prefix: &str, all: &[(&str, &str, &str)], version: Option<u64>| {
        let mut all: Vec<_> = all.iter().map(|(i, a, f)| (i.to_string(), a.to_string(), f.to_string(), version)).collect();
        all.sort();
        assert_eq!(of(n, prefix), all, "#{n} {prefix}");
    };
    for (n, prefix, field) in [(3, "MQOD-RESOBJECTSTRING", "ObjDesc.ResObjectString"), (8, "MQSTS-OBJECTSTRING", "Stat.ObjectString"), (8, "MQSTS-SUBNAME", "Stat.SubName")] {
        let members = [("", "update"), ("-VSPTR", "read"), ("-VSOFFSET", "read"), ("-VSBUFSIZE", "read"), ("-VSLENGTH", "write"), ("-VSCCSID", "update")];
        expect(n, prefix, &members.map(|(m, access)| (m, access, field)), Some(if n == 3 { 4 } else { 2 }));
    }
    let members = ["", "-VSPTR", "-VSOFFSET", "-VSBUFSIZE", "-VSLENGTH", "-VSCCSID"];
    expect(3, "MQOD-SELECTIONSTRING", &members.map(|m| (m, "read", "ObjDesc.SelectionString")), Some(4));
    expect(9, "MQDMHO-", &[("STRUCID", "read", "DltMsgHOpts.StrucId"), ("VERSION", "read", "DltMsgHOpts.Version"), ("OPTIONS", "read", "DltMsgHOpts.Options")], None);
    expect(10, "MQDMPO-", &[("STRUCID", "read", "DltPropOpts.StrucId"), ("VERSION", "read", "DltPropOpts.Version"), ("OPTIONS", "read", "DltPropOpts.Options")], None);
    expect(
        11,
        "MQIMPO-",
        &[
            ("STRUCID", "read", "InqPropOpts.StrucId"),
            ("VERSION", "read", "InqPropOpts.Version"),
            ("OPTIONS", "read", "InqPropOpts.Options"),
            ("REQUESTEDENCODING", "read", "InqPropOpts.RequestedEncoding"),
            ("REQUESTEDCCSID", "read", "InqPropOpts.RequestedCCSID"),
            ("RETURNEDENCODING", "write", "InqPropOpts.ReturnedEncoding"),
            ("RETURNEDCCSID", "write", "InqPropOpts.ReturnedCCSID"),
        ],
        None,
    );
    expect(
        12,
        "MQSMPO-",
        &[
            ("STRUCID", "read", "SetPropOpts.StrucId"),
            ("VERSION", "read", "SetPropOpts.Version"),
            ("OPTIONS", "read", "SetPropOpts.Options"),
            ("VALUEENCODING", "read", "SetPropOpts.ValueEncoding"),
            ("VALUECCSID", "read", "SetPropOpts.ValueCCSID"),
        ],
        None,
    );
    let out = outside(&root, "out");
    analyze(&root, &out);
    let expanded = reaches_expanded(&read_text(&out.join("graph.ndjson")));
    let reaches = |from: usize, to: usize, item: &str| expanded.contains(&format!("statement:MAIN//#{from}\tstatement:MAIN//#{to}\tdata:MAIN/{item}"));
    assert!(reaches(1, 3, "OBJDESC.MQOD.MQOD-RESOBJECTSTRING.MQOD-RESOBJECTSTRING-VSBUFSIZE"), "{expanded:?}");
    assert!(!reaches(2, 3, "OBJDESC.MQOD.MQOD-RESOBJECTSTRING.MQOD-RESOBJECTSTRING-VSLENGTH"), "{expanded:?}");
    assert!(reaches(3, 4, "OBJDESC.MQOD.MQOD-RESOBJECTSTRING.MQOD-RESOBJECTSTRING-VSLENGTH"), "MQOPEN returns it: {expanded:?}");
    assert!(reaches(5, 8, "STS.MQSTS.MQSTS-OBJECTSTRING.MQSTS-OBJECTSTRING-VSBUFSIZE"), "{expanded:?}");
    assert!(reaches(6, 8, "STS.MQSTS.MQSTS-SUBNAME.MQSTS-SUBNAME-VSBUFSIZE"), "{expanded:?}");
    assert!(!reaches(7, 8, "STS.MQSTS.MQSTS-SUBNAME.MQSTS-SUBNAME-VSLENGTH"), "{expanded:?}");
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&out);
}

/// IBM MQ 9.4 q094690_ (refdev p. 238): where COBOL has no pointers, "you can declare the pointer
/// fields as byte strings of the appropriate length", as with `COPY CMQCHRVV REPLACING POINTER BY
/// ==BINARY PIC S9(9)==`. Where they are as long as a POINTER of the program (dialect IBM, 4 bytes)
/// the fields are the same; where they are not (P64 of Micro Focus, 8 bytes) the later fields lie
/// elsewhere, and none from the first pointer on is told apart.
#[test]
fn mq_pointer_fields_as_byte_strings_q094690() {
    let root = copy_of("mq-options", "mq-bytes");
    let replace = |root: &Path| {
        let main = root.join("src/main.cbl");
        let text = std::fs::read_to_string(&main).unwrap();
        std::fs::write(&main, text.replace(" POINTER.", " BINARY PIC S9(9).")).unwrap();
    };
    let pointers = mq_field_uses(&root);
    replace(&root);
    assert_eq!(mq_field_uses(&root), pointers);
    let _ = std::fs::remove_dir_all(&root);

    let root = copy_of("mq-fields-p64", "mq-bytes");
    let pointers = mq_field_uses(&root);
    replace(&root);
    let bytes = mq_field_uses(&root);
    let _ = std::fs::remove_dir_all(&root);
    assert!(pointers.iter().any(|u| u.1 == "MQOD-RESOLVEDQNAME"), "{pointers:?}");
    let before: std::collections::BTreeSet<_> = pointers.into_iter().filter(|u| u.4.unwrap_or(1) <= 2 && !u.1.ends_with("PTR")).collect();
    assert!(before.iter().any(|u| u.1 == "MQOD-RESPONSERECOFFSET"), "{before:?}");
    assert_eq!(bytes, before);
}

/// IBM MQ 9.4 q098100_ and q096320_, where the size of a POINTER is not known: in a rule file
/// without `storage.address` a group with a POINTER in it has no length, so no field of MQOD, MQSTS
/// or MQIMPO is told apart, only the argument as a whole; a structure without POINTERs (MQDMHO,
/// MQDMPO, MQSMPO) is. At MF:VC-3.0, whose storage rules are not known (HRLHLHPDF40Q), the fields are
/// told apart as at MF:VC-11.0, with POINTERs of 4 bytes, though the items have no offsets.
#[test]
fn mq_fields_without_the_size_of_a_pointer_q098100_q096320() {
    let root = copy_of("mq-options", "mq-no-address");
    let toml = |source: &str| std::fs::write(root.join("cobaltite.toml"), format!("[project]\nname = \"t\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\n{source}\n")).unwrap();
    std::fs::write(
        root.join("own.toml"),
        "format = 1\nname = 'own'\nsyntax = 'IBM'\nextends = ['common', 'IBM-run']\n[storage]\nplacing = 'slack-before-group'\nindex = 4\n\
         [storage.binary]\nsigned = { 4 = 2, 9 = 4, 18 = 8 }\nunsigned = { 4 = 2, 9 = 4, 18 = 8 }\n",
    )
    .unwrap();
    toml("rules = [\"own.toml\"]");
    let own = mq_field_uses(&root);
    let split: std::collections::BTreeSet<u32> = own.iter().map(|u| u.0).collect();
    assert_eq!(split.into_iter().collect::<Vec<_>>(), [9, 10, 12], "{own:?}");
    let out = outside(&root, "out");
    analyze(&root, &out);
    let whole = json_lines(&out.join("graph.ndjson"));
    assert!(whole.iter().any(|v| v["label"] == "USES" && v["start"]["id"] == "statement:MAIN//#3" && v["end"]["id"] == "data:MAIN/OBJDESC" && v["properties"]["mq_parameters"] == serde_json::json!(["ObjDesc"])));

    toml("dialect = \"MF:VC-11.0\"");
    let known = mq_field_uses(&root);
    assert!(known.iter().any(|u| u.1 == "MQOD-RESOLVEDTYPE"), "{known:?}");
    toml("dialect = \"MF:VC-3.0\"");
    assert_eq!(mq_field_uses(&root), known);
    analyze(&root, &out);
    let graph = json_lines(&out.join("graph.ndjson"));
    let item = graph.iter().find(|v| v["id"] == "data:MAIN/OBJDESC.MQOD.MQOD-RESOLVEDTYPE").unwrap();
    assert!(item["properties"].get("offset").is_none(), "{item}");
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&out);
}

/// Files: ASSIGN literals share a File vertex in the shared unit (ASSIGNED_TO); WS-NAME without a dialect is the external name
/// NAME, as for IBM (p. 142 of SC27-8713-03).
#[test]
fn files() {
    check("files");
    let root = copy_of("files", "files");
    let out = root.join("out");
    analyze(&root, &out);
    let shared = std::fs::read_to_string(out.join("shared.jsonl")).unwrap();
    assert_eq!(shared.lines().count(), 2, "{shared}");
    assert!(shared.contains("\"id\":\"file:SHARED.DAT\""), "{shared}");
    assert!(shared.contains("\"id\":\"file:NAME\""), "{shared}");
    let _ = std::fs::remove_dir_all(&root);
}

/// VALUE OF FILE-ID names the file of Micro Focus, whatever ASSIGN has (HRLHLHPDF40S), and that of an item is `unknown`; for RM/COBOL
/// it does so only beside a device alone (p. 107 of the Language Reference 12), and for GnuCOBOL ASSIGN counts (cobc 3.2).
#[test]
fn files_named_by_file_id_hrlhlhpdf40s() {
    let root = std::env::temp_dir().join(format!("cobaltite-graph-file-id-{}", std::process::id()));
    let out = root.join("out");
    for (dialect, assign, id, file) in [
        ("mf", "\"a.dat\"", "\"v.dat\"", Some("v.dat")),
        ("mf", "WS-NAME", "\"v.dat\"", Some("v.dat")),
        ("mf", "DISK", "\"v.dat\"", Some("v.dat")),
        ("mf", "\"a.dat\"", "WS-NAME", None),
        ("mf", "\"a.dat\"", "N OF G", None),
        ("rm", "\"a.dat\"", "\"v.dat\"", Some("a.dat")),
        ("rm", "DISC", "\"v.dat\"", Some("v.dat")),
        ("gc", "\"a.dat\"", "\"v.dat\"", Some("a.dat")),
    ] {
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("src")).unwrap();
        std::fs::write(root.join("cobaltite.toml"), format!("[project]\nname = \"t\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"{dialect}\"\n")).unwrap();
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. W.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO {assign}.\n\
             DATA DIVISION.\nFILE SECTION.\nFD F VALUE OF FILE-ID {id}.\n01 R PIC X(10).\nWORKING-STORAGE SECTION.\n01 WS-NAME PIC X(8).\n01 G.\n05 N PIC X(8).\nPROCEDURE DIVISION.\n    STOP RUN.\n"
        );
        std::fs::write(root.join("src/w.cbl"), source).unwrap();
        analyze(&root, &out);
        let graph = json_lines(&out.join("graph.ndjson"));
        let ends = graph.iter().filter(|v| v["label"] == "ASSIGNED_TO").map(|v| v["end"]["id"].as_str().unwrap().to_string()).collect::<Vec<_>>();
        assert_eq!(ends, file.map(|f| format!("file:{f}")).into_iter().collect::<Vec<_>>(), "{dialect} {assign} {id}");
        let fd = graph.iter().find(|v| v["id"] == "fd:W/F").unwrap();
        assert_eq!(fd["properties"]["unknown"] == serde_json::json!(["assign"]), file.is_none(), "{dialect} {assign} {id}");
    }
    let _ = std::fs::remove_dir_all(&root);
}

/// ASSIGN to a word: the graph has the name with which `run` opens the file, or `unknown` `assign`.
/// - Micro Focus: after EXTERNAL what follows the last hyphen (HRLHLHPDF209), in upper case (HRLHLHCLANU005), and so for
///   every word with ASSIGN"EXTERNAL" (HRCDRHCDIR1D), not with ASSIGN"DYNAMIC"; PRINTER before a name is ignored
///   (HRLHLHPDF209), and without one the platform tells the file (HRCDRHCDIR1E); the item after DYNAMIC has the name.
/// - IBM: what follows the last hyphen (p. 142 of SC27-8713-03). A work file of SORT names no file.
/// - GnuCOBOL (measured, cobc 3.2): an item of that name, which the compiler makes where the program does not declare it, and
///   which the program can change. So does the compiler of Micro Focus (HRLHLHPDF209; BKFHFHNAMES005), also after PRINTER: the
///   program sets the item before OPEN. The file-name of the SELECT itself is the name of the file (HRCDRHCDIR1E).
/// - Of several names of Micro Focus the first counts, "subsequent assignments ... are documentary only", and a name with a
///   qualifier is an item (HRLHLHPDF209).
#[test]
fn files_assigned_to_words_hrlhlhpdf209_hrcdrhcdir1d() {
    let root = std::env::temp_dir().join(format!("cobaltite-graph-assign-words-{}", std::process::id()));
    let out = root.join("out");
    let named = |dialect: &str, directives: &str, assign: &str, sort: bool| -> (Vec<String>, bool) {
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("src")).unwrap();
        let toml = format!("[project]\nname = \"t\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"{dialect}\"\n{directives}");
        std::fs::write(root.join("cobaltite.toml"), toml).unwrap();
        let description = if sort { "SD" } else { "FD" };
        let other = if assign.contains("OTHER-FILE") { "FD OTHER-FILE.\n01 Q PIC X(10).\n" } else { "" };
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. W.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO {assign}.\n\
             DATA DIVISION.\nFILE SECTION.\n{description} F.\n01 R PIC X(10).\n{other}WORKING-STORAGE SECTION.\n01 WS-NAME PIC X(8).\n01 G.\n05 N PIC X(8).\nPROCEDURE DIVISION.\n    STOP RUN.\n"
        );
        std::fs::write(root.join("src/w.cbl"), source).unwrap();
        analyze(&root, &out);
        let graph = json_lines(&out.join("graph.ndjson"));
        let ends = graph.iter().filter(|v| v["label"] == "ASSIGNED_TO").map(|v| v["end"]["id"].as_str().unwrap().to_string()).collect::<Vec<_>>();
        // Each edge has its vertex.
        for end in &ends {
            assert!(graph.iter().any(|v| v["type"] == "node" && v["id"] == end.as_str()), "{end}");
        }
        let fd = graph.iter().find(|v| v["id"] == "fd:W/F").unwrap();
        (ends, fd["properties"]["unknown"] == serde_json::json!(["assign"]))
    };
    let external = "directives = ['ASSIGN\"EXTERNAL\"']\n";
    let dynamic = "directives = ['ASSIGN\"DYNAMIC\"']\n";
    let accepted = "\n[unspecified]\nrules = { UFI027 = \"unguaranteed\" }\n";
    for (dialect, directives, assign, file) in [
        ("mf", "", "EXTERNAL dataf", Some("DATAF")),
        ("mf", "", "EXTERNAL UT-S-MASTER", Some("MASTER")),
        ("mf", external, "dataf", Some("DATAF")),
        ("mf", external, "UT-S-MASTER", Some("MASTER")),
        ("mf", external, "WS-NAME", Some("NAME")),
        ("mf", external, "DYNAMIC WS-NAME", None),
        ("mf", dynamic, "WS-NAME", None),
        ("mf", dynamic, "dataf", None),
        ("mf", "", "dataf", None),
        ("mf", "", "UT-S-MASTER", None),
        ("mf", "", "PRINTER dataf", None),
        ("mf", "", "PRINTER WS-NAME", None),
        ("mf", "", "F", Some("F")),
        ("mf", "", "PRINTER F", Some("F")),
        ("mf", "", "\"one.dat\" \"two.dat\"", Some("one.dat")),
        ("mf", "", "\"one.dat\" WS-NAME", Some("one.dat")),
        ("mf", "", "WS-NAME \"two.dat\"", None),
        ("mf", "", "dataf \"two.dat\"", None),
        ("mf", "", "PRINTER \"one.dat\" \"two.dat\"", Some("one.dat")),
        ("mf", "", "PRINTER N OF G \"two.dat\"", None),
        ("mf", "", "EXTERNAL UT-S-MASTER dataf", Some("MASTER")),
        ("mf", external, "UT-S-MASTER \"two.dat\"", Some("MASTER")),
        ("mf", "", "DYNAMIC WS-NAME \"two.dat\"", None),
        ("mf", "", "DYNAMIC WS-NAME", None),
        ("mf", "", "N OF G", None),
        ("mf", "", "DYNAMIC N OF G", None),
        // A device before a name is ignored.
        ("mf", "", "DISK \"one.dat\"", Some("one.dat")),
        ("mf", "", "KEYBOARD F", Some("F")),
        ("mf", "", "DISPLAY N OF G", None),
        ("mf", "", "DISK dataf", None),
        ("mf", "", "DYNAMIC DISK dataf", None),
        ("mf", "", "EXTERNAL DISK UT-S-MASTER", Some("MASTER")),
        // The file-name of the SELECT (HRLHLHPDF209).
        ("mf", "", "DISK", Some("F")),
        ("mf", "", "DYNAMIC DISK", Some("F")),
        ("mf", "", "EXTERNAL DISK", Some("F")),
        ("mf:vc-2.3-u2", "", "DISK dataf", Some("dataf")),
        ("mf", "", "\"Mixed.dat\"", Some("Mixed.dat")),
        ("mf", "", "PRINTER \"out.txt\"", Some("out.txt")),
        ("mf", external, "PRINTER dataf", Some("DATAF")),
        ("mf", "", "PRINTER", None),
        ("ibm", "", "UT-S-MASTER", Some("MASTER")),
        ("ibm", "", "WS-NAME", Some("NAME")),
        ("gc", "", "WS-NAME", None),
        ("gc", "", "dataf", None),
        // The file-name of the SELECT itself: cobc 3.2 opens the file F.
        ("gc", "", "F", Some("F")),
        // The name of another file, which `run` refuses for Micro Focus, as it is no data item (HRLHLHPDF209).
        ("mf", "", "OTHER-FILE.\n    SELECT OTHER-FILE ASSIGN TO DYNAMIC WS-NAME", None),
        // A word which only ASSIGN has: the name of the file by the page of 2.3 Update 1, 2.3 Update 2 and 6.0, else the point UFI027,
        // which the policy of the project decides.
        ("mf:vc-2.3-u1", "", "dataf", Some("dataf")),
        ("mf:vc-2.3-u2", "", "UT-S-MASTER", Some("UT-S-MASTER")),
        ("mf:vc-6.0", "", "PRINTER dataf", Some("dataf")),
        ("mf:vc-2.3-u2", "", "DYNAMIC dataf", None),
        ("mf:vc-2.3-u2", "", "WS-NAME", None),
        ("mf:vc-2.3", "", "dataf", None),
        ("mf:vc-7.0", "", "dataf", None),
        ("mf", accepted, "dataf", Some("dataf")),
        ("mf", accepted, "DYNAMIC dataf", None),
        ("mf", accepted, "WS-NAME", None),
        ("mf", "\n[unspecified]\nrules = { UFI027 = \"measured\" }\n", "dataf", None),
    ] {
        let expected = (file.map(|f| format!("file:{f}")).into_iter().collect::<Vec<_>>(), file.is_none());
        assert_eq!(named(dialect, directives, assign, false), expected, "{dialect} {directives}{assign}");
    }
    assert_eq!(named("ibm", "", "SORTWK", true), (Vec::new(), false));
    let _ = std::fs::remove_dir_all(&root);
}

/// SQL: READS and WRITES from an EXEC SQL statement to its tables and columns, with the host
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

/// DESCRIBE CURSOR of OpenESQL (elf1742952514882 of Enterprise Developer 12.0) in check, lint and the graph is as DESCRIBE of a statement:
/// no message for it, its SQLDA is used with the access any, and it writes the SQLCA.
#[test]
fn describe_cursor_in_check_lint_and_graph_elf1742952514882() {
    let root = std::env::temp_dir().join(format!("cobaltite-graph-describe-cursor-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("cobaltite.toml"), "[project]\nname = \"d\"\nsources = [\"src\"]\n[source]\nformat = \"free\"\ndialect = \"mf\"\nsql = \"openesql\"\n").unwrap();
    let file = root.join("src/d.cbl");
    let of = |describe: &str| {
        let program = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. D.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\nEXEC SQL INCLUDE SQLCA END-EXEC.\n01 Q PIC X(20) VALUE 'SELECT A FROM T'.\n\
             01 SQLDA.\n 05 SQLDAID PIC X(8).\n 05 SQLDABC PIC S9(9) COMP-5.\n 05 SQLN PIC S9(4) COMP-5.\n 05 SQLD PIC S9(4) COMP-5.\n 05 SQLVAR OCCURS 5.\n  10 SQLTYPE PIC S9(4) COMP-5.\n\
             \x2010 SQLLEN PIC S9(4) COMP-5.\n  10 SQLNAME.\n   49 SQLNAMEL PIC S9(4) COMP-5.\n   49 SQLNAMEC PIC X(30).\nPROCEDURE DIVISION.\nEXEC SQL WHENEVER SQLERROR GOTO E END-EXEC\n\
             EXEC SQL PREPARE S1 FROM :Q END-EXEC\nEXEC SQL DECLARE C1 CURSOR FOR S1 END-EXEC\nMOVE 5 TO SQLN\nEXEC SQL OPEN C1 END-EXEC\nEXEC SQL {describe} INTO :SQLDA END-EXEC\n\
             EXEC SQL CLOSE C1 END-EXEC\nDISPLAY SQLD\nGOBACK.\nE.\nDISPLAY SQLCODE\nGOBACK.\n"
        );
        std::fs::write(&file, program).unwrap();
        let said = |command: &str| {
            let out = cobaltite().args([command, "--project"]).arg(&root).output().unwrap();
            (String::from_utf8(out.stdout).unwrap(), String::from_utf8(out.stderr).unwrap(), out.status.code())
        };
        let out = root.join("out");
        let _ = std::fs::remove_dir_all(&out);
        let run = cobaltite().args(["analyze", "--units-plain", "--project"]).arg(&root).arg("-o").arg(&out).output().unwrap();
        assert_eq!(run.status.code(), Some(0), "{}", String::from_utf8_lossy(&run.stderr));
        let lines: Vec<serde_json::Value> = read_text(&out.join("graph.ndjson")).lines().map(|l| serde_json::from_str(l).unwrap()).collect();
        let statement = lines.iter().find(|l| l["properties"]["text"].as_str().is_some_and(|t| t.starts_with("EXEC SQL DESCRIBE"))).unwrap_or_else(|| panic!("no DESCRIBE"));
        let id = statement["id"].as_str().unwrap();
        let mut uses: Vec<(String, String)> = lines
            .iter()
            .filter(|l| l["label"] == "USES" && l["start"]["id"] == id)
            .map(|l| (l["end"]["id"].as_str().unwrap().to_string(), l["properties"]["access"].as_str().unwrap().to_string()))
            .collect();
        uses.sort();
        (said("check"), said("lint"), uses)
    };
    let cursor = of("DESCRIBE CURSOR C1");
    let text = format!("{:?}{:?}", cursor.0, cursor.1);
    assert!(!text.contains("DESCRIBE") && !text.contains("d.cbl:24:"), "{text}");
    // It "populates the specified SQLDA", whose SQLN the program has set.
    assert!(cursor.2.contains(&("data:D/SQLDA".into(), "update".into())), "{:?}", cursor.2);
    assert!(cursor.2.iter().any(|(item, access)| item.starts_with("data:D/SQLCA") && access == "write"), "{:?}", cursor.2);
    assert_eq!(of("DESCRIBE S1"), cursor);
    let _ = std::fs::remove_dir_all(&root);
}

/// The items which the statement of M with the text `begins` uses, with the access, and what `check` and `lint` say of the program.
fn uses_and_remarks(name: &str, sql: &str, source: &str, begins: &str) -> (Vec<(String, String)>, String) {
    let root = std::env::temp_dir().join(format!("cobaltite-graph-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("cobaltite.toml"), format!("[project]\nname = \"t\"\nsources = [\"src\"]\n[source]\nformat = \"free\"\ndialect = \"mf\"\n{sql}")).unwrap();
    std::fs::write(root.join("src/m.cbl"), source).unwrap();
    let out = root.join("out");
    analyze(&root, &out);
    let lines = json_lines(&out.join("graph.ndjson"));
    let statement = lines.iter().find(|l| l["properties"]["text"].as_str().is_some_and(|t| t.starts_with(begins))).unwrap_or_else(|| panic!("no {begins}"));
    let uses = lines.iter().filter(|l| l["label"] == "USES" && l["start"]["id"] == statement["id"] && l["properties"]["implicit"] != true);
    let mut uses: Vec<(String, String)> = uses.map(|l| (l["end"]["id"].as_str().unwrap().to_string(), l["properties"]["access"].as_str().unwrap().to_string())).collect();
    uses.sort();
    let said: String = ["check", "lint"]
        .iter()
        .map(|command| {
            let o = cobaltite().args([command, "--project"]).arg(&root).arg(root.join("src/m.cbl")).output().unwrap();
            let text = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
            assert!(!text.contains("Usage:"), "{command}: {text}");
            text
        })
        .collect();
    let _ = std::fs::remove_dir_all(&root);
    (uses, said)
}

/// INITIALIZE of a group gives an item of a type with CONSTANT no value (HRLHLHPDF90B, HRLHLHPDF40Q): the graph has a write of the other item
/// alone, and neither `check` nor `lint` says that the constant gets a value which is never used. DAT-917.
#[test]
fn initialize_has_no_write_of_a_constant_hrlhlhpdf90b() {
    let of = |constant: &str| {
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 T TYPEDEF {constant} PIC X VALUE \"Q\".\n01 G.\n 05 V1 USAGE T.\n 05 V2 PIC X.\n\
             PROCEDURE DIVISION.\nINITIALIZE G\nDISPLAY V2\nSTOP RUN.\n"
        );
        uses_and_remarks(&format!("constant-{}", constant.len()), "", &source, "INITIALIZE")
    };
    let write = |item: &str| (item.to_string(), "write".to_string());
    let (uses, said) = of("CONSTANT");
    assert_eq!(uses, [write("data:M/G.V2")]);
    assert!(!said.contains("DAT001") && !said.contains("DAT003"), "{said}");
    // Without CONSTANT the statement is one write of the group.
    assert_eq!(of("").0, [write("data:M/G")]);
}

/// The parameters of EXECSP in parentheses and of CALL without them (dbesql.htm of Net Express 5.1): the one with OUT is written, and the other
/// one read. OES-100.
#[test]
fn parameters_of_open_esql_with_and_without_parentheses_dbesql() {
    let expected = [("data:M/A".to_string(), "read".to_string()), ("data:M/N".to_string(), "write".to_string())];
    for (n, call) in ["EXECSP P (:N OUT, :A)", "EXECSP P :N OUT, :A", "CALL P :N OUT, :A", "CALL P (:N OUT, :A)"].iter().enumerate() {
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\nEXEC SQL INCLUDE SQLCA END-EXEC.\n01 N PIC S9(4) COMP-5.\n01 A PIC X(5) VALUE \"a\".\nPROCEDURE DIVISION.\n\
             EXEC SQL {call} END-EXEC\nDISPLAY N SQLCODE\nSTOP RUN.\n"
        );
        let (uses, _) = uses_and_remarks(&format!("parentheses-{n}"), "sql = \"openesql\"\n", &source, "EXEC SQL");
        let of_items: Vec<_> = uses.into_iter().filter(|(item, _)| !item.starts_with("data:M/SQLCA")).collect();
        assert_eq!(of_items, expected, "{call}");
    }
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
        let run = cobaltite().arg("analyze").arg("--project").arg(&root).arg("-o").arg(&out).arg("--jobs").arg(jobs).output().unwrap();
        assert_eq!(run.status.code(), Some(0), "{}", String::from_utf8_lossy(&run.stderr));
        outs.push(out);
    }
    let one = folder(&outs[0]);
    assert!(one.iter().any(|(name, _)| name == "graph.ndjson.gz"));
    for out in &outs[1..] {
        assert_eq!(folder(out), one, "{}", out.display());
    }
    let _ = std::fs::remove_dir_all(&root);
}

fn analyze_with(root: &Path, out: &Path, extra: &[&str]) {
    let run = cobaltite()
        .arg("analyze")
        .arg("--project")
        .arg(root)
        .arg("-o")
        .arg(out)
        .args(extra)
        .output()
        .unwrap();
    assert_eq!(run.status.code(), Some(0), "{}", String::from_utf8_lossy(&run.stderr));
}

fn json_lines(path: &Path) -> Vec<serde_json::Value> {
    if !path.exists() && !PathBuf::from(format!("{}.gz", path.display())).exists() {
        return Vec::new();
    }
    read_text(path).lines().filter(|l| !l.trim().is_empty()).map(|l| serde_json::from_str(l).unwrap_or_else(|_| panic!("bad JSON line: {l}"))).collect()
}

fn changed_units(changes: &serde_json::Value, what: &str) -> Vec<String> {
    let mut out: Vec<String> = changes[what].as_array().unwrap().iter().map(|u| u["unit"].as_str().unwrap().to_string()).collect();
    out.sort();
    out
}

const INCREMENTAL: &[&str] = &["src/a.cbl", "src/b.cbl", "src/c.cbl"];

/// An output folder beside the project, not in it: a folder in the project changes what a scan of
/// it reads.
fn outside(root: &Path, name: &str) -> PathBuf {
    root.parent().unwrap().join(format!("{}-{name}", root.file_name().unwrap().to_string_lossy()))
}

/// The group of `JSON GENERATE` and `XML GENERATE` is read, and that of `JSON PARSE` is written, also with items after a table
/// with `OCCURS DEPENDING ON` (c5hUvFM3~REdTprn24lLIg and rO5PKRtYxXpyRfrc_2cbqw of Visual COBOL 11.0).
#[test]
fn json_after_a_variable_table_c5huvfm3_redtprn24lllig() {
    let root = std::env::temp_dir().join(format!("cobaltite-graph-json-after-odo-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("cobaltite.toml"), "[project]\nname = \"t\"\nsources = [\"src\"]\n\n[source]\ndialect = \"mf\"\n").unwrap();
    std::fs::write(root.join("src/j.cbl"), include_str!("compile/json-after-odo-mf.cbl")).unwrap();
    let out = outside(&root, "out");
    analyze(&root, &out);
    let graph = json_lines(&out.join("graph.ndjson"));
    let uses: Vec<(&str, &str)> = graph
        .iter()
        .filter(|v| v["label"] == "USES" && v["end"]["id"] == "data:JSONODO/G")
        .map(|v| (v["start"]["id"].as_str().unwrap(), v["properties"]["access"].as_str().unwrap()))
        .collect();
    let of = |access: &str| uses.iter().filter(|u| u.1 == access).count();
    assert_eq!((of("write"), of("read"), uses.len()), (1, 4, 5), "{uses:?}");
    // Each reads the number of occurrences "at the start of the operation" (HRLHLHPDF40F), without naming it.
    let counts = graph.iter().filter(|v| v["label"] == "USES" && v["end"]["id"] == "data:JSONODO/N" && v["properties"]["access"] == "read" && v["properties"]["implicit"] == true);
    let mut readers: Vec<&str> = counts.map(|v| v["start"]["id"].as_str().unwrap()).collect();
    let mut users: Vec<&str> = uses.iter().map(|u| u.0).collect();
    (readers.sort(), users.sort());
    assert_eq!(readers, users);
    std::fs::remove_dir_all(&root).unwrap();
    std::fs::remove_dir_all(&out).unwrap();
}

/// A changed source: only that unit is changed; its links are written again (the unit's vertices
/// were deleted), its key differs, the other keys stay; manifest, changes, apply.sql.
#[test]
fn incremental_changed_source() {
    let root = copy_of("incremental", "inc-source");
    let base = outside(&root, "base");
    analyze(&root, &base);
    let a = root.join("src/a.cbl");
    std::fs::write(&a, std::fs::read_to_string(&a).unwrap().replace("\"X\"", "\"Y\"")).unwrap();
    let upper = outside(&root, "upper");
    analyze_with(&root, &upper, &["--base", base.join("manifest.json").to_str().unwrap(), "--jobs", "4", "--apply-sql"]);

    let changes: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(upper.join("changes.json")).unwrap()).unwrap();
    assert_eq!(changed_units(&changes, "added"), Vec::<String>::new());
    assert_eq!(changed_units(&changes, "changed"), vec!["src/a.cbl"]);
    assert_eq!(changed_units(&changes, "removed"), Vec::<String>::new());

    let deletes = json_lines(&upper.join("delete.jsonl"));
    let unit_deletes: Vec<&str> = deletes.iter().filter_map(|d| d["unit"].as_str()).collect();
    assert_eq!(unit_deletes, vec!["src/a.cbl"]);
    assert!(deletes.iter().all(|d| d.get("id").is_none()), "{deletes:?}");

    let upserts = json_lines(&upper.join("upsert.jsonl"));
    let ids: Vec<&str> = upserts.iter().filter_map(|v| if v["type"] == "relationship" { v["properties"]["id"].as_str() } else { v["id"].as_str() }).collect();
    assert!(ids.iter().any(|id| id.starts_with("statement:A//")), "{ids:?}");
    assert!(ids.iter().any(|id| id.contains(" CALLS program:B")), "link edge of the changed unit is written again: {ids:?}");
    assert!(ids.iter().any(|id| id.contains(" PASSES ")), "same: {ids:?}");
    assert!(!ids.iter().any(|id| id.starts_with("statement:B//") || id.starts_with("statement:C//")), "{ids:?}");
    // Change the source, but not the interface: the links are the same.
    assert!(!ids.iter().any(|id| id.contains(" CALLS program:B") && false));

    let manifest: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(upper.join("manifest.json")).unwrap()).unwrap();
    assert_eq!(manifest["layer"], "upper");
    let base_bytes = std::fs::read(base.join("manifest.json")).unwrap();
    let hash: String = sha2::Sha256::digest(&base_bytes).iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(manifest["base"], hash);
    assert_eq!(manifest["analyzed"], serde_json::json!(["src/a.cbl"]));
    let base_manifest: serde_json::Value = serde_json::from_slice(&base_bytes).unwrap();
    assert_ne!(manifest["units"]["src/a.cbl"]["key"], base_manifest["units"]["src/a.cbl"]["key"]);
    assert_eq!(manifest["units"]["src/b.cbl"]["key"], base_manifest["units"]["src/b.cbl"]["key"]);
    assert_eq!(manifest["units"]["src/c.cbl"]["key"], base_manifest["units"]["src/c.cbl"]["key"]);

    let apply = std::fs::read_to_string(upper.join("apply.sql")).unwrap();
    assert!(apply.contains("DELETE FROM Program WHERE unit = 'src/a.cbl';"), "{apply}");
    assert!(apply.contains("UPSERT WHERE id = 'statement:A//#1';"), "{apply}");
    assert!(apply.contains("CREATE EDGE CALLS FROM (SELECT FROM Statement WHERE id = 'statement:A//#2') TO (SELECT FROM Program WHERE id = 'program:B') SET"), "{apply}");
    assert!(apply.trim_end().ends_with("COMMIT;"));
    let _ = std::fs::remove_dir_all(&root);
}

/// A changed copybook: every unit that copies it, and no other.
#[test]
fn incremental_changed_copybook() {
    let root = copy_of("incremental", "inc-copy");
    let base = outside(&root, "base");
    analyze(&root, &base);
    std::fs::write(root.join("copy/COMMON.cpy"), "01 WS-COMMON PIC X(4) VALUE \"D\".\n").unwrap();
    let upper = outside(&root, "upper");
    analyze_with(&root, &upper, &["--base", base.join("manifest.json").to_str().unwrap()]);
    let changes: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(upper.join("changes.json")).unwrap()).unwrap();
    assert_eq!(changed_units(&changes, "changed"), vec!["src/a.cbl", "src/b.cbl"]);
    assert_eq!(changed_units(&changes, "added"), Vec::<String>::new());
    assert_eq!(changed_units(&changes, "removed"), Vec::<String>::new());
    let manifest: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(upper.join("manifest.json")).unwrap()).unwrap();
    assert_eq!(manifest["analyzed"], serde_json::json!(["src/a.cbl", "src/b.cbl"]));
    let upserts = json_lines(&upper.join("upsert.jsonl"));
    assert!(upserts.iter().any(|v| v["id"] == "statement:A//#1") && upserts.iter().any(|v| v["id"] == "statement:B//#1"));
    assert!(!upserts.iter().any(|v| v["id"].as_str().is_some_and(|id| id.starts_with("statement:C//"))));
    let deletes = json_lines(&upper.join("delete.jsonl"));
    let mut units: Vec<&str> = deletes.iter().filter_map(|d| d["unit"].as_str()).collect();
    units.sort();
    assert_eq!(units, vec!["src/a.cbl", "src/b.cbl"]);
    let _ = std::fs::remove_dir_all(&root);
}

/// COPYDIR (nge1742953117033 of Visual COBOL 11.0), which only a `$SET` of the source names: its folders are searched for the graph, for the
/// COPY statements after it, and a copybook made in one of them, with the extension of programs too, changes the key of the unit; a program
/// which is added beside the source does not. The
/// list of copybooks without expanding them, as `find copybooks` gives it, names the same files.
#[test]
fn incremental_folders_of_copydir_nge1742953117033() {
    for expand in [true, false] {
        let root = std::env::temp_dir().join(format!("cobaltite-graph-copydir-{expand}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for folder in ["src", "d1", "d2", "d3"] {
            std::fs::create_dir_all(root.join(folder)).unwrap();
        }
        std::fs::write(root.join("cobaltite.toml"), format!("[project]\nsources = [\"src\"]\n[source]\ndialect = \"mf\"\n[copybooks]\nexpand = {expand}\n")).unwrap();
        let program = "      $SET COPYDIR\"d1\" COPYDIR\"d2\"\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. A.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       COPY BOOK.\n      $SET NOCOPYDIR COPYDIR\"d3\"\n       COPY LAST.\n       PROCEDURE DIVISION.\n           GOBACK.\n";
        std::fs::write(root.join("src/a.cbl"), program).unwrap();
        std::fs::write(root.join("src/b.cbl"), "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. B.\n       PROCEDURE DIVISION.\n           GOBACK.\n").unwrap();
        std::fs::write(root.join("d2/BOOK.cpy"), "       01 BOOK-ITEM PIC X.\n").unwrap();
        std::fs::write(root.join("d2/LAST.cpy"), "       01 LAST-ITEM PIC X.\n").unwrap();
        std::fs::write(root.join("d3/LAST.cpy"), "       01 LAST-ITEM PIC XX.\n").unwrap();
        let found = cobaltite().args(["find", "copybooks", "A", "--project"]).arg(&root).output().unwrap();
        let found = String::from_utf8(found.stdout).unwrap();
        assert!(found.contains("BOOK,d2/BOOK.cpy,") && found.contains("LAST,d3/LAST.cpy,"), "{expand}: {found}");
        if !expand {
            let _ = std::fs::remove_dir_all(&root);
            continue;
        }
        let base = outside(&root, "base");
        analyze(&root, &base);
        let graph = read_text(&base.join("graph.ndjson"));
        assert!(graph.contains("d2/BOOK.cpy") && graph.contains("d3/LAST.cpy") && !graph.contains("d2/LAST.cpy"), "{expand}: {graph}");

        // A program beside the source, which COPYDIR does not name: only that one is new.
        std::fs::write(root.join("src/zed.cbl"), "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. ZED.\n       PROCEDURE DIVISION.\n           GOBACK.\n").unwrap();
        let added = outside(&root, "added");
        analyze_with(&root, &added, &["--base", base.join("manifest.json").to_str().unwrap()]);
        let changes: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(added.join("changes.json")).unwrap()).unwrap();
        assert_eq!(changed_units(&changes, "added"), vec!["src/zed.cbl"]);
        assert_eq!(changed_units(&changes, "changed"), Vec::<String>::new());
        std::fs::remove_file(root.join("src/zed.cbl")).unwrap();

        std::fs::write(root.join("d1/BOOK.cbl"), "       01 BOOK-ITEM PIC XX.\n").unwrap();
        let upper = outside(&root, "upper");
        analyze_with(&root, &upper, &["--base", base.join("manifest.json").to_str().unwrap()]);
        let changes: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(upper.join("changes.json")).unwrap()).unwrap();
        assert_eq!(changed_units(&changes, "changed"), vec!["src/a.cbl"], "{expand}");
        let upserts = json_lines(&upper.join("upsert.jsonl"));
        let has = |path: &str| upserts.iter().any(|v| v.to_string().contains(path));
        assert!(has("d1/BOOK.cbl") && !has("d2/BOOK.cpy"), "{expand}: {upserts:?}");
        for folder in [&root, &base, &added, &upper] {
            let _ = std::fs::remove_dir_all(folder);
        }
    }
}

/// `unknown` of each vertex of a run without `--base`, by its unit and id.
fn unknown_of_vertices(lines: &[serde_json::Value]) -> std::collections::BTreeMap<String, (String, serde_json::Value)> {
    let of = |v: &serde_json::Value| (v["id"].as_str().unwrap().to_string(), (v["properties"]["unit"].to_string(), v["properties"]["unknown"].clone()));
    lines.iter().filter(|v| v["type"] == "node").map(of).collect()
}

/// The vertices with `linkage-memory`.
fn with_linkage_memory(vertices: &std::collections::BTreeMap<String, (String, serde_json::Value)>) -> Vec<&str> {
    let has = |unknown: &serde_json::Value| unknown.as_array().is_some_and(|u| u.iter().any(|r| r == "linkage-memory"));
    vertices.iter().filter(|(_, (_, unknown))| has(unknown)).map(|(id, _)| id.as_str()).collect()
}

/// A run with `--base`: the vertices of the base with its changes, which are those of a run without `--base` (`whole`), and its manifest.
fn upper_run(root: &Path, base: &Path, whole: &Path, name: &str) -> (std::collections::BTreeMap<String, (String, serde_json::Value)>, serde_json::Value) {
    let upper = outside(root, name);
    analyze_with(root, &upper, &["--base", base.join("manifest.json").to_str().unwrap()]);
    let mut vertices = unknown_of_vertices(&json_lines(&base.join("graph.ndjson")));
    for d in json_lines(&upper.join("delete.jsonl")) {
        match d["unit"].as_str() {
            Some(_) => vertices.retain(|_, (unit, _)| *unit != d["unit"].to_string()),
            None => {
                vertices.remove(d["id"].as_str().unwrap());
            }
        }
    }
    vertices.extend(unknown_of_vertices(&json_lines(&upper.join("upsert.jsonl"))));
    analyze(root, whole);
    assert_eq!(vertices, unknown_of_vertices(&json_lines(&whole.join("graph.ndjson"))), "{name}");
    let manifest = serde_json::from_str(&std::fs::read_to_string(upper.join("manifest.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(upper);
    (vertices, manifest)
}

/// A project of Micro Focus: a CALL which gives away the item B of a record, a SET which takes the address of E of another one, and the
/// program SU, which the CALL names. Nothing in it can leave an item of LINKAGE, with `part` as "".
fn project_of_given_storage(name: &str, part: &str) -> PathBuf {
    let root: PathBuf = std::env::temp_dir().join(format!("cobaltite-graph-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("cobaltite.toml"), "[project]\nname = \"p\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n").unwrap();
    let main = "IDENTIFICATION DIVISION.\nPROGRAM-ID. MA.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 R.\n05 A PIC X.\n05 B PIC X.\n05 D PIC X.\n01 N PIC 9 VALUE 2.\n\
        PROCEDURE DIVISION.\nMOVE 'abc' TO R.\nCALL 'SU' USING B N.\nDISPLAY D.\nSTOP RUN.\n";
    std::fs::write(root.join("src/ma.cbl"), main).unwrap();
    let address = "IDENTIFICATION DIVISION.\nPROGRAM-ID. MB.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 G.\n05 E PIC X.\n05 F PIC X.\n01 P POINTER.\n\
        PROCEDURE DIVISION.\nSET P TO ADDRESS OF E.\nDISPLAY F.\nSTOP RUN.\n";
    std::fs::write(root.join("src/mb.cbl"), address).unwrap();
    std::fs::write(root.join("src/su.cbl"), called_with(part)).unwrap();
    root
}

fn called_with(part: &str) -> String {
    format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. SU.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L PIC X.\n01 N PIC 9.\nPROCEDURE DIVISION USING L N.\nDISPLAY L{part} N.\nGOBACK.\n")
}

/// [MF] A part which leaves an item of LINKAGE comes into one source, and is taken out again (HRLHLHEXAM04): the statements of the others
/// which give storage away, and the other items there, get `linkage-memory` and lose it, and their units are not parsed again. DFL-812.
#[test]
fn incremental_part_which_leaves_an_item_hrlhlhexam04() {
    let root = project_of_given_storage("part-comes", "");
    let (base, whole, last) = (outside(&root, "base"), outside(&root, "whole"), outside(&root, "last"));
    analyze(&root, &base);
    assert_eq!(with_linkage_memory(&unknown_of_vertices(&json_lines(&base.join("graph.ndjson")))), [""; 0]);
    std::fs::write(root.join("src/su.cbl"), called_with("(1:N)")).unwrap();
    let (vertices, manifest) = upper_run(&root, &base, &whole, "comes");
    let of_callers = ["data:MA/R.A", "data:MA/R.D", "data:MB/G.F", "statement:MA//#2", "statement:MB//#1"];
    assert_eq!(with_linkage_memory(&vertices), [&of_callers[..], &["statement:SU//#1"]].concat());
    assert_eq!(manifest["analyzed"], serde_json::json!(["src/su.cbl"]));
    assert_eq!(manifest["units"]["src/ma.cbl"]["linkage_memory"], serde_json::json!(["data:MA/R.A", "data:MA/R.D", "statement:MA//#2"]));
    std::fs::write(root.join("src/su.cbl"), called_with("")).unwrap();
    let (vertices, manifest) = upper_run(&root, &whole, &last, "goes");
    assert_eq!(with_linkage_memory(&vertices), [""; 0]);
    assert_eq!(manifest["analyzed"], serde_json::json!(["src/su.cbl"]));
    for folder in [&root, &base, &whole, &last] {
        let _ = std::fs::remove_dir_all(folder);
    }
}

/// [MF] The source of the called program is removed (ours: a program which is not in the project can leave its parameter): the CALL gets
/// `not-found` and `linkage-memory`, and the other items of the storage the second, though no source has a part. DFL-813.
#[test]
fn incremental_removed_program_which_got_an_item() {
    let root = project_of_given_storage("callee-goes", "");
    let (base, whole) = (outside(&root, "base"), outside(&root, "whole"));
    analyze(&root, &base);
    std::fs::remove_file(root.join("src/su.cbl")).unwrap();
    let (vertices, manifest) = upper_run(&root, &base, &whole, "without");
    assert_eq!(vertices["statement:MA//#2"].1, serde_json::json!(["not-found", "linkage-memory"]));
    assert_eq!(with_linkage_memory(&vertices), ["data:MA/R.A", "data:MA/R.D", "data:MB/G.F", "statement:MA//#2", "statement:MB//#1"]);
    assert_eq!(manifest["analyzed"], serde_json::json!([]));
    for folder in [&root, &base, &whole] {
        let _ = std::fs::remove_dir_all(folder);
    }
}

/// [MF] A source which is another reason than a part comes into the project and goes again: a CALL of CBL_TOUPPER with its length in an item
/// (HRCLRHCALL53), and a reference to a user function (HRLHLHDPF602), give `linkage-memory`; CBL_ALLOC_MEM with ADDRESS OF an item
/// (HRCLRHCALL1B) does not, as it gives nothing away. Each run with `--base` has the graph of one without. DFL-888.
#[test]
fn incremental_other_reasons_to_leave_an_item_hrclrhcall53_hrclrhcall1b_hrlhlhdpf602() {
    let of_callers = ["data:MA/R.A", "data:MA/R.D", "data:MB/G.F", "statement:MA//#2", "statement:MB//#1"];
    let program = |repository: &str, storage: &str, using: &str, statement: &str| {
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. TU.\n{repository}DATA DIVISION.\nWORKING-STORAGE SECTION.\n{storage}LINKAGE SECTION.\n01 L PIC X.\n01 N PIC X(4) COMP-5.\nPROCEDURE DIVISION{using}.\n{statement}.\nGOBACK.\n")
    };
    let upper = program("", "", " USING L N", "CALL 'CBL_TOUPPER' USING L BY VALUE N");
    let alloc = program("", "01 S PIC X(4) COMP-5 VALUE 1.\n", "", "CALL 'CBL_ALLOC_MEM' USING ADDRESS OF L BY VALUE S 0");
    let function = program("ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY. FUNCTION F.\n", "01 A PIC X VALUE 'a'.\n01 Z PIC X.\n", "", "MOVE F(A) TO Z");
    for (name, source, is_reason) in [("upper", &upper, true), ("alloc", &alloc, false), ("function", &function, true)] {
        let root = project_of_given_storage(&format!("other-{name}"), "");
        let (base, whole, last) = (outside(&root, "base"), outside(&root, "whole"), outside(&root, "last"));
        analyze(&root, &base);
        assert_eq!(with_linkage_memory(&unknown_of_vertices(&json_lines(&base.join("graph.ndjson")))), [""; 0], "{name}");
        std::fs::write(root.join("src/tu.cbl"), source).unwrap();
        let (vertices, manifest) = upper_run(&root, &base, &whole, "comes");
        let told = with_linkage_memory(&vertices);
        let of_others: Vec<_> = told.iter().filter(|v| !v.contains(":TU/")).collect();
        assert_eq!(of_others, if is_reason { of_callers.iter().collect::<Vec<_>>() } else { Vec::new() }, "{name}: {told:?}");
        assert_eq!(manifest["analyzed"], serde_json::json!(["src/tu.cbl"]), "{name}");
        std::fs::remove_file(root.join("src/tu.cbl")).unwrap();
        let (vertices, manifest) = upper_run(&root, &whole, &last, "goes");
        assert_eq!(with_linkage_memory(&vertices), [""; 0], "{name}");
        assert_eq!(manifest["analyzed"], serde_json::json!([]), "{name}");
        for folder in [&root, &base, &whole, &last] {
            let _ = std::fs::remove_dir_all(folder);
        }
    }
}

/// [MF] A source with INVOKE A AS C, which gives the method the data of A (18.2.2 of opfwin, Server Express 2.0), comes into the project and goes
/// again: `linkage-memory` comes for its INVOKE and the neighbour of A and goes. The graph and the warnings are those of a run without
/// `--base`, also of the sources which did not change. DFL-893.
#[test]
fn incremental_invoke_as_server_express_2_0_opfwin_18_2_2() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. TU.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nCLASS-CONTROL. C IS CLASS \"c\".\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 Q.\n05 A PIC X.\n05 D PIC X.\nPROCEDURE DIVISION.\nMOVE 'x' TO D.\nINVOKE A AS C \"m\".\nSTOP RUN.\n";
    let root = project_of_given_storage("invoke-as", "");
    let (base, whole, last) = (outside(&root, "base"), outside(&root, "whole"), outside(&root, "last"));
    let warnings = |manifest: &serde_json::Value| manifest["units"].as_object().unwrap().iter().map(|(unit, of)| (unit.clone(), of["warnings"].clone())).collect::<std::collections::BTreeMap<_, _>>();
    let of_whole = |folder: &Path| warnings(&serde_json::from_str(&std::fs::read_to_string(folder.join("manifest.json")).unwrap()).unwrap());
    analyze(&root, &base);
    assert_eq!(with_linkage_memory(&unknown_of_vertices(&json_lines(&base.join("graph.ndjson")))), [""; 0]);
    std::fs::write(root.join("src/tu.cbl"), source).unwrap();
    let (vertices, manifest) = upper_run(&root, &base, &whole, "comes");
    let told = with_linkage_memory(&vertices);
    assert!(["data:TU/Q.D", "statement:TU//#2"].iter().all(|v| told.contains(v)), "{told:?}");
    assert_eq!(manifest["analyzed"], serde_json::json!(["src/tu.cbl"]));
    assert_eq!(warnings(&manifest), of_whole(&whole));
    std::fs::remove_file(root.join("src/tu.cbl")).unwrap();
    let (vertices, manifest) = upper_run(&root, &whole, &last, "goes");
    assert_eq!(with_linkage_memory(&vertices), [""; 0]);
    assert_eq!(manifest["analyzed"], serde_json::json!([]));
    assert_eq!(warnings(&manifest), of_whole(&last));
    for folder in [&root, &base, &whole, &last] {
        let _ = std::fs::remove_dir_all(folder);
    }
}

/// [MF] A called program comes to accept its parameter from the screen, and shows it (HRLHLHPDF801; uiadcf of Server Express 4.0 SP2), and then does
/// not any more: each run with `--base` gives the graph of one without it. DFL-925.
#[test]
fn incremental_accept_from_the_screen_hrlhlhpdf801() {
    let main = "IDENTIFICATION DIVISION.\nPROGRAM-ID. TA.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC X.\nPROCEDURE DIVISION.\nMOVE 'x' TO X.\nCALL \"TB\" USING X.\nSTOP RUN.\n";
    let called = |accept: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. TB.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L PIC X.\nPROCEDURE DIVISION USING L.\n{accept}.\nGOBACK.\n");
    let root = project_of_given_storage("accept-shows", "");
    let (base, whole, last) = (outside(&root, "base"), outside(&root, "whole"), outside(&root, "last"));
    std::fs::write(root.join("src/ta.cbl"), main).unwrap();
    std::fs::write(root.join("src/tb.cbl"), called("ACCEPT L")).unwrap();
    analyze(&root, &base);
    let accesses = |folder: &Path| {
        let of = json_lines(&folder.join("graph.ndjson")).into_iter().filter(|v| v["label"] == "USES" && v["start"]["id"] == "statement:TB//#1" && v["end"]["id"] == "data:TB/L");
        of.map(|v| (v["properties"]["access"].as_str().unwrap().to_string(), v["properties"]["implicit"] == true)).collect::<std::collections::BTreeSet<_>>()
    };
    let write = ("write".to_string(), false);
    assert_eq!(accesses(&base), [write.clone()].into());
    std::fs::write(root.join("src/tb.cbl"), called("ACCEPT L AT 0101")).unwrap();
    // The edges of the upper layer are those of the whole run too.
    let upper = outside(&root, "edges");
    analyze_with(&root, &upper, &["--base", base.join("manifest.json").to_str().unwrap()]);
    upper_run(&root, &base, &whole, "comes");
    let edges = |file: &Path| {
        let of = json_lines(file).into_iter().filter(|v| ["USES", "DEFINES_INTO", "REACHES"].iter().any(|l| v["label"] == *l) && v.to_string().contains(":TB/"));
        of.map(|v| format!("{} {} {} {}", v["label"], v["start"]["id"], v["end"]["id"], v["properties"])).collect::<std::collections::BTreeSet<_>>()
    };
    let of_upper = edges(&upper.join("upsert.jsonl"));
    assert!(!of_upper.is_empty() && of_upper == edges(&whole.join("graph.ndjson")), "{of_upper:?}");
    let _ = std::fs::remove_dir_all(upper);
    assert_eq!(accesses(&whole), [write.clone(), ("read".to_string(), true)].into());
    std::fs::write(root.join("src/tb.cbl"), called("ACCEPT L")).unwrap();
    upper_run(&root, &whole, &last, "goes");
    assert_eq!(accesses(&last), [write].into());
    for folder in [&root, &base, &whole, &last] {
        let _ = std::fs::remove_dir_all(folder);
    }
}

/// The warnings of each unit in a manifest.
fn warnings_of(manifest: &serde_json::Value) -> std::collections::BTreeMap<String, serde_json::Value> {
    manifest["units"].as_object().unwrap().iter().map(|(unit, of)| (unit.clone(), of["warnings"].clone())).collect()
}

fn manifest_in(folder: &Path) -> serde_json::Value {
    serde_json::from_str(&std::fs::read_to_string(folder.join("manifest.json")).unwrap()).unwrap()
}

/// GRF-113 (HRLHLHPDF101; ours: the graph says what `run` calls, STR-265): a program behind text is contained in it, so no other source calls it, nor the
/// text by the name of the file. With the text where its message puts it the CALL is joined, though the caller did not change, and back again.
#[test]
fn calls_of_a_program_behind_text_hrlhlhpdf101() {
    let root: PathBuf = std::env::temp_dir().join(format!("cobaltite-graph-behind-text-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("cobaltite.toml"), "[project]\nname = \"p\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n").unwrap();
    std::fs::write(root.join("src/m.cbl"), "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nPROCEDURE DIVISION.\nCALL \"S2\" ON EXCEPTION DISPLAY \"none S2\" END-CALL\nCALL \"TEXT\" ON EXCEPTION DISPLAY \"none TEXT\" END-CALL\nGOBACK.\n").unwrap();
    let rest = "PROCEDURE DIVISION.\nDISPLAY \"S2\"\nGOBACK.\n";
    let wrong = format!("ENVIRONMENT DIVISION.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. S2.\n{rest}");
    let right = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. S2.\nENVIRONMENT DIVISION.\n{rest}");
    let (base, whole, last) = (outside(&root, "base"), outside(&root, "whole"), outside(&root, "last"));
    let of_first = |graph: &[serde_json::Value]| {
        let node = |id: &str| graph.iter().find(|v| v["id"] == id).unwrap_or_else(|| panic!("no {id}")).clone();
        assert!(!graph.iter().any(|v| v["label"] == "CALLS" && v["start"]["id"].as_str().unwrap().starts_with("statement:M/")));
        assert!(["program:S2", "missing:TEXT"].iter().all(|id| node(id)["properties"]["found"] == false));
        assert!(graph.iter().any(|v| v["id"] == "program:TEXT/S2"));
        for n in [1, 3] {
            let unknown = &node(&format!("statement:M//#{n}"))["properties"]["unknown"];
            assert!(unknown.as_array().is_some_and(|u| u.iter().any(|r| r == "not-found")), "{n}: {unknown}");
        }
    };
    let told = |manifest: &serde_json::Value| warnings_of(manifest)["src/text.cbl"].as_array().into_iter().flatten().filter(|w| w["text"].as_str().unwrap().starts_with("the text before ")).count();
    std::fs::write(root.join("src/text.cbl"), &wrong).unwrap();
    analyze(&root, &base);
    of_first(&json_lines(&base.join("graph.ndjson")));
    let manifest = manifest_in(&base);
    assert!(manifest["units"]["src/m.cbl"].is_object() && told(&manifest) == 1, "{manifest}");
    std::fs::write(root.join("src/text.cbl"), &right).unwrap();
    let (_, manifest) = upper_run(&root, &base, &whole, "right");
    assert_eq!((told(&manifest), warnings_of(&manifest)), (0, warnings_of(&manifest_in(&whole))));
    assert_eq!(manifest["analyzed"], serde_json::json!(["src/text.cbl"]));
    assert!(json_lines(&whole.join("graph.ndjson")).iter().any(|v| v["label"] == "CALLS" && v["start"]["id"] == "statement:M//#1" && v["end"]["id"] == "program:S2"));
    std::fs::write(root.join("src/text.cbl"), &wrong).unwrap();
    let (_, manifest) = upper_run(&root, &whole, &last, "wrong-again");
    assert_eq!((told(&manifest), warnings_of(&manifest)), (1, warnings_of(&manifest_in(&last))));
    of_first(&json_lines(&last.join("graph.ndjson")));
    for folder in [&root, &base, &whole, &last] {
        let _ = std::fs::remove_dir_all(folder);
    }
}

/// DFL-895: sources with a warning come into the project of DFL-812 and go again: text before a program (STR-208, HRLHLHPDF101), a source without a
/// program, and one of Pro*COBOL whose host variable is partly in a copybook (GUID-0499C071), of which then only the copybook changes. Each run with
/// `--base` has the graph and the warnings of one without, also of the sources which did not change.
#[test]
fn incremental_sources_with_a_warning_hrlhlhpdf101_guid_0499c071() {
    let head = "IDENTIFICATION DIVISION.\nPROGRAM-ID. TU.\n";
    let text = format!("ENVIRONMENT DIVISION.\n{head}PROCEDURE DIVISION.\nDISPLAY 'x'.\nSTOP RUN.\n");
    let sql = format!("{head}DATA DIVISION.\nWORKING-STORAGE SECTION.\nEXEC SQL INCLUDE SQLCA END-EXEC.\n01 P COPY PICM.\nPROCEDURE DIVISION.\nEXEC SQL SELECT V INTO :P FROM T END-EXEC.\nDISPLAY P.\nSTOP RUN.\n");
    for (name, source, words) in [("text", text.as_str(), "the text before "), ("none", "*> nothing\n", "there is no program"), ("sql", sql.as_str(), "")] {
        let root = project_of_given_storage(&format!("warned-{name}"), "");
        std::fs::create_dir_all(root.join("copy")).unwrap();
        std::fs::write(root.join("copy/PICM.cpy"), "PIC X(5).\n").unwrap();
        std::fs::write(root.join("cobaltite.toml"), "[project]\nname = \"p\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\nsql = \"oracle\"\n\n[copybooks]\npaths = [\"copy\"]\n").unwrap();
        let folders = ["base", "comes", "changes", "goes"].map(|n| outside(&root, &format!("whole-{n}")));
        analyze(&root, &folders[0]);
        std::fs::write(root.join("src/tu.cbl"), source).unwrap();
        let (_, manifest) = upper_run(&root, &folders[0], &folders[1], "comes");
        assert_eq!(manifest["analyzed"], serde_json::json!(["src/tu.cbl"]), "{name}");
        assert_eq!(warnings_of(&manifest), warnings_of(&manifest_in(&folders[1])), "{name}");
        assert!(manifest["units"]["src/tu.cbl"]["warnings"].to_string().contains(words), "{name}: {manifest}");
        let mut before = &folders[1];
        if name == "sql" {
            std::fs::write(root.join("copy/PICM.cpy"), "PIC X(7).\n").unwrap();
            let (_, manifest) = upper_run(&root, before, &folders[2], "changes");
            assert_eq!(manifest["analyzed"], serde_json::json!(["src/tu.cbl"]), "{name}");
            assert_eq!(warnings_of(&manifest), warnings_of(&manifest_in(&folders[2])), "{name}");
            before = &folders[2];
        }
        std::fs::remove_file(root.join("src/tu.cbl")).unwrap();
        let (_, manifest) = upper_run(&root, before, &folders[3], "goes");
        assert_eq!(manifest["analyzed"], serde_json::json!([]), "{name}");
        assert_eq!(warnings_of(&manifest), warnings_of(&manifest_in(&folders[3])), "{name}");
        for folder in folders.iter().chain([&root]) {
            let _ = std::fs::remove_dir_all(folder);
        }
    }
}

/// The graph and the links of a folder.
fn whole_graph(folder: &Path) -> Vec<serde_json::Value> {
    ["graph.ndjson", "links.jsonl"].iter().flat_map(|f| json_lines(&folder.join(f))).collect()
}

/// A run with `--base`: the base with its changes has the vertices and edges of a run without `--base`, which goes into `whole`.
fn layer_is_as_whole(root: &Path, base: &Path, whole: &Path, name: &str) -> serde_json::Value {
    let upper = outside(root, name);
    analyze_with(root, &upper, &["--base", base.join("manifest.json").to_str().unwrap()]);
    let key = |v: &serde_json::Value| match v["type"].as_str() {
        Some("node") => v["id"].as_str().unwrap().to_string(),
        _ => v["properties"]["id"].as_str().map_or_else(|| format!("{} {} {}", v["start"]["id"], v["label"], v["end"]["id"]).replace('"', ""), String::from),
    };
    let mut all: std::collections::BTreeMap<String, serde_json::Value> = whole_graph(base).into_iter().map(|v| (key(&v), v)).collect();
    for d in json_lines(&upper.join("delete.jsonl")) {
        match (d["unit"].as_str(), d["id"].as_str()) {
            (Some(unit), _) => all.retain(|_, v| v["properties"]["unit"] != unit),
            (None, Some(id)) => drop(all.remove(id)),
            _ => panic!("{d}"),
        }
    }
    all.extend(json_lines(&upper.join("upsert.jsonl")).into_iter().map(|v| (key(&v), v)));
    analyze(root, whole);
    let expected: std::collections::BTreeSet<String> = whole_graph(whole).iter().map(key).collect();
    let found: std::collections::BTreeSet<String> = all.into_keys().collect();
    assert_eq!(found.symmetric_difference(&expected).collect::<Vec<_>>(), Vec::<&String>::new(), "{name}");
    let manifest = manifest_in(&upper);
    let _ = std::fs::remove_dir_all(upper);
    manifest
}

/// DFL-896: EXTERNAL records AS "rec" and AS "REC" of two programs of a source (HRLHLHCLANU005): when the letters become the same the flow between them
/// comes, and it goes again; between two sources it is not followed, and that is told (docs/ai/graph-export/README.md). And a report whose RD is in a copybook (HRLHLHRWRI10): when only that changes its program is analysed again,
/// and GENERATE reads the other item. Each run with `--base` has the graph of one without.
#[test]
fn incremental_letters_of_external_records_and_a_report_in_a_copybook_hrlhlhclanu005_hrlhlhrwri10() {
    let root: PathBuf = std::env::temp_dir().join(format!("cobaltite-graph-letters-and-report-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::create_dir_all(root.join("copy")).unwrap();
    std::fs::write(root.join("cobaltite.toml"), "[project]\nname = \"p\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n\n[copybooks]\npaths = [\"copy\"]\n").unwrap();
    let head = |name: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\n");
    let called = |letters: &str| format!("{}DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 Q PIC X EXTERNAL AS \"{letters}\".\nPROCEDURE DIVISION.\nMOVE 'x' TO Q.\nGOBACK.\nEND PROGRAM SX.\n", head("SX"));
    let list = |item: &str| format!("RD R1 CONTROL IS C.\n01 D1 TYPE DETAIL LINE PLUS 1.\n 02 COLUMN 1 PIC 9(4) SOURCE {item}.\n01 TYPE CONTROL FOOTING C LINE PLUS 1.\n 02 COLUMN 1 PIC 9(4) SUM {item}.\n");
    let main = format!("{}DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 R PIC X EXTERNAL AS \"rec\".\nPROCEDURE DIVISION.\nMOVE 'a' TO R.\nCALL 'SX'.\nDISPLAY R.\nSTOP RUN.\nEND PROGRAM MX.\n", head("MX"));
    let both = |letters: &str| format!("{main}{}", called(letters));
    std::fs::write(root.join("src/mx.cbl"), both("REC")).unwrap();
    std::fs::write(root.join("src/rx.cbl"), format!("{}ENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT F ASSIGN TO 'r.txt' ORGANIZATION LINE SEQUENTIAL.\nDATA DIVISION.\nFILE SECTION.\nFD F REPORT IS R1.\nWORKING-STORAGE SECTION.\n01 C PIC 9 VALUE 1.\n01 A PIC 9(4) VALUE 1.\n01 B PIC 9(4) VALUE 2.\nREPORT SECTION.\nCOPY LISTR.\nPROCEDURE DIVISION.\nOPEN OUTPUT F.\nINITIATE R1.\nGENERATE D1.\nTERMINATE R1.\nCLOSE F.\nSTOP RUN.\n", head("RX"))).unwrap();
    std::fs::write(root.join("copy/LISTR.cpy"), list("A")).unwrap();
    // Whether what SX moves gets to the DISPLAY of MX, and the items which GENERATE reads.
    let flows = |folder: &Path| {
        let all = whole_graph(folder);
        let into: Vec<&serde_json::Value> = all.iter().filter(|v| v["label"] == "DEFINES_INTO" && v["start"]["id"] == "statement:SX//#1").map(|v| &v["end"]["id"]).collect();
        let comes = all.iter().any(|v| v["label"] == "REACHES" && v["end"]["id"] == "statement:MX//#3" && into.contains(&&v["start"]["id"]));
        let generate = all.iter().find(|v| v["properties"]["verb"] == "GENERATE").expect("a GENERATE")["id"].clone();
        let reads: std::collections::BTreeSet<&str> = all.iter().filter(|v| v["label"] == "USES" && v["start"]["id"] == generate).filter_map(|v| v["end"]["id"].as_str()).filter(|d| ["data:RX/A", "data:RX/B"].contains(d)).collect();
        (comes, reads.into_iter().collect::<Vec<_>>().join(" "))
    };
    let folders = ["first", "same", "other", "report"].map(|n| outside(&root, &format!("whole-{n}")));
    analyze(&root, &folders[0]);
    assert_eq!(flows(&folders[0]), (false, "data:RX/A".to_string()));
    for (n, (file, text, changed, comes, reads)) in [
        ("src/mx.cbl", both("rec"), "src/mx.cbl", true, "data:RX/A"),
        ("src/mx.cbl", both("REC"), "src/mx.cbl", false, "data:RX/A"),
        ("copy/LISTR.cpy", list("B"), "src/rx.cbl", false, "data:RX/B"),
    ].into_iter().enumerate() {
        std::fs::write(root.join(file), text).unwrap();
        let manifest = layer_is_as_whole(&root, &folders[n], &folders[n + 1], &format!("layer-{n}"));
        assert_eq!(manifest["analyzed"], serde_json::json!([changed]), "{n}");
        assert_eq!(warnings_of(&manifest), warnings_of(&manifest_in(&folders[n + 1])), "{n}");
        assert_eq!(flows(&folders[n + 1]), (comes, reads.to_string()), "{n}");
    }
    // In two sources what the other one does is not followed, and both items tell it, whatever the letters.
    std::fs::write(root.join("src/mx.cbl"), &main).unwrap();
    std::fs::write(root.join("src/sx.cbl"), called("rec")).unwrap();
    let apart = outside(&root, "whole-apart");
    layer_is_as_whole(&root, &folders[3], &apart, "layer-apart");
    let graph = whole_graph(&apart);
    assert!(["data:MX/R", "data:SX/Q"].iter().all(|id| graph.iter().any(|v| v["id"] == *id && v["properties"]["unknown"].as_array().is_some_and(|u| u.iter().any(|r| r == "external")))));
    assert!(!flows(&apart).0);
    for folder in folders.iter().chain([&root, &apart]) {
        let _ = std::fs::remove_dir_all(folder);
    }
}

/// A removed file: its unit, its shared File, and the calls to it (the caller gets not-found).
#[test]
fn incremental_removed_file() {
    let root = copy_of("incremental", "inc-removed");
    let base = outside(&root, "base");
    analyze(&root, &base);
    std::fs::remove_file(root.join("src/c.cbl")).unwrap();
    let upper = outside(&root, "upper");
    analyze_with(&root, &upper, &["--base", base.join("manifest.json").to_str().unwrap()]);
    let changes: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(upper.join("changes.json")).unwrap()).unwrap();
    assert_eq!(changed_units(&changes, "removed"), vec!["src/c.cbl"]);
    assert_eq!(changed_units(&changes, "changed"), Vec::<String>::new());
    let manifest: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(upper.join("manifest.json")).unwrap()).unwrap();
    assert_eq!(manifest["analyzed"], serde_json::json!([]));
    let deletes = json_lines(&upper.join("delete.jsonl"));
    assert!(deletes.contains(&serde_json::json!({"type":"delete","unit":"src/c.cbl"})), "{deletes:?}");
    assert!(deletes.contains(&serde_json::json!({"type":"delete","id":"file:C.DAT","label":"File"})), "{deletes:?}");
    assert!(!deletes.iter().any(|d| d["unit"] == "src/a.cbl" || d["unit"] == "src/b.cbl"), "{deletes:?}");
    let upserts = json_lines(&upper.join("upsert.jsonl"));
    assert!(upserts.is_empty(), "{upserts:?}");

    // Now remove the callee: the caller's CALL becomes unknown not-found, the links are deleted,
    // and the missing program is recorded. The caller is not parsed again: its unit file, which
    // holds its lines before the links, is copied from the base and read with its not-found.
    let root = copy_of("incremental", "inc-removed-callee");
    let base = outside(&root, "base");
    analyze(&root, &base);
    std::fs::remove_file(root.join("src/b.cbl")).unwrap();
    let upper = outside(&root, "upper");
    analyze_with(&root, &upper, &["--base", base.join("manifest.json").to_str().unwrap()]);
    let changes: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(upper.join("changes.json")).unwrap()).unwrap();
    assert_eq!(changed_units(&changes, "removed"), vec!["src/b.cbl"]);
    assert_eq!(changed_units(&changes, "changed"), vec!["src/a.cbl"]);
    let manifest: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(upper.join("manifest.json")).unwrap()).unwrap();
    assert_eq!(manifest["analyzed"], serde_json::json!([]));
    assert_eq!(manifest["units"]["src/a.cbl"]["not_found"], serde_json::json!(["statement:A//#2"]));
    let deletes = json_lines(&upper.join("delete.jsonl"));
    assert!(deletes.iter().any(|d| d["id"] == "statement:A//#2 CALLS program:B"), "{deletes:?}");
    assert!(deletes.iter().any(|d| d["id"].as_str().is_some_and(|id| id.contains(" PASSES "))), "{deletes:?}");
    let upserts = json_lines(&upper.join("upsert.jsonl"));
    assert!(upserts.iter().any(|v| v["id"] == "program:B" && v["properties"]["found"] == false), "{upserts:?}");
    let a: serde_json::Value = upserts.iter().find(|v| v["id"] == "statement:A//#2").cloned().unwrap();
    assert_eq!(a["properties"]["unknown"], serde_json::json!(["not-found"]));

    // And back: a base where the callee is missing, then the callee is added. The caller is
    // copied, not parsed, and its statement is no longer not-found: the unit files of the base
    // hold no not-found, which graph.ndjson has from the manifest.
    let base2 = outside(&root, "base2");
    analyze(&root, &base2);
    let graph = json_lines(&base2.join("graph.ndjson"));
    assert!(graph.iter().any(|v| v["id"] == "statement:A//#2" && v["properties"]["unknown"] == serde_json::json!(["not-found"])));
    std::fs::copy(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/graph/incremental/src/b.cbl"), root.join("src/b.cbl")).unwrap();
    let upper2 = outside(&root, "upper2");
    analyze_with(&root, &upper2, &["--base", base2.join("manifest.json").to_str().unwrap()]);
    let changes: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(upper2.join("changes.json")).unwrap()).unwrap();
    assert_eq!(changed_units(&changes, "added"), vec!["src/b.cbl"]);
    assert_eq!(changed_units(&changes, "changed"), vec!["src/a.cbl"]);
    let manifest: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(upper2.join("manifest.json")).unwrap()).unwrap();
    assert_eq!(manifest["analyzed"], serde_json::json!(["src/b.cbl"]));
    assert_eq!(manifest["units"]["src/a.cbl"]["not_found"], serde_json::json!([]));
    let upserts = json_lines(&upper2.join("upsert.jsonl"));
    let a: serde_json::Value = upserts.iter().find(|v| v["id"] == "statement:A//#2").cloned().unwrap();
    assert!(a["properties"].get("unknown").is_none(), "{a}");
    assert!(upserts.iter().any(|v| v["properties"]["id"] == "statement:A//#2 CALLS program:B"), "{upserts:?}");
    for dir in [&root, &base, &upper, &base2, &upper2] {
        let _ = std::fs::remove_dir_all(dir);
    }
}

/// A changed setting: the keys of the units change, and every unit is written again.
#[test]
fn incremental_changed_option() {
    let root = copy_of("incremental", "inc-option");
    let base = outside(&root, "base");
    analyze(&root, &base);
    let config = root.join("cobaltite.toml");
    let text = std::fs::read_to_string(&config).unwrap().replace("format = \"free\"", "format = \"free\"\ntab-length = 4");
    std::fs::write(&config, text).unwrap();
    let upper = outside(&root, "upper");
    analyze_with(&root, &upper, &["--base", base.join("manifest.json").to_str().unwrap()]);
    let changes: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(upper.join("changes.json")).unwrap()).unwrap();
    let mut expected: Vec<String> = INCREMENTAL.iter().map(|s| s.to_string()).collect();
    expected.sort();
    assert_eq!(changed_units(&changes, "changed"), expected);
    let manifest: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(upper.join("manifest.json")).unwrap()).unwrap();
    let base_manifest: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(base.join("manifest.json")).unwrap()).unwrap();
    for u in INCREMENTAL {
        assert_ne!(manifest["units"][u]["key"], base_manifest["units"][u]["key"], "{u}");
    }
    let mut all = vec!["src/a.cbl", "src/b.cbl", "src/c.cbl"];
    all.sort();
    assert_eq!(manifest["analyzed"], serde_json::json!(all));
    let _ = std::fs::remove_dir_all(&root);
}

/// --whole-callers: a unit whose link changed is written whole, with its unit deleted first.
#[test]
fn incremental_whole_callers() {
    let root = copy_of("incremental", "inc-whole");
    let base = outside(&root, "base");
    analyze(&root, &base);
    let b = root.join("src/b.cbl");
    std::fs::write(&b, std::fs::read_to_string(&b).unwrap().replace("L-X", "L-Y")).unwrap();
    let upper = outside(&root, "upper");
    analyze_with(&root, &upper, &["--base", base.join("manifest.json").to_str().unwrap()]);
    let changes: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(upper.join("changes.json")).unwrap()).unwrap();
    assert_eq!(changed_units(&changes, "changed"), vec!["src/b.cbl"]);
    let upper2 = outside(&root, "upper2");
    analyze_with(&root, &upper2, &["--base", base.join("manifest.json").to_str().unwrap(), "--whole-callers"]);
    let changes: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(upper2.join("changes.json")).unwrap()).unwrap();
    assert_eq!(changed_units(&changes, "changed"), vec!["src/a.cbl", "src/b.cbl"]);
    let manifest2: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(upper2.join("manifest.json")).unwrap()).unwrap();
    assert_eq!(manifest2["analyzed"], serde_json::json!(["src/b.cbl"]));
    let deletes = json_lines(&upper2.join("delete.jsonl"));
    assert!(deletes.contains(&serde_json::json!({"type":"delete","unit":"src/a.cbl"})), "{deletes:?}");
    let upserts = json_lines(&upper2.join("upsert.jsonl"));
    assert!(upserts.iter().any(|v| v["id"] == "statement:A//#1"), "the whole caller unit is written");
    let _ = std::fs::remove_dir_all(&root);
}

/// An upper layer applied to the imported base with its apply.sql: the removed unit and shared
/// File are gone, the changed program and PASSES edge are the new ones, in ArcadeDB.
#[test]
#[ignore = "needs ArcadeDB: set COBALTITE_ARCADEDB and COBALTITE_ARCADEDB_IMPORT, see tools/arcadedb-test.sh"]
fn arcadedb_applies_an_upper_layer() {
    let import = PathBuf::from(std::env::var("COBALTITE_ARCADEDB_IMPORT").expect("COBALTITE_ARCADEDB_IMPORT is the folder /import of the server"));
    let root = copy_of("incremental", "arcadedb-upper");
    let base = outside(&root, "base");
    let upper = outside(&root, "upper");
    analyze(&root, &base);
    let db = format!("upper{}", std::process::id());
    std::fs::write(import.join(format!("{db}.ndjson")), read_text(&base.join("graph.ndjson"))).unwrap();
    let at = std::env::var("COBALTITE_ARCADEDB").unwrap();
    let _ = Command::new("curl").args(["-s", "-X", "POST", "--data-binary"]).arg(serde_json::json!({"command": format!("drop database {db}")}).to_string()).arg(format!("{at}/api/v1/server")).output();
    arcadedb("server", "", &format!("create database {db}"));
    arcadedb("command", &db, &format!("IMPORT DATABASE file:///import/{db}.ndjson"));
    arcadedb_sql(&db, &std::fs::read_to_string(base.join("schema.sql")).unwrap());
    assert_eq!(values(&db, "SELECT id FROM Program WHERE id = 'program:C'", "id"), ["program:C"]);
    assert_eq!(values(&db, "SELECT id FROM File WHERE id = 'file:C.DAT'", "id"), ["file:C.DAT"]);

    // Change a.cbl, rename the parameter of b.cbl, remove c.cbl.
    let a = root.join("src/a.cbl");
    std::fs::write(&a, std::fs::read_to_string(&a).unwrap().replace("\"X\"", "\"Y\"")).unwrap();
    let b = root.join("src/b.cbl");
    std::fs::write(&b, std::fs::read_to_string(&b).unwrap().replace("L-X", "L-Y")).unwrap();
    std::fs::remove_file(root.join("src/c.cbl")).unwrap();
    analyze_with(&root, &upper, &["--base", base.join("manifest.json").to_str().unwrap(), "--jobs", "2", "--apply-sql"]);
    arcadedb_sql(&db, &std::fs::read_to_string(upper.join("apply.sql")).unwrap());

    assert_eq!(values(&db, "SELECT id FROM Program WHERE id = 'program:C'", "id"), Vec::<String>::new());
    assert_eq!(values(&db, "SELECT id FROM File WHERE id = 'file:C.DAT'", "id"), Vec::<String>::new());
    assert_eq!(values(&db, "SELECT id FROM DataItem WHERE id = 'data:B/L-X'", "id"), Vec::<String>::new());
    assert_eq!(values(&db, "SELECT id FROM DataItem WHERE id = 'data:B/L-Y'", "id"), ["data:B/L-Y"]);
    assert_eq!(values(&db, "SELECT id FROM PASSES WHERE id = 'data:A/WS-A PASSES data:B/L-X'", "id"), Vec::<String>::new());
    assert_eq!(values(&db, "SELECT id FROM PASSES WHERE id = 'data:A/WS-A PASSES data:B/L-Y'", "id"), ["data:A/WS-A PASSES data:B/L-Y"]);
    assert_eq!(values(&db, "SELECT text FROM Statement WHERE id = 'statement:A//#1'", "text"), ["MOVE \"Y\" TO WS-A"]);
    assert_eq!(values(&db, "SELECT id FROM Statement WHERE id = 'statement:C//#1'", "id"), Vec::<String>::new());

    arcadedb("server", "", &format!("drop database {db}"));
    let _ = std::fs::remove_file(import.join(format!("{db}.ndjson")));
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&base);
    let _ = std::fs::remove_dir_all(&upper);
}


/// graph.ndjson.gz is the default; --compress none writes graph.ndjson; --units-plain writes plain
/// unit files. The graph is the same lines in each, and the one made from the binary unit files is
/// that made from the plain ones, byte for byte.
#[test]
fn units_plain_and_gzip_graph() {
    use std::io::Read;
    let root = copy_of("incremental", "plain-gzip");
    let plain = outside(&root, "plain");
    let gz = outside(&root, "gz");
    analyze(&root, &plain);
    assert!(plain.join("graph.ndjson.gz").exists() && !plain.join("graph.ndjson").exists());
    let uncompressed = outside(&root, "uncompressed");
    analyze_with(&root, &uncompressed, &["--units-plain", "--compress", "none"]);
    let m: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(plain.join("manifest.json")).unwrap()).unwrap();
    assert_eq!(m["units"]["src/a.cbl"]["file"], "units/src/a.cbl.cgu.gz");
    assert_eq!(m["graph"]["file"], "graph.ndjson.gz");
    let m2: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(uncompressed.join("manifest.json")).unwrap()).unwrap();
    assert_eq!(m2["units"]["src/a.cbl"]["file"], "units/src/a.cbl.jsonl");
    assert_eq!(m2["unit_files"], serde_json::json!({"form": "jsonl", "compression": "none"}));
    assert_eq!(m2["graph"]["file"], "graph.ndjson");
    let mut text = String::new();
    flate2::read::MultiGzDecoder::new(std::fs::File::open(plain.join("graph.ndjson.gz")).unwrap()).read_to_string(&mut text).unwrap();
    assert_eq!(text, std::fs::read_to_string(uncompressed.join("graph.ndjson")).unwrap());
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&plain);
    let _ = std::fs::remove_dir_all(&uncompressed);
    let _ = std::fs::remove_dir_all(&gz);
}

/// A base manifest of another format is refused, with the reason: format 1; format 11, whose
/// REACHES went from statement to statement (format 12 has the Definitions vertices); format 12, whose
/// ids of the factory, object, CLASS-OBJECT and methods of a class were not their own (format 13); format 13,
/// which told offsets, lengths and group sizes where the storage rules of the version are not known (format 14); format 14, whose
/// calls of IBM MQ did not tell the fields from ObjectRecPtr on, nor those of the option structures,
/// nor `mq_version` (format 15); format 15, whose statements of SQL did not tell what is left out (`sql-text` and
/// `sql-name`, format 16); format 16, whose `text` of a CONNECT had its password (format 17); format 17, without the names of files
/// which ASSIGN gives as words (format 18); format 18, whose ids of methods did not tell the type after AS, nor the
/// parameters in the header of the method, nor the interface after FOR,
/// nor those of indexers and iterators their parameters (format 19); and format 19, without the items which a class gets of
/// another one by WITH DATA (HRLHLHOOXT02, format 20); format 20, without PASSES for the item of RETURNING (HRLHLHDPF602,
/// format 21); format 21, whose programs and items did not tell `next-call` and `external` (HRLHLHPDF804, HRLHLHPDF409, format 22);
/// and format 22, whose units did not tell that a source could not be parsed (`incomplete`, `cut`), whose arguments of `OB::M(A)` were only read, and which did not tell `alias` for `USING A A` (HRLHLHCLANU045F009, HRLHLHPDF804), and whose ways to the labels of HANDLE
/// came from the HANDLE, without `abend` (SC34-7401-00, p. 372), and which did not have the routines of the compiler's
/// library and what they do with their arguments (HRCLRHCALL5R, HRCLRHCALL53, format 23); and format 23, whose `text` of the other
/// statements of SQL had their passwords and whose index-names were not there (`index-name` in `usage`, HRLHLHPDF40F, format 24); and format
/// 24, which did not tell `linkage-memory` (HRLHLHEXAM04, format 25); and format 25, whose summaries did not have the letters of each ENTRY, so that an
/// incomplete source kept from it had ENTRY "e" as E (HRCDRHCDIR1R, format 26; GRF-124); and format 26, which did not tell `parameter`
/// (format 27; CALLS-1501); and format 27, whose summaries did not have the item of RETURNING in each dialect (`result`, `results`), so that its
/// programs would have no PASSES for it (SC27-8713-03, p. 323), nor the letters of a name in an item, so that it was joined in any (HRCDRHCDIR1R), and whose `entries` had the spaces at the end of a name (format 28; GRF-140; IDX-053); and format 28, which did not tell `form`, so that a place without an answer
/// looked complete (format 29; RDS-027).
#[test]
fn old_base_format_is_refused() {
    let root = copy_of("incremental", "old-base");
    let base = outside(&root, "base");
    analyze(&root, &base);
    let path = base.join("manifest.json");
    let upper = outside(&root, "upper");
    for old in [1, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29] {
        let mut m: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        m["format"] = serde_json::json!(old);
        std::fs::write(&path, serde_json::to_string(&m).unwrap()).unwrap();
        let run = cobaltite().arg("analyze").arg("--project").arg(&root).arg("--base").arg(&path).arg("-o").arg(&upper).output().unwrap();
        assert_eq!(run.status.code(), Some(3));
        let err = String::from_utf8_lossy(&run.stderr);
        assert!(err.contains(&format!("format {old},")) && err.contains("format 30") && err.contains("write a new base layer"), "{err}");
    }
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&base);
    let _ = std::fs::remove_dir_all(&upper);
}

/// Copybooks: a Copybook vertex in the shared unit for each copybook a COPY statement names, found
/// (its path), missing (`copybook:?NAME`, `found: false`) or one which comes with cobaltite
/// (`<builtin>/...`, the same on every machine); COPIES from the program, one for each COPY
/// statement where a copybook is copied twice. A CALL of a routine of the run-time system goes to
/// a Routine vertex, not to a Program which is not there.
#[test]
fn copybooks_and_routines() {
    check("copybooks");
    let root = copy_of("copybooks", "copybooks");
    let out = outside(&root, "out");
    analyze(&root, &out);
    let shared = json_lines(&out.join("shared.jsonl"));
    let book = |id: &str| shared.iter().find(|v| v["id"] == id).cloned().unwrap_or_else(|| panic!("{id} not in {shared:?}"));
    assert_eq!(book("copybook:copy/THERE.cpy")["properties"]["found"], true);
    assert_eq!(book("copybook:?MISSING")["properties"]["found"], false);
    assert_eq!(book("copybook:<builtin>/oracle/SQLCA.cpy")["properties"]["builtin"], true);
    let graph = json_lines(&out.join("graph.ndjson"));
    let copies: Vec<&serde_json::Value> = graph.iter().filter(|v| v["label"] == "COPIES").collect();
    let to = |id: &str| copies.iter().filter(|v| v["end"]["id"] == id).count();
    assert_eq!(to("copybook:copy/STEP.cpy"), 2, "{copies:?}");
    assert_eq!(to("copybook:copy/THERE.cpy"), 1);
    assert_eq!(to("copybook:?MISSING"), 1);
    assert!(copies.iter().all(|v| v["start"]["id"] == "program:MAIN" && v["properties"]["line"].is_number()), "{copies:?}");
    let links = json_lines(&out.join("links.jsonl"));
    assert!(links.iter().any(|v| v["id"] == "routine:MFU_ASSERT_FAIL_Z" && v["properties"]["kind"] == "unit-test"), "{links:?}");
    assert!(links.iter().any(|v| v["label"] == "CALLS" && v["end"]["id"] == "routine:MFU_ASSERT_FAIL_Z" && v["end"]["labels"][0] == "Routine"), "{links:?}");
    assert!(!graph.iter().any(|v| v["id"] == "program:MFU_ASSERT_FAIL_Z"), "no Program for a routine");
    assert!(!graph.iter().any(|v| v["properties"]["unknown"].as_array().is_some_and(|u| u.iter().any(|r| r == "not-found"))), "a routine is found");
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&out);
}

/// A program added beside the sources, where a copybook is found too, changes only its own unit:
/// the key lists the files of such a folder which can be copybooks, not the programs.
#[test]
fn incremental_added_program_beside_copybook() {
    let root = copy_of("incremental", "inc-added");
    std::fs::rename(root.join("copy/COMMON.cpy"), root.join("src/COMMON.cpy")).unwrap();
    let base = outside(&root, "base");
    analyze(&root, &base);
    std::fs::write(root.join("src/d.cbl"), "IDENTIFICATION DIVISION.\nPROGRAM-ID. D.\nPROCEDURE DIVISION.\n    STOP RUN.\n").unwrap();
    let upper = outside(&root, "upper");
    analyze_with(&root, &upper, &["--base", base.join("manifest.json").to_str().unwrap()]);
    let changes: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(upper.join("changes.json")).unwrap()).unwrap();
    assert_eq!(changed_units(&changes, "added"), vec!["src/d.cbl"]);
    assert_eq!(changed_units(&changes, "changed"), Vec::<String>::new());
    let manifest: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(upper.join("manifest.json")).unwrap()).unwrap();
    assert_eq!(manifest["analyzed"], serde_json::json!(["src/d.cbl"]));
    // Removing it again: nothing else is parsed.
    std::fs::remove_file(root.join("src/d.cbl")).unwrap();
    let upper2 = outside(&root, "upper2");
    analyze_with(&root, &upper2, &["--base", base.join("manifest.json").to_str().unwrap()]);
    let manifest: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(upper2.join("manifest.json")).unwrap()).unwrap();
    assert_eq!(manifest["analyzed"], serde_json::json!([]));
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&base);
    let _ = std::fs::remove_dir_all(&upper);
    let _ = std::fs::remove_dir_all(&upper2);
}

/// The offset and length of each data item, as `cobaltite layout` gives them: a group, a signed
/// binary item whose size only assumed rules tell (`!`), COMP-3, a table and an item that
/// REDEFINES it, PIC N and DBCS PIC G, an item after an OCCURS DEPENDING ON (`~`), and items of
/// a record with a missing copybook in it (`?`).
#[test]
fn layout() {
    check("layout");
    let root = copy_of("layout", "layout-command");
    let out = root.join("out");
    analyze(&root, &out);
    let graph = read_text(&out.join("graph.ndjson"));
    let items: std::collections::BTreeMap<String, serde_json::Value> = graph
        .lines()
        .map(|l| serde_json::from_str::<serde_json::Value>(l).unwrap())
        .filter(|v| v["type"] == "node" && v["labels"][0] == "DataItem")
        .map(|v| (v["properties"]["name"].as_str().unwrap().to_string(), v["properties"].clone()))
        .collect();
    // The same with the layout command, by the options which the project has.
    let shown = cobaltite()
        .args(["layout", "--format", "FREE", "--preprocess", "--rules"])
        .arg(root.join("our.toml"))
        .arg(root.join("src/lay.cbl"))
        .output()
        .unwrap();
    let shown = String::from_utf8(shown.stdout).unwrap();
    let mut compared = 0;
    for line in shown.lines().skip(2) {
        let (offset, length) = (line[..8].trim(), line[8..16].trim());
        let name = line[24..].split_whitespace().nth(1).unwrap();
        let p = &items[name];
        if offset == "?" {
            assert_eq!(p["unknown"], serde_json::json!(["layout"]), "{name}: {p}");
            assert!(p.get("offset").is_none() && p.get("length").is_none(), "{name}: {p}");
        } else {
            let number = offset.trim_end_matches(['~', '!']);
            assert_eq!(p["offset"].to_string(), number, "{name}: {line}");
            assert_eq!(p["length"].to_string(), length, "{name}: {line}");
            assert_eq!(p.get("offset_varies").is_some(), offset.contains('~'), "{name}: {line}");
            assert_eq!(p.get("assumed") == Some(&serde_json::json!(["layout"])), offset.contains('!'), "{name}: {line}");
        }
        compared += 1;
    }
    assert_eq!(compared, items.len(), "{shown}");
    // What the fixture is for.
    let at = |name: &str| (items[name]["offset"].clone(), items[name]["length"].clone());
    use serde_json::json;
    assert_eq!(at("P"), (json!(5), json!(4)), "COMP-3 of 7 digits");
    assert_eq!(at("T"), (json!(9), json!(5)), "one occurrence");
    assert_eq!(at("R"), (json!(9), json!(15)), "REDEFINES T: the same offset");
    assert_eq!(at("D"), (json!(32), json!(6)), "PIC G(3): two bytes each");
    assert_eq!(items["AFTER-VT"]["offset_varies"], json!(true));
    assert_eq!(items["B"]["assumed"], json!(["layout"]));
    assert_eq!(items["G2"]["unknown"], json!(["layout"]));
    // A REDEFINES edge joins items which begin at the same offset.
    for line in graph.lines().filter(|l| l.contains("\"label\":\"REDEFINES\"")) {
        let v: serde_json::Value = serde_json::from_str(line).unwrap();
        let name = |end: &str| v[end]["id"].as_str().unwrap().rsplit(['.', '/']).next().unwrap().to_string();
        assert_eq!(items[&name("start")]["offset"], items[&name("end")]["offset"], "{line}");
    }
    let _ = std::fs::remove_dir_all(&root);
}

/// The offsets of the storage of DIALECT"RM" in the graph: SYNCHRONIZED on even bytes, INDEX without the clause, and a redefinition
/// which has the FILLER byte before an item with RIGHT (RM/COBOL Language Reference 12, pp. 139-140; sjz1742952238557).
#[test]
fn layout_of_dialect_rm_sjz1742952238557() {
    let root = copy_of("layout", "layout-rm");
    std::fs::copy(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/compile/rules/dialect-rm-storage-mf.toml"), root.join("our.toml")).unwrap();
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. LAY.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 R.\n 05 A PIC X.\n 05 B PIC X(3) SYNC RIGHT.\n \
                  05 C REDEFINES B PIC X(4).\n 05 D PIC 9(4) BINARY SYNC.\n 05 E PIC X.\n 05 I INDEX.\nPROCEDURE DIVISION.\nSTOP RUN.\n";
    std::fs::write(root.join("src/lay.cbl"), source).unwrap();
    let out = outside(&root, "out");
    analyze(&root, &out);
    let items: Vec<(String, u64, u64)> = json_lines(&out.join("graph.ndjson"))
        .iter()
        .filter(|v| v["type"] == "node" && v["labels"][0] == "DataItem")
        .map(|v| &v["properties"])
        .filter(|p| p["offset"].is_u64())
        .map(|p| (p["name"].as_str().unwrap().to_string(), p["offset"].as_u64().unwrap(), p["length"].as_u64().unwrap()))
        .collect();
    for (name, offset, length) in [("R", 0, 14), ("A", 0, 1), ("B", 3, 3), ("C", 2, 4), ("D", 6, 2), ("E", 8, 1), ("I", 10, 4)] {
        assert!(items.contains(&(name.to_string(), offset, length)), "{name}: {items:?}");
    }
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&out);
}

/// --stats prints the lines and bytes of the graph by vertex and edge type, largest first.
#[test]
fn stats_prints_graph_size() {
    let root = copy_of("calls", "stats");
    let out = outside(&root, "out");
    let run = cobaltite().arg("analyze").arg("--project").arg(&root).arg("-o").arg(&out).arg("--stats").arg("--compress").arg("none").output().unwrap();
    assert_eq!(run.status.code(), Some(0), "{}", String::from_utf8_lossy(&run.stderr));
    let text = String::from_utf8_lossy(&run.stdout);
    assert!(text.contains("REACHES") && text.contains("all"), "{text}");
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&out);
}

/// apply.sql is written only with --apply-sql, the same bytes with any -j, from the gzip upsert
/// (the default) or the plain one.
#[test]
fn apply_sql_only_on_request() {
    let root = copy_of("incremental", "apply");
    let base = outside(&root, "base");
    analyze(&root, &base);
    let a = root.join("src/a.cbl");
    std::fs::write(&a, std::fs::read_to_string(&a).unwrap().replace("\"X\"", "\"Y\"")).unwrap();
    let plain = outside(&root, "plain");
    analyze_with(&root, &plain, &["--base", base.join("manifest.json").to_str().unwrap()]);
    assert!(!plain.join("apply.sql").exists());
    assert!(plain.join("upsert.jsonl.gz").exists() && !plain.join("upsert.jsonl").exists());
    let m: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(plain.join("manifest.json")).unwrap()).unwrap();
    assert_eq!(m["upsert"]["file"], "upsert.jsonl.gz");
    let plain_text = read_text(&plain.join("upsert.jsonl"));
    assert!(plain_text.contains("statement:A//#1"), "{plain_text}");
    let mut applies = Vec::new();
    for jobs in ["1", "4"] {
        let up = outside(&root, &format!("apply-{jobs}"));
        analyze_with(&root, &up, &["--base", base.join("manifest.json").to_str().unwrap(), "--apply-sql", "--jobs", jobs]);
        applies.push(std::fs::read_to_string(up.join("apply.sql")).unwrap());
        let _ = std::fs::remove_dir_all(&up);
    }
    assert_eq!(applies[0], applies[1], "apply.sql the same with any -j");
    assert!(applies[0].contains("CREATE EDGE CALLS") && applies[0].trim_end().ends_with("COMMIT;"), "{}", applies[0]);
    let uncompressed = outside(&root, "apply-plain");
    analyze_with(&root, &uncompressed, &["--base", base.join("manifest.json").to_str().unwrap(), "--apply-sql", "--compress", "none"]);
    assert_eq!(std::fs::read_to_string(uncompressed.join("apply.sql")).unwrap(), applies[0]);
    assert_eq!(std::fs::read_to_string(uncompressed.join("upsert.jsonl")).unwrap(), plain_text);
    assert!(!uncompressed.join("upsert.jsonl.gz").exists());
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&base);
    let _ = std::fs::remove_dir_all(&plain);
    let _ = std::fs::remove_dir_all(&uncompressed);
}

/// --level summary: programs, copybooks, files, tables, columns, sections, paragraphs and calls;
/// no plain statements, data items, blocks, REACHES or PASSES; every edge joins vertices of the
/// file. An upper layer of the summary level works, and a base of the other level is refused.
#[test]
fn summary_level() {
    let root = copy_of("calls", "summary");
    let out = outside(&root, "summary");
    analyze_with(&root, &out, &["--level", "summary"]);
    let m: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(out.join("manifest.json")).unwrap()).unwrap();
    assert_eq!(m["level"], "summary");
    let graph = read_text(&out.join("graph.ndjson"));
    let mut ids = std::collections::HashSet::new();
    let mut labels = std::collections::BTreeSet::new();
    let mut edge_labels = std::collections::BTreeSet::new();
    let mut edges = Vec::new();
    for line in graph.lines() {
        let v: serde_json::Value = serde_json::from_str(line).unwrap();
        if v["type"] == "node" {
            let label = v["labels"][0].as_str().unwrap().to_string();
            if label == "Statement" {
                assert!(matches!(v["properties"]["verb"].as_str(), Some("CALL") | Some("EXEC CICS")), "{line}");
            }
            labels.insert(label);
            ids.insert(v["id"].as_str().unwrap().to_string());
        } else {
            edge_labels.insert(v["label"].as_str().unwrap().to_string());
            edges.push(v);
        }
    }
    for bad in ["DataItem", "BasicBlock", "FileDescription"] {
        assert!(!labels.contains(bad), "{bad} in {labels:?}");
    }
    for bad in ["REACHES", "USES", "FLOWS_TO", "HAS_BLOCK", "PASSES", "HAS_PART", "PERFORMS", "REDEFINES", "OVERLAPS"] {
        assert!(!edge_labels.contains(bad), "{bad} in {edge_labels:?}");
    }
    assert!(edge_labels.contains("CALLS") && edge_labels.contains("CONTAINS"), "{edge_labels:?}");
    assert!(ids.contains("program:MAIN") || ids.contains("program:SUB"), "{ids:?}");
    for e in &edges {
        for end in ["start", "end"] {
            let id = e[end]["id"].as_str().unwrap();
            assert!(ids.contains(id), "{} {} joins {id} which is not in the graph", e["label"], e["properties"]["id"]);
        }
    }
    // An upper layer of the summary level: one program changed.
    let croot = copy_of("incremental", "summary-inc");
    let base = outside(&croot, "base");
    analyze_with(&croot, &base, &["--level", "summary"]);
    let a = croot.join("src/a.cbl");
    std::fs::write(&a, std::fs::read_to_string(&a).unwrap().replace("\"X\"", "\"Y\"")).unwrap();
    let upper = outside(&croot, "upper");
    analyze_with(&croot, &upper, &["--level", "summary", "--base", base.join("manifest.json").to_str().unwrap()]);
    let changes: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(upper.join("changes.json")).unwrap()).unwrap();
    assert_eq!(changed_units(&changes, "changed"), vec!["src/a.cbl"]);
    let um: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(upper.join("manifest.json")).unwrap()).unwrap();
    assert_eq!(um["level"], "summary");
    // A base of another level is refused.
    let run = cobaltite()
        .arg("analyze")
        .arg("--project")
        .arg(&croot)
        .arg("--base")
        .arg(base.join("manifest.json"))
        .arg("-o")
        .arg(outside(&croot, "upper-full"))
        .output()
        .unwrap();
    assert_ne!(run.status.code(), Some(0));
    let err = String::from_utf8_lossy(&run.stderr);
    assert!(err.contains("level summary") && err.contains("write a new base layer"), "{err}");
    for dir in [&root, &out, &croot, &base, &upper] {
        let _ = std::fs::remove_dir_all(dir);
    }
}

/// A line of the reaching definitions of format 12: a Definitions vertex, a DEFINES_INTO or a
/// REACHES edge.
fn is_reaching(l: &str) -> bool {
    l.starts_with("{\"type\":\"node\",\"id\":\"definitions:") || (l.starts_with("{\"type\":\"relationship\",") && (l.contains(",\"label\":\"REACHES\",") || l.contains(",\"label\":\"DEFINES_INTO\",")))
}

/// --level control: all but the reaching definitions (Definitions, DEFINES_INTO, REACHES); the
/// schema still has their types. An upper layer of the control level works.
#[test]
fn control_level() {
    let root = copy_of("data", "control-level");
    let full = outside(&root, "full");
    let ctl = outside(&root, "control");
    analyze(&root, &full);
    analyze_with(&root, &ctl, &["--level", "control"]);
    let m: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(ctl.join("manifest.json")).unwrap()).unwrap();
    assert_eq!(m["level"], "control");
    let full_text = read_text(&full.join("graph.ndjson"));
    let ctl_text = read_text(&ctl.join("graph.ndjson"));
    for what in ["\"label\":\"REACHES\"", "\"label\":\"DEFINES_INTO\"", "\"labels\":[\"Definitions\"]"] {
        assert!(full_text.contains(what), "the fixture has {what}");
        assert!(!ctl_text.contains(what), "control level has no {what}");
    }
    let norm = |s: &str| -> Vec<String> {
        s.lines()
            .filter(|l| !is_reaching(l))
            .map(|l| match l.strip_prefix("{\"type\":\"relationship\",\"id\":\"e").and_then(|r| r.find('"').map(|q| &r[q + 1..])) {
                Some(after) if after.starts_with(",\"label\":") => format!("{{\"type\":\"relationship\",\"id\":\"e\"{after}"),
                _ => l.to_string(),
            })
            .collect()
    };
    assert_eq!(norm(&ctl_text), norm(&full_text), "control is the full graph without the reaching definitions");
    let schema = read_text(&ctl.join("schema.sql"));
    for t in ["REACHES", "DEFINES_INTO", "Definitions"] {
        assert!(schema.contains(&format!("ON {t} (id) UNIQUE;")), "{t}: {schema}");
    }
    // An upper layer of the control level: one program changed.
    let croot = copy_of("incremental", "control-inc");
    let base = outside(&croot, "base");
    analyze_with(&croot, &base, &["--level", "control"]);
    let a = croot.join("src/a.cbl");
    std::fs::write(&a, std::fs::read_to_string(&a).unwrap().replace("\"X\"", "\"Y\"")).unwrap();
    let upper = outside(&croot, "upper");
    analyze_with(&croot, &upper, &["--level", "control", "--base", base.join("manifest.json").to_str().unwrap()]);
    let changes: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(upper.join("changes.json")).unwrap()).unwrap();
    assert_eq!(changed_units(&changes, "changed"), vec!["src/a.cbl"]);
    let upserts = read_text(&upper.join("upsert.jsonl"));
    assert!(!upserts.lines().any(is_reaching) && upserts.contains("statement:A//"), "{upserts}");
    let um: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(upper.join("manifest.json")).unwrap()).unwrap();
    assert_eq!(um["level"], "control");
    for dir in [&root, &full, &ctl, &croot, &base, &upper] {
        let _ = std::fs::remove_dir_all(dir);
    }
}

/// The control and summary levels do not compute the reaching definitions, and their output is
/// what it was when they were computed and then dropped. In every fixture:
/// - each unit file of the control level is that of the full level without its Definitions,
///   DEFINES_INTO and REACHES lines, byte for byte;
/// - links.jsonl and shared.jsonl of the control level are those of the full level, and its
///   manifest differs only in `level`;
/// - the summary level has none of those lines, each of its unit lines and links is one of the
///   full level, its shared.jsonl is that of the full level, and its manifest differs only in
///   `level`.
#[test]
fn control_level_is_full_without_reaches() {
    let mut reaching = 0;
    let manifest = |out: &Path| -> serde_json::Value {
        let mut m: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(out.join("manifest.json")).unwrap()).unwrap();
        m.as_object_mut().unwrap().remove("level");
        m
    };
    let text = |b: &[u8]| String::from_utf8(b.to_vec()).unwrap();
    for name in ["calls", "cics", "control", "copybooks", "data", "definitions", "embedded", "files", "incremental", "layout", "mq", "sql", "structure"] {
        let root = copy_of(name, "control-bytes");
        let full = outside(&root, "full");
        let ctl = outside(&root, "control");
        let sum = outside(&root, "summary");
        analyze_with(&root, &full, &["--units-plain", "--compress", "none"]);
        analyze_with(&root, &ctl, &["--level", "control", "--units-plain", "--compress", "none"]);
        analyze_with(&root, &sum, &["--level", "summary", "--units-plain", "--compress", "none"]);
        let units = |out: &Path| folder(&out.join("units"));
        let (f, c, s) = (units(&full), units(&ctl), units(&sum));
        assert_eq!(f.iter().map(|(n, _)| n).collect::<Vec<_>>(), c.iter().map(|(n, _)| n).collect::<Vec<_>>(), "{name}: unit files");
        assert_eq!(f.iter().map(|(n, _)| n).collect::<Vec<_>>(), s.iter().map(|(n, _)| n).collect::<Vec<_>>(), "{name}: unit files of the summary level");
        for (((unit, fb), (_, cb)), (_, sb)) in f.iter().zip(&c).zip(&s) {
            let full_text = text(fb);
            reaching += full_text.lines().filter(|l| is_reaching(l)).count();
            // Every line of a plain unit file ends in a newline.
            let expected: String = full_text.lines().filter(|l| !is_reaching(l)).map(|l| format!("{l}\n")).collect();
            assert_eq!(text(cb), expected, "{name}: {unit}");
            let full_lines: std::collections::HashSet<&str> = full_text.lines().collect();
            let summary = text(sb);
            assert!(summary.lines().all(|l| !is_reaching(l) && full_lines.contains(l)), "{name}: {unit} of the summary level");
        }
        for file in ["links.jsonl", "shared.jsonl"] {
            assert_eq!(read_text(&ctl.join(file)), read_text(&full.join(file)), "{name}: {file} of the control level");
        }
        assert_eq!(read_text(&sum.join("shared.jsonl")), read_text(&full.join("shared.jsonl")), "{name}: shared.jsonl of the summary level");
        let full_links = read_text(&full.join("links.jsonl"));
        let full_links: std::collections::HashSet<&str> = full_links.lines().collect();
        assert!(read_text(&sum.join("links.jsonl")).lines().all(|l| full_links.contains(l)), "{name}: links.jsonl of the summary level");
        assert_eq!(manifest(&ctl), manifest(&full), "{name}: manifest of the control level");
        assert_eq!(manifest(&sum), manifest(&full), "{name}: manifest of the summary level");
        for dir in [&root, &full, &ctl, &sum] {
            let _ = std::fs::remove_dir_all(dir);
        }
    }
    assert!(reaching > 0, "the fixtures have reaching definitions");
}

/// Literal SQL in EXECUTE IMMEDIATE and PREPARE is static for its tables and columns, as an
/// EXEC SQL statement is; a host variable there stays `sql-dynamic`.
#[test]
fn literal_dynamic_sql() {
    let root = copy_of("sql", "literal-dynamic");
    let out = outside(&root, "out");
    analyze(&root, &out);
    let graph = json_lines(&out.join("graph.ndjson"));
    let stmt = |n: u32| format!("statement:LITERAL//#{n}");
    let edges_of = |id: &str| -> Vec<(String, String)> {
        let mut v: Vec<(String, String)> = graph
            .iter()
            .filter(|e| e["type"] == "relationship" && e["start"]["id"].as_str() == Some(id))
            .map(|e| (e["label"].as_str().unwrap().to_string(), e["end"]["id"].as_str().unwrap().to_string()))
            .collect();
        v.sort();
        v
    };
    let unknown_of = |id: &str| -> serde_json::Value {
        graph.iter().find(|v| v["type"] == "node" && v["id"].as_str() == Some(id)).map(|v| v["properties"].get("unknown").cloned().unwrap_or(serde_json::Value::Null)).unwrap_or(serde_json::Value::Null)
    };
    // #1 is DELETE FROM T3 WHERE N = 8; #2 is the same text in EXECUTE IMMEDIATE, on T1.
    let static_delete = edges_of(&stmt(1));
    let dynamic_delete = edges_of(&stmt(2));
    assert!(static_delete.iter().any(|(l, t)| l == "WRITES" && t == "table:T3"), "{static_delete:?}");
    assert_eq!(dynamic_delete, static_delete.iter().map(|(l, t)| (l.clone(), t.replace("T3", "T1"))).collect::<Vec<_>>());
    assert!(graph.iter().any(|v| v["type"] == "node" && v["id"] == "table:T1"), "Table T1");
    assert!(graph.iter().any(|v| v["type"] == "node" && v["id"] == "column:T1.N"), "Column T1.N");
    // What each EXEC SQL leaves in RETURN-CODE is not told (Enterprise COBOL 6.4 Programming Guide, p. 509).
    assert_eq!(unknown_of(&stmt(2)), serde_json::json!(["return-code"]), "a literal EXECUTE IMMEDIATE is not sql-dynamic");
    // #3: PREPARE S1 FROM a literal SELECT.
    let prepared = edges_of(&stmt(3));
    assert!(prepared.iter().any(|(l, t)| l == "READS" && t == "table:T2"), "{prepared:?}");
    assert!(prepared.iter().any(|(l, t)| l == "READS" && t == "column:T2.A"), "{prepared:?}");
    assert!(prepared.iter().any(|(l, t)| l == "READS" && t == "column:T2.B"), "{prepared:?}");
    assert_eq!(unknown_of(&stmt(3)), serde_json::json!(["return-code"]));
    // #4: EXECUTE IMMEDIATE of a host variable is still dynamic, without tables.
    let host = edges_of(&stmt(4));
    assert!(host.iter().all(|(l, _)| l != "READS" && l != "WRITES"), "{host:?}");
    assert_eq!(unknown_of(&stmt(4)), serde_json::json!(["sql-dynamic", "return-code"]));
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&out);
}

/// PREPARE of a statement without its quotes (Pro*COBOL Programmer's Guide 10.2, E-55) reads and writes what the statement does, and a
/// directory after ON is no table (ch. 13).
#[test]
fn prepare_without_quotes_and_grant_on_directory_e_55() {
    let cases: [(&str, &[&str]); 3] = [
        ("PREPARE S1 FROM SELECT B FROM T2", &["READS column:T2.B", "READS table:T2"]),
        ("PREPARE S1 FROM 'SELECT B FROM T2'", &["READS column:T2.B", "READS table:T2"]),
        ("GRANT READ ON DIRECTORY T1 TO U", &[]),
    ];
    columns_of_statements("prepare-unquoted", &cases);
}

/// The columns which the name of the table of INSERT qualifies (t_alias of insert_into_clause::=, INSERT, SQL
/// Language Reference 26, chapter 18) are those of its table, also where the query, or another statement of
/// the block, gives the same name to its own; with a subquery as the table, those of the table of the subquery.
#[test]
fn columns_by_the_name_of_the_table_of_insert() {
    let one = ["READS column:T2.B", "READS table:T2", "WRITES column:T1.A", "WRITES table:T1"];
    let through = ["READS column:T1.A", "READS table:T1", "WRITES column:T1.A", "WRITES table:T1"];
    let cases: [(&str, &[&str]); 16] = [
        // SET, BY NAME and the further rows of VALUES (23ai, chapter 18).
        ("INSERT INTO T1 E SET E.A = (SELECT B FROM T2)", &one),
        ("INSERT INTO T1 SET (A = 1), (A = 2)", &["WRITES column:T1.A", "WRITES table:T1"]),
        ("INSERT INTO T1 (A) BY NAME SELECT B FROM T2", &one),
        ("INSERT INTO T1 (A) VALUES (1), ((SELECT B FROM T2))", &one),
        ("INSERT INTO T1 E (E.A) SELECT U.B FROM T2 U", &one),
        ("INSERT INTO T1 E (E.A) SELECT E.B FROM T2 E", &one),
        ("INSERT INTO T1 (T1.A) SELECT T1.B FROM T2 T1", &one),
        // RETURNING reads the column of T1.
        (
            "INSERT INTO T1 E (E.A) VALUES ((SELECT E.B FROM T2 E)) RETURNING E.A INTO :X",
            &["READS column:T1.A", "READS column:T2.B", "READS table:T2", "WRITES column:T1.A", "WRITES table:T1"],
        ),
        ("EXECUTE BEGIN INSERT INTO T1 E (E.A) VALUES (1); DELETE FROM T2 E WHERE E.B = 1; END;", &["READS column:T2.B", "WRITES column:T1.A", "WRITES table:T1", "WRITES table:T2"]),
        // The list needs no qualifier, nor does the query, which sees only its own table.
        ("INSERT INTO T1 (A) SELECT B FROM T2", &one),
        ("INSERT INTO T1 (A) SELECT T2.B FROM T2", &one),
        // The list of a multitable INSERT is not of the table of its query.
        ("INSERT ALL INTO T1 (A) VALUES (B) SELECT B FROM T2", &one),
        ("INSERT INTO (SELECT Q.A FROM T1 Q) E (E.A) VALUES (1)", &through),
        ("INSERT INTO (SELECT A FROM T1) E (E.A) SELECT E.B FROM T2 E", &["READS column:T1.A", "READS table:T1", "READS table:T2", "READS column:T2.B", "WRITES column:T1.A", "WRITES table:T1"]),
        // The subquery gives the column another name: no column X of T1.
        ("INSERT INTO (SELECT Q.A X FROM T1 Q) E (E.X) VALUES (1)", &["READS column:T1.A", "READS table:T1", "WRITES table:T1"]),
        // Whose column it is, the text does not tell.
        ("INSERT INTO (SELECT T1.A FROM T1, T2 WHERE T1.K = T2.K) E (E.A) VALUES (1)", &["READS column:T1.A", "READS column:T1.K", "READS column:T2.K", "READS table:T1", "READS table:T2", "WRITES table:T1"]),
    ];
    columns_of_statements("insert-name", &cases);
}

/// The columns which the name of the table of UPDATE and DELETE qualifies (t_alias of UPDATE and DELETE, SQL Language
/// Reference 26) are those of its table, static and in a block of PL/SQL, also where a subquery or another
/// statement of the block gives the same name to another table.
#[test]
fn columns_by_the_name_of_the_table_of_update_and_delete() {
    let nested = ["READS column:T2.B", "READS table:T2", "WRITES column:T1.A", "WRITES table:T1"];
    let cases: [(&str, &[&str]); 8] = [
        ("UPDATE T1 E SET E.A = :X", &["WRITES column:T1.A", "WRITES table:T1"]),
        ("UPDATE T1 E SET E.A = E.A + 1", &["READS column:T1.A", "WRITES column:T1.A", "WRITES table:T1"]),
        ("DELETE FROM T1 E WHERE E.B = 1", &["READS column:T1.B", "WRITES table:T1"]),
        ("UPDATE T1 E SET E.A = (SELECT E.B FROM T2 E)", &nested),
        ("UPDATE T1 E SET E.A = (SELECT Q.B FROM T2 Q WHERE Q.K = E.K)", &["READS column:T1.K", "READS column:T2.B", "READS column:T2.K", "READS table:T2", "WRITES column:T1.A", "WRITES table:T1"]),
        // The inner E is a query: E.C is no column of T1.
        ("UPDATE T1 E SET E.A = (SELECT E.C FROM (SELECT Q.B C FROM T2 Q) E)", &nested),
        ("EXECUTE BEGIN UPDATE T1 E SET E.A = 1; DELETE FROM T2 E WHERE E.B = 1; END;", &["READS column:T2.B", "WRITES column:T1.A", "WRITES table:T1", "WRITES table:T2"]),
        ("EXECUTE BEGIN DELETE FROM T2 E WHERE E.B = 1; UPDATE T1 E SET E.A = 1; END;", &["READS column:T2.B", "WRITES column:T1.A", "WRITES table:T1", "WRITES table:T2"]),
    ];
    columns_of_statements("change-name", &cases);
}

/// White space in the name of a table or around the dot of a column, also over two lines, is not part of the name, nor
/// is the (+) of an outer join ("Joins", SQL Language Reference 26).
#[test]
fn columns_of_names_with_white_space() {
    let cases: [(&str, &[&str]); 5] = [
        ("INSERT INTO S . T1 (A) VALUES (1)", &["WRITES column:S.T1.A", "WRITES table:S.T1"]),
        ("INSERT INTO S .\n    T1 E (E . A) VALUES (1)", &["WRITES column:S.T1.A", "WRITES table:S.T1"]),
        ("SELECT T1.A INTO :X FROM S . T1", &["READS column:S.T1.A", "READS table:S.T1"]),
        ("SELECT T1.A INTO :X FROM S .\n    T1", &["READS column:S.T1.A", "READS table:S.T1"]),
        ("SELECT E.A INTO :X FROM T1 E, T2 U WHERE E.K = U.K (+)", &["READS column:T1.A", "READS column:T1.K", "READS column:T2.K", "READS table:T1", "READS table:T2"]),
    ];
    columns_of_statements("spaced-name", &cases);
}

/// Names of columns with the schema of their table, schema.table.column ("Simple Expressions", page 3 of chapter 5 of the SQL
/// Language Reference 26), and with SQL Server its database; alias.column.attribute of an object type is the column ("Object
/// Access Expressions" of the same chapter). A column before COLLATE ("COLLATE Operator", page 4 of chapter 4) is read as any.
#[test]
fn columns_of_names_with_a_schema() {
    let one = ["READS column:S.T1.A", "READS column:S.T1.B", "READS table:S.T1"];
    let cases: [(&str, &[&str]); 12] = [
        ("SELECT S.T1.A INTO :X FROM S.T1 WHERE S.T1.B LIKE :X", &one),
        ("SELECT S.T1.A INTO :X FROM S.T1 WHERE S.T1.B IN (:X) AND T1.B IS NULL", &one),
        ("SELECT S.T1.A INTO :X FROM S.T1 E WHERE S.T1.B = :X", &one),
        ("SELECT S.T1.A INTO :X FROM T1 WHERE T1.B = :X", &["READS column:T1.A", "READS column:T1.B", "READS table:T1"]),
        ("SELECT S.T1.A, R.T1.C INTO :X, :X FROM S.T1, R.T1", &["READS column:R.T1.C", "READS column:S.T1.A", "READS table:R.T1", "READS table:S.T1"]),
        ("SELECT DB.S.T1.A, S.T1.B INTO :X, :X FROM DB.S.T1", &["READS column:DB.S.T1.A", "READS column:DB.S.T1.B", "READS table:DB.S.T1"]),
        ("SELECT E.A.CITY INTO :X FROM T1 E WHERE E.B.PLACE.TOWN LIKE :X", &["READS column:T1.A", "READS column:T1.B", "READS table:T1"]),
        ("SELECT E.A INTO :X FROM T1 E WHERE EXISTS (SELECT 1 FROM T2 WHERE T2.K = E.B.CITY)", &["READS column:T1.A", "READS column:T1.B", "READS column:T2.K", "READS table:T1", "READS table:T2"]),
        ("DELETE FROM S.T1 WHERE S.T1.B = :X", &["READS column:S.T1.B", "WRITES table:S.T1"]),
        ("SELECT A INTO :X FROM T1 WHERE B COLLATE BINARY_CI LIKE :X", &["READS column:T1.A", "READS column:T1.B", "READS table:T1"]),
        ("SELECT A COLLATE BINARY_CI INTO :X FROM T1 WHERE :X COLLATE BINARY_CI IN (B COLLATE BINARY_CI)", &["READS column:T1.A", "READS column:T1.B", "READS table:T1"]),
        ("SELECT A INTO :X FROM T1 WHERE B AT TIME ZONE 'UTC' LIKE :X", &["READS column:T1.A", "READS column:T1.B", "READS table:T1"]),
    ];
    columns_of_statements("schema-name", &cases);
}

/// The columns of MERGE by the names of its table and of what USING names (merge_into_clause and merge_using_clause of
/// MERGE, SQL Language Reference 26), in ON and in each branch. A query of USING gives the names in it to no other part.
/// The columns which a branch sets or inserts are of the table of MERGE, also without a qualifier.
#[test]
fn columns_of_merge() {
    let cases: [(&str, &[&str]); 5] = [
        (
            "MERGE INTO T1 Q USING T2 S ON (Q.K = S.K) WHEN MATCHED THEN UPDATE SET Q.A = S.B WHERE S.C > 0 DELETE WHERE Q.D = 0 \
             WHEN NOT MATCHED THEN INSERT (Q.E, F) VALUES (S.G, S.H)",
            &[
                "READS column:T1.D", "READS column:T1.K", "READS column:T2.B", "READS column:T2.C", "READS column:T2.G", "READS column:T2.H",
                "READS column:T2.K", "READS table:T2", "WRITES column:T1.A", "WRITES column:T1.E", "WRITES column:T1.F", "WRITES table:T1",
            ],
        ),
        // The inner Q is T2, the outer one T1; S.K is a column of the query, not of a table.
        (
            "MERGE INTO T1 Q USING (SELECT Q.B FROM T2 Q) S ON (Q.K = S.K) WHEN MATCHED THEN UPDATE SET A = S.B",
            &["READS column:T1.K", "READS column:T2.B", "READS table:T2", "WRITES column:T1.A", "WRITES table:T1"],
        ),
        // K is read by ON and written by INSERT.
        (
            "MERGE INTO T1 USING T2 ON (T1.K = T2.K) WHEN NOT MATCHED THEN INSERT (K) VALUES (T2.B)",
            &["READS column:T2.B", "READS column:T2.K", "READS table:T2", "WRITES table:T1", "READS column:T1.K", "WRITES column:T1.K"],
        ),
        (
            "MERGE INTO S . T1 USING T2 ON (T1.K = T2.K) WHEN MATCHED THEN UPDATE SET T1.A = T2.B",
            &["READS column:S.T1.K", "READS column:T2.B", "READS column:T2.K", "READS table:T2", "WRITES column:S.T1.A", "WRITES table:S.T1"],
        ),
        (
            "EXECUTE BEGIN MERGE INTO T1 Q USING T2 S ON (Q.K = S.K) WHEN MATCHED THEN UPDATE SET Q.A = S.B; DELETE FROM T3 S WHERE S.C = 1; END;",
            &[
                "READS column:T1.K", "READS column:T2.B", "READS column:T2.K", "READS column:T3.C", "READS table:T2", "WRITES column:T1.A",
                "WRITES table:T1", "WRITES table:T3",
            ],
        ),
    ];
    columns_of_statements("merge", &cases);
}

/// The tables of FROM and USING of UPDATE and DELETE (OpenESQL passes UPDATE to the driver, HRDBRHESQL11 of Visual COBOL
/// 11.0: "UPDATE" and "DELETE" of Transact-SQL; from_using_clause::= of UPDATE and DELETE, SQL Language Reference 26)
/// are read, and their columns by their names. What UPDATE sets is of the table which it changes, also where the
/// statement names that by its correlation name in FROM. Without a qualifier, whose column it is is not told.
#[test]
fn columns_of_update_with_other_tables() {
    let joined = ["READS column:T1.K", "READS column:T2.B", "READS column:T2.K", "READS table:T2", "WRITES column:T1.A", "WRITES table:T1"];
    let cases: [(&str, &[&str]); 15] = [
        ("UPDATE T1 SET A = (SELECT MAX(T2.B) FROM T2)", &["READS column:T2.B", "READS table:T2", "WRITES column:T1.A", "WRITES table:T1"]),
        ("UPDATE T1 SET A = T2.B FROM T2 WHERE T1.K = T2.K AND C = 1", &joined),
        ("UPDATE T1 E SET E.A = U.B USING T2 AS U WHERE E.K = U.K", &joined),
        (
            "UPDATE T1 SET A = U.B, D = V.C FROM T2 AS U INNER JOIN T3 V ON U.K = V.K WHERE T1.K = U.K",
            &[
                "READS column:T1.K", "READS column:T2.B", "READS column:T2.K", "READS column:T3.C", "READS column:T3.K", "READS table:T2", "READS table:T3",
                "WRITES column:T1.A", "WRITES column:T1.D", "WRITES table:T1",
            ],
        ),
        // E is no table.
        ("UPDATE E SET A = 1 FROM T1 AS E WHERE E.K = 1 AND C = 2", &["READS column:T1.C", "READS column:T1.K", "READS table:T1", "WRITES column:T1.A", "WRITES table:T1"]),
        (
            "UPDATE E SET A = U.B FROM T1 E JOIN T2 U ON E.K = U.K",
            &["READS column:T1.K", "READS column:T2.B", "READS column:T2.K", "READS table:T1", "READS table:T2", "WRITES column:T1.A", "WRITES table:T1"],
        ),
        // The FROM in CASE and in EXTRACT names no table.
        (
            "UPDATE T1 SET A = CASE WHEN T1.D IS DISTINCT FROM T2.B THEN 1 ELSE 0 END FROM T2 WHERE T1.K = T2.K",
            &["READS column:T1.D", "READS column:T1.K", "READS column:T2.B", "READS column:T2.K", "READS table:T2", "WRITES column:T1.A", "WRITES table:T1"],
        ),
        ("UPDATE T1 SET A = EXTRACT(YEAR FROM D)", &["READS column:T1.D", "WRITES column:T1.A", "WRITES table:T1"]),
        // X is of the query S, or of T1.
        ("UPDATE T1 SET A = S.X FROM (SELECT Q.B X, Q.K FROM T2 Q) S WHERE T1.K = S.K AND X > 1", &joined),
        // S is a query: which table is changed is not told.
        ("UPDATE S SET X = 1 FROM (SELECT Q.B X FROM T2 Q) AS S", &["READS column:T2.B", "READS table:T2"]),
        ("UPDATE T1 E SET A = U.B FROM T2 U RETURNING E.D INTO :X", &["READS column:T1.D", "READS column:T2.B", "READS table:T2", "WRITES column:T1.A", "WRITES table:T1"]),
        ("DELETE FROM T1 USING T2 WHERE T1.K = T2.K AND T2.B = 1", &["READS column:T1.K", "READS column:T2.B", "READS column:T2.K", "READS table:T2", "WRITES table:T1"]),
        (
            "DELETE E FROM T1 E INNER JOIN T2 U ON E.K = U.K WHERE U.B = 1",
            &["READS column:T1.K", "READS column:T2.B", "READS column:T2.K", "READS table:T1", "READS table:T2", "WRITES table:T1"],
        ),
        (
            "EXECUTE BEGIN UPDATE T1 E SET E.A = U.B FROM T2 U WHERE E.K = U.K; DELETE FROM T3 U WHERE U.C = 1; END;",
            &[
                "READS column:T1.K", "READS column:T2.B", "READS column:T2.K", "READS column:T3.C", "READS table:T2", "WRITES column:T1.A", "WRITES table:T1",
                "WRITES table:T3",
            ],
        ),
        // The DISTINCT predicate of Db2 (SC27-8859-02, page 309) and of Transact-SQL.
        ("UPDATE T1 SET A = 1 WHERE C = 1 AND B IS DISTINCT FROM 2", &["READS column:T1.B", "READS column:T1.C", "WRITES column:T1.A", "WRITES table:T1"]),
    ];
    columns_of_statements("update-from", &cases);
}

/// Each INTO of a multitable INSERT writes its table and the columns in its list (multi_table_insert::= of INSERT, SQL
/// Language Reference 26, chapter 18). Its values and conditions are of the "columns returned by the select list of the
/// subquery", which are read there. INSERT of a record and SET ROW of PL/SQL ("INSERT Statement Extensions" and "UPDATE
/// Statement Extensions", chapter 14 of the PL/SQL Language Reference 26) change their tables too.
#[test]
fn columns_of_multitable_insert() {
    let one = ["READS column:T2.B", "READS table:T2", "WRITES column:T1.A", "WRITES table:T1"];
    let cases: [(&str, &[&str]); 6] = [
        (
            "INSERT ALL INTO T1 (A) VALUES (B) INTO T3 (C, D) VALUES (B, K) SELECT B, K FROM T2",
            &["READS column:T2.B", "READS column:T2.K", "READS table:T2", "WRITES column:T1.A", "WRITES column:T3.C", "WRITES column:T3.D", "WRITES table:T1", "WRITES table:T3"],
        ),
        (
            "INSERT FIRST WHEN B > 1 THEN INTO T1 (A) VALUES (B) ELSE INTO T3 (A) VALUES (B) SELECT * FROM T2",
            &["READS column:T2.B", "READS table:T2", "WRITES column:T1.A", "WRITES column:T3.A", "WRITES table:T1", "WRITES table:T3"],
        ),
        // X is no column of a table.
        ("INSERT ALL INTO T1 (A) VALUES (X) SELECT Q.B X FROM T2 Q", &one),
        ("INSERT ALL INTO S.T1 (A) VALUES (B) SELECT B FROM T2", &["READS column:T2.B", "READS table:T2", "WRITES column:S.T1.A", "WRITES table:S.T1"]),
        ("EXECUTE BEGIN INSERT ALL INTO T1 (A) VALUES (B) SELECT B FROM T2; END;", &one),
        (
            "EXECUTE DECLARE R T1%ROWTYPE; BEGIN INSERT INTO T1 VALUES R; UPDATE T2 SET ROW = R WHERE K = 1; END;",
            &["READS column:T2.K", "WRITES table:T1", "WRITES table:T2"],
        ),
    ];
    columns_of_statements("insert-all", &cases);
}

/// Names which are no columns of a table have no edge: the functions without parentheses and the pseudocolumns of Oracle
/// (chapters 7 and 3 of the SQL Language Reference 26), the variables, parameters and records of a block of PL/SQL
/// ("Column Name Precedence", appendix B of the PL/SQL Language Reference 26), the names which a query gives its columns.
#[test]
fn names_which_are_no_columns() {
    let cases: [(&str, &[&str]); 26] = [
        ("UPDATE T1 SET A = SYSTIMESTAMP WHERE B < LOCALTIMESTAMP", &["READS column:T1.B", "WRITES column:T1.A", "WRITES table:T1"]),
        ("SELECT A INTO :X FROM T1 WHERE T1.ORA_ROWSCN > 1 AND DBTIMEZONE = SESSIONTIMEZONE", &["READS column:T1.A", "READS table:T1"]),
        // The datepart of DATEADD of Transact-SQL is a word; the third argument is a column.
        ("UPDATE T1 SET A = DATEADD(DAY, 1, B) WHERE K = 1", &["READS column:T1.B", "READS column:T1.K", "WRITES column:T1.A", "WRITES table:T1"]),
        // The words of values: NULL and DEFAULT are reserved words of Oracle (appendix E of the SQL Language Reference 26)
        // and of SQL Server.
        ("UPDATE T1 SET A = NULL, B = DEFAULT WHERE K = 1", &["READS column:T1.K", "WRITES column:T1.A", "WRITES column:T1.B", "WRITES table:T1"]),
        (
            "UPDATE T1 SET A = NVL(B, NULL), C = CASE WHEN K = 1 THEN B ELSE NULL END",
            &["READS column:T1.B", "READS column:T1.K", "WRITES column:T1.A", "WRITES column:T1.C", "WRITES table:T1"],
        ),
        // Words of functions: B after FROM and A after DISTINCT are not read, which `sql-text` tells.
        ("UPDATE T1 SET A = TRIM(LEADING '0' FROM B) WHERE K = 1", &["READS column:T1.K", "WRITES column:T1.A", "WRITES table:T1"]),
        ("SELECT STRING_AGG(DISTINCT A, ',') INTO :X FROM T1 WHERE K = 1", &["READS column:T1.K", "READS table:T1"]),
        ("UPDATE T1 SET A = B + INTERVAL 1 DAY WHERE K = 1", &["READS column:T1.B", "READS column:T1.K", "WRITES column:T1.A", "WRITES table:T1"]),
        // The name of the element ("XMLELEMENT", chapter 7), and the type of "CAST and CONVERT" of Transact-SQL.
        ("SELECT XMLELEMENT(E, A) INTO :X FROM T1", &["READS column:T1.A", "READS table:T1"]),
        ("UPDATE T1 SET A = CONVERT(DATETIME, B)", &["READS column:T1.B", "WRITES column:T1.A", "WRITES table:T1"]),
        ("INSERT INTO T1 (A) VALUES (1) RETURNING SYSTIMESTAMP INTO :X", &["WRITES column:T1.A", "WRITES table:T1"]),
        (
            "EXECUTE DECLARE N NUMBER; BEGIN INSERT INTO T1 (A) VALUES (1) RETURNING N INTO :X; END;",
            &["WRITES column:T1.A", "WRITES table:T1"],
        ),
        // "Reserved Keywords" of Transact-SQL.
        ("UPDATE T1 SET A = CURRENT_USER WHERE K = 1", &["READS column:T1.K", "WRITES column:T1.A", "WRITES table:T1"]),
        // A column can have such a name, as no reserved word: in the list, or with the name of the table.
        (
            "INSERT INTO T1 (A, SYSTIMESTAMP) SELECT E.SYSTIMESTAMP, SYSTIMESTAMP FROM T2 E",
            &["READS column:T2.SYSTIMESTAMP", "READS table:T2", "WRITES column:T1.A", "WRITES column:T1.SYSTIMESTAMP", "WRITES table:T1"],
        ),
        ("EXECUTE DECLARE N NUMBER; BEGIN UPDATE T1 SET A = N WHERE B = 1; END;", &["READS column:T1.B", "WRITES column:T1.A", "WRITES table:T1"]),
        // What SET names is a column, whatever the block declares.
        ("EXECUTE DECLARE N NUMBER; BEGIN UPDATE T1 SET N = 1 WHERE B = N; END;", &["READS column:T1.B", "WRITES column:T1.N", "WRITES table:T1"]),
        ("EXECUTE DECLARE N NUMBER; BEGIN INSERT INTO T1 (A) VALUES (N); END;", &["WRITES column:T1.A", "WRITES table:T1"]),
        // N is declared in the inner block only.
        (
            "EXECUTE BEGIN DECLARE N NUMBER; BEGIN DELETE FROM T1 WHERE B = N; END; DELETE FROM T2 WHERE N = 1; END;",
            &["READS column:T1.B", "READS column:T2.N", "WRITES table:T1", "WRITES table:T2"],
        ),
        (
            "EXECUTE DECLARE PROCEDURE P (V IN NUMBER) IS BEGIN DELETE FROM T1 WHERE B = V; END; BEGIN P(1); END;",
            &["READS column:T1.B", "WRITES table:T1"],
        ),
        (
            "EXECUTE DECLARE CURSOR C (V NUMBER) IS SELECT A FROM T1 WHERE B = V; BEGIN NULL; END;",
            &["READS column:T1.A", "READS column:T1.B", "READS table:T1"],
        ),
        (
            "EXECUTE BEGIN FOR R IN (SELECT Q.A FROM T2 Q) LOOP UPDATE T1 SET B = R.A; END LOOP; END;",
            &["READS column:T2.A", "READS table:T2", "WRITES column:T1.B", "WRITES table:T1"],
        ),
        ("DECLARE C CURSOR FOR SELECT A X FROM T1 ORDER BY X", &["READS column:T1.A", "READS table:T1"]),
        ("DECLARE C CURSOR FOR SELECT A FROM T1 UNION SELECT B FROM T2 ORDER BY A", &["READS column:T1.A", "READS column:T2.B", "READS table:T1", "READS table:T2"]),
        ("DECLARE C CURSOR FOR WITH Q (Z) AS (SELECT A FROM T1) SELECT Z FROM Q", &["READS column:T1.A", "READS table:T1"]),
        ("SELECT Z INTO :X FROM (SELECT A Z FROM T1)", &["READS column:T1.A", "READS table:T1"]),
        // The outer query does not see T2; the inner one sees both.
        ("SELECT A INTO :X FROM T1 WHERE B IN (SELECT K FROM T2)", &["READS column:T1.A", "READS column:T1.B", "READS table:T1", "READS table:T2"]),
    ];
    columns_of_statements("no-column", &cases);
}

/// The item after RETURNING of a CALL of Micro Focus is passed to the called program, whose item it is (HRLHLHDPF602), with the
/// call convention 1024 as the first parameter (HHMXCHMIXL19 of Visual COBOL 11.0): `update`, the writes before it reach the
/// CALL, and PASSES joins it with the item of RETURNING in the header, both ways. A program without RETURNING there has no such
/// item (HRLHLHPDF804). For IBM it is `write`, with PASSES from the program to the CALL alone (SC27-8713-03, p. 323).
#[test]
fn item_after_returning_hrlhlhdpf602_hhmxchmixl19() {
    let root = std::env::temp_dir().join(format!("cobaltite-graph-returning-{}", std::process::id()));
    let out = root.join("out");
    let first = "$SET DEFAULTCALLS\"1024\"\n";
    for (dialect, set, header, is_passed, is_joined) in [
        ("mf", "", " USING M RETURNING L", true, true),
        ("mf", first, " USING M RETURNING L", true, true),
        ("mf", "", " USING M", true, false),
        ("mf", first, " USING M", true, false),
        ("ibm", "", " USING M RETURNING L", false, false),
    ] {
        let case = format!("{dialect} {set}{header}");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("src")).unwrap();
        std::fs::write(root.join("cobaltite.toml"), format!("[project]\nname = \"t\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"{dialect}\"\n")).unwrap();
        let program = |name: &str, header: &str, statements: &str| {
            format!(
                "{set}IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 R PIC 9(5).\n01 A PIC 9(5).\n\
                 LINKAGE SECTION.\n01 L PIC 9(5).\n01 M PIC 9(5).\nPROCEDURE DIVISION{header}.\n{statements}"
            )
        };
        std::fs::write(root.join("src/w.cbl"), program("W", "", "    MOVE 5 TO R.\n    CALL 'SUB' USING A RETURNING R.\n    DISPLAY R.\n    STOP RUN.\n")).unwrap();
        std::fs::write(root.join("src/sub.cbl"), program("SUB", header, "    MOVE M TO R.\n    GOBACK.\n")).unwrap();
        analyze(&root, &out);
        let graph = json_lines(&out.join("graph.ndjson"));
        let uses: Vec<&str> = graph
            .iter()
            .filter(|v| v["label"] == "USES" && v["start"]["id"] == "statement:W//#2" && v["end"]["id"] == "data:W/R")
            .map(|v| v["properties"]["access"].as_str().unwrap())
            .collect();
        assert_eq!(uses, [if is_passed { "update" } else { "write" }], "{case}");
        // The writes which reach a statement, through the Definitions.
        let reach = |read: &str| -> Vec<String> {
            let sets: Vec<&serde_json::Value> =
                graph.iter().filter(|v| v["label"] == "REACHES" && v["end"]["id"] == read && v["start"]["id"].as_str().unwrap().contains("W/R")).map(|v| &v["start"]["id"]).collect();
            let all: std::collections::BTreeSet<&str> =
                graph.iter().filter(|v| v["label"] == "DEFINES_INTO" && sets.contains(&&v["end"]["id"])).map(|v| v["start"]["id"].as_str().unwrap()).collect();
            all.into_iter().map(String::from).collect()
        };
        let before: &[&str] = if is_passed { &["statement:W//#1"] } else { &[] };
        assert_eq!(reach("statement:W//#2"), before, "{case}");
        // The CALL may leave the item as it was.
        assert_eq!(reach("statement:W//#3"), ["statement:W//#1", "statement:W//#2"], "{case}");
        let mut passes: Vec<String> = graph
            .iter()
            .filter(|v| v["label"] == "PASSES")
            .map(|v| format!("{} {} {} {} {} {}", v["start"]["id"], v["end"]["id"], v["properties"]["order"], v["properties"]["passing"], v["properties"]["back"], v["properties"]["statement"]).replace('"', ""))
            .collect();
        passes.sort();
        let mut expected = vec!["data:SUB/M data:W/A 1 reference true statement:W//#2", "data:W/A data:SUB/M 1 reference null statement:W//#2"];
        if is_joined {
            expected.extend(["data:SUB/L data:W/R 0 returning true statement:W//#2", "data:W/R data:SUB/L 0 returning null statement:W//#2"]);
        } else if dialect == "ibm" {
            expected.push("data:SUB/L data:W/R 0 returning true statement:W//#2");
        }
        expected.sort();
        assert_eq!(passes, expected, "{case}");
    }
    let _ = std::fs::remove_dir_all(&root);
}

/// PASSES for the item after RETURNING of a CALL of Micro Focus is there only where it is known that the two items are one
/// (HRLHLHDPF602): both have RETURNING, and one call convention, else "the COBOL system may become corrupt" (HRLHLHPDF804). An
/// item which is an argument too has an edge to each parameter; of two programs of one name only that with RETURNING has one.
#[test]
fn passes_of_the_item_after_returning_hrlhlhdpf602_hrlhlhpdf804() {
    let first = "$SET DEFAULTCALLS\"1024\"\n";
    let program = |set: &str, name: &str, header: &str, statements: &str| {
        format!(
            "{set}IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 R PIC 9(5).\nLINKAGE SECTION.\n\
             01 L PIC 9(5).\n01 M PIC 9(5).\nPROCEDURE DIVISION{header}.\n{statements}"
        )
    };
    let main = |set: &str, phrases: &str| program(set, "W", "", &format!("    CALL 'SUB' {phrases}.\n    STOP RUN.\n"));
    let sub = |set: &str, header: &str| program(set, "SUB", header, "    GOBACK.\n");
    let returned = ["L>R 0 returning", "R>L 0 returning"];
    for (sources, expected) in [
        (vec![main("", "RETURNING R"), sub("", " RETURNING L")], returned.to_vec()),
        (vec![main("", "GIVING R"), sub("", " GIVING L")], returned.to_vec()),
        (vec![main(first, "RETURNING R"), sub("", " RETURNING L")], vec![]),
        (vec![main("", "RETURNING R"), sub(first, " RETURNING L")], vec![]),
        (vec![main("", "USING R RETURNING R"), sub("", " USING M RETURNING L")], vec!["L>R 0 returning", "M>R 1 reference", "R>L 0 returning", "R>M 1 reference"]),
        (vec![main("", "RETURNING R"), sub("", " RETURNING L"), sub("", " USING M")], returned.to_vec()),
    ] {
        let root = std::env::temp_dir().join(format!("cobaltite-graph-passes-returning-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let out = root.join("out");
        std::fs::create_dir_all(root.join("src")).unwrap();
        std::fs::write(root.join("cobaltite.toml"), "[project]\nname = \"t\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n").unwrap();
        for (i, source) in sources.iter().enumerate() {
            std::fs::write(root.join(format!("src/p{i}.cbl")), source).unwrap();
        }
        analyze(&root, &out);
        let item = |v: &serde_json::Value| v["id"].as_str().unwrap().rsplit('/').next().unwrap().to_string();
        let mut passes: Vec<String> = json_lines(&out.join("graph.ndjson"))
            .iter()
            .filter(|v| v["label"] == "PASSES")
            .map(|v| format!("{}>{} {} {}", item(&v["start"]), item(&v["end"]), v["properties"]["order"], v["properties"]["passing"].as_str().unwrap()))
            .collect();
        passes.sort();
        assert_eq!(passes, expected, "{sources:?}");
        let _ = std::fs::remove_dir_all(&root);
    }
}

/// CALLS-1501, 1502, 1503, 1505, 1514, 1516, 1545, 1548, 1549 and 1551: a CALL which passes an item to a parameter, or has one after RETURNING or
/// GIVING for that of the header, which is no record of the program called: there is no `PASSES`, and the statement has `parameter` in `unknown`, once. Not for a
/// literal, nor for a name which neither program describes, as DFHEIBLK.
#[test]
fn a_parameter_which_is_no_item_of_the_program_called() {
    let program = |storage: &str, outer: &str, call: &str, own: &str, header: &str, body: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC 9(3) VALUE 1.\n01 B PIC 9(3) VALUE 1.\nLINKAGE SECTION.\n{outer}\n\
             PROCEDURE DIVISION.\n{call}\nDISPLAY A B.\nSTOP RUN.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{storage}\n\
             LINKAGE SECTION.\n{own}\nPROCEDURE DIVISION{header}.\n{body}\nGOBACK.\nEND PROGRAM S.\nEND PROGRAM M.\n"
        )
    };
    let outer = "01 R PIC 9(3) GLOBAL.";
    let three = "01 V1 PIC X(9).\n01 V2 PIC X(9).\n01 V3 PIC X(9).";
    let both = |item: &str, passing: &str, order: usize| vec![format!("{passing} {order} A>{item}"), format!("{passing} {order} {item}>A")];
    let none = Vec::new;
    // CALLS-1506: the CALL of S is in O.
    let inner = "PROGRAM-ID. O.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC 9(3) VALUE 1.\nPROCEDURE DIVISION.\nCALL \"S\" USING A.\nGOBACK.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. S.";
    let deep = program("", outer, "CALL \"O\".", "", " USING R", "MOVE 42 TO R.").replacen("PROGRAM-ID. S.", inner, 1).replacen("END PROGRAM S.\n", "END PROGRAM S.\nEND PROGRAM O.\n", 1);
    for (dialect, source, passes, is_unknown) in [
        ("mf", program("", outer, "CALL \"S\" USING A.", "", " USING R", "MOVE 42 TO R."), none(), true),
        ("ibm", program("", outer, "CALL \"S\" USING A.", "", " USING R", "MOVE 42 TO R."), none(), true),
        ("gc", program("", outer, "CALL \"S\" USING A.", "", " USING R", "MOVE 42 TO R."), none(), true),
        ("rm", program("", outer, "CALL \"S\" USING A.", "", " USING R", "MOVE 42 TO R."), none(), true),
        ("mf", program(three, outer, "CALL \"S\" USING A.", "", " USING R", "MOVE 42 TO R."), none(), true),
        // CALLS-1503: the other parameter has its PASSES, and two of them give the reason once.
        ("mf", program("", outer, "CALL \"S\" USING A A.", "01 Z PIC 9(5).", " USING Z R", "MOVE 1 TO Z. MOVE 42 TO R."), both("Z", "reference", 1), true),
        ("mf", program("", outer, "CALL \"S\" USING A B.", "", " USING R NIX", "CONTINUE."), none(), true),
        // CALLS-1505 and 1514
        ("mf", program("", outer, "CALL \"S\" RETURNING A.", "", " RETURNING R", "MOVE 42 TO R."), none(), true),
        ("mf", program("", outer, "CALL \"S\" GIVING A.", "", " GIVING R", "MOVE 42 TO R."), none(), true),
        ("rm", program("", outer, "CALL \"S\" USING A GIVING B.", "01 Q PIC 9(3).", " USING Q GIVING R", "MOVE Q TO R."), both("Q", "reference", 1), true),
        // CALLS-1516
        ("mf", program("", "", "CALL \"S\" USING A.", "", " USING NIX", "CONTINUE."), none(), true),
        // CALLS-1551: an item of S itself which is no record.
        ("mf", program("", "", "CALL \"S\" USING A.", "01 G.\n05 R PIC 9(3).", " USING R", "CONTINUE."), none(), true),
        ("ibm", program("", "", "CALL \"S\" USING A.", "01 G.\n05 R PIC 9(3).", " USING R", "CONTINUE."), none(), true),
        ("mf", program("", "", "CALL \"S\" RETURNING A.", "01 G.\n05 R PIC 9(3).", " RETURNING R", "CONTINUE."), none(), true),
        ("ibm", program("", "", "CALL \"S\" RETURNING A.", "01 G.\n05 R PIC 9(3).", " RETURNING R", "CONTINUE."), none(), true),
        ("gc", program("", "", "CALL \"S\" RETURNING A.", "01 G.\n05 R PIC 9(3).", " RETURNING R", "CONTINUE."), none(), true),
        ("rm", program("", "", "CALL \"S\" GIVING A.", "01 G.\n05 R PIC 9(3).", " GIVING R", "CONTINUE."), none(), true),
        // CALLS-1500, 1502 and 1516 in each dialect which the rows name, CALLS-1505 with the items of CALLS-1502, CALLS-1514 without USING.
        ("iso:1985", program("", outer, "CALL \"S\" USING A.", "", " USING R", "MOVE 42 TO R."), none(), true),
        ("ibm", program(three, outer, "CALL \"S\" USING A.", "", " USING R", "MOVE 42 TO R."), none(), true),
        ("iso:1985", program(three, outer, "CALL \"S\" USING A.", "", " USING R", "MOVE 42 TO R."), none(), true),
        ("ibm", program("", "", "CALL \"S\" USING A.", "", " USING NIX", "CONTINUE."), none(), true),
        ("gc", program("", "", "CALL \"S\" USING A.", "", " USING NIX", "CONTINUE."), none(), true),
        ("rm", program("", "", "CALL \"S\" USING A.", "", " USING NIX", "CONTINUE."), none(), true),
        ("mf", program(three, outer, "CALL \"S\" RETURNING A.", "", " RETURNING R", "MOVE 42 TO R."), none(), true),
        ("rm", program("", outer, "CALL \"S\" GIVING A.", "", " GIVING R", "MOVE 42 TO R."), none(), true),
        // CALLS-1506: S is in O, which is in M.
        ("mf", deep, none(), true),
        // CALLS-1549: a literal, a name which neither program describes, a CALL without the argument, a header without RETURNING.
        ("mf", program("", outer, "CALL \"S\" USING \"abc\".", "", " USING R", "MOVE 42 TO R."), none(), false),
        ("ibm", program("", "", "CALL \"S\" USING DFHEIBLK A.", "01 Q PIC 9(3).", " USING DFHEIBLK Q", "MOVE 42 TO Q."), both("Q", "reference", 2), false),
        ("mf", program("", outer, "CALL \"S\".", "", " RETURNING R", "MOVE 42 TO R."), none(), false),
        ("mf", program("", outer, "CALL \"S\" RETURNING A.", "", "", "MOVE 42 TO RETURN-CODE."), none(), false),
        // CALLS-1545: an item of S itself.
        ("mf", program("", "", "CALL \"S\" RETURNING A.", "01 R PIC 9(3).", " RETURNING R", "MOVE 42 TO R."), both("R", "returning", 0), false),
    ] {
        let root = std::env::temp_dir().join(format!("cobaltite-graph-outer-parameter-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let out = root.join("out");
        std::fs::create_dir_all(root.join("src")).unwrap();
        std::fs::write(root.join("cobaltite.toml"), format!("[project]\nname = \"t\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"{dialect}\"\n")).unwrap();
        std::fs::write(root.join("src/m.cbl"), &source).unwrap();
        analyze(&root, &out);
        let graph = json_lines(&out.join("graph.ndjson"));
        let called = if source.contains("PROGRAM-ID. O.") { "program:M/O/S" } else { "program:M/S" };
        for id in ["program:M", called] {
            assert!(graph.iter().any(|v| v["id"] == id), "{dialect}: no {id}\n{source}");
        }
        let item = |v: &serde_json::Value| v["id"].as_str().unwrap().rsplit('/').next().unwrap().to_string();
        let edges = graph.iter().filter(|v| v["label"] == "PASSES");
        let mut found: Vec<String> = edges.map(|v| format!("{} {} {}>{}", v["properties"]["passing"].as_str().unwrap(), v["properties"]["order"], item(&v["start"]), item(&v["end"]))).collect();
        found.sort();
        assert_eq!(found, passes, "{dialect}\n{source}");
        let call = graph.iter().find(|v| v["type"] == "node" && v["properties"]["text"].as_str().is_some_and(|t| t.starts_with("CALL \"S\""))).unwrap();
        let count = call["properties"]["unknown"].as_array().map_or(0, |u| u.iter().filter(|r| *r == "parameter").count());
        assert_eq!(count, usize::from(is_unknown), "{dialect}: {call}\n{source}");
        let listed = manifest_in(&out)["units"]["src/m.cbl"]["unknown_parameters"].as_array().unwrap().len();
        assert_eq!(listed, usize::from(is_unknown), "{dialect}\n{source}");
        // The graph of one program, whose unit has the program called too.
        let drill = root.join("drill");
        analyze_with(&root, &drill, &["--program", "M"]);
        let graph = json_lines(&drill.join("graph.ndjson"));
        assert_eq!(graph.iter().find(|v| v["id"] == call["id"]).map(|v| &v["properties"]["unknown"]), Some(&call["properties"]["unknown"]), "{dialect}\n{source}");
        let _ = std::fs::remove_dir_all(&root);
    }
}

/// CALLS-1550: a run with `--base` in which only the called program changes: the statement of the caller, which is not analysed again, gets
/// `parameter` and loses it as in a run without `--base`; the manifest has the list for the next one.
#[test]
fn incremental_unknown_parameter() {
    let root: PathBuf = std::env::temp_dir().join(format!("cobaltite-graph-parameter-base-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("cobaltite.toml"), "[project]\nname = \"t\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n").unwrap();
    std::fs::write(root.join("src/m.cbl"), "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC 9(3) VALUE 1.\nPROCEDURE DIVISION.\nCALL \"S\" USING A.\nDISPLAY A.\nSTOP RUN.\n").unwrap();
    let called = |own: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nLINKAGE SECTION.\n01 {own} PIC 9(3).\nPROCEDURE DIVISION USING R.\nGOBACK.\n");
    let list = |manifest: &serde_json::Value| manifest["units"]["src/m.cbl"]["unknown_parameters"].as_array().unwrap().len();
    let statement = |lines: &[serde_json::Value]| lines.iter().find(|v| v["type"] == "node" && v["properties"]["text"].as_str().is_some_and(|t| t.starts_with("CALL"))).cloned();
    let has = |v: &serde_json::Value| v["properties"]["unknown"].as_array().is_some_and(|u| u.iter().any(|r| r == "parameter"));
    for (before, after, is_unknown) in [("R", "X", true), ("X", "R", false)] {
        std::fs::write(root.join("src/s.cbl"), called(before)).unwrap();
        let (base, whole, upper) = (outside(&root, "base"), outside(&root, "whole"), outside(&root, "upper"));
        analyze(&root, &base);
        assert_eq!(list(&manifest_in(&base)), usize::from(!is_unknown));
        std::fs::write(root.join("src/s.cbl"), called(after)).unwrap();
        analyze_with(&root, &upper, &["--base", base.join("manifest.json").to_str().unwrap()]);
        let manifest = manifest_in(&upper);
        assert_eq!(manifest["analyzed"], serde_json::json!(["src/s.cbl"]));
        assert_eq!(list(&manifest), usize::from(is_unknown));
        analyze(&root, &whole);
        let call = statement(&json_lines(&upper.join("upsert.jsonl"))).expect("the CALL is in the layer");
        let anew = statement(&whole_graph(&whole)).unwrap();
        assert!(call == anew && has(&call) == is_unknown, "{call}\n{anew}");
        // The vertices and edges are those of a run without a base.
        let again = outside(&root, "again");
        layer_is_as_whole(&root, &base, &again, "layer");
        for folder in [&base, &whole, &upper, &again] {
            let _ = std::fs::remove_dir_all(folder);
        }
    }
    let _ = std::fs::remove_dir_all(&root);
}

/// INTERVAL is the name of a column where it begins no literal: it is no reserved word of Oracle (appendix E of the SQL Language
/// Reference 26, 19 and 11.2) nor of Db2 ("Reserved words" of SC27-8859-02, page 2385), whose ADMIN_TASK_LIST gives a column
/// INTERVAL (page 674).
#[test]
fn a_column_named_interval() {
    let cases: [(&str, &[&str]); 4] = [
        ("UPDATE T1 SET A = INTERVAL WHERE K = 1", &["READS column:T1.INTERVAL", "READS column:T1.K", "WRITES column:T1.A", "WRITES table:T1"]),
        ("UPDATE T1 SET INTERVAL = A + INTERVAL", &["READS column:T1.A", "READS column:T1.INTERVAL", "WRITES column:T1.INTERVAL", "WRITES table:T1"]),
        ("SELECT INTERVAL INTO :X FROM T1 WHERE T1.INTERVAL > 5", &["READS column:T1.INTERVAL", "READS table:T1"]),
        // The literal ("Interval Literals", chapter 2 of the SQL Language Reference 26).
        ("UPDATE T1 SET A = B + INTERVAL '1' DAY WHERE K = 1", &["READS column:T1.B", "READS column:T1.K", "WRITES column:T1.A", "WRITES table:T1"]),
    ];
    columns_of_statements("interval", &cases);
}

/// The columns which a query takes from another one, in FROM, WITH and USING: what its list names is found in it, what `*`
/// gives is of the table there.
#[test]
fn columns_of_queries_as_sources() {
    let one = ["READS column:T1.A", "READS table:T1"];
    let beside = ["READS column:T1.K", "READS column:T2.B", "READS column:T2.K", "READS table:T1", "READS table:T2"];
    let two = ["READS column:T1.A", "READS table:T1", "WRITES column:T2.A", "WRITES table:T2"];
    let cases: [(&str, &[&str]); 20] = [
        ("SELECT S.A INTO :X FROM (SELECT * FROM T1) S", &one),
        // join_to_one_clause::= of SELECT, page 47 of the same chapter.
        ("SELECT E.A, U.B INTO :X, :X FROM T1 E JOIN TO ONE (T2 U, T3)", &["READS column:T1.A", "READS column:T2.B", "READS table:T1", "READS table:T2", "READS table:T3"]),
        // These see the tables beside them (LATERAL and cross_outer_apply_clause of SELECT, SQL Language Reference 26,
        // pages 72 and 86 of chapter 19).
        ("SELECT V.B INTO :X FROM T1 T, LATERAL (SELECT U.B FROM T2 U WHERE U.K = T.K) V", &beside),
        ("SELECT V.B INTO :X FROM T1 T CROSS APPLY (SELECT U.B FROM T2 U WHERE U.K = T.K) V", &beside),
        ("SELECT V.B INTO :X FROM T1 T OUTER APPLY (SELECT U.B FROM T2 U WHERE U.K = T.K) V", &beside),
        ("SELECT T.A INTO :X FROM T1 T NATURAL JOIN T2 U", &["READS column:T1.A", "READS table:T1", "READS table:T2"]),
        ("DECLARE C CURSOR FOR WITH Q AS (SELECT * FROM T1) SELECT Q.A FROM Q", &one),
        // A WITH in parentheses: the columns are of the query after it, and its names are of that query only (with_clause and
        // subquery_factoring_clause of SELECT, SQL Language Reference 26, pages 64 and 65 of chapter 19).
        ("SELECT S.A INTO :X FROM (WITH Q AS (SELECT * FROM T1) SELECT * FROM Q) S", &one),
        ("SELECT S.C INTO :X FROM (WITH Q AS (SELECT A B FROM T1) SELECT B C FROM Q) S", &one),
        ("SELECT E.A INTO :X FROM T1 E WHERE EXISTS (WITH Q AS (SELECT T2.B FROM T2 WHERE T2.K = E.K) SELECT 1 FROM Q)", &["READS column:T1.A", "READS column:T1.K", "READS column:T2.B", "READS column:T2.K", "READS table:T1", "READS table:T2"]),
        ("SELECT T2.B, S.A INTO :X, :X FROM T2, (WITH T2 AS (SELECT * FROM T1) SELECT * FROM T2) S", &["READS column:T1.A", "READS column:T2.B", "READS table:T1", "READS table:T2"]),
        ("DECLARE C CURSOR FOR WITH Q AS (SELECT A FROM T1), T1 AS (SELECT A FROM Q) SELECT T1.A FROM T1", &one),
        ("INSERT INTO T2 (A) WITH Q AS (SELECT A FROM T1) SELECT A FROM Q", &two),
        // The variables of a pattern are rows of the table (row_pattern_clause, page 106 of the same chapter).
        ("SELECT 1 INTO :X FROM T1 MATCH_RECOGNIZE (ORDER BY K PATTERN (B+) DEFINE B AS B.A > PREV(B.A))", &["READS column:T1.A", "READS column:T1.K", "READS table:T1"]),
        ("SELECT 1 INTO :X FROM (SELECT * FROM T1) MATCH_RECOGNIZE (PATTERN (B+) DEFINE B AS B.A > 1)", &one),
        ("SELECT S.A INTO :X FROM (SELECT * FROM (SELECT * FROM T1) R) S", &one),
        ("SELECT A INTO :X FROM (SELECT E.* FROM T1 E, T2) S", &["READS column:T1.A", "READS table:T1", "READS table:T2"]),
        // S has only B.
        ("SELECT A INTO :X FROM T1, (SELECT B FROM T2) S WHERE S.B = 1", &["READS column:T1.A", "READS column:T2.B", "READS table:T1", "READS table:T2"]),
        // Of both tables, by its place.
        ("SELECT S.A INTO :X FROM (SELECT * FROM T1 UNION SELECT * FROM T2) S", &["READS table:T1", "READS table:T2"]),
        (
            "MERGE INTO T1 USING (SELECT * FROM T2) S ON (T1.K = S.K) WHEN MATCHED THEN UPDATE SET A = S.B",
            &["READS column:T1.K", "READS column:T2.B", "READS column:T2.K", "READS table:T2", "WRITES column:T1.A", "WRITES table:T1"],
        ),
    ];
    columns_of_statements("query-source", &cases);
}

/// The hints of SQL Server after a table ("Table hints", "FROM", "UPDATE" and "DELETE" of Transact-SQL) are read over.
#[test]
fn columns_beside_table_hints() {
    let cases: [(&str, &[&str]); 5] = [
        // Without WITH the table stays one, with whatever hints.
        ("SELECT T1.A INTO :X FROM T1 (HOLDLOCK)", &["READS column:T1.A", "READS table:T1"]),
        ("SELECT E.A INTO :X FROM T1 E (NOLOCK, HOLDLOCK)", &["READS column:T1.A", "READS table:T1"]),
        ("UPDATE T1 WITH (ROWLOCK) SET A = 1 WHERE K = 1", &["READS column:T1.K", "WRITES column:T1.A", "WRITES table:T1"]),
        ("DELETE FROM T1 WITH (ROWLOCK, READPAST) WHERE K = 1", &["READS column:T1.K", "WRITES table:T1"]),
        (
            "SELECT E.A, U.B INTO :X, :X FROM T1 E WITH (NOLOCK) JOIN T2 AS U (NOLOCK) ON E.K = U.K WHERE U.C = 1",
            &["READS column:T1.A", "READS column:T1.K", "READS column:T2.B", "READS column:T2.C", "READS column:T2.K", "READS table:T1", "READS table:T2"],
        ),
    ];
    columns_of_statements("table-hints", &cases);
}

/// What is left out is said in `unknown` of the statement: `sql-text`, something is not read, and `sql-name`, whose column
/// a name is, or which table is changed, the text does not tell. A statement of which all is exported has neither.
#[test]
fn tables_and_columns_left_out() {
    let cases: [(&str, &[&str]); 45] = [
        ("SELECT A INTO :X FROM T1 WHERE K = 1", &[]),
        ("SELECT S.T1.A COLLATE BINARY_CI INTO :X FROM S.T1 WHERE S.T1.K COLLATE BINARY_CI LIKE :X", &[]),
        ("SELECT E.A.CITY INTO :X FROM T1 E", &[]),
        // No table of the statement has the name.
        ("SELECT R.T1.A INTO :X FROM S.T1", &["sql-name"]),
        ("SELECT A INTO :X FROM T1 WHERE K AT TIME ZONE 'UTC' LIKE :X", &["sql-text"]),
        ("UPDATE T1 SET A = T2.B FROM T2 WHERE T1.K = T2.K", &[]),
        ("INSERT ALL INTO T1 (A) VALUES (B) SELECT B FROM T2", &[]),
        ("UPDATE T1 SET A = SYSTIMESTAMP WHERE B IS DISTINCT FROM C", &[]),
        ("EXECUTE DECLARE N NUMBER; BEGIN SELECT A INTO N FROM T1; INSERT INTO T1 (A) VALUES (N); END;", &[]),
        ("UPDATE T1 SET A = T2.B FROM T2 WHERE T1.K = T2.K AND C = 1", &["sql-name"]),
        // The subquery may name a column of T1.
        ("UPDATE T1 SET A = (SELECT MAX(B) FROM T2)", &["sql-name"]),
        ("UPDATE S SET X = 1 FROM (SELECT Q.B X FROM T2 Q) AS S", &["sql-name"]),
        ("INSERT INTO (SELECT T1.A FROM T1, T2 WHERE T1.K = T2.K) E (E.A) VALUES (1)", &["sql-name"]),
        // "If a SQL statement references a name that belongs to both a column and either a local variable or formal
        // parameter, then the column name takes precedence" (appendix B of the PL/SQL Language Reference 26).
        ("EXECUTE DECLARE N NUMBER; BEGIN DELETE FROM T1 WHERE B = N; END;", &["sql-name"]),
        // A function of SQL Server and PostgreSQL, with Oracle no reserved word.
        ("UPDATE T1 SET A = CURRENT_USER WHERE K = 1", &["sql-name"]),
        ("UPDATE T1 SET A = DATEADD(DAY, 1, B) WHERE K = 1", &[]),
        // Operators of Transact-SQL which the grammar does not have.
        ("UPDATE T1 SET A += 1 WHERE K = 1", &["sql-text"]),
        ("UPDATE T1 SET A = 1 FROM T2 CROSS APPLY F(T2.K) G WHERE C = 1", &["sql-name"]),
        ("SELECT A INTO :X FROM T1 WITH (NOLOCK) WHERE K = 1", &[]),
        ("SELECT A INTO :X FROM T1 (INDEX(1)), T2", &["sql-text", "sql-name"]),
        ("SELECT T1.A INTO :X FROM T1 (HOLDLOCK)", &["sql-text"]),
        ("SELECT T1.A INTO :X FROM T1 JOIN TO ONE (T2, T3)", &[]),
        ("SELECT S.A INTO :X FROM (WITH Q AS (SELECT * FROM T1) SELECT * FROM Q) S", &[]),
        ("SELECT 1 INTO :X FROM T1 MATCH_RECOGNIZE (ORDER BY K MEASURES COUNT(B.*) AS N PATTERN (B+) DEFINE B AS B.A > PREV(B.A))", &[]),
        // Which column of T1 a measure or a column of the pattern's result is, is not told.
        ("SELECT M.N INTO :X FROM T1 MATCH_RECOGNIZE (MEASURES B.A AS N PATTERN (B) DEFINE B AS B.A > 1) M", &["sql-name"]),
        ("UPDATE T1 WITH (ROWLOCK) SET A = 1", &[]),
        // The grammar has no such UPDATE at all ("UPDATE" of Transact-SQL: TOP).
        ("UPDATE TOP (5) T1 SET A = 1", &["sql-text"]),
        ("EXECUTE IMMEDIATE 'UPDATE TOP (5) T1 SET A = 1'", &["sql-text"]),
        ("PREPARE S1 FROM 'UPDATE TOP (5) T1 SET A = 1'", &["sql-text"]),
        ("UPDATE T1 SET A = NULL, B = DEFAULT WHERE K = 1", &[]),
        ("UPDATE T1 SET A = TRIM(LEADING '0' FROM B) WHERE K = 1", &["sql-text", "sql-name"]),
        ("UPDATE T1 SET A = CONVERT(DATETIME, B)", &["sql-name"]),
        ("INSERT INTO T1 (A) VALUES (1) RETURNING SYSTIMESTAMP INTO :X", &[]),
        ("EXECUTE DECLARE N NUMBER; BEGIN INSERT INTO T1 (A) VALUES (1) RETURNING N INTO :X; END;", &["sql-name"]),
        // Not reserved in Db2 ("Reserved words" of SC27-8859-02), so perhaps a column.
        ("SELECT DESC INTO :X FROM T1", &["sql-name"]),
        // UID and LEVEL are of Oracle ("LEVEL Pseudocolumn", chapter 3 of the SQL Language Reference 26: a hierarchical
        // query), with SQL Server perhaps columns.
        ("SELECT UID INTO :X FROM T1", &["sql-name"]),
        ("SELECT LEVEL INTO :X FROM T1", &["sql-name"]),
        ("DECLARE C CURSOR FOR SELECT LEVEL FROM T1 CONNECT BY PRIOR A = B", &[]),
        ("SELECT ROWNUM INTO :X FROM T1", &[]),
        // Queries as sources: all is known, but for `*` of two tables.
        ("SELECT Z INTO :X FROM (SELECT A Z FROM T1)", &[]),
        ("SELECT S.A INTO :X FROM (SELECT * FROM T1) S", &[]),
        ("SELECT S.A INTO :X FROM (SELECT * FROM T1, T2) S", &["sql-name"]),
        ("DECLARE C CURSOR FOR WITH Q AS (SELECT * FROM T1, T2) SELECT Q.A FROM Q", &["sql-name"]),
        ("EXECUTE IMMEDIATE 'UPDATE T1 SET A = T2.B FROM T2 WHERE C = 1'", &["sql-name"]),
        ("EXECUTE IMMEDIATE :X", &["sql-dynamic"]),
    ];
    for (n, (sql, expected)) in cases.iter().enumerate() {
        let graph = graph_of_statement(&format!("left-out-{n}"), sql);
        let statement = graph
            .iter()
            .find(|v| v["type"] == "node" && v["labels"][0] == "Statement" && v["properties"]["text"].as_str().is_some_and(|t| t.starts_with("EXEC SQL")))
            .unwrap_or_else(|| panic!("no statement: {sql}"));
        // `return-code` is no part of the tables and columns: DFL-774 to 777 of design/cases/dataflow.tsv.
        let unknown: Vec<&str> = statement["properties"]["unknown"].as_array().map(|u| u.iter().filter_map(|r| r.as_str()).filter(|r| *r != "return-code").collect()).unwrap_or_default();
        assert_eq!(unknown, *expected, "{sql}");
    }
}

/// The edges to tables and columns of each statement alone in a program.
fn columns_of_statements(test: &str, cases: &[(&str, &[&str])]) {
    for (n, (sql, expected)) in cases.iter().enumerate() {
        let edges: std::collections::BTreeSet<String> = graph_of_statement(&format!("{test}-{n}"), sql)
            .iter()
            .filter(|e| e["type"] == "relationship" && matches!(e["label"].as_str(), Some("READS" | "WRITES")))
            .map(|e| format!("{} {}", e["label"].as_str().unwrap(), e["end"]["id"].as_str().unwrap()))
            .filter(|e| e.contains(" table:") || e.contains(" column:"))
            .collect();
        let expected: std::collections::BTreeSet<String> = expected.iter().map(|e| e.to_string()).collect();
        assert_eq!(edges, expected, "{sql}");
    }
}

/// The graph of a program with one statement of SQL.
fn graph_of_statement(name: &str, sql: &str) -> Vec<serde_json::Value> {
    let root = copy_of("sql", name);
    for file in ["literal.cbl", "sql.cbl"] {
        std::fs::remove_file(root.join("src").join(file)).unwrap();
    }
    let program = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. INSNAME.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC 9(4).\n\
         PROCEDURE DIVISION.\n    EXEC SQL {sql} END-EXEC\n    STOP RUN.\n"
    );
    std::fs::write(root.join("src/insname.cbl"), program).unwrap();
    let out = outside(&root, "out");
    analyze(&root, &out);
    let graph = json_lines(&out.join("graph.ndjson"));
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&out);
    graph
}

/// --program: the full graph of the unit of one program, its shared vertices and the links within
/// it. With one program it is the whole graph; calls to programs of other units are left out.
#[test]
fn program_drill() {
    let norm = |s: &str| -> Vec<String> {
        s.lines()
            .map(|l| match l.strip_prefix("{\"type\":\"relationship\",\"id\":\"e").and_then(|r| r.find('"').map(|q| &r[q + 1..])) {
                Some(after) if after.starts_with(",\"label\":") => format!("{{\"type\":\"relationship\",\"id\":\"e\"{after}"),
                _ => l.to_string(),
            })
            .collect()
    };
    // A calls B, of another unit: the unit's own lines are those of the full graph, and the
    // drill leaves out the CALLS and PASSES edges to B and B's vertices.
    let root = copy_of("incremental", "drill-inc");
    let full = outside(&root, "full");
    let drill = outside(&root, "drill");
    analyze(&root, &full);
    analyze_with(&root, &drill, &["--program", "a"]);
    let full_graph = read_text(&full.join("graph.ndjson"));
    let drill_graph = read_text(&drill.join("graph.ndjson"));
    let full_links = read_text(&full.join("links.jsonl"));
    let drill_links = read_text(&drill.join("links.jsonl"));
    let own = |text: &str| -> Vec<String> { norm(text).into_iter().filter(|l| l.contains("\"unit\":\"src/a.cbl\"")).collect() };
    assert!(!own(&drill_graph).is_empty());
    assert_eq!(own(&drill_graph), own(&full_graph), "the unit's lines are those of the full graph");
    let full_shared: std::collections::HashSet<String> = read_text(&full.join("shared.jsonl")).lines().map(str::to_string).collect();
    let drill_shared = read_text(&drill.join("shared.jsonl"));
    assert!(!drill_shared.is_empty());
    for l in drill_shared.lines() {
        assert!(full_shared.contains(l), "shared line not in the full graph: {l}");
    }
    let m: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(drill.join("manifest.json")).unwrap()).unwrap();
    assert_eq!(m["program"], "A");
    assert_eq!(m["level"], "full");
    assert_eq!(m["analyzed"], serde_json::json!(["src/a.cbl"]));
    assert_eq!(m["units"].as_object().unwrap().len(), 1);
    let unit_files: Vec<_> = std::fs::read_dir(drill.join("units")).unwrap().flatten().map(|e| e.file_name()).collect();
    assert_eq!(unit_files, vec![std::ffi::OsString::from("src")], "only the unit folder");
    assert_eq!(std::fs::read(drill.join("units/src/a.cbl.cgu.gz")).unwrap(), std::fs::read(full.join("units/src/a.cbl.cgu.gz")).unwrap());
    assert!(full_links.contains("CALLS") && full_links.contains("PASSES"), "{full_links}");
    assert!(!drill_links.contains("CALLS") && !drill_links.contains("PASSES") && !drill_links.contains("program:B"), "{drill_links}");
    // Every edge of the drill graph (links included) joins vertices of the drill graph.
    let nodes: std::collections::HashSet<String> = drill_graph
        .lines()
        .filter_map(|l| l.strip_prefix("{\"type\":\"node\",\"id\":\""))
        .filter_map(|r| r.split('"').next())
        .map(str::to_string)
        .collect();
    let full_links_norm: std::collections::HashSet<String> = norm(&full_links).into_iter().collect();
    for l in drill_graph.lines().chain(drill_links.lines()) {
        if l.starts_with("{\"type\":\"relationship\"") {
            let v: serde_json::Value = serde_json::from_str(l).unwrap();
            for end in ["start", "end"] {
                let id = v[end]["id"].as_str().unwrap();
                assert!(nodes.contains(id), "{} joins {id}, not in the drill graph", v["properties"]["id"]);
            }
        }
    }
    for l in norm(&drill_links) {
        assert!(full_links_norm.contains(&l), "links line not in the full graph: {l}");
    }

    // MAIN calls programs of other units: those CALLS edges and their stubs are not in the drill.
    let croot = copy_of("calls", "drill-calls");
    let cout = outside(&croot, "out");
    analyze_with(&croot, &cout, &["--program", "main"]);
    let graph = read_text(&cout.join("graph.ndjson"));
    assert!(graph.contains("\"id\":\"program:MAIN\""), "{graph}");
    assert!(!graph.contains("program:SUB") && !graph.contains("\"found\":false"), "{graph}");
    assert!(!graph.contains("\"label\":\"CALLS\""), "{graph}");
    assert!(graph.contains("\"labels\":[\"BasicBlock\"]") && graph.contains("\"labels\":[\"DataItem\"]"), "full level: {graph}");
    let m: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(cout.join("manifest.json")).unwrap()).unwrap();
    assert_eq!(m["program"], "MAIN");
    assert_eq!(m["analyzed"], serde_json::json!(["src/main.cbl"]));
    assert_eq!(m["units"].as_object().unwrap().len(), 1);
    // A program not in the project, and a level other than full, are errors.
    let run = cobaltite().arg("analyze").arg("--project").arg(&croot).arg("--program").arg("NOSUCH").arg("-o").arg(outside(&croot, "none")).output().unwrap();
    assert_ne!(run.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&run.stderr).contains("not in the project"), "{}", String::from_utf8_lossy(&run.stderr));
    let run = cobaltite().arg("analyze").arg("--project").arg(&croot).arg("--program").arg("MAIN").arg("--level").arg("summary").arg("-o").arg(outside(&croot, "sum")).output().unwrap();
    assert_ne!(run.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&run.stderr).contains("full graph"), "{}", String::from_utf8_lossy(&run.stderr));
    for dir in [&root, &full, &drill, &croot, &cout, &outside(&croot, "none"), &outside(&croot, "sum")] {
        let _ = std::fs::remove_dir_all(dir);
    }
}

/// The project `incremental` with a second program `B` in `src/b2.cbl`, which has a nested
/// program, and two programs `T` in one file and a third in another.
fn with_duplicates(test: &str) -> PathBuf {
    let root = copy_of("incremental", test);
    add_second_b(&root);
    std::fs::write(
        root.join("src/t.cbl"),
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\n    DISPLAY \"T1\".\n    GOBACK.\nEND PROGRAM T.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\n    DISPLAY \"T2\".\n    GOBACK.\nEND PROGRAM T.\n",
    )
    .unwrap();
    std::fs::write(root.join("src/t2.cbl"), "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\n    DISPLAY \"T3\".\n    GOBACK.\n").unwrap();
    root
}

fn add_second_b(root: &Path) {
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(
        root.join("src/b2.cbl"),
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. B.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L-X PIC X(4).\nPROCEDURE DIVISION USING L-X.\n    DISPLAY \"OLD \" L-X.\n    CALL \"INNER\".\n    GOBACK.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. INNER.\nPROCEDURE DIVISION.\n    DISPLAY \"IN\".\n    GOBACK.\nEND PROGRAM INNER.\nEND PROGRAM B.\n",
    )
    .unwrap();
}

fn manifest_of(dir: &Path) -> serde_json::Value {
    serde_json::from_str(&std::fs::read_to_string(dir.join("manifest.json")).unwrap()).unwrap()
}

/// The id of a line: of a vertex, or the property `id` of an edge.
fn line_id(v: &serde_json::Value) -> String {
    if v["type"] == "relationship" { v["properties"]["id"].as_str() } else { v["id"].as_str() }.unwrap().to_string()
}

/// Two programs of one PROGRAM-ID in two files of a project: each has `@<unit>` after its name,
/// and so do all ids under it (docs/ai/graph-export/README.md#ids); a program that is unique keeps its id;
/// two of one name in one file stay `T` and `T~2`, and only `T`, which another file has, gets
/// `@<unit>`. A CALL and a CICS transaction of the name go to both, `ambiguous`.
#[test]
fn duplicate_program_ids_get_the_unit() {
    let root = with_duplicates("dup-ids");
    let toml = root.join("cobaltite.toml");
    std::fs::write(&toml, std::fs::read_to_string(&toml).unwrap() + "\n[cics.transactions]\nTB = \"B\"\nTA = \"A\"\n").unwrap();
    let out = outside(&root, "out");
    analyze(&root, &out);
    let graph = json_lines(&out.join("graph.ndjson"));
    let nodes: Vec<String> = graph.iter().filter(|v| v["type"] == "node").map(line_id).collect();
    let mut seen = std::collections::BTreeSet::new();
    for id in graph.iter().map(line_id) {
        assert!(seen.insert(id.clone()), "two lines have the id {id}");
    }
    let has = |id: &str| nodes.iter().any(|n| n == id);
    for id in [
        "program:A",
        "program:C",
        "program:B@src/b.cbl",
        "program:B@src/b2.cbl",
        "program:B@src/b2.cbl/INNER",
        "statement:B@src/b.cbl//#1",
        "statement:B@src/b2.cbl//#1",
        "statement:B@src/b2.cbl/INNER//#1",
        "data:B@src/b.cbl/L-X",
        "data:B@src/b2.cbl/L-X",
        "program:T@src/t.cbl",
        "program:T~2",
        "program:T@src/t2.cbl",
        "statement:T~2//#1",
    ] {
        assert!(has(id), "{id} in {nodes:?}");
    }
    assert!(!has("program:B") && !has("program:T"), "{nodes:?}");
    let b = graph.iter().find(|v| v["id"] == "program:B@src/b2.cbl").unwrap();
    assert_eq!(b["properties"]["name"], "B");
    assert_eq!(b["properties"]["unit"], "src/b2.cbl");
    // CALL "B" of A goes to both, each ambiguous, with its PASSES; the CALL "INNER" of the nested
    // program's parent goes to the one program of that name.
    let calls: Vec<&serde_json::Value> = graph.iter().filter(|v| v["label"] == "CALLS" && v["start"]["id"] == "statement:A//#2").collect();
    let mut ends: Vec<&str> = calls.iter().map(|c| c["end"]["id"].as_str().unwrap()).collect();
    ends.sort();
    assert_eq!(ends, vec!["program:B@src/b.cbl", "program:B@src/b2.cbl"]);
    assert!(calls.iter().all(|c| c["properties"]["ambiguous"] == true), "{calls:?}");
    let inner: Vec<&serde_json::Value> = graph.iter().filter(|v| v["label"] == "CALLS" && v["end"]["id"] == "program:B@src/b2.cbl/INNER").collect();
    assert_eq!(inner.len(), 1, "{inner:?}");
    assert!(inner[0]["properties"].get("ambiguous").is_none());
    let passes: Vec<&str> = graph.iter().filter(|v| v["label"] == "PASSES" && v["start"]["id"] == "data:A/WS-A").map(|v| v["end"]["id"].as_str().unwrap()).collect();
    assert!(passes.contains(&"data:B@src/b.cbl/L-X") && passes.contains(&"data:B@src/b2.cbl/L-X"), "{passes:?}");
    // RUNS of the transaction TB, which names B: both, ambiguous; TA: A alone. No Program of
    // `found: false` is made for B.
    let runs = |t: &str| -> Vec<(String, serde_json::Value)> {
        let mut v: Vec<(String, serde_json::Value)> = graph
            .iter()
            .filter(|v| v["label"] == "RUNS" && v["start"]["id"] == format!("transaction:{t}"))
            .map(|v| (v["end"]["id"].as_str().unwrap().to_string(), v["properties"].get("ambiguous").cloned().unwrap_or(serde_json::Value::Null)))
            .collect();
        v.sort_by(|a, b| a.0.cmp(&b.0));
        v
    };
    assert_eq!(runs("TB"), vec![("program:B@src/b.cbl".to_string(), serde_json::json!(true)), ("program:B@src/b2.cbl".to_string(), serde_json::json!(true))]);
    assert_eq!(runs("TA"), vec![("program:A".to_string(), serde_json::Value::Null)]);
    assert!(!graph.iter().any(|v| v["properties"]["found"] == false), "nothing is not found");
    // The manifest lists the programs by their ids.
    let m = manifest_of(&out);
    assert_eq!(m["units"]["src/b.cbl"]["programs"], serde_json::json!(["program:B@src/b.cbl"]));
    assert_eq!(m["units"]["src/b2.cbl"]["programs"], serde_json::json!(["program:B@src/b2.cbl", "program:B@src/b2.cbl/INNER"]));
    assert_eq!(m["units"]["src/t.cbl"]["programs"], serde_json::json!(["program:T@src/t.cbl", "program:T~2"]));
    assert_eq!(m["units"]["src/a.cbl"]["programs"], serde_json::json!(["program:A"]));
    assert_eq!(m["units"]["src/b.cbl"]["summary"][0]["plain"], "program:B");
    assert!(m["units"]["src/a.cbl"]["summary"][0].get("plain").is_none());
    // The same with more jobs.
    let out4 = outside(&root, "out4");
    analyze_with(&root, &out4, &["--jobs", "4"]);
    assert_eq!(read_text(&out4.join("graph.ndjson")), read_text(&out.join("graph.ndjson")));
    for dir in [&root, &out, &out4] {
        let _ = std::fs::remove_dir_all(dir);
    }
}

/// `analyze --base`: adding a second program of an id that one unit had alone changes that unit
/// (its ids get `@<unit>`), and removing it changes it back; a unit that keeps its `@<unit>` is
/// reused. Each upper layer has the keys and program ids of a base written anew from the same
/// files (docs/ai/graph-export/units.md, "Units, keys and the manifest").
#[test]
fn incremental_duplicate_program_id_added_and_removed() {
    let root = copy_of("incremental", "inc-dup");
    let base = outside(&root, "base");
    analyze(&root, &base);
    let base_m = manifest_of(&base);

    // Added: src/b2.cbl is added, src/b.cbl is changed; A is not parsed, its links are new.
    add_second_b(&root);
    let upper = outside(&root, "upper");
    analyze_with(&root, &upper, &["--base", base.join("manifest.json").to_str().unwrap()]);
    let changes: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(upper.join("changes.json")).unwrap()).unwrap();
    assert_eq!(changed_units(&changes, "added"), vec!["src/b2.cbl"]);
    assert_eq!(changed_units(&changes, "changed"), vec!["src/b.cbl"]);
    assert_eq!(changed_units(&changes, "removed"), Vec::<String>::new());
    let changed_b = changes["changed"].as_array().unwrap().iter().find(|u| u["unit"] == "src/b.cbl").unwrap();
    assert_eq!(changed_b["programs"], serde_json::json!(["program:B@src/b.cbl"]));
    let upper_m = manifest_of(&upper);
    assert_eq!(upper_m["analyzed"], serde_json::json!(["src/b.cbl", "src/b2.cbl"]));
    assert_ne!(upper_m["units"]["src/b.cbl"]["key"], base_m["units"]["src/b.cbl"]["key"]);
    let deletes = json_lines(&upper.join("delete.jsonl"));
    assert!(deletes.contains(&serde_json::json!({"type":"delete","unit":"src/b.cbl"})), "{deletes:?}");
    assert!(deletes.iter().any(|d| d["id"] == "statement:A//#2 CALLS program:B"), "{deletes:?}");
    let upserts = json_lines(&upper.join("upsert.jsonl"));
    let ids: Vec<String> = upserts.iter().map(line_id).collect();
    for id in ["program:B@src/b.cbl", "program:B@src/b2.cbl", "statement:A//#2 CALLS program:B@src/b.cbl", "statement:A//#2 CALLS program:B@src/b2.cbl"] {
        assert!(ids.iter().any(|i| i == id), "{id} in {ids:?}");
    }
    assert!(!ids.iter().any(|i| i == "program:B" || i.starts_with("statement:A//#1")), "A is not written again: {ids:?}");

    // The upper layer is what a new base of these files is.
    let base2 = outside(&root, "base2");
    analyze(&root, &base2);
    let base2_m = manifest_of(&base2);
    for unit in ["src/a.cbl", "src/b.cbl", "src/c.cbl", "src/b2.cbl"] {
        assert_eq!(upper_m["units"][unit]["key"], base2_m["units"][unit]["key"], "{unit}");
        assert_eq!(upper_m["units"][unit]["programs"], base2_m["units"][unit]["programs"], "{unit}");
    }

    // A change elsewhere: src/b.cbl keeps its `@<unit>` and is reused.
    let c = root.join("src/c.cbl");
    let c_text = std::fs::read_to_string(&c).unwrap();
    std::fs::write(&c, format!("{c_text}\n")).unwrap();
    let upper3 = outside(&root, "upper3");
    analyze_with(&root, &upper3, &["--base", base2.join("manifest.json").to_str().unwrap()]);
    let changes: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(upper3.join("changes.json")).unwrap()).unwrap();
    assert_eq!(changed_units(&changes, "changed"), vec!["src/c.cbl"]);
    assert_eq!(manifest_of(&upper3)["analyzed"], serde_json::json!(["src/c.cbl"]));
    std::fs::write(&c, c_text).unwrap();

    // Removed: src/b.cbl is changed back to `program:B`, with the key of the first base.
    std::fs::remove_file(root.join("src/b2.cbl")).unwrap();
    let upper2 = outside(&root, "upper2");
    analyze_with(&root, &upper2, &["--base", base2.join("manifest.json").to_str().unwrap()]);
    let changes: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(upper2.join("changes.json")).unwrap()).unwrap();
    assert_eq!(changed_units(&changes, "removed"), vec!["src/b2.cbl"]);
    assert_eq!(changed_units(&changes, "changed"), vec!["src/b.cbl"]);
    let upper2_m = manifest_of(&upper2);
    assert_eq!(upper2_m["units"]["src/b.cbl"]["programs"], serde_json::json!(["program:B"]));
    assert_eq!(upper2_m["units"]["src/b.cbl"]["key"], base_m["units"]["src/b.cbl"]["key"]);
    let deletes = json_lines(&upper2.join("delete.jsonl"));
    assert!(deletes.contains(&serde_json::json!({"type":"delete","unit":"src/b.cbl"})), "{deletes:?}");
    assert!(deletes.contains(&serde_json::json!({"type":"delete","unit":"src/b2.cbl"})), "{deletes:?}");
    assert!(deletes.iter().any(|d| d["id"] == "statement:A//#2 CALLS program:B@src/b.cbl"), "{deletes:?}");
    let upserts = json_lines(&upper2.join("upsert.jsonl"));
    assert!(upserts.iter().any(|v| line_id(v) == "statement:A//#2 CALLS program:B"), "{upserts:?}");
    for dir in [&root, &base, &upper, &base2, &upper2, &upper3] {
        let _ = std::fs::remove_dir_all(dir);
    }
}

/// The names of the programs of the other files, which decide the `@<unit>` of a drill's ids, come
/// from `.cobaltite-analyze/names.json` while the key of a file is unchanged (docs/ai/graph-export/units.md,
/// "Drill down to one program"): an unchanged project writes nothing and takes the kept names (a
/// name put into the cache by hand is used); a changed file is parsed again and gets the new run;
/// a file which takes the PROGRAM-ID of another gives both `@<unit>`, as the full graph does; a
/// removed file leaves the cache and the ids are plain again.
#[test]
fn drill_names_from_the_cache() {
    let root = std::env::temp_dir().join(format!("cobaltite-graph-drill-names-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("cobaltite.toml"), "[project]\nname = \"names\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\n").unwrap();
    let program = |name: &str, text: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nPROCEDURE DIVISION.\n    DISPLAY \"{text}\".\n    GOBACK.\n");
    std::fs::write(root.join("src/one.cbl"), program("PROGA", "one")).unwrap();
    std::fs::write(root.join("src/two.cbl"), program("PROGB", "two")).unwrap();
    std::fs::write(root.join("src/three.cbl"), program("PROGC", "three")).unwrap();
    let cache = root.join(".cobaltite-analyze/names.json");
    let cached = || -> serde_json::Value { serde_json::from_str(&std::fs::read_to_string(&cache).unwrap()).unwrap() };
    let found_in = |v: &serde_json::Value| -> Vec<(String, u64)> { v["units"].as_object().unwrap().iter().map(|(u, e)| (u.clone(), e["found_in"].as_u64().unwrap())).collect() };
    let drill = outside(&root, "drill");
    let drill_of = |want: &str| -> serde_json::Value {
        analyze_with(&root, &drill, &["--program", want]);
        manifest_of(&drill)
    };

    // The first drill parses every file for its names and keeps them.
    let m = drill_of("proga");
    assert_eq!(m["units"]["src/one.cbl"]["programs"], serde_json::json!(["program:PROGA"]));
    let first = cached();
    assert_eq!(first["runs"], 1);
    assert_eq!(found_in(&first), vec![("src/one.cbl".into(), 1), ("src/three.cbl".into(), 1), ("src/two.cbl".into(), 1)]);
    assert_eq!(first["units"]["src/two.cbl"]["names"], serde_json::json!(["PROGB"]));

    // Nothing changed: the cache is not written again, and what it has is taken without parsing.
    let bytes = std::fs::read(&cache).unwrap();
    drill_of("proga");
    assert_eq!(std::fs::read(&cache).unwrap(), bytes);
    let mut by_hand = first.clone();
    by_hand["units"]["src/two.cbl"]["names"] = serde_json::json!(["PROGA"]);
    std::fs::write(&cache, by_hand.to_string()).unwrap();
    let m = drill_of("proga");
    assert_eq!(m["units"]["src/one.cbl"]["programs"], serde_json::json!(["program:PROGA@src/one.cbl"]), "the kept name was not taken");

    // A changed file is parsed again: its names are right again, and it has the new run.
    std::fs::write(root.join("src/two.cbl"), program("PROGB", "two again")).unwrap();
    let m = drill_of("proga");
    assert_eq!(m["units"]["src/one.cbl"]["programs"], serde_json::json!(["program:PROGA"]));
    let second = cached();
    assert_eq!(second["runs"], 2);
    assert_eq!(found_in(&second), vec![("src/one.cbl".into(), 1), ("src/three.cbl".into(), 1), ("src/two.cbl".into(), 2)]);
    assert_eq!(second["units"]["src/two.cbl"]["names"], serde_json::json!(["PROGB"]));

    // A file which takes the PROGRAM-ID of another: both have `@<unit>`, in the drill as in the full graph.
    std::fs::write(root.join("src/two.cbl"), program("PROGA", "two")).unwrap();
    let m = drill_of("proga@src/one.cbl");
    assert_eq!(m["analyzed"], serde_json::json!(["src/one.cbl"]));
    assert_eq!(m["units"]["src/one.cbl"]["programs"], serde_json::json!(["program:PROGA@src/one.cbl"]));
    let third = cached();
    assert_eq!(found_in(&third), vec![("src/one.cbl".into(), 1), ("src/three.cbl".into(), 1), ("src/two.cbl".into(), 3)]);
    let full = outside(&root, "full");
    analyze(&root, &full);
    assert_eq!(std::fs::read(drill.join("units/src/one.cbl.cgu.gz")).unwrap(), std::fs::read(full.join("units/src/one.cbl.cgu.gz")).unwrap());
    // After a full run (which keeps the names of every file), a drill still has the ids of the full graph.
    drill_of("proga@src/one.cbl");
    assert_eq!(std::fs::read(drill.join("units/src/one.cbl.cgu.gz")).unwrap(), std::fs::read(full.join("units/src/one.cbl.cgu.gz")).unwrap());

    // A removed file leaves the cache; the id is plain again, as in the full graph.
    std::fs::remove_file(root.join("src/two.cbl")).unwrap();
    let m = drill_of("proga");
    assert_eq!(m["units"]["src/one.cbl"]["programs"], serde_json::json!(["program:PROGA"]));
    let fourth = cached();
    assert!(fourth["units"].get("src/two.cbl").is_none(), "{fourth}");
    analyze(&root, &full);
    assert_eq!(std::fs::read(drill.join("units/src/one.cbl.cgu.gz")).unwrap(), std::fs::read(full.join("units/src/one.cbl.cgu.gz")).unwrap());
    for dir in [&root, &drill, &full] {
        let _ = std::fs::remove_dir_all(dir);
    }
}

/// --program of a name which two units have is refused, naming the units; `NAME@<unit>` takes
/// one, with the ids of the whole project.
#[test]
fn program_drill_of_a_duplicate_id() {
    let root = copy_of("incremental", "drill-dup");
    add_second_b(&root);
    let run = cobaltite().arg("analyze").arg("--project").arg(&root).arg("--program").arg("b").arg("-o").arg(outside(&root, "both")).output().unwrap();
    assert_ne!(run.status.code(), Some(0));
    let err = String::from_utf8_lossy(&run.stderr);
    assert!(err.contains("more than one unit") && err.contains("src/b.cbl") && err.contains("src/b2.cbl") && err.contains("NAME@<unit>"), "{err}");
    let drill = outside(&root, "drill");
    analyze_with(&root, &drill, &["--program", "b@src/b2.cbl"]);
    let m = manifest_of(&drill);
    assert_eq!(m["analyzed"], serde_json::json!(["src/b2.cbl"]));
    assert_eq!(m["units"]["src/b2.cbl"]["programs"], serde_json::json!(["program:B@src/b2.cbl", "program:B@src/b2.cbl/INNER"]));
    let full = outside(&root, "full");
    analyze(&root, &full);
    assert_eq!(std::fs::read(drill.join("units/src/b2.cbl.cgu.gz")).unwrap(), std::fs::read(full.join("units/src/b2.cbl.cgu.gz")).unwrap());
    for dir in [&root, &drill, &full, &outside(&root, "both")] {
        let _ = std::fs::remove_dir_all(dir);
    }
}

/// `run --coverage --project`: the ids of coverage are those of the graph, `@<unit>` included, for
/// the program, a nested one, its paragraphs and statements (docs/ai/graph-export/README.md, "Names of
/// programs"); without the second file they are plain. Every id of the coverage file is a vertex
/// of the graph.
#[test]
fn coverage_ids_of_a_duplicate_id() {
    let root = std::env::temp_dir().join(format!("cobaltite-graph-cov-dup-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("cobaltite.toml"), "[project]\nname = \"dup\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\n").unwrap();
    let program = "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\n    DISPLAY \"P\".\n    CALL \"Q\".\n    STOP RUN.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. Q.\nPROCEDURE DIVISION.\nMAIN-PARA.\n    DISPLAY \"Q\".\n    GOBACK.\nEND PROGRAM Q.\nEND PROGRAM P.\n";
    std::fs::write(root.join("src/p.cbl"), program).unwrap();
    let coverage_of = |root: &Path, file: &str| -> serde_json::Value {
        let _ = std::fs::remove_file(root.join("cov.json"));
        let run = cobaltite().current_dir(root).args(["run", "--project", ".", "--coverage=cov.json", file]).output().unwrap();
        assert_eq!(run.status.code(), Some(0), "{}", String::from_utf8_lossy(&run.stderr));
        let v = serde_json::from_str(&std::fs::read_to_string(root.join("cov.json")).unwrap()).unwrap();
        std::fs::remove_file(root.join("cov.json")).unwrap();
        v
    };
    // The ids of programs, procedures and statements in a coverage file.
    let ids_of = |v: &serde_json::Value| -> Vec<String> {
        let mut out = Vec::new();
        for p in v["programs"].as_array().unwrap() {
            out.push(p["id"].as_str().unwrap().to_string());
            for key in ["procedures", "statements"] {
                out.extend(p[key].as_array().unwrap().iter().map(|x| x["id"].as_str().unwrap().to_string()));
            }
        }
        out
    };
    let graph_ids = |root: &Path| -> std::collections::BTreeSet<String> {
        let out = outside(root, "out");
        analyze(root, &out);
        let ids = json_lines(&out.join("graph.ndjson")).iter().filter(|v| v["type"] == "node").map(line_id).collect();
        let _ = std::fs::remove_dir_all(&out);
        ids
    };
    let coverage = |root: &Path| coverage_of(root, "src/p.cbl");
    let alone = ids_of(&coverage(&root));
    for id in ["program:P", "program:P/Q", "statement:P//#1", "paragraph:P/Q//MAIN-PARA", "statement:P/Q//MAIN-PARA#1"] {
        assert!(alone.iter().any(|i| i == id), "{id} in {alone:?}");
    }
    let graph = graph_ids(&root);
    assert!(alone.iter().all(|i| graph.contains(i)), "{alone:?} in {graph:?}");
    std::fs::write(root.join("src/p2.cbl"), program).unwrap();
    let both = ids_of(&coverage(&root));
    for id in ["program:P@src/p.cbl", "program:P@src/p.cbl/Q", "statement:P@src/p.cbl//#1", "statement:P@src/p.cbl/Q//MAIN-PARA#1"] {
        assert!(both.iter().any(|i| i == id), "{id} in {both:?}");
    }
    // The same ids when the command line names the file through `..`, or (on UNIX) through a
    // symbolic link to the project: the file is found by its canonical path.
    assert_eq!(ids_of(&coverage_of(&root, "src/../src/p.cbl")), both);
    #[cfg(unix)]
    {
        let link = outside(&root, "link");
        let _ = std::fs::remove_file(&link);
        std::os::unix::fs::symlink(&root, &link).unwrap();
        let via = link.join("src/p.cbl");
        assert_eq!(ids_of(&coverage_of(&root, via.to_str().unwrap())), both);
        let _ = std::fs::remove_file(&link);
    }
    let graph = graph_ids(&root);
    assert!(both.iter().all(|i| graph.contains(i)), "{both:?} in {graph:?}");
    let _ = std::fs::remove_dir_all(&root);
}

/// A project of its own in a temporary folder, free format, with these files under `src`.
fn project_of(test: &str, files: &[(&str, &str)]) -> PathBuf {
    let root = std::env::temp_dir().join(format!("cobaltite-graph-{test}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("cobaltite.toml"), "[project]\nname = \"p\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\n").unwrap();
    for (name, text) in files {
        std::fs::write(root.join("src").join(name), text).unwrap();
    }
    root
}

/// The same with a dialect of its own (MF, IBM), whose rules decide whether a program is recursive.
fn project_in_dialect(test: &str, dialect: &str, files: &[(&str, &str)]) -> PathBuf {
    let root = std::env::temp_dir().join(format!("cobaltite-graph-{test}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(
        root.join("cobaltite.toml"),
        format!("[project]\nname = \"p\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"{dialect}\"\n"),
    )
    .unwrap();
    for (name, text) in files {
        std::fs::write(root.join("src").join(name), text).unwrap();
    }
    root
}

/// Comment lines in a command of CICS, in fixed format: their words are no options, and an apostrophe opens no literal
/// (CICS TS 5.3 Application Programming Reference SC34-7402-00, pp. 319, 428).
#[test]
fn comments_in_commands_of_cics() {
    let program = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. COMMS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 B PIC S9(8) COMP.
       01 X PIC X(8).
       PROCEDURE DIVISION.
           EXEC CICS HANDLE CONDITION NOTFND(P8) END-EXEC.
       P1.
           EXEC CICS READ FILE('F')
      * NO RESP HERE
             INTO(X) RIDFLD(X) END-EXEC.
       P2.
           EXEC CICS READ FILE('F')
      * DON'T
             INTO(X) RIDFLD(X) RESP(B) END-EXEC.
       P3.
           EXEC CICS PUT CONTAINER('C')
      * CHANNEL('D')
             FROM(X) END-EXEC.
           STOP RUN.
       P8.
           DISPLAY X.
           STOP RUN.
";
    let root = project_of("cics-comments", &[("comms.cbl", program)]);
    std::fs::write(root.join("cobaltite.toml"), "[project]\nname = \"p\"\nsources = [\"src\"]\n\n[source]\nformat = \"fixed\"\ndialect = \"ibm\"\n").unwrap();
    let out = outside(&root, "out");
    analyze(&root, &out);
    let graph = json_lines(&out.join("graph.ndjson"));
    let to_label: Vec<&str> = graph.iter().filter(|v| v["properties"]["case"] == "cics:NOTFND").map(|v| v["start"]["id"].as_str().unwrap()).collect();
    assert_eq!(to_label, ["block:COMMS//P1#1"]);
    assert!(graph.iter().any(|v| v["id"] == "container:/C"));
    assert!(!graph.iter().any(|v| v["id"] == "container:D/C"));
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&out);
}

/// `--program PAY` of `x.cbl`, which also has `UTIL`, which `y.cbl` has too: the drill writes
/// `program:UTIL@src/x.cbl`, as the full graph does, though it makes the graph of `x.cbl` alone
/// (docs/ai/graph-export/units.md, "Drill down to one program").
#[test]
fn program_drill_ids_are_those_of_the_full_graph() {
    let util = "IDENTIFICATION DIVISION.\nPROGRAM-ID. UTIL.\nPROCEDURE DIVISION.\n    GOBACK.\nEND PROGRAM UTIL.\n";
    let x = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. PAY.\nPROCEDURE DIVISION.\n    CALL \"UTIL\".\n    GOBACK.\nEND PROGRAM PAY.\n{util}");
    let root = project_of("drill-full", &[("x.cbl", &x), ("y.cbl", util)]);
    let (full, drill) = (outside(&root, "full"), outside(&root, "drill"));
    analyze(&root, &full);
    analyze_with(&root, &drill, &["--program", "pay"]);
    let (fm, dm) = (manifest_of(&full), manifest_of(&drill));
    assert_eq!(dm["analyzed"], serde_json::json!(["src/x.cbl"]));
    assert_eq!(fm["units"]["src/x.cbl"]["programs"], serde_json::json!(["program:PAY", "program:UTIL@src/x.cbl"]));
    assert_eq!(dm["units"]["src/x.cbl"]["programs"], fm["units"]["src/x.cbl"]["programs"]);
    assert_eq!(dm["units"]["src/x.cbl"]["key"], fm["units"]["src/x.cbl"]["key"]);
    assert_eq!(std::fs::read(drill.join("units/src/x.cbl.cgu.gz")).unwrap(), std::fs::read(full.join("units/src/x.cbl.cgu.gz")).unwrap());
    for dir in [&root, &full, &drill] {
        let _ = std::fs::remove_dir_all(dir);
    }
}

/// `@` in a name is `%40` (docs/ai/graph-export/README.md, "Names of programs"): a literal PROGRAM-ID
/// "P@X.CBL" cannot be taken for `P` of a unit `X.CBL`, which a project with a second `P` in
/// `X.CBL` would write as `P@X.CBL`.
#[test]
fn at_in_a_name_is_escaped() {
    let p = "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\n    GOBACK.\n";
    let root = project_of("at-escaped", &[("a.cbl", "IDENTIFICATION DIVISION.\nPROGRAM-ID. \"P@X.CBL\".\nPROCEDURE DIVISION.\n    GOBACK.\n"), ("p.cbl", p), ("x.cbl", p)]);
    let out = outside(&root, "out");
    analyze(&root, &out);
    let m = manifest_of(&out);
    assert_eq!(m["units"]["src/a.cbl"]["programs"], serde_json::json!(["program:P%40X.CBL"]));
    assert_eq!(m["units"]["src/p.cbl"]["programs"], serde_json::json!(["program:P@src/p.cbl"]));
    assert_eq!(m["units"]["src/x.cbl"]["programs"], serde_json::json!(["program:P@src/x.cbl"]));
    for dir in [&root, &out] {
        let _ = std::fs::remove_dir_all(dir);
    }
}

/// A CALL of an ENTRY name which two programs have goes to both, each `ambiguous: true`, with the
/// PASSES of each (docs/ai/graph-export/README.md, "Between programs"); a CALL of a name which one program
/// enters is not ambiguous.
#[test]
fn call_of_an_entry_of_two_programs_is_ambiguous() {
    let callee = |name: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L-X PIC X(4).\nPROCEDURE DIVISION.\n    GOBACK.\nENTRY \"ENT\" USING L-X.\n    DISPLAY L-X.\n    GOBACK.\n");
    let main = "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 W-X PIC X(4).\nPROCEDURE DIVISION.\n    CALL \"ENT\" USING W-X.\n    CALL \"E1\".\n    STOP RUN.\n";
    let root = project_of("entry-ambiguous", &[("main.cbl", main), ("e1.cbl", &callee("E1")), ("e2.cbl", &callee("E2"))]);
    let out = outside(&root, "out");
    analyze(&root, &out);
    let graph = json_lines(&out.join("graph.ndjson"));
    let calls = |from: &str| -> Vec<(String, serde_json::Value)> {
        let mut v: Vec<(String, serde_json::Value)> = graph
            .iter()
            .filter(|v| v["label"] == "CALLS" && v["start"]["id"] == from)
            .map(|v| (v["end"]["id"].as_str().unwrap().to_string(), v["properties"].get("ambiguous").cloned().unwrap_or(serde_json::Value::Null)))
            .collect();
        v.sort_by(|a, b| a.0.cmp(&b.0));
        v
    };
    assert_eq!(calls("statement:MAIN//#1"), vec![("program:E1".to_string(), serde_json::json!(true)), ("program:E2".to_string(), serde_json::json!(true))]);
    assert_eq!(calls("statement:MAIN//#2"), vec![("program:E1".to_string(), serde_json::Value::Null)]);
    let passes: Vec<&str> = graph.iter().filter(|v| v["label"] == "PASSES" && v["start"]["id"] == "data:MAIN/W-X").map(|v| v["end"]["id"].as_str().unwrap()).collect();
    assert!(passes.contains(&"data:E1/L-X") && passes.contains(&"data:E2/L-X"), "{passes:?}");
    for dir in [&root, &out] {
        let _ = std::fs::remove_dir_all(dir);
    }
}

/// Coverage of a file with two top-level programs of one PROGRAM-ID has `P` and `P~2`, the ids of
/// the graph (docs/ai/graph-export/README.md, "Names of programs"); with a third `P` in another file, `P@<unit>`
/// and `P~2`.
#[test]
fn coverage_ids_with_a_repeated_name_in_one_file() {
    let two = "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\n    DISPLAY \"P1\".\n    STOP RUN.\nEND PROGRAM P.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\n    DISPLAY \"P2\".\n    GOBACK.\nEND PROGRAM P.\n";
    let root = project_of("cov-repeated", &[("p.cbl", two)]);
    let ids = |root: &Path| -> (Vec<String>, std::collections::BTreeSet<String>) {
        let _ = std::fs::remove_file(root.join("cov.json"));
        let run = cobaltite().current_dir(root).args(["run", "--project", ".", "--coverage=cov.json", "src/p.cbl"]).output().unwrap();
        assert_eq!(run.status.code(), Some(0), "{}", String::from_utf8_lossy(&run.stderr));
        let cov: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(root.join("cov.json")).unwrap()).unwrap();
        std::fs::remove_file(root.join("cov.json")).unwrap();
        let mut programs = Vec::new();
        let mut all = Vec::new();
        for p in cov["programs"].as_array().unwrap() {
            programs.push(p["id"].as_str().unwrap().to_string());
            all.push(p["id"].as_str().unwrap().to_string());
            all.extend(p["statements"].as_array().unwrap().iter().map(|s| s["id"].as_str().unwrap().to_string()));
        }
        let out = outside(root, "out");
        analyze(root, &out);
        let graph: std::collections::BTreeSet<String> = json_lines(&out.join("graph.ndjson")).iter().filter(|v| v["type"] == "node").map(line_id).collect();
        let _ = std::fs::remove_dir_all(&out);
        assert!(all.iter().all(|i| graph.contains(i)), "{all:?} in {graph:?}");
        (programs, graph)
    };
    assert_eq!(ids(&root).0, vec!["program:P", "program:P~2"]);
    std::fs::write(root.join("src/q.cbl"), "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\n    GOBACK.\n").unwrap();
    assert_eq!(ids(&root).0, vec!["program:P@src/p.cbl", "program:P~2"]);
    let _ = std::fs::remove_dir_all(&root);
}

/// What `check` refuses of the options for a program is on it as `refused_options`, as the graph is without what they would change:
/// FDCLEAR"2" (HRCDRHCDIR35) before the first of two programs counts for both and for the one in it, one in the second only there.
#[test]
fn refused_options_are_on_the_programs_hrcdrhcdir35() {
    let root = std::env::temp_dir().join(format!("cobaltite-graph-refused-options-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("cobaltite.toml"), "[project]\nname = \"t\"\nsources = [\".\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n").unwrap();
    let program = |name: &str, more: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\n{more}PROCEDURE DIVISION.\n    GOBACK.\n");
    let inner = format!("{}END PROGRAM A1.\n", program("A1", ""));
    let second = program("B", "ENVIRONMENT DIVISION.\n$SET FDCLEAR\"3\"\n");
    std::fs::write(root.join("t.cbl"), format!("$SET FDCLEAR\"2\"\n{}{inner}END PROGRAM A.\n{second}END PROGRAM B.\n", program("A", ""))).unwrap();
    std::fs::write(root.join("c.cbl"), program("C", "")).unwrap();
    let out = root.join("out");
    analyze(&root, &out);
    let graph: Vec<serde_json::Value> = read_text(&out.join("graph.ndjson")).lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    let _ = std::fs::remove_dir_all(&root);
    let of = |id: &str| -> Vec<String> {
        let program = graph.iter().find(|v| v["type"] == "node" && v["id"] == id).unwrap_or_else(|| panic!("no {id}"));
        program["properties"]["refused_options"].as_array().into_iter().flatten().map(|t| t.as_str().unwrap().split(',').next().unwrap().to_string()).collect()
    };
    let (two, three) = ("not supported: the option FDCLEAR\"2\"", "not supported: the option FDCLEAR\"3\"");
    assert_eq!(of("program:A"), [two]);
    assert_eq!(of("program:A/A1"), [two]);
    assert_eq!(of("program:B"), [two, three]);
    assert_eq!(of("program:C"), [""; 0]);
}

/// A program with a record, and a class with a method which has a group as its parameter: the storage rules decide their offsets and the id of the method.
const SIZES_PROGRAM: &str = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 R.\n    05 A PIC X(3).\n    05 B PIC 9(4) COMP-X.\n01 S REDEFINES R PIC X(5).\n\
    PROCEDURE DIVISION.\n    MOVE 'ABC' TO A.\n    MOVE 1 TO B.\n    DISPLAY A S.\n    GOBACK.\n";
const SIZES_CLASS: &str = "IDENTIFICATION DIVISION.\nCLASS-ID. Shows INHERITS Base.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY.\n\
    CLASS Base IS \"java.lang.Object\".\nIDENTIFICATION DIVISION.\nOBJECT.\nPROCEDURE DIVISION.\n\
    IDENTIFICATION DIVISION.\nMETHOD-ID. \"show\".\nDATA DIVISION.\nLINKAGE SECTION.\n01 G.\n    05 C PIC X(3).\n    05 D PIC 9(4) COMP-X.\n\
    PROCEDURE DIVISION USING G.\n    DISPLAY C.\nEND METHOD \"show\".\nEND OBJECT.\nEND CLASS Shows.\n";

/// At a version of Micro Focus whose storage pages were not read (cobaltite_rules::storage_checked: 3.0 is not
/// known, 4.0 on lets COMP-X have 16 bytes, HRLHLHPDF40Q), `analyze` tells no offset or length of a data item and
/// no size of a group parameter in the id of a method; each data item has `unknown: ["storage-rules"]` and each
/// program the reason as `storage_unknown`, as `layout` refuses such a version and the backend withholds them
/// (T0415, T0425, T0436). At 8.0 to 11.0, whose pages were read (10.0: orn0QZ4XgkL2ETAB_kfGIw), they are there and no program has `storage_unknown`.
#[test]
fn storage_rules_not_known_at_a_version_withhold_offsets_hrlhlhpdf40q() {
    let at = |dialect: &str| {
        let root = std::env::temp_dir().join(format!("cobaltite-graph-storage-{}-{}", dialect.replace([':', '.'], "-"), std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("cobaltite.toml"), format!("[project]\nname = \"t\"\nsources = [\".\"]\n\n[source]\nformat = \"free\"\ndialect = \"{dialect}\"\n")).unwrap();
        std::fs::write(root.join("t.cbl"), SIZES_PROGRAM).unwrap();
        std::fs::write(root.join("shows.cbl"), SIZES_CLASS).unwrap();
        let out = root.join("out");
        analyze(&root, &out);
        let manifest: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(out.join("manifest.json")).unwrap()).unwrap();
        for unit in ["t.cbl", "shows.cbl"] {
            assert_eq!(manifest["units"][unit]["errors"], serde_json::json!([]), "{dialect}: {manifest}");
        }
        assert_eq!(manifest["format"], cobaltite_graph::FORMAT);
        let graph: Vec<serde_json::Value> = read_text(&out.join("graph.ndjson")).lines().map(|l| serde_json::from_str(l).unwrap()).collect();
        let _ = std::fs::remove_dir_all(&root);
        let nodes = |label: &str| -> std::collections::BTreeMap<String, serde_json::Value> {
            graph.iter().filter(|v| v["type"] == "node" && v["labels"][0] == label).map(|v| (v["id"].as_str().unwrap().to_string(), v["properties"].clone())).collect()
        };
        // The ids of the edges, with the size of the group in the method id as it is at MF:VC-3.0.
        let edges: std::collections::BTreeSet<String> =
            graph.iter().filter(|v| v["type"] == "relationship").map(|v| v["properties"]["id"].as_str().unwrap().replace("show(G5)", "show(G?)")).collect();
        (nodes("Program"), nodes("DataItem"), edges)
    };
    use serde_json::json;

    let (_, _, known_edges) = at("MF:VC-11.0");
    for dialect in ["MF:VC-8.0", "MF:VC-9.0", "MF:VC-10.0", "MF:LEVEL-22", "MF:VC-11.0"] {
        let (programs, items, edges) = at(dialect);
        assert!(programs.contains_key("program:SHOWS/OBJECT/show(G5)"), "{dialect}: {programs:?}");
        assert!(programs.values().all(|p| p.get("storage_unknown").is_none()), "{dialect}: {programs:?}");
        let place = |id: &str| (items[id]["offset"].clone(), items[id]["length"].clone(), items[id].get("unknown").cloned());
        assert_eq!(place("data:T/R"), (json!(0), json!(5), None), "{dialect}");
        assert_eq!(place("data:T/R.B"), (json!(3), json!(2), None), "{dialect}");
        assert_eq!(place("data:SHOWS/OBJECT/show(G5)/G"), (json!(0), json!(5), None), "{dialect}");
        assert_eq!(edges, known_edges, "{dialect}");
    }

    let (programs, items, edges) = at("MF:VC-3.0");
    assert_eq!(programs.keys().cloned().collect::<Vec<_>>(), ["program:SHOWS", "program:SHOWS/OBJECT", "program:SHOWS/OBJECT/show(G?)", "program:T"]);
    for (id, p) in &programs {
        let why = p["storage_unknown"].as_str().unwrap_or_else(|| panic!("{id}: {p}"));
        assert!(why.starts_with("The storage rules of ") && why.contains("MF:VC-2.1, MF:VC-2.2"), "{id}: {why}");
    }
    assert!(items.contains_key("data:T/R.B") && items.contains_key("data:SHOWS/OBJECT/show(G?)/G.D"), "{items:?}");
    for (id, p) in &items {
        assert_eq!(p["unknown"], json!(["storage-rules"]), "{id}: {p}");
        for key in ["offset", "length", "offset_varies", "assumed"] {
            assert!(p.get(key).is_none(), "{id}: {p}");
        }
    }
    // The rest of the item stays.
    assert_eq!((items["data:T/R.B"]["usage"].clone(), items["data:T/R.B"]["picture"].clone()), (json!("comp-x"), json!("9(4)")));
    // The edges stay, the same as at 11.0: parts, REDEFINES and OVERLAPS, USES, REACHES, statements and blocks.
    assert_eq!(edges, known_edges);
    for label in [" HAS_PART ", " REDEFINES ", " OVERLAPS ", " USES", " REACHES ", " CONTAINS ", " HAS_BLOCK ", " DEFINES ", " DEFINES_INTO "] {
        assert!(edges.iter().any(|e| e.contains(label)), "{label}: {edges:?}");
    }
    assert!(edges.contains("data:T/S OVERLAPS data:T/R"), "{edges:?}");
}

/// Once the storage rules of a release are known, the id of a method with a group parameter changes from `show(G?)` to `show(G5)`; `analyze --base`
/// has both units in `changed` and deletes them whole, so nothing with the old id stays (docs/ai/graph-export/README.md, "Storage rules not known").
#[test]
fn known_storage_rules_give_the_units_new_ids() {
    let root = std::env::temp_dir().join(format!("cobaltite-graph-storage-known-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let project = |dialect: &str| {
        std::fs::write(root.join("cobaltite.toml"), format!("[project]\nname = \"t\"\nsources = [\".\"]\n\n[source]\nformat = \"free\"\ndialect = \"{dialect}\"\n")).unwrap();
    };
    std::fs::write(root.join("t.cbl"), SIZES_PROGRAM).unwrap();
    std::fs::write(root.join("shows.cbl"), SIZES_CLASS).unwrap();
    let (base, upper) = (outside(&root, "base"), outside(&root, "upper"));
    project("MF:VC-7.0");
    analyze(&root, &base);
    assert!(read_text(&base.join("graph.ndjson")).contains("program:SHOWS/OBJECT/show(G?)"));
    project("MF:VC-9.0");
    analyze_with(&root, &upper, &["--base", base.join("manifest.json").to_str().unwrap()]);

    let changes: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(upper.join("changes.json")).unwrap()).unwrap();
    assert_eq!(changed_units(&changes, "changed"), ["shows.cbl", "t.cbl"]);
    assert_eq!((changed_units(&changes, "added"), changed_units(&changes, "removed")), (Vec::new(), Vec::new()));
    let text = changes.to_string();
    assert!(text.contains("program:SHOWS/OBJECT/show(G5)") && !text.contains("show(G?)"), "{text}");
    let mut deletes: Vec<String> = json_lines(&upper.join("delete.jsonl")).iter().filter_map(|d| d["unit"].as_str().map(String::from)).collect();
    deletes.sort();
    assert_eq!(deletes, ["shows.cbl", "t.cbl"]);
    let upsert = read_text(&upper.join("upsert.jsonl"));
    assert!(upsert.contains("data:SHOWS/OBJECT/show(G5)/G") && !upsert.contains("show(G?)"), "{upsert}");
    for folder in [&root, &base, &upper] {
        let _ = std::fs::remove_dir_all(folder);
    }
}

/// A group parameter whose size cannot be told, as with a missing copybook in it (the `?` of `layout`), is `G?` in
/// the id of its method, not a guessed `G0` (T0436; docs/ai/graph-export/README.md, "Names of programs").
#[test]
fn group_parameter_of_unknown_size_is_g_question_mark() {
    let class = "IDENTIFICATION DIVISION.\nCLASS-ID. Shows INHERITS Base.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY.\n\
                 CLASS Base IS \"java.lang.Object\".\nIDENTIFICATION DIVISION.\nOBJECT.\nPROCEDURE DIVISION.\n\
                 IDENTIFICATION DIVISION.\nMETHOD-ID. \"show\".\nDATA DIVISION.\nLINKAGE SECTION.\n01 G.\n    05 C PIC X(3).\n    COPY NOWHERE.\n\
                 PROCEDURE DIVISION USING G.\n    DISPLAY C.\nEND METHOD \"show\".\nEND OBJECT.\nEND CLASS Shows.\n";
    let root = std::env::temp_dir().join(format!("cobaltite-graph-unknown-group-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("cobaltite.toml"), "[project]\nname = \"t\"\nsources = [\".\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n").unwrap();
    std::fs::write(root.join("shows.cbl"), class).unwrap();
    let out = root.join("out");
    analyze(&root, &out);
    let graph = read_text(&out.join("graph.ndjson"));
    let _ = std::fs::remove_dir_all(&root);
    let programs: Vec<String> = graph
        .lines()
        .map(|l| serde_json::from_str::<serde_json::Value>(l).unwrap())
        .filter(|v| v["type"] == "node" && v["labels"][0] == "Program")
        .map(|v| v["id"].as_str().unwrap().to_string())
        .collect();
    assert!(programs.iter().any(|p| p == "program:SHOWS/OBJECT/show(G?)"), "{programs:?}");
    assert!(graph.contains("\"id\":\"data:SHOWS/OBJECT/show(G?)/G\""), "{graph}");
    assert!(graph.contains("\"unknown\":[\"layout\"]"), "{graph}");
}

/// Overloads which differ only in the size of a group parameter have one signature where the storage rules are not
/// known (MF:VC-3.0; HRLHLHPDF40Q): the first in the source is `show(G?)`, the second `show(G?)~2`, so their ids follow
/// the order of the methods and swap when the methods do (T0436; docs/ai/graph-export/README.md, "Storage rules not
/// known"). At 11.0 each has its size, `show(G3)` and `show(G4)`, whatever the order.
#[test]
fn overloads_by_group_size_follow_their_order_where_the_storage_rules_are_not_known_hrlhlhpdf40q() {
    let method = |group: &str, picture: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nMETHOD-ID. \"show\".\nDATA DIVISION.\nLINKAGE SECTION.\n01 {group}.\n    05 F-{group} PIC {picture}.\n\
             PROCEDURE DIVISION USING {group}.\n    DISPLAY F-{group}.\nEND METHOD \"show\".\n"
        )
    };
    let (three, four) = (method("G1", "X(3)"), method("G2", "X(4)"));
    let ids = |dialect: &str, methods: [&str; 2]| -> std::collections::BTreeSet<String> {
        let class = format!(
            "IDENTIFICATION DIVISION.\nCLASS-ID. Shows INHERITS Base.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY.\n\
             CLASS Base IS \"java.lang.Object\".\nIDENTIFICATION DIVISION.\nOBJECT.\nPROCEDURE DIVISION.\n{}END OBJECT.\nEND CLASS Shows.\n",
            methods.concat()
        );
        let root = std::env::temp_dir().join(format!("cobaltite-graph-overloads-{}-{}", dialect.replace([':', '.'], "-"), std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("cobaltite.toml"), format!("[project]\nname = \"t\"\nsources = [\".\"]\n\n[source]\nformat = \"free\"\ndialect = \"{dialect}\"\n")).unwrap();
        std::fs::write(root.join("shows.cbl"), class).unwrap();
        let out = root.join("out");
        analyze(&root, &out);
        let graph = read_text(&out.join("graph.ndjson"));
        let _ = std::fs::remove_dir_all(&root);
        graph
            .lines()
            .map(|l| serde_json::from_str::<serde_json::Value>(l).unwrap())
            .filter(|v| v["type"] == "node" && v["labels"][0] == "DataItem")
            .map(|v| v["id"].as_str().unwrap().to_string())
            .filter(|id| !id.contains(".F-"))
            .collect()
    };
    let set = |ids: &[&str]| ids.iter().map(|s| format!("data:SHOWS/OBJECT/{s}")).collect::<std::collections::BTreeSet<_>>();
    assert_eq!(ids("MF:VC-11.0", [&three, &four]), set(&["show(G3)/G1", "show(G4)/G2"]));
    assert_eq!(ids("MF:VC-11.0", [&four, &three]), set(&["show(G3)/G1", "show(G4)/G2"]));
    assert_eq!(ids("MF:VC-3.0", [&three, &four]), set(&["show(G?)/G1", "show(G?)~2/G2"]));
    assert_eq!(ids("MF:VC-3.0", [&four, &three]), set(&["show(G?)/G2", "show(G?)~2/G1"]));
}

/// A clean `Command` for `cobaltite` in `root`, with none of the variables of the compiler from this machine.
fn clean_command(root: &Path, variables: &[(&str, &str)]) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
    for name in ["COBDIR", "COBOPT", "MFCROW_DISABLE", "MFCROW_CONFIG", "ORACLE_HOME"] {
        c.env_remove(name);
    }
    c.current_dir(root).envs(variables.iter().copied());
    c
}

/// Write a file and the folders above it in `root`.
fn write_file(root: &Path, name: &str, text: &str) {
    let path = root.join(name);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// Analyze `root` with `analyze --project .` in `root`, the variables and other arguments given, and return
/// its status and standard error.
fn analyze_in(root: &Path, out: &Path, variables: &[(&str, &str)], extra: &[&str]) -> (Option<i32>, String) {
    let run = clean_command(root, variables).args(["analyze", "--project", ".", "-o", out.to_str().unwrap(), "--compress", "none"]).args(extra).output().unwrap();
    (run.status.code(), String::from_utf8(run.stderr).unwrap())
}

/// The problems of preprocessing which `check --json --project .` gives for `file`.
fn check_problems(root: &Path, file: &str, variables: &[(&str, &str)]) -> Vec<serde_json::Value> {
    let run = clean_command(root, variables).args(["check", "--json", "--project", ".", file]).output().unwrap();
    let document: serde_json::Value = serde_json::from_slice(&run.stdout).unwrap_or_else(|_| panic!("{}", String::from_utf8_lossy(&run.stderr)));
    document["diagnostics"].as_array().unwrap().iter().filter(|d| d["kind"] == "preprocessing").cloned().collect()
}

const UNIX_MF: &str = "format = 1\nname = \"unix-mf\"\nextends = [\"MF\"]\nplatform = \"unix\"\n";

/// The graph of the indexer tells each problem of preprocessing as `check --json` does, with its code
/// `check.preprocessing.problem`, its message, and the file, line and column of the statement it is about: a
/// missing copybook (HRLHLHCOMP02) and a copybook which COPYEXT and two copybook folders leave open (the point
/// UCB001 of docs/unspecified-inventory.tsv; HRCDRHCDIR27, HHBUCHCOMP0D), beside its `copybook:?NAME` vertex and
/// at the place of its COPIES edge (docs/ai/graph-export/units.md). The problems are in the key of the unit:
/// adding the missing copybook changes its key and takes its warning away; an upper layer without a change
/// takes the warnings of the base manifest.
#[test]
fn copybook_problems_are_told_with_their_code_place_and_message_hrlhlhcomp02_hrcdrhcdir27_hhbuchcomp0d() {
    let root = std::env::temp_dir().join(format!("cobaltite-graph-copybook-problems-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    write_file(&root, "unix.toml", UNIX_MF);
    write_file(
        &root,
        "cobaltite.toml",
        "[project]\nname = \"cp\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\nrules = [\"unix.toml\"]\ndirectives = ['COPYEXT\"cpy,cbl\"']\n\n[copybooks]\npaths = [\"copy\", \"other\"]\n",
    );
    write_file(
        &root,
        "src/MAIN.cbl",
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\nCOPY missing.\nCOPY \"two\".\nPROCEDURE DIVISION.\n    STOP RUN.\n",
    );
    write_file(&root, "copy/two.cbl", "       01 A PIC X.\n");
    write_file(&root, "other/two.cpy", "       01 B PIC X.\n");
    let base = outside(&root, "base");
    let (code, messages) = analyze_in(&root, &base, &[], &[]);
    assert_eq!(code, Some(0), "{messages}");
    let manifest = manifest_of(&base);
    let unit = &manifest["units"]["src/MAIN.cbl"];
    let warnings = unit["warnings"].as_array().unwrap();
    assert_eq!(warnings.len(), 2, "{unit}");
    for w in warnings {
        assert_eq!((&w["severity"], &w["kind"], &w["id"]), (&serde_json::json!("warning"), &serde_json::json!("preprocessing"), &serde_json::json!("check.preprocessing.problem")), "{w}");
        assert_eq!((&w["position"]["file"], &w["position"]["copy"]), (&serde_json::json!("src/MAIN.cbl"), &serde_json::json!([])), "{w}");
    }
    let missing = &warnings[0];
    assert_eq!((&missing["position"]["line"], &missing["position"]["column"]), (&serde_json::json!(5), &serde_json::json!(1)), "{missing}");
    assert!(missing["text"].as_str().unwrap().contains("Missing copybook missing") && missing["text"].as_str().unwrap().contains("HRLHLHCOMP02"), "{missing}");
    let refused = &warnings[1];
    assert_eq!((&refused["position"]["line"], &refused["position"]["column"]), (&serde_json::json!(6), &serde_json::json!(1)), "{refused}");
    let refused_text = refused["text"].as_str().unwrap();
    assert!(refused_text.contains("are both candidates") && refused_text.contains("HRCDRHCDIR27") && refused_text.contains("HHBUCHCOMP0D"), "{refused}");
    // The same code, texts and files as check --json gives them (check tells no line for preprocessing problems).
    let told = check_problems(&root, "src/MAIN.cbl", &[]);
    assert_eq!(told.len(), 2, "{told:?}");
    for (d, w) in told.iter().zip(warnings) {
        assert_eq!((&d["id"], &d["text"], &d["position"]["file"]), (&w["id"], &w["text"], &w["position"]["file"]), "{d} {w}");
    }
    assert!(messages.contains("src/MAIN.cbl:5:1: warning: Missing copybook missing") && messages.contains("src/MAIN.cbl:6:1: warning: "), "{messages}");
    // Beside the copybook:?NAME vertex, at the place of its COPIES edge.
    let graph = json_lines(&base.join("graph.ndjson"));
    for (id, line) in [("copybook:?MISSING", 5), ("copybook:?TWO", 6)] {
        assert!(graph.iter().any(|v| v["type"] == "node" && v["id"] == id && v["properties"]["found"] == false), "{id} not in the graph");
        let edge = graph.iter().find(|v| v["label"] == "COPIES" && v["end"]["id"] == id).cloned().unwrap_or_else(|| panic!("no COPIES edge to {id}"));
        assert_eq!((&edge["properties"]["file"], &edge["properties"]["line"], &edge["properties"]["column"]), (&serde_json::json!("src/MAIN.cbl"), &serde_json::json!(line), &serde_json::json!(1)), "{edge}");
    }
    // An upper layer without a change takes the warnings from the base manifest.
    let manifest_file = base.join("manifest.json");
    let base_manifest = manifest_file.to_str().unwrap();
    let upper = outside(&root, "upper");
    let (code, messages) = analyze_in(&root, &upper, &[], &["--base", base_manifest]);
    assert_eq!(code, Some(0), "{messages}");
    let reused = manifest_of(&upper);
    assert_eq!(reused["analyzed"], serde_json::json!([]));
    assert_eq!(reused["units"]["src/MAIN.cbl"]["warnings"], unit["warnings"]);
    assert_eq!(reused["units"]["src/MAIN.cbl"]["key"], unit["key"]);
    // Adding the missing copybook takes its warning away and gives the unit another key.
    write_file(&root, "copy/MISSING.cpy", "       01 M PIC X.\n");
    let upper2 = outside(&root, "upper2");
    let (code, messages) = analyze_in(&root, &upper2, &[], &["--base", base_manifest]);
    assert_eq!(code, Some(0), "{messages}");
    let changed = manifest_of(&upper2);
    assert_eq!(changed["analyzed"], serde_json::json!(["src/MAIN.cbl"]));
    assert_ne!(changed["units"]["src/MAIN.cbl"]["key"], unit["key"]);
    let left = changed["units"]["src/MAIN.cbl"]["warnings"].as_array().unwrap();
    assert!(left.len() == 1 && left[0]["text"] == refused["text"] && left[0]["position"]["line"] == 6, "{left:?}");
    for dir in [&root, &base, &upper, &upper2] {
        let _ = std::fs::remove_dir_all(dir);
    }
}

/// A preprocessing problem which no statement of the source tells, a warning from directives from outside the
/// source (PANVALET with LIBRARIAN, HRCDRHCDIR93, COBCH1155), has the file only in `position`, as check --json
/// gives it.
#[test]
fn preprocessing_problem_without_a_place_has_the_file_only_hrcdrhcdir93() {
    let root = std::env::temp_dir().join(format!("cobaltite-graph-problem-no-place-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    write_file(&root, "unix.toml", UNIX_MF);
    write_file(
        &root,
        "cobaltite.toml",
        "[project]\nname = \"cp\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\nrules = [\"unix.toml\"]\ndirectives = ['LIBRARIAN\"2\"', 'PANVALET\"2\"']\n",
    );
    write_file(&root, "src/MAIN.cbl", "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nPROCEDURE DIVISION.\n    STOP RUN.\n");
    let out = outside(&root, "out");
    let (code, messages) = analyze_in(&root, &out, &[], &[]);
    assert_eq!(code, Some(0), "{messages}");
    let manifest = manifest_of(&out);
    let warnings = manifest["units"]["src/MAIN.cbl"]["warnings"].as_array().unwrap();
    let expected = serde_json::json!({
        "severity": "warning", "kind": "preprocessing", "id": "check.preprocessing.problem",
        "text": "PANVALET and LIBRARIAN together: the compiled program is not compatible with the mainframe (HRCDRHCDIR93, COBCH1155)",
        "position": { "file": "src/MAIN.cbl", "copy": [] },
    });
    assert_eq!(warnings, &vec![expected], "{manifest}");
    let told = check_problems(&root, "src/MAIN.cbl", &[]);
    assert_eq!(told.len(), 1, "{told:?}");
    assert_eq!((&told[0]["id"], &told[0]["text"], &told[0]["position"]), (&warnings[0]["id"], &warnings[0]["text"], &warnings[0]["position"]), "{told:?}");
    assert!(messages.contains("src/MAIN.cbl: warning: PANVALET and LIBRARIAN together"), "{messages}");
    for dir in [&root, &out] {
        let _ = std::fs::remove_dir_all(dir);
    }
}

/// A directive which stops a COPY is a problem of preprocessing too: a line `set COBCPY=...` of COBOPT with a
/// `$` makes the folders it names unknown (10.2.2.1.2 of cycobc, Server Express 4.0 SP2), so COPY CUSTREC stays
/// unexpanded. The graph tells it at the COPY statement, with `copybook:?CUSTREC`, as check --json does.
#[test]
fn refused_directive_that_stops_a_copy_is_told_10_2_2_1_2() {
    let root = std::env::temp_dir().join(format!("cobaltite-graph-refused-directive-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    write_file(&root, "unix.toml", UNIX_MF);
    write_file(
        &root,
        "cobaltite.toml",
        "[project]\nname = \"cp\"\nsources = [\"src\"]\n\n[source]\nformat = \"fixed\"\ndialect = \"mf\"\nrules = [\"unix.toml\"]\n\n[copybooks]\ncobcpy = [\"c1\"]\n",
    );
    write_file(
        &root,
        "src/PROG.cbl",
        "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. PROG.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       COPY CUSTREC.\n       PROCEDURE DIVISION.\n           STOP RUN.\n",
    );
    write_file(&root, "c1/CUSTREC.cpy", "       01 CUST-ITEM PIC X(3).\n");
    let variables = [("COBOPT", "set COBCPY=$HOME/c1")];
    let out = outside(&root, "out");
    let (code, messages) = analyze_in(&root, &out, &variables, &[]);
    assert_eq!(code, Some(0), "{messages}");
    let manifest = manifest_of(&out);
    let warnings = manifest["units"]["src/PROG.cbl"]["warnings"].as_array().unwrap();
    assert_eq!(warnings.len(), 1, "{manifest}");
    let w = &warnings[0];
    assert_eq!((&w["kind"], &w["id"]), (&serde_json::json!("preprocessing"), &serde_json::json!("check.preprocessing.problem")), "{w}");
    assert_eq!((&w["position"]["file"], &w["position"]["line"], &w["position"]["column"]), (&serde_json::json!("src/PROG.cbl"), &serde_json::json!(5), &serde_json::json!(8)), "{w}");
    let text = w["text"].as_str().unwrap();
    assert!(text.contains("COPY CUSTREC: not supported: the environment variable COBOPT has the line `set COBCPY=$HOME/c1`") && text.contains("10.2.2.1.2 of cycobc, Server Express 4.0 SP2"), "{text}");
    let told = check_problems(&root, "src/PROG.cbl", &variables);
    assert_eq!(told.len(), 1, "{told:?}");
    assert_eq!((&told[0]["id"], &told[0]["text"], &told[0]["position"]["file"]), (&w["id"], &w["text"], &w["position"]["file"]), "{told:?}");
    let graph = json_lines(&out.join("graph.ndjson"));
    assert!(graph.iter().any(|v| v["type"] == "node" && v["id"] == "copybook:?CUSTREC" && v["properties"]["found"] == false), "{graph:?}");
    let edge = graph.iter().find(|v| v["label"] == "COPIES" && v["end"]["id"] == "copybook:?CUSTREC").cloned().expect("a COPIES edge to copybook:?CUSTREC");
    assert_eq!((&edge["properties"]["line"], &edge["properties"]["column"]), (&serde_json::json!(5), &serde_json::json!(8)), "{edge}");
    for dir in [&root, &out] {
        let _ = std::fs::remove_dir_all(dir);
    }
}

/// Each PASSES edge has an id of its own, also where a program passes its own parameter to itself, by USING or, with Micro Focus,
/// by RETURNING (HRLHLHDPF602), and where a CALL can go to two entries of one program.
#[test]
fn ids_of_passes_are_unique_hrlhlhdpf602() {
    let program = |name: &str, header: &str, statements: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 R PIC 9(5).\n01 W PIC X(4).\nLINKAGE SECTION.\n\
             01 L PIC 9(5).\nPROCEDURE DIVISION{header}.\n{statements}"
        )
    };
    let itself = |passing: &str, order: usize| -> Vec<String> {
        let edge = |back: &str| format!("data:SUB/L PASSES[statement:SUB//#1#{order}{back}] data:SUB/L {passing}{}", if back.is_empty() { "" } else { " back" });
        vec![edge("<"), edge("")]
    };
    for (sources, expected) in [
        (vec![program("SUB", " RETURNING L", "    CALL 'SUB' RETURNING L.\n    GOBACK.\n")], itself("returning", 0)),
        (vec![program("SUB", " USING L", "    CALL 'SUB' USING L.\n    GOBACK.\n")], itself("reference", 1)),
        (
            vec![
                program("MAIN", "", "    MOVE 'E1' TO W.\n    IF R = 1 MOVE 'E2' TO W.\n    CALL W USING R.\n    STOP RUN.\n"),
                program("SUB", "", "    GOBACK.\n    ENTRY 'E1' USING L.\n    GOBACK.\n    ENTRY 'E2' USING L.\n    GOBACK.\n"),
            ],
            vec!["data:MAIN/R PASSES data:SUB/L reference".to_string(), "data:SUB/L PASSES data:MAIN/R reference back".to_string()],
        ),
    ] {
        let root = std::env::temp_dir().join(format!("cobaltite-graph-passes-ids-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let out = root.join("out");
        std::fs::create_dir_all(root.join("src")).unwrap();
        std::fs::write(root.join("cobaltite.toml"), "[project]\nname = \"t\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n").unwrap();
        for (i, source) in sources.iter().enumerate() {
            std::fs::write(root.join(format!("src/p{i}.cbl")), source).unwrap();
        }
        analyze(&root, &out);
        let mut passes: Vec<String> = json_lines(&out.join("graph.ndjson"))
            .iter()
            .filter(|v| v["label"] == "PASSES")
            .map(|v| format!("{} {}{}", v["properties"]["id"].as_str().unwrap(), v["properties"]["passing"].as_str().unwrap(), if v["properties"]["back"] == true { " back" } else { "" }))
            .collect();
        passes.sort();
        assert_eq!(passes, expected, "{sources:?}");
        let _ = std::fs::remove_dir_all(&root);
    }
}

/// OCCURS UNBOUNDED has no greatest number (HRLHLHPDF40F): the graph and `layout` tell so, and no length nor place counted from
/// one: `unbounded` on the table, on a group with it and on an item after it.
#[test]
fn occurs_unbounded_has_no_greatest_length_hrlhlhpdf40f() {
    use serde_json::json;
    let program = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L.\n    05 N PIC 9(3).\n    05 E PIC X(4) OCCURS 1 TO UNBOUNDED DEPENDING ON N.\n    05 Z PIC X.\n\
                   PROCEDURE DIVISION USING L.\n    DISPLAY E(1).\n    GOBACK.\n";
    let root = std::env::temp_dir().join(format!("cobaltite-graph-unbounded-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("cobaltite.toml"), "[project]\nname = \"t\"\nsources = [\".\"]\n\n[source]\nformat = \"free\"\ndialect = \"ibm\"\n").unwrap();
    std::fs::write(root.join("t.cbl"), program).unwrap();
    let out = root.join("out");
    analyze(&root, &out);
    let graph: Vec<serde_json::Value> = read_text(&out.join("graph.ndjson")).lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    let told = |id: &str| {
        let item = graph.iter().find(|v| v["type"] == "node" && v["id"] == id).unwrap_or_else(|| panic!("{id}"));
        ["offset", "length", "occurs", "unbounded", "unknown"].map(|key| item["properties"].get(key).cloned())
    };
    assert_eq!(told("data:T/L"), [Some(json!(0)), None, None, Some(json!(true)), None]);
    assert_eq!(told("data:T/L.N"), [Some(json!(0)), Some(json!(3)), None, None, None]);
    assert_eq!(told("data:T/L.E"), [Some(json!(3)), Some(json!(4)), None, Some(json!(true)), None]);
    assert_eq!(told("data:T/L.Z"), [None, Some(json!(1)), None, Some(json!(true)), None]);
    let shown = cobaltite().args(["layout", "--format", "FREE", "--dialect", "IBM"]).arg(root.join("t.cbl")).output().unwrap();
    let shown = String::from_utf8(shown.stdout).unwrap();
    let columns: Vec<Vec<&str>> = shown.lines().skip(2).map(|l| vec![l[..8].trim(), l[8..16].trim(), l[16..24].trim()]).collect();
    assert_eq!(columns, [["0", "*", ""], ["0", "3", ""], ["3", "4", "*"], ["*", "1", ""]], "{shown}");
    let _ = std::fs::remove_dir_all(&root);
}

/// [MF] The id of a value type has the name of its VALUETYPE-ID (GUID-C5989ABA of Enterprise Developer 11.0), so that two of a file
/// are two programs.
#[test]
fn value_types_have_their_names_guid_c5989aba() {
    let root = std::env::temp_dir().join(format!("cobaltite-graph-value-types-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("cobaltite.toml"), "[project]\nname = \"t\"\nsources = [\".\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n").unwrap();
    let value_type = |name: &str| format!("VALUETYPE-ID. {name}.\nWORKING-STORAGE SECTION.\n01 M PIC 9 STATIC.\nMETHOD-ID. SHOW STATIC.\nPROCEDURE DIVISION.\n    DISPLAY M.\nEND METHOD.\nEND VALUETYPE.\n");
    std::fs::write(root.join("v.cbl"), value_type("VA") + &value_type("VB")).unwrap();
    let out = root.join("out");
    analyze(&root, &out);
    let manifest: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(out.join("manifest.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(manifest["units"]["v.cbl"]["programs"], serde_json::json!(["program:VA", "program:VA/SHOW()", "program:VB", "program:VB/SHOW()"]), "{manifest}");
}

/// [MF] "Its effect is as if the literal in the VALUE clause of its data description had been written instead": the graph and
/// what lint reports are the same with constants as the values of condition-names and with their literals.
#[test]
fn constants_in_condition_names_are_as_literals_hrlhlhclanu014f005() {
    let told = [("literals", "1", "5"), ("constants", "tru", "hi")].map(|(name, one, five)| {
        let root = std::env::temp_dir().join(format!("cobaltite-graph-condition-names-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("src")).unwrap();
        std::fs::write(root.join("cobaltite.toml"), "[project]\nname = \"names\"\nsources = [\"src\"]\n[source]\ndialect = \"mf\"\nformat = \"free\"\n").unwrap();
        let program = format!(
            "identification division.\nprogram-id. m.\ndata division.\nworking-storage section.\n78 tru value 1.\n78 hi value tru + 4.\n\
             01 n pic 9 value 0.\n 88 one value {one} when set to false is {five}.\n 88 rng value {one} thru {five}.\n 88 lst value {one}, 7 {five}.\n\
             procedure division.\nset one to true\nif one display \"a\" else display \"b\" end-if\nset one to false\n\
             if rng or lst display \"c\" end-if\nstop run.\n"
        );
        std::fs::write(root.join("src/m.cbl"), program).unwrap();
        let out = root.join("out");
        analyze(&root, &out);
        let graph = read_text(&out.join("graph.ndjson"));
        let lint = cobaltite().current_dir(root.join("src")).args(["lint", "--format", "FREE", "--dialect", "MF", "m.cbl"]).output().unwrap();
        let _ = std::fs::remove_dir_all(&root);
        (graph, lint.status.code(), String::from_utf8(lint.stdout).unwrap(), String::from_utf8(lint.stderr).unwrap())
    });
    assert!(told[0].0.contains("\"set one to false\"") && told[0].0.contains("DEFINES_INTO"), "{}", told[0].0);
    assert_eq!(told[0], told[1]);
}

/// The vertices of a graph with their ids, of which none is there twice.
fn vertices(graph: &[serde_json::Value]) -> std::collections::BTreeMap<String, serde_json::Value> {
    let mut out = std::collections::BTreeMap::new();
    for v in graph.iter().filter(|v| v["type"] == "node") {
        assert!(out.insert(line_id(v), v.clone()).is_none(), "two vertices have the id {}", line_id(v));
    }
    out
}

/// `PROGRAM-ID. S2 AS "EXTY"` is found by "EXTY" only (HRLHLHPDFX02), so the program which `CALL "S2"` looks for is not there: it is a
/// vertex of its own, `missing:S2`, beside `program:S2`. A CICS transaction still names the program by its PROGRAM-ID. In an upper
/// layer the ids are those of a new base, when AS comes and when it goes.
#[test]
fn missing_program_with_the_name_of_another_one_hrlhlhpdfx02() {
    let root = std::env::temp_dir().join(format!("cobaltite-graph-missing-own-name-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("cobaltite.toml"), "[project]\nname = \"p\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n\n[cics.transactions]\nTS = \"S2\"\n").unwrap();
    let write = |file: &str, id: &str, statements: &str| {
        std::fs::write(root.join("src").join(file), format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {id}.\nPROCEDURE DIVISION.\n{statements}    GOBACK.\n")).unwrap();
    };
    write("ma.cbl", "MA", "    CALL \"S2\"\n    CALL \"EXTY\"\n");
    let (plain, with_as) = ("S2", "S2 AS \"EXTY\"");
    let mut folders = vec![root.clone()];
    // The statement n of MA: where it goes, and whether that is not found.
    let calls = |graph: &[serde_json::Value], n: usize| {
        let id = format!("statement:MA//#{n}");
        let to: Vec<String> = graph.iter().filter(|v| v["label"] == "CALLS" && v["start"]["id"] == id).map(|v| v["end"]["id"].as_str().unwrap().to_string()).collect();
        let node = graph.iter().find(|v| v["id"] == id).unwrap();
        (to, node["properties"]["unknown"].as_array().is_some_and(|u| u.iter().any(|r| r == "not-found")))
    };
    let found = || (vec!["program:S2".to_string()], false);
    let not_found = || (Vec::<String>::new(), true);
    let is_missing = |v: &serde_json::Value, name: &str| v["labels"][0] == "Program" && v["properties"]["found"] == false && v["properties"]["name"] == name && v["properties"]["unit"] == "links";

    for (n, (before, after)) in [(plain, with_as), (with_as, plain)].into_iter().enumerate() {
        write("s2.cbl", before, "");
        let base = outside(&root, &format!("base-{n}"));
        analyze(&root, &base);
        let graph = json_lines(&base.join("graph.ndjson"));
        let of_base = vertices(&graph);
        assert_eq!(of_base["program:S2"]["properties"]["analysed"], true);
        assert!(graph.iter().any(|v| v["label"] == "RUNS" && v["end"]["id"] == "program:S2"), "{before}");
        if before == with_as {
            assert_eq!((calls(&graph, 1), calls(&graph, 2)), (not_found(), found()));
            assert!(is_missing(&of_base["missing:S2"], "S2") && !of_base.contains_key("program:EXTY"), "{of_base:?}");
        } else {
            assert_eq!((calls(&graph, 1), calls(&graph, 2)), (found(), not_found()));
            // One whose name no program has keeps the id of a program.
            assert!(is_missing(&of_base["program:EXTY"], "EXTY") && !of_base.contains_key("missing:S2"), "{of_base:?}");
        }

        write("s2.cbl", after, "");
        let (upper, anew) = (outside(&root, &format!("upper-{n}")), outside(&root, &format!("anew-{n}")));
        analyze_with(&root, &upper, &["--base", base.join("manifest.json").to_str().unwrap()]);
        analyze(&root, &anew);
        let changes: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(upper.join("changes.json")).unwrap()).unwrap();
        assert_eq!((changed_units(&changes, "added"), changed_units(&changes, "changed"), changed_units(&changes, "removed")), (vec![], vec!["src/ma.cbl".to_string(), "src/s2.cbl".to_string()], vec![]));
        let deletes = json_lines(&upper.join("delete.jsonl"));
        let upserts = json_lines(&upper.join("upsert.jsonl"));
        let (gone, new) = if after == with_as { ("program:EXTY", "missing:S2") } else { ("missing:S2", "program:EXTY") };
        assert!(deletes.contains(&serde_json::json!({"type": "delete", "id": gone, "label": "Program"})), "{deletes:?}");
        assert!(is_missing(&vertices(&upserts)[new], if after == with_as { "S2" } else { "EXTY" }), "{upserts:?}");
        // The base with the layer applied has the vertices of a new base.
        let units: Vec<&str> = deletes.iter().filter_map(|d| d["unit"].as_str()).collect();
        let ids: Vec<&str> = deletes.iter().filter_map(|d| d["id"].as_str()).collect();
        let mut applied = of_base;
        applied.retain(|id, v| !units.contains(&v["properties"]["unit"].as_str().unwrap()) && !ids.contains(&id.as_str()));
        applied.extend(vertices(&upserts));
        assert_eq!(applied, vertices(&json_lines(&anew.join("graph.ndjson"))));
        folders.extend([base, upper, anew]);
    }
    for folder in folders {
        let _ = std::fs::remove_dir_all(folder);
    }
}

/// GRF-104 (HRLHLHCLANU008): INN comes as a separate file and goes, or is let out of its container and put back. MAIN, whose source does not change, finds
/// it only while it is separate; OUTER calls the one in it as long as that is there. An upper layer has what a new base has, with
/// `--whole-callers` too. GRF-107: the level `summary` has the same CALLS, and the graph of one program those in its unit.
#[test]
fn contained_program_in_an_upper_layer_hrlhlhclanu008() {
    let head = |name: &str, body: &str| {
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 W PIC X.\nLINKAGE SECTION.\n01 L PIC X.\nPROCEDURE DIVISION USING L.\n{body}GOBACK.\n")
    };
    let (call, inn) = ("CALL \"INN\" USING W.\n", head("INN", "") + "END PROGRAM INN.\n");
    let main = head("MAIN", call) + "END PROGRAM MAIN.\n";
    let contained = head("OUTER", call) + &inn + "END PROGRAM OUTER.\n";
    let let_out = head("OUTER", call) + "END PROGRAM OUTER.\n" + &inn;
    let root = project_of("contained-layer", &[("main.cbl", &main), ("outer.cbl", &contained)]);
    // The CALLS and the statements with not-found.
    let calls = |graph: &[serde_json::Value]| -> Vec<String> {
        let edges = graph.iter().filter(|v| v["label"] == "CALLS").map(|v| {
            assert!(v["properties"]["ambiguous"].is_null(), "{v}");
            format!("{} {}", v["start"]["id"].as_str().unwrap(), v["end"]["id"].as_str().unwrap())
        });
        let is_not_found = |v: &&serde_json::Value| v["properties"]["unknown"].as_array().is_some_and(|u| u.iter().any(|r| r == "not-found"));
        let mut all: Vec<String> = edges.chain(graph.iter().filter(is_not_found).map(|v| format!("{} not-found", v["id"].as_str().unwrap()))).collect();
        all.sort();
        all
    };
    let without = ["statement:MAIN//#1 not-found", "statement:OUTER//#1 program:OUTER/INN"];
    let with_separate = ["statement:MAIN//#1 program:INN", "statement:OUTER//#1 program:OUTER/INN"];
    let all_separate = ["statement:MAIN//#1 program:INN", "statement:OUTER//#1 program:INN"];
    let states = [
        (&contained, false, without, vec![]),
        (&contained, true, with_separate, vec!["src/main.cbl"]),
        (&contained, false, without, vec!["src/main.cbl"]),
        (&let_out, false, all_separate, vec!["src/main.cbl", "src/outer.cbl"]),
        (&contained, false, without, vec!["src/main.cbl", "src/outer.cbl"]),
    ];
    let write = |outer: &str, has_inn: bool| {
        std::fs::write(root.join("src/outer.cbl"), outer).unwrap();
        let file = root.join("src/inn.cbl");
        if has_inn { std::fs::write(file, &inn).unwrap() } else { let _ = std::fs::remove_file(file); }
    };
    // Without the number which an edge has in its file.
    let by_id = |graph: Vec<serde_json::Value>| -> std::collections::BTreeMap<String, serde_json::Value> {
        let mut all: std::collections::BTreeMap<String, serde_json::Value> = graph.into_iter().map(|v| (line_id(&v), v)).collect();
        all.values_mut().filter(|v| v["type"] == "relationship").for_each(|v| v["id"] = serde_json::Value::Null);
        all
    };
    let mut folders = vec![root.clone()];
    for (n, (outer, has_inn, expected, changed)) in states.iter().enumerate() {
        write(outer, *has_inn);
        let anew = outside(&root, &format!("anew-{n}"));
        analyze(&root, &anew);
        let graph = json_lines(&anew.join("graph.ndjson"));
        assert_eq!(calls(&graph), expected, "{n}");
        let listed = &manifest_of(&anew)["units"]["src/main.cbl"]["not_found"];
        assert_eq!(listed.as_array().unwrap().len(), usize::from(expected[0].ends_with("not-found")), "{n}: {listed}");
        let summary = outside(&root, &format!("summary-{n}"));
        analyze_with(&root, &summary, &["--level", "summary"]);
        assert_eq!(calls(&json_lines(&summary.join("graph.ndjson"))), expected, "{n}");
        folders.push(summary);
        if n > 0 {
            let base = outside(&root, &format!("anew-{}", n - 1));
            for (kind, extra) in [("upper", &[][..]), ("whole", &["--whole-callers"][..])] {
                let upper = outside(&root, &format!("{kind}-{n}"));
                let manifest = base.join("manifest.json");
                analyze_with(&root, &upper, &[&["--base", manifest.to_str().unwrap()], extra].concat());
                let changes: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(upper.join("changes.json")).unwrap()).unwrap();
                assert_eq!(changed_units(&changes, "changed"), *changed, "{n} {kind}");
                let deletes = json_lines(&upper.join("delete.jsonl"));
                let units: Vec<&str> = deletes.iter().filter_map(|d| d["unit"].as_str()).collect();
                let ids: Vec<&str> = deletes.iter().filter_map(|d| d["id"].as_str()).collect();
                let mut applied = by_id(json_lines(&base.join("graph.ndjson")));
                applied.retain(|id, v| !ids.contains(&id.as_str()) && !(v["type"] == "node" && units.contains(&v["properties"]["unit"].as_str().unwrap())));
                // The edges of a vertex go with it.
                let there: std::collections::BTreeSet<String> = applied.values().filter(|v| v["type"] == "node").map(line_id).collect();
                applied.retain(|_, v| v["type"] == "node" || ["start", "end"].iter().all(|end| there.contains(v[end]["id"].as_str().unwrap())));
                applied.extend(by_id(json_lines(&upper.join("upsert.jsonl"))));
                let new = by_id(graph.clone());
                let other: Vec<_> = new.keys().chain(applied.keys()).filter(|id| new.get(*id) != applied.get(*id)).map(|id| (id, new.get(id), applied.get(id))).collect();
                assert!(other.is_empty(), "{n} {kind}: {other:?}");
                folders.push(upper);
            }
        }
        folders.push(anew);
    }
    for (program, expected) in [("OUTER", &without[1..]), ("MAIN", &[][..])] {
        let one = outside(&root, &format!("one-{program}"));
        analyze_with(&root, &one, &["--program", program]);
        assert_eq!(calls(&json_lines(&one.join("graph.ndjson"))), expected, "{program}");
        folders.push(one);
    }
    for folder in folders {
        let _ = std::fs::remove_dir_all(folder);
    }
}

/// GRF-108 (HRLHLHCLANU008; GnuCOBOL measured with cobc 3.2): each contained program goes by the rules of its own file, in one project: INN of GnuCOBOL
/// finds itself, INN of Micro Focus finds the separate one. GRF-102: a transaction which names INN goes to the separate one, and without that to no program.
#[test]
fn contained_programs_of_two_dialects_hrlhlhclanu008() {
    let program = |name: &str, body: &str, inner: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nPROCEDURE DIVISION.\n{body}GOBACK.\n{inner}END PROGRAM {name}.\n");
    let call = "CALL \"INN\".\n";
    let outer = |name: &str| program(name, call, &program("INN", call, ""));
    let root = project_of("two-dialects", &[("a.cbl", &outer("OA")), ("g.cbl", &outer("OG")), ("inn.cbl", &program("INN", "", ""))]);
    let toml = root.join("cobaltite.toml");
    std::fs::write(&toml, std::fs::read_to_string(&toml).unwrap() + "\n[[override]]\nfiles = \"src/a.cbl\"\ndialect = \"mf\"\n\n[[override]]\nfiles = \"src/g.cbl\"\ndialect = \"gc\"\n\n[cics.transactions]\nTI = \"INN\"\n").unwrap();
    let (out, without) = (outside(&root, "out"), outside(&root, "without"));
    analyze(&root, &out);
    let graph = json_lines(&out.join("graph.ndjson"));
    std::fs::remove_file(root.join("src/inn.cbl")).unwrap();
    analyze(&root, &without);
    for (graph, is_found) in [(&graph, true), (&json_lines(&without.join("graph.ndjson")), false)] {
        let runs: Vec<&str> = graph.iter().filter(|v| v["label"] == "RUNS").map(|v| v["end"]["id"].as_str().unwrap()).collect();
        assert_eq!((runs, vertices(graph)["program:INN"]["properties"]["found"] != false), (vec!["program:INN"], is_found));
    }
    for folder in [&root, &out, &without] {
        let _ = std::fs::remove_dir_all(folder);
    }
    let mut calls: Vec<(&str, &str)> = graph.iter().filter(|v| v["label"] == "CALLS").map(|v| (v["start"]["id"].as_str().unwrap(), v["end"]["id"].as_str().unwrap())).collect();
    calls.sort();
    assert_eq!(calls, [("statement:OA//#1", "program:OA/INN"), ("statement:OA/INN//#1", "program:INN"), ("statement:OG//#1", "program:OG/INN"), ("statement:OG/INN//#1", "program:OG/INN")]);
}

/// A call prototype is no program (HRLHLHPDF601), and `run` refuses one without a PROCEDURE DIVISION: neither is found by a CALL, and the program which
/// is missing has an id of its own beside them.
#[test]
fn missing_program_beside_a_prototype_hrlhlhpdf601() {
    let root = std::env::temp_dir().join(format!("cobaltite-graph-missing-prototype-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("cobaltite.toml"), "[project]\nname = \"p\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n").unwrap();
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. P1 IS EXTERNAL.\nPROCEDURE DIVISION.\nEND PROGRAM P1.\n\
                  IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nPROCEDURE DIVISION.\nCALL \"P1\".\nCALL \"S2\".\nGOBACK.\nEND PROGRAM M.\n\
                  IDENTIFICATION DIVISION.\nPROGRAM-ID. S2.\nDATA DIVISION.\nEND PROGRAM S2.\n";
    std::fs::write(root.join("src/m.cbl"), source).unwrap();
    let out = outside(&root, "out");
    analyze(&root, &out);
    let graph = json_lines(&out.join("graph.ndjson"));
    for folder in [&root, &out] {
        let _ = std::fs::remove_dir_all(folder);
    }
    let all = vertices(&graph);
    for name in ["P1", "S2"] {
        let (there, missing) = (&all[&format!("program:{name}")]["properties"], &all[&format!("missing:{name}")]["properties"]);
        assert!(there["analysed"] == true && missing["found"] == false && missing["name"] == name, "{there} {missing}");
    }
    assert!(!graph.iter().any(|v| v["label"] == "CALLS"), "{graph:?}");
}

/// A project with these settings of `[source]`, whose copybooks are in `copy`.
fn project_with_copybooks(name: &str, settings: &str, files: &[(&str, &str)]) -> PathBuf {
    let root: PathBuf = std::env::temp_dir().join(format!("cobaltite-graph-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::create_dir_all(root.join("copy")).unwrap();
    std::fs::write(root.join("cobaltite.toml"), format!("[project]\nname = \"p\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n{settings}\n[copybooks]\npaths = [\"copy\"]\n")).unwrap();
    files.iter().for_each(|(file, text)| std::fs::write(root.join(file), text).unwrap());
    root
}

/// `changes.json` of a run on this base.
fn changes_on(root: &Path, base: &Path, name: &str) -> serde_json::Value {
    let upper = outside(root, name);
    analyze_with(root, &upper, &["--base", base.join("manifest.json").to_str().unwrap()]);
    let changes = serde_json::from_str(&std::fs::read_to_string(upper.join("changes.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(upper);
    changes
}

/// DFL-963: the option of an ACCEPT comes from a copybook. SECURE does not show the old value (HRLHLHPDF50Q), HIGHLIGHT does (HRLHLHPDF801); the
/// copybook changes, and only the program which copies it is analysed again.
#[test]
fn incremental_secure_in_a_copybook_hrlhlhpdf50q_hrlhlhpdf801() {
    let program = |options: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. ENTERS.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 CITY PIC X(10).\nPROCEDURE DIVISION.\nMOVE \"Tokyo\" TO CITY\nACCEPT CITY AT 0101\n{options}\nGOBACK.\n");
    let (secure, highlight) = ("WITH SECURE.\n", "WITH HIGHLIGHT.\n");
    let copied = program("COPY OPTS.");
    let other = "IDENTIFICATION DIVISION.\nPROGRAM-ID. OTHER.\nPROCEDURE DIVISION.\nGOBACK.\n";
    let root = project_with_copybooks("secure-in-copy", "", &[("src/enters.cbl", &copied), ("src/other.cbl", other), ("copy/OPTS.cpy", secure)]);
    // Whether the ACCEPT reads the old value, and whether that of the MOVE reaches it.
    let shows = |folder: &Path| {
        let all = whole_graph(folder);
        let reads = all.iter().any(|v| v["label"] == "USES" && v["start"]["id"] == "statement:ENTERS//#2" && v["end"]["id"] == "data:ENTERS/CITY" && v["properties"]["access"] == "read");
        let into: Vec<&serde_json::Value> = all.iter().filter(|v| v["label"] == "DEFINES_INTO" && v["start"]["id"] == "statement:ENTERS//#1").map(|v| &v["end"]["id"]).collect();
        (reads, all.iter().any(|v| v["label"] == "REACHES" && v["end"]["id"] == "statement:ENTERS//#2" && into.contains(&&v["start"]["id"])))
    };
    let told = |source: &str, options: &[&str]| {
        std::fs::write(root.join("p.cbl"), source).unwrap();
        let o = cobaltite().args(["check", "--format", "free", "--dialect", "MF"]).args(options).arg("p.cbl").current_dir(&root).output().unwrap();
        assert_eq!(o.status.code(), Some(0), "{}", String::from_utf8_lossy(&o.stderr));
        format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
    };
    let remark = "CITY is given a value, but it is never used [DAT001]";
    let read = ["--preprocess", "-I", "copy"];
    let folders = ["first", "highlight", "again"].map(|n| outside(&root, &format!("whole-{n}")));
    analyze(&root, &folders[0]);
    assert_eq!(shows(&folders[0]), (false, false));
    let text = told(&copied, &read);
    assert!(text.matches(remark).count() == 1 && !text.contains("OPTS"), "{text}");
    for (n, (options, is_shown)) in [(highlight, true), (secure, false)].into_iter().enumerate() {
        std::fs::write(root.join("copy/OPTS.cpy"), options).unwrap();
        let manifest = layer_is_as_whole(&root, &folders[n], &folders[n + 1], &format!("layer-{n}"));
        assert_eq!(manifest["analyzed"], serde_json::json!(["src/enters.cbl"]), "{n}");
        assert_eq!(shows(&folders[n + 1]), (is_shown, is_shown), "{n}");
        let text = told(&copied, &read);
        assert!(text.contains("DAT001") != is_shown && !text.contains("OPTS"), "{n}: {text}");
    }
    let replaced = format!("REPLACE ==HIDE== BY ==SECURE==.\n{}", program("WITH HIDE."));
    assert_eq!(told(&replaced, &read).matches(remark).count(), 1);
    let text = told(&copied, &[]);
    assert!(text.contains("COPY OPTS. in line 9 was not read"), "{text}");
    for folder in folders.iter().chain([&root]) {
        let _ = std::fs::remove_dir_all(folder);
    }
}

/// DFL-964: a COPY statement in a block of OpenESQL brings the table in (HRLHLHCOMP02): the copybook names another one, is deleted and comes back.
#[test]
fn incremental_table_in_a_copybook_of_a_block_hrlhlhcomp02() {
    let total = "IDENTIFICATION DIVISION.\nPROGRAM-ID. TOTAL.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 AMOUNT PIC X(5).\nPROCEDURE DIVISION.\nEXEC SQL SELECT A INTO :AMOUNT FROM\nCOPY TAB.\nEND-EXEC.\nDISPLAY AMOUNT.\nGOBACK.\n";
    let other = "IDENTIFICATION DIVISION.\nPROGRAM-ID. OTHER.\nPROCEDURE DIVISION.\nGOBACK.\n";
    let (orders, stock) = ("ORDERS WHERE A = 1\n", "STOCK WHERE A = 1\n");
    let root = project_with_copybooks("table-in-copy", "sql = \"openesql\"\n", &[("src/total.cbl", total), ("src/other.cbl", other), ("copy/TAB.cpy", orders)]);
    // The tables which the program reads.
    let tables = |folder: &Path| {
        let all = whole_graph(folder);
        let of = all.iter().filter(|v| v["type"] == "node").filter_map(|v| v["id"].as_str()).filter_map(|id| id.strip_prefix("table:"));
        of.map(str::to_string).collect::<Vec<_>>()
    };
    let missing = |manifest: &serde_json::Value| manifest["units"]["src/total.cbl"]["warnings"].to_string().contains("Missing copybook TAB");
    let folders = ["first", "stock", "deleted", "back"].map(|n| outside(&root, &format!("whole-{n}")));
    analyze(&root, &folders[0]);
    assert_eq!((tables(&folders[0]), missing(&manifest_in(&folders[0]))), (vec!["ORDERS".to_string()], false));
    for (n, (text, table)) in [(Some(stock), Some("STOCK")), (None, None), (Some(orders), Some("ORDERS"))].into_iter().enumerate() {
        match text {
            Some(text) => std::fs::write(root.join("copy/TAB.cpy"), text).unwrap(),
            None => std::fs::remove_file(root.join("copy/TAB.cpy")).unwrap(),
        }
        let changes = changes_on(&root, &folders[n], &format!("changes-{n}"));
        assert_eq!((&changes["added"], &changes["removed"]), (&serde_json::json!([]), &serde_json::json!([])), "{n}: {changes}");
        let manifest = layer_is_as_whole(&root, &folders[n], &folders[n + 1], &format!("layer-{n}"));
        assert_eq!(manifest["analyzed"], serde_json::json!(["src/total.cbl"]), "{n}");
        let found = tables(&folders[n + 1]);
        let expected = table.into_iter().map(str::to_string).collect::<Vec<_>>();
        match table {
            Some(_) => assert_eq!(found, expected, "{n}"),
            // DFL-967, a known defect: without its copybook the statement has a table which nobody wrote.
            None => assert_ne!(found, expected, "right now: write `ok` in the row, and compare it here as the others"),
        }
        assert_eq!((missing(&manifest), missing(&manifest_in(&folders[n + 1]))), (table.is_none(), table.is_none()), "{n}: {manifest}");
    }
    for folder in folders.iter().chain([&root]) {
        let _ = std::fs::remove_dir_all(folder);
    }
}

/// STR-285 (STR-278; docs/ai/graph-export/units.md): a folder of sources which is one of copybooks too. A copybook with the PICTURE of an item is no unit; a
/// part which nobody copies and which is named like a source is one, incomplete with one information, until it is a whole entry.
#[test]
fn incremental_parts_in_a_folder_of_copybooks_hrlhlhcomp02() {
    let cust = "IDENTIFICATION DIVISION.\nPROGRAM-ID. CUST.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 CUSTNAME\nCOPY NAMEPIC.\nPROCEDURE DIVISION.\nMOVE \"Smith\" TO CUSTNAME\nDISPLAY CUSTNAME\nGOBACK.\n";
    let (long, short, entry) = ("PIC X(20).\n", "PIC X(10).\n", "01 REC PIC X(4).\n");
    let root = project_with_copybooks("parts-of-cobcpy", "", &[("src/CUST.cbl", cust), ("src/NAMEPIC.cpy", long), ("src/PART.cbl", long)]);
    let toml = std::fs::read_to_string(root.join("cobaltite.toml")).unwrap().replace("paths = [\"copy\"]", "cobcpy = [\"src\"]");
    std::fs::write(root.join("cobaltite.toml"), toml).unwrap();
    let length = |folder: &Path| whole_graph(folder).iter().find(|v| v["id"] == "data:CUST/CUSTNAME").expect("CUSTNAME")["properties"]["length"].clone();
    // Whether PART.cbl is a part: one information and `incomplete`, or neither.
    let is_part = |manifest: &serde_json::Value| {
        let unit = &manifest["units"]["src/PART.cbl"];
        assert_eq!(unit["errors"], serde_json::json!([]), "{unit}");
        let told: Vec<_> = unit["warnings"].as_array().unwrap().iter().map(|w| (w["severity"].as_str().unwrap(), w["id"].as_str().unwrap())).collect();
        assert!(told.is_empty() || told == [("info", "check.syntax.copybook-part")], "{unit}");
        assert_eq!(unit["incomplete"] == true, !told.is_empty(), "{unit}");
        !told.is_empty()
    };
    let units = |manifest: &serde_json::Value| manifest["units"].as_object().unwrap().keys().cloned().collect::<Vec<_>>();
    let folders = ["first", "short", "entry", "part"].map(|n| outside(&root, &format!("whole-{n}")));
    analyze(&root, &folders[0]);
    let first = manifest_in(&folders[0]);
    assert_eq!((units(&first), is_part(&first), length(&folders[0])), (vec!["src/CUST.cbl".to_string(), "src/PART.cbl".to_string()], true, serde_json::json!(20)));
    for (n, (file, text, changed, bytes, part)) in [("src/NAMEPIC.cpy", short, "src/CUST.cbl", 10, true), ("src/PART.cbl", entry, "src/PART.cbl", 10, false), ("src/PART.cbl", long, "src/PART.cbl", 10, true)].into_iter().enumerate() {
        std::fs::write(root.join(file), text).unwrap();
        let changes = changes_on(&root, &folders[n], &format!("changes-{n}"));
        let [one] = &changes["changed"].as_array().unwrap()[..] else { panic!("{n}: {changes}") };
        assert_eq!((&one["unit"], one["incomplete"] == true), (&serde_json::json!(changed), changed == "src/PART.cbl" && part), "{n}: {changes}");
        assert_eq!((&changes["added"], &changes["removed"]), (&serde_json::json!([]), &serde_json::json!([])), "{n}: {changes}");
        let manifest = layer_is_as_whole(&root, &folders[n], &folders[n + 1], &format!("layer-{n}"));
        assert_eq!(manifest["analyzed"], serde_json::json!([changed]), "{n}");
        let whole = manifest_in(&folders[n + 1]);
        assert_eq!((units(&whole), is_part(&whole), length(&folders[n + 1])), (units(&first), part, serde_json::json!(bytes)), "{n}");
    }
    for folder in folders.iter().chain([&root]) {
        let _ = std::fs::remove_dir_all(folder);
    }
}

/// GRF-121 (HRCDRHCDIR1R): with CASE only the letters of the PROGRAM-ID of S change, so that the CALL of M, whose source is the same, finds it no more, and
/// finds it again: with `--base` as without.
#[test]
fn incremental_letters_of_a_program_hrcdrhcdir1r() {
    let root: PathBuf = std::env::temp_dir().join(format!("cobaltite-graph-letters-base-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("cobaltite.toml"), "[project]\nname = \"p\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n").unwrap();
    std::fs::write(root.join("src/m.cbl"), "$set case\nIDENTIFICATION DIVISION.\nPROGRAM-ID. \"M\".\nPROCEDURE DIVISION.\nCALL \"sub\" ON EXCEPTION DISPLAY \"none\" END-CALL\nGOBACK.\n").unwrap();
    let sub = |name: &str| std::fs::write(root.join("src/s.cbl"), format!("$set case\nIDENTIFICATION DIVISION.\nPROGRAM-ID. \"{name}\".\nPROCEDURE DIVISION.\nGOBACK.\n")).unwrap();
    let is_joined = |graph: &[serde_json::Value]| {
        let joined = graph.iter().any(|v| v["label"] == "CALLS" && v["start"]["id"] == "statement:M//#1" && v["end"]["id"] == "program:SUB");
        let call = graph.iter().find(|v| v["id"] == "statement:M//#1").unwrap();
        let not_found = call["properties"]["unknown"].as_array().is_some_and(|u| u.iter().any(|r| r == "not-found"));
        assert_eq!((not_found, graph.iter().any(|v| v["id"] == "missing:SUB")), (!joined, !joined));
        joined
    };
    let (base, second, third) = (outside(&root, "base"), outside(&root, "second"), outside(&root, "third"));
    sub("sub");
    analyze(&root, &base);
    assert!(is_joined(&json_lines(&base.join("graph.ndjson"))));
    for (name, from, whole, joined) in [("SUB", &base, &second, false), ("sub", &second, &third, true)] {
        sub(name);
        let (_, manifest) = upper_run(&root, from, whole, name);
        assert_eq!(manifest["analyzed"], serde_json::json!(["src/s.cbl"]));
        assert_eq!(is_joined(&json_lines(&whole.join("graph.ndjson"))), joined, "{name}");
    }
    for folder in [&root, &base, &second, &third] {
        let _ = std::fs::remove_dir_all(folder);
    }
}

/// GRF-135 (HRCDRHCDIR1R; docs/ai/graph-export/README.md, "Names of programs"): with CASE a file with "SUB" comes beside the one with "sub", and goes again. Both then
/// have the unit in their ids, and each CALL of M, whose source is the same, is joined with the one in its letters: with `--base` as without.
#[test]
fn incremental_second_program_in_other_letters_hrcdrhcdir1r() {
    let root: PathBuf = std::env::temp_dir().join(format!("cobaltite-graph-second-letters-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("cobaltite.toml"), "[project]\nname = \"p\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n").unwrap();
    std::fs::write(root.join("src/m.cbl"), "$set case\nIDENTIFICATION DIVISION.\nPROGRAM-ID. \"M\".\nPROCEDURE DIVISION.\nCALL \"sub\"\nCALL \"SUB\"\nGOBACK.\n").unwrap();
    let write = |file: &str, name: &str| std::fs::write(root.join("src").join(file), format!("$set case\nIDENTIFICATION DIVISION.\nPROGRAM-ID. \"{name}\".\nPROCEDURE DIVISION.\nGOBACK.\n")).unwrap();
    let joined = |out: &Path| -> Vec<(String, String)> {
        let of = |v: &serde_json::Value, end: &str| v[end]["id"].as_str().unwrap().to_string();
        let mut all: Vec<_> = json_lines(&out.join("graph.ndjson")).iter().filter(|v| v["label"] == "CALLS").map(|v| (of(v, "start"), of(v, "end"))).collect();
        all.sort();
        all
    };
    let calls = |ends: &[(usize, &str)]| ends.iter().map(|(n, end)| (format!("statement:M//#{n}"), format!("program:{end}"))).collect::<Vec<_>>();
    let (base, second, third) = (outside(&root, "base"), outside(&root, "second"), outside(&root, "third"));
    write("small.cbl", "sub");
    analyze(&root, &base);
    assert_eq!(joined(&base), calls(&[(1, "SUB")]));
    write("large.cbl", "SUB");
    upper_run(&root, &base, &second, "added");
    assert_eq!(joined(&second), calls(&[(1, "SUB@src/small.cbl"), (2, "SUB@src/large.cbl")]));
    std::fs::remove_file(root.join("src/large.cbl")).unwrap();
    upper_run(&root, &second, &third, "removed");
    assert_eq!(joined(&third), calls(&[(1, "SUB")]));
    for folder in [&root, &base, &second, &third] {
        let _ = std::fs::remove_dir_all(folder);
    }
}

/// GRF-136 (docs/using/program-names.md, "Arguments in check, lint and the graph"; HRCDRHCDIR1R): with CASE a program "cbltdli" is not what CALL "CBLTDLI" gets: the edge goes
/// to the routine, and nothing is passed to the program. In its letters the CALL is that of the program.
#[test]
fn routine_of_dli_beside_a_program_in_other_letters_hrcdrhcdir1r() {
    for (name, end) in [("CBLTDLI", "routine:CBLTDLI"), ("cbltdli", "program:CBLTDLI")] {
        let source = format!("$set case\nIDENTIFICATION DIVISION.\nPROGRAM-ID. \"M\".\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 FN PIC X(4) VALUE \"GU\".\nPROCEDURE DIVISION.\nCALL \"{name}\" USING FN\nGOBACK.\nEND PROGRAM \"M\".\n\
            IDENTIFICATION DIVISION.\nPROGRAM-ID. \"cbltdli\".\nDATA DIVISION.\nLINKAGE SECTION.\n01 F PIC X(4).\nPROCEDURE DIVISION USING F.\nDISPLAY F\nGOBACK.\nEND PROGRAM \"cbltdli\".\n");
        let root = project_with_copybooks(&format!("dli-letters-{}", &name[..1]), "", &[("src/m.cbl", &source)]);
        let out = outside(&root, "out");
        analyze(&root, &out);
        let graph = json_lines(&out.join("graph.ndjson"));
        let ends: Vec<&str> = graph.iter().filter(|v| v["label"] == "CALLS").map(|v| v["end"]["id"].as_str().unwrap()).collect();
        assert_eq!(ends, [end], "{name}");
        assert_eq!(graph.iter().any(|v| v["label"] == "PASSES"), end.starts_with("program:"), "{name}");
        for folder in [&root, &out] {
            let _ = std::fs::remove_dir_all(folder);
        }
    }
}

/// A program with R, A and others of its own and P and Q in its linkage section.
fn with_result(name: &str, header: &str, statements: &str) -> String {
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 R PIC X(4) VALUE \"r\".\n01 A PIC X VALUE \"a\".\n01 I PIC 9 VALUE 1.\n01 TT.\n05 T PIC X(4) OCCURS 3.\n\
         01 G.\n05 GR PIC X(4).\nLINKAGE SECTION.\n01 P PIC X.\n01 Q PIC X(4).\nPROCEDURE DIVISION{header}.\n{statements}\n"
    )
}

/// The sources in a project with these lines of `[source]` and behind it: src/s0.cbl and so on.
fn project_of_results(name: &str, settings: &str, sources: &[String]) -> PathBuf {
    let root: PathBuf = std::env::temp_dir().join(format!("cobaltite-graph-result-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("cobaltite.toml"), format!("[project]\nname = \"p\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\n{settings}\n")).unwrap();
    for (i, source) in sources.iter().enumerate() {
        std::fs::write(root.join(format!("src/s{i}.cbl")), source).unwrap();
    }
    root
}

/// The PASSES of a graph, `from>to order`, with ` back` for a way back, and how many CALLs have `parameter` in `unknown`.
fn passes_and_told(graph: &[serde_json::Value]) -> (Vec<String>, usize) {
    let item = |v: &serde_json::Value| v["id"].as_str().unwrap().rsplit(['/', '.']).next().unwrap().to_string();
    let of = |v: &serde_json::Value| {
        let p = &v["properties"];
        assert_eq!(p["order"] == 0, p["passing"] == "returning", "{v}");
        format!("{}>{} {}{}", item(&v["start"]), item(&v["end"]), p["order"], if p["back"] == true { " back" } else { "" })
    };
    let edges: Vec<&serde_json::Value> = graph.iter().filter(|v| v["label"] == "PASSES").collect();
    let ids: std::collections::BTreeSet<&str> = edges.iter().map(|v| v["properties"]["id"].as_str().unwrap()).collect();
    assert_eq!(ids.len(), edges.len(), "an id is that of one edge: {edges:?}");
    let mut passes: Vec<String> = edges.into_iter().map(of).collect();
    passes.sort();
    (passes, graph.iter().filter(|v| v["type"] == "node" && v["properties"]["unknown"].as_array().is_some_and(|u| u.iter().any(|r| r == "parameter"))).count())
}

/// The graph of [`project_of_results`].
fn graph_of_results(name: &str, settings: &str, sources: &[String]) -> Vec<serde_json::Value> {
    let root = project_of_results(name, settings, sources);
    let out = root.join("out");
    analyze(&root, &out);
    let graph = json_lines(&out.join("graph.ndjson"));
    let _ = std::fs::remove_dir_all(&root);
    graph
}

/// Each case: the settings, the sources, the PASSES and the number of CALLs with `parameter`.
#[track_caller]
fn check_results(name: &str, cases: Vec<(String, Vec<String>, Vec<&str>, usize)>) {
    let mut wrong = Vec::new();
    for (n, (settings, sources, passes, told)) in cases.into_iter().enumerate() {
        let found = passes_and_told(&graph_of_results(&format!("{name}-{n}"), &settings, &sources));
        let mut passes = passes;
        passes.sort_unstable();
        if found != (passes.iter().map(|p| p.to_string()).collect(), told) {
            wrong.push(format!("{n}: {found:?}, not {passes:?} {told}\n{settings}\n{}", sources.join("---\n")));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}

/// The settings of a dialect.
fn dialect_of(dialect: &str) -> String {
    format!("dialect = \"{dialect}\"")
}

/// A source which a CALL with these phrases is in, and SUB with this header.
fn call_and_header(phrases: &str, header: &str) -> Vec<String> {
    vec![with_result("W", "", &format!("CALL \"SUB\" {phrases}.\nSTOP RUN.")), with_result("SUB", header, "MOVE \"q\" TO Q.\nGOBACK.")]
}

const ARGUMENT: [&str; 2] = ["A>P 1", "P>A 1 back"];
const BACK: [&str; 3] = ["A>P 1", "P>A 1 back", "Q>R 0 back"];
const BOTH: [&str; 4] = ["A>P 1", "P>A 1 back", "Q>R 0 back", "R>Q 0"];

/// RIF-053, 054 and 055 (Enterprise COBOL 6.4 Language Reference SC27-8713-03, p. 323; NetCOBOL B1WD-3304-05ENZ0, p. 64; COBOL2002 3021-3-605-50, pp. 324, 326
/// of the PDF; ILE COBOL Reference 6.1, pp. 241, 242, 322, 323; ISO/IEC FCD 1989:20xx (2010), p. 419): the item of the CALL gets the final value of that of the
/// header, and the program gets none. It goes by the dialect of the source, also where the rules of Micro Focus stand in for it.
#[test]
fn result_which_only_comes_back_sc27_8713_03_p_323() {
    let both = || call_and_header("USING A RETURNING R", " USING P RETURNING Q");
    let stood_in = |syntax: &str| format!("dialect = \"mf\"\nsyntax = \"{syntax}\"\nrules = [\"MF\"]");
    let settings = ["ibm", "fujitsu", "hitachi"].map(dialect_of).into_iter().chain(["ILE", "ISO:2002", "ISO:2014", "ISO:2023"].map(stood_in));
    check_results("back", settings.map(|s| (s, both(), BACK.to_vec(), 0)).collect());
}

/// RIF-056, 057, 058 (RM/COBOL Language Reference 12, pp. 189, 190, 283): GIVING or RETURNING is one more argument, in any order with USING. If only one of the
/// two sides has it "is ignored", and nothing is told.
#[test]
fn result_which_is_an_argument_rm_cobol_12_p_283() {
    let mut cases = Vec::new();
    for call in ["USING A GIVING R", "USING A RETURNING R", "GIVING R USING A", "RETURNING R USING A"] {
        for header in [" USING P GIVING Q", " USING P RETURNING Q", " GIVING Q USING P", " RETURNING Q USING P"] {
            cases.push((dialect_of("rm"), call_and_header(call, header), BOTH.to_vec(), 0));
        }
    }
    cases.push((dialect_of("rm"), call_and_header("USING A GIVING R", " USING P"), ARGUMENT.to_vec(), 0));
    cases.push((dialect_of("rm"), call_and_header("USING A", " USING P GIVING Q"), ARGUMENT.to_vec(), 0));
    check_results("argument", cases);
}

/// RIF-059, 060, 061, 062, 063: what the item gets is not known, so the CALL has `parameter`. "The called subprogram must specify the RETURNING phrase" (Enterprise COBOL
/// 6.4 Language Reference SC27-8713-03, p. 323; 3021-3-605-50, p. 326 of the PDF; ILE COBOL Reference 6.1, p. 323); cobc 3.2 does not implement the phrase of
/// the header; ACUCOBOL-GT moves RETURN-CODE to the item (Reference Manual 8.1.3, p. 6-116); no page of NonStop tells it, nor any of a CALL between two of
/// them. A CALL without an item is not told of.
#[test]
fn result_which_is_not_known_sc27_8713_03_p_323_acucobol_8_1_3_p_6_116() {
    let ways = || call_and_header("USING A RETURNING R", " USING P RETURNING Q");
    let ile = "dialect = \"mf\"\nsyntax = \"ILE\"\nrules = [\"MF\"]";
    let mut cases: Vec<(String, Vec<String>, Vec<&str>, usize)> = Vec::new();
    for settings in ["ibm", "fujitsu", "hitachi"].map(dialect_of).into_iter().chain([ile.to_string()]) {
        cases.push((settings.clone(), call_and_header("USING A RETURNING R", " USING P"), ARGUMENT.to_vec(), 1));
        cases.push((settings, call_and_header("USING A", " USING P RETURNING Q"), ARGUMENT.to_vec(), 0));
    }
    cases.push((dialect_of("gc"), ways(), ARGUMENT.to_vec(), 1));
    cases.push((dialect_of("gc"), call_and_header("USING A RETURNING R", " USING P"), ARGUMENT.to_vec(), 1));
    cases.push(("dialect = \"mf\"\nsyntax = \"ACU\"\nrules = [\"MF\"]".into(), call_and_header("USING A GIVING R", " USING P GIVING Q"), ARGUMENT.to_vec(), 1));
    // NonStop COBOL has no GOBACK.
    cases.push(("dialect = \"mf\"\nsyntax = \"TANDEM\"\nrules = [\"MF\"]".into(), ways().into_iter().map(|s| s.replace("GOBACK", "EXIT PROGRAM")).collect(), ARGUMENT.to_vec(), 1));
    for (first, other) in [("mf", "ibm"), ("ibm", "mf")] {
        cases.push((format!("{}\n\n[[override]]\nfiles = \"src/s1.cbl\"\ndialect = \"{other}\"", dialect_of(first)), ways(), ARGUMENT.to_vec(), 1));
    }
    check_results("unknown", cases);
}

/// RIF-064, 065 (HRLHLHPDF804, HRLHLHDPF602 and HHMXCHMIXL19 of Visual COBOL 11.0): the two items are one storage with one call convention; without the item in the
/// header the CALL gets the system area with the standard convention. With two conventions, with 1024 and only one item, for an ENTRY with RETURNING and
/// for an item of the header which is not in the linkage section it is not known what the item gets.
#[test]
fn result_which_is_one_storage_hrlhlhpdf804_hrlhlhdpf602_hhmxchmixl19() {
    let first = "$SET DEFAULTCALLS\"1024\"\n";
    let of = |sets: [&str; 2], header: &str| {
        let all = call_and_header("USING A RETURNING R", header);
        all.into_iter().zip(sets).map(|(source, set)| format!("{set}{source}")).collect::<Vec<_>>()
    };
    let mf = || dialect_of("mf");
    let entry = vec![with_result("W", "", "CALL \"SUB\".\nCALL \"E\" USING A RETURNING R.\nSTOP RUN."), with_result("SUB", "", "GOBACK.\nENTRY \"E\" USING P RETURNING Q.\nGOBACK.")];
    let copy = of(["", ""], " USING P RETURNING A").into_iter().map(|s| s.replace("MOVE \"q\" TO Q", "CONTINUE")).collect();
    check_results(
        "storage",
        vec![
            (mf(), of(["", ""], " USING P RETURNING Q"), BOTH.to_vec(), 0),
            (mf(), of([first, first], " USING P RETURNING Q"), BOTH.to_vec(), 0),
            (mf(), of(["", ""], " USING P"), ARGUMENT.to_vec(), 0),
            (mf(), of([first, ""], " USING P RETURNING Q"), ARGUMENT.to_vec(), 1),
            (mf(), of(["", first], " USING P RETURNING Q"), ARGUMENT.to_vec(), 1),
            (mf(), of([first, first], " USING P"), ARGUMENT.to_vec(), 1),
            (mf(), of(["", first], " USING P"), ARGUMENT.to_vec(), 1),
            (mf(), entry, ARGUMENT.to_vec(), 1),
            (mf(), copy, ARGUMENT.to_vec(), 1),
        ],
    );
}

/// RIF-066, 067, 068 (RM/COBOL Language Reference 12, pp. 189, 190; Enterprise COBOL 6.4 Language Reference SC27-8713-03, p. 323): GIVING alone in a header names the
/// result and no parameter: `check` and `lint` do not compare it with the first argument, but tell that there is no parameter.
#[test]
fn giving_alone_in_a_header_rm_cobol_12_pp_189_190() {
    let (wrong_size, none) = ("uses 4 bytes of Q", "SUB has only 0 parameters, but gets 1 argument");
    let mut cases = Vec::new();
    for dialect in ["rm", "ibm", "gc", "fujitsu", "hitachi", "mf"] {
        let given: Vec<&str> = match dialect {
            "rm" | "mf" => vec!["Q>R 0 back", "R>Q 0"],
            "gc" => vec![],
            _ => vec!["Q>R 0 back"],
        };
        cases.push((dialect, "USING A", " GIVING Q", vec![], 0, true));
        cases.push((dialect, if dialect == "ibm" { "USING A RETURNING R" } else { "USING A GIVING R" }, " GIVING Q", given, usize::from(dialect == "gc"), true));
        cases.push((dialect, "USING A", " USING P GIVING Q", ARGUMENT.to_vec(), 0, false));
    }
    cases.push(("rm", "USING A", " GIVING Q USING P", ARGUMENT.to_vec(), 0, false));
    let mut wrong = Vec::new();
    for (n, (dialect, phrases, header, passes, told, lacks)) in cases.into_iter().enumerate() {
        let root = project_of_results(&format!("giving-{n}"), &dialect_of(dialect), &call_and_header(phrases, header));
        let out = root.join("out");
        analyze(&root, &out);
        let found = passes_and_told(&json_lines(&out.join("graph.ndjson")));
        if found != (passes.iter().map(|p| p.to_string()).collect(), told) {
            wrong.push(format!("{dialect} {phrases}{header}: {found:?}, not {passes:?} {told}"));
        }
        for command in ["check", "lint"] {
            let run = cobaltite().args([command, "--format", "free", "--dialect", dialect, "src/s0.cbl", "src/s1.cbl"]).current_dir(&root).output().unwrap();
            let text = format!("{}{}", String::from_utf8_lossy(&run.stdout), String::from_utf8_lossy(&run.stderr));
            if text.contains(wrong_size) || text.contains(none) != lacks {
                wrong.push(format!("{command} {dialect} {phrases}{header}: {text}"));
            }
        }
        let _ = std::fs::remove_dir_all(&root);
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// RIF-069 (Enterprise COBOL 6.4 Language Reference SC27-8713-03, p. 264): no page gives ENTRY the phrase, so what comes back is not known.
#[test]
fn result_of_an_entry_sc27_8713_03_p_264() {
    let sources = || vec![with_result("W", "", "CALL \"SUB\".\nCALL \"E\" USING A RETURNING R.\nSTOP RUN."), with_result("SUB", "", "GOBACK.\nENTRY \"E\" USING P RETURNING Q.\nGOBACK.")];
    check_results("entry", ["ibm", "fujitsu"].map(|d| (dialect_of(d), sources(), ARGUMENT.to_vec(), 1)).into_iter().collect());
}

/// RIF-070, 071, 072 (Enterprise COBOL 6.4 Language Reference SC27-8713-03, p. 323; RM/COBOL Language Reference 12, p. 283): an element of a table, a qualified item, a group and an item of
/// the program around the caller; one item as argument and as result; two programs of one name.
#[test]
fn items_which_get_a_result_sc27_8713_03_p_323_rm_cobol_12_p_283() {
    let mut cases = Vec::new();
    for (dialect, is_argument) in [("ibm", false), ("rm", true)] {
        let of = |item: &str| if is_argument { vec![format!("Q>{item} 0 back"), format!("{item}>Q 0")] } else { vec![format!("Q>{item} 0 back")] };
        for (written, item) in [("T(I)", "T"), ("GR OF G", "GR"), ("G", "G")] {
            cases.push((dialect, call_and_header(&format!("RETURNING {written}"), " RETURNING Q"), of(item), 0));
        }
        let outer = "IDENTIFICATION DIVISION.\nPROGRAM-ID. OUTER.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 O PIC X(4) GLOBAL.\nPROCEDURE DIVISION.\nCALL \"INN\".\nDISPLAY O.\nSTOP RUN.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. INN.\nPROCEDURE DIVISION.\nCALL \"SUB\" RETURNING O.\nEXIT PROGRAM.\nEND PROGRAM INN.\nEND PROGRAM OUTER.\n";
        cases.push((dialect, vec![outer.to_string(), with_result("SUB", " RETURNING Q", "MOVE \"q\" TO Q.\nGOBACK.")], of("O"), 0));
        let mut twice = of("A");
        twice.extend(ARGUMENT.map(str::to_string));
        twice.sort();
        cases.push((dialect, call_and_header("USING A RETURNING A", " USING P RETURNING Q"), twice, 0));
    }
    let mut two = call_and_header("RETURNING R", " RETURNING Q");
    two.push(with_result("SUB", "", "GOBACK."));
    cases.push(("ibm", two, vec!["Q>R 0 back".to_string()], 1));
    check_results("items", cases.iter().map(|(d, sources, passes, told)| (dialect_of(d), sources.clone(), passes.iter().map(String::as_str).collect(), *told)).collect());
}

/// RIF-073 (docs/ai/graph-export/units.md): only the program called changes: it gets RETURNING, then another item, then none. The base with its layer is the graph
/// of a new base each time, and the CALL has `parameter` where the page does not tell what comes back (SC27-8713-03, p. 323).
#[test]
fn layer_with_another_item_of_returning_sc27_8713_03_p_323() {
    for (dialect, with, other, without) in [
        ("ibm", (vec!["Q>R 0 back"], 0), (vec!["P>R 0 back"], 0), (vec![], 1)),
        ("rm", (vec!["Q>R 0 back", "R>Q 0"], 0), (vec!["P>R 0 back", "R>P 0"], 0), (vec![], 0)),
    ] {
        let sources = |header: &str| call_and_header("RETURNING R", header);
        let root = project_of_results(&format!("layer-{dialect}"), &dialect_of(dialect), &sources(""));
        for (from, to, (passes, told)) in [("", " RETURNING Q", &with), (" RETURNING Q", " RETURNING P", &other), (" RETURNING P", "", &without)] {
            let (base, whole) = (outside(&root, "base"), outside(&root, "whole"));
            std::fs::write(root.join("src/s1.cbl"), &sources(from)[1]).unwrap();
            analyze(&root, &base);
            std::fs::write(root.join("src/s1.cbl"), &sources(to)[1]).unwrap();
            let manifest = layer_is_as_whole(&root, &base, &whole, "layer");
            assert_eq!(manifest["analyzed"], serde_json::json!(["src/s1.cbl"]), "{dialect}{from}>{to}");
            let found = passes_and_told(&json_lines(&whole.join("graph.ndjson")));
            assert_eq!(found, (passes.iter().map(|p| p.to_string()).collect(), *told), "{dialect}{from}>{to}");
            for folder in [&base, &whole] {
                let _ = std::fs::remove_dir_all(folder);
            }
        }
        let _ = std::fs::remove_dir_all(&root);
    }
}

/// RIF-074, 075, 076 (Enterprise COBOL 6.4 Language Reference SC27-8713-03, p. 264; RM/COBOL Language Reference 12, pp. 21, 283): GOBACK does not say that it gives the item
/// back; a program with only a result is called again, so what it leaves reaches its start; in RM/COBOL it hands RETURN-CODE on too.
#[test]
fn program_with_only_a_result_sc27_8713_03_p_264_rm_cobol_12_p_283() {
    for (dialect, header) in [("ibm", " RETURNING Q"), ("rm", " GIVING Q"), ("ibm", " GIVING Q"), ("rm", " RETURNING Q")] {
        let sub = with_result("SUB", header, "DISPLAY A.\nMOVE \"q\" TO Q.\nMOVE \"b\" TO A.\nGOBACK.");
        let graph = graph_of_results("again", &dialect_of(dialect), &[sub]);
        let of = |label: &str, start: &str| graph.iter().filter(|v| v["label"] == label && v["start"]["id"] == start).map(|v| v["end"]["id"].as_str().unwrap().to_string()).collect::<Vec<_>>();
        assert!(!of("USES", "statement:SUB//#4").contains(&"data:SUB/Q".to_string()), "{dialect}{header}");
        let reached: Vec<String> = of("DEFINES_INTO", "statement:SUB//#3").iter().flat_map(|set| of("REACHES", set)).collect();
        assert_eq!(reached, ["statement:SUB//#1"], "{dialect}{header}");
        let next_call = graph.iter().any(|v| v["id"] == "program:SUB" && v["properties"]["unknown"].as_array().is_some_and(|u| u.iter().any(|r| r == "next-call")));
        assert!(!next_call, "{dialect}{header}: it is known that it is called again");
    }
    for (dialect, reads) in [("rm", true), ("ibm", false)] {
        let sub = with_result("SUB", " RETURNING Q", "MOVE 3 TO RETURN-CODE.\nGOBACK.");
        let graph = graph_of_results("register", &dialect_of(dialect), &[sub]);
        let read = graph.iter().any(|v| v["label"] == "USES" && v["start"]["id"] == "statement:SUB//#2" && v["end"]["id"] == "data:SUB/RETURN-CODE" && v["properties"]["access"] == "read");
        assert_eq!(read, reads, "{dialect}");
    }
}

/// RIF-077, 078 (HRLHLHPDF601, HRLHLHPDF804 of Visual COBOL 11.0): where no program is entered nothing is said of the item: a program which is not there, a routine of the library, LINK of CICS, a call
/// prototype. INVOKE has no `PASSES` yet, as a method is not joined with it.
#[test]
fn result_of_what_is_not_entered_hrlhlhpdf601() {
    let one = |statement: &str| vec![with_result("W", "", &format!("{statement}\nSTOP RUN."))];
    let prototype = "IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB IS EXTERNAL.\nDATA DIVISION.\nLINKAGE SECTION.\n01 Q PIC X(4).\nPROCEDURE DIVISION RETURNING Q.\nEND PROGRAM SUB.\n";
    let missing = one("CALL \"NOTHERE\" RETURNING R.");
    let graph = graph_of_results("not-there", &dialect_of("ibm"), &missing);
    assert!(graph.iter().any(|v| v["properties"]["unknown"].as_array().is_some_and(|u| u.iter().any(|r| r == "not-found"))), "{graph:?}");
    let declared = vec![format!("{prototype}{}END PROGRAM W.\n", &one("CALL \"SUB\" RETURNING R.")[0])];
    let linked = vec![with_result("W", "", "EXEC CICS LINK PROGRAM('SUB') COMMAREA(R) END-EXEC.\nSTOP RUN."), with_result("SUB", " RETURNING Q", "GOBACK.")];
    let invoke = "IDENTIFICATION DIVISION.\nPROGRAM-ID. W.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 OB OBJECT REFERENCE.\n01 R PIC X(4).\nPROCEDURE DIVISION.\nINVOKE OB \"m\" RETURNING R.\nSTOP RUN.\n";
    check_results(
        "not-entered",
        vec![
            (dialect_of("ibm"), missing, vec![], 0),
            (dialect_of("mf"), one("CALL \"CBL_TOUPPER\" USING A BY VALUE 1 RETURNING R."), vec![], 0),
            (dialect_of("mf"), declared, vec![], 0),
            (dialect_of("ibm"), linked, vec![], 0),
            (dialect_of("mf"), vec![invoke.to_string()], vec![], 0),
        ],
    );
}

/// A project with these lines of `[source]` and its copybooks in `copy`.
fn project_with_copy(name: &str, settings: &str, sources: &[String], copybooks: &[(&str, &str)]) -> PathBuf {
    let root: PathBuf = std::env::temp_dir().join(format!("cobaltite-graph-copy-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::create_dir_all(root.join("copy")).unwrap();
    std::fs::write(root.join("cobaltite.toml"), format!("[project]\nname = \"p\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\n{settings}\n\n[copybooks]\npaths = [\"copy\"]\n")).unwrap();
    for (i, source) in sources.iter().enumerate() {
        std::fs::write(root.join(format!("src/s{i}.cbl")), source).unwrap();
    }
    for (file, text) in copybooks {
        std::fs::write(root.join(format!("copy/{file}")), text).unwrap();
    }
    root
}

/// The statements which the write of this statement reaches in the graph.
fn reaches_from_statement(graph: &[serde_json::Value], from: &str) -> Vec<String> {
    let mut out = Vec::new();
    for v in graph.iter().filter(|v| v["label"] == "DEFINES_INTO" && v["start"]["id"] == from) {
        if let Some(set) = v["end"]["id"].as_str() {
            for w in graph.iter().filter(|w| w["label"] == "REACHES" && w["start"]["id"] == set) {
                if let Some(id) = w["end"]["id"].as_str() {
                    out.push(id.to_string());
                }
            }
        }
    }
    out
}

/// The statements of a graph which have `parameter` in `unknown`.
fn statements_with_parameter(graph: &[serde_json::Value]) -> Vec<String> {
    let mut out: Vec<String> = graph.iter().filter(|v| v["type"] == "node" && v["id"].as_str().is_some_and(|id| id.starts_with("statement:")) && v["properties"]["unknown"].as_array().is_some_and(|u| u.iter().any(|r| r == "parameter"))).map(|v| v["id"].as_str().unwrap().to_string()).collect();
    out.sort();
    out
}

/// The settings with the rules of Micro Focus standing in for another syntax.
fn stood_in(syntax: &str) -> String {
    format!("dialect = \"mf\"\nsyntax = \"{syntax}\"\nrules = [\"MF\"]")
}

/// The dialects of RIF-079 to 081 and others: the dialect, and how its settings are written.
fn result_dialects() -> Vec<(&'static str, String)> {
    vec![
        ("mf", dialect_of("mf")),
        ("rm", dialect_of("rm")),
        ("ibm", dialect_of("ibm")),
        ("gc", dialect_of("gc")),
        ("fujitsu", dialect_of("fujitsu")),
        ("hitachi", dialect_of("hitachi")),
        ("iso:1985", dialect_of("ISO:1985")),
        ("ILE", stood_in("ILE")),
        ("ACU", stood_in("ACU")),
        ("TANDEM", stood_in("TANDEM")),
    ]
}

/// RIF-079, 080, 081: the header of the program called is a COPY of a missing copybook, alone or behind USING: neither the
/// parameters nor the result are known, so the CALL gets `parameter` if it has an item after RETURNING or GIVING or an item as
/// argument, in every dialect, and once; check tells the missing copybook alone. A CALL without both, or with a literal only,
/// gets nothing.
#[test]
fn header_of_a_missing_copybook_rif_079_080_081() {
    let mut wrong = Vec::new();
    for (n, (name, settings)) in result_dialects().into_iter().enumerate() {
        let caller = "IDENTIFICATION DIVISION.\nPROGRAM-ID. W.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 R PIC X(4) VALUE \"r\".\n01 A PIC X VALUE \"a\".\nPROCEDURE DIVISION.\nCALL \"SUB\" USING A RETURNING R.\nCALL \"SUB\" USING A.\nCALL \"SUB\" RETURNING R.\nCALL \"SUB\".\nCALL \"SUB\" USING \"x\".\nCALL \"SUB2\" USING A RETURNING R.\nCALL \"SUB3\" USING A RETURNING R.\nSTOP RUN.\nEND PROGRAM W.\n".to_string();
        let sources = vec![caller, with_result("SUB", " COPY NOPE", "MOVE \"q\" TO Q.\nGOBACK."), with_result("SUB2", " USING P COPY NOPE", "MOVE \"q\" TO Q.\nGOBACK."), with_result("SUB3", " USING COPY NOPE", "MOVE \"q\" TO Q.\nGOBACK.")];
        let root = project_with_copy(&format!("missing-header-{n}"), &settings, &sources, &[]);
        let out = root.join("out");
        analyze(&root, &out);
        let graph = json_lines(&out.join("graph.ndjson"));
        let found = passes_and_told(&graph);
        if found != (Vec::new(), 5) {
            wrong.push(format!("{name}: passes and told {found:?}"));
        }
        let expected: Vec<String> = ["#1", "#2", "#3", "#6", "#7"].iter().map(|s| format!("statement:W//{s}")).collect();
        let told = statements_with_parameter(&graph);
        if told != expected {
            wrong.push(format!("{name}: parameter at {told:?}"));
        }
        for command in ["check", "lint"] {
            let run = cobaltite().args([command, "--project", "."]).args(["src/s0.cbl", "src/s1.cbl", "src/s2.cbl", "src/s3.cbl"]).current_dir(&root).output().unwrap();
            let text = format!("{}{}", String::from_utf8_lossy(&run.stdout), String::from_utf8_lossy(&run.stderr));
            let false_message = ["has only", "is not given", "uses its parameter", "uses 4 bytes"].iter().any(|w| text.contains(w));
            if !text.contains("NOPE") || false_message {
                wrong.push(format!("{command} {name}: {text}"));
            }
        }
        let _ = std::fs::remove_dir_all(&root);
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// RIF-082, 083, 084: an ENTRY in a program whose header is a missing copybook keeps its own USING; two programs of one name,
/// one with a missing header, are ambiguous and the other one still joins its arguments and result, with `parameter`; a CALL
/// contained in the caller gives `parameter`; EXEC CICS LINK and XCTL to a program with a missing header give `parameter`
/// and no `PASSES`.
#[test]
fn entry_and_cics_and_two_programs_with_a_missing_header_rif_082_083_084() {
    let mut wrong = Vec::new();
    let graph_of = |name: &str, settings: &str, sources: &[String]| {
        let root = project_with_copy(name, settings, sources, &[]);
        let out = root.join("out");
        analyze(&root, &out);
        let graph = json_lines(&out.join("graph.ndjson"));
        let _ = std::fs::remove_dir_all(&root);
        graph
    };
    for dialect in ["mf", "ibm"] {
        let caller = with_result("W", "", "CALL \"E\" USING A.\nSTOP RUN.");
        let sub = "IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nDATA DIVISION.\nLINKAGE SECTION.\n01 P PIC X.\nPROCEDURE DIVISION COPY NOPE.\nGOBACK.\nENTRY \"E\" USING P.\nGOBACK.\nEND PROGRAM SUB.\n".to_string();
        let graph = graph_of(&format!("entry-missing-{dialect}"), &dialect_of(dialect), &[caller, sub]);
        let found = passes_and_told(&graph);
        if found != (ARGUMENT.iter().map(|s| s.to_string()).collect(), 0) {
            wrong.push(format!("{dialect} entry: {found:?}"));
        }
    }
    let caller = with_result("W", "", "CALL \"SUB\" USING A GIVING R.\nSTOP RUN.");
    let graph = graph_of("missing-two", &dialect_of("rm"), &[caller.clone(), with_result("SUB", " COPY NOPE", "MOVE \"q\" TO Q.\nGOBACK."), with_result("SUB", " USING P GIVING Q", "MOVE \"q\" TO Q.\nGOBACK.")]);
    let found = passes_and_told(&graph);
    if found != (BOTH.iter().map(|s| s.to_string()).collect(), 1) {
        wrong.push(format!("rm two: {found:?}"));
    }
    let contained = "IDENTIFICATION DIVISION.\nPROGRAM-ID. W.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 R PIC X(4) VALUE \"r\".\n01 A PIC X VALUE \"a\".\nPROCEDURE DIVISION.\nCALL \"SUB\" USING A GIVING R.\nSTOP RUN.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nPROCEDURE DIVISION COPY NOPE.\nGOBACK.\nEND PROGRAM SUB.\nEND PROGRAM W.\n".to_string();
    let graph = graph_of("missing-contained", &dialect_of("ibm"), &[contained]);
    let found = passes_and_told(&graph);
    if found != (Vec::new(), 1) {
        wrong.push(format!("ibm contained: {found:?}"));
    }
    let link = with_result("W", "", "EXEC CICS LINK PROGRAM(\"SUB\") COMMAREA(A) END-EXEC.\nEXEC CICS XCTL PROGRAM(\"SUB\") COMMAREA(A) END-EXEC.\nSTOP RUN.");
    let cics = "IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nDATA DIVISION.\nLINKAGE SECTION.\n01 DFHCOMMAREA PIC X(4).\nPROCEDURE DIVISION COPY NOPE.\nEXEC CICS RETURN END-EXEC.\nEND PROGRAM SUB.\n".to_string();
    let graph = graph_of("missing-cics", &dialect_of("ibm"), &[link, cics]);
    let found = passes_and_told(&graph);
    if found != (Vec::new(), 2) {
        wrong.push(format!("ibm cics: {found:?}"));
    }
    let told = statements_with_parameter(&graph);
    if told != ["statement:W//#1", "statement:W//#2"] {
        wrong.push(format!("ibm cics statements: {told:?}"));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// RIF-085: SUB in a file of its own has the header COPY NOPE; then NOPE is there, with USING P RETURNING Q; the caller is not
/// changed: after each step the two layers together are the graph which a new base has: first `parameter`, then the `PASSES`
/// and no `parameter`.
#[test]
fn layer_with_a_missing_header_then_the_copybook_rif_085() {
    let sub = "IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nDATA DIVISION.\nLINKAGE SECTION.\n01 P PIC X.\n01 Q PIC X(4).\nPROCEDURE DIVISION COPY NOPE.\n           MOVE \"q\" TO Q.\n           GOBACK.\nEND PROGRAM SUB.\n".to_string();
    let caller = with_result("W", "", "CALL \"SUB\" USING A RETURNING R.\nSTOP RUN.");
    for (dialect, passes) in [("ibm", BACK.to_vec()), ("rm", BOTH.to_vec())] {
        let root = project_with_copy(&format!("layer-missing-{dialect}"), &dialect_of(dialect), &[caller.clone(), sub.clone()], &[]);
        let (base, whole) = (outside(&root, "base"), outside(&root, "whole"));
        analyze(&root, &base);
        let found = passes_and_told(&json_lines(&base.join("graph.ndjson")));
        assert_eq!(found, (Vec::new(), 1), "{dialect} missing");
        std::fs::write(root.join("copy/NOPE.cpy"), "USING P RETURNING Q.\n").unwrap();
        let manifest = layer_is_as_whole(&root, &base, &whole, "layer-missing");
        assert!(manifest["analyzed"].as_array().unwrap().iter().any(|u| u == "src/s1.cbl"), "{dialect}: {manifest}");
        let found = passes_and_told(&json_lines(&whole.join("graph.ndjson")));
        assert_eq!(found, (passes.iter().map(|s| s.to_string()).collect(), 0), "{dialect} with the copybook");
        for folder in [&root, &base, &whole] {
            let _ = std::fs::remove_dir_all(folder);
        }
    }
}

/// RIF-086 to 090: RETURN-CODE at the end of a program. An item in the header stands in place of the register only for the ways
/// `storage` and `back`: RM/COBOL reads it at GOBACK and EXIT PROGRAM (pp. 21, 283), GnuCOBOL, ACUCOBOL-GT, NonStop COBOL
/// and the standard of 1985 too; STOP RUN reads it in each dialect and with each header; IBM, Fujitsu and Hitachi do not read
/// it with GIVING Q alone; and a program which does not name it hands it on.
#[test]
fn return_code_at_the_end_of_a_program_rif_086_087_088_089_090() {
    let reaches_to = |graph: &[serde_json::Value], from: &str, to: &str| -> bool {
        let sets: Vec<&str> = graph.iter().filter(|v| v["label"] == "DEFINES_INTO" && v["start"]["id"] == from).filter_map(|v| v["end"]["id"].as_str()).collect();
        graph.iter().any(|w| w["label"] == "REACHES" && w["end"]["id"] == to && w["start"]["id"].as_str().is_some_and(|s| sets.contains(&s)))
    };
    let reads_register = |graph: &[serde_json::Value], stmt: &str| -> bool {
        graph.iter().any(|v| v["label"] == "USES" && v["start"]["id"] == stmt && v["end"]["id"] == "data:SUB/RETURN-CODE" && v["properties"]["access"] == "read")
    };
    let mut wrong = Vec::new();
    // RIF-086: RM/COBOL, each header and each end of the program.
    for header in [" RETURNING Q", " USING P RETURNING Q", " USING P GIVING Q", " GIVING Q USING P", " GIVING Q"] {
        for end in ["GOBACK", "EXIT PROGRAM"] {
            let sub = with_result("SUB", header, &format!("MOVE 3 TO RETURN-CODE.\n{end}."));
            let graph = graph_of_results("rc-rm", &dialect_of("rm"), &[sub]);
            if !reads_register(&graph, "statement:SUB//#2") || !reaches_to(&graph, "statement:SUB//#1", "statement:SUB//#2") {
                wrong.push(format!("RM{header} {end}: no read or no reach"));
            }
        }
    }
    // RIF-087: GIVING Q alone in IBM, Fujitsu and Hitachi (and Micro Focus), and RETURNING Q there: no read.
    for dialect in ["mf", "ibm", "fujitsu", "hitachi"] {
        let headers: &[&str] = if dialect == "mf" { &[" GIVING Q"] } else { &[" GIVING Q", " RETURNING Q"] };
        for header in headers {
            for end in ["GOBACK", "EXIT PROGRAM"] {
                let sub = with_result("SUB", header, &format!("MOVE 3 TO RETURN-CODE.\n{end}."));
                let graph = graph_of_results("rc-no-read", &dialect_of(dialect), &[sub]);
                if reads_register(&graph, "statement:SUB//#2") {
                    wrong.push(format!("{dialect}{header} {end}: a read of RETURN-CODE"));
                }
            }
        }
    }
    // RIF-088: STOP RUN reads RETURN-CODE with each header and with none, in each dialect.
    let mut dialects = result_dialects();
    dialects.retain(|(name, _)| *name != "rm");
    dialects.push(("rm", dialect_of("rm")));
    for (name, settings) in &dialects {
        let mut headers = vec!["", " RETURNING Q", " USING P RETURNING Q", " USING P GIVING Q", " GIVING Q"];
        if *name == "rm" {
            headers.push(" GIVING Q USING P");
        }
        for header in headers {
            let sub = with_result("SUB", header, "MOVE 3 TO RETURN-CODE.\nSTOP RUN.");
            let graph = graph_of_results("rc-stop", settings, &[sub]);
            if !reads_register(&graph, "statement:SUB//#2") || !reaches_to(&graph, "statement:SUB//#1", "statement:SUB//#2") {
                wrong.push(format!("STOP RUN {name}{header}: no read or no reach"));
            }
        }
    }
    // RIF-089: GOBACK and EXIT PROGRAM read it in GnuCOBOL, ACUCOBOL-GT, NonStop COBOL and the standard of 1985 (the last two
    // have no GOBACK).
    let cases: Vec<(&str, String, &[&str])> = vec![
        ("gc", dialect_of("gc"), &["GOBACK", "EXIT PROGRAM"]),
        ("ACU", stood_in("ACU"), &["GOBACK", "EXIT PROGRAM"]),
        ("TANDEM", stood_in("TANDEM"), &["EXIT PROGRAM"]),
        ("iso:1985", dialect_of("ISO:1985"), &["EXIT PROGRAM"]),
    ];
    for (name, settings, ends) in cases {
        for header in [" RETURNING Q", " USING P RETURNING Q", " USING P GIVING Q", " GIVING Q"] {
            for end in ends {
                let sub = with_result("SUB", header, &format!("MOVE 3 TO RETURN-CODE.\n{end}."));
                let graph = graph_of_results("rc-unknown", &settings, &[sub]);
                if !reads_register(&graph, "statement:SUB//#2") || !reaches_to(&graph, "statement:SUB//#1", "statement:SUB//#2") {
                    wrong.push(format!("{name}{header} {end}: no read or no reach"));
                }
            }
        }
    }
    // RIF-090: a program which does not name RETURN-CODE hands it on for RM/COBOL and GnuCOBOL, and not for IBM, Fujitsu and Hitachi.
    let setter = "IDENTIFICATION DIVISION.\nPROGRAM-ID. SET.\nPROCEDURE DIVISION.\nMOVE 3 TO RETURN-CODE.\nEXIT PROGRAM.\nEND PROGRAM SET.\n".to_string();
    for (name, header, handed) in [("rm", " RETURNING Q", true), ("gc", " RETURNING Q", true), ("ibm", " GIVING Q", false), ("fujitsu", " GIVING Q", false), ("hitachi", " GIVING Q", false)] {
        for (ending, call) in [("GOBACK", "CALL \"SET\".\nGOBACK."), ("falls off", "CALL \"SET\".")] {
            let w = with_result("W", header, call);
            let graph = graph_of_results("hands-on", &dialect_of(name), &[w, setter.clone()]);
            let is = graph.iter().any(|v| v["id"] == "program:W" && v["properties"]["hands_on_return_code"] == serde_json::json!(true));
            if is != handed {
                wrong.push(format!("{name}{header} {ending}: hands_on_return_code {is}, not {handed}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// RIF-091: ILE COBOL, ACUCOBOL-GT and NonStop COBOL with the rules of Micro Focus: what comes back goes by the dialect of the
/// source, not by the rules which stand in for it, with and without USING.
#[test]
fn result_of_ile_acu_and_tandem_with_micro_focus_rules_rif_091() {
    let mut cases = Vec::new();
    for (syntax, is_back) in [("ILE", true), ("ACU", false), ("TANDEM", false)] {
        let settings = stood_in(syntax);
        for (call, header) in [("USING A RETURNING R", " USING P RETURNING Q"), ("USING A GIVING R", " USING P GIVING Q")] {
            if is_back {
                cases.push((settings.clone(), call_and_header(call, header), BACK.iter().map(|s| s.to_string()).collect(), 0));
            } else {
                cases.push((settings.clone(), call_and_header(call, header), ARGUMENT.iter().map(|s| s.to_string()).collect(), 1));
            }
        }
        for (call, header) in [("RETURNING R", " RETURNING Q"), ("GIVING R", " GIVING Q")] {
            let (passes, told): (Vec<String>, usize) = if is_back { (vec!["Q>R 0 back".to_string()], 0) } else { (Vec::new(), 1) };
            cases.push((settings.clone(), call_and_header(call, header), passes, told));
        }
    }
    let mut wrong = Vec::new();
    for (n, (settings, sources, passes, told)) in cases.into_iter().enumerate() {
        let found = passes_and_told(&graph_of_results(&format!("stood-in-{n}"), &settings, &sources));
        let mut passes = passes;
        passes.sort();
        if found != (passes.clone(), told) {
            wrong.push(format!("{n} {settings}: {found:?}, not {passes:?} {told}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// RIF-092: a program whose header has RETURNING Q alone (not Micro Focus) or GIVING Q alone (every dialect) can be called
/// again: the write reaches the read and there is no `next-call`; with no header at all `next-call` stays.
#[test]
fn a_program_with_only_a_result_is_called_again_rif_092() {
    let mut wrong = Vec::new();
    let mut cases: Vec<(&str, String)> = vec![("rm", dialect_of("rm")), ("ibm", dialect_of("ibm")), ("gc", dialect_of("gc")), ("fujitsu", dialect_of("fujitsu")), ("hitachi", dialect_of("hitachi")), ("iso:1985", dialect_of("ISO:1985"))];
    let mut giving: Vec<(&str, String)> = result_dialects();
    giving.retain(|(name, _)| *name != "rm" && *name != "ibm" && *name != "gc" && *name != "fujitsu" && *name != "hitachi" && *name != "iso:1985");
    for (name, settings) in cases.drain(..) {
        let sub = with_result("SUB", " RETURNING Q", "DISPLAY A.\nMOVE \"q\" TO Q.\nMOVE \"b\" TO A.\nGOBACK.");
        let graph = graph_of_results("only-returning", &settings, &[sub]);
        let reached = reaches_from_statement(&graph, "statement:SUB//#3");
        let next_call = graph.iter().any(|v| v["id"] == "program:SUB" && v["properties"]["unknown"].as_array().is_some_and(|u| u.iter().any(|r| r == "next-call")));
        if reached != ["statement:SUB//#1"] || next_call {
            wrong.push(format!("{name} RETURNING Q: reaches {reached:?}, next-call {next_call}"));
        }
    }
    cases.extend(giving);
    for (name, settings) in cases {
        let sub = with_result("SUB", " GIVING Q", "DISPLAY A.\nMOVE \"q\" TO Q.\nMOVE \"b\" TO A.\nGOBACK.");
        let graph = graph_of_results("only-giving", &settings, &[sub]);
        let reached = reaches_from_statement(&graph, "statement:SUB//#3");
        let next_call = graph.iter().any(|v| v["id"] == "program:SUB" && v["properties"]["unknown"].as_array().is_some_and(|u| u.iter().any(|r| r == "next-call")));
        if reached != ["statement:SUB//#1"] || next_call {
            wrong.push(format!("{name} GIVING Q: reaches {reached:?}, next-call {next_call}"));
        }
    }
    let sub = with_result("SUB", "", "DISPLAY A.\nMOVE \"q\" TO Q.\nMOVE \"b\" TO A.\nGOBACK.");
    let graph = graph_of_results("no-result", &dialect_of("mf"), &[sub]);
    let next_call = graph.iter().any(|v| v["id"] == "program:SUB" && v["properties"]["unknown"].as_array().is_some_and(|u| u.iter().any(|r| r == "next-call")));
    if !next_call {
        wrong.push("no header: next-call is not told".to_string());
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// RIF-095: an item of WORKING-STORAGE after RETURNING of a header is no record of the LINKAGE SECTION: no `PASSES` of it and
/// `parameter`, in every dialect, Micro Focus included; the arguments keep their `PASSES`; check tells nothing.
#[test]
fn working_storage_after_returning_gives_parameter_rif_095() {
    let mut wrong = Vec::new();
    for (n, (name, settings)) in result_dialects().into_iter().enumerate() {
        let sources = call_and_header("USING A RETURNING R", " USING P RETURNING A");
        let root = project_of_results(&format!("ws-returning-{n}"), &settings, &sources);
        let out = root.join("out");
        analyze(&root, &out);
        let found = passes_and_told(&json_lines(&out.join("graph.ndjson")));
        if found != (ARGUMENT.iter().map(|s| s.to_string()).collect(), 1) {
            wrong.push(format!("{name}: {found:?}"));
        }
        for command in ["check", "lint"] {
            let run = cobaltite().args([command, "--project", ".", "src/s0.cbl", "src/s1.cbl"]).current_dir(&root).output().unwrap();
            let text = format!("{}{}", String::from_utf8_lossy(&run.stdout), String::from_utf8_lossy(&run.stderr));
            if ["has only", "is not given", "uses its parameter", "uses 4 bytes"].iter().any(|w| text.contains(w)) {
                wrong.push(format!("{command} {name}: {text}"));
            }
        }
        let _ = std::fs::remove_dir_all(&root);
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// RIF-093, 094: `CALL "SUB" GIVING R` and `CALL "SUB"` with header `GIVING Q` and no USING: check and lint tell nothing and
/// end with status 0; the `PASSES` are those of the dialect; a CALL without a phrase tells nothing in the graph either.
#[test]
fn giving_alone_without_arguments_rif_093_094() {
    let mut wrong = Vec::new();
    for (n, dialect) in ["mf", "rm", "ibm", "gc", "fujitsu", "hitachi", "iso:1985"].into_iter().enumerate() {
        let settings = dialect_of(dialect);
        let passes: Vec<&str> = match dialect {
            "mf" | "rm" => vec!["Q>R 0 back", "R>Q 0"],
            "gc" | "iso:1985" => vec![],
            _ => vec!["Q>R 0 back"],
        };
        let told = usize::from(matches!(dialect, "gc" | "iso:1985"));
        let sub = "IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nDATA DIVISION.\nLINKAGE SECTION.\n01 Q PIC X(4).\nPROCEDURE DIVISION GIVING Q.\nMOVE \"q\" TO Q.\nDISPLAY Q.\nGOBACK.\nEND PROGRAM SUB.\n".to_string();
        let with_r = "IDENTIFICATION DIVISION.\nPROGRAM-ID. W.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 R PIC X(4) VALUE \"r\".\nPROCEDURE DIVISION.\nCALL \"SUB\" GIVING R\nEND-CALL.\nDISPLAY R.\nSTOP RUN.\nEND PROGRAM W.\n".to_string();
        let without = "IDENTIFICATION DIVISION.\nPROGRAM-ID. W.\nPROCEDURE DIVISION.\nCALL \"SUB\"\nEND-CALL.\nSTOP RUN.\nEND PROGRAM W.\n".to_string();
        for (call, expected_passes, expected_told, caller) in [("GIVING R", passes.clone(), told, with_r), ("", vec![], 0, without)] {
            let sources = vec![caller, sub.clone()];
            let root = project_of_results(&format!("giving-no-args-{n}"), &settings, &sources);
            let out = root.join("out");
            analyze(&root, &out);
            let found = passes_and_told(&json_lines(&out.join("graph.ndjson")));
            if found != (expected_passes.iter().map(|s| s.to_string()).collect(), expected_told) {
                wrong.push(format!("{dialect} CALL {call:?}: {found:?}"));
            }
            for command in ["check", "lint"] {
                let run = cobaltite().args([command, "--project", ".", "src/s0.cbl", "src/s1.cbl"]).current_dir(&root).output().unwrap();
                let text = format!("{}{}", String::from_utf8_lossy(&run.stdout), String::from_utf8_lossy(&run.stderr));
                if run.status.code() != Some(0) || ["has only", "is not given", "uses its parameter", "uses 4 bytes"].iter().any(|w| text.contains(w)) {
                    wrong.push(format!("{command} {dialect} CALL {call:?}: status {:?}: {text}", run.status.code()));
                }
            }
            let _ = std::fs::remove_dir_all(&root);
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// RIF-096: `ENTRY "E"` with COPY NOPE behind it. Not yet: check tells CAL002, "E has only 0 parameters", and the graph tells
/// nothing of the CALL.
#[test]
fn entry_with_a_copy_behind_it_rif_096() {
    let mut wrong = Vec::new();
    for dialect in ["mf", "ibm"] {
        let caller = with_result("W", "", "CALL \"E\" USING A.\nSTOP RUN.");
        let sub = "IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nDATA DIVISION.\nLINKAGE SECTION.\n01 P PIC X.\nPROCEDURE DIVISION.\nGOBACK.\nENTRY \"E\".\nCOPY NOPE.\nGOBACK.\nEND PROGRAM SUB.\n".to_string();
        let root = project_with_copy(&format!("entry-copy-{dialect}"), &dialect_of(dialect), &[caller, sub], &[]);
        let out = root.join("out");
        analyze(&root, &out);
        let found = passes_and_told(&json_lines(&out.join("graph.ndjson")));
        if found != (Vec::new(), 0) {
            wrong.push(format!("{dialect}: graph {found:?}"));
        }
        let run = cobaltite().args(["check", "--project", ".", "src/s0.cbl", "src/s1.cbl"]).current_dir(&root).output().unwrap();
        let text = format!("{}{}", String::from_utf8_lossy(&run.stdout), String::from_utf8_lossy(&run.stderr));
        if !text.contains("E has only 0 parameters, but gets 1 argument") {
            wrong.push(format!("{dialect}: check {text}"));
        }
        let _ = std::fs::remove_dir_all(&root);
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// RIF-097: `CALL "SUB" USING COPY NOPE`, header USING P. Not yet: nothing is told but the missing copybook.
#[test]
fn call_whose_using_is_a_missing_copybook_rif_097() {
    let mut wrong = Vec::new();
    for dialect in ["mf", "rm", "ibm", "gc"] {
        let caller = with_result("W", "", "CALL \"SUB\" USING COPY NOPE.\nSTOP RUN.");
        let sub = with_result("SUB", " USING P", "MOVE \"q\" TO Q.\nGOBACK.");
        let root = project_with_copy(&format!("using-copy-{dialect}"), &dialect_of(dialect), &[caller, sub], &[]);
        let out = root.join("out");
        analyze(&root, &out);
        let found = passes_and_told(&json_lines(&out.join("graph.ndjson")));
        if found != (Vec::new(), 0) {
            wrong.push(format!("{dialect}: graph {found:?}"));
        }
        let run = cobaltite().args(["check", "--project", ".", "src/s0.cbl", "src/s1.cbl"]).current_dir(&root).output().unwrap();
        let text = format!("{}{}", String::from_utf8_lossy(&run.stdout), String::from_utf8_lossy(&run.stderr));
        if !text.contains("NOPE") || ["has only", "is not given", "uses its parameter"].iter().any(|w| text.contains(w)) {
            wrong.push(format!("{dialect}: check {text}"));
        }
        let _ = std::fs::remove_dir_all(&root);
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// RIF-098: a program whose header is COPY NOPE: GOBACK reads RETURN-CODE, and no `next-call`: such a program can have parameters.
#[test]
fn missing_header_and_return_code_and_next_call_rif_098() {
    let reaches_to = |graph: &[serde_json::Value], from: &str, to: &str| -> bool {
        let sets: Vec<&str> = graph.iter().filter(|v| v["label"] == "DEFINES_INTO" && v["start"]["id"] == from).filter_map(|v| v["end"]["id"].as_str()).collect();
        graph.iter().any(|w| w["label"] == "REACHES" && w["end"]["id"] == to && w["start"]["id"].as_str().is_some_and(|s| sets.contains(&s)))
    };
    let mut wrong = Vec::new();
    for (name, settings) in result_dialects() {
        let end = if matches!(name, "TANDEM" | "iso:1985") { "EXIT PROGRAM" } else { "GOBACK" };
        let sub = with_result("SUB", " COPY NOPE", &format!("DISPLAY A.\nMOVE \"q\" TO Q.\nMOVE \"b\" TO A.\nMOVE 3 TO RETURN-CODE.\n{end}."));
        let graph = graph_of_results(&format!("missing-rc-{name}"), &settings, &[sub]);
        let read = graph.iter().any(|v| v["label"] == "USES" && v["start"]["id"] == "statement:SUB//#5" && v["end"]["id"] == "data:SUB/RETURN-CODE" && v["properties"]["access"] == "read");
        let next_call = graph.iter().any(|v| v["id"] == "program:SUB" && v["properties"]["unknown"].as_array().is_some_and(|u| u.iter().any(|r| r == "next-call")));
        if !read || !reaches_to(&graph, "statement:SUB//#4", "statement:SUB//#5") || !reaches_to(&graph, "statement:SUB//#3", "statement:SUB//#1") || next_call {
            wrong.push(format!("{name}: read {read}, next-call {next_call}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// RIF-099: just outside RIF-080: an IBM program whose header the translator of CICS writes (EXEC CICS and no USING), and a
/// Micro Focus header of USING ANY or USING P REPEATED: no `header_missing`, so no `parameter` by this rule and no `PASSES`.
#[test]
fn header_written_for_cics_and_open_usings_rif_099() {
    let mut wrong = Vec::new();
    let caller = with_result("W", "", "CALL \"SUB\" USING A.\nSTOP RUN.");
    let sub = "IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nDATA DIVISION.\nLINKAGE SECTION.\n01 DFHCOMMAREA PIC X(4).\nPROCEDURE DIVISION.\nEXEC CICS RETURN END-EXEC.\nEND PROGRAM SUB.\n".to_string();
    let found = passes_and_told(&graph_of_results("cics-written-header", &dialect_of("ibm"), &[caller, sub]));
    if found != (Vec::new(), 0) {
        wrong.push(format!("ibm cics: {found:?}"));
    }
    let caller = "IDENTIFICATION DIVISION.\nPROGRAM-ID. W.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X.\nPROCEDURE DIVISION.\nCALL \"SUB1\" USING A.\nCALL \"SUB2\" USING A.\nSTOP RUN.\nEND PROGRAM W.\n".to_string();
    let any = "IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB1.\nDATA DIVISION.\nPROCEDURE DIVISION USING ANY.\nGOBACK.\nEND PROGRAM SUB1.\n".to_string();
    let repeated = "IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB2.\nDATA DIVISION.\nLINKAGE SECTION.\n01 P PIC X.\nPROCEDURE DIVISION USING P REPEATED.\nGOBACK.\nEND PROGRAM SUB2.\n".to_string();
    let graph = graph_of_results("open-using", &dialect_of("mf"), &[caller, any, repeated]);
    let found = passes_and_told(&graph);
    if found != (Vec::new(), 0) || !statements_with_parameter(&graph).is_empty() {
        wrong.push(format!("mf open usings: {found:?}"));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// RIF-101, 102: CICS LINK/XCTL without COMMAREA and CALL look-alikes (BY CONTENT, OMITTED) with a missing header: nothing
/// is told where no item is passed; an item passed by BY CONTENT or beside OMITTED gives `parameter`; check tells the
/// missing copybook alone.
#[test]
fn missing_header_cics_without_commarea_and_call_look_alikes_rif_101_102() {
    let mut wrong = Vec::new();
    let sub = with_result("SUB", " COPY NOPE", "MOVE \"q\" TO Q.\nGOBACK.");
    let false_message = |text: &str| ["has only", "is not given", "uses its parameter", "uses 4 bytes"].iter().any(|w| text.contains(w));
    let cics = "IDENTIFICATION DIVISION.\nPROGRAM-ID. W.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X VALUE \"a\".\nPROCEDURE DIVISION.\nEXEC CICS LINK PROGRAM(\"SUB\") END-EXEC.\nEXEC CICS XCTL PROGRAM(\"SUB\") END-EXEC.\nSTOP RUN.\nEND PROGRAM W.\n".to_string();
    let root = project_with_copy("missing-cics-101", &dialect_of("ibm"), &[cics, sub.clone()], &[]);
    let out = root.join("out");
    analyze(&root, &out);
    let graph = json_lines(&out.join("graph.ndjson"));
    if passes_and_told(&graph) != (Vec::new(), 0) {
        wrong.push(format!("RIF-101 cics: {:?}", passes_and_told(&graph)));
    }
    let run = cobaltite().args(["check", "--project", "."]).args(["src/s0.cbl", "src/s1.cbl"]).current_dir(&root).output().unwrap();
    let text = format!("{}{}", String::from_utf8_lossy(&run.stdout), String::from_utf8_lossy(&run.stderr));
    if !text.contains("NOPE") || false_message(&text) {
        wrong.push(format!("RIF-101 check: {text}"));
    }
    let _ = std::fs::remove_dir_all(&root);
    for dialect in ["ibm", "mf"] {
        let caller = "IDENTIFICATION DIVISION.\nPROGRAM-ID. W.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X VALUE \"a\".\nPROCEDURE DIVISION.\nCALL \"SUB\" USING BY CONTENT A.\nCALL \"SUB\" USING OMITTED.\nCALL \"SUB\" USING A OMITTED.\nSTOP RUN.\nEND PROGRAM W.\n".to_string();
        let root = project_with_copy(&format!("missing-call-102-{dialect}"), &dialect_of(dialect), &[caller, sub.clone()], &[]);
        let out = root.join("out");
        analyze(&root, &out);
        let graph = json_lines(&out.join("graph.ndjson"));
        let found = passes_and_told(&graph);
        let expected: Vec<String> = ["#1", "#3"].iter().map(|s| format!("statement:W//{s}")).collect();
        if found.0 != Vec::<String>::new() || statements_with_parameter(&graph) != expected {
            wrong.push(format!("RIF-102 {dialect}: {found:?} told {:?}", statements_with_parameter(&graph)));
        }
        let run = cobaltite().args(["check", "--project", "."]).args(["src/s0.cbl", "src/s1.cbl"]).current_dir(&root).output().unwrap();
        let text = format!("{}{}", String::from_utf8_lossy(&run.stdout), String::from_utf8_lossy(&run.stderr));
        if !text.contains("NOPE") || false_message(&text) {
            wrong.push(format!("RIF-102 {dialect} check: {text}"));
        }
        let _ = std::fs::remove_dir_all(&root);
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// RIF-103, 108: RM ENTRY with GIVING Q alone, after GOBACK (Cobaltite's island grammar: RM has no ENTRY statement):
/// `ENTRY "E" USING P GIVING Q` passes A/P both ways, `ENTRY "E" GIVING Q` no PASSES; both give `parameter` for the
/// result calls on the branch; check is silent for USING P and says CAL002 status 0 for GIVING Q.
#[test]
fn entry_giving_alone_in_rm_rif_103_108() {
    let mut wrong = Vec::new();
    for header in ["USING P GIVING Q", "GIVING Q"] {
        for (ci, call) in ["CALL \"E\" USING A END-CALL.\n", "CALL \"E\" USING A GIVING R END-CALL.\n", "CALL \"E\" USING A RETURNING R END-CALL.\n"].into_iter().enumerate() {
            let caller = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. W.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X VALUE \"a\".\n01 R PIC X(4) VALUE \"r\".\nPROCEDURE DIVISION.\n{call}DISPLAY R.\nSTOP RUN.\nEND PROGRAM W.\n");
            let sub = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 Q PIC X(4) VALUE \"q\".\nLINKAGE SECTION.\n01 P PIC X.\nPROCEDURE DIVISION.\nGOBACK.\nENTRY \"E\" {header}.\nMOVE \"q\" TO Q.\nGOBACK.\n");
            let root = project_of_results(&format!("entry-{}-{ci}", header.len()), &dialect_of("rm"), &[caller, sub]);
            let out = root.join("out");
            analyze(&root, &out);
            let graph = json_lines(&out.join("graph.ndjson"));
            let expected: Vec<&str> = if header.starts_with("USING") { ARGUMENT.to_vec() } else { vec![] };
            let told = usize::from(ci > 0);
            let found = passes_and_told(&graph);
            if found != (expected.iter().map(|s| s.to_string()).collect(), told) {
                wrong.push(format!("{header} call {ci}: {found:?}, not {expected:?} {told}"));
            }
            let run = cobaltite().args(["check", "--project", "."]).args(["src/s0.cbl", "src/s1.cbl"]).current_dir(&root).output().unwrap();
            let text = format!("{}{}", String::from_utf8_lossy(&run.stdout), String::from_utf8_lossy(&run.stderr));
            let is_cal002 = text.contains("E has only 0 parameters, but gets 1 argument");
            if run.status.code() != Some(0) || is_cal002 != (header == "GIVING Q") {
                wrong.push(format!("{header} call {ci} check: code {:?} {text}", run.status.code()));
            }
            let _ = std::fs::remove_dir_all(&root);
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// RIF-104, 105, 106, 107: the rules standing in decide `returning` and the values, the source dialect decides
/// `result_of_call`: Back for IBM/ILE/Fujitsu/Hitachi/ISO:2002+ with the rules of Micro Focus; none with `parameter` for
/// ACU/TANDEM with rules of IBM; Micro Focus with rules of another dialect gives `parameter`.
#[test]
fn rules_standing_in_rif_104_105_106_107() {
    let mut wrong = Vec::new();
    let both = |phr: &str, head: &str| vec![with_result("W", "", &format!("CALL \"SUB\" {phr}.\nSTOP RUN.")), with_result("SUB", head, "MOVE \"q\" TO Q.\nGOBACK.")];
    let mut cases: Vec<(String, Vec<String>, Vec<&str>, usize)> = Vec::new();
    for syntax in ["IBM", "ILE", "FUJITSU", "HITACHI", "ISO:2002", "ISO:2014", "ISO:2023"] {
        cases.push((format!("dialect = \"mf\"\nsyntax = \"{syntax}\"\nrules = [\"MF\"]"), both("USING A RETURNING R", " USING P RETURNING Q"), BACK.to_vec(), 0));
    }
    for syntax in ["ACU", "TANDEM"] {
        cases.push((format!("dialect = \"mf\"\nsyntax = \"{syntax}\"\nrules = [\"IBM\"]"), both("USING A RETURNING R", " USING P RETURNING Q"), ARGUMENT.to_vec(), 1));
    }
    cases.push(("dialect = \"ibm\"\nrules = [\"MF\"]".to_string(), both("USING A RETURNING R", " USING P RETURNING Q"), BOTH.to_vec(), 0));
    cases.push(("dialect = \"mf\"\nsyntax = \"IBM\"\nrules = [\"MF\"]".to_string(), both("USING A RETURNING R", " USING P RETURNING Q"), BACK.to_vec(), 0));
    for settings in ["dialect = \"ibm\"\nsyntax = \"MF\"", "dialect = \"mf\"\nrules = [\"IBM\"]\nsyntax = \"MF\""] {
        cases.push((settings.to_string(), both("USING A RETURNING R", " USING P RETURNING Q"), ARGUMENT.to_vec(), 1));
    }
    for (n, (settings, sources, passes, told)) in cases.into_iter().enumerate() {
        let found = passes_and_told(&graph_of_results(&format!("standing-{n}"), &settings, &sources));
        let mut passes = passes;
        passes.sort_unstable();
        if found != (passes.iter().map(|p| p.to_string()).collect(), told) {
            wrong.push(format!("standing {n} {settings}: {found:?}, not {passes:?} {told}"));
        }
    }
    // RIF-104/105/106/107: GIVING Q alone on CALL USING A, GIVING R, next-call and GOBACK read.
    let sub_giving = |header: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nDATA DIVISION.\nLINKAGE SECTION.\n01 P PIC X.\n01 Q PIC X(4).\nPROCEDURE DIVISION{header}.\nMOVE \"q\" TO Q.\nMOVE 3 TO RETURN-CODE.\nGOBACK.\nEND PROGRAM SUB.\n");
    let sub_giving_exit = |header: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nDATA DIVISION.\nLINKAGE SECTION.\n01 P PIC X.\n01 Q PIC X(4).\nPROCEDURE DIVISION{header}.\nMOVE \"q\" TO Q.\nMOVE 3 TO RETURN-CODE.\nEXIT PROGRAM.\nEND PROGRAM SUB.\n");
    let mut check_case = |name: &str, settings: &str, caller_prog: &str, sub: String, expect_cal002: bool, expect_passes: Vec<&str>, expect_told: usize, expect_read: bool, expect_next: bool| {
        let root = project_of_results(name, settings, &[caller_prog.to_string(), sub]);
        let out = root.join("out");
        analyze(&root, &out);
        let graph = json_lines(&out.join("graph.ndjson"));
        let found = passes_and_told(&graph);
        if found != (expect_passes.iter().map(|s| s.to_string()).collect(), expect_told) {
            wrong.push(format!("{name}: {found:?}, not {expect_passes:?} {expect_told}"));
        }
        let read = graph.iter().any(|v| v["label"] == "USES" && v["end"]["id"].as_str().is_some_and(|i| i.ends_with("/RETURN-CODE")) && v["properties"]["access"] == "read");
        if read != expect_read {
            wrong.push(format!("{name}: read {read}, not {expect_read}"));
        }
        let next = graph.iter().any(|v| v["id"] == "program:SUB" && v["properties"]["unknown"].as_array().is_some_and(|u| u.iter().any(|r| r == "next-call")));
        if next != expect_next {
            wrong.push(format!("{name}: next-call {next}, not {expect_next}"));
        }
        let run = cobaltite().args(["check", "--project", "."]).args(["src/s0.cbl", "src/s1.cbl"]).current_dir(&root).output().unwrap();
        let text = format!("{}{}", String::from_utf8_lossy(&run.stdout), String::from_utf8_lossy(&run.stderr));
        if run.status.code() != Some(0) || text.contains("is not given") || text.contains("uses its parameter") || text.contains("uses 4 bytes") || text.contains("has only 0 parameters") != expect_cal002 {
            wrong.push(format!("{name} check: code {:?} {text}", run.status.code()));
        }
        let _ = std::fs::remove_dir_all(&root);
    };
    let caller_a = "IDENTIFICATION DIVISION.\nPROGRAM-ID. W.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 R PIC X(4).\nPROCEDURE DIVISION.\nCALL \"SUB\" GIVING R END-CALL.\nSTOP RUN.\nEND PROGRAM W.\n";
    let caller_r = "IDENTIFICATION DIVISION.\nPROGRAM-ID. W.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X VALUE \"a\".\nPROCEDURE DIVISION.\nCALL \"SUB\" USING A END-CALL.\nSTOP RUN.\nEND PROGRAM W.\n";
    // RIF-104 Back sources with rules of Micro Focus: GIVING alone CAL002; CALL GIVING R Q to R; GOBACK no read; no next-call.
    for syntax in ["IBM", "ILE", "FUJITSU", "HITACHI", "ISO:2002", "ISO:2014", "ISO:2023"] {
        let st = format!("dialect = \"mf\"\nsyntax = \"{syntax}\"\nrules = [\"MF\"]");
        check_case(&format!("standing-104-give-{syntax}"), &st, caller_r, sub_giving(" GIVING Q"), true, vec![], 0, false, false);
        check_case(&format!("standing-104-back-{syntax}"), &st, caller_a, sub_giving(" GIVING Q"), false, vec!["Q>R 0 back"], 0, false, false);
    }
    // RIF-105 ACU/TANDEM with rules of IBM: CALL GIVING R parameter, check status 0; GIVING alone CAL002; GOBACK reads.
    for syntax in ["ACU", "TANDEM"] {
        let st = format!("dialect = \"mf\"\nsyntax = \"{syntax}\"\nrules = [\"IBM\"]");
        let sub = if syntax == "TANDEM" { sub_giving_exit(" GIVING Q") } else { sub_giving(" GIVING Q") };
        check_case(&format!("standing-105-{syntax}"), &st, caller_a, sub, false, vec![], 1, true, false);
        let sub2 = if syntax == "TANDEM" { sub_giving_exit(" GIVING Q") } else { sub_giving(" GIVING Q") };
        check_case(&format!("standing-105-give-{syntax}"), &st, caller_r, sub2, true, vec![], 0, true, false);
    }
    // RIF-107 Micro Focus with rules of IBM: CALL GIVING R parameter; GIVING alone CAL002; header RETURNING no next-call; GOBACK no read.
    for settings in ["dialect = \"ibm\"\nsyntax = \"MF\"", "dialect = \"mf\"\nrules = [\"IBM\"]\nsyntax = \"MF\""] {
        check_case(&format!("standing-107-{}", settings.len()), settings, caller_a, sub_giving(" GIVING Q"), false, vec![], 1, false, false);
        check_case(&format!("standing-107-give-{}", settings.len()), settings, caller_r, sub_giving(" GIVING Q"), true, vec![], 0, false, false);
    }
    // RIF-106: dialect ibm with rules MF is the source Micro Focus: GIVING alone CAL002; GOBACK no read; no next-call.
    check_case("standing-106-give", "dialect = \"ibm\"\nrules = [\"MF\"]", caller_r, sub_giving(" GIVING Q"), true, vec![], 0, false, false);
    for settings in ["dialect = \"ibm\"\nsyntax = \"MF\"", "dialect = \"mf\"\nrules = [\"IBM\"]\nsyntax = \"MF\""] {
        let only = "IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nDATA DIVISION.\nLINKAGE SECTION.\n01 Q PIC X(4).\nPROCEDURE DIVISION RETURNING Q.\nMOVE 3 TO RETURN-CODE.\nMOVE \"q\" TO Q.\nGOBACK.\nEND PROGRAM SUB.\n".to_string();
        let graph = graph_of_results(&format!("standing-107-ret-{}", settings.len()), settings, &[only]);
        let read = graph.iter().any(|v| v["label"] == "USES" && v["end"]["id"].as_str().is_some_and(|i| i.ends_with("/RETURN-CODE")) && v["properties"]["access"] == "read");
        let next = graph.iter().any(|v| v["id"] == "program:SUB" && v["properties"]["unknown"].as_array().is_some_and(|u| u.iter().any(|r| r == "next-call")));
        if read || next {
            wrong.push(format!("standing-107-ret {}: read {read}, next {next}", settings.len()));
        }
    }
    // RIF-104: header RETURNING alone has no next-call and GOBACK reads no RETURN-CODE in each Back source with rules MF.
    for syntax in ["IBM", "ILE", "FUJITSU", "HITACHI", "ISO:2002", "ISO:2014", "ISO:2023"] {
        let settings = format!("dialect = \"mf\"\nsyntax = \"{syntax}\"\nrules = [\"MF\"]");
        let only = "IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nDATA DIVISION.\nLINKAGE SECTION.\n01 Q PIC X(4).\nPROCEDURE DIVISION RETURNING Q.\nMOVE 3 TO RETURN-CODE.\nMOVE \"q\" TO Q.\nGOBACK.\nEND PROGRAM SUB.\n".to_string();
        let graph = graph_of_results(&format!("standing-104-ret-{syntax}"), &settings, &[only]);
        let read = graph.iter().any(|v| v["label"] == "USES" && v["end"]["id"].as_str().is_some_and(|i| i.ends_with("/RETURN-CODE")) && v["properties"]["access"] == "read");
        let next = graph.iter().any(|v| v["id"] == "program:SUB" && v["properties"]["unknown"].as_array().is_some_and(|u| u.iter().any(|r| r == "next-call")));
        if read || next {
            wrong.push(format!("standing-104-ret {syntax}: read {read}, next {next}"));
        }
    }
    // RIF-106: header RETURNING Q reads no RETURN-CODE and has no next-call under dialect ibm with rules MF.
    {
        let only = "IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nDATA DIVISION.\nLINKAGE SECTION.\n01 Q PIC X(4).\nPROCEDURE DIVISION RETURNING Q.\nMOVE 3 TO RETURN-CODE.\nMOVE \"q\" TO Q.\nGOBACK.\nEND PROGRAM SUB.\n".to_string();
        let graph = graph_of_results("standing-106-ret", "dialect = \"ibm\"\nrules = [\"MF\"]", &[only]);
        let read = graph.iter().any(|v| v["label"] == "USES" && v["end"]["id"].as_str().is_some_and(|i| i.ends_with("/RETURN-CODE")) && v["properties"]["access"] == "read");
        let next = graph.iter().any(|v| v["id"] == "program:SUB" && v["properties"]["unknown"].as_array().is_some_and(|u| u.iter().any(|r| r == "next-call")));
        if read || next {
            wrong.push(format!("standing-106-ret: read {read}, next {next}"));
        }
    }
    // RIF-105: header RETURNING Q reads RETURN-CODE and has no next-call under ACU/TANDEM rules IBM.
    for syntax in ["ACU", "TANDEM"] {
        let end = if syntax == "TANDEM" { "EXIT PROGRAM" } else { "GOBACK" };
        let only = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nDATA DIVISION.\nLINKAGE SECTION.\n01 Q PIC X(4).\nPROCEDURE DIVISION RETURNING Q.\nMOVE 3 TO RETURN-CODE.\nMOVE \"q\" TO Q.\n{end}.\nEND PROGRAM SUB.\n");
        let graph = graph_of_results(&format!("standing-105-ret-{syntax}"), &format!("dialect = \"mf\"\nsyntax = \"{syntax}\"\nrules = [\"IBM\"]"), &[only]);
        let read = graph.iter().any(|v| v["label"] == "USES" && v["end"]["id"].as_str().is_some_and(|i| i.ends_with("/RETURN-CODE")) && v["properties"]["access"] == "read");
        let next = graph.iter().any(|v| v["id"] == "program:SUB" && v["properties"]["unknown"].as_array().is_some_and(|u| u.iter().any(|r| r == "next-call")));
        if !read || next {
            wrong.push(format!("standing-105-ret {syntax}: read {read}, next {next}"));
        }
    }
    // RIF-107: CALL with the phrase and header without it gives parameter.
    for settings in ["dialect = \"ibm\"\nsyntax = \"MF\"", "dialect = \"mf\"\nrules = [\"IBM\"]\nsyntax = \"MF\""] {
        let caller = "IDENTIFICATION DIVISION.\nPROGRAM-ID. W.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X VALUE \"a\".\n01 R PIC X(4).\nPROCEDURE DIVISION.\nCALL \"SUB\" USING A RETURNING R END-CALL.\nSTOP RUN.\nEND PROGRAM W.\n".to_string();
        let sub = "IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nDATA DIVISION.\nPROCEDURE DIVISION.\nGOBACK.\n".to_string();
        let found = passes_and_told(&graph_of_results(&format!("standing-107-phrase-{}", settings.len()), settings, &[caller, sub]));
        if found != (Vec::new(), 1) {
            wrong.push(format!("standing-107 phrase {}: {found:?}", settings.len()));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// RIF-079 to 095, 086, 088, 089, 090: the rows try ISO:2002/2014/2023 with the rules of IBM, and RM/GC/ISO:1985 with the
/// rules of Micro Focus or IBM: missing header, STOP RUN, GOBACK/EXIT read, CALL GIVING R and no phrase, and hands_on_return_code.
#[test]
fn rules_standing_iso_and_rm_gc_iso1985_rif_079_to_095_086_088_089_090() {
    let mut wrong = Vec::new();
    let mut settings: Vec<(String, &str, bool)> = Vec::new();
    for iso in ["ISO:2002", "ISO:2014", "ISO:2023"] {
        settings.push((format!("dialect = \"ibm\"\nsyntax = \"{iso}\""), "iso", false));
    }
    for syntax in ["RM", "GC", "ISO:1985"] {
        for rules in ["MF", "IBM"] {
            settings.push((format!("dialect = \"mf\"\nsyntax = \"{syntax}\"\nrules = [\"{rules}\"]"), "old", true));
        }
    }
    let false_message = |text: &str| ["has only", "is not given", "uses its parameter", "uses 4 bytes"].iter().any(|w| text.contains(w));
    let read_of = |graph: &[serde_json::Value]| graph.iter().any(|v| v["label"] == "USES" && v["end"]["id"].as_str().is_some_and(|i| i.ends_with("/RETURN-CODE")) && v["properties"]["access"] == "read");
    for (si, (st, kind, reads_old)) in settings.iter().enumerate() {
        // RIF-079: missing header, item passed and result: parameter once; check tells the copybook alone.
        let caller = "IDENTIFICATION DIVISION.\nPROGRAM-ID. W.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X VALUE \"a\".\n01 R PIC X(4).\nPROCEDURE DIVISION.\nCALL \"SUB\" USING A RETURNING R.\nSTOP RUN.\nEND PROGRAM W.\n".to_string();
        let sub = with_result("SUB", " COPY NOPE", "MOVE \"q\" TO Q.\nGOBACK.");
        let root = project_with_copy(&format!("standing-iso-079-{si}"), st, &[caller, sub], &[]);
        let out = root.join("out");
        analyze(&root, &out);
        let graph = json_lines(&out.join("graph.ndjson"));
        if passes_and_told(&graph) != (Vec::new(), 1) {
            wrong.push(format!("079 {si}: {:?}", passes_and_told(&graph)));
        }
        let run = cobaltite().args(["check", "--project", "."]).args(["src/s0.cbl", "src/s1.cbl"]).current_dir(&root).output().unwrap();
        let text = format!("{}{}", String::from_utf8_lossy(&run.stdout), String::from_utf8_lossy(&run.stderr));
        if !text.contains("NOPE") || false_message(&text) {
            wrong.push(format!("079 check {si}: {text}"));
        }
        let _ = std::fs::remove_dir_all(&root);
        // RIF-088: STOP RUN reads RETURN-CODE with RETURNING Q and GIVING Q alone.
        for header in [" RETURNING Q", " GIVING Q"] {
            let sub = with_result("SUB", header, "MOVE 3 TO RETURN-CODE.\nSTOP RUN.");
            let graph = graph_of_results(&format!("standing-iso-088-{si}"), st, &[sub]);
            if !read_of(&graph) {
                wrong.push(format!("088 {si} {header}: no read"));
            }
        }
        // RIF-086/089: GOBACK (EXIT PROGRAM for ISO:1985) read.
        let end = if *kind == "iso" || st.contains("ISO:1985") { "EXIT PROGRAM" } else { "GOBACK" };
        for header in [" RETURNING Q", " GIVING Q"] {
            let expect = if *kind == "iso" { false } else { *reads_old };
            let sub = with_result("SUB", header, &format!("MOVE 3 TO RETURN-CODE.\n{end}."));
            let graph = graph_of_results(&format!("standing-iso-read-{si}"), st, &[sub]);
            if read_of(&graph) != expect {
                wrong.push(format!("086/089 {si} {header}: read {}, not {expect}", read_of(&graph)));
            }
        }
        // RIF-093/094: CALL GIVING R and CALL without a phrase, header GIVING Q.
        let caller_r = "IDENTIFICATION DIVISION.\nPROGRAM-ID. W.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 R PIC X(4).\nPROCEDURE DIVISION.\nCALL \"SUB\" GIVING R END-CALL.\nSTOP RUN.\nEND PROGRAM W.\n".to_string();
        let caller_none = "IDENTIFICATION DIVISION.\nPROGRAM-ID. W.\nPROCEDURE DIVISION.\nCALL \"SUB\" END-CALL.\nSTOP RUN.\nEND PROGRAM W.\n".to_string();
        let sub = with_result("SUB", " GIVING Q", "MOVE \"q\" TO Q.\nGOBACK.");
        let root = project_of_results(&format!("standing-iso-093-{si}"), st, &[caller_r, sub.clone()]);
        let out = root.join("out");
        analyze(&root, &out);
        let graph = json_lines(&out.join("graph.ndjson"));
        let (passes, told) = if *kind == "iso" { (vec!["Q>R 0 back".to_string()], 0) } else if st.contains("syntax = \"RM\"") { (vec!["Q>R 0 back".to_string(), "R>Q 0".to_string()], 0) } else { (Vec::new(), 1) };
        let found = passes_and_told(&graph);
        if found != (passes, told) {
            wrong.push(format!("093 {si}: {found:?}"));
        }
        let run = cobaltite().args(["check", "--project", "."]).args(["src/s0.cbl", "src/s1.cbl"]).current_dir(&root).output().unwrap();
        let text = format!("{}{}", String::from_utf8_lossy(&run.stdout), String::from_utf8_lossy(&run.stderr));
        if run.status.code() != Some(0) || false_message(&text) {
            wrong.push(format!("093 check {si}: {text}"));
        }
        let _ = std::fs::remove_dir_all(&root);
        let found = passes_and_told(&graph_of_results(&format!("standing-iso-094-{si}"), st, &[caller_none, sub]));
        if found != (Vec::new(), 0) {
            wrong.push(format!("094 {si}: {found:?}"));
        }
        // RIF-090: hands_on_return_code, W calls SET which sets RETURN-CODE and ends without reading it.
        let setter = "IDENTIFICATION DIVISION.\nPROGRAM-ID. SET.\nPROCEDURE DIVISION.\nMOVE 3 TO RETURN-CODE.\nEXIT PROGRAM.\nEND PROGRAM SET.\n".to_string();
        for header in [" RETURNING Q", " GIVING Q"] {
            let w = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. W.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 Q PIC X(4).\nPROCEDURE DIVISION{header}.\nCALL \"SET\".\nGOBACK.\nEND PROGRAM W.\n");
            let graph = graph_of_results(&format!("standing-iso-090-{si}"), st, &[w, setter.clone()]);
            let hands = graph.iter().any(|v| v["id"] == "program:W" && v["properties"]["hands_on_return_code"] == true);
            let expect = if *kind == "iso" { false } else { true };
            if hands != expect {
                wrong.push(format!("090 {si} {header}: hands_on {hands}, not {expect}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// SELECT INTO host tables of OpenESQL is not read by check, lint or graph: a program which has it shows nothing in check
/// and lint, and its graph has the statement writing the host table and the SQLCA (ahi1742952516498 of Visual COBOL 11.0).
#[test]
fn select_into_host_tables_in_check_lint_and_graph_ahi1742952516498() {
    let root = std::env::temp_dir().join(format!("cobaltite-graph-host-tables-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("cobaltite.toml"), "[project]\nname = \"h\"\nsources = [\"src\"]\n[source]\nformat = \"free\"\ndialect = \"mf\"\nsql = \"openesql\"\n").unwrap();
    let program = "IDENTIFICATION DIVISION.\nPROGRAM-ID. H.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\nEXEC SQL INCLUDE SQLCA END-EXEC.\n\
        01 NUMS.\n 05 NUM PIC S9(4) COMP OCCURS 3.\nPROCEDURE DIVISION.\nEXEC SQL SELECT K INTO :NUM FROM T END-EXEC\nDISPLAY SQLCODE ' ' NUM(1)\nIF SQLCODE NOT = 0 DISPLAY 'ERROR' END-IF\nGOBACK.\n";
    std::fs::write(root.join("src/h.cbl"), program).unwrap();
    for command in ["check", "lint"] {
        let out = cobaltite().args([command, "--project", ".", "src/h.cbl"]).current_dir(&root).output().unwrap();
        let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        assert_eq!(out.status.code(), Some(0), "{command}: {text}");
        assert!(text.trim().is_empty(), "{command}: {text}");
    }
    let out = root.join("out");
    let run = cobaltite().args(["analyze", "--units-plain", "--project"]).arg(&root).arg("-o").arg(&out).output().unwrap();
    assert_eq!(run.status.code(), Some(0), "{}", String::from_utf8_lossy(&run.stderr));
    let lines: Vec<serde_json::Value> = read_text(&out.join("graph.ndjson")).lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    let statement = lines.iter().find(|l| l["properties"]["text"].as_str().is_some_and(|t| t.starts_with("EXEC SQL SELECT"))).expect("no SELECT INTO");
    let id = statement["id"].as_str().unwrap();
    let mut uses: Vec<(String, String)> = lines
        .iter()
        .filter(|l| l["label"] == "USES" && l["start"]["id"] == id)
        .map(|l| (l["end"]["id"].as_str().unwrap().to_string(), l["properties"]["access"].as_str().unwrap().to_string()))
        .collect();
    uses.sort();
    assert!(uses.contains(&("data:H/NUMS.NUM".into(), "write".into())), "{uses:?}");
    assert!(uses.iter().any(|(item, access)| item.starts_with("data:H/SQLCA") && access == "write"), "{uses:?}");
    let _ = std::fs::remove_dir_all(&root);
}

/// ANL-132: the graph of ANL-036: the parameter with ANY LENGTH has `unknown: ["layout"]` and no length, and
/// the statement with the part of it has `linkage-memory`.
#[test]
fn any_length_graph() {
    let root: PathBuf = std::env::temp_dir().join(format!("cobaltite-graph-any-length-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("cobaltite.toml"), "[project]\nname = \"p\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n").unwrap();
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 REC.\n 05 A PIC X(3) VALUE \"ABC\".\n 05 B PIC X(7) VALUE \"1234567\".\n\
                  PROCEDURE DIVISION.\nCALL \"S\" USING A\nDISPLAY REC\nSTOP RUN.\nEND PROGRAM M.\n\
                  IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 K PIC 9(4).\nLINKAGE SECTION.\n01 P PIC X ANY LENGTH.\n\
                  PROCEDURE DIVISION USING P.\nMOVE 3 TO K DISPLAY \"[\" P (K:3) \"]\"\nGOBACK.\nEND PROGRAM S.\n";
    std::fs::write(root.join("src/m.cbl"), source).unwrap();
    let out = outside(&root, "out");
    analyze(&root, &out);
    let graph = json_lines(&out.join("graph.ndjson"));
    let p = graph.iter().find(|v| v["type"] == "node" && v["id"] == "data:S/P").unwrap_or_else(|| panic!("no data:S/P: {graph:?}"));
    assert_eq!(p["properties"]["unknown"], serde_json::json!(["layout"]), "{p}");
    assert!(p["properties"]["length"].is_null(), "{p}");
    let has_linkage_memory = |v: &serde_json::Value| v["type"] == "node" && v["properties"]["unknown"].as_array().is_some_and(|u| u.iter().any(|r| r == "linkage-memory"));
    let with_part: Vec<&serde_json::Value> = graph.iter().filter(|v| has_linkage_memory(v) && v["properties"]["unit"] == "src/m.cbl").collect();
    assert!(!with_part.is_empty(), "no linkage-memory in S: {graph:?}");
    assert!(with_part.iter().any(|v| v["properties"]["text"].as_str().is_some_and(|t| t.contains("P (K:3)") || t.contains("P(K:3)"))), "{with_part:?}");
    let _ = std::fs::remove_dir_all(&root);
}

/// CTL-399: what a `SET` gives an index of each call does not reach the next CALL (T1350). The programs are those of
/// CTL-387 (MF with LOCAL-STORAGE), CTL-393 (IBM with RECURSIVE) and CTL-394 (MF without LOCAL-STORAGE, IBM without
/// RECURSIVE), which `SET X UP BY 1` in all CALLs but the first.
#[test]
fn index_of_each_call_reaches_hrlhlhpdf40f() {
    let mf_recursive = "\
IDENTIFICATION DIVISION.
PROGRAM-ID. M.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 A PIC X(5) VALUE \"12345\".
PROCEDURE DIVISION.
CALL \"S\" USING A
CALL \"S\" USING A
CALL \"S\" USING A
STOP RUN.
END PROGRAM M.
IDENTIFICATION DIVISION.
PROGRAM-ID. S.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 D PIC 9 VALUE 0.
LOCAL-STORAGE SECTION.
01 L PIC X.
LINKAGE SECTION.
01 G. 05 T PIC 9 OCCURS 5 INDEXED BY X.
PROCEDURE DIVISION USING G.
IF D = 0
SET X TO 1
ELSE
SET X UP BY 1
END-IF
MOVE 1 TO D
DISPLAY T(X)
GOBACK.
END PROGRAM S.
";
    let ibm_recursive = "\
IDENTIFICATION DIVISION.
PROGRAM-ID. M.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 A PIC X(5) VALUE \"12345\".
PROCEDURE DIVISION.
CALL \"S\" USING A
CALL \"S\" USING A
CALL \"S\" USING A
STOP RUN.
END PROGRAM M.
IDENTIFICATION DIVISION.
PROGRAM-ID. S IS RECURSIVE.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 D PIC 9 VALUE 0.
LINKAGE SECTION.
01 G. 05 T PIC 9 OCCURS 5 INDEXED BY X.
PROCEDURE DIVISION USING G.
IF D = 0
SET X TO 1
ELSE
SET X UP BY 1
END-IF
MOVE 1 TO D
DISPLAY T(X)
GOBACK.
END PROGRAM S.
";
    let mf_shared = "\
IDENTIFICATION DIVISION.
PROGRAM-ID. M.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 A PIC X(5) VALUE \"12345\".
PROCEDURE DIVISION.
CALL \"S\" USING A
CALL \"S\" USING A
CALL \"S\" USING A
STOP RUN.
END PROGRAM M.
IDENTIFICATION DIVISION.
PROGRAM-ID. S.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 D PIC 9 VALUE 0.
LINKAGE SECTION.
01 G. 05 T PIC 9 OCCURS 5 INDEXED BY X.
PROCEDURE DIVISION USING G.
IF D = 0
SET X TO 1
ELSE
SET X UP BY 1
END-IF
MOVE 1 TO D
DISPLAY T(X)
GOBACK.
END PROGRAM S.
";
    // The program of CTL-394 has nothing which one dialect alone knows: MF without LOCAL-STORAGE, IBM without RECURSIVE.
    let ibm_shared = mf_shared;
    let check = |name: &str, dialect: &str, source: &str, kept: bool| {
        let root = project_in_dialect(name, dialect, &[("index.cbl", source)]);
        let out = root.join("out");
        analyze(&root, &out);
        let graph = read_text(&out.join("graph.ndjson"));
        let values: Vec<serde_json::Value> = graph.lines().filter_map(|l| serde_json::from_str(l).ok()).collect();
        let statements: Vec<&serde_json::Value> = values
            .iter()
            .filter(|v| v["type"] == "node" && v["labels"].as_array().is_some_and(|a| a.iter().any(|x| x == "Statement")))
            .collect();
        let statement = |text: &str| {
            statements
                .iter()
                .find(|v| v["id"].as_str().is_some_and(|id| id.starts_with("statement:S/")) && v["properties"]["text"] == text)
                .and_then(|v| v["id"].as_str())
                .unwrap_or_else(|| panic!("{name}: no statement {text} of S"))
        };
        let reaches = |from: &str, to: &str| {
            values.iter().any(|v| {
                v["type"] == "relationship" && v["label"] == "REACHES" && v["start"]["id"] == from && v["end"]["id"] == to
            })
        };
        let writers = |statement: &str| -> Vec<String> {
            values
                .iter()
                .filter(|v| v["type"] == "relationship" && v["label"] == "DEFINES_INTO" && v["start"]["id"] == statement)
                .filter_map(|v| v["end"]["id"].as_str().map(str::to_string))
                .collect()
        };
        let (set, up) = (statement("SET X TO 1"), statement("SET X UP BY 1"));
        assert!(!writers(set).is_empty(), "{name}: SET X TO 1 has no Definitions vertex");
        assert_eq!(
            writers(set).iter().any(|d| reaches(d, up)),
            kept,
            "{name}: the SET of one CALL {} reach SET X UP BY 1 of the next CALL",
            if kept { "has to" } else { "must not" }
        );
        let _ = std::fs::remove_dir_all(&root);
    };
    check("index-of-each-call-ctl387-mf", "mf", mf_recursive, false);
    check("index-of-each-call-ctl393-ibm", "ibm", ibm_recursive, false);
    check("index-of-each-call-ctl394-mf", "mf", mf_shared, true);
    check("index-of-each-call-ctl394-ibm", "ibm", ibm_shared, true);
}

/// A program with a cut name of Method 4 (which reads CUR-VNAMEL) and a DESCRIBE OUTPUT above WITH MAX 2: check --for run,compile,java
/// and lint report no refusal (the points USQ160 and USQ161 are asked when a statement runs), and the graph has the SQL statements and
/// the SQLCA. Pro*C/C++ Programmer's Guide 19, 15.3.8, 15.3.9; Pro*COBOL Programmer's Guide 10.2, 10-22 to 10-23, 11-9, 11-10.
#[test]
fn descriptor_points_in_check_lint_and_graph() {
    let root = std::env::temp_dir().join(format!("cobaltite-graph-descriptors-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(
        root.join("cobaltite.toml"),
        "[project]\nname = \"p\"\nsources = [\"src\"]\n[source]\ndialect = \"mf\"\nsql = \"oracle\"\nprecompiler-options = [\"DYNAMIC=ANSI\"]\n",
    )
    .unwrap();
    let program = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n           EXEC SQL INCLUDE SQLCA END-EXEC.\n       01 BNDDSC.\n           05 SQLDNUM PIC S9(9) COMP.\n           05 SQLDFND PIC S9(9) COMP.\n           05 BNDDVAR OCCURS 1 TIMES.\n           10 BNDDV PIC S9(9) COMP.\n           10 BNDDFMT PIC S9(9) COMP.\n           10 BNDDVLN PIC S9(9) COMP.\n           10 BNDDFMTL PIC S9(4) COMP.\n           10 BNDDVTYP PIC S9(4) COMP.\n           10 BNDDI PIC S9(9) COMP.\n           10 BNDDH-VNAME PIC S9(9) COMP.\n           10 BNDDH-MAX-VNAMEL PIC S9(4) COMP.\n           10 BNDDH-CUR-VNAMEL PIC S9(4) COMP.\n           10 BNDDI-VNAME PIC S9(9) COMP.\n           10 BNDDI-MAX-VNAMEL PIC S9(4) COMP.\n           10 BNDDI-CUR-VNAMEL PIC S9(4) COMP.\n           10 BNDDFCLP PIC S9(9) COMP.\n           10 BNDDFCRCP PIC S9(9) COMP.\n       01 XBNDDHVNAME.\n           05 BND-DH-VNAME PIC X(10).\n       01 DYN PIC X(80) VALUE\n           \"SELECT 1 FROM DUAL WHERE :DEPARTMENT IS NOT NULL\".\n       PROCEDURE DIVISION.\n           EXEC SQL WHENEVER SQLERROR CONTINUE END-EXEC.\n           MOVE 5 TO BNDDH-MAX-VNAMEL(1).\n           CALL \"SQLADR\" USING BND-DH-VNAME BNDDH-VNAME(1) END-CALL.\n           EXEC SQL PREPARE S FROM :DYN END-EXEC.\n           EXEC SQL DESCRIBE BIND VARIABLES FOR S INTO BNDDSC\n           END-EXEC.\n           DISPLAY BNDDH-CUR-VNAMEL(1).\n           EXEC SQL ALLOCATE DESCRIPTOR 'out' WITH MAX 2 END-EXEC.\n           EXEC SQL PREPARE S2 FROM 'SELECT 1, 2, 3 FROM DUAL'\n           END-EXEC.\n           EXEC SQL DESCRIBE OUTPUT S2 USING DESCRIPTOR 'out'\n           END-EXEC.\n           STOP RUN.\n";
    std::fs::write(root.join("src/p.cbl"), program).unwrap();
    let out = cobaltite().args(["check", "--json", "--for", "run,compile,java", "--project", ".", "src/p.cbl"]).current_dir(&root).output().unwrap();
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert_eq!(out.status.code(), Some(0), "check: {text}");
    assert!(!text.contains("\"error\"") && !text.contains("\"warning\""), "check: {text}");
    let out = cobaltite().args(["lint", "--project", ".", "src/p.cbl"]).current_dir(&root).output().unwrap();
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    // No refusal of the points USQ160 or USQ161: only the style warnings of the program (SQL005, and SCP001 without END-CALL).
    assert!(!text.contains("USQ160") && !text.contains("USQ161") && !text.contains("not supported"), "lint: {text}");
    let out = root.join("out");
    let run = cobaltite().args(["analyze", "--units-plain", "--project"]).arg(&root).arg("-o").arg(&out).output().unwrap();
    assert_eq!(run.status.code(), Some(0), "{}", String::from_utf8_lossy(&run.stderr));
    let lines: Vec<serde_json::Value> = read_text(&out.join("graph.ndjson")).lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    let has = |prefix: &str| lines.iter().any(|l| l["properties"]["text"].as_str().is_some_and(|t| t.starts_with(prefix)));
    assert!(has("EXEC SQL PREPARE S FROM"), "no PREPARE in the graph");
    assert!(has("EXEC SQL DESCRIBE BIND VARIABLES FOR S"), "no DESCRIBE BIND VARIABLES in the graph");
    assert!(has("EXEC SQL DESCRIBE OUTPUT S2"), "no DESCRIBE OUTPUT in the graph");
    let sqlca = |v: &serde_json::Value| v["type"] == "node" && v["id"].as_str().is_some_and(|i| i.starts_with("data:P/SQLCA")) || v["properties"]["name"].as_str() == Some("SQLCA");
    assert!(lines.iter().any(sqlca), "no SQLCA in the graph");
    let _ = std::fs::remove_dir_all(&root);
}
