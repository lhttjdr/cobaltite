//! The graph: which program copies which book (design/graph-inclusions.md, design/cases/graph-inclusions.tsv). COPY (HRLHLHCOMP02), EXEC SQL
//! INCLUDE (Pro*COBOL Programmer's Guide 26, p. 54; HRDBRHESQL0J; Db2 12 SQL Reference, SC27-8859-02, p. 2140), -INC (HRLHLHCOMP0H,
//! HRCDRHCDIR8W), ++INCLUDE (HRLHLHCOMP0I, HRCDRHCDIR93) and BASIS (HRLHLHCOMP0C) put the text of a file in the place of the statement.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{json, Value};

const WS: &str = "       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n";
const PD: &str = "       PROCEDURE DIVISION.\n";
const STOP: &str = "           STOP RUN.\n";

fn head(name: &str) -> String {
    format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. {name}.\n")
}

fn end(name: &str) -> String {
    format!("       END PROGRAM {name}.\n")
}

fn item(name: &str) -> String {
    format!("       01 {name} PIC X(4).\n")
}

fn copy(name: &str) -> String {
    format!("           COPY {name}.\n")
}

fn include(name: &str) -> String {
    format!("           EXEC SQL INCLUDE {name} END-EXEC.\n")
}

/// A program with this text in its WORKING-STORAGE SECTION.
fn data(name: &str, text: &str) -> String {
    [&head(name), WS, text, PD, STOP].concat()
}

/// A program with this text in its PROCEDURE DIVISION.
fn procedure(name: &str, text: &str) -> String {
    [&head(name), WS, &item("W"), PD, text, STOP].concat()
}

const ORACLE: &str = "dialect = \"mf\"\nsql = \"oracle\"\n";
const OPENESQL: &str = "dialect = \"mf\"\nsql = \"openesql\"\n";
const DB2: &str = "dialect = \"ibm\"\nsql = \"db2\"\n";
const LIBRARIES: &str = "dialect = \"mf\"\ndirectives = [\"LIBRARIAN\\\"2\\\"\", \"PANVALET\\\"2\\\"\"]\n";

/// A project in a folder of its own. The layers are beside it, as a folder which appears in it can change where a book is looked for.
struct Project {
    around: PathBuf,
    root: PathBuf,
}

impl Project {
    /// With the books that most rows copy.
    fn new(test: &str, source: &str) -> Project {
        Project::with(test, source, "")
    }

    fn with(test: &str, source: &str, copybooks: &str) -> Project {
        let around = std::env::temp_dir().join(format!("cobaltite-inclusions-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&around);
        let p = Project { root: around.join("project"), around };
        p.write("cobaltite.toml", &format!("[project]\nname = \"p\"\nsources = [\"src\"]\n[source]\nformat = \"fixed\"\n{source}[copybooks]\npaths = [\"copy\"]\n{copybooks}"));
        for (name, text) in [("CV", item("CV1")), ("HV", item("HV1")), ("EMPTY", String::new()), ("COMM", "      * a comment\n".into()), ("PAR", "           DISPLAY 'P'.\n".into())] {
            p.book(name, &text);
        }
        p
    }

    fn write(&self, path: &str, text: &str) {
        let path = self.root.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    fn book(&self, name: &str, text: &str) {
        self.write(&format!("copy/{name}.cpy"), text);
    }

    fn source(&self, name: &str, text: &str) {
        self.write(&format!("src/{name}.cbl"), text);
    }

    fn analyze(&self, out: &str, options: &[&str]) -> Layer {
        let folder = self.around.join(out);
        let run = Command::new(env!("CARGO_BIN_EXE_cobaltite"))
            .env_remove("ORACLE_HOME")
            .args(["analyze", "--compress", "none", "--project"])
            .arg(&self.root)
            .arg("-o")
            .arg(&folder)
            .args(options)
            .output()
            .unwrap();
        let layer = Layer { manifest: serde_json::from_str(&std::fs::read_to_string(folder.join("manifest.json")).unwrap_or_else(|e| panic!("{e}: {}", String::from_utf8_lossy(&run.stderr)))).unwrap(), folder };
        layer.compare_ids();
        // The search of this test goes by columns: not the sources of other tests, which are of several formats, nor one whose format changes.
        if layer.manifest["layer"] == "base" && !["src/s0.cbl", "src/MIXED.cbl"].iter().any(|f| self.root.join(f).exists()) {
            self.each_statement_is_told(&layer);
        }
        layer
    }

    /// GRI-047: each statement which [`written`] finds in a source has an edge or an entry in `unplaced_copies` at its place, and there is no other
    /// one of that source.
    fn each_statement_is_told(&self, layer: &Layer) -> usize {
        let config = std::fs::read_to_string(self.root.join("cobaltite.toml")).unwrap();
        let mut told: BTreeMap<String, BTreeSet<(String, u64, u64)>> = BTreeMap::new();
        let mut tell = |unit: &str, form: &Value, at: &Value| {
            if at["file"] == unit {
                told.entry(unit.to_string()).or_default().insert((form.as_str().unwrap().to_string(), at["line"].as_u64().unwrap(), at["column"].as_u64().unwrap()));
            }
        };
        for e in layer.graph().iter().filter(|e| e["label"] == "COPIES") {
            tell(e["properties"]["unit"].as_str().unwrap(), &e["properties"]["form"], &e["properties"]);
        }
        for (unit, entry) in layer.manifest["units"].as_object().unwrap() {
            entry["unplaced_copies"].as_array().into_iter().flatten().for_each(|c| tell(unit, &c["form"], &c["position"]));
        }
        let mut found = 0;
        for unit in layer.manifest["units"].as_object().unwrap().keys() {
            let text = std::fs::read_to_string(self.root.join(unit)).unwrap();
            let told = told.remove(unit).unwrap_or_default();
            let statements = written(&text, &config, true);
            let lost: Vec<_> = statements.difference(&told).collect();
            assert!(lost.is_empty(), "{unit} has these statements which are told nowhere: {lost:?}\n{text}");
            // REPLACE can write a COPY, whose place is in its operand.
            let more: Vec<_> = told.difference(&written(&text, &config, false)).cloned().collect();
            assert!(more.is_empty(), "{unit} has no such statements: {more:?}\n{text}");
            found += statements.len();
        }
        found
    }

    /// The layer above that of the folder `base`.
    fn upper(&self, out: &str, base: &str, options: &[&str]) -> Layer {
        let base = self.around.join(base).join("manifest.json");
        self.analyze(out, &[&["--base", base.to_str().unwrap()], options].concat())
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.around);
    }
}

struct Layer {
    folder: PathBuf,
    manifest: Value,
}

impl Layer {
    fn lines(&self, file: &str) -> Vec<Value> {
        let text = std::fs::read_to_string(self.folder.join(file)).unwrap();
        text.lines().map(|l| serde_json::from_str(l).unwrap()).collect()
    }

    /// The edges and vertices of a whole graph, or those which an upper layer writes.
    fn graph(&self) -> Vec<Value> {
        self.lines(if self.manifest["layer"] == "base" { "graph.ndjson" } else { "upsert.jsonl" })
    }

    /// No two edges have one id: the index of ArcadeDB on it is unique.
    fn compare_ids(&self) {
        let mut seen = std::collections::HashSet::new();
        for e in self.graph().iter().filter(|e| e["type"] == "relationship") {
            assert!(seen.insert(e["properties"]["id"].to_string()), "two edges with one id: {e}");
        }
    }

    /// The `COPIES` edges of a unit in the order of its text: program, form, place and book, then `outside`, `copy`, and `#` where the id has the
    /// place, with the statements before it where the id has those too.
    fn edges(&self, unit: &str) -> Vec<String> {
        let unit = format!("src/{unit}.cbl");
        let mut out: Vec<(Vec<(String, u64, u64)>, String)> = Vec::new();
        for e in self.graph().iter().filter(|e| e["label"] == "COPIES" && e["properties"]["unit"] == *unit) {
            let p = &e["properties"];
            let (program, book) = (id(&e["start"]["id"], "program:"), id(&e["end"]["id"], "copybook:"));
            let own = format!("{}:{}:{}", p["file"].as_str().unwrap(), p["line"], p["column"]);
            let copy: Vec<&str> = p["copy"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
            let in_id = p["id"].as_str().unwrap().strip_prefix(&format!("program:{program} COPIES")).unwrap().strip_suffix(&format!(" copybook:{book}")).unwrap();
            let shown = match in_id.trim_matches(['[', ']']) {
                "" => String::new(),
                place if place == own => " #".to_string(),
                chain => format!(" #{}", chain.strip_suffix(&format!(">{own}")).unwrap_or_else(|| panic!("{e}"))),
            };
            let outside = if p["outside"] == true { " outside" } else { "" };
            assert!(p["outside"] == true || p.get("outside").is_none(), "{e}");
            let short = |s: &str| s.replace(&format!("{unit}:"), "");
            let copied = if copy.is_empty() { String::new() } else { format!(" copy={}", short(&copy.join(">"))) };
            // Where programs of two sources have one name, that of the source is in the id.
            let program = program.replace(&format!("@{unit}"), "");
            let line = format!("{program} {} {} {book}{outside}{copied}{}", p["form"].as_str().unwrap(), short(&own), short(&shown));
            out.push((copy.iter().copied().chain([own.as_str()]).map(step).collect(), line));
        }
        out.sort();
        out.into_iter().map(|(_, line)| line).collect()
    }

    /// The `unplaced_copies` of a unit: form, place and book, and the program where it has one.
    fn unplaced(&self, unit: &str) -> Vec<String> {
        let entry = &self.manifest["units"][format!("src/{unit}.cbl")];
        assert!(entry.is_object(), "{unit}");
        assert_ne!(entry.get("unplaced_copies"), Some(&json!([])), "an empty list is left out");
        let list = entry["unplaced_copies"].as_array().cloned().unwrap_or_default();
        list.iter()
            .map(|c| {
                let program = c["program"].as_str().map(|p| format!(" {p}")).unwrap_or_default();
                let at = &c["position"];
                assert!(at["copy"].is_array(), "{c}");
                let file = at["file"].as_str().unwrap();
                let file = if file == format!("src/{unit}.cbl") { String::new() } else { format!("{file}:") };
                format!("{} {file}{}:{} {}{program}", c["form"].as_str().unwrap(), at["line"], at["column"], id(&c["book"], "copybook:"))
            })
            .collect()
    }

    fn books(&self) -> BTreeMap<String, Value> {
        let all = self.graph();
        all.iter().filter(|v| v["labels"] == json!(["Copybook"])).map(|v| (id(&v["id"], "copybook:"), v["properties"].clone())).collect()
    }
}

/// The statements which stand in the text of a source, by a search of this test in its lines: form, line and column. `config` is its
/// `cobaltite.toml`; with `without_pseudo_text` what is between `==` is no statement.
fn written(text: &str, config: &str, without_pseudo_text: bool) -> BTreeSet<(String, u64, u64)> {
    let is_free = config.contains("\"free\"");
    let is_read = !config.contains("expand = false");
    let ignores_libraries = is_read && config.contains("LIBRARIAN\\\"1");
    let mut out = BTreeSet::new();
    // Each word with its place; literals are blanked, comments left out.
    let mut words: Vec<(String, u64, u64)> = Vec::new();
    let mut in_pseudo = false;
    for (n, line) in text.lines().enumerate() {
        let line_number = n as u64 + 1;
        let mut chars: Vec<char> = line.chars().collect();
        let begins = |at: usize, word: &str| line.get(at..).is_some_and(|l| l.to_uppercase().starts_with(word));
        if !is_free {
            let in_comment = chars.get(6) == Some(&'*') && config.contains("PANVALET\\\"2");
            if begins(0, "-INC ") || begins(7, "++INCLUDE ") && (chars[6] == ' ' || in_comment) {
                let (form, column) = if begins(0, "-") { ("-INC", 1) } else { ("++INCLUDE", 8) };
                out.extend((!ignores_libraries).then(|| (form.to_string(), line_number, column)));
                continue;
            }
            if matches!(chars.get(6), Some('*' | '/')) {
                continue;
            }
            chars.truncate(72);
            chars.iter_mut().take(7).for_each(|c| *c = ' ');
        }
        let mut quote = None;
        for i in 0..chars.len() {
            let c = chars[i];
            match quote {
                Some(q) if c == q => quote = None,
                Some(_) => chars[i] = 'x',
                None if c == '"' || c == '\'' => quote = Some(c),
                None if c == '*' && chars.get(i + 1) == Some(&'>') => {
                    chars.truncate(i);
                    break;
                }
                None => {}
            }
        }
        for i in 0..chars.len() {
            if without_pseudo_text && chars[i] == '=' && chars.get(i + 1) == Some(&'=') {
                in_pseudo = !in_pseudo;
                (chars[i], chars[i + 1]) = ('~', '~');
            } else if in_pseudo && chars[i] != '~' {
                chars[i] = 'y';
            } else if !without_pseudo_text && chars[i] == '=' {
                chars[i] = ' ';
            }
        }
        let mut at = 0;
        while at < chars.len() {
            let end = (at..chars.len()).find(|&k| chars[k].is_whitespace()).unwrap_or(chars.len());
            if end > at {
                words.push((chars[at..end].iter().collect::<String>().to_uppercase(), line_number, at as u64 + 1));
            }
            at = end + 1;
        }
    }
    let word = |i: usize| words.get(i).map_or("", |w| w.0.as_str());
    let is_name = |i: usize| word(i).starts_with(|c: char| c.is_alphanumeric() || c == '"' || c == '\'');
    let mut in_block = false;
    for (i, (text, line, column)) in words.iter().enumerate() {
        let is_exec = text == "EXEC" || text == "EXECUTE";
        if is_exec && word(i + 1) == "SQL" && word(i + 2) == "INCLUDE" && is_name(i + 3) {
            out.insert(("INCLUDE".to_string(), *line, *column));
            in_block = false;
        } else if is_exec {
            in_block = ["SQL", "CICS", "DLI"].contains(&word(i + 1));
        } else if text.starts_with("END-EXEC") {
            in_block = false;
        } else if text == "COPY" && is_name(i + 1) {
            let is_statement = word(i + 1).ends_with('.') || word(i + 2) == "OF";
            // By the page of the dialect (HRLHLHCOMP02 for Micro Focus and OSVS).
            let has_text = ["mf", "ibm", "ile", "gc", "tandem", "iso:1985", "fujitsu", "rm"].iter().any(|d| config.contains(&format!("\"{d}\""))) && !["OSVS", "DOSVS", "\"ACU\"", "\"ISO:2002\""].iter().any(|d| config.contains(d));
            let is_comment = i > 0 && word(i - 1) == "AUTHOR." && has_text;
            if (!in_block || is_statement) && !is_comment {
                out.insert(("COPY".to_string(), *line, *column));
            }
        }
    }
    out
}

fn id(v: &Value, prefix: &str) -> String {
    v.as_str().unwrap().strip_prefix(prefix).unwrap_or_else(|| panic!("{v}")).to_string()
}

fn step(text: &str) -> (String, u64, u64) {
    let mut parts = text.rsplitn(3, ':');
    let (column, line) = (parts.next().unwrap().parse().unwrap(), parts.next().unwrap().parse().unwrap());
    (parts.next().unwrap().to_string(), line, column)
}

/// What differs is told for all rows of a test at once.
#[derive(Default)]
struct Rows(Vec<String>);

impl Rows {
    fn same(&mut self, row: &str, got: Vec<String>, expected: &[&str]) {
        if got != expected {
            self.0.push(format!("{row}\n  got\n    {}\n  expected\n    {}", got.join("\n    "), expected.join("\n    ")));
        }
    }

    fn done(self) {
        assert!(self.0.is_empty(), "{}", self.0.join("\n"));
    }
}

/// GRI-001 to 006: the four forms are told alike, each with its form, its book and its place.
#[test]
fn forms_of_copy_and_include() {
    let mut rows = Rows::default();
    let p = Project::new("forms", ORACLE);
    p.source("ONE", &data("ONE", &[include("CV"), include("HV")].concat()));
    p.source("COP", &data("COP", &copy("CV")));
    p.source("BOTH", &data("BOTH", &[copy("CV"), include("CV")].concat()));
    p.source("LIN", &procedure("LIN", "           IF W = SPACE EXEC SQL INCLUDE PAR END-EXEC\n           END-IF.\n"));
    p.source("SQLC", &data("SQLC", &[include("SQLCA"), include("ORACA")].concat()));
    p.source("SQLCC", &data("SQLCC", &copy("SQLCA")));
    let g = p.analyze("out", &[]);
    rows.same("GRI-001", g.edges("ONE"), &["ONE INCLUDE 5:12 copy/CV.cpy", "ONE INCLUDE 6:12 copy/HV.cpy"]);
    rows.same("GRI-002", g.edges("COP"), &["COP COPY 5:12 copy/CV.cpy"]);
    rows.same("GRI-003", g.edges("BOTH"), &["BOTH COPY 5:12 copy/CV.cpy #", "BOTH INCLUDE 6:12 copy/CV.cpy #"]);
    rows.same("GRI-004", g.edges("LIN"), &["LIN INCLUDE 7:25 copy/PAR.cpy"]);
    rows.same("GRI-005 Pro*COBOL", g.edges("SQLC"), &["SQLC INCLUDE 5:12 <builtin>/oracle/SQLCA.cpy", "SQLC INCLUDE 6:12 <builtin>/oracle/ORACA.cpy"]);
    rows.same("GRI-005 COPY", g.edges("SQLCC"), &["SQLCC COPY 5:12 <builtin>/oracle/SQLCA.cpy"]);
    // From EXEC to the period behind END-EXEC, and from COPY to its period.
    let ends = |unit: &str| -> Vec<Value> {
        let edges = g.graph().into_iter().filter(|e| e["label"] == "COPIES" && e["properties"]["unit"] == format!("src/{unit}.cbl"));
        edges.map(|e| json!([e["properties"]["end_line"], e["properties"]["end_column"]])).collect()
    };
    assert_eq!((ends("ONE"), ends("COP")), (vec![json!([5, 40]), json!([6, 40])], vec![json!([5, 19])]));
    let books = g.books();
    assert_eq!(books["copy/CV.cpy"], json!({"path": "copy/CV.cpy", "found": true, "unit": "shared"}));
    assert_eq!(books["<builtin>/oracle/SQLCA.cpy"], json!({"path": "<builtin>/oracle/SQLCA.cpy", "found": true, "builtin": true, "unit": "shared"}));
    assert_eq!(books["<builtin>/oracle/ORACA.cpy"]["builtin"], true);

    let p = Project::new("forms-db2", DB2);
    p.source("SQLD", &data("SQLD", &[include("SQLCA"), include("SQLDA")].concat()));
    let g = p.analyze("out", &[]);
    rows.same("GRI-005 Db2", g.edges("SQLD"), &["SQLD INCLUDE 5:12 <builtin>/db2/SQLCA.cpy", "SQLD INCLUDE 6:12 <builtin>/db2/SQLDA.cpy"]);
    assert!(g.books().values().all(|b| b["builtin"] == true), "{:?}", g.books());

    for (i, source) in [OPENESQL, "dialect = \"mf\"\n", "dialect = \"gc\"\n"].into_iter().enumerate() {
        let p = Project::new(&format!("forms-{i}"), source);
        p.source("ONE", &data("ONE", &[include("CV"), include("HV")].concat()));
        rows.same(&format!("GRI-006 {source}"), p.analyze("out", &[]).edges("ONE"), &["ONE INCLUDE 5:12 copy/CV.cpy", "ONE INCLUDE 6:12 copy/HV.cpy"]);
    }
    rows.done();
}

/// GRI-010 to 014: each edge has an id of its own, with the statements which copied it in only where the place does not tell two apart.
#[test]
fn ids_of_books_in_books() {
    let mut rows = Rows::default();
    let p = Project::new("nested", ORACLE);
    p.book("NESI", &[copy("CV"), include("HV")].concat());
    p.source("NES2", &data("NES2", &[copy("CV"), include("NESI"), include("NESI")].concat()));
    p.source("TWICE", &data("TWICE", &[copy("CV"), copy("NESI")].concat()));
    let g = p.analyze("out", &[]);
    // The places of the two COPY CV differ, so no id has the statement which copied NESI in.
    rows.same("GRI-014", g.edges("TWICE"), &["TWICE COPY 5:12 copy/CV.cpy #", "TWICE COPY 6:12 copy/NESI.cpy", "TWICE COPY copy/NESI.cpy:1:12 copy/CV.cpy copy=6:12 #", "TWICE INCLUDE copy/NESI.cpy:2:12 copy/HV.cpy copy=6:12"]);
    rows.same(
        "GRI-010",
        g.edges("NES2"),
        &[
            "NES2 COPY 5:12 copy/CV.cpy #",
            "NES2 INCLUDE 6:12 copy/NESI.cpy #",
            "NES2 COPY copy/NESI.cpy:1:12 copy/CV.cpy copy=6:12 #6:12",
            "NES2 INCLUDE copy/NESI.cpy:2:12 copy/HV.cpy copy=6:12 #6:12",
            "NES2 INCLUDE 7:12 copy/NESI.cpy #",
            "NES2 COPY copy/NESI.cpy:1:12 copy/CV.cpy copy=7:12 #7:12",
            "NES2 INCLUDE copy/NESI.cpy:2:12 copy/HV.cpy copy=7:12 #7:12",
        ],
    );
    let p = Project::new("nested-db2", DB2);
    p.book("NEST", &[copy("CV"), include("HV")].concat());
    p.source("NES3", &data("NES3", &[copy("NEST"), copy("NEST")].concat()));
    p.source("NES1", &data("NES1", &copy("NEST")));
    let g = p.analyze("out", &[]);
    rows.same(
        "GRI-011 Db2",
        g.edges("NES3"),
        &[
            "NES3 COPY 5:12 copy/NEST.cpy #",
            "NES3 COPY copy/NEST.cpy:1:12 copy/CV.cpy copy=5:12 #5:12",
            "NES3 INCLUDE copy/NEST.cpy:2:12 copy/HV.cpy copy=5:12 #5:12",
            "NES3 COPY 6:12 copy/NEST.cpy #",
            "NES3 COPY copy/NEST.cpy:1:12 copy/CV.cpy copy=6:12 #6:12",
            "NES3 INCLUDE copy/NEST.cpy:2:12 copy/HV.cpy copy=6:12 #6:12",
        ],
    );
    rows.same("GRI-012", g.edges("NES1"), &["NES1 COPY 5:12 copy/NEST.cpy", "NES1 COPY copy/NEST.cpy:1:12 copy/CV.cpy copy=5:12", "NES1 INCLUDE copy/NEST.cpy:2:12 copy/HV.cpy copy=5:12"]);
    let p = Project::new("nested-inc", LIBRARIES);
    p.book("NEL", &["-INC CV\n", &copy("HV")].concat());
    p.source("NESL", &data("NESL", "-INC NEL\n-INC NEL\n"));
    rows.same(
        "GRI-011 -INC",
        p.analyze("out", &[]).edges("NESL"),
        &[
            "NESL -INC 5:1 copy/NEL.cpy #",
            "NESL -INC copy/NEL.cpy:1:1 copy/CV.cpy copy=5:1 #5:1",
            "NESL COPY copy/NEL.cpy:2:12 copy/HV.cpy copy=5:1 #5:1",
            "NESL -INC 6:1 copy/NEL.cpy #",
            "NESL -INC copy/NEL.cpy:1:1 copy/CV.cpy copy=6:1 #6:1",
            "NESL COPY copy/NEL.cpy:2:12 copy/HV.cpy copy=6:1 #6:1",
        ],
    );
    // A COPY which REPLACE writes is not done. It stands once in the source, so it has one edge for a program.
    let p = Project::new("nested-replace", ORACLE);
    p.source("REPC", &["       REPLACE ==BRING== BY ==COPY CV.==.\n", &data("REPC", "           BRING\n           BRING\n")].concat());
    rows.same("GRI-013", p.analyze("out", &[]).edges("REPC"), &["REPC COPY 1:31 ?CV"]);
    rows.done();
}

/// Programs and lines of the edges of a source, once with INCLUDE and once with COPY for each `@NAME@`.
fn both_ways(rows: &mut Rows, p: &Project, row: &str, name: &str, text: &str, expected: &[&str]) {
    let written = |by: &dyn Fn(&str) -> String| text.split('@').enumerate().map(|(i, part)| if i % 2 == 1 { by(part) } else { part.to_string() }).collect::<String>();
    p.source(&format!("{name}I"), &written(&include));
    p.source(&format!("{name}C"), &written(&copy));
    let g = p.analyze("out", &[]);
    for (way, form) in [("I", "INCLUDE"), ("C", "COPY")] {
        // The books of COPY … REPLACING have INCLUDEs in both.
        let edges = g.edges(&format!("{name}{way}")).into_iter().map(|e| if form == "COPY" { e.replacen(" INCLUDE ", " COPY ", 1) } else { e.replacen(" COPY ", " INCLUDE ", 1) });
        let shown: Vec<String> = edges.map(|e| e.trim_end_matches(" #").replacen(&format!(" {form} "), " ", 1)).collect();
        rows.same(&format!("{row} {name}{way}"), shown, expected);
    }
    std::fs::remove_dir_all(p.root.join("src")).unwrap();
}

/// GRI-020 to 026: the program of an INCLUDE, which has no node in the tree, is that which the same file with COPY has.
#[test]
fn programs_as_with_copy() {
    let mut rows = Rows::default();
    let p = Project::new("programs", ORACLE);
    let whole = |name: &str| procedure(name, "");
    for m in ["EMPTY", "COMM"] {
        let at = |lines: &[&str]| lines.iter().map(|l| l.replace('*', &format!("copy/{m}.cpy"))).collect::<Vec<_>>();
        let mut row = |row: &str, name: &str, text: String, expected: &[&str]| {
            let expected = at(expected);
            both_ways(&mut rows, &p, row, name, &text.replace("@X@", &format!("@{m}@")), &expected.iter().map(String::as_str).collect::<Vec<_>>());
        };
        row("GRI-020", "BTW", [whole("PA"), end("PA"), "@X@".into(), whole("PB"), end("PB")].concat(), &["PB 9:12 * outside"]);
        row("GRI-020", "BTN", [whole("PA"), "@X@".into(), whole("PB")].concat(), &["PA 8:12 *"]);
        row("GRI-020", "DIV", [&head("PA"), "@X@", WS, &item("W"), "@X@", PD, "@X@", STOP, "@X@", &end("PA")].concat(), &["PA 3:12 *", "PA 7:12 *", "PA 9:12 *", "PA 11:12 *"]);
        let inner = [&head("PI"), WS, "@X@", &item("W"), PD, STOP, "@X@", &end("PI")].concat();
        row("GRI-021", "NES", [&head("PO"), WS, "@X@", PD, STOP, "@X@", &inner, "@X@", &end("PO")].concat(), &["PO 5:12 *", "PO 8:12 *", "PO/PI 13:12 *", "PO/PI 17:12 *", "PO 19:12 *"]);
    }
    // A book which ends one program and begins another, with INCLUDEs behind that header.
    p.book("MANY", &[WS, &item("M1"), PD, STOP, &end("PA"), &head("PB"), &include("EMPTY"), WS, &include("HV")].concat());
    let many = |phrase: &str, last: &str| [&head("PA"), "       COPY MANY", phrase, ".\n", &item("W"), PD, STOP, &end(last)].concat();
    let within = |program: &str| [format!("{program} copy/MANY.cpy:9:12 copy/EMPTY.cpy copy=3:8"), format!("{program} copy/MANY.cpy:12:12 copy/HV.cpy copy=3:8")];
    for (name, text, program) in [("CMANY", many(" REPLACING ==M1== BY ==MX==", "PB"), "PB"), ("CMANYL", many("\n          REPLACING ==PB== BY ==PC==", "PC"), "PC")] {
        let [first, second] = within(program);
        both_ways(&mut rows, &p, "GRI-022", name, &text, &["PA 3:8 copy/MANY.cpy", &first, &second]);
    }
    p.book("WHOLEE", &[&head("PW"), &include("EMPTY"), WS, &item("W1"), PD, STOP, &end("PW")].concat());
    let first = ["       COPY WHOLEE REPLACING ==PW== BY ==PQ==.\n", &whole("PB")].concat();
    both_ways(&mut rows, &p, "GRI-022", "CREPW", &first, &["PQ 1:8 copy/WHOLEE.cpy outside", "PQ copy/WHOLEE.cpy:3:12 copy/EMPTY.cpy copy=1:8"]);
    both_ways(&mut rows, &p, "GRI-023", "WHOL", &["@WHOLEE@", &whole("PB")].concat(), &["PW 1:12 copy/WHOLEE.cpy outside", "PW copy/WHOLEE.cpy:3:12 copy/EMPTY.cpy copy=1:12"]);
    p.book("DEEP", &[include("EMPTY").as_str(), &item("D1"), &include("CV")].concat());
    let two = [&head("PA"), WS, "@DEEP@", PD, STOP, &end("PA"), &head("PB"), WS, "@DEEP@", PD, STOP, &end("PB")].concat();
    let deep = ["PA 5:12 copy/DEEP.cpy", "PA copy/DEEP.cpy:1:12 copy/EMPTY.cpy copy=5:12", "PA copy/DEEP.cpy:3:12 copy/CV.cpy copy=5:12", "PB 13:12 copy/DEEP.cpy", "PB copy/DEEP.cpy:1:12 copy/EMPTY.cpy copy=13:12", "PB copy/DEEP.cpy:3:12 copy/CV.cpy copy=13:12"];
    both_ways(&mut rows, &p, "GRI-023", "DEEPS", &two, &deep);
    let class = "       IDENTIFICATION DIVISION.\n       CLASS-ID. CC.\n@EMPTY@       OBJECT.\n       PROCEDURE DIVISION.\n       METHOD-ID. MM.\n";
    let class = [class, WS, "@CV@", PD, "@PAR@           EXIT METHOD.\n       END METHOD MM.\n@EMPTY@       END OBJECT.\n       END CLASS CC.\n"].concat();
    both_ways(&mut rows, &p, "GRI-024", "CLS", &class, &["CC 3:12 copy/EMPTY.cpy", "CC/OBJECT/MM() 9:12 copy/CV.cpy", "CC/OBJECT/MM() 11:12 copy/PAR.cpy", "CC/OBJECT 14:12 copy/EMPTY.cpy"]);
    p.book("DROP", "       01 DROPME PIC X.\n");
    let dropped = ["       REPLACE ==01 DROPME PIC X.== BY ====.\n", &data("PA", "@DROP@"), &end("PA"), &data("PB", "@DROP@"), &end("PB")].concat();
    both_ways(&mut rows, &p, "GRI-025", "REPL", &dropped, &["PA 6:12 copy/DROP.cpy", "PB 14:12 copy/DROP.cpy"]);
    let twice = [data("PA", "@CV@@CV@").as_str(), &end("PA"), &data("PB", "@CV@"), &end("PB")].concat();
    both_ways(&mut rows, &p, "GRI-026", "SAM", &twice, &["PA 5:12 copy/CV.cpy", "PA 6:12 copy/CV.cpy", "PB 14:12 copy/CV.cpy"]);
    // Before the first program, between two and behind the last one; there also as the last characters of the file.
    let outside = ["@EMPTY@", &whole("PA"), &end("PA"), "@EMPTY@", &whole("PB"), &end("PB"), "@EMPTY@"].concat();
    let expected = ["PA 1:12 copy/EMPTY.cpy outside", "PB 10:12 copy/EMPTY.cpy outside", "PB 19:12 copy/EMPTY.cpy outside"];
    both_ways(&mut rows, &p, "GRI-050", "OUT", &outside, &expected);
    rows.done();
}

/// GRI-027: the last characters of the file, without the end of the line, with and without END PROGRAM: there is no token behind the INCLUDE.
#[test]
fn an_include_at_the_end_of_the_file() {
    let mut rows = Rows::default();
    let p = Project::new("last", ORACLE);
    for (name, ending) in [("LASTE", end("PA")), ("LASTN", String::new())] {
        for (way, by) in [("I", include("EMPTY")), ("C", copy("EMPTY"))] {
            p.source(&format!("{name}{way}"), [procedure("PA", ""), ending.clone(), by].concat().trim_end());
        }
    }
    let g = p.analyze("out", &[]);
    rows.same("GRI-027 behind END PROGRAM", g.edges("LASTEI"), &["PA INCLUDE 9:12 copy/EMPTY.cpy outside"]);
    rows.same("GRI-027 behind END PROGRAM, COPY", g.edges("LASTEC"), &["PA COPY 9:12 copy/EMPTY.cpy outside"]);
    rows.same("GRI-027 without END PROGRAM", g.edges("LASTNI"), &["PA INCLUDE 8:12 copy/EMPTY.cpy outside"]);
    rows.same("GRI-027 without END PROGRAM, COPY", g.edges("LASTNC"), &["PA COPY 8:12 copy/EMPTY.cpy outside"]);
    rows.done();
}

/// GRI-052: a book which is missing outside every program. The parser makes a program of the statement, as it stays in the text.
#[test]
fn missing_books_outside_every_program() {
    let mut rows = Rows::default();
    // One which is found and one which is missing, by COPY and by INCLUDE.
    let four = [copy("EMPTY"), copy("NOPE"), include("NOPF"), include("EMPTY")].concat();
    let between = [&procedure("PA", ""), &end("PA"), &four, &procedure("PB", ""), &end("PB")].map(String::as_str).concat();
    let behind = [&procedure("PA", ""), &end("PA"), &four].map(String::as_str).concat();
    for (test, copybooks) in [("outside-missing", ""), ("outside-written", "expand = false\n")] {
        let p = Project::with(test, ORACLE, copybooks);
        p.source("BTW", &between);
        p.source("BEH", &behind);
        p.source("ONE", &[procedure("PA", ""), end("PA"), copy("NOPE"), procedure("PB", ""), end("PB")].concat());
        p.source("FIRST", &[copy("NOPE"), procedure("PA", ""), end("PA")].concat());
        // Before the heading of a program in another one: it stands in the outer one.
        let inner = data("PI", &copy("NOPF"));
        let function = "FUNCTION-ID. FU.\n       DATA DIVISION.\n       LINKAGE SECTION.\n       01 R PIC 9.\n       PROCEDURE DIVISION RETURNING R.\n           MOVE 1 TO R.\n           GOBACK.\n       END FUNCTION FU.\n";
        let class = "CLASS-ID. CC.\n       OBJECT.\n       PROCEDURE DIVISION.\n       METHOD-ID. MM.\n       PROCEDURE DIVISION.\n           EXIT METHOD.\n       END METHOD MM.\n       END OBJECT.\n       END CLASS CC.\n";
        for (unit, before) in [("PROG", [procedure("PA", ""), end("PA")].concat()), ("NONE", String::new())] {
            for (kind, text) in [("F", function), ("C", class)] {
                for (state, book) in [("M", "NOPE"), ("E", "EMPTY")] {
                    p.source(&format!("{unit}{kind}{state}"), &[&before, copy(book).as_str(), "       IDENTIFICATION DIVISION.\n       ", text].concat());
                }
            }
        }
        p.source("NEST", &[procedure("PO", ""), copy("NOPE"), inner, end("PI"), end("PO")].concat());
        p.source("ALONE", &copy("NOPE"));
        // A program without a heading is one, as it has a statement of its own.
        p.source("OWN", &[procedure("PA", ""), end("PA"), copy("NOPE"), PD.to_string(), STOP.to_string()].concat());
        let g = p.analyze("out", &[]);
        let empty = if copybooks.is_empty() { "copy/EMPTY.cpy" } else { "?EMPTY" };
        let expected = |program: &str| [format!("{program} COPY 9:12 {empty} outside #"), format!("{program} COPY 10:12 ?NOPE outside"), format!("{program} INCLUDE 11:12 ?NOPF outside"), format!("{program} INCLUDE 12:12 {empty} outside #")];
        // The parser puts PB in the program which it makes of the statements before it.
        for (unit, program) in [("BTW", "PROGRAM/PB"), ("BEH", "PA")] {
            let expected = expected(program);
            rows.same(&format!("GRI-052 {test} {unit}"), g.edges(unit), &expected.iter().map(String::as_str).collect::<Vec<_>>());
            rows.same(&format!("GRI-052 {test} {unit} unplaced"), g.unplaced(unit), &[]);
        }
        rows.same(&format!("GRI-052 {test} ONE"), g.edges("ONE"), &["PB COPY 9:12 ?NOPE outside"]);
        rows.same(&format!("GRI-052 {test} FIRST"), g.edges("FIRST"), &["PA COPY 1:12 ?NOPE outside"]);
        for unit in ["PROG", "NONE"] {
            let line = if unit == "PROG" { 9 } else { 1 };
            for (kind, id) in [("F", "FU"), ("C", "CC")] {
                for (state, book) in [("M", "?NOPE"), ("E", empty)] {
                    rows.same(&format!("GRI-054 {test} {unit}{kind}{state}"), g.edges(&format!("{unit}{kind}{state}")), &[&format!("{id} COPY {line}:12 {book} outside")]);
                }
            }
        }
        rows.same(&format!("GRI-053 {test}"), g.edges("NEST"), &["PO COPY 8:12 ?NOPE", "PO/PI COPY 13:12 ?NOPF"]);
        rows.same(&format!("GRI-052 {test} ALONE"), g.edges("ALONE"), &["ALONE COPY 1:12 ?NOPE outside"]);
        rows.same(&format!("GRI-052 {test} OWN"), g.edges("OWN"), &["PROGRAM COPY 9:12 ?NOPE"]);
    }
    rows.done();
}

/// GRI-055: without preprocessing the statements behind an error are found by their words.
#[test]
fn unplaced_as_written() {
    let mut rows = Rows::default();
    let p = Project::with("unplaced-written", &format!("{ORACLE}directives = [\"LIBRARIAN\\\"2\\\"\", \"PANVALET\\\"2\\\"\"]\n"), "expand = false\n");
    let last = [
        copy("PAR").as_str(),
        &include("NOPF"),
        "           EXEC SQL DELETE FROM COPY WHERE A = 1\n           COPY NOPA OF LIBX.\n           END-EXEC.\n",
        "-INC CV the rest\n       ++INCLUDE HV\n      *++INCLUDE CV\n",
        "      * COPY NOPB.\n           DISPLAY 'COPY NOPC.'.\n",
        "           COPY NOPD REPLACING ==A== BY ==COPY NOPE==.\n",
        &include("SQLCA"),
        "       END PROGRAM ZZ ZZ (.\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. RC.\n       AUTHOR. COPY NOPG.\n",
        WS,
        &copy("CV"),
    ]
    .concat();
    p.source("BRK", &[procedure("RA", "").as_str(), &end("RA"), &head("RB"), WS, &copy("CV"), &include("HV"), BROKEN, &last].concat());
    p.source("NOTREE", &[include("EMPTY"), copy("CV"), procedure("NOTREE", "")].concat());
    let g = p.analyze("out", &[]);
    rows.same("GRI-055", g.edges("BRK"), &["RB COPY 13:12 ?CV", "RB INCLUDE 14:12 ?HV"]);
    rows.same(
        "GRI-055 unplaced",
        g.unplaced("BRK"),
        &[
            "COPY 17:12 ?PAR",
            "INCLUDE 18:12 ?NOPF",
            "COPY 20:12 ?LIBX/NOPA",
            "-INC 22:1 ?CV",
            "++INCLUDE 23:8 ?HV",
            "++INCLUDE 24:8 ?CV",
            "COPY 27:12 ?NOPD",
            "INCLUDE 28:12 ?SQLCA",
            "COPY 35:12 ?CV",
        ],
    );
    let all = [g.edges("NOTREE"), g.unplaced("NOTREE")].concat();
    rows.same("GRI-056", all, &["INCLUDE 1:12 ?EMPTY", "COPY 2:12 ?CV"]);
    rows.done();
}

/// GRI-057: an INCLUDE behind a block without its END-EXEC is none of its words, in the tree and behind an error.
#[test]
fn an_include_behind_a_block_without_end_exec() {
    let mut rows = Rows::default();
    let text = ["           EXEC SQL DELETE FROM T.\n", &include("NOPB"), &copy("NOPA"), &include("NOPC")].concat();
    for (test, copybooks) in [("no-end-exec", ""), ("no-end-exec-written", "expand = false\n")] {
        let p = Project::with(test, ORACLE, copybooks);
        p.source("E1", &procedure("E1", &text));
        p.source("E2", &[&head("E2"), WS, BROKEN, &text].concat());
        // A REPLACE in the block would be one of its words.
        let replace = ["           EXEC SQL DELETE FROM T.\n", &include("NOPB"), "           REPLACE ==A== BY ==B==.\n"].concat();
        p.source("E3", &procedure("E3", &replace));
        p.source("E4", &[&head("E4"), WS, BROKEN, &replace].concat());
        let g = p.analyze("out", &[]);
        rows.same(&format!("GRI-057 {test}"), g.edges("E1"), &["E1 INCLUDE 8:12 ?NOPB", "E1 COPY 9:12 ?NOPA", "E1 INCLUDE 10:12 ?NOPC"]);
        rows.same(&format!("GRI-057 {test} behind an error"), g.unplaced("E2"), &["INCLUDE 8:12 ?NOPB", "COPY 9:12 ?NOPA", "INCLUDE 10:12 ?NOPC"]);
        if !copybooks.is_empty() {
            for unit in ["E1", "E2"] {
                assert_eq!(told(&g, unit, &["EXEC SQL INCLUDE NOPB END-EXEC in line 8 and 2 more statements"]).len(), 1, "{unit}");
            }
            for unit in ["E3", "E4"] {
                assert_eq!(told(&g, unit, &["EXEC SQL INCLUDE NOPB END-EXEC in line 8 and 1 more statement of COPY, REPLACE"]).len(), 1, "{unit}: {}", g.manifest["units"][format!("src/{unit}.cbl")]["warnings"]);
            }
        }
    }
    rows.done();
}

/// GRI-047: no statement of the programs of `tests/graph/cases` is lost, with and without preprocessing. Each project of this file is asked the
/// same by [`Project::analyze`].
#[test]
fn each_statement_of_the_case_tables_is_told() {
    let cases = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/graph/cases");
    fn copied(from: &Path, to: &Path) {
        std::fs::create_dir_all(to).unwrap();
        for e in std::fs::read_dir(from).unwrap().map(|e| e.unwrap()) {
            match e.path().is_dir() {
                true => copied(&e.path(), &to.join(e.file_name())),
                false => _ = std::fs::copy(e.path(), to.join(e.file_name())).unwrap(),
            }
        }
    }
    let mut found = [0, 0];
    for folder in std::fs::read_dir(&cases).unwrap().map(|e| e.unwrap()).filter(|e| e.path().is_dir()) {
        for (n, copybooks) in ["", "\n[copybooks]\nexpand = false\n"].into_iter().enumerate() {
            let p = Project::new(&format!("tables-{n}-{}", folder.file_name().to_string_lossy()), ORACLE);
            std::fs::remove_dir_all(&p.root).unwrap();
            copied(&folder.path(), &p.root);
            let config = std::fs::read_to_string(p.root.join("cobaltite.toml")).unwrap();
            assert!(!config.contains("[copybooks]"), "{config}");
            p.write("cobaltite.toml", &(config + copybooks));
            let g = p.analyze("out", &[]);
            found[n] += p.each_statement_is_told(&g);
        }
    }
    assert!(found[0] > 100 && found[0] == found[1], "{found:?}");
}

/// GRI-049: a source whose format changes in its text (HRLHLHINTR01U008): the search of the program goes by its words, not by columns.
#[test]
fn a_source_which_changes_its_format() {
    let mut rows = Rows::default();
    let text = "      $SET SOURCEFORMAT\"FREE\"\nidentification division.\nprogram-id. MIXED.\ndata division.\nworking-storage section.\ncopy NOPE.\n$SET SOURCEFORMAT\"FIXED\"\n000100     EXEC SQL INCLUDE NOPF END-EXEC.                              COPY NOPG.\n      * COPY NOPG.\n";
    for (test, copybooks) in [("mixed", ""), ("mixed-written", "expand = false\n")] {
        let p = Project::with(test, ORACLE, copybooks);
        p.source("MIXED", &[text, PD, STOP].concat());
        let g = p.analyze("out", &[]);
        rows.same(&format!("GRI-049 {test}"), g.edges("MIXED"), &["MIXED COPY 6:1 ?NOPE", "MIXED INCLUDE 8:12 ?NOPF"]);
        rows.same(&format!("GRI-049 {test} unplaced"), g.unplaced("MIXED"), &[]);
    }
    rows.done();
}

/// The programs of GRI-035 and 036: statements where the grammar has no place for them.
fn without_a_place(p: &Project) {
    let block = |name: &str, begin: &str, copies: &str| p.source(name, &procedure(name, &format!("           {begin}\n{copies}           END-EXEC.\n")));
    block("B1", "EXEC SQL DELETE FROM T", &copy("NOPE"));
    block("B2", "EXEC CICS SEND TEXT FROM(W)", &copy("NOPE"));
    block("B6", "EXEC SQL DELETE FROM T", &[copy("NOPE"), copy("NOPF OF LIBX")].concat());
    let in_data = |name: &str, text: &str| p.source(name, &data(name, &[&item("W"), text].concat()));
    in_data("B3", "           88 X COPY NOPE.\n");
    in_data("B9", "       01 B PIC COPY NOPF.\n");
    in_data("BA", "           88 X COPY NOPE.\n           88 Y COPY NOPF REPLACING ==A== BY ==COPY NOPG==.\n");
    in_data("BD", "       01 N PIC X(4) VALUE COPY NOPE..\n");
    in_data("BC", "           88 X EXEC SQL INCLUDE NOPE END-EXEC.\n");
}

const WITHOUT_A_PLACE: [(&str, &str, &[&str]); 8] = [
    ("GRI-035", "B1", &["B1 COPY 8:12 ?NOPE"]),
    ("GRI-035", "B2", &["B2 COPY 8:12 ?NOPE"]),
    ("GRI-035", "B6", &["B6 COPY 8:12 ?NOPE", "B6 COPY 9:12 ?LIBX/NOPF"]),
    ("GRI-036", "B3", &["B3 COPY 6:17 ?NOPE"]),
    ("GRI-036", "B9", &["B9 COPY 6:17 ?NOPF"]),
    ("GRI-036", "BA", &["BA COPY 6:17 ?NOPE", "BA COPY 7:17 ?NOPF"]),
    ("GRI-036", "BD", &["BD COPY 6:28 ?NOPE"]),
    ("GRI-036", "BC", &["BC INCLUDE 6:17 ?NOPE"]),
];

/// The place of each warning of a unit which begins with one of these.
fn told(g: &Layer, unit: &str, begins: &[&str]) -> Vec<String> {
    let all = g.manifest["units"][format!("src/{unit}.cbl")]["warnings"].as_array().cloned().unwrap_or_default();
    all.iter().filter(|w| begins.iter().any(|b| w["text"].as_str().unwrap().starts_with(b))).map(|w| format!("{}:{}:{}", w["position"]["file"].as_str().unwrap(), w["position"]["line"], w["position"]["column"])).collect()
}

/// GRI-030 to 039: a statement which was not done has an edge to the name which is missing, wherever it stands.
#[test]
fn books_which_are_missing() {
    let mut rows = Rows::default();
    let p = Project::new("missing", ORACLE);
    let text = [&head("MISS"), WS, &copy("NOPE"), &include("NOPE"), &include("'no.pe'"), "       01 G.\n", &include("NOPE"), "           02 H PIC X.\n       LINKAGE SECTION.\n", &include("NOPE"), &item("L"), PD, &include("NOPE"), STOP].concat();
    p.source("MISS", &text);
    p.source("ENTRY", &[&head("ENTRY"), &include("NOPE"), WS, &item("W"), PD, STOP].concat());
    without_a_place(&p);
    p.book("INNER", &[&item("Z"), "           88 ZZ COPY NOPE.\n"].concat());
    p.source("BB", &data("BB", &copy("INNER")));
    let files = "       ENVIRONMENT DIVISION.\n       INPUT-OUTPUT SECTION.\n       FILE-CONTROL.\n           COPY NOPE.\n           SELECT F ASSIGN TO 'F'.\n       DATA DIVISION.\n       FILE SECTION.\n           COPY NOPF.\n       FD F.\n           COPY NOPG.\n       01 R PIC X.\n";
    p.source("B4", &[&head("B4"), files, PD, STOP].concat());
    p.source("B5", &[&head("B5"), "       ENVIRONMENT DIVISION.\n       CONFIGURATION SECTION.\n       SPECIAL-NAMES.\n           COPY NOPE.\n", WS, &item("W"), PD, STOP].concat());
    p.source("B8", &[&head("B8"), WS, "       01 A PIC X(4) COPY NOPE.\n", PD, "           DISPLAY COPY NOPG.\n", STOP].concat());
    let words = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. B7.\n       AUTHOR. COPY NOPE.\n";
    let none = "       01 MY-COPY PIC X(10) VALUE 'COPY X'.\n      * COPY NOPE.\n";
    let sql = "           MOVE 'COPY NOPE.' TO MY-COPY.\n           EXEC SQL DELETE FROM COPY WHERE A = 1 END-EXEC.\n";
    p.source("B7", &[words, WS, none, PD, sql, STOP].concat());
    let g = p.analyze("out", &[]);
    rows.same("GRI-030, 031", g.edges("MISS"), &["MISS COPY 5:12 ?NOPE #", "MISS INCLUDE 6:12 ?NOPE #", "MISS INCLUDE 7:12 ?NO.PE", "MISS INCLUDE 9:12 ?NOPE #", "MISS INCLUDE 12:12 ?NOPE #", "MISS INCLUDE 15:12 ?NOPE #"]);
    assert_eq!(g.books()["?NOPE"], json!({"name": "NOPE", "found": false, "unit": "shared"}));
    assert_eq!(g.books()["?LIBX/NOPF"], json!({"name": "NOPF", "library": "LIBX", "found": false, "unit": "shared"}));
    rows.same("GRI-033", g.edges("ENTRY"), &["ENTRY INCLUDE 3:12 ?NOPE"]);
    for (row, unit, expected) in WITHOUT_A_PLACE {
        rows.same(&format!("{row} {unit}"), g.edges(unit), expected);
        assert_eq!(told(&g, unit, &["Missing copybook NOP", "Missing SQL include file NOPE"]).len(), expected.len(), "{unit}");
    }
    rows.same("GRI-037", g.edges("BB"), &["BB COPY 5:12 copy/INNER.cpy", "BB COPY copy/INNER.cpy:2:18 ?NOPE copy=5:12"]);
    rows.same("GRI-039 files", g.edges("B4"), &["B4 COPY 6:12 ?NOPE", "B4 COPY 10:12 ?NOPF", "B4 COPY 12:12 ?NOPG"]);
    rows.same("GRI-039 SPECIAL-NAMES", g.edges("B5"), &["B5 COPY 6:12 ?NOPE"]);
    rows.same("GRI-039 entry and DISPLAY", g.edges("B8"), &["B8 COPY 5:22 ?NOPE", "B8 COPY 7:20 ?NOPG"]);
    rows.same("GRI-039 words", g.edges("B7"), &[]);

    for (i, source) in [OPENESQL, DB2].into_iter().enumerate() {
        let p = Project::new(&format!("missing-{i}"), source);
        without_a_place(&p);
        p.source("B7", &[words, WS, none, PD, sql, STOP].concat());
        let g = p.analyze("out", &[]);
        for (row, unit, expected) in WITHOUT_A_PLACE {
            rows.same(&format!("{row} {unit} {source}"), g.edges(unit), expected);
        }
        rows.same(&format!("GRI-039 {source}"), g.edges("B7"), &[]);
    }

    // The comment-entry by the page of each dialect: text, or a COPY which is missing or was not read.
    let system = |d: &str| format!("dialect = \"mf\"\ndirectives = [\"{d}\"]\n");
    // Those whose storage rules are not known here take the rules of IBM.
    let named = |d: &str| match d {
        "ile" | "tandem" | "acu" | "iso:2002" => format!("dialect = \"ibm\"\nsyntax = \"{}\"\n", d.to_uppercase()),
        _ => format!("dialect = \"{d}\"\n"),
    };
    let text = ["mf", "ibm", "ile", "gc", "tandem", "iso:1985", "fujitsu", "rm"].map(|d| (named(d), false));
    let done = [system("OSVS"), system("DOSVS"), named("acu"), named("iso:2002"), named("hitachi")].map(|d| (d, true));
    for (i, (source, is_done)) in text.into_iter().chain(done).enumerate() {
        for (way, copybooks, message) in [("read", "", "Missing copybook NOPE"), ("written", "expand = false\n", "COPY NOPE. in line 3 was not read")] {
            let p = Project::with(&format!("entry-{way}-{i}"), &source, copybooks);
            p.source("B7", &[words, WS, none, PD, STOP].concat());
            let g = p.analyze("out", &[]);
            let edges: &[&str] = if is_done { &["B7 COPY 3:16 ?NOPE"] } else { &[] };
            rows.same(&format!("GRI-058 {way} {source}"), g.edges("B7"), edges);
            assert_eq!(told(&g, "B7", &[message]).len(), edges.len(), "{way} {source}");
        }
    }

    let p = Project::with("missing-as-written", ORACLE, "expand = false\n");
    let six = [include("CV"), copy("CV"), include("SQLCA"), copy("SQLCA"), include("SQLDA")].concat();
    p.source("X1", &data("X1", &six));
    p.source("ENTRY", &[&head("ENTRY"), &include("NOPE"), WS, &item("W"), PD, STOP].concat());
    without_a_place(&p);
    let replace = "       REPLACE ==A== BY ==B==.\n";
    let file = "       ENVIRONMENT DIVISION.\n       INPUT-OUTPUT SECTION.\n       FILE-CONTROL.\n           SELECT F ASSIGN TO 'F'.\n       DATA DIVISION.\n       FILE SECTION.\n";
    p.source("REPF", &[&head("REPF"), file, replace, "       FD F.\n       01 R PIC X.\n           88 Y REPLACE ==C== BY ==D==.\n           88 X COPY NOPE.\n", PD, STOP].concat());
    let g = p.analyze("out", &[]);
    // GRI-046: the one warning counts a REPLACE before an FD and in text which is not understood too.
    let warnings = g.manifest["units"]["src/REPF.cbl"]["warnings"].to_string();
    assert!(warnings.contains("REPLACE ==A== BY ==B==. in line 9 and 2 more statements of COPY, REPLACE or EXEC SQL INCLUDE were not read"), "{warnings}");
    rows.same("GRI-032", g.edges("X1"), &["X1 INCLUDE 5:12 ?CV #", "X1 COPY 6:12 ?CV #", "X1 INCLUDE 7:12 ?SQLCA #", "X1 COPY 8:12 ?SQLCA #", "X1 INCLUDE 9:12 ?SQLDA"]);
    // The items of SQLCA and SQLDA are known without an INCLUDE of them, so the warning counts the two of CV and the COPY.
    let warnings = g.manifest["units"]["src/X1.cbl"]["warnings"].to_string();
    assert!(warnings.contains("EXEC SQL INCLUDE CV END-EXEC in line 5 and 2 more statements of COPY, REPLACE or EXEC SQL INCLUDE were not read"), "{warnings}");
    rows.same("GRI-033 as written", g.edges("ENTRY"), &["ENTRY INCLUDE 3:12 ?NOPE"]);
    for (_, unit, expected) in WITHOUT_A_PLACE {
        rows.same(&format!("GRI-038 {unit}"), g.edges(unit), expected);
        // One warning, at the first of them, counts them all.
        let all = g.manifest["units"][format!("src/{unit}.cbl")]["warnings"].as_array().cloned().unwrap_or_default();
        let one: Vec<&str> = all.iter().filter_map(|w| w["text"].as_str()).filter(|t| t.contains("not read, so what")).collect();
        assert_eq!(one.len(), 1, "{unit}: {all:?}");
        assert_eq!(one[0].contains(" and 1 more statement of COPY, REPLACE or EXEC SQL INCLUDE were"), expected.len() == 2, "{unit}: {one:?}");
    }
    rows.done();
}

/// GRI-040 to 043, 051: -INC of LIBRARIAN and ++INCLUDE of PANVALET.
#[test]
fn library_statements() {
    let mut rows = Rows::default();
    let text = "-INC CV the rest\n-INC NOLIB\n       ++INCLUDE HV\n       ++INCLUDE NOPAN\n      *++INCLUDE CV\n";
    let outside = ["-INC EMPTY\n", &procedure("LO", ""), &end("LO"), "       ++INCLUDE EMPTY\n"].concat();
    let project = |test: &str, source: &str| {
        let p = Project::new(test, source);
        p.source("LB", &data("LB", text));
        p.source("LC", &data("LC", "-inc CV\n"));
        p.source("LO", &outside);
        let g = p.analyze("out", &[]);
        (p, g)
    };
    let (_p, g) = project("libraries", LIBRARIES);
    rows.same("GRI-040, 041", g.edges("LB"), &["LB -INC 5:1 copy/CV.cpy #", "LB -INC 6:1 ?NOLIB", "LB ++INCLUDE 7:8 copy/HV.cpy", "LB ++INCLUDE 8:8 ?NOPAN", "LB ++INCLUDE 9:8 copy/CV.cpy #"]);
    rows.same("GRI-041", g.edges("LC"), &["LC -INC 5:1 ?CV"]);
    rows.same("GRI-051", g.edges("LO"), &["LO -INC 1:1 copy/EMPTY.cpy outside #", "LO ++INCLUDE 10:8 copy/EMPTY.cpy outside #"]);
    let (_p, g) = project("libraries-none", "dialect = \"mf\"\n");
    rows.same("GRI-042", g.edges("LB"), &["LB -INC 5:1 ?CV", "LB -INC 6:1 ?NOLIB", "LB ++INCLUDE 7:8 ?HV", "LB ++INCLUDE 8:8 ?NOPAN"]);
    let (_p, g) = project("libraries-1", &LIBRARIES.replace("\\\"2", "\\\"1"));
    // As they are written: also what level 1 ignores.
    let p = Project::with("libraries-written", &LIBRARIES.replace("\\\"2", "\\\"1"), "expand = false\n");
    p.source("LB", &data("LB", text));
    rows.same("GRI-045", p.analyze("out", &[]).edges("LB"), &["LB -INC 5:1 ?CV", "LB -INC 6:1 ?NOLIB", "LB ++INCLUDE 7:8 ?HV", "LB ++INCLUDE 8:8 ?NOPAN"]);
    rows.same("GRI-043", [g.edges("LB"), g.edges("LO"), g.unplaced("LB"), g.unplaced("LO")].concat(), &[]);
    rows.done();
}

/// GRI-070: the lines of two files stand among each other.
#[test]
fn basis() {
    let mut rows = Rows::default();
    let p = Project::new("basis", &format!("{ORACLE}directives = [\"PREPROCESS(BASIS)\"]\n"));
    let subject = [&head("SUBJ"), WS, &include("CV"), &item("W"), PD, STOP, &end("SUBJ"), &head("SUB2"), WS, &copy("HV"), PD, STOP, &end("SUB2")].concat();
    let numbered: String = subject.lines().enumerate().map(|(i, l)| format!("{:06}{}\n", (i + 1) * 100, &l[6..])).collect();
    let path = p.root.join("SUBJ.cbl");
    std::fs::write(&path, numbered).unwrap();
    let edit = ["       BASIS \"", path.to_str().unwrap(), "\"\n       INSERT 000600\n", &include("HV"), &copy("EMPTY"), "       INSERT 000900\n", &include("EMPTY"), "       INSERT 001700\n", include("EMPTY").trim_end()].concat();
    p.source("CTL", &edit);
    let g = p.analyze("out", &[]);
    let mut edges = g.edges("CTL");
    edges.sort();
    rows.same("GRI-070", edges, &[
        "SUB2 COPY SUBJ.cbl:14:12 copy/HV.cpy",
        "SUB2 INCLUDE 6:12 copy/EMPTY.cpy outside #",
        "SUB2 INCLUDE 8:12 copy/EMPTY.cpy outside #",
        "SUBJ COPY 4:12 copy/EMPTY.cpy",
        "SUBJ INCLUDE 3:12 copy/HV.cpy",
        "SUBJ INCLUDE SUBJ.cbl:5:12 copy/CV.cpy",
    ]);
    rows.same("GRI-070 unplaced", g.unplaced("CTL"), &[]);
    rows.done();
}

const BROKEN: &str = "       01 ( ) ( PIC.\n       PROCEDURE DIVISION DIVISION ((.\n";

/// Two programs, the second with an error; before it a COPY and an INCLUDE, behind it those which are not known to be of a program.
fn broken(first: &str, second: &str, more: &str) -> String {
    [&procedure(first, ""), &end(first), &head(second), WS, &copy("CV"), more, BROKEN, &copy("PAR"), &include("NOPF"), "       END PROGRAM ZZ ZZ (.\n"].concat()
}

/// GRI-034, 060 to 063: what has no edge, as its program would be a guess, is in `unplaced_copies`.
#[test]
fn unplaced() {
    let mut rows = Rows::default();
    let p = Project::new("unplaced", ORACLE);
    p.source("BRK", &broken("RA", "RB", &include("HV")));
    p.source("NOPR", &[copy("EMPTY"), include("EMPTY")].concat());
    p.source("NOTREE", &[copy("CV"), include("EMPTY"), procedure("NOTREE", "")].concat());
    p.source("BEFORE", &[include("NOPE"), procedure("BEFORE", "")].concat());
    p.source("WHOLE", &data("WHOLE", &copy("CV")));
    let g = p.analyze("out", &[]);
    rows.same("GRI-060", g.edges("BRK"), &["RB COPY 13:12 copy/CV.cpy", "RB INCLUDE 14:12 copy/HV.cpy"]);
    let behind = ["COPY 17:12 copy/PAR.cpy", "INCLUDE 18:12 ?NOPF"];
    rows.same("GRI-060 unplaced", g.unplaced("BRK"), &behind);
    assert_eq!(g.manifest["units"]["src/BRK.cbl"]["incomplete"], true);
    let entry = &g.manifest["units"]["src/BRK.cbl"]["unplaced_copies"][0];
    assert_eq!(*entry, json!({"form": "COPY", "book": "copybook:copy/PAR.cpy", "position": {"file": "src/BRK.cbl", "line": 17, "column": 12, "end_line": 17, "end_column": 20, "copy": []}}));
    // The example of the guide.
    for guide in [include_str!("../../../docs/ai/graph-export/units.md"), include_str!("../../../docs/zh/ai/graph-export/units.md"), include_str!("../../../docs/ja/ai/graph-export/units.md")] {
        let example = guide.lines().find(|l| l.starts_with("{\"form\": ")).unwrap();
        assert_eq!(serde_json::from_str::<Value>(example).unwrap(), *entry);
    }
    rows.same("GRI-061", [g.edges("NOPR"), g.unplaced("NOPR")].concat(), &["COPY 1:12 copy/EMPTY.cpy", "INCLUDE 2:12 copy/EMPTY.cpy"]);
    rows.same("GRI-062", [g.edges("NOTREE"), g.unplaced("NOTREE")].concat(), &["COPY 1:12 copy/CV.cpy", "INCLUDE 2:12 copy/EMPTY.cpy"]);
    rows.same("GRI-034", [g.edges("BEFORE"), g.unplaced("BEFORE")].concat(), &["INCLUDE 1:12 ?NOPE"]);
    assert_eq!(g.manifest["units"]["src/BEFORE.cbl"]["incomplete"], true);
    assert!(g.manifest["units"]["src/WHOLE.cbl"].get("unplaced_copies").is_none(), "GRI-063");

    // GRI-067: the levels.
    let outside = [copy("EMPTY"), procedure("OUT", ""), end("OUT"), include("EMPTY")].concat();
    p.source("OUT", &outside);
    for level in ["full", "control", "summary"] {
        let g = p.analyze(level, &["--level", level]);
        rows.same(&format!("GRI-067 {level}"), g.edges("BRK"), &["RB COPY 13:12 copy/CV.cpy", "RB INCLUDE 14:12 copy/HV.cpy"]);
        rows.same(&format!("GRI-067 {level} unplaced"), g.unplaced("BRK"), &behind);
        rows.same(&format!("GRI-067 {level} outside"), g.edges("OUT"), &["OUT COPY 1:12 copy/EMPTY.cpy outside #", "OUT INCLUDE 10:12 copy/EMPTY.cpy outside #"]);
        assert!(g.books().contains_key("copy/EMPTY.cpy"), "{level}");
    }
    // GRI-068: the graph of one program is that of its unit.
    for program in ["RA", "RB"] {
        let g = p.analyze(program, &["--program", program]);
        rows.same(&format!("GRI-068 {program}"), g.edges("BRK"), &["RB COPY 13:12 copy/CV.cpy", "RB INCLUDE 14:12 copy/HV.cpy"]);
        rows.same(&format!("GRI-068 {program} unplaced"), g.unplaced("BRK"), &behind);
    }
    rows.done();
}

/// GRI-064 to 067, 069: `unplaced_copies` in upper layers.
#[test]
fn unplaced_in_an_upper_layer() {
    let mut rows = Rows::default();
    for level in ["full", "summary"] {
        let p = Project::new(&format!("kept-{level}"), ORACLE);
        let options = ["--level", level];
        p.source("BRK", &broken("RA", "RB", ""));
        p.source("K", &[procedure("KA", "").as_str(), &end("KA"), &data("KB", &copy("CV")), &end("KB")].concat());
        p.source("Q", &procedure("Q", ""));
        p.analyze("base", &options);
        let behind = ["COPY 16:12 copy/PAR.cpy", "INCLUDE 17:12 ?NOPF"];
        rows.same("GRI-064 nothing changed", p.upper("same", "base", &options).unplaced("BRK"), &behind);
        p.source("K", &broken("KA", "KB", &[copy("HV"), copy("NOPE"), include("HV")].concat()));
        let g = p.upper("cut", "base", &options);
        assert_eq!(g.manifest["analyzed"], json!(["src/K.cbl"]));
        rows.same("GRI-064 another unit", g.unplaced("BRK"), &behind);
        assert_eq!(g.manifest["units"]["src/K.cbl"]["kept"], json!(["program:KB"]));
        rows.same("GRI-065 edges", g.edges("K"), &["KB COPY 13:12 copy/CV.cpy"]);
        let mut unplaced = g.unplaced("K");
        unplaced.sort();
        rows.same(
            "GRI-065",
            unplaced,
            &["COPY 13:12 copy/CV.cpy program:KB", "COPY 14:12 copy/HV.cpy program:KB", "COPY 15:12 ?NOPE program:KB", "COPY 19:12 copy/PAR.cpy", "INCLUDE 16:12 copy/HV.cpy program:KB", "INCLUDE 20:12 ?NOPF"],
        );
        p.source("K", &[procedure("KA", "").as_str(), &end("KA"), &data("KB", &[copy("CV"), copy("HV"), copy("NOPE")].concat()), &end("KB")].concat());
        let g = p.upper("whole", "base", &options);
        rows.same("GRI-066", g.edges("K"), &["KB COPY 13:12 copy/CV.cpy", "KB COPY 14:12 copy/HV.cpy", "KB COPY 15:12 ?NOPE"]);
        rows.same("GRI-066 unplaced", g.unplaced("K"), &[]);
        p.source("K", &[&procedure("KA", ""), &end("KA"), &procedure("KB", ""), &data("KN", &copy("CV")), &copy("PAR"), BROKEN].concat());
        let g = p.upper("inner", "base", &options);
        assert_eq!(g.manifest["units"]["src/K.cbl"]["kept"], json!(["program:KB"]));
        rows.same("GRI-069", g.unplaced("K"), &["COPY 20:12 copy/CV.cpy", "COPY 23:12 copy/PAR.cpy"]);
    }
    rows.done();
}

/// GRI-081: a member of an INCLUDE which changes makes its programs changed; an edge COPIES goes with its unit.
#[test]
fn includes_in_an_upper_layer() {
    let mut rows = Rows::default();
    let p = Project::new("upper", ORACLE);
    p.source("ONE", &data("ONE", &[include("CV"), include("HV")].concat()));
    p.source("TWO", &data("TWO", &include("CV")));
    p.source("Q", &procedure("Q", ""));
    p.book("NEW", &item("NEW1"));
    p.analyze("base", &[]);
    let deleted = |g: &Layer| -> Vec<String> {
        let all = g.lines("delete.jsonl");
        assert!(all.iter().all(|d| !d.to_string().contains("COPIES")), "{all:?}");
        all.iter().filter(|d| d.to_string().contains("copybook:")).map(|d| id(&d["id"], "copybook:")).collect()
    };
    let new_books = |g: &Layer| -> Vec<String> { g.books().into_keys().collect() };

    p.book("CV", &[item("CV1"), item("CV2")].concat());
    let g = p.upper("member", "base", &[]);
    assert_eq!(g.manifest["analyzed"], json!(["src/ONE.cbl", "src/TWO.cbl"]));
    let changes: Value = serde_json::from_str(&std::fs::read_to_string(g.folder.join("changes.json")).unwrap()).unwrap();
    let changed: Vec<&str> = changes["changed"].as_array().unwrap().iter().map(|u| u["unit"].as_str().unwrap()).collect();
    assert_eq!(changed, ["src/ONE.cbl", "src/TWO.cbl"], "{changes}");
    rows.same("GRI-081 member changed", g.edges("TWO"), &["TWO INCLUDE 5:12 copy/CV.cpy"]);
    rows.same("GRI-081 member changed, deleted", deleted(&g), &[]);
    p.book("CV", &item("CV1"));

    p.source("ONE", &data("ONE", &[include("CV"), include("NEW")].concat()));
    let g = p.upper("other", "base", &[]);
    assert_eq!(g.manifest["analyzed"], json!(["src/ONE.cbl"]));
    rows.same("GRI-081 another member", g.edges("ONE"), &["ONE INCLUDE 5:12 copy/CV.cpy", "ONE INCLUDE 6:12 copy/NEW.cpy"]);
    rows.same("GRI-081 another member, deleted", deleted(&g), &["copy/HV.cpy"]);
    rows.same("GRI-081 another member, new", new_books(&g), &["copy/NEW.cpy"]);

    p.source("ONE", &data("ONE", &[include("CV"), include("HV"), include("NEW")].concat()));
    let g = p.upper("added", "base", &[]);
    rows.same("GRI-081 added", g.edges("ONE"), &["ONE INCLUDE 5:12 copy/CV.cpy", "ONE INCLUDE 6:12 copy/HV.cpy", "ONE INCLUDE 7:12 copy/NEW.cpy"]);
    rows.same("GRI-081 added, deleted", deleted(&g), &[]);
    rows.done();
}

/// Each book which a warning tells to be missing, in all sources of `tests/graph` and `tests/compile`, has an edge or an entry in
/// `unplaced_copies` at the place of the warning.
#[test]
fn each_missing_book_is_told() {
    let tests = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    fn sources(folder: &Path, out: &mut Vec<PathBuf>) {
        let mut all: Vec<PathBuf> = std::fs::read_dir(folder).unwrap().map(|e| e.unwrap().path()).collect();
        all.sort();
        for path in all {
            if path.is_dir() {
                sources(&path, out);
            } else if path.extension().is_some_and(|e| e == "cbl" || e == "cob") {
                out.push(path);
            }
        }
    }
    let mut all = Vec::new();
    sources(&tests.join("graph"), &mut all);
    sources(&tests.join("compile"), &mut all);
    assert!(all.len() > 100, "{}", all.len());
    let mut missing = 0;
    for (i, source) in [ORACLE, OPENESQL, DB2, "dialect = \"gc\"\n"].into_iter().enumerate() {
        let p = Project::new(&format!("each-{i}"), source);
        let config = std::fs::read_to_string(p.root.join("cobaltite.toml")).unwrap();
        p.write("cobaltite.toml", &config.replace("format = \"fixed\"\n", ""));
        for (n, file) in all.iter().enumerate() {
            let to = p.root.join(format!("src/s{n}.cbl"));
            std::fs::create_dir_all(to.parent().unwrap()).unwrap();
            std::fs::copy(file, to).unwrap();
        }
        let g = p.analyze("out", &[]);
        let mut edges: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for e in g.graph().iter().filter(|e| e["label"] == "COPIES") {
            let q = &e["properties"];
            edges.entry(q["unit"].as_str().unwrap().to_string()).or_default().push(format!("{}:{}:{}", q["file"].as_str().unwrap(), q["line"], q["column"]));
        }
        for (n, file) in all.iter().enumerate() {
            let unit = format!("src/s{n}.cbl");
            let entry = &g.manifest["units"][&unit];
            let unplaced = entry["unplaced_copies"].as_array().into_iter().flatten().map(|c| &c["position"]);
            let mut there: Vec<String> = unplaced.map(|q| format!("{}:{}:{}", q["file"].as_str().unwrap(), q["line"], q["column"])).collect();
            there.extend(edges.get(&unit).cloned().unwrap_or_default());
            for at in told(&g, &format!("s{n}"), &["Missing copybook", "Missing SQL include file"]) {
                missing += 1;
                assert!(there.contains(&at), "{source}: {}: no edge and no entry at {at}: {there:?}", file.display());
            }
        }
    }
    assert!(missing > 0, "no source has a missing book");
}
