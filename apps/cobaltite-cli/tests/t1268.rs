//! The statements of design/reads.md "Each place of a name in the grammar" in `analyze`, `check` and
//! `lint` (rows DFL-1012 to 1027, 1032 to 1034, 1050 to 1054, 1064 to 1067, 1073 to 1080; RDS-021,
//! 023, 024, 027).

mod native;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

struct Graph {
    nodes: Vec<Value>,
    edges: Vec<Value>,
}

fn folder(name: &str) -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!("cobaltite-t1268-{name}-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    dir
}

fn write_project(dir: &Path, dialect: &str, syntax: Option<&str>, directives: &[&str], files: &[(&str, &str)]) {
    let mut toml = format!("[project]\nname = \"p\"\nsources = [\"src\"]\n[source]\nformat = \"free\"\ndialect = \"{dialect}\"\n");
    if let Some(s) = syntax {
        toml.push_str(&format!("syntax = \"{s}\"\n"));
    }
    if !directives.is_empty() {
        let list: Vec<String> = directives.iter().map(|d| format!("{d:?}")).collect();
        toml.push_str(&format!("directives = [{}]\n", list.join(", ")));
    }
    std::fs::write(dir.join("cobaltite.toml"), toml).unwrap();
    for (name, text) in files {
        std::fs::write(dir.join("src").join(name), text).unwrap();
    }
}

/// `(base dialect of the project, syntax)` from a spec as `MF`, `RM`, `ACU`, `ILE`, `TANDEM`, `ISO`, `MF+MS`.
fn project_dialect(spec: &str) -> (String, Option<String>, Vec<String>) {
    let mut parts = spec.split('+');
    let base = parts.next().unwrap();
    let extras: Vec<String> = parts
        .map(|e| match e {
            "PREPROCESS(WINDOW1)" => "PREPROCESS(window1)".to_string(),
            other => other.to_string(),
        })
        .collect();
    if base.contains(':') {
        return (base.to_string(), None, extras);
    }
    match base {
        "MF" => ("mf".into(), None, extras),
        "IBM" => ("ibm".into(), None, extras),
        "GC" => ("gc".into(), None, extras),
        "RM" => ("rm".into(), None, extras),
        "FUJITSU" => ("fujitsu".into(), None, extras),
        "HITACHI" => ("hitachi".into(), None, extras),
        "ACU" => ("mf".into(), Some("ACU".into()), extras),
        "ILE" => ("mf".into(), Some("ILE".into()), extras),
        "TANDEM" => ("mf".into(), Some("TANDEM".into()), extras),
        "ISO" => ("mf".into(), Some("ISO:2002".into()), extras),
        "TANDEM-GC" => ("gc".into(), Some("TANDEM".into()), extras),
        other => panic!("dialect {other}"),
    }
}

fn analyze(spec: &str, source: &str) -> Graph {
    let (dialect, syntax, directives) = project_dialect(spec);
    run_analyze(&dialect, syntax.as_deref(), &directives, source)
}

fn run_analyze(dialect: &str, syntax: Option<&str>, directives: &[String], source: &str) -> Graph {
    let docs: Vec<&str> = directives.iter().map(String::as_str).collect();
    let dir = folder(&format!("g{}", source.len()));
    write_project(&dir, dialect, syntax, &docs, &[("C.cbl", source)]);
    let out = dir.join("out");
    let done = Command::new(env!("CARGO_BIN_EXE_cobaltite"))
        .args(["analyze", "--compress", "none", "--project"])
        .arg(&dir)
        .arg("-o")
        .arg(&out)
        .output()
        .unwrap();
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    let text = std::fs::read_to_string(out.join("graph.ndjson")).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    let nodes: Vec<Value> = text.lines().filter_map(|l| serde_json::from_str(l).ok()).filter(|v: &Value| v["type"] == "node").collect();
    let mut edges = Vec::new();
    for l in text.lines() {
        if let Ok(v) = serde_json::from_str::<Value>(l) {
            if v["type"] == "relationship" {
                edges.push(v);
            }
        }
    }
    Graph { nodes, edges }
}

fn check(spec: &str, source: &str, command: &str) -> String {
    check_status(spec, source, command).1
}

fn check_status(spec: &str, source: &str, command: &str) -> (Option<i32>, String) {
    let (dialect, syntax, directives) = project_dialect(spec);
    let docs: Vec<String> = directives.clone();
    let docs: Vec<&str> = docs.iter().map(String::as_str).collect();
    let dir = folder(&format!("{}", command));
    write_project(&dir, &dialect, syntax.as_deref(), &docs, &[("C.cbl", source)]);
    let done = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args([command, "--project"]).arg(&dir).arg(dir.join("src")).current_dir(&dir).output().unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    (done.status.code(), format!("{}{}", String::from_utf8_lossy(&done.stdout), String::from_utf8_lossy(&done.stderr)))
}

/// The exit status and the output of a program `M` with `run`, compiled and as Java; without LLVM it is not compiled.
fn three_ways(dialect: &str, source: &str) -> Vec<(&'static str, (Option<i32>, String))> {
    let dir = folder("three-ways");
    let file = dir.join("m.cbl");
    std::fs::write(&file, source).unwrap();
    let done = |mut command: Command| {
        let o = command.current_dir(&dir).output().unwrap();
        (o.status.code(), format!("{}{}", String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n"), if o.status.success() { String::new() } else { String::from_utf8_lossy(&o.stderr).into_owned() }))
    };
    let cobaltite = |command: &str| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        c.args([command, "--format", "free", "--dialect", dialect]);
        c
    };
    let mut run = cobaltite("run");
    run.arg(&file);
    let mut all = vec![("run", done(run))];
    match native::options() {
        Ok(native) => {
            let executable = dir.join("program");
            let mut compile = cobaltite("compile");
            compile.args(native).arg(&file).arg("-o").arg(&executable);
            let made = done(compile);
            all.push(("compiled", if made.0 == Some(0) { done(Command::new(&executable)) } else { made }));
        }
        Err(why) => eprintln!("Skipped: {why}."),
    }
    let classes = dir.join("java");
    let mut java = cobaltite("java");
    java.arg(&file).arg("-o").arg(&classes);
    let made = done(java);
    all.push(("java", if made.0 != Some(0) {
        made
    } else {
        let mut sources = Vec::new();
        let mut folders = vec![classes.clone()];
        while let Some(f) = folders.pop() {
            for entry in std::fs::read_dir(f).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    folders.push(path);
                } else if path.extension().is_some_and(|e| e == "java") {
                    sources.push(path);
                }
            }
        }
        let mut javac = Command::new("javac");
        javac.args(["-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", "-d"]).arg(&classes).args(&sources);
        let made = done(javac);
        let mut start = Command::new("java");
        start.args(["-XX:-UsePerfData", "-cp"]).arg(&classes).arg("M");
        if made.0 == Some(0) { done(start) } else { made }
    }));
    let _ = std::fs::remove_dir_all(&dir);
    all
}

fn line_of(source: &str, needle: &str) -> u32 {
    source.lines().position(|l| l.contains(needle)).unwrap_or_else(|| panic!("no line {needle:?}")) as u32 + 1
}

fn statement<'a>(g: &'a Graph, source: &str, needle: &str) -> &'a Value {
    let line = line_of(source, needle);
    let found: Vec<&Value> = g
        .nodes
        .iter()
        .filter(|v| v["labels"][0] == "Statement" && v["properties"]["line"].as_u64() == Some(line as u64))
        .collect();
    let outer = found.iter().min_by_key(|v| {
        let col = v["properties"]["column"].as_u64().unwrap_or(u64::MAX);
        let end = v["properties"]["end_column"].as_u64().unwrap_or(0);
        (col, std::cmp::Reverse(end))
    });
    outer.copied().unwrap_or_else(|| panic!("no statement at line {line} ({needle})"))
}

fn short(id: &str) -> String {
    id.rsplit(['.', '/']).next().unwrap_or(id).to_string()
}

/// The `USES` of a statement, as `prefix:ITEM`; `u` for update; `i` before implicit.
fn uses(g: &Graph, source: &str, needle: &str) -> BTreeSet<String> {
    let id = statement(g, source, needle)["id"].as_str().unwrap().to_string();
    let mut out = BTreeSet::new();
    for e in g.edges.iter().filter(|e| e["label"] == "USES" && e["start"]["id"] == id) {
        let access = e["properties"]["access"].as_str().unwrap();
        let letter = &access[..1];
        let implicit = if e["properties"]["implicit"] == true { "i" } else { "" };
        let name = short(e["end"]["id"].as_str().unwrap());
        out.insert(format!("{implicit}{letter}:{name}"));
    }
    out
}

/// The statement's uses with `u` written as `r` and `w` (as `expected.tsv` of the graph cases).
fn both(set: &BTreeSet<String>) -> BTreeSet<String> {
    set.iter()
        .flat_map(|t| {
            let (pre, rest) = t.split_once(':').unwrap();
            if let Some(prefix) = pre.strip_suffix('u') {
                vec![format!("{prefix}r:{rest}"), format!("{prefix}w:{rest}")]
            } else {
                vec![t.clone()]
            }
        })
        .collect()
}

fn unknown(g: &Graph, source: &str, needle: &str) -> Vec<String> {
    statement(g, source, needle)["properties"]["unknown"].as_array().map(|a| a.iter().map(|v| v.as_str().unwrap().to_string()).collect()).unwrap_or_default()
}

/// The lines of the statements which write `item` and reach the read of it at `needle`.
fn reaches(g: &Graph, source: &str, needle: &str, item: &str) -> BTreeSet<u32> {
    let read_id = statement(g, source, needle)["id"].as_str().unwrap().to_string();
    let mut writers: BTreeMap<String, BTreeSet<u32>> = BTreeMap::new();
    for e in g.edges.iter().filter(|e| e["label"] == "DEFINES_INTO") {
        let line = statement_id_line(g, e["start"]["id"].as_str().unwrap());
        if let Some(line) = line {
            writers.entry(e["end"]["id"].as_str().unwrap().to_string()).or_default().insert(line);
        }
    }
    let mut out = BTreeSet::new();
    for e in g.edges.iter().filter(|e| e["label"] == "REACHES" && e["end"]["id"] == read_id) {
        let def = e["start"]["id"].as_str().unwrap();
        let item_id = g
            .nodes
            .iter()
            .find(|v| v["id"] == def)
            .and_then(|v| v["properties"]["item"].as_str())
            .unwrap_or("");
        if item_id == item || short(item_id) == item {
            if let Some(w) = writers.get(def) {
                out.extend(w.iter().copied());
            }
        }
    }
    out
}

fn statement_id_line(g: &Graph, id: &str) -> Option<u32> {
    g.nodes.iter().find(|v| v["id"] == id).and_then(|v| v["properties"]["line"].as_u64()).map(|l| l as u32)
}

fn prog(data: &str, procedure: &str, extra: &str) -> String {
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n{extra}\nDATA DIVISION.\nFILE SECTION.\n{data}\nPROCEDURE DIVISION.\nMAIN.\n{procedure}\nSTOP RUN.\n"
    )
}

fn simple(data: &str, procedure: &str) -> String {
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\nMAIN.\n{procedure}\nSTOP RUN.\n"
    )
}

#[test]
fn dfl_1012_retry_reads_its_operands() {
    let src = prog(
        "FD F1.\n01 R1 PIC X(4).\n",
        "OPEN INPUT RETRY N TIMES F1.\nREAD F1 RETRY FOR N SECONDS.\nWRITE R1 RETRY 3 TIMES.\nREWRITE R1 RETRY FOR N SECONDS.\nDELETE F1 RETRY FOR N SECONDS.",
        "SELECT F1 ASSIGN TO \"f1\" ORGANIZATION SEQUENTIAL FILE STATUS IS FS1.",
    )
    .replace("PROCEDURE DIVISION.", "WORKING-STORAGE SECTION.\n01 FS1 PIC XX. 01 N PIC 9(4).\nPROCEDURE DIVISION.");
    let g = analyze("MF", &src);
    for s in ["OPEN INPUT RETRY N TIMES F1.", "READ F1 RETRY FOR N SECONDS.", "REWRITE R1 RETRY FOR N SECONDS.", "DELETE F1 RETRY FOR N SECONDS."] {
        let u = uses(&g, &src, s);
        assert!(u.iter().any(|t| t == "r:N"), "{s}: {u:?}");
    }
}

#[test]
fn dfl_1013_chain_and_on_read_their_operands() {
    let src = simple("01 A PIC X(4). 01 B PIC X(4). 01 C PIC X(4). 01 D PIC X(4). 01 N PIC 9(4). 01 M PIC 9(4). 01 O PIC 9(4).", "CHAIN A USING B BY CONTENT C BY VALUE D.\nON N AND EVERY M UNTIL O CONTINUE.");
    let g = analyze("MF", &src);
    let u = uses(&g, &src, "CHAIN A USING");
    for want in ["r:A", "r:B", "r:C", "r:D"] {
        assert!(u.contains(want), "{want}: {u:?}");
    }
    let u = uses(&g, &src, "ON N AND EVERY");
    for want in ["r:N", "r:M", "r:O"] {
        assert!(u.contains(want), "{want}: {u:?}");
    }
}

#[test]
fn dfl_1014_wait_reads_its_pointers_and_writes_returning_and_status() {
    let src = simple(
        "01 TH THREAD-POINTER. 01 EV EVENT-POINTER. 01 TPG. 05 TP POINTER OCCURS 5. 01 I PIC 9(4). 01 A PIC X(4). 01 N PIC 9(4). 01 H. 05 TH2 THREAD-POINTER.",
        "WAIT FOR TH RETURNING A STATUS N.\nWAIT FOR EV.\nWAIT FOR TP(I).\nWAIT FOR TH2 OF H.",
    );
    let g = analyze("MF", &src);
    let u = uses(&g, &src, "WAIT FOR TH RETURNING");
    assert!(u.contains("r:TH") && u.contains("w:A") && u.contains("w:N"), "{u:?}");
    let u = uses(&g, &src, "WAIT FOR EV.");
    assert!(u.contains("r:EV"), "{u:?}");
    let u = uses(&g, &src, "WAIT FOR TP(I).");
    assert!(u.contains("r:TP") && u.contains("r:I"), "{u:?}");
    let u = uses(&g, &src, "WAIT FOR TH2 OF H.");
    assert!(u.contains("r:TH2"), "{u:?}");
}

#[test]
fn dfl_1015_wait_checks_an_undefined_name() {
    let src = simple("01 TH THREAD-POINTER.", "WAIT FOR NOPE.");
    let out = check("MF", &src, "check");
    assert!(out.contains("NOPE is not defined"), "{out}");
    let src2 = simple("01 TH THREAD-POINTER.", "WAIT FOR TH.");
    let lint = check("MF", &src2, "lint");
    assert!(!lint.contains("TH") && !lint.contains("DAT010"), "{lint}");
}

#[test]
fn dfl_1016_open_of_a_synchronization_item_writes_it() {
    let src = simple("01 MX MUTEX-POINTER. 01 SM SEMAPHORE-POINTER. 01 EV EVENT-POINTER. 01 MN MONITOR-POINTER.", "OPEN MX.\nOPEN SM.\nOPEN EV.\nOPEN MN.");
    let g = analyze("MF", &src);
    for (s, item) in [("OPEN MX.", "MX"), ("OPEN SM.", "SM"), ("OPEN EV.", "EV"), ("OPEN MN.", "MN")] {
        let u = uses(&g, &src, s);
        assert!(u.contains(&format!("w:{item}")), "{s}: {u:?}");
    }
}

#[test]
fn dfl_1017_try_catch_raise_sync() {
    let src = simple("01 OB OBJECT REFERENCE.", "TRY CONTINUE CATCH OB CONTINUE END-TRY.\nRAISE OB.\nSYNC ON OB CONTINUE END-SYNC.");
    let g = analyze("MF", &src);
    assert!(uses(&g, &src, "TRY CONTINUE CATCH").contains("w:OB"));
    assert!(uses(&g, &src, "RAISE OB.").contains("r:OB"));
    assert!(uses(&g, &src, "SYNC ON OB").contains("r:OB"));
}

#[test]
fn dfl_1018_create_and_reset_a_collection() {
    let src = simple("01 LI PIC X(4).", "CREATE LI.\nRESET LI.");
    let g = analyze("MF", &src);
    assert!(uses(&g, &src, "CREATE LI.").contains("w:LI"));
    assert!(uses(&g, &src, "RESET LI.").contains("u:LI"));
}

#[test]
fn dfl_1019_write_and_rewrite_key_and_plain_text_are_read() {
    let src = prog(
        "FD F1.\n01 R1.\n05 R1A PIC X(4).\n05 R1B PIC X(4).\n01 A PIC X(4).\n01 B PIC X(4).",
        "WRITE R1 KEY IS B.\nWRITE R1 KEY IS PLAIN-TEXT A.\nREWRITE R1 KEY IS B.",
        "SELECT F1 ASSIGN TO \"f1\" ORGANIZATION SEQUENTIAL.",
    );
    let g = analyze("MF", &src);
    assert!(uses(&g, &src, "WRITE R1 KEY IS B.").contains("r:B"));
    let u = uses(&g, &src, "WRITE R1 KEY IS PLAIN-TEXT A.");
    assert!(u.contains("r:A") && u.contains("r:R1"), "{u:?}");
    let u = uses(&g, &src, "REWRITE R1 KEY IS B.");
    assert!(u.contains("r:B") && u.contains("r:R1"), "{u:?}");
}

#[test]
fn dfl_1020_set_length_and_size_of_a_dynamic_item() {
    for spec in ["MF:VC-12.0", "IBM:6.3"] {
        let src = simple(
            "01 L PIC X DYNAMIC LENGTH LIMIT 20 VALUE \"abcdef\". 01 N PIC 9(4). 01 AR PIC X(4) OCCURS 3.",
            "MOVE \"abcdef\" TO L.\nSET LENGTH OF L TO N.\nDISPLAY L.\nSET SIZE OF L TO N.\nSET LENGTH OF L UP BY N.\nSET SIZE OF L DOWN BY N.\nSET SIZE OF AR TO 3.",
        );
        let g = analyze(spec, &src);
        let u = uses(&g, &src, "SET LENGTH OF L TO N.");
        assert!(both(&u).contains("r:L") && both(&u).contains("w:L") && u.contains("r:N"), "{spec} length to: {u:?}");
        let r = reaches(&g, &src, "SET LENGTH OF L TO N.", "L");
        assert!(r.contains(&line_of(&src, "MOVE \"abcdef\" TO L.")), "{spec}: {r:?}");
        let u = uses(&g, &src, "SET SIZE OF L TO N.");
        assert!(both(&u).contains("r:L") && both(&u).contains("w:L"), "{spec} size to: {u:?}");
        let r = reaches(&g, &src, "DISPLAY L.", "L");
        assert!(r.contains(&line_of(&src, "SET LENGTH OF L TO N.")), "{spec} display: {r:?}");
        if spec.starts_with("MF") {
            let u = uses(&g, &src, "SET LENGTH OF L UP BY N.");
            assert!(u.iter().any(|t| t.ends_with(":L") && t.contains('u')) && u.contains("r:N"), "{spec} up: {u:?}");
            let u = uses(&g, &src, "SET SIZE OF L DOWN BY N.");
            assert!(u.iter().any(|t| t.ends_with(":L") && t.contains('u')) && u.contains("r:N"), "{spec} down: {u:?}");
        }
        let u = uses(&g, &src, "SET SIZE OF AR TO 3.");
        assert!(u.contains("w:AR"), "{spec} array: {u:?}");
    }
}

#[test]
fn dfl_1021_sort_and_merge_files_by_clause_mf() {
    let files = "SELECT S1 ASSIGN TO \"s1\". SELECT U ASSIGN TO \"u\". SELECT V ASSIGN TO \"v\".\n01 FS PIC XX.";
    let data = "SD S1 RECORD VARYING FROM 1 TO 9 DEPENDING ON L1.\n01 SR1. 05 SR PIC X(4).\nFD U RECORD VARYING FROM 1 TO 9 DEPENDING ON L2.\n01 RU PIC X(9).\nFD V RECORD VARYING FROM 1 TO 9 DEPENDING ON L3.\n01 RV PIC X(9).";
    let ws = "01 L1 PIC 9(4). 01 L2 PIC 9(4). 01 L3 PIC 9(4).";
    let src = prog(data, "MOVE 5 TO L1.\nSORT S1 ASCENDING KEY SR USING U GIVING V.\nDISPLAY L1.\nMERGE S1 ASCENDING KEY SR USING U GIVING V.", files).replace("PROCEDURE DIVISION.", &format!("WORKING-STORAGE SECTION.\n{ws}\nPROCEDURE DIVISION."));
    let g = analyze("MF", &src);
    let u = uses(&g, &src, "SORT S1 ASCENDING KEY SR USING U GIVING V.");
    assert!(u.contains("iw:L1") && u.contains("iw:L2"), "sort: {u:?}");
    assert!(!u.iter().any(|t| t.ends_with(":L3")), "sort L3: {u:?}");
    let r = reaches(&g, &src, "DISPLAY L1.", "L1");
    assert!(r.contains(&line_of(&src, "MOVE 5 TO L1.")), "display L1: {r:?}");
    let u = uses(&g, &src, "MERGE S1 ASCENDING KEY SR USING U GIVING V.");
    assert!(u.contains("iw:L1") && u.contains("iw:L2"), "merge: {u:?}");
}

#[test]
fn dfl_1022_sort_and_merge_linage_of_giving_file() {
    for spec in ["MF", "IBM", "GC"] {
        let files = "SELECT S1 ASSIGN TO \"s1\". SELECT U ASSIGN TO \"u\". SELECT V ASSIGN TO \"v\".";
        let data = "SD S1.\n01 SR1. 05 SR PIC X(4).\nFD U LINAGE IS LU LINES.\n01 RU PIC X(9).\nFD V LINAGE IS LN LINES.\n01 RV PIC X(9).";
        let ws = "01 LU PIC 9(4). 01 LN PIC 9(4).";
        let src = prog(data, "SORT S1 ASCENDING KEY SR USING U GIVING V.", files).replace("PROCEDURE DIVISION.", &format!("WORKING-STORAGE SECTION.\n{ws}\nPROCEDURE DIVISION."));
        let g = analyze(spec, &src);
        let u = uses(&g, &src, "SORT S1 ASCENDING KEY SR USING U GIVING V.");
        assert!(u.contains("ir:LN") && !u.iter().any(|t| t.ends_with(":LU")), "{spec}: {u:?}");
    }
}

#[test]
fn dfl_1023_sort_and_merge_of_ibm_and_gnucobol_read_the_giving_record() {
    for spec in ["IBM", "GC"] {
        let files = "SELECT S1 ASSIGN TO \"s1\". SELECT U ASSIGN TO \"u\". SELECT V ASSIGN TO \"v\".";
        let data = "SD S1 RECORD VARYING FROM 1 TO 9 DEPENDING ON L1.\n01 SR1. 05 SR PIC X(4).\nFD U RECORD VARYING FROM 1 TO 9 DEPENDING ON L2.\n01 RU PIC X(9).\nFD V RECORD VARYING FROM 1 TO 9 DEPENDING ON L3.\n01 RV PIC X(9).";
        let ws = "01 L1 PIC 9(4). 01 L2 PIC 9(4). 01 L3 PIC 9(4).";
        let src = prog(data, "MOVE 5 TO L1.\nSORT S1 ASCENDING KEY SR USING U GIVING V.\nDISPLAY L1.", files).replace("PROCEDURE DIVISION.", &format!("WORKING-STORAGE SECTION.\n{ws}\nPROCEDURE DIVISION."));
        let g = analyze(spec, &src);
        let u = uses(&g, &src, "SORT S1 ASCENDING KEY SR USING U GIVING V.");
        assert!(u.contains("iw:L1") && u.contains("iw:L2") && u.contains("ir:L3"), "{spec}: {u:?}");
    }
}

#[test]
fn dfl_1024_encoding_of_json_and_xml_is_read() {
    let src = simple(
        "01 D PIC X(99). 01 G. 05 X PIC X(4). 01 N PIC 9(4).",
        "XML GENERATE D FROM G ENCODING N.\nXML PARSE D WITH ENCODING N PROCESSING PROCEDURE P.\nJSON GENERATE D FROM G ENCODING N.\nJSON PARSE D INTO G ENCODING N.\nP. EXIT.",
    );
    let g = analyze("IBM", &src);
    for s in ["XML GENERATE D FROM G ENCODING N.", "XML PARSE D WITH ENCODING N", "JSON GENERATE D FROM G ENCODING N.", "JSON PARSE D INTO G ENCODING N."] {
        assert!(uses(&g, &src, s).contains("r:N"), "{s}");
    }
}

#[test]
fn dfl_1025_places_without_an_answer_are_form() {
    let src = simple(
        "01 T.\n05 TE OCCURS 5 INDEXED BY IX.\n10 T1 PIC 99.\n10 T2 PIC X(4).\n01 U PIC X(4).",
        "SORT TE DESCENDING USING U.",
    );
    let g = analyze("MF", &src);
    let s = "SORT TE DESCENDING USING U.";
    assert!(unknown(&g, &src, s).contains(&"form".to_string()), "{:?}", unknown(&g, &src, s));
    let src2 = simple("01 A PIC X(4).", "DISPLAY MESSAGE BOX A.");
    let g2 = analyze("MF", &src2);
    assert!(unknown(&g2, &src2, "DISPLAY MESSAGE BOX A.").contains(&"form".to_string()));
    let src3 = simple("01 L PIC X(4).", "SERVICE RELOAD L.");
    let g3 = analyze("IBM", &src3);
    let u = uses(&g3, &src3, "SERVICE RELOAD L.");
    assert!(u.contains("a:L"), "{u:?}");
    assert!(unknown(&g3, &src3, "SERVICE RELOAD L.").contains(&"form".to_string()));
}

#[test]
fn dfl_1026_check_and_lint_of_retry_wait_catch_create_reset() {
    let src = prog(
        "FD F1.\n01 R1 PIC X(4).",
        "WAIT FOR TH RETURNING A.\nDISPLAY A.\nREAD F1 RETRY FOR N SECONDS.\nMOVE 1 TO N.",
        "SELECT F1 ASSIGN TO \"f1\".",
    )
    .replace("PROCEDURE DIVISION.", "WORKING-STORAGE SECTION.\n01 FS1 PIC XX. 01 TH THREAD-POINTER. 01 A PIC 9(4). 01 N PIC 9(4).\nPROCEDURE DIVISION.");
    let out = check("MF", &src, "check");
    assert!(out.contains("N is used") || out.contains("DAT003"), "{out}");
    let src2 = prog(
        "FD F1.\n01 R1 PIC X(4).",
        "WAIT FOR TH RETURNING A.\nMOVE 1 TO A.\nDISPLAY A.\nMOVE 1 TO N.\nREAD F1 RETRY FOR N SECONDS.\nDISPLAY N.",
        "SELECT F1 ASSIGN TO \"f1\".",
    )
    .replace("PROCEDURE DIVISION.", "WORKING-STORAGE SECTION.\n01 FS1 PIC XX. 01 TH THREAD-POINTER. 01 A PIC 9(4). 01 N PIC 9(4).\nPROCEDURE DIVISION.");
    let out2 = check("MF", &src2, "check");
    assert!(!out2.contains("A is given a value") && !out2.contains("A is used") && !out2.contains("N is used") && !out2.contains("N is given"), "{out2}");
}

#[test]
fn dfl_1027_accept_on_exception_is_written() {
    for spec in ["RM", "ACU", "GC"] {
        let src = simple("01 A PIC X(4). 01 N PIC 9(4). 01 M PIC 9(4).", "ACCEPT A LINE N ON EXCEPTION M CONTINUE.");
        let g = analyze(spec, &src);
        let u = uses(&g, &src, "ACCEPT A LINE N ON EXCEPTION M");
        assert!(both(&u).contains("w:A") && u.contains("r:N") && u.contains("w:M"), "{spec}: {u:?}");
    }
}

#[test]
fn dfl_1032_sort_procedures_and_sd_record_varying() {
    let files = "SELECT S1 ASSIGN TO \"s1\".";
    let data = "SD S1 RECORD VARYING FROM 1 TO 9 DEPENDING ON L1.\n01 SR1. 05 SR PIC X(4).";
    let ws = "01 L1 PIC 9(4).";
    let mut src = prog(data, "MOVE 5 TO L1.\nSORT S1 ASCENDING KEY SR INPUT PROCEDURE P1 OUTPUT PROCEDURE P2.\nDISPLAY L1.", files);
    src = src.replace("PROCEDURE DIVISION.", &format!("WORKING-STORAGE SECTION.\n{ws}\nPROCEDURE DIVISION."));
    src = src.replace("STOP RUN.", "STOP RUN.\nP1.\nRELEASE SR1.\nP2.\nRETURN S1.");
    for spec in ["MF", "IBM"] {
        let g = analyze(spec, &src);
        let u = uses(&g, &src, "SORT S1 ASCENDING KEY SR INPUT PROCEDURE");
        assert!(!u.iter().any(|t| t.ends_with(":L1")), "{spec} sort L1: {u:?}");
        let u = uses(&g, &src, "RELEASE SR1.");
        assert!(u.contains("ir:L1"), "{spec} release: {u:?}");
    }
    // MERGE with OUTPUT PROCEDURE and a RELEASE in an INPUT PROCEDURE.
    let src = prog(data, "MOVE 5 TO L1.\nMERGE S1 ASCENDING KEY SR USING S2 OUTPUT PROCEDURE P2.\nDISPLAY L1.", "SELECT S1 ASSIGN TO \"s1\". SELECT S2 ASSIGN TO \"s2\". SD S2.\n01 SR2 PIC X(4).").replace("PROCEDURE DIVISION.", &format!("WORKING-STORAGE SECTION.\n{ws}\nPROCEDURE DIVISION.")).replace("STOP RUN.", "STOP RUN.\nP2.\nRETURN S1.");
    let g = analyze("MF", &src);
    let u = uses(&g, &src, "MERGE S1 ASCENDING KEY SR USING S2 OUTPUT PROCEDURE");
    assert!(!u.iter().any(|t| t.ends_with(":L1")), "merge L1: {u:?}");
}

#[test]
fn dfl_1033_relative_keys_of_using_and_giving_files() {
    let data = "SD S1.\n01 SR1. 05 SR PIC X(4).\nFD U.\n01 RU_REC PIC X(9).\nFD V.\n01 RV_REC PIC X(9).";
    let ws = "01 RU PIC 9(4). 01 RV PIC 9(4).";
    for spec in ["MF", "IBM"] {
        for access in ["", " ACCESS SEQUENTIAL"] {
            let files = format!("SELECT S1 ASSIGN TO \"s1\". SELECT U ASSIGN TO \"u\" ORGANIZATION RELATIVE{access} RELATIVE KEY RU. SELECT V ASSIGN TO \"v\" ORGANIZATION RELATIVE{access} RELATIVE KEY RV.");
            let src = prog(data, "SORT S1 ASCENDING KEY SR USING U GIVING V.", &files).replace("PROCEDURE DIVISION.", &format!("WORKING-STORAGE SECTION.\n{ws}\nPROCEDURE DIVISION."));
            let g = analyze(spec, &src);
            let u = uses(&g, &src, "SORT S1 ASCENDING KEY SR USING U GIVING V.");
            assert!(u.contains("iw:RU") && u.contains("iw:RV"), "{spec}{access}: {u:?}");
        }
    }
}

#[test]
fn dfl_1034_one_phrase_of_each() {
    let files = "SELECT S1 ASSIGN TO \"s1\". SELECT U ASSIGN TO \"u\". SELECT V ASSIGN TO \"v\".";
    let data = "SD S1 RECORD VARYING FROM 1 TO 9 DEPENDING ON L1.\n01 SR1. 05 SR PIC X(4).\nFD U RECORD VARYING FROM 1 TO 9 DEPENDING ON L2.\n01 RU PIC X(9).\nFD V RECORD VARYING FROM 1 TO 9 DEPENDING ON L3.\n01 RV PIC X(9).";
    let ws = "01 L1 PIC 9(4). 01 L2 PIC 9(4). 01 L3 PIC 9(4).";
    let src = prog(data, "SORT S1 ASCENDING KEY SR USING U OUTPUT PROCEDURE P1.", files).replace("PROCEDURE DIVISION.", &format!("WORKING-STORAGE SECTION.\n{ws}\nPROCEDURE DIVISION.")).replace("STOP RUN.", "STOP RUN.\nP1.\nEXIT.");
    let g = analyze("MF", &src);
    let u = uses(&g, &src, "SORT S1 ASCENDING KEY SR USING U OUTPUT PROCEDURE");
    assert!(u.contains("iw:L2") && !u.iter().any(|t| t.ends_with(":L1")), "{u:?}");
    // INPUT PROCEDURE and GIVING: the SD length is written, the giving length is not used.
    let mut src = prog(data, "SORT S1 ASCENDING KEY SR INPUT PROCEDURE P1 GIVING V.", files).replace("PROCEDURE DIVISION.", &format!("WORKING-STORAGE SECTION.\n{ws}\nPROCEDURE DIVISION.")).replace("STOP RUN.", "STOP RUN.\nP1.\nRELEASE SR1.");
    let g = analyze("MF", &src);
    let u = uses(&g, &src, "SORT S1 ASCENDING KEY SR INPUT PROCEDURE");
    assert!(u.contains("iw:L1") && !u.iter().any(|t| t.ends_with(":L3")), "{u:?}");
    let _ = &mut src;
    // Indexed files: the key of the GIVING file is read, the key of the USING file is not used.
    let files = "SELECT S1 ASSIGN TO \"s1\". SELECT IU ASSIGN TO \"iu\" ORGANIZATION INDEXED RECORD KEY IKU. SELECT IV ASSIGN TO \"iv\" ORGANIZATION INDEXED RECORD KEY IKV.";
    let data = "SD S1.\n01 SR1. 05 SR PIC X(4).\nFD IU.\n01 RU. 05 IKU PIC X(4).\nFD IV.\n01 RV. 05 IKV PIC X(4).";
    let src = prog(data, "SORT S1 ASCENDING KEY SR USING IU GIVING IV.", files);
    let g = analyze("MF", &src);
    let u = uses(&g, &src, "SORT S1 ASCENDING KEY SR USING IU GIVING IV.");
    assert!(u.contains("ir:IKV") && !u.iter().any(|t| t.ends_with(":IKU")), "{u:?}");
}

#[test]
fn dfl_1050_what_is_right_today() {
    let src = simple(
        "01 A PIC X(4). 01 B PIC X(4). 01 C PIC X(4). 01 DOCU PIC X(99). 01 IX PIC 99. 01 N PIC 9(4). 01 M PIC 9(4). 01 K PIC X(4). 01 TG. 05 T PIC X(4) OCCURS 5.",
        "INSPECT A TALLYING M FOR TRAILING B.\nINSPECT A REPLACING TRAILING B BY \"x\".\nUNSTRING DOCU DELIMITED BY ALL B INTO C.\nSET IX DOWN BY N.\nEVALUATE N + 1 WHEN M + 1 CONTINUE WHEN M THRU N CONTINUE END-EVALUATE.\nDISPLAY A AT LINE N COL M.\nPERFORM VARYING M FROM N + 1 BY N UNTIL M > 5 CONTINUE END-PERFORM.\nGOBACK RETURNING N + 1.",
    );
    let g = analyze("MF", &src);
    let u = uses(&g, &src, "INSPECT A TALLYING M FOR TRAILING B.");
    assert!(u.contains("r:A") && u.contains("r:B") && u.contains("u:M"), "{u:?}");
    let u = uses(&g, &src, "INSPECT A REPLACING TRAILING B BY \"x\".");
    assert!(u.contains("u:A") && u.contains("r:B"), "{u:?}");
    let u = uses(&g, &src, "UNSTRING DOCU DELIMITED BY ALL B INTO C.");
    assert!(u.contains("r:DOCU") && u.contains("r:B") && u.contains("w:C"), "{u:?}");
    let u = uses(&g, &src, "SET IX DOWN BY N.");
    assert!(both(&u).contains("r:IX") && u.contains("r:N"), "{u:?}");
    let u = uses(&g, &src, "DISPLAY A AT LINE N COL M.");
    assert!(u.contains("r:A") && u.contains("r:N") && u.contains("r:M"), "{u:?}");
    let u = uses(&g, &src, "PERFORM VARYING M FROM N + 1 BY N UNTIL M > 5");
    assert!(both(&u).contains("r:M") && both(&u).contains("w:M") && u.contains("r:N"), "{u:?}");
    assert!(uses(&g, &src, "GOBACK RETURNING N + 1.").contains("r:N"));
    for s in ["INSPECT", "UNSTRING", "SET IX", "EVALUATE", "DISPLAY A", "PERFORM VARYING", "GOBACK"] {
        assert!(unknown(&g, &src, s).is_empty(), "{s}: {:?}", unknown(&g, &src, s));
    }
}

#[test]
fn dfl_1051_any_which_is_meant_has_no_form() {
    let src = simple(
        "01 G1. 05 X PIC X(4). 01 G2. 05 X PIC X(4). 01 H1. 05 HX PIC 9(4). 01 H2. 05 HX PIC 9(4). 01 P1 POINTER. 01 A PIC X(4). 01 OB OBJECT REFERENCE. 01 L1 PIC X(4).",
        "MOVE CORRESPONDING G1 TO G2.\nADD CORRESPONDING H1 TO H2.\nSUBTRACT CORRESPONDING H1 FROM H2.\nSET P1 TO ADDRESS OF A.\nCALL \"S\" USING A.\nINVOKE OB \"m\" USING A.\nALLOCATE L1.",
    );
    let g = analyze("MF", &src);
    for s in ["MOVE CORRESPONDING", "ADD CORRESPONDING", "SUBTRACT CORRESPONDING", "SET P1 TO ADDRESS OF A.", "CALL \"S\" USING A.", "INVOKE OB \"m\" USING A.", "ALLOCATE L1."] {
        let u = unknown(&g, &src, s);
        assert!(!u.contains(&"form".to_string()), "{s}: {u:?}");
    }
    let call = uses(&g, &src, "CALL \"S\" USING A.");
    assert!(call.iter().any(|t| t.ends_with(":A") && (t.contains('a') || t.contains('u'))), "{call:?}");
}

#[test]
fn dfl_1052_wait_returning_and_catch_may_keep_status_does_not() {
    let src = simple(
        "01 A PIC X(4). 01 N PIC 9(4). 01 TH THREAD-POINTER. 01 OB OBJECT REFERENCE.",
        "MOVE \"aaaa\" TO A.\nMOVE 9 TO N.\nWAIT FOR TH RETURNING A STATUS N ON EXCEPTION CONTINUE END-WAIT.\nDISPLAY A.\nDISPLAY N.\nSET OB TO NULL.\nTRY CONTINUE CATCH OB CONTINUE END-TRY.\nDISPLAY OB.",
    );
    let g = analyze("MF", &src);
    let a = reaches(&g, &src, "DISPLAY A.", "A");
    assert!(a.contains(&line_of(&src, "MOVE \"aaaa\" TO A.")) && a.contains(&line_of(&src, "WAIT FOR TH RETURNING")), "{a:?}");
    let n = reaches(&g, &src, "DISPLAY N.", "N");
    assert_eq!(n, BTreeSet::from([line_of(&src, "WAIT FOR TH RETURNING")]), "{n:?}");
    let ob = reaches(&g, &src, "DISPLAY OB.", "OB");
    assert!(ob.contains(&line_of(&src, "SET OB TO NULL.")) && ob.contains(&line_of(&src, "TRY CONTINUE CATCH")), "{ob:?}");
}

#[test]
fn dfl_1053_new_writes_of_the_flow_refuse_no_constant() {
    let data = "01 KN CONSTANT PIC 9 VALUE 1. 01 TH THREAD-POINTER. 01 OB OBJECT REFERENCE. 01 MX MUTEX-POINTER. 01 LI PIC X(4).";
    for stmt in ["WAIT FOR TH STATUS KN.", "TRY CONTINUE CATCH KN CONTINUE END-TRY.", "CREATE KN.", "RESET KN."] {
        let src = simple(data, stmt);
        let out = check("MF", &src, "check");
        assert!(!out.contains("cannot be given a value"), "{stmt}: {out}");
    }
    let src = simple("01 KN CONSTANT PIC X VALUE \"a\". 01 A PIC X.", "MOVE CONVERSION A TO KN.");
    let out = check("FUJITSU", &src, "check");
    assert!(!out.contains("cannot be given a value"), "{out}");
}

#[test]
fn dfl1054_receive_before_time_reads_the_timeout() {
    let src = simple("01 A PIC X(4). 01 H HANDLE OF THREAD. 01 N PIC 9(4).", "RECEIVE A FROM THREAD H BEFORE TIME N.");
    let g = analyze("ACU", &src);
    let u = uses(&g, &src, "RECEIVE A FROM THREAD H BEFORE TIME N.");
    assert!(u.contains("r:N") && u.iter().any(|t| t.ends_with(":A") && t.contains('a')) && u.iter().any(|t| t.ends_with(":H") && t.contains('a')), "{u:?}");
    assert!(unknown(&g, &src, "RECEIVE A FROM THREAD H BEFORE TIME N.").contains(&"form".to_string()), "unknown: {:?}", unknown(&g, &src, "RECEIVE A FROM THREAD H BEFORE TIME N."));
}

#[test]
fn dfl_1064_accept_cursor_is_read_and_written() {
    for spec in ["RM", "ACU"] {
        let src = simple("01 A PIC X(4). 01 N PIC 9(4). 01 M PIC 9(4).", "MOVE 1 TO M.\nACCEPT A LINE N CURSOR M.\nDISPLAY M.\nDISPLAY A LINE N CURSOR M.");
        let g = analyze(spec, &src);
        let u = uses(&g, &src, "ACCEPT A LINE N CURSOR M.");
        let b = both(&u);
        assert!(b.contains("w:A") && u.contains("r:N") && b.contains("r:M") && b.contains("w:M"), "{spec}: {u:?}");
        let r = reaches(&g, &src, "DISPLAY M.", "M");
        assert!(r.contains(&line_of(&src, "MOVE 1 TO M.")) && r.contains(&line_of(&src, "ACCEPT A LINE N CURSOR M.")), "{spec}: {r:?}");
        let u = both(&uses(&g, &src, "DISPLAY A LINE N CURSOR M."));
        assert!(u.contains("r:A") && u.contains("r:N") && u.contains("a:M"), "{spec}: {u:?}");
        assert!(unknown(&g, &src, "DISPLAY A LINE N CURSOR M.").contains(&"form".to_string()), "{spec}");
    }
}

#[test]
fn dfl_1065_json_parse_suppress_is_not_a_use() {
    for spec in ["IBM", "MF"] {
        let src = simple("01 G. 05 X PIC X(4). 01 D PIC X(99).", "MOVE \"a\" TO X OF G.\nJSON PARSE D INTO G SUPPRESS X OF G.\nDISPLAY X OF G.");
        let g = analyze(spec, &src);
        let u = uses(&g, &src, "JSON PARSE D INTO G SUPPRESS X OF G.");
        assert!(u.contains("r:D") && u.contains("w:G") && !u.iter().any(|t| t.ends_with(":X")), "{spec}: {u:?}");
        assert!(unknown(&g, &src, "JSON PARSE D INTO G SUPPRESS X OF G.").is_empty());
        let r = reaches(&g, &src, "DISPLAY X OF G.", "X");
        assert!(r.contains(&line_of(&src, "MOVE \"a\" TO X OF G.")), "{spec}: {r:?}");
    }
}

#[test]
fn dfl_1066_names_types_and_suppress_of_json_xml() {
    let src = simple(
        "01 G. 05 X PIC X(4). 05 Y PIC X(4). 01 D PIC X(99).",
        "JSON GENERATE D FROM G NAME OF X OF G IS \"x\" SUPPRESS Y OF G WHEN SPACES.\nXML GENERATE D FROM G NAME OF X OF G IS \"x\" TYPE OF Y OF G IS ATTRIBUTE SUPPRESS X OF G WHEN SPACES.\nJSON PARSE D INTO G IGNORING JSON NULL FOR X OF G.",
    );
    let g = analyze("IBM", &src);
    for s in ["JSON GENERATE D FROM G", "XML GENERATE D FROM G", "JSON PARSE D INTO G IGNORING"] {
        let u = uses(&g, &src, s);
        assert!(!u.iter().any(|t| t.ends_with(":X") || t.ends_with(":Y")), "{s}: {u:?}");
        assert!(unknown(&g, &src, s).is_empty(), "{s}");
    }
}

#[test]
fn dfl_1067_no_use_places_without_form() {
    let src = simple(
        "01 A PIC X(4). 01 B PIC X(4). 01 N PIC 9(4). 01 D1 PIC X(4).",
        "DISPLAY A UPON CRT.\nPERFORM 100.\nGO TO 200.\nGENERATE D1.\nCALL C1 \"S\" OVERFLOW CONTINUE.\nMOVE 3 TO N.\nCALL N \"S\".\nENTRY N \"E1\".\n100. EXIT.\n200. EXIT.",
    );
    let g = analyze("MF", &src);
    assert!(!uses(&g, &src, "DISPLAY A UPON CRT.").iter().any(|t| t.ends_with(":CRT")));
    assert!(!uses(&g, &src, "GENERATE D1.").iter().any(|t| t.ends_with(":D1")));
    assert!(!uses(&g, &src, "CALL N \"S\".").iter().any(|t| t.ends_with(":N")));
    assert!(!uses(&g, &src, "ENTRY N \"E1\".").iter().any(|t| t.ends_with(":N")));
    for s in ["DISPLAY A UPON CRT.", "GENERATE D1.", "CALL N \"S\".", "ENTRY N \"E1\"."] {
        let u = unknown(&g, &src, s);
        assert!(!u.contains(&"form".to_string()), "{s}: {u:?}");
    }
    let out = check("MF", &src, "check");
    assert!(out.contains("N is given a value") && out.contains("DAT001"), "{out}");
}

#[test]
fn dfl_1110_accept_from_an_item_is_read() {
    // Hitachi with a window phrase: the name behind FROM too.
    let src = simple("01 A PIC X(4). 01 B PIC X(4). 01 C PIC X(4).", "ACCEPT A FROM B FIRST FIELD IS C.");
    let g = analyze("HITACHI", &src);
    let u = uses(&g, &src, "ACCEPT A FROM B FIRST FIELD IS C.");
    assert!(u.contains("r:B") && u.contains("a:A") && u.contains("a:C"), "{u:?}");
    for spec in ["MF", "IBM", "GC", "RM", "FUJITSU", "HITACHI", "ACU"] {
        let src = simple("01 A PIC X(4). 01 B PIC X(4).", "ACCEPT A FROM B.\nDISPLAY A.");
        let g = analyze(spec, &src);
        let u = uses(&g, &src, "ACCEPT A FROM B.");
        assert!(u.contains("w:A") && u.contains("r:B"), "{spec}: {u:?}");
        let src2 = simple("01 A PIC X(4). 01 B PIC X(4).", "MOVE \"x\" TO B.\nACCEPT A FROM B.\nDISPLAY A.");
        let g2 = analyze(spec, &src2);
        assert!(reaches(&g2, &src2, "ACCEPT A FROM B.", "B").contains(&line_of(&src2, "MOVE \"x\" TO B.")), "{spec}");
        let out = check(spec, &src, "check");
        assert!(!out.contains("B is given a value"), "{spec}: {out}");
        if spec != "GC" {
            assert!(out.contains("B is used") || out.contains("DAT003"), "{spec}: {out}");
        }
        let src3 = simple("01 A PIC X(4).", "ACCEPT A FROM CONSOLE.");
        let g3 = analyze(spec, &src3);
        assert_eq!(uses(&g3, &src3, "ACCEPT A FROM CONSOLE."), BTreeSet::from(["w:A".to_string()]), "{spec}");
    }
}

#[test]
fn dfl_1111_display_upon_an_item_is_read() {
    for spec in ["MF", "IBM", "GC", "RM", "FUJITSU", "HITACHI", "ACU"] {
        let src = simple("01 A PIC X(4). 01 B PIC X(4).", "DISPLAY A UPON B.");
        let g = analyze(spec, &src);
        let u = uses(&g, &src, "DISPLAY A UPON B.");
        assert!(u.contains("r:A") && u.contains("r:B"), "{spec}: {u:?}");
        let out = check(spec, &src, "check");
        if spec != "GC" {
            assert!(out.contains("B is used") || out.contains("DAT003"), "{spec}: {out}");
        }
        let src2 = simple("01 A PIC X(4). 01 B PIC X(4).", "MOVE \"x\" TO B.\nDISPLAY A UPON B.");
        let g2 = analyze(spec, &src2);
        assert!(reaches(&g2, &src2, "DISPLAY A UPON B.", "B").contains(&line_of(&src2, "MOVE \"x\" TO B.")), "{spec}");
        let out2 = check(spec, &src2, "check");
        assert!(!out2.contains("B is used") && !out2.contains("B is never"), "{spec}: {out2}");
        let src3 = simple("01 A PIC X(4).", "DISPLAY A UPON CONSOLE.");
        let g3 = analyze(spec, &src3);
        assert_eq!(uses(&g3, &src3, "DISPLAY A UPON CONSOLE."), BTreeSet::from(["r:A".to_string()]), "{spec}");
    }
}

#[test]
fn dfl_1112_enter_of_a_file_mnemonic_has_no_use() {
    let src = simple("01 A PIC X(4). 01 B PIC X(4).", "MOVE \"w\" TO B.\nENTER C \"f\" OF B USING A.\nDISPLAY B.");
    let g = analyze("TANDEM", &src);
    let u = uses(&g, &src, "ENTER C \"f\" OF B USING A.");
    assert!(!u.iter().any(|t| t.ends_with(":B")), "{u:?}");
    assert!(unknown(&g, &src, "ENTER C \"f\" OF B USING A.").is_empty(), "{:?}", unknown(&g, &src, "ENTER C \"f\" OF B USING A."));
    let r = reaches(&g, &src, "DISPLAY B.", "B");
    assert_eq!(r, BTreeSet::from([line_of(&src, "MOVE \"w\" TO B.")]), "{r:?}");
    let out = check("TANDEM", &src, "check");
    assert!(!out.contains("B is given a value") && !out.contains("B is used, but never"), "{out}");
    let without = simple("01 A PIC X(4). 01 B PIC X(4).", "ENTER C \"f\" OF B USING A.\nDISPLAY B.");
    let out = check("TANDEM", &without, "check");
    assert!(out.contains("B is used, but never given a value"), "{out}");
}

#[test]
fn dfl_1113_open_places_are_any_and_form() {
    let cases: [(&str, &str, &str, &str); 8] = [
        ("ILE", "01 B PIC X(4). 01 F PIC X.", "SELECT F ASSIGN TO \"f\". FD F. 01 R PIC X. 01 B PIC X(4).", "START F INDICATORS ARE B."),
        ("MF", "01 TH THREAD-POINTER. 01 C PIC X(4). 01 M PIC 9(4). 01 N PIC 9(4).", "", "START TH USING C RETURNING M ON EXCEPTION N CONTINUE."),
        ("MF", "01 TH THREAD-POINTER. 01 C PIC X(4). 01 N PIC 9(4).", "", "START TH USING C ON EXCEPTION N CONTINUE."),
        ("FUJITSU", "01 OB OBJECT REFERENCE. 01 M PIC 9(4). 01 N PIC 9(4).", "", "INVOKE OB \"m\" RETURNING M ON EXCEPTION N CONTINUE."),
        ("FUJITSU", "01 OB OBJECT REFERENCE. 01 N PIC 9(4).", "", "INVOKE OB \"m\" ON EXCEPTION N CONTINUE."),
        ("HITACHI", "01 A PIC X(4). 01 B PIC X(4).", "", "ACCEPT A FROM WINDOW FIRST FIELD IS B."),
        ("HITACHI", "01 A PIC X(4). 01 B PIC X(4). 01 C PIC X(4).", "", "SET A TO B WITH C."),
        ("GC", "01 A PIC X(4). 01 N PIC 9(4).", "", "DISPLAY A WITH PIC X(5) DEPENDING ON N."),
    ];
    for (spec, data, env, stmt) in cases {
        let src = if env.is_empty() { simple(data, stmt) } else { format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n{env}\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 R PIC X.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\nMAIN.\n{stmt}\nSTOP RUN.\n") };
        let g = analyze(spec, &src);
        assert!(unknown(&g, &src, stmt).contains(&"form".to_string()), "{spec} {stmt}: {:?}", unknown(&g, &src, stmt));
    }
    let src = simple("01 A PIC X(4). 01 N PIC 9(4).", "DISPLAY A WITH PIC X(5) LOCALE SIZE IS N.");
    let g = analyze("ISO", &src);
    assert!(unknown(&g, &src, "DISPLAY A WITH PIC X(5) LOCALE SIZE IS N.").contains(&"form".to_string()));
    // check: a name with `any` counts as a value, so a read of it is not told.
    let data = "01 TH THREAD-POINTER. 01 C PIC X(4). 01 M PIC 9(4). 01 N PIC 9(4).";
    let src = simple(data, "START TH USING C RETURNING M ON EXCEPTION N CONTINUE.\nDISPLAY N.");
    let out = check("MF", &src, "check");
    assert!(!out.contains("N is used, but never") && !out.contains("N is given a value"), "{out}");
}

#[test]
fn dfl_1114_call_by_value_length_of() {
    for spec in ["MF", "IBM", "GC"] {
        let src = simple("01 A PIC X(4).", "CALL \"S\" USING BY VALUE LENGTH OF (A).");
        let g = analyze(spec, &src);
        let u = uses(&g, &src, "CALL \"S\" USING BY VALUE LENGTH OF (A).");
        assert!(u.contains("l:A"), "{spec}: {u:?}");
        let out = check(spec, &src, "check");
        assert!(!out.contains("A is used") && !out.contains("A is not given"), "{spec}: {out}");
    }
}

#[test]
fn dfl_1109_no_use_places_remove_the_any() {
    let src = simple(
        "01 A PIC X(4). 01 B PIC X(4). 01 N PIC 9(4).",
        "MOVE \"x\" TO B.\nEXHIBIT A UPON B.\nDISPLAY B.\nMOVE 3 TO N.\nGENERATE N.",
    );
    let g = analyze("MF+MS", &src);
    assert!(!uses(&g, &src, "EXHIBIT A UPON B.").iter().any(|t| t.ends_with(":B")));
    assert!(!uses(&g, &src, "GENERATE N.").iter().any(|t| t.ends_with(":N")));
    assert!(uses(&g, &src, "EXHIBIT A UPON B.").contains("r:A"));
    // check: the value which nothing reads is told, and the read without a value.
    let out = check("MF+MS", &src, "check");
    assert!(out.contains("N is given a value, but it is never used"), "{out}");
    let without = simple("01 A PIC X(4). 01 B PIC X(4).", "EXHIBIT A UPON B.\nDISPLAY B.");
    let out = check("MF+MS", &without, "check");
    assert!(out.contains("B is used, but never given a value"), "{out}");
}

#[test]
fn dfl_1080_constant_refusals_change() {
    let dynamic = "01 L CONSTANT PIC X DYNAMIC LENGTH LIMIT 20 VALUE \"a\". 01 N PIC 9(4).";
    // SET SIZE OF was a write before and stays refused; SET LENGTH OF is told of the flow alone.
    let out = check("MF", &simple(dynamic, "SET SIZE OF L TO 3."), "check");
    assert!(out.contains("cannot be given a value"), "{out}");
    let out = check("MF", &simple(dynamic, "SET LENGTH OF L TO 3."), "check");
    assert!(!out.contains("cannot be given a value"), "{out}");
    let src2 = simple("01 A PIC X(4). 01 B CONSTANT PIC X(4) VALUE \"b\".", "ACCEPT A FROM B.\nDISPLAY A.");
    let out = check("MF", &src2, "check");
    assert!(!out.contains("B cannot be given a value"), "{out}");
    let src3 = simple("01 TY TYPEDEF. 05 X PIC X(4) CONSTANT VALUE \"x\". 01 G. 05 X TY. 05 Y PIC X(4). 01 D PIC X(99).", "JSON PARSE D INTO G SUPPRESS X OF G.\nDISPLAY Y OF G.");
    let out = check("MF", &src3, "check");
    assert!(!out.contains("X cannot be given a value") && !out.contains("G cannot be given a value"), "{out}");
    let data = "01 A PIC X(4). 01 M CONSTANT PIC 9(4) VALUE 1.";
    for stmt in ["ACCEPT A LINE 1 ON EXCEPTION M CONTINUE.", "ACCEPT A LINE 1 CURSOR M."] {
        let src = simple(data, stmt);
        let out = check("MF", &src, "check");
        assert!(!out.contains("cannot be given a value"), "{stmt}: {out}");
    }
    let src4 = simple("01 A PIC X(4). 01 B CONSTANT PIC X(4) VALUE \"b\". 01 C PIC X(4).", "ENTER C \"f\" OF B USING A.");
    let out = check("TANDEM", &src4, "check");
    assert!(!out.contains("B cannot be given a value"), "{out}");
    for (spec, data, stmt) in [
        ("MF", "01 TH THREAD-POINTER. 01 A PIC X(4). 01 C PIC X(4). 01 N CONSTANT PIC 9(4) VALUE 1. 01 M PIC 9(4).", "START TH USING C RETURNING M ON EXCEPTION N CONTINUE."),
        ("FUJITSU", "01 OB OBJECT REFERENCE. 01 M PIC 9(4). 01 N CONSTANT PIC 9(4) VALUE 1.", "INVOKE OB \"m\" RETURNING M ON EXCEPTION N CONTINUE."),
    ] {
        let src = simple(data, stmt);
        let out = check(spec, &src, "check");
        assert!(!out.contains("N cannot be given a value"), "{spec} {stmt}: {out}");
    }
}

#[test]
fn rds_021_rds_023_rds_024_form_in_unknown() {
    let src = simple("01 A PIC X(4). 01 B PIC X(4). 01 C PIC X(4).", "MOVE A TO B 5 C.");
    let g = analyze("MF", &src);
    let u = uses(&g, &src, "MOVE A TO B 5 C.");
    assert!(!u.iter().any(|t| t.ends_with(":C")), "{u:?}");
    assert!(unknown(&g, &src, "MOVE A TO B 5 C.").contains(&"form".to_string()));
    let src2 = prog(
        "FD F.\n01 R PIC X(9).",
        "WRITE FILE F.\nREWRITE FILE F FROM A.",
        "SELECT F ASSIGN TO \"f\". FILE STATUS IS FS.\n01 FS PIC XX.",
    )
    .replace("PROCEDURE DIVISION.", "WORKING-STORAGE SECTION.\n01 A PIC X(9).\nPROCEDURE DIVISION.");
    let g2 = analyze("GC", &src2);
    let s = "WRITE FILE F.";
    assert!(unknown(&g2, &src2, s).contains(&"form".to_string()), "{:?}", unknown(&g2, &src2, s));
    let s = "REWRITE FILE F FROM A.";
    assert!(unknown(&g2, &src2, s).contains(&"form".to_string()));
    assert!(uses(&g2, &src2, s).contains("r:A"));
    let src3 = simple("01 L PIC X(4).", "SERVICE RELOAD L.");
    let g3 = analyze("IBM", &src3);
    let unk = unknown(&g3, &src3, "SERVICE RELOAD L.");
    assert_eq!(unk.iter().filter(|u| *u == "form").count(), 1, "{unk:?}");
}

#[test]
fn rds_027_format_is_the_same_everywhere() {
    let docs = [
        include_str!("../../../docs/ai/graph-export/README.md"),
        include_str!("../../../docs/zh/ai/graph-export/README.md"),
        include_str!("../../../docs/ja/ai/graph-export/README.md"),
        include_str!("../../../docs/ai/graph-export/units.md"),
    ];
    let n = cobaltite_graph::FORMAT;
    let named = [format!("format {n}"), format!("格式 {n}"), format!("形式 {n}"), format!("\"format\": {n}")];
    for (d, name) in docs.iter().zip(named) {
        assert!(d.contains(&name), "{name} not in the guide");
    }
    assert!(include_str!("../../../docs/ai/graph-export/README.md").starts_with(&format!("# Graph export: control flow and data flow as JSON lines (format {n})")));
}

#[test]
fn returned_places_of_the_review() {
    // JSON PARSE SUPPRESS: ON EXCEPTION is not part of SUPPRESS; a suppressed group excludes its items.
    let src = simple(
        "01 TY TYPEDEF CONSTANT. 05 TX PIC X(4). 01 G. 05 X TY. 05 Y PIC X(4). 01 D PIC X(99).",
        "JSON PARSE D INTO G SUPPRESS Y ON EXCEPTION DISPLAY X OF G END-JSON.\nDISPLAY Y OF G.",
    );
    let out = check("MF", &src, "check");
    assert!(out.contains("CONSTANT") || out.contains("cannot be given"), "SUPPRESS with ON EXCEPTION: {out}");
    let src2 = simple(
        "01 TY TYPEDEF CONSTANT. 05 TX PIC X(4). 01 G. 05 GRP TY. 05 Y PIC X(4). 01 D PIC X(99).",
        "JSON PARSE D INTO G SUPPRESS GRP.\nDISPLAY Y OF G.",
    );
    let out2 = check("MF", &src2, "check");
    assert!(!out2.contains("CONSTANT") && !out2.contains("cannot be given"), "SUPPRESS of a group: {out2}");

    // ACUCOBOL-GT WAIT: ON EXCEPTION M is open, not Write; STATUS N stays Write.
    let src = simple("01 T THREAD-POINTER. 01 N PIC 9(4). 01 M PIC 9(4).", "WAIT FOR THREAD T STATUS N ON EXCEPTION M CONTINUE END-WAIT.");
    let g = analyze("ACU", &src);
    let u = uses(&g, &src, "WAIT FOR THREAD T STATUS N ON EXCEPTION");
    assert!(u.contains("w:N") && u.contains("a:M") && !u.contains("w:M"), "{u:?}");
    assert!(unknown(&g, &src, "WAIT FOR THREAD T STATUS N ON EXCEPTION").contains(&"form".to_string()));

    // Behind a FROM form no page draws a name after ON EXCEPTION (ACUCOBOL-GT Reference Manual 8.1.3, pp. 6-67, 6-68:
    // formats 2 and 5 have a statement alone), so the name is open.
    let src = simple("01 A PIC X(4). 01 B PIC X(4). 01 M PIC 9(4).", "ACCEPT A FROM STANDARD OBJECT B ON EXCEPTION M CONTINUE END-ACCEPT.");
    let g = analyze("ACU", &src);
    let u = uses(&g, &src, "ACCEPT A FROM STANDARD OBJECT B ON EXCEPTION");
    assert!(u.contains("a:M"), "{u:?}");
    assert!(unknown(&g, &src, "ACCEPT A FROM STANDARD OBJECT B ON EXCEPTION").contains(&"form".to_string()));

    // MOVE CONVERSION: the sender is read, the receiver written.
    let src = simple("01 A PIC X(4). 01 B PIC X(4).", "MOVE CONVERSION A TO B.");
    let g = analyze("FUJITSU", &src);
    let u = uses(&g, &src, "MOVE CONVERSION A TO B.");
    assert!(u.contains("r:A") && u.contains("w:B"), "{u:?}");

    // Managed INVOKE: BY REFERENCE marks the argument, not its index A.
    let src = simple("01 OB OBJECT REFERENCE. 01 A PIC 9(4).", "INVOKE OB \"m\" USING BY REFERENCE OB::M(A).");
    let g = analyze("MF", &src);
    let u = uses(&g, &src, "INVOKE OB \"m\" USING BY REFERENCE OB::M(A).");
    // The graph keeps the Finder's update for a method argument; by_place answers Read (tests/forms.rs).
    assert!(u.contains("u:A"), "{u:?}");

    // Skipped text in a nested MOVE is form on the MOVE, not on the IF around it.
    let src = simple("01 A PIC X(4). 01 B PIC X(4). 01 C PIC X(4).", "IF A = A\nMOVE B TO C 5 D\nEND-IF.");
    let g = analyze("MF", &src);
    assert!(!unknown(&g, &src, "IF A = A").contains(&"form".to_string()), "{:?}", unknown(&g, &src, "IF A = A"));
    assert!(unknown(&g, &src, "MOVE B TO C 5 D").contains(&"form".to_string()));

    // Hitachi REPLY: no USES of B (A is open, DFL-1106); Tandem CALL OF B: no USES of B and no form.
    let src = simple("01 A PIC X(4). 01 B PIC X(4).", "REPLY A UPON B.");
    let g = analyze("HITACHI", &src);
    assert!(!uses(&g, &src, "REPLY A UPON B.").iter().any(|t| t.ends_with(":B")));
    assert!(unknown(&g, &src, "REPLY A UPON B.").contains(&"form".to_string()));
    let src = simple("01 A PIC X(4). 01 B PIC X(4).", "CALL \"S\" OF B USING A.");
    let g = analyze("TANDEM", &src);
    assert!(!uses(&g, &src, "CALL \"S\" OF B USING A.").iter().any(|t| t.ends_with(":B")));
    assert!(!unknown(&g, &src, "CALL \"S\" OF B USING A.").contains(&"form".to_string()));
    let src = simple("01 A PIC X(4). 01 N PIC 9(4).", "CALL N \"S\".\nENTRY N \"E1\".\nDISPLAY N.");
    let g = analyze("MF", &src);
    assert!(!uses(&g, &src, "CALL N \"S\".").iter().any(|t| t.ends_with(":N")));
    assert!(!uses(&g, &src, "ENTRY N \"E1\".").iter().any(|t| t.ends_with(":N")));
    let out = check("MF", &src, "check");
    assert!(out.contains("N is used") || out.contains("DAT003"), "{out}");

    // START and INVOKE without a write phrase before ON EXCEPTION: N CONSTANT is not refused.
    for (spec, data, stmt) in [
        ("MF", "01 TH THREAD-POINTER. 01 C PIC X(4). 01 N CONSTANT PIC 9(4) VALUE 1.", "START TH USING C ON EXCEPTION N CONTINUE."),
        ("FUJITSU", "01 OB OBJECT REFERENCE. 01 N CONSTANT PIC 9(4) VALUE 1.", "INVOKE OB \"m\" ON EXCEPTION N CONTINUE."),
    ] {
        let src = simple(data, stmt);
        let out = check(spec, &src, "check");
        assert!(!out.contains("N cannot be given a value"), "{spec} {stmt}: {out}");
    }
}

/// Whether `check` says that `item` is used and never given a value (DAT003).
fn unset(out: &str, item: &str) -> bool {
    out.lines().any(|l| l.contains(&format!(" {item} is used, but never given a value")) && l.contains("DAT003"))
}

fn has_form(g: &Graph, source: &str, needle: &str) -> bool {
    unknown(g, source, needle).contains(&"form".to_string())
}

fn uses_of(g: &Graph, source: &str, needle: &str, expected: &[&str]) {
    assert_eq!(uses(g, source, needle), expected.iter().map(|s| s.to_string()).collect(), "{needle}");
}

#[test]
fn dfl_1101_receive_phrases_of_acucobol_in_any_order() {
    let data = "01 A PIC X(4). 01 S PIC XX. 01 M PIC 9(4). 01 N PIC 9(4). 01 H HANDLE OF THREAD. 01 H2 HANDLE OF THREAD.";
    let one = "RECEIVE A FROM THREAD H BEFORE TIME N STATUS IN S SIZE IN M THREAD IN H2.";
    let two = "RECEIVE A FROM LAST THREAD THREAD IN H2 STATUS IN S SIZE IN M BEFORE TIME N.";
    for (stmt, named) in [(one, &["A", "H", "S", "M", "H2"][..]), (two, &["A", "S", "M", "H2"][..])] {
        let src = simple(data, &format!("{stmt}\nDISPLAY S M."));
        let g = analyze("ACU", &src);
        let u = uses(&g, &src, stmt);
        assert!(u.contains("r:N"), "{stmt}: {u:?}");
        for n in named {
            assert!(u.contains(&format!("a:{n}")), "{stmt} {n}: {u:?}");
        }
        assert!(has_form(&g, &src, stmt), "{stmt}");
        let out = check("ACU", &src, "check");
        assert!(unset(&out, "N"), "{out}");
        assert!(["S", "M", "H2"].iter().all(|n| !unset(&out, n)), "{out}");
    }
}

#[test]
fn dfl_1102_wait_phrases_of_acucobol_in_any_order() {
    let data = "01 S PIC XX. 01 M PIC 9(4). 01 N PIC 9(4). 01 H2 HANDLE OF THREAD.";
    for (stmt, open, unsets) in [
        ("WAIT FOR LAST THREAD STATUS IN S BEFORE TIME N.", &["N"][..], true),
        ("WAIT FOR LAST THREAD BEFORE TIME N STATUS IN S.", &["N"][..], true),
        ("WAIT FOR ANY THREAD THREAD IN H2 STATUS IN S SIZE IN M.", &["H2", "M"][..], false),
        ("WAIT FOR LAST THREAD STATUS IN S.", &[][..], true),
    ] {
        let src = simple(data, &format!("{stmt}\nDISPLAY S M."));
        let g = analyze("ACU", &src);
        let u = uses(&g, &src, stmt);
        assert!(u.contains("w:S"), "{stmt}: {u:?}");
        for n in open {
            assert!(u.contains(&format!("a:{n}")), "{stmt} {n}: {u:?}");
        }
        assert_eq!(has_form(&g, &src, stmt), !open.is_empty(), "{stmt}");
        let out = check("ACU", &src, "check");
        assert!(["S", "N", "H2"].iter().all(|n| !unset(&out, n)), "{stmt}: {out}");
        assert_eq!(unset(&out, "M"), unsets, "{stmt}: {out}");
    }
}

#[test]
fn dfl_1103_enter_using_an_item_and_an_expression() {
    for spec in ["TANDEM", "TANDEM-GC"] {
        let data = "01 A PIC X(4). 01 N PIC 9(4). 01 M PIC 9(4). 01 O PIC 9(4). 01 Q PIC 9(4). 01 KB CONSTANT PIC 9 VALUE 1. 01 G. 05 X PIC X(4). 01 TT. 05 T PIC X(4) OCCURS 5.";
        for (stmt, expected, unsets) in [
            ("ENTER C \"f\" USING A.", &["a:A"][..], &[][..]),
            ("ENTER C \"f\" USING T(N) A(1:M) X OF G.", &["a:A", "a:T", "a:X", "r:M", "r:N"][..], &["M", "N"][..]),
            ("ENTER C \"f\" USING N + 1 (M) - O GIVING Q.", &["r:M", "r:N", "r:O", "w:Q"][..], &["M", "N", "O"][..]),
            ("ENTER C \"f\" USING KB.", &["a:KB"][..], &[][..]),
        ] {
            let src = simple(data, &format!("{stmt}\nDISPLAY A."));
            let g = analyze(spec, &src);
            uses_of(&g, &src, stmt, expected);
            assert!(!has_form(&g, &src, stmt), "{spec} {stmt}");
            let out = check(spec, &src, "check");
            assert!(unsets.iter().all(|n| unset(&out, n)), "{spec} {stmt}: {out}");
            assert!(["A", "T", "X", "KB"].iter().filter(|n| expected.contains(&format!("a:{n}").as_str())).all(|n| !unset(&out, n) || *n == "A" && unsets.contains(n)), "{spec} {stmt}: {out}");
        }
    }
}

#[test]
fn dfl_1104_a_word_of_an_earlier_phrase_or_target() {
    let src = simple("01 A PIC X(4).", "CALL PROGRAM \"S\" USING ADDRESS OF A.");
    let g = analyze("RM", &src);
    assert!(uses(&g, &src, "CALL PROGRAM").contains("a:A"), "{:?}", uses(&g, &src, "CALL PROGRAM"));

    let data = "01 LB PIC X BASED. 01 P1 POINTER.";
    for stmt in ["FREE ADDRESS OF LB P1.", "FREE P1 ADDRESS OF LB."] {
        let src = simple(data, stmt);
        let g = analyze("MF", &src);
        uses_of(&g, &src, stmt, &["a:LB", "u:P1"]);
    }
    let src = simple("01 DL PIC X DYNAMIC LENGTH. 01 N PIC 9(4).", "SET SIZE OF DL N TO 3.\nSET SIZE OF DL N UP BY 3.");
    let g = analyze("MF:VC-12.0", &src);
    uses_of(&g, &src, "SET SIZE OF DL N TO 3.", &["u:DL", "w:N"]);
    uses_of(&g, &src, "SET SIZE OF DL N UP BY 3.", &["u:DL", "u:N"]);
    let src = simple("01 N PIC 9(4). 01 M PIC 9(4).", "SET N TO 1 M UP BY 2.");
    let g = analyze("RM", &src);
    uses_of(&g, &src, "SET N TO 1 M UP BY 2.", &["u:M", "w:N"]);
}

#[test]
fn dfl_1105_named_of_invoke_is_read_as_an_item() {
    let data = "01 OB OBJECT REFERENCE. 01 A PIC X(4). 01 B PIC X(4).";
    for (stmt, expected) in [
        ("INVOKE OB \"m\" USING BY CONTENT A NAMED B.", &["r:A", "r:B", "r:OB"][..]),
        ("INVOKE OB \"m\" USING BY VALUE 5 NAMED B.", &["r:B", "r:OB"][..]),
        ("INVOKE OB \"m\" USING A NAMED B.", &["r:OB", "u:A", "u:B"][..]),
    ] {
        let src = simple(data, stmt);
        let g = analyze("HITACHI", &src);
        uses_of(&g, &src, stmt, expected);
        assert!(!has_form(&g, &src, stmt), "{stmt}");
        let out = check("HITACHI", &src, "check");
        assert!(out.contains("NAMED is not defined"), "{out}");
    }
}

#[test]
fn dfl_1106_reply_of_hitachi_is_open() {
    let data = "01 A PIC X(4). 01 B PIC X(4).";
    for stmt in ["REPLY A UPON WINDOW.", "REPLY A UPON B."] {
        let src = simple(data, stmt);
        let g = analyze("HITACHI", &src);
        uses_of(&g, &src, stmt, &["a:A"]);
        assert!(has_form(&g, &src, stmt), "{stmt}");
        let out = check("HITACHI", &src, "check");
        assert!(!unset(&out, "A"), "{out}");
    }
}

#[test]
fn dfl_1107_a_function_argument_of_enter_is_read() {
    for spec in ["TANDEM", "TANDEM-GC"] {
        for (stmt, expected, unsets) in [
            ("ENTER C \"f\" USING FUNCTION UPPER-CASE(A) B.", &["a:B", "r:A"][..], true),
            ("ENTER C \"f\" USING FUNCTION LENGTH(A) B.", &["a:B", "l:A"][..], false),
        ] {
            let src = simple("01 A PIC X(4). 01 B PIC X(4).", stmt);
            let g = analyze(spec, &src);
            uses_of(&g, &src, stmt, expected);
            assert!(!has_form(&g, &src, stmt), "{spec} {stmt}");
            let out = check(spec, &src, "check");
            assert_eq!(unset(&out, "A"), unsets, "{spec} {stmt}: {out}");
        }
    }
}

#[test]
fn dfl_1108_arguments_of_a_section_of_perform() {
    let data = "01 A PIC X(4). 01 B PIC X(4). 01 N PIC 9(4).";
    for (stmt, expected, unsets) in [("PERFORM Q-S (FUNCTION UPPER-CASE(A) B).", &["a:B", "r:A"][..], "A"), ("PERFORM Q-S (A N + 1).", &["a:A", "r:N"][..], "N")] {
        let src = simple(data, &format!("{stmt}\nQ-S SECTION.\nQ-T.\nEXIT."));
        let g = analyze("MF", &src);
        uses_of(&g, &src, stmt, expected);
        assert!(!has_form(&g, &src, stmt), "{stmt}");
        let out = check("MF", &src, "check");
        assert!(unset(&out, unsets), "{stmt}: {out}");
    }
}

#[test]
fn dfl_1115_length_of_a_name_in_set_to_is_used() {
    let src = simple("01 A PIC X(4) VALUE \"a\". 01 N PIC 9(4).", "SET N TO LENGTH OF A.\nDISPLAY N.");
    for spec in ["MF", "IBM"] {
        let g = analyze(spec, &src);
        let u = uses(&g, &src, "SET N TO LENGTH OF A.");
        assert!(u.contains("l:A"), "{spec}: {u:?}");
        assert!(unknown(&g, &src, "SET N TO LENGTH OF A.").is_empty(), "{spec}");
        let out = check(spec, &src, "lint");
        assert!(!out.contains("DAT010"), "{spec}: {out}");
    }
    // The name was not looked up before, so each way refused the program as with an item which is not defined. SET of an
    // index-name as well.
    let data = "01 A PIC X(7) VALUE \"a\". 01 TG. 05 TT PIC X(3) OCCURS 5 INDEXED BY IX. 01 N PIC 9(4).";
    let src = simple(data, "SET N TO LENGTH OF A.\nDISPLAY N.\nSET IX TO LENGTH OF TT(1).\nSET N TO IX.\nDISPLAY N.").replace("PROGRAM-ID. T.", "PROGRAM-ID. M.");
    for dialect in ["MF", "IBM", "GC"] {
        for (way, out) in three_ways(dialect, &src) {
            assert!(out.0 == Some(0) && out.1 == "0007\n0003\n", "{dialect} {way}: {out:?}");
        }
    }
}

#[test]
fn dfl_1116_implicit_writes_of_sort_refuse_no_constant() {
    let sort = |files: &str, data: &str, ws: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n{files}\nDATA DIVISION.\nFILE SECTION.\n{data}\nWORKING-STORAGE SECTION.\n{ws}\nPROCEDURE DIVISION.\nMAIN.\n    OPEN OUTPUT U.\n    CLOSE U.\n    SORT S ASCENDING KEY SR USING U GIVING V.\n    DISPLAY \"done\".\n    STOP RUN.\n"
        )
    };
    let lengths = sort(
        "SELECT S ASSIGN TO \"s\". SELECT U ASSIGN TO \"u\". SELECT V ASSIGN TO \"v\".",
        "SD S.\n01 SR1. 05 SR PIC X(4).\nFD U RECORD VARYING FROM 1 TO 4 DEPENDING ON L.\n01 RU PIC X(4).\nFD V.\n01 RV PIC X(4).",
        "01 L CONSTANT PIC 9(4) VALUE 4.",
    );
    let keys = sort(
        "SELECT S ASSIGN TO \"s\". SELECT U ASSIGN TO \"u\". SELECT V ASSIGN TO \"v\" ORGANIZATION RELATIVE ACCESS SEQUENTIAL RELATIVE KEY RK.",
        "SD S.\n01 SR1. 05 SR PIC X(4).\nFD U.\n01 RU PIC X(4).\nFD V.\n01 RV PIC X(4).",
        "01 RK CONSTANT PIC 9(4) VALUE 1.",
    );
    let accept = simple("01 A PIC X(4). 01 M CONSTANT PIC 9(4) VALUE 1.", "ACCEPT A LINE 1 ON EXCEPTION M CONTINUE.");
    // MERGE writes the same length.
    let merge = lengths.replace("SORT S ASCENDING KEY SR USING U GIVING V.", "MERGE S ASCENDING KEY SR USING U U2 GIVING V.")
        .replace("SELECT V ASSIGN", "SELECT U2 ASSIGN TO \"u2\". SELECT V ASSIGN")
        .replace("FD V.", "FD U2.\n01 RU2 PIC X(4).\nFD V.")
        .replace("    CLOSE U.\n", "    CLOSE U.\n    OPEN OUTPUT U2.\n    CLOSE U2.\n");
    // The sorts and the merge run to their end.
    for src in [&lengths, &keys, &merge] {
        let out = check_status("MF", src, "run");
        assert!(out.0 == Some(0) && out.1.contains("done"), "{:?}\n{src}", out);
    }
    for src in [&lengths, &keys, &merge, &accept] {
        for command in ["check", "run"] {
            let out = check("MF", src, command);
            assert!(!out.contains("cannot be given a value"), "{command}: {out}\n{src}");
        }
    }
}

#[test]
fn dfl_1117_opened_places_tell_no_read_without_a_value() {
    let data = "01 A PIC X(4) VALUE \"a\". 01 M PIC 9(4).";
    let file = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT F2 ASSIGN TO \"f2\" ORGANIZATION INDEXED RECORD KEY K2.\nDATA DIVISION.\nFILE SECTION.\nFD F2.\n01 R2. 05 K2 PIC X(4).\nWORKING-STORAGE SECTION.\n01 M PIC 9(4).\nPROCEDURE DIVISION.\nMAIN.\nSTART F2 KEY = K2 ROLLING LINES M THRU M UP M LINES.\nSTOP RUN.\n";
    let cases = [
        ("MF", "DISPLAY A AT 0101 WITH TIME-OUT M."),
        ("MF", "ACCEPT A FROM ENVIRONMENT \"X\" ON EXCEPTION M CONTINUE."),
        ("RM", "DISPLAY A LINE 1 CURSOR M."),
        ("HITACHI", "DISPLAY A UPON WINDOW FIRST FIELD IS M."),
        ("ILE", "START F2 KEY = K2 ROLLING LINES M THRU M UP M LINES."),
    ];
    for (spec, stmt) in cases {
        let src = if spec == "ILE" { file.to_string() } else { simple(data, stmt) };
        // The statement is read, and its place is open.
        let g = analyze(spec, &src);
        assert!(unknown(&g, &src, stmt).contains(&"form".to_string()), "{spec} {stmt}: {:?}", unknown(&g, &src, stmt));
        let out = check(spec, &src, "check");
        assert!(!out.contains("M is used, but never given a value"), "{spec} {stmt}: {out}");
    }
    // From the screen the name is written: it is told as a value which nothing reads.
    let src = simple(data, "ACCEPT A LINE 1 ON EXCEPTION M CONTINUE.");
    let out = check("RM", &src, "check");
    assert!(!out.contains("M is used, but never given a value"), "{out}");
    assert!(out.contains("M is given a value, but it is never used"), "{out}");
}
