//! The cases of the data flow and the control flow of `cobaltite analyze`, design/cases/dataflow.tsv: a small program for each
//! in `graph/cases`, and what its statements read and write, which writes reach them and where they go, written by hand from the
//! manual (`expected.tsv` there tells how). The page of each case is in the table.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

type Sets = BTreeMap<String, BTreeSet<String>>;

/// What the graph has for one program, in the notation of `expected.tsv`.
#[derive(Default)]
struct Found {
    uses: Sets,
    reach: Sets,
    flow: Sets,
    rw: Sets,
    unknown: Vec<String>,
}

fn graph_of(root: &Path, name: &str) -> Vec<serde_json::Value> {
    let out = std::env::temp_dir().join(format!("cobaltite-graph-cases-{name}-{}", std::process::id()));
    let done = Command::new(env!("CARGO_BIN_EXE_cobaltite"))
        .args(["analyze", "--compress", "none", "--project"])
        .arg(root)
        .arg("-o")
        .arg(&out)
        .output()
        .unwrap();
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    let text = std::fs::read_to_string(out.join("graph.ndjson")).unwrap();
    let _ = std::fs::remove_dir_all(&out);
    text.lines().map(|l| serde_json::from_str(l).unwrap()).collect()
}

/// The program of an id, `statement:P//A#1` or `data:P/G.X`.
fn program(id: &str) -> &str {
    let name = id.split_once(':').unwrap().1;
    name.split('/').next().unwrap()
}

/// `A.1` for `statement:P/S/A#1`, `1` where the paragraph has no name.
fn statement(id: &str) -> String {
    let (names, number) = id.split_once('/').unwrap().1.rsplit_once('#').unwrap();
    match names.trim_matches('/').rsplit('/').next().unwrap() {
        "" => number.to_string(),
        name => format!("{name}.{number}"),
    }
}

/// `X` for `data:P/G.X`, `G.X` where the program has another X.
fn item(id: &str, names: &BTreeMap<(String, String), usize>) -> String {
    let path = id.split_once('/').unwrap().1;
    let parts: Vec<&str> = path.split('.').collect();
    let last = parts[parts.len() - 1];
    if names[&(program(id).to_string(), last.to_string())] < 2 {
        return last.to_string();
    }
    parts[parts.len().saturating_sub(2)..].join(".")
}

fn found(graph: &[serde_json::Value]) -> BTreeMap<String, Found> {
    let text = |v: &serde_json::Value| v.as_str().unwrap().to_string();
    let mut out: BTreeMap<String, Found> = BTreeMap::new();
    let mut names: BTreeMap<(String, String), usize> = BTreeMap::new();
    let mut blocks: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut item_of: BTreeMap<String, String> = BTreeMap::new();
    for v in graph.iter().filter(|v| v["type"] == "node") {
        let id = text(&v["id"]);
        if id.starts_with("data:") {
            let last = id.split_once('/').unwrap().1.rsplit('.').next().unwrap().to_string();
            *names.entry((program(&id).to_string(), last)).or_default() += 1;
        } else if id.starts_with("block:") {
            let list = v["properties"]["statements"].as_array().map(|a| a.iter().map(text).collect()).unwrap_or_default();
            blocks.insert(id, list);
        } else if id.starts_with("definitions:") {
            item_of.insert(id, text(&v["properties"]["item"]));
        } else if let (true, Some(why)) = (id.starts_with("statement:"), v["properties"]["unknown"].as_array()) {
            let why: Vec<String> = why.iter().map(text).collect();
            out.entry(program(&id).to_string()).or_default().unknown.push(format!("{}:{}", statement(&id), why.join(",")));
        }
    }
    for (id, list) in &blocks {
        let flow = &mut out.entry(program(id).to_string()).or_default().flow;
        for pair in list.windows(2) {
            flow.entry(statement(&pair[0])).or_default().insert(format!("{}[next]", statement(&pair[1])));
        }
    }
    let mut writes: Sets = BTreeMap::new();
    let edges: Vec<_> = graph.iter().filter(|v| v["type"] == "relationship").map(|v| (text(&v["label"]), text(&v["start"]["id"]), text(&v["end"]["id"]), &v["properties"])).collect();
    for (label, from, to, properties) in &edges {
        let of = out.entry(program(from).to_string()).or_default();
        match label.as_str() {
            "USES" => {
                let implicit = if properties["implicit"] == true { "i" } else { "" };
                let access = &properties["access"].as_str().unwrap()[..1];
                of.uses.entry(statement(from)).or_default().insert(format!("{implicit}{access}:{}", item(to, &names)));
            }
            "DEFINES_INTO" => {
                writes.entry(to.clone()).or_default().insert(statement(from));
            }
            "READS" | "WRITES" => {
                let to = to.split_once(':').unwrap().1;
                of.rw.entry(statement(from)).or_default().insert(format!("{}:{}", &label[..1], to.rsplit('/').next().filter(|_| to.starts_with("DFL")).unwrap_or(to)));
            }
            "FLOWS_TO" => {
                let start = blocks[from].last().unwrap_or(from);
                let end = blocks[to].first().unwrap_or(to);
                let case = properties["case"].as_str().unwrap_or("next");
                of.flow.entry(statement(start)).or_default().insert(format!("{}[{case}]", statement(end)));
            }
            _ => {}
        }
    }
    for (label, from, to, _) in &edges {
        if label == "REACHES" {
            let read = format!("{}:{}", statement(to), item(&item_of[from], &names));
            out.entry(program(to).to_string()).or_default().reach.entry(read).or_default().extend(writes[from].iter().cloned());
        }
    }
    for f in out.values_mut() {
        f.unknown.sort();
    }
    out
}

/// `u:X` is `r:X` and `w:X`: a statement which reads and writes an item.
fn both(uses: &BTreeSet<String>) -> BTreeSet<String> {
    uses.iter().flat_map(|u| if u.contains("u:") { vec![u.replace("u:", "r:"), u.replace("u:", "w:")] } else { vec![u.clone()] }).collect()
}

fn check(folder: &str) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/graph/cases");
    let found = found(&graph_of(&root.join(folder), folder));
    let expected = std::fs::read_to_string(root.join("expected.tsv")).unwrap();
    let (mut checked, mut wrong) = (0, Vec::new());
    for line in expected.lines().filter(|l| !l.starts_with('#')) {
        let [state, name, expectation] = line.split('\t').collect::<Vec<_>>()[..] else { panic!("{line}") };
        assert!(matches!(state, "ok" | "defect"), "{line}");
        if state == "defect" || !root.join(folder).join("src").join(format!("{}.cbl", name.to_lowercase())).exists() {
            continue;
        }
        checked += 1;
        let none = Found::default();
        let f = found.get(name).unwrap_or(&none);
        let (kind, rest) = expectation.split_once(' ').unwrap_or((expectation, ""));
        if kind == "unknown" {
            if f.unknown.join(" ") != rest {
                wrong.push(format!("{line}: {:?}", f.unknown));
            }
            continue;
        }
        let (sets, by) = match kind {
            "uses" => (&f.uses, '='),
            "reach" => (&f.reach, '<'),
            "flow" => (&f.flow, '>'),
            "rw" => (&f.rw, '='),
            _ => panic!("{line}"),
        };
        let (of, list) = rest.split_once(by).unwrap();
        let want: BTreeSet<String> = list.split([' ', ',']).filter(|w| !w.is_empty()).map(str::to_string).collect();
        let mut has = sets.get(of).cloned().unwrap_or_default();
        if kind == "uses" && !want.iter().any(|w| w.starts_with('i')) {
            has.retain(|u| !u.starts_with('i'));
        }
        let same = if kind == "uses" { both(&want) == both(&has) } else { want == has };
        if !same {
            wrong.push(format!("{line}: {has:?}"));
        }
    }
    assert!(checked > 0, "no case in {folder}");
    assert!(wrong.is_empty(), "{} of {checked}:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn cases_of_the_table() {
    for folder in ["mf", "ibm", "ora", "db2"] {
        check(folder);
    }
}

/// `CALL`: BY REFERENCE is passed both ways, BY CONTENT and BY VALUE one way (HRLHLHPDF804); OMITTED and a literal have a place
/// but no edge, and an argument beyond the parameters has none. ENTRY has parameters of its own (HRLHLHPDF902).
#[test]
fn passes_of_arguments_hrlhlhpdf804() {
    let root: PathBuf = std::env::temp_dir().join(format!("cobaltite-graph-passes-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("cobaltite.toml"), "[project]\nname = \"p\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n").unwrap();
    let main = "IDENTIFICATION DIVISION.\nPROGRAM-ID. MA.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC 9.\n01 B PIC 9.\n\
        01 PGM PIC X(8) VALUE \"SB\".\n01 T.\n 05 TE PIC 9 OCCURS 3.\nPROCEDURE DIVISION.\n\
        CALL \"SB\" USING BY CONTENT A BY VALUE B.\nCALL \"SB\" USING OMITTED B.\nCALL \"SB\" USING \"LIT\" B.\nCALL \"SB\" USING TE(2).\n\
        CALL \"SBE\" USING B A.\nCALL PGM USING A.\nCALL \"SB\" USING A BY CONTENT B A.\nCALL \"INN\" USING A.\nSTOP RUN.\n\
        IDENTIFICATION DIVISION.\nPROGRAM-ID. INN.\nDATA DIVISION.\nLINKAGE SECTION.\n01 PI1 PIC 9.\nPROCEDURE DIVISION USING PI1.\nGOBACK.\n\
        END PROGRAM INN.\nEND PROGRAM MA.\n";
    let sub = "IDENTIFICATION DIVISION.\nPROGRAM-ID. SB.\nDATA DIVISION.\nLINKAGE SECTION.\n01 P1 PIC 9.\n01 P2 PIC 9.\n\
        PROCEDURE DIVISION USING P1 P2.\nGOBACK.\nENTRY \"SBE\" USING P2 P1.\nGOBACK.\n";
    std::fs::write(root.join("src/ma.cbl"), main).unwrap();
    std::fs::write(root.join("src/sb.cbl"), sub).unwrap();
    let graph = graph_of(&root, "passes");
    let _ = std::fs::remove_dir_all(&root);
    let last = |v: &serde_json::Value| v.as_str().unwrap().rsplit(['/', '.']).next().unwrap().to_string();
    let found: BTreeSet<String> = graph
        .iter()
        .filter(|v| v["label"] == "PASSES")
        .map(|v| {
            let p = &v["properties"];
            let back = if p["back"] == true { " back" } else { "" };
            format!("{} {}>{} {}{back}", statement(p["statement"].as_str().unwrap()), last(&v["start"]["id"]), last(&v["end"]["id"]), p["order"])
                + &format!(" {}", p["passing"].as_str().unwrap())
        })
        .collect();
    let mut expected: BTreeSet<String> = ["1 A>P1 1 content", "1 B>P2 2 value", "7 B>P2 2 content"].map(String::from).into();
    for (n, from, to, order) in [(2, "B", "P2", 2), (3, "B", "P2", 2), (4, "TE", "P1", 1), (5, "B", "P2", 1), (5, "A", "P1", 2), (6, "A", "P1", 1), (7, "A", "P1", 1), (8, "A", "PI1", 1)] {
        expected.insert(format!("{n} {from}>{to} {order} reference"));
        expected.insert(format!("{n} {to}>{from} {order} back reference"));
    }
    assert_eq!(found, expected);
}
