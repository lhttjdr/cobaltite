//! The cases of the data flow and the control flow of `cobaltite analyze`, design/cases/dataflow.tsv: a small program for each
//! in `graph/cases`, and what its statements read and write, which writes reach them and where they go, written by hand from the
//! manual (`expected.tsv` there tells how). The page of each case is in the table.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

mod selection;

type Sets = BTreeMap<String, BTreeSet<String>>;

/// What the graph has for one program, in the notation of `expected.tsv`.
#[derive(Default)]
struct Found {
    uses: Sets,
    reach: Sets,
    flow: Sets,
    rw: Sets,
    /// `r:X` and `w:X` for each host variable on the READS and WRITES of a statement.
    hosts: Sets,
    unknown: Vec<String>,
    /// `unknown` of the items and of the programs, by the name.
    told: Sets,
    /// `sets` for a CALL with `sets_return_code`, `hands-on` for a program with `hands_on_return_code`.
    code: Sets,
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
    let graph: Vec<serde_json::Value> = text.lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    // An id is that of one vertex.
    let ids: Vec<&str> = graph.iter().filter(|v| v["type"] == "node").map(|v| v["id"].as_str().unwrap()).collect();
    let mut seen = BTreeSet::new();
    let twice: Vec<&&str> = ids.iter().filter(|id| !seen.insert(**id)).collect();
    assert!(twice.is_empty(), "{name}: two vertices have the id {twice:?}");
    graph
}

/// The program of an id, `statement:P//A#1` or `data:P/G.X`.
fn program(id: &str) -> &str {
    let name = id.split_once(':').unwrap().1;
    name.split('/').next().unwrap()
}

/// The case which a program is of: DFL261S in the file of DFL261 is called by it, and DFL1003S by DFL1003.
fn case(id: &str) -> String {
    let name = program(id);
    match name.strip_prefix("DFL") {
        Some(rest) => format!("DFL{}", rest.chars().take_while(char::is_ascii_digit).collect::<String>()),
        None => name.chars().take(6).collect(),
    }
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
            blocks.insert(id.clone(), list);
        } else if id.starts_with("definitions:") {
            item_of.insert(id.clone(), text(&v["properties"]["item"]));
        } else if v["properties"]["hands_on_return_code"] == true {
            out.entry(case(&id)).or_default().code.entry(program(&id).to_string()).or_default().insert("hands-on".into());
        }
        if v["properties"]["sets_return_code"] == true {
            out.entry(case(&id)).or_default().code.entry(statement(&id)).or_default().insert("sets".into());
        }
        if let (true, Some(why)) = (id.starts_with("statement:"), v["properties"]["unknown"].as_array()) {
            let why: Vec<String> = why.iter().map(text).collect();
            out.entry(case(&id)).or_default().unknown.push(format!("{}:{}", statement(&id), why.join(",")));
        }
    }
    for v in graph.iter().filter(|v| v["type"] == "node") {
        let id = text(&v["id"]);
        if let (Some((kind @ ("data" | "program"), name)), Some(why)) = (id.split_once(':'), v["properties"]["unknown"].as_array()) {
            let name = if kind == "data" { item(&id, &names) } else { name.to_string() };
            out.entry(case(&id)).or_default().told.entry(name).or_default().extend(why.iter().map(text));
        }
    }
    for (id, list) in &blocks {
        let flow = &mut out.entry(case(id)).or_default().flow;
        for pair in list.windows(2) {
            flow.entry(statement(&pair[0])).or_default().insert(format!("{}[next]", statement(&pair[1])));
        }
    }
    let mut writes: Sets = BTreeMap::new();
    let edges: Vec<_> = graph.iter().filter(|v| v["type"] == "relationship").map(|v| (text(&v["label"]), text(&v["start"]["id"]), text(&v["end"]["id"]), &v["properties"])).collect();
    for (label, from, to, properties) in &edges {
        let of = out.entry(case(from)).or_default();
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
                let to = to.split_once(':').unwrap();
                if !matches!(to.0, "table" | "column") {
                    let name = if to.0 == "fd" { to.1.rsplit('/').next().unwrap() } else { to.1 };
                    of.rw.entry(statement(from)).or_default().insert(format!("{}:{name}", &label[..1]));
                    continue;
                }
                let of_hosts = of.hosts.entry(statement(from)).or_default();
                let list = |key: &str| properties[key].as_array().map(|a| a.iter().map(text).collect::<Vec<_>>()).unwrap_or_default();
                of_hosts.extend(list("from").iter().map(|h| format!("r:{}", item(h, &names))));
                of_hosts.extend(list("into").iter().map(|h| format!("w:{}", item(h, &names))));
                let (host, parts): (BTreeSet<_>, BTreeSet<_>) = (list("host").into_iter().collect(), list("from").into_iter().chain(list("into")).collect());
                assert_eq!(host, parts, "host is from and into: {from}");
                of.rw.entry(statement(from)).or_default().insert(format!("{}:{}", &label[..1], to.1));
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
            out.entry(case(to)).or_default().reach.entry(read).or_default().extend(writes[from].iter().cloned());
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

fn cases() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/graph/cases")
}

/// The lines of `expected.tsv`: state, program, expectation.
fn lines() -> Vec<(String, String, String)> {
    let text = std::fs::read_to_string(cases().join("expected.tsv")).unwrap().replace("\r\n", "\n");
    let line = |l: &str| {
        let [state, name, expectation] = l.split('\t').collect::<Vec<_>>()[..] else { panic!("{l}") };
        assert!(matches!(state, "ok" | "defect"), "{l}");
        (state.to_string(), name.to_string(), expectation.to_string())
    };
    text.lines().filter(|l| !l.starts_with('#')).map(line).collect()
}

/// The id of the row of a program: DFL-001 of DFL001.
fn row_of(program: &str) -> String {
    let (area, number) = program.split_at(program.find(|c: char| c.is_ascii_digit()).unwrap());
    format!("{area}-{number}")
}

/// What the graph has where it is not what the expectation says.
fn difference(f: &Found, expectation: &str) -> Option<String> {
    let (kind, rest) = expectation.split_once(' ').unwrap_or((expectation, ""));
    if kind == "unknown" {
        return (f.unknown.join(" ") != rest).then(|| format!("{:?}", f.unknown));
    }
    if kind == "among" {
        let (of, reason) = rest.split_once('=').unwrap();
        let reasons = f.unknown.iter().find_map(|u| u.strip_prefix(&format!("{of}:")));
        return (!reasons.is_some_and(|r| r.split(',').any(|r| r == reason))).then(|| format!("{:?}", f.unknown));
    }
    let (sets, by) = match kind {
        "uses" => (&f.uses, '='),
        "reach" => (&f.reach, '<'),
        "flow" => (&f.flow, '>'),
        "rw" => (&f.rw, '='),
        "told" => (&f.told, '='),
        "code" => (&f.code, '='),
        _ => panic!("{expectation}"),
    };
    let (of, list) = rest.split_once(by).unwrap();
    let want: BTreeSet<String> = list.split([' ', ',']).filter(|w| !w.is_empty()).map(str::to_string).collect();
    let mut has = sets.get(of).cloned().unwrap_or_default();
    if kind == "uses" && !want.iter().any(|w| w.starts_with('i')) {
        has.retain(|u| !u.starts_with('i'));
    }
    if kind == "uses" {
        // The host variables on the edges of an SQL statement are those which it reads and writes.
        if let Some(on_edges) = f.hosts.get(of) {
            let host: BTreeSet<String> = both(&want).into_iter().filter(|w| w.starts_with("r:") || w.starts_with("w:")).collect();
            if host != *on_edges {
                return Some(format!("host variables {on_edges:?}"));
            }
        }
    }
    let same = if kind == "uses" { both(&want) == both(&has) } else { want == has };
    (!same).then(|| format!("{has:?}"))
}

/// A line `defect` which holds is as wrong as a line `ok` which does not: the table would not tell what the graph does.
fn check(folder: &str, taken: &[String]) -> Vec<String> {
    let mut of_folder: Vec<_> = lines().into_iter().filter(|(_, name, _)| cases().join(folder).join("src").join(format!("{}.cbl", name.to_lowercase())).exists()).collect();
    assert!(!of_folder.is_empty(), "no case in {folder}");
    of_folder.retain(|(_, name, _)| taken.contains(&row_of(name)));
    if of_folder.is_empty() {
        return Vec::new();
    }
    let root: PathBuf = std::env::temp_dir().join(format!("cobaltite-graph-cases-of-{folder}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::copy(cases().join(folder).join("cobaltite.toml"), root.join("cobaltite.toml")).unwrap();
    for file in std::fs::read_dir(cases().join(folder).join("src")).unwrap().map(|f| f.unwrap()) {
        std::fs::copy(file.path(), root.join("src").join(file.file_name())).unwrap();
    }
    let found = found(&graph_of(&root, folder));
    let _ = std::fs::remove_dir_all(&root);
    let mut wrong = Vec::new();
    for (state, name, expectation) in &of_folder {
        match found.get(name).map(|f| difference(f, expectation)) {
            None => wrong.push(format!("{name}: not in the graph")),
            Some(Some(has)) if state == "ok" => wrong.push(format!("{name} {expectation}: {has}")),
            Some(None) if state == "defect" => wrong.push(format!("{name} {expectation}: holds, so it is ok")),
            _ => {}
        }
    }
    wrong
}

const FOLDERS: [&str; 9] = ["mf", "mf-inside", "ibm", "ora", "oes", "db2", "gc", "rm", "fj"];

#[test]
fn cases_of_the_table() {
    let ids: BTreeSet<String> = lines().iter().map(|(_, name, _)| row_of(name)).collect();
    let taken = selection::selected(ids.into_iter().collect(), |id: &String| id);
    let wrong: Vec<String> = FOLDERS.iter().flat_map(|folder| check(folder, &taken)).collect();
    assert!(wrong.is_empty(), "{} wrong:\n{}", wrong.len(), wrong.join("\n"));
}

/// Every row of design/cases/dataflow.tsv has a program with lines, or a test of its own, and its state is that of its lines; every
/// line and every program has a row; a page is named for each.
#[test]
fn rows_and_lines_agree() {
    let table = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../design/cases/dataflow.tsv")).unwrap();
    let mut of: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (state, name, _) in lines() {
        of.entry(name).or_default().push(state);
    }
    let mut wrong = Vec::new();
    let mut rows = BTreeSet::new();
    let selection = selection::Selection::given();
    of.retain(|name, _| selection.has(&row_of(name)));
    for row in table.lines().skip(1).filter(|r| selection.has(r.split('\t').next().unwrap())) {
        let [id, _, expected, source, _, _, _, test, state, ..] = row.split('\t').collect::<Vec<_>>()[..] else { panic!("{row}") };
        let name = id.replace('-', "");
        if !rows.insert(name.clone()) {
            wrong.push(format!("{id}: twice"));
        }
        if expected.is_empty() || !source.contains(|c: char| c.is_ascii_digit()) || source.contains("chapter") || source.contains(", the ") {
            wrong.push(format!("{id}: no expectation or no page: {source}"));
        }
        if !test.ends_with("cases_of_the_table") {
            continue;
        }
        let programs = FOLDERS.iter().filter(|f| cases().join(f).join("src").join(format!("{}.cbl", name.to_lowercase())).exists()).count();
        let states = of.get(&name).cloned().unwrap_or_default();
        let is = if states.iter().any(|s| s == "defect") { "defect" } else { "ok" };
        if programs != 1 || states.is_empty() || is != state {
            wrong.push(format!("{id}: {state}, {programs} programs, lines {states:?}"));
        }
    }
    wrong.extend(of.keys().filter(|n| !rows.contains(*n)).map(|n| format!("{n}: lines without a row")));
    for folder in FOLDERS {
        for file in std::fs::read_dir(cases().join(folder).join("src")).unwrap() {
            let file = file.unwrap().file_name().into_string().unwrap();
            if let Some(name) = file.strip_suffix(".cbl").map(str::to_uppercase).filter(|n| selection.has(&row_of(n)) && !of.contains_key(n)) {
                wrong.push(format!("{folder}/{name}: a program without a line"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// DFL-929. The rules of Micro Focus for a source of another dialect: ACUCOBOL-GT shows the value with DEFAULT or UPDATE (Reference Manual 8.1.3,
/// p. 6-32), and HRLHLHPDF801 is not about this source, so ACCEPT without them does not use it.
#[test]
fn accept_with_the_rules_of_micro_focus_standing_in_8_1_3_p_6_32() {
    let root: PathBuf = std::env::temp_dir().join(format!("cobaltite-graph-accept-stand-in-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    let source = root.join("src/ma.cbl");
    let write = |accept: &str| std::fs::write(&source, format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. MA.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC X.\nPROCEDURE DIVISION.\nMOVE \"a\" TO X.\n{accept}.\nSTOP RUN.\n")).unwrap();
    for (dialect, accept, remarks) in [("ACU", "ACCEPT X AT 0101", 1), ("ACU", "ACCEPT X AT 0101 WITH UPDATE", 0), ("MF", "ACCEPT X AT 0101", 0)] {
        write(accept);
        for command in ["check", "lint"] {
            let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args([command, "--format", "free", "--dialect", dialect, "--rules", "MF"]).arg(&source).output().unwrap();
            let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
            assert_eq!(text.matches("X is given a value, but it is never used [DAT001]").count(), remarks, "{command} {dialect} {accept}: {text}");
        }
    }
    write("ACCEPT X AT 0101");
    for (syntax, reads) in [("ACU", false), ("MF:VC-11.0", true)] {
        std::fs::write(root.join("cobaltite.toml"), format!("[project]\nname = \"p\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\nsyntax = \"{syntax}\"\nrules = [\"MF\"]\n")).unwrap();
        let graph = graph_of(&root, "accept-stand-in");
        let of_accept = graph.iter().filter(|v| v["label"] == "USES" && v["start"]["id"] == "statement:MA//#2" && v["end"]["id"] == "data:MA/X");
        let accesses: BTreeSet<&str> = of_accept.map(|v| v["properties"]["access"].as_str().unwrap()).collect();
        assert_eq!(accesses, if reads { BTreeSet::from(["read", "write"]) } else { BTreeSet::from(["write"]) }, "{syntax}");
    }
    let _ = std::fs::remove_dir_all(&root);
}

/// The vertices with `linkage-memory` in the graph of a program MA, with the rules of the folder `mf`.
fn with_linkage_memory(name: &str, data: &str, procedure: &str) -> Vec<String> {
    linkage_memory_of(name, "mf", &[&format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. MA.\nDATA DIVISION.\n{data}PROCEDURE DIVISION.\n{procedure}\nSTOP RUN.\n")])
}

/// The same for the sources of a project with the settings of `folder`.
fn linkage_memory_of(name: &str, folder: &str, sources: &[&str]) -> Vec<String> {
    let root: PathBuf = std::env::temp_dir().join(format!("cobaltite-graph-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::copy(cases().join(folder).join("cobaltite.toml"), root.join("cobaltite.toml")).unwrap();
    for (i, source) in sources.iter().enumerate() {
        std::fs::write(root.join(format!("src/s{i}.cbl")), source).unwrap();
    }
    let graph = graph_of(&root, name);
    let _ = std::fs::remove_dir_all(&root);
    let has = |v: &&serde_json::Value| v["properties"]["unknown"].as_array().is_some_and(|u| u.iter().any(|r| r == "linkage-memory"));
    let mut ids: Vec<String> = graph.iter().filter(has).map(|v| v["id"].as_str().unwrap().to_string()).collect();
    ids.sort();
    ids
}

/// An item of LINKAGE which gets an address gives none away (LKP-157), though the program T, which is not in the project, can leave an item:
/// its CALL is told where it gives an item away. Between items which redefine each other the bytes of all occurrences decide (LKP-158).
#[test]
fn storage_which_is_given_away_hrlhlhexam04() {
    let linkage = "WORKING-STORAGE SECTION.\n01 P POINTER.\n01 R.\n05 A PIC X.\n05 D PIC X.\nLINKAGE SECTION.\n01 L.\n05 LA PIC X.\n01 L2 REDEFINES L.\n05 LB PIC X.\n05 LC PIC X.\n";
    let (set, call) = ("SET ADDRESS OF L TO P.", "CALL \"T\" USING A.");
    assert_eq!(with_linkage_memory("address-got", linkage, &format!("{set} {call}")), ["data:MA/R.D", "statement:MA//#2"]);
    // LKP-162 (HRCLRHCALL1B, HRCLRHCALL27): a routine gives L an address, or ends it.
    let sized = linkage.replace("01 P POINTER.\n", "01 P POINTER.\n01 S PIC X(4) COMP-5.\n01 F PIC X(4) COMP-5.\n01 ST PIC X(4) COMP-5.\n");
    let routines = "CALL \"CBL_ALLOC_MEM\" USING ADDRESS OF L BY VALUE S F RETURNING ST. CALL \"CBL_FREE_MEM\" USING BY VALUE ADDRESS OF L.";
    assert_eq!(with_linkage_memory("address-of-memory", &sized, &format!("{routines} {call}")), ["data:MA/R.D", "statement:MA//#3"]);
    let taken = "SET P TO ADDRESS OF L.";
    assert_eq!(with_linkage_memory("address-taken", linkage, &format!("{taken} {call}")), ["data:MA/L2.LC", "data:MA/R.D", "statement:MA//#1", "statement:MA//#2"]);
    let tables = "WORKING-STORAGE SECTION.\n01 R.\n05 T OCCURS 3.\n10 E PIC X.\n10 F PIC X.\n01 R2 REDEFINES R.\n05 Y PIC XX.\n05 Z PIC X.\n05 V PIC X.\n";
    assert_eq!(with_linkage_memory("table-given", tables, "CALL \"T\" USING E(2)."), ["data:MA/R.T.F", "data:MA/R2.V", "statement:MA//#1"]);
}

/// LKP-166 (18.2.2 of opfwin, Server Express 2.0; HRLHLHPDF90D): INVOKE A AS C gives the method the data, INVOKE G AS OBJECT not G.
#[test]
fn data_of_invoke_as_server_express_2_0_opfwin_18_2_2_hrlhlhpdf90d() {
    let data = "01 R.\n05 A PIC X.\n05 D PIC X.\n01 Q.\n05 O OBJECT REFERENCE.\n05 QD PIC X.\n01 S.\n05 G PIC X(4).\n05 GD PIC X.\n01 V PIC X.\n";
    let invokes = "INVOKE A AS C \"setValue\" USING V.\nINVOKE O AS OBJECT \"go\".\nINVOKE G AS OBJECT \"go\".\n";
    let source = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. MA.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nCLASS-CONTROL. C IS CLASS \"c\".\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}PROCEDURE DIVISION.\n{invokes}STOP RUN.\n");
    assert_eq!(linkage_memory_of("invoke-as", "mf", &[&source]), ["data:MA/R.D", "statement:MA//#1"]);
}

/// LKP-200 (18.2.2 of opfwin and clintr0k, Server Express): the method gets the value of the item before AS, and can give it another one.
#[test]
fn edges_of_invoke_as_server_express_2_0_opfwin_18_2_2_clintr0k() {
    let root: PathBuf = std::env::temp_dir().join(format!("cobaltite-graph-invoke-as-edges-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::copy(cases().join("mf/cobaltite.toml"), root.join("cobaltite.toml")).unwrap();
    std::fs::write(root.join("src/ma.cbl"), "IDENTIFICATION DIVISION.\nPROGRAM-ID. MA.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nCLASS-CONTROL. C IS CLASS \"c\".\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X.\n01 V PIC X.\nPROCEDURE DIVISION.\nINVOKE A AS C \"setValue\" USING V.\nSTOP RUN.\n").unwrap();
    let graph = graph_of(&root, "invoke-as-edges");
    let _ = std::fs::remove_dir_all(&root);
    let uses = |item: &str| graph.iter().filter(|v| v["label"] == "USES" && v["start"]["id"] == "statement:MA//#1" && v["end"]["id"] == item).map(|v| v["properties"]["access"].clone()).collect::<Vec<_>>();
    assert_eq!((uses("data:MA/A"), uses("data:MA/V")), (vec!["update".into()], vec!["update".into()]));
}

/// REPORT-040 (HRLHLHRWRI17, HRLHLHRWRI10; X3.23-1985, XIII-66): two reports have a DETAIL D1, and each statement has the file, the items,
/// the counters and the USE procedure of the report which it names. A name which can be both has none of them, and that is told.
/// R1 has another DETAIL D3 with a procedure, which `GENERATE D1 OF R1` does not perform: R1 is no second name there.
#[test]
fn files_and_items_of_qualified_details_hrlhlhrwri17() {
    let root: PathBuf = std::env::temp_dir().join(format!("cobaltite-graph-qualified-details-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::copy(cases().join("mf/cobaltite.toml"), root.join("cobaltite.toml")).unwrap();
    let report = |n: u32, source: &str, addend: &str| {
        format!("RD R{n} CONTROL IS FINAL.\n01 D1 TYPE DETAIL LINE PLUS 1.\n05 COLUMN 1 PIC 9 SOURCE {source}.\n01 FT TYPE CONTROL FOOTING FINAL LINE PLUS 1.\n05 COLUMN 1 PIC 99 SUM {addend} UPON D1 OF R{n}.\n")
    };
    let source = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. MA.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT F ASSIGN TO \"F\".\nSELECT G ASSIGN TO \"G\".\n\
         DATA DIVISION.\nFILE SECTION.\nFD F REPORT IS R1.\nFD G REPORT IS R2.\nWORKING-STORAGE SECTION.\n01 A PIC 9.\n01 B PIC 9.\n01 C PIC 9.\n01 E PIC 9.\n\
         REPORT SECTION.\n{}{}PROCEDURE DIVISION.\nDECLARATIVES.\nDS SECTION.\nUSE BEFORE REPORTING D1 OF R2.\nDP.\nCONTINUE.\nES SECTION.\nUSE BEFORE REPORTING D3.\nEP.\nCONTINUE.\nEND DECLARATIVES.\nMS SECTION.\n\
         M1.\nINITIATE R1 R2.\nGENERATE D1 OF R1.\nGENERATE D1 IN R2.\nGENERATE D1.\nTERMINATE R2.\nDISPLAY PAGE-COUNTER OF R1 PAGE-COUNTER OF R2.\nSTOP RUN.\n",
        report(1, "A", "C") + "01 D3 TYPE DETAIL LINE PLUS 1.\n05 COLUMN 1 PIC 9 SOURCE E.\n",
        report(2, "B", "E"),
    );
    std::fs::write(root.join("src/ma.cbl"), source).unwrap();
    let found = found(&graph_of(&root, "qualified-details"));
    let _ = std::fs::remove_dir_all(&root);
    let expected = [
        "rw M1.2=W:F",
        "rw M1.3=W:G",
        "rw M1.4=",
        "rw M1.5=W:G",
        "uses M1.2=ir:A ir:C ir:R1.PAGE-COUNTER iw:R1.PAGE-COUNTER",
        "uses M1.3=ir:B ir:E ir:R2.PAGE-COUNTER iw:R2.PAGE-COUNTER",
        "unknown M1.3:use-reporting M1.4:file",
        "reach M1.6:R1.PAGE-COUNTER<M1.1,M1.2",
        "reach M1.6:R2.PAGE-COUNTER<M1.1,M1.3,M1.5",
    ];
    let wrong: Vec<String> = expected.iter().filter_map(|e| Some(format!("{e}: {}", difference(&found["MA"], e)?))).collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// LKP-183 (18.2.2 of opfwin, Server Express 2.0): the item and AS on two lines, with a line number and a comment line between them.
#[test]
fn invoke_as_on_two_lines_server_express_2_0_opfwin_18_2_2() {
    let head = "$SET SOURCEFORMAT\"FIXED\"\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. MA.\n       ENVIRONMENT DIVISION.\n       CONFIGURATION SECTION.\n       CLASS-CONTROL. C IS CLASS \"c\".\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 R.\n          05 A PIC X.\n          05 D PIC X.\n       01 V PIC X.\n       PROCEDURE DIVISION.\n           INVOKE A\n";
    for between in ["001500", "      * the class of A\n      ", "001500* the class of A\n001600"] {
        let source = format!("{head}{between}       AS C \"setValue\" USING V.\n           STOP RUN.\n");
        assert_eq!(linkage_memory_of("invoke-as-lines", "mf", &[&source]), ["data:MA/R.D", "statement:MA//#1"], "{between}");
    }
}

/// LKP-168 and 177 (HRLHLHPDF60E; CICS TS 5.3 Application Programming Reference SC34-7402-00, pp. 245 and 294): an address which is only
/// compared, ended by FREEMAIN or set by GETMAIN is not given away.
#[test]
fn address_which_is_compared_or_ended_hrlhlhpdf60e_sc34_7402_00_page_245() {
    let data = "WORKING-STORAGE SECTION.\n01 P POINTER.\n01 R.\n05 A PIC X.\n05 D PIC X.\n01 T1.\n05 TE PIC X OCCURS 3 INDEXED BY IX.\nLINKAGE SECTION.\n01 L.\n05 LA PIC X.\n01 L2 REDEFINES L.\n05 LB PIC X.\n05 LC PIC X.\n";
    let statements = [
        "IF ADDRESS OF L = P CONTINUE END-IF.",
        "PERFORM UNTIL ADDRESS OF L = NULL CONTINUE END-PERFORM.",
        "EVALUATE ADDRESS OF L WHEN P CONTINUE END-EVALUATE.",
        "EVALUATE P WHEN ADDRESS OF L CONTINUE END-EVALUATE.",
        "SEARCH TE WHEN ADDRESS OF L = P CONTINUE END-SEARCH.",
        "EXEC CICS FREEMAIN DATAPOINTER(ADDRESS OF L) END-EXEC.",
        "EXEC CICS GETMAIN SET(ADDRESS OF L) FLENGTH(8) END-EXEC.",
    ];
    for (i, statement) in statements.iter().enumerate() {
        assert_eq!(with_linkage_memory(&format!("address-compared-{i}"), data, &format!("CALL \"T\" USING A. {statement}")), ["data:MA/R.D", "statement:MA//#1"], "{statement}");
    }
}

/// LKP-170: a function in EXEC SQL is one of the database, and no reason; a reference to a user function is one.
#[test]
fn functions_of_sql_are_no_user_functions() {
    let main = |more: &str| {
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. MA.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY. FUNCTION F.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 R.\n05 A PIC X.\n05 D PIC X.\n01 H PIC X.\n01 Z PIC X.\nPROCEDURE DIVISION.\nEXEC SQL SELECT NVL(:A,'1') INTO :H FROM T1 END-EXEC.\nCALL \"S\" USING A.\n{more}STOP RUN.\n")
    };
    let s = "IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L PIC X.\nPROCEDURE DIVISION USING L.\nDISPLAY L.\nGOBACK.\n";
    assert!(linkage_memory_of("sql-function", "ora", &[&main(""), s]).is_empty());
    assert_eq!(linkage_memory_of("user-function", "ora", &[&main("DISPLAY F(Z).\n"), s]), ["data:MA/R.D", "statement:MA//#2"]);
}

/// LKP-202 (Pro*COBOL Programmer's Guide 10.2, 11-15): SQLNUL gives nothing away with Pro*COBOL and its three arguments; without Pro*COBOL it
/// is a program which is not in the project, and with one argument the run refuses the CALL.
#[test]
fn sqlnul_of_pro_cobol_10_2_page_11_15() {
    let source = |arguments: &str| {
        let data = "01 Q.\n05 QA PIC S9(4) COMP-5.\n05 QD PIC X.\n01 TC PIC S9(4) COMP-5.\n01 NS PIC S9(4) COMP-5.\n";
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. MA.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}PROCEDURE DIVISION.\nCALL \"SQLNUL\" USING {arguments}.\nSTOP RUN.\n")
    };
    assert!(linkage_memory_of("sqlnul", "ora", &[&source("QA TC NS")]).is_empty());
    assert_eq!(linkage_memory_of("sqlnul-one", "ora", &[&source("QA")]), ["data:MA/Q.QD", "statement:MA//#1"]);
    assert_eq!(linkage_memory_of("sqlnul-program", "mf", &[&source("QA TC NS")]), ["data:MA/Q.QD", "statement:MA//#1"]);
}

/// LKP-172 (HRLHLHCLANU008): a program in another one is in the project only for a CALL which can name it.
#[test]
fn contained_program_of_another_file_hrlhlhclanu008() {
    let outer = |data: &str, call: &str| {
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. OUTER.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}PROCEDURE DIVISION.\n{call}\nSTOP RUN.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. INN.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L PIC X.\nPROCEDURE DIVISION USING L.\nDISPLAY L.\nGOBACK.\nEND PROGRAM INN.\nEND PROGRAM OUTER.\n")
    };
    let main = "IDENTIFICATION DIVISION.\nPROGRAM-ID. MA.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 R.\n05 A PIC X.\n05 D PIC X.\nPROCEDURE DIVISION.\nCALL \"INN\" USING A.\nSTOP RUN.\n";
    assert_eq!(linkage_memory_of("contained-elsewhere", "mf", &[main, &outer("01 B PIC X.\n", "CALL \"INN\" USING B.")]), ["data:MA/R.D", "statement:MA//#1"]);
    assert!(linkage_memory_of("contained-here", "mf", &[&outer("01 Q.\n05 QA PIC X.\n05 QD PIC X.\n", "CALL \"INN\" USING QA.")]).is_empty());
}

/// LKP-179 (HRLHLHCLANU045F004, HRLHLHPDF60E): an address in an argument in a condition is passed on.
#[test]
fn address_in_an_argument_of_a_condition_hrlhlhclanu045f004() {
    let f = "IDENTIFICATION DIVISION.\nFUNCTION-ID. F.\nDATA DIVISION.\nLINKAGE SECTION.\n01 K POINTER.\n01 V PIC 9.\nPROCEDURE DIVISION USING K RETURNING V.\nMOVE 1 TO V.\nGOBACK.\nEND FUNCTION F.\n";
    let main = "IDENTIFICATION DIVISION.\nPROGRAM-ID. MA.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY. FUNCTION F.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 Q.\n05 QA PIC X.\n05 QD PIC X.\nPROCEDURE DIVISION.\nIF F(ADDRESS OF QA) = 1 CONTINUE END-IF.\nSTOP RUN.\nEND PROGRAM MA.\n";
    assert_eq!(linkage_memory_of("address-in-argument", "mf", &[&format!("{f}{main}")]), ["data:MA/Q.QD", "statement:MA//#1"]);
}

/// LKP-174 and 176 (HRLHLHCLANU008): the scope of a contained program for what a CALL gives away, as lint has it, and none for CICS.
#[test]
fn scope_of_contained_programs_hrlhlhclanu008() {
    let head = |name: &str, data: &str, using: &str, body: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\n{data}PROCEDURE DIVISION{using}.\n{body}\nGOBACK.\n");
    let record = "01 IQ.\n05 IA PIC X.\n05 ID1 PIC X.\n";
    let storage = format!("WORKING-STORAGE SECTION.\n{record}");
    let local = "LOCAL-STORAGE SECTION.\n01 LS PIC X.\n";
    let call = "CALL \"INN\" USING IA.";
    let inn = |clause: &str, own: &str, body: &str, inner: &str| head(&format!("INN IS {clause} PROGRAM"), &format!("{own}LINKAGE SECTION.\n01 L PIC X.\n"), " USING L", body) + inner + "END PROGRAM INN.\n";
    let outer = |inner: &str| head("OUTER", "WORKING-STORAGE SECTION.\n01 B PIC X.\n", "", "CALL \"INN\" USING B.") + inner + "END PROGRAM OUTER.\n";
    let deep = head("DEEP", &storage, "", call) + "END PROGRAM DEEP.\n";
    let common = inn("COMMON", "", "DISPLAY L.", "");
    let of = |name: &str, source: String| linkage_memory_of(name, "mf", &[&source]);
    assert!(of("common-beside", outer(&(common.clone() + &head("SIB", &storage, "", call) + "END PROGRAM SIB.\n"))).is_empty());
    assert!(of("common-below", outer(&(common + &head("SIB", "", "", "CONTINUE.") + &deep + "END PROGRAM SIB.\n"))).is_empty());
    assert_eq!(of("common-inside", outer(&inn("COMMON", "", "DISPLAY L.", &deep))), ["data:OUTER/INN/DEEP/IQ.ID1", "statement:OUTER/INN/DEEP//#1"]);
    assert!(of("common-recursive", outer(&inn("COMMON RECURSIVE", local, "DISPLAY L.", &deep))).is_empty());
    let own = format!("LOCAL-STORAGE SECTION.\n{record}");
    assert!(of("recursive", outer(&inn("RECURSIVE", &own, "IF L = \"z\" CALL \"INN\" USING IA END-CALL END-IF.", ""))).is_empty());
    let area = head("INN", "LINKAGE SECTION.\n01 DFHCOMMAREA PIC X.\n", "", "DISPLAY DFHCOMMAREA.") + "END PROGRAM INN.\n";
    for verb in ["LINK", "XCTL"] {
        let linking = head("OUTER", "WORKING-STORAGE SECTION.\n01 R.\n05 A PIC X.\n05 D PIC X.\n", "", &format!("EXEC CICS {verb} PROGRAM(\"INN\") COMMAREA(A) END-EXEC."));
        assert_eq!(of("link-inside", format!("{linking}{area}END PROGRAM OUTER.\n")), ["data:OUTER/R.D", "statement:OUTER//#1"], "{verb}");
        assert!(linkage_memory_of("link-outside", "mf", &[&format!("{linking}END PROGRAM OUTER.\n"), &area]).is_empty(), "{verb}");
    }
}

/// A program for the scope of names: it shows the name of its caller and its own, which is the last part of its id, and then has `body`. The
/// first program of a run is called `MAIN` and shows nothing. `clauses` is what stands behind its name, `inner` the programs in it.
fn named(id: &str, clauses: &str, body: &str, inner: &str) -> String {
    let name = id.rsplit('/').next().unwrap();
    let (linkage, using, shows) = if id == "MAIN" { ("", "", String::new()) } else { ("LINKAGE SECTION.\n01 C PIC X(20).\n", " USING C", format!("DISPLAY C \">{id}\".\n")) };
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}{clauses}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 ME PIC X(20) VALUE \"{id}\".\n{linkage}\
         PROCEDURE DIVISION{using}.\n{shows}{body}\nGOBACK.\n{inner}END PROGRAM {name}.\n"
    )
}

/// The CALL of a program, which shows it where there is none.
fn call(name: &str) -> String {
    format!("CALL {name} USING ME ON EXCEPTION DISPLAY ME \">none\" END-CALL\n")
}

/// Who calls whom in a project of these sources: in the graph and in the output of `run`, each pair as `MAIN>OUTER`. `none` is a program which is not
/// found; `?` stands behind each of several in the graph.
fn who_calls(name: &str, dialect: &str, sources: &[String]) -> (BTreeSet<String>, BTreeSet<String>, Vec<serde_json::Value>) {
    let root: PathBuf = std::env::temp_dir().join(format!("cobaltite-graph-scope-{name}-{dialect}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("cobaltite.toml"), format!("[project]\nname = \"p\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"{dialect}\"\n")).unwrap();
    let files: Vec<PathBuf> = (0..sources.len()).map(|i| root.join(format!("src/s{i}.cbl"))).collect();
    for (file, source) in files.iter().zip(sources) {
        std::fs::write(file, source).unwrap();
    }
    let graph = graph_of(&root, &format!("scope-{name}-{dialect}"));
    let done = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["run", "--format", "free", "--dialect", dialect]).args(&files).output().unwrap();
    let _ = std::fs::remove_dir_all(&root);
    let run = String::from_utf8(done.stdout).unwrap().lines().map(|l| l.replace(' ', "")).collect();
    (pairs(&graph), run, graph)
}

/// The pairs of [`who_calls`] in a graph. PASSES has the same ones, there and back, for each CALL which goes to a program.
fn pairs(graph: &[serde_json::Value]) -> BTreeSet<String> {
    let text = |v: &serde_json::Value| v.as_str().unwrap().to_string();
    let caller = |statement: &str| statement.strip_prefix("statement:").unwrap().split_once("//").unwrap().0.to_string();
    let (mut out, mut joined) = (BTreeSet::new(), BTreeSet::new());
    for v in graph {
        if v["label"] == "CALLS" {
            let (from, to) = (caller(&text(&v["start"]["id"])), text(&v["end"]["id"]));
            let several = if v["properties"]["ambiguous"] == true { "?" } else { "" };
            if let (Some(to), true) = (to.strip_prefix("program:"), v["properties"]["via"] == "call") {
                joined.insert((from.clone(), to.to_string()));
            }
            out.insert(format!("{from}>{}{several}", to.strip_prefix("program:").unwrap_or(&to)));
        } else if v["properties"]["unknown"].as_array().is_some_and(|u| u.iter().any(|r| r == "not-found")) {
            out.insert(format!("{}>none", caller(&text(&v["id"]))));
        }
    }
    let program = |v: &serde_json::Value| text(v).strip_prefix("data:").unwrap().rsplit_once('/').unwrap().0.to_string();
    let (mut there, mut back) = (BTreeSet::new(), BTreeSet::new());
    for v in graph.iter().filter(|v| v["label"] == "PASSES") {
        let (from, to) = (program(&v["start"]["id"]), program(&v["end"]["id"]));
        if v["properties"]["back"] == true { back.insert((to, from)) } else { there.insert((from, to)) };
    }
    assert_eq!((&there, &back), (&joined, &joined));
    out
}

fn set_of(pairs: &str) -> BTreeSet<String> {
    pairs.split_whitespace().map(str::to_string).collect()
}

/// GRF-095 to 097 (HRLHLHCLANU008, HRLHLHPDF804; Enterprise COBOL 6.4 Language Reference, pp. 86, 87): a program in another one is not called from a separate file, with COMMON neither; its container calls
/// it, not the separate one of its name. What is not found is a `Program` with `found: false`.
#[test]
fn calls_of_a_program_in_another_file_hrlhlhclanu008_hrlhlhpdf804() {
    let main = named("MAIN", "", &(call("\"INN\"") + &call("\"OUTER\"")), "");
    for dialect in ["mf", "ibm", "gc"] {
        for clauses in ["", " IS COMMON"] {
            let outer = named("OUTER", "", &call("\"INN\""), &named("OUTER/INN", clauses, "", ""));
            let (graph, run, all) = who_calls("elsewhere", dialect, &[main.clone(), outer.clone()]);
            let expected = set_of("MAIN>none MAIN>OUTER OUTER>OUTER/INN");
            assert_eq!((&graph, &run), (&expected, &expected), "{dialect}{clauses}");
            let missing: Vec<&serde_json::Value> = all.iter().filter(|v| v["properties"]["found"] == false).collect();
            assert!(missing.len() == 1 && missing[0]["id"] == "program:INN" && missing[0]["properties"]["name"] == "INN", "{dialect}{clauses}: {missing:?}");

            let (graph, run, all) = who_calls("beside", dialect, &[main.clone(), outer, named("INN", "", "", "")]);
            let expected = set_of("MAIN>INN MAIN>OUTER OUTER>OUTER/INN");
            assert_eq!((&graph, &run), (&expected, &expected), "{dialect}{clauses}");
            assert!(!all.iter().any(|v| v["properties"]["found"] == false), "{dialect}{clauses}");
        }
    }
}

/// GRF-098 (HRLHLHCLANU008): of two programs OUTER, in two files or in one, each calls its own INN. GRF-101: two separate programs INN are both told, as
/// the source does not tell which is loaded; of two in one program `run` calls neither.
#[test]
fn calls_with_programs_of_one_name_hrlhlhclanu008() {
    let outer = || named("OUTER", "", &call("\"INN\""), &named("OUTER/INN", "", "", ""));
    for dialect in ["mf", "ibm", "gc"] {
        let (graph, ..) = who_calls("twice", dialect, &[outer(), outer()]);
        assert_eq!(graph, set_of("OUTER@src/s0.cbl>OUTER@src/s0.cbl/INN OUTER@src/s1.cbl>OUTER@src/s1.cbl/INN"), "{dialect}");
        let (graph, ..) = who_calls("in-one-file", dialect, &[outer() + &outer()]);
        assert_eq!(graph, set_of("OUTER>OUTER/INN OUTER~2>OUTER~2/INN"), "{dialect}");
        let inn = || named("INN", "", "", "");
        let (graph, ..) = who_calls("separate", dialect, &[named("MAIN", "", &call("\"INN\""), ""), inn(), inn()]);
        assert_eq!(graph, set_of("MAIN>INN@src/s1.cbl? MAIN>INN@src/s2.cbl?"), "{dialect}");
    }
    let both = named("OUTER/INN", "", "", "").repeat(2);
    let (graph, run, _) = who_calls("in-one-program", "mf", &[named("MAIN", "", &call("\"OUTER\""), ""), named("OUTER", "", &call("\"INN\""), &both), named("INN", "", "", "")]);
    assert_eq!((graph, run), (set_of("MAIN>OUTER OUTER>OUTER/INN? OUTER>OUTER/INN~2?"), set_of("MAIN>OUTER")));
}

/// GRF-099 (HRLHLHCLANU008, HRLHLHPDF804; Enterprise COBOL 6.4 Language Reference, pp. 86, 87): beside INN and below its neighbour it is called only with COMMON; else the separate one is, or none. The one of
/// the nearest program around the caller is called, also where one further out has COMMON; IBM has no two programs of one name in one separate program
/// (p. 86), and the graph does as `run`.
#[test]
fn calls_beside_a_contained_program_hrlhlhclanu008_hrlhlhpdf804() {
    let main = named("MAIN", "", &call("\"OUTER\""), "");
    let inn = || named("INN", "", "", "");
    for dialect in ["mf", "ibm", "gc"] {
        let outer = |clauses: &str| {
            let below = named("OUTER/SIB/LOW", "", &call("\"INN\""), "");
            let beside = named("OUTER/SIB", "", &(call("\"INN\"") + &call("\"LOW\"")), &below);
            named("OUTER", "", &call("\"SIB\""), &(named("OUTER/INN", clauses, "", "") + &beside))
        };
        let rest = "MAIN>OUTER OUTER>OUTER/SIB OUTER/SIB>OUTER/SIB/LOW";
        for (name, sources, found) in [
            ("common", vec![main.clone(), outer(" IS COMMON"), inn()], "OUTER/INN"),
            ("not-common", vec![main.clone(), outer(""), inn()], "INN"),
            ("nothing", vec![main.clone(), outer("")], "none"),
        ] {
            let (graph, run, _) = who_calls(name, dialect, &sources);
            let expected = set_of(&format!("{rest} OUTER/SIB>{found} OUTER/SIB/LOW>{found}"));
            assert_eq!((&graph, &run), (&expected, &expected), "{dialect} {name}");
        }
        let near = named("OUTER/SIB", "", &(call("\"INN\"") + &call("\"LOW\"")), &(named("OUTER/SIB/INN", " IS COMMON", "", "") + &named("OUTER/SIB/LOW", "", &call("\"INN\""), "")));
        let outer = named("OUTER", "", &(call("\"SIB\"") + &call("\"INN\"")), &(named("OUTER/INN", " IS COMMON", "", "") + &near));
        let (graph, run, _) = who_calls("nearest", dialect, &[main.clone(), outer, inn()]);
        let expected = set_of(&format!("{rest} OUTER>OUTER/INN OUTER/SIB>OUTER/SIB/INN OUTER/SIB/LOW>OUTER/SIB/INN"));
        assert_eq!((&graph, &run), (&expected, &expected), "{dialect} nearest");
    }
}

/// GRF-100 (HRLHLHCLANU008): INN itself names INN only if it is recursive, and DEEP in it only if INN has COMMON too; else they call the separate one.
/// [MF] LOCAL-STORAGE makes it recursive. For IBM a contained program cannot be recursive (Enterprise COBOL 6.4 Language Reference, p. 102): with
/// RECURSIVE the graph does as `run`, and without it p. 86 bars INN and DEEP from the name. GnuCOBOL finds it always (measured with cobc 3.2), and `run` then ends, as it is not recursive.
#[test]
fn calls_from_inside_a_contained_program_hrlhlhclanu008() {
    let body = format!("IF C NOT = \"OUTER/INN\" AND C NOT = \"OUTER/INN/DEEP\"\n{}{}END-IF.", call("\"INN\""), call("\"DEEP\""));
    let sources = |clauses: &str, storage: &str| {
        let inn = named("OUTER/INN", clauses, &body, &named("OUTER/INN/DEEP", "", &call("\"INN\""), "")).replacen("LINKAGE SECTION.", &format!("{storage}LINKAGE SECTION."), 1);
        [named("MAIN", "", &call("\"OUTER\""), ""), named("OUTER", "", &call("\"INN\""), &inn), named("INN", "", "", "")]
    };
    let local = "LOCAL-STORAGE SECTION.\n01 LS PIC X.\n";
    let rest = "MAIN>OUTER OUTER>OUTER/INN OUTER/INN>OUTER/INN/DEEP";
    for (n, (dialect, clauses, storage, of_itself, of_deep)) in [
        ("mf", "", "", "INN", "INN"),
        ("mf", " IS COMMON", "", "INN", "INN"),
        ("mf", "", local, "OUTER/INN", "INN"),
        ("mf", " IS COMMON", local, "OUTER/INN", "OUTER/INN"),
        ("ibm", "", "", "INN", "INN"),
        ("ibm", " IS COMMON", "", "INN", "INN"),
        ("ibm", " IS RECURSIVE", "", "OUTER/INN", "INN"),
        ("ibm", " IS COMMON RECURSIVE", "", "OUTER/INN", "OUTER/INN"),
    ]
    .into_iter()
    .enumerate()
    {
        let (graph, run, _) = who_calls(&format!("inside-{n}"), dialect, &sources(clauses, storage));
        let expected = set_of(&format!("{rest} OUTER/INN>{of_itself} OUTER/INN/DEEP>{of_deep}"));
        assert_eq!((&graph, &run), (&expected, &expected), "{dialect}{clauses} {storage}");
    }
    for (clauses, of_deep) in [("", "INN"), (" IS COMMON", "OUTER/INN")] {
        let (graph, run, _) = who_calls("inside", "gc", &sources(clauses, ""));
        assert_eq!(graph, set_of(&format!("{rest} OUTER/INN>OUTER/INN OUTER/INN/DEEP>{of_deep}")), "{clauses}");
        assert_eq!(run, set_of("MAIN>OUTER OUTER>OUTER/INN"), "{clauses}");
    }
}

/// GRF-102 (HRLHLHCLANU008): LINK and XCTL do not go to a contained program, with COMMON neither, from its container neither; a separate one is reached.
#[test]
fn cics_does_not_know_contained_programs_hrlhlhclanu008() {
    for verb in ["LINK", "XCTL"] {
        let link = format!("EXEC CICS {verb} PROGRAM(\"INN\") END-EXEC.");
        let sources = [named("MAIN", "", &link, ""), named("OUTER", "", &link, &named("OUTER/INN", " IS COMMON", "", ""))];
        assert_eq!(who_calls("cics", "mf", &sources).0, set_of("MAIN>none OUTER>none"), "{verb}");
        let [main, outer] = sources;
        assert_eq!(who_calls("cics-separate", "mf", &[main, outer, named("INN", "", "", "").replace(" USING C", "")]).0, set_of("MAIN>INN OUTER>INN"), "{verb}");
    }
}

/// GRF-109 (HRLHLHCLANU008): a separate program can be named by what is in it. Enterprise COBOL bars that (6.4 Language Reference, p. 86), and has no
/// contained programs in a recursive one (p. 102): there the graph does as `run`.
#[test]
fn calls_of_the_separate_program_around_hrlhlhclanu008() {
    for (dialect, clauses, storage) in [("mf", "", "LOCAL-STORAGE SECTION.\n01 LS PIC X.\n"), ("ibm", " IS RECURSIVE", "")] {
        let body = format!("IF C NOT = \"OUTER/INN\"\n{}END-IF.", call("\"INN\""));
        let outer = named("OUTER", clauses, &body, &named("OUTER/INN", "", &call("\"OUTER\""), "")).replacen("LINKAGE SECTION.", &format!("{storage}LINKAGE SECTION."), 1);
        let (graph, run, _) = who_calls("around", dialect, &[named("MAIN", "", &call("\"OUTER\""), ""), outer]);
        let expected = set_of("MAIN>OUTER OUTER>OUTER/INN OUTER/INN>OUTER");
        assert_eq!((&graph, &run), (&expected, &expected), "{dialect}");
    }
}

/// GRF-110 (ours: as `cobaltite run`; HRLHLHPDF804 allows both names in a CALL and the pages give no order): [MF] a separate program is called before an ENTRY of its name in another one, in each order of the files; two
/// ENTRY of the name beside it do not make it ambiguous. For IBM and GnuCOBOL, whose ENTRY `run` does not have, each is told.
#[test]
fn calls_of_a_program_before_an_entry_as_run() {
    let main = named("MAIN", "", &(call("\"SUBP\"") + &call("\"INN\"")), "");
    let entry = |name: &str| named(name, "", &format!("GOBACK.\nENTRY \"INN\" USING C.\nDISPLAY C \">{name}/ENTRY\"."), "");
    let inn = || named("INN", "", "", "");
    let expected = set_of("MAIN>SUBP MAIN>INN");
    for (n, sources) in [vec![main.clone(), inn(), entry("SUBP")], vec![main.clone(), entry("SUBP"), inn()], vec![main, entry("SUBP"), entry("SUBQ"), inn()]].iter().enumerate() {
        let (graph, run, _) = who_calls(&format!("before-entry-{n}"), "mf", sources);
        assert_eq!((&graph, &run), (&expected, &expected), "{n}");
        for dialect in ["ibm", "gc"] {
            let of_entries = if n < 2 { "MAIN>SUBP?" } else { "MAIN>SUBP? MAIN>SUBQ?" };
            assert_eq!(who_calls(&format!("before-entry-{n}"), dialect, sources).0, set_of(&format!("MAIN>SUBP MAIN>INN? {of_entries}")), "{dialect} {n}");
        }
    }
}

/// GRF-111 (HRCDRHCDIR1R; the order of a program and an ENTRY as `cobaltite run`): [MF] where the letters of a name count, a program INN does not hide
/// the ENTRY "inn" from CALL "inn", which `run` takes, and so does the graph. It tells both where the letters are not known: a name in an item, and a
/// PROGRAM-ID without quotation marks. With NOCASE it is INN alone.
#[test]
fn letters_of_a_program_and_an_entry_hrcdrhcdir1r() {
    let quoted = |directive: &str, id: &str, name: &str, source: String| format!("$set {directive}\n{}", source.replace(&format!("PROGRAM {id}."), &format!("PROGRAM {name}.")).replace(&format!("PROGRAM-ID. {id}."), &format!("PROGRAM-ID. {name}.")));
    let main = |directive: &str, second: &str| quoted(directive, "MAIN", "\"MAIN\"", named("MAIN", "", &(call("\"subp\"") + second), ""));
    let inn = |directive: &str, name: &str| quoted(directive, "INN", name, named("INN", "", "", ""));
    let entry = |directive: &str, name: &str| {
        let body = format!("GOBACK.\nENTRY \"{name}\" USING C.\nDISPLAY C \">SUBP/ENTRY\".");
        quoted(directive, "SUBP", "\"subp\"", named("SUBP", "", &body, ""))
    };
    let only = "MAIN>SUBP MAIN>INN";
    let (of_entry, of_program) = ("MAIN>SUBP MAIN>SUBP/ENTRY", "MAIN>SUBP MAIN>INN");
    let item = "MOVE \"inn\" TO PN\nCALL PN USING ME ON EXCEPTION DISPLAY ME \">none\" END-CALL\n";
    let with_item = |source: String| source.replacen("01 ME ", "01 PN PIC X(8).\n01 ME ", 1);
    for (name, sources, graph, run) in [
        ("case", [main("case", &call("\"inn\"")), inn("case", "\"INN\""), entry("case", "inn")], "MAIN>SUBP", Some(of_entry)),
        ("case-written", [main("case", &call("\"INN\"")), inn("case", "\"INN\""), entry("case", "inn")], only, Some(of_program)),
        ("case-item", [with_item(main("case", item)), inn("case", "\"INN\""), entry("case", "inn")], "MAIN>SUBP", Some(of_entry)),
        ("nocase", [main("nocase", &call("\"inn\"")), inn("nocase", "\"INN\""), entry("nocase", "inn")], only, Some(of_program)),
        ("nocase-caller", [main("nocase", &call("\"inn\"")), inn("case", "\"inn\""), entry("nocase", "inn")], "MAIN>SUBP", Some(of_entry)),
        ("lower", [main("case fold-call-name\"lower\"", &call("\"INN\"")), inn("case fold-call-name\"lower\"", "\"INN\""), entry("case fold-call-name\"lower\"", "inn")], only, Some(of_program)),
        // The word Inn without quotation marks is Inn: it finds the program Inn, not the ENTRY of another program.
        ("case-word", [main("case", &call("\"Inn\"")), inn("case", "Inn"), entry("case", "Inn")], only, Some(of_program)),
        ("case-item-word", [with_item(main("case", item)), inn("case", "Inn"), entry("case", "inn")], "MAIN>SUBP", Some(of_entry)),
    ] {
        let (found, shown, _) = who_calls(&format!("letters-{name}"), "mf", &sources);
        assert_eq!(found, set_of(graph), "{name}");
        if let Some(run) = run {
            assert_eq!(shown, set_of(run), "{name}");
        }
    }
}

/// CALLS-1334, GRF-116 and 117 (HRCDRHCDIR1R, HRLHLHCLANU005, HRCDRHCDIR3F, HRLHLHPDFX02): [MF] a CALL has CALLS and PASSES to the separate program or ENTRY
/// which `run` calls by the letters of its name, and to no other: what is not found is `missing:SUB` beside `program:SUB`. An open name (UCA082) counts
/// by either reading, and what the two readings find is ambiguous. Each line: the directives and the statement of MAIN, those and the names of the
/// other programs (`e` with an ENTRY "e"), the graph, and `run`, None where that ends with UCA082.
#[test]
fn letters_of_separate_programs_hrcdrhcdir1r_hrlhlhclanu005_hrcdrhcdir3f_hrlhlhpdfx02() {
    let file = |directive: &str, source: String| format!("$set {directive}\n{source}");
    let quoted = |source: String, id: &str, name: &str, end: &str| source.replace(&format!("PROGRAM-ID. {id}."), &format!("PROGRAM-ID. {name}.")).replace(&format!("END PROGRAM {id}."), &format!("END PROGRAM {end}."));
    let (upper, lower) = ("case fold-call-name\"upper\"", "case fold-call-name\"lower\"");
    let (first, second) = ("MAIN>SUB@src/s1.cbl", "MAIN>SUB@src/s2.cbl");
    let small = [("case", "\"sub\"")];
    let two = [("case", "\"sub\""), ("case", "\"SUB\"")];
    let open_and_capitals = [("case", "sub"), ("case", "\"SUB\"")];
    let (in_upper, in_lower) = ([(upper, "\"sub\"")], [(lower, "\"sub\"")]);
    let lines: Vec<(&str, &str, &[(&str, &str)], &str, Option<&str>)> = vec![
        ("case", "\"SUB\"", &small, "MAIN>none", Some("MAIN>none")),
        ("case", "\"sub\"", &small, "MAIN>SUB", Some("MAIN>SUB")),
        ("case", "\"sub\"", &two, first, Some(first)),
        ("case", "\"SUB\"", &two, second, Some(second)),
        ("case", "\"Sub\"", &two, "MAIN>none", Some("MAIN>none")),
        ("case", "\"E\"", &[("case", "e")], "MAIN>E MAIN>none", Some("MAIN>E MAIN>none")),
        ("case", "\"e\"", &[("case", "e")], "MAIN>E", Some("MAIN>E MAIN>E/ENTRY")),
        ("nocase", "\"sub\"", &small, "MAIN>none", Some("MAIN>none")),
        ("case", "\"sub\"", &[("nocase", "\"sub\"")], "MAIN>none", Some("MAIN>none")),
        ("case", "\"SUB\"", &[("nocase", "\"sub\"")], "MAIN>SUB", Some("MAIN>SUB")),
        ("nocase", "\"Sub\"", &[("nocase", "\"sub\"")], "MAIN>SUB", Some("MAIN>SUB")),
        (upper, "\"SUB\"", &in_upper, "MAIN>SUB", Some("MAIN>SUB")),
        (lower, "\"SUB\"", &in_lower, "MAIN>SUB", Some("MAIN>SUB")),
        ("fold-call-name\"lower\"", "\"SUB\"", &[("nocase", "\"sub\"")], "MAIN>none", Some("MAIN>none")),
        ("case", "Z\"SUB\"", &small, "MAIN>none", Some("MAIN>none")),
        ("case", "X\"737562\"", &small, "MAIN>SUB", Some("MAIN>SUB")),
        ("case", "\"SUB\"", &[("case", "SUB AS \"sub\"")], "MAIN>none", Some("MAIN>none")),
        ("case", "\"sub\"", &[("case", "SUB AS \"sub\"")], "MAIN>SUB", Some("MAIN>SUB")),
        // GRF-117: with CASE the names are as written; CALL "SUB" joins a quoted "SUB" when it is there.
        ("case", "\"sub\"", &[("case", "sub")], "MAIN>SUB", Some("MAIN>SUB")),
        ("case", "\"SUB\"", &[("case", "sub")], "MAIN>none", Some("MAIN>none")),
        ("case", "\"sUb\"", &[("case", "Sub")], "MAIN>none", Some("MAIN>none")),
        ("case", "\"SUB\"", &open_and_capitals, second, Some(second)),
        ("case", "\"sub\"", &open_and_capitals, first, Some(first)),
    ];
    for (n, (directive, name, others, graph, run)) in lines.into_iter().enumerate() {
        let before = if others[0].1 == "e" { call("\"p\"") } else { String::new() };
        let main = quoted(named("MAIN", "", &(before + &call(name)), ""), "MAIN", "\"MAIN\"", "\"MAIN\"");
        let other = |(k, (directive, name)): (usize, &(&str, &str))| match *name {
            "e" => {
                let source = named("E", "", "GOBACK.\nENTRY \"e\" USING C.\nDISPLAY C \">E/ENTRY\".", "");
                file(directive, quoted(source, "E", "\"p\"", "\"p\""))
            }
            _ => {
                let id = if others.len() > 1 { format!("\">SUB@src/s{}.cbl\"", k + 1) } else { "\">SUB\"".to_string() };
                file(directive, quoted(named("SUB", "", "", ""), "SUB", name, name.split(" AS ").next().unwrap()).replace("\">SUB\"", &id))
            }
        };
        let sources: Vec<String> = [file(directive, main)].into_iter().chain(others.iter().enumerate().map(other)).collect();
        let (found, shown, all) = who_calls(&format!("separate-{n}"), "mf", &sources);
        let graph = graph.replace("MAIN>E", "MAIN>P");
        assert_eq!(found, set_of(&graph), "{n}: {directive} {name} {others:?}");
        if let Some(run) = run {
            assert_eq!(shown, set_of(run), "{n}: {directive} {name} {others:?}");
        }
        if graph == "MAIN>none" && others.len() == 1 && name.to_uppercase().contains("\"SUB\"") {
            let is_found = |id: &str| all.iter().find(|v| v["id"] == id).map(|v| v["properties"]["found"] != false);
            assert_eq!((is_found("program:SUB"), is_found("missing:SUB")), (Some(true), Some(false)), "{n}");
        }
    }
}

/// GRF-116 (HRLHLHCLANU005, HRLHLHPDF902): [MF] with CASE a program "sub" has an ENTRY "SUB": each CALL enters where `run` does, and passes to the parameter there.
#[test]
fn entry_with_the_name_of_its_program_in_other_letters_hrlhlhclanu005_hrlhlhpdf902() {
    let main = "$set case\nIDENTIFICATION DIVISION.\nPROGRAM-ID. \"MAIN\".\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X VALUE \"a\".\n01 B PIC X VALUE \"b\".\nPROCEDURE DIVISION.\nCALL \"sub\" USING A.\nCALL \"SUB\" USING B.\nSTOP RUN.\n";
    let sub = "$set case\nIDENTIFICATION DIVISION.\nPROGRAM-ID. \"sub\".\nDATA DIVISION.\nLINKAGE SECTION.\n01 P PIC X.\n01 E PIC X.\nPROCEDURE DIVISION USING P.\nDISPLAY \"P\" P.\nGOBACK.\nENTRY \"SUB\" USING E.\nDISPLAY \"E\" E.\nGOBACK.\n";
    let (_, run, graph) = who_calls("own-entry", "mf", &[main.to_string(), sub.to_string()]);
    assert_eq!(run, set_of("Pa Eb"));
    let passes: BTreeSet<String> = graph.iter().filter(|v| v["label"] == "PASSES" && v["properties"]["back"] != true).map(|v| format!("{}>{}", v["start"]["id"].as_str().unwrap(), v["end"]["id"].as_str().unwrap())).collect();
    assert_eq!(passes, set_of("data:MAIN/A>data:SUB/P data:MAIN/B>data:SUB/E"));
    assert!(graph.iter().filter(|v| v["label"] == "CALLS").all(|v| v["properties"]["ambiguous"] != true));
}

/// GRF-118 and 119: what the graph joins in any letters. [MF] A name in an item with CASE, whose letters it does not know, which `run` does not find; CICS LINK
/// with CASE, as CICS finds a program in any letters; and the names of GnuCOBOL, whose letters count for `run`.
#[test]
fn letters_which_the_graph_does_not_count_hrcdrhcdir1r() {
    let case = |source: String, id: &str, name: &str| format!("$set case\n{}", source.replace(&format!("PROGRAM {id}."), &format!("PROGRAM {name}.")).replace(&format!("PROGRAM-ID. {id}."), &format!("PROGRAM-ID. {name}.")));
    let sub = || case(named("SUB", "", "", ""), "SUB", "\"sub\"");
    let main = named("MAIN", "", &call("PN"), "").replacen("01 ME ", "01 PN PIC X(8) VALUE \"SUB\".\n01 ME ", 1);
    let (graph, run, _) = who_calls("letters-item", "mf", &[case(main, "MAIN", "\"MAIN\""), sub()]);
    assert_eq!((graph, run), (set_of("MAIN>none"), set_of("MAIN>none")));
    let main = named("MAIN", "", "EXEC CICS LINK PROGRAM(\"SUB\") END-EXEC.\n", "");
    let root: PathBuf = std::env::temp_dir().join(format!("cobaltite-graph-letters-link-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("cobaltite.toml"), "[project]\nname = \"p\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n").unwrap();
    std::fs::write(root.join("src/m.cbl"), case(main, "MAIN", "\"MAIN\"")).unwrap();
    std::fs::write(root.join("src/s.cbl"), sub()).unwrap();
    assert_eq!(pairs(&graph_of(&root, "letters-link")), set_of("MAIN>SUB"));
    let _ = std::fs::remove_dir_all(&root);
    let sub = named("SUB", "", "", "").replace("PROGRAM-ID. SUB.", "PROGRAM-ID. \"sub\".").replace("END PROGRAM SUB.", "END PROGRAM \"sub\".");
    let (graph, run, _) = who_calls("letters-gnucobol", "gc", &[named("MAIN", "", &call("\"SUB\""), ""), sub]);
    assert_eq!((graph, run), (set_of("MAIN>SUB"), set_of("MAIN>none")));
}

/// GRF-120 (HRCDRHCDIR1R, HRLHLHEXAM04): [MF] with CASE a program "cbl_toupper" does not get what a CALL of CBL_TOUPPER passes: the routine stays in its
/// argument, so nothing is told of the item beside it. A program with the letters of the CALL gets the storage.
#[test]
fn routine_beside_a_program_in_other_letters_hrcdrhcdir1r_hrlhlhexam04() {
    let main = "$set case\nIDENTIFICATION DIVISION.\nPROGRAM-ID. \"MA\".\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 R.\n05 A PIC X.\n05 D PIC X.\nPROCEDURE DIVISION.\nCALL \"CBL_TOUPPER\" USING A BY VALUE 1.\nCALL \"GONE\".\nSTOP RUN.\n";
    let own = |name: &str| format!("$set case\nIDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nPROCEDURE DIVISION.\nGOBACK.\nEND PROGRAM {name}.\n");
    assert!(linkage_memory_of("routine-small", "mf", &[main, &own("\"cbl_toupper\"")]).is_empty());
    assert_eq!(linkage_memory_of("routine-capitals", "mf", &[main, &own("\"CBL_TOUPPER\"")]), ["data:MA/R.D", "statement:MA//#1"]);
    // The unquoted PROGRAM-ID cbl_toupper has the name cbl_toupper: CALL "CBL_TOUPPER" stays at the routine.
    assert!(linkage_memory_of("routine-open", "mf", &[main, &own("cbl_toupper")]).is_empty());
}

/// GRF-103 (HRLHLHCLANU008; Enterprise COBOL 6.4 Language Reference, pp. 86, 87): of the two names in an item one cannot be named, the other one is joined; the container reaches both.
#[test]
fn calls_by_an_item_with_two_names_hrlhlhclanu008() {
    let both = "PERFORM 2 TIMES\nCALL PN USING ME ON EXCEPTION DISPLAY ME \">none\" END-CALL\nMOVE \"SUBP\" TO PN\nEND-PERFORM.\n";
    let with_item = |source: String| source.replacen("01 ME ", "01 PN PIC X(8) VALUE \"INN\".\n01 ME ", 1);
    let main = with_item(named("MAIN", "", &format!("{both}{}", call("\"OUTER\"")), ""));
    let outer = with_item(named("OUTER", "", both, &named("OUTER/INN", "", "", "")));
    for dialect in ["mf", "ibm", "gc"] {
        let (graph, run, _) = who_calls("item", dialect, &[main.clone(), outer.clone(), named("SUBP", "", "", "")]);
        let expected = set_of("MAIN>none MAIN>SUBP MAIN>OUTER OUTER>OUTER/INN OUTER>SUBP");
        assert_eq!((&graph, &run), (&expected, &expected), "{dialect}");
    }
}

/// GRF-105 (HRLHLHCLANU008): a contained program with the name of a routine of the library does not hide the routine from the other programs, which `run`
/// calls there too. GRF-106: nor does it the ENTRY of its name in another program, which a CALL can name (HRLHLHPDF902). Its
/// container gets the contained one, as `cobaltite run` does: the pages give no order of a program and an ENTRY.
#[test]
fn routines_and_entries_with_the_name_of_a_contained_program_hrlhlhclanu008_hrlhlhpdf902() {
    let upper = |more: &str| format!("CALL \"CBL_TOUPPER\" USING ME{more}.\nDISPLAY ME.\n");
    let main = named("MAIN", "", &(upper(" BY VALUE 20") + &call("\"OUTER\"")), "").replacen("\"MAIN\"", "\"main\"", 1);
    let outer = named("OUTER", "", &upper("").replace("DISPLAY ME.\n", ""), &named("OUTER/CBL_TOUPPER", "", "", ""));
    let (graph, run, _) = who_calls("routine", "mf", &[main, outer]);
    assert_eq!(graph, set_of("MAIN>routine:CBL_TOUPPER MAIN>OUTER OUTER>OUTER/CBL_TOUPPER"));
    assert_eq!(run, set_of("MAIN MAIN>OUTER OUTER>OUTER/CBL_TOUPPER"));

    // [MF] A routine which stays in its argument gives nothing away; a program of its name does, where the CALL gets to it.
    let main = "IDENTIFICATION DIVISION.\nPROGRAM-ID. MA.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 R.\n05 A PIC X.\n05 D PIC X.\nPROCEDURE DIVISION.\nCALL \"CBL_TOUPPER\" USING A BY VALUE 1.\nCALL \"GONE\".\nSTOP RUN.\n";
    let own = "IDENTIFICATION DIVISION.\nPROGRAM-ID. CBL_TOUPPER.\nPROCEDURE DIVISION.\nGOBACK.\nEND PROGRAM CBL_TOUPPER.\n";
    let around = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. OUTER.\nPROCEDURE DIVISION.\nGOBACK.\n{own}END PROGRAM OUTER.\n");
    assert!(linkage_memory_of("routine-contained", "mf", &[main, &around]).is_empty());
    assert_eq!(linkage_memory_of("routine-separate", "mf", &[main, own]), ["data:MA/R.D", "statement:MA//#1"]);
    // cobc 3.2 calls its own routine, whatever program has the name.
    let sleeps = "CALL \"C$SLEEP\" USING ME.";
    let sources = [named("MAIN", "", sleeps, ""), named("OUTER", "", sleeps, &named("OUTER/C$SLEEP", "", "", "").replace("C$SLEEP.\n", "\"C$SLEEP\".\n"))];
    assert_eq!(who_calls("routine", "gc", &sources).0, set_of("MAIN>routine:C$SLEEP OUTER>routine:C$SLEEP"));

    let main = named("MAIN", "", &(call("\"SUBP\"") + &call("\"INN\"") + &call("\"OUTER\"")), "");
    let outer = named("OUTER", "", &call("\"INN\""), &named("OUTER/INN", "", "", ""));
    let entry = named("SUBP", "", "GOBACK.\nENTRY \"INN\" USING C.\nDISPLAY C \">SUBP\".", "");
    let (graph, run, _) = who_calls("entry", "mf", &[main, outer, entry]);
    let expected = set_of("MAIN>SUBP MAIN>OUTER OUTER>OUTER/INN");
    assert_eq!((&graph, &run), (&expected, &expected));
}

/// LKP-181 (HRLHLHCLANU045F009, HRLHLHPDF402): a method in an expression gets the item and is a reason; the parentheses of CUSTOM-ATTRIBUTE in
/// a data entry are neither.
#[test]
fn method_in_an_expression_hrlhlhclanu045f009_hrlhlhpdf402() {
    let main = "IDENTIFICATION DIVISION.\nPROGRAM-ID. MA.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nCLASS-CONTROL. Thing IS CLASS \"thing\".\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 Q.\n05 QA PIC X.\n05 QD PIC X.\n01 W PIC X.\nPROCEDURE DIVISION.\nMOVE Thing::\"go\"(QA) TO W.\nSTOP RUN.\n";
    assert_eq!(linkage_memory_of("method-in-expression", "mf", &[main]), ["data:MA/Q.QD", "statement:MA//#1"]);
    let main = "IDENTIFICATION DIVISION.\nPROGRAM-ID. MA.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 R.\n05 A PIC X.\n05 D PIC X.\n01 W PIC X CUSTOM-ATTRIBUTE IS X(\"k\").\nPROCEDURE DIVISION.\nCALL \"S\" USING A.\nSTOP RUN.\n";
    let s = "IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L PIC X.\nPROCEDURE DIVISION USING L.\nDISPLAY L.\nGOBACK.\n";
    assert!(linkage_memory_of("attribute", "mf", &[main, s]).is_empty());
}

/// Fujitsu (NetCOBOL V11.1 Language Reference, 2.3.12 and p. 265) and Hitachi (3021-3-602-50, 17.1) too: a CALL without RETURNING sets
/// RETURN-CODE. The register is in the graph as an item without a place, and only of a program which names it.
#[test]
fn return_code_of_a_call_3021_3_602_50() {
    for dialect in ["fujitsu", "hitachi", "mf"] {
        let root: PathBuf = std::env::temp_dir().join(format!("cobaltite-graph-return-code-{dialect}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("src")).unwrap();
        std::fs::write(root.join("cobaltite.toml"), format!("[project]\nname = \"p\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"{dialect}\"\n")).unwrap();
        let program = |name: &str, code: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC S9(9) COMP-5.\nPROCEDURE DIVISION.\n{code}\nEXIT PROGRAM.\n");
        std::fs::write(root.join("src/ma.cbl"), program("MA", "MOVE 1 TO RETURN-CODE. CALL \"SUBX\". MOVE RETURN-CODE TO X. CALL \"SUBX\" RETURNING X. MOVE RETURN-CODE TO X.")).unwrap();
        std::fs::write(root.join("src/mb.cbl"), program("MB", "CALL \"SUBX\". MOVE 1 TO X.")).unwrap();
        let graph = graph_of(&root, &format!("return-code-{dialect}"));
        let _ = std::fs::remove_dir_all(&root);
        let of = &found(&graph)["MA"];
        let set = |names: &[&str]| names.iter().map(|n| n.to_string()).collect::<BTreeSet<_>>();
        assert_eq!((&of.reach["3:RETURN-CODE"], &of.reach["5:RETURN-CODE"]), (&set(&["2"]), &set(&["2"])), "{dialect}");
        let register = graph.iter().find(|v| v["id"] == "data:MA/RETURN-CODE").unwrap();
        assert_eq!(register["properties"]["special_register"], true, "{dialect}");
        assert!(["line", "level", "section", "offset"].iter().all(|p| register["properties"].get(p).is_none()), "{dialect}: {register}");
        assert!(!graph.iter().any(|v| v["id"] == "data:MB/RETURN-CODE"), "{dialect}");
    }
}

/// A value handed on between two files (HRLHLHCLANU020, HRLHLHPDF804): the CALL and the program tell it, and the program has no item for a
/// register which it does not name; the other one has it, and its GOBACK reads it. With GIVING nothing is handed on.
#[test]
fn return_code_handed_on_to_another_file_hrlhlhclanu020_hrlhlhpdf804() {
    let root: PathBuf = std::env::temp_dir().join(format!("cobaltite-graph-handed-on-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::copy(cases().join("mf/cobaltite.toml"), root.join("cobaltite.toml")).unwrap();
    let program = |name: &str, code: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC S9(9) COMP-5.\nPROCEDURE DIVISION.\n{code}\n");
    std::fs::write(root.join("src/ma.cbl"), program("MA", "CALL \"SUBX\". STOP RUN.")).unwrap();
    std::fs::write(root.join("src/mb.cbl"), program("MB", "CALL \"SUBX\" GIVING A. STOP RUN.")).unwrap();
    std::fs::write(root.join("src/subx.cbl"), program("SUBX", "MOVE 8 TO RETURN-CODE. GOBACK.")).unwrap();
    let graph = graph_of(&root, "handed-on");
    let _ = std::fs::remove_dir_all(&root);
    let found = found(&graph);
    let set = |name: &str| BTreeSet::from([name.to_string()]);
    assert_eq!(found["MA"].code, BTreeMap::from([("1".to_string(), set("sets")), ("MA".to_string(), set("hands-on"))]));
    assert!(found["MB"].code.is_empty() && found["SUBX"].code.is_empty(), "{:?} {:?}", found["MB"].code, found["SUBX"].code);
    assert_eq!(found["SUBX"].reach["2:RETURN-CODE"], set("1"));
    let items: Vec<&str> = graph.iter().filter_map(|v| v["id"].as_str()).filter(|id| id.starts_with("data:") && id.ends_with("RETURN-CODE")).collect();
    assert_eq!(items, ["data:SUBX/RETURN-CODE"]);
}

/// [MF] A contained program has a RETURN-CODE of its own, zero when "that program is first entered" (HRLHLHCLANU020), so where both programs
/// name it there are two items, and the CALL is what the outer one reads. And the arguments of a CALL of an ENTRY go to the names after its
/// USING, not to those of the header (HRLHLHPDF902). calls-971, calls-1017.
#[test]
fn contained_return_codes_and_names_of_an_entry_hrlhlhclanu020_hrlhlhpdf902() {
    let root: PathBuf = std::env::temp_dir().join(format!("cobaltite-graph-contained-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::copy(cases().join("mf/cobaltite.toml"), root.join("cobaltite.toml")).unwrap();
    let outer = "IDENTIFICATION DIVISION.\nPROGRAM-ID. MA.\nPROCEDURE DIVISION.\nMOVE 1 TO RETURN-CODE. CALL \"IA\". DISPLAY RETURN-CODE. STOP RUN.\n";
    let inner = "IDENTIFICATION DIVISION.\nPROGRAM-ID. IA.\nPROCEDURE DIVISION.\nMOVE 5 TO RETURN-CODE. GOBACK.\nEND PROGRAM IA.\nEND PROGRAM MA.\n";
    std::fs::write(root.join("src/ma.cbl"), format!("{outer}{inner}")).unwrap();
    let calls = "IDENTIFICATION DIVISION.\nPROGRAM-ID. MB.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC X.\n01 Y PIC X.\nPROCEDURE DIVISION.\nCALL \"SB\" USING X. CALL \"EB\" USING X Y. STOP RUN.\nEND PROGRAM MB.\n";
    let called = "IDENTIFICATION DIVISION.\nPROGRAM-ID. SB.\nDATA DIVISION.\nLINKAGE SECTION.\n01 A PIC X.\n01 B PIC X.\nPROCEDURE DIVISION USING A.\nGOBACK. ENTRY \"EB\" USING B A. MOVE A TO B. GOBACK.\nEND PROGRAM SB.\n";
    std::fs::write(root.join("src/mb.cbl"), format!("{calls}{called}")).unwrap();
    let graph = graph_of(&root, "contained");
    let _ = std::fs::remove_dir_all(&root);
    let set = |names: &[&str]| names.iter().map(|n| n.to_string()).collect::<BTreeSet<_>>();
    let of = &found(&graph)["MA"];
    assert_eq!((&of.reach["3:RETURN-CODE"], &of.reach["IA.2:IA/RETURN-CODE"]), (&set(&["2"]), &set(&["IA.1"])), "{:?}", of.reach);
    let registers: BTreeSet<String> = graph.iter().filter_map(|v| v["id"].as_str()).filter(|id| id.starts_with("data:MA/") && id.ends_with("RETURN-CODE")).map(str::to_string).collect();
    assert_eq!(registers, set(&["data:MA/RETURN-CODE", "data:MA/IA/RETURN-CODE"]));
    assert!(graph.iter().filter(|v| v["id"].as_str().is_some_and(|id| id.starts_with("data:MA/"))).all(|v| v["properties"]["unknown"].is_null()));
    // From, to, the place of the argument and whether it is what comes back, of the CALL of the entry point.
    let passes: BTreeSet<String> = (graph.iter())
        .filter(|v| v["label"] == "PASSES" && v["properties"]["statement"].as_str().is_some_and(|s| s.ends_with("#2")))
        .map(|v| {
            let back = if v["properties"]["back"] == true { " back" } else { "" };
            format!("{} {} {}{back}", v["start"]["id"].as_str().unwrap(), v["end"]["id"].as_str().unwrap(), v["properties"]["order"])
        })
        .collect();
    let expected = ["data:MB/X data:SB/B 1", "data:SB/B data:MB/X 1 back", "data:MB/Y data:SB/A 2", "data:SB/A data:MB/Y 2 back"];
    assert_eq!(passes, set(&expected));
}

/// The records of a file share their storage (HRLHLHPDFB02), and those of the files with SAME RECORD AREA (HRLHLHPDF20A).
#[test]
fn overlapping_records_hrlhlhpdfb02_hrlhlhpdf20a() {
    let root: PathBuf = std::env::temp_dir().join(format!("cobaltite-graph-overlaps-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("cobaltite.toml"), "[project]\nname = \"p\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n").unwrap();
    // F1 and F2 share the record area, F3 and F4 the area, which is all their storage.
    let main = "IDENTIFICATION DIVISION.\nPROGRAM-ID. MA.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
        SELECT F1 ASSIGN \"F1\". SELECT F2 ASSIGN \"F2\". SELECT F3 ASSIGN \"F3\". SELECT F4 ASSIGN \"F4\".\n\
        I-O-CONTROL. SAME RECORD AREA FOR F2 F1 SAME AREA FOR F3 F4.\nDATA DIVISION.\nFILE SECTION.\n\
        FD F1.\n01 R1 PIC X.\n01 R1B PIC X.\nFD F2.\n01 R2 PIC X.\nFD F3.\n01 R3 PIC X.\n01 R3B PIC X.\nFD F4.\n01 R4 PIC X.\nPROCEDURE DIVISION.\nSTOP RUN.\n";
    std::fs::write(root.join("src/ma.cbl"), main).unwrap();
    let graph = graph_of(&root, "overlaps");
    let _ = std::fs::remove_dir_all(&root);
    let last = |v: &serde_json::Value| v.as_str().unwrap().rsplit('/').next().unwrap().to_string();
    let found: BTreeSet<String> =
        graph.iter().filter(|v| v["label"] == "OVERLAPS").map(|v| format!("{}>{}", last(&v["start"]["id"]), last(&v["end"]["id"]))).collect();
    assert_eq!(found, ["R1B>R1", "R2>R1", "R3B>R3", "R4>R3"].map(String::from).into());
}

/// SHS-033 to 035 and 248 to 250: whether SAME AREA makes one storage of the records of two files is a rule of the dialect, and the graph, `check`,
/// `lint` and the run have the same answer. Micro Focus and RM/COBOL always (HRLHLHPDF20A; RM/COBOL 12 Language Reference, p. 90), IBM for files with
/// keys (Enterprise COBOL 6.4 Language Reference, PDF p. 184), GnuCOBOL (cobc 3.2, `crates/cobaltite-interp/tests/gnucobol.rs`) and ISO 1985 never.
#[test]
fn same_area_by_dialect_in_graph_check_and_run_hrlhlhpdf20a() {
    let root: PathBuf = std::env::temp_dir().join(format!("cobaltite-graph-same-area-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let mut wrong = Vec::new();
    for (dialect, joined) in [("MF", [true, true, true]), ("RM", [true, true, true]), ("IBM", [false, true, false]), ("GC", [false; 3]), ("ISO:1985", [false; 3])] {
        for (kind, is_joined) in ["sequential", "indexed", "mixed"].into_iter().zip(joined) {
            let what = format!("{dialect}, {kind}");
            let folder = root.join(what.replace([',', ' ', ':'], "-"));
            std::fs::create_dir_all(folder.join("src")).unwrap();
            std::fs::write(folder.join("cobaltite.toml"), format!("[project]\nname = \"p\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"{}\"\n", dialect.to_lowercase())).unwrap();
            let keyed = |key: &str, has: bool| if has { format!(" ORGANIZATION INDEXED ACCESS DYNAMIC RECORD KEY {key}") } else { String::new() };
            let source = |statement: &str| {
                format!(
                    "IDENTIFICATION DIVISION.\nPROGRAM-ID. MA.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT FF ASSIGN TO \"ff\"{}.\nSELECT FG ASSIGN TO \"fg\"{}.\n\
                     I-O-CONTROL.\nSAME AREA FOR FF FG.\nDATA DIVISION.\nFILE SECTION.\nFD FF.\n01 RA.\n05 KA PIC 9.\n05 XA PIC X.\nFD FG.\n01 RC.\n05 KC PIC 9.\n05 XC PIC X.\n\
                     PROCEDURE DIVISION.\nMOVE 3 TO KA.\nMOVE 4 TO KC.\nDISPLAY KA.\n{statement}.\nMOVE \"1\" TO XC.\nSTOP RUN.\n",
                    keyed("KA", kind != "sequential"),
                    keyed("KC", kind == "indexed")
                )
            };
            let file = folder.join("src/ma.cbl");
            for statement in ["COMPUTE KC = KA + 1", "MOVE KA TO KC"] {
                std::fs::write(&file, source(statement)).unwrap();
                for command in ["check", "lint"] {
                    let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args([command, "--json", "--format", "free", "--dialect", dialect]).arg(&file).output().unwrap();
                    let told: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
                    let shared: Vec<_> = told["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == "check.storage.shared").map(|d| format!("{} {} {}", d["severity"], d["kind"], d["text"])).collect();
                    // Only Micro Focus and IBM have the rule which is asked.
                    let words = format!("{} with KA and KC, which share storage", statement.split(' ').next().unwrap());
                    let is_told = shared.len() == 1 && shared[0].starts_with("\"warning\" \"uncertain\"") && shared[0].contains(&words);
                    if is_told != (is_joined && dialect != "RM") || !is_told && !shared.is_empty() || o.status.code() != Some(0) {
                        wrong.push(format!("{command} of {what}, {statement}: {:?} {shared:?} {}", o.status.code(), String::from_utf8_lossy(&o.stderr)));
                    }
                    // SHS-250: no statement names XA, but where XC is the same byte, that is used.
                    let unused = told["diagnostics"].as_array().unwrap().iter().any(|d| d["text"] == "data item XA is never referenced");
                    if unused != (command == "lint" && !is_joined) {
                        wrong.push(format!("{command} of {what}: DAT010 for XA {unused}"));
                    }
                }
                // The run of RM/COBOL has no rules for files yet.
                if dialect != "RM" {
                    let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["run", "--format", "free", "--dialect", dialect]).arg(&file).current_dir(&folder).output().unwrap();
                    let is_stopped = String::from_utf8_lossy(&o.stderr).contains("which share storage");
                    let shows = if is_joined { "4\n" } else { "3\n" };
                    if is_stopped != (is_joined && matches!(dialect, "MF" | "IBM")) || o.status.success() == is_stopped || String::from_utf8_lossy(&o.stdout) != shows {
                        wrong.push(format!("run of {what}, {statement}: {:?} {} {}", o.status.code(), String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr)));
                    }
                }
            }
            let graph = graph_of(&folder, "same-area");
            let last = |v: &serde_json::Value| v.as_str().unwrap().rsplit('/').next().unwrap().to_string();
            let overlaps: Vec<String> = graph.iter().filter(|v| v["label"] == "OVERLAPS").map(|v| format!("{}>{}", last(&v["start"]["id"]), last(&v["end"]["id"]))).collect();
            let reached = found(&graph).values().find_map(|f| f.reach.get("3:KA").cloned()).unwrap_or_default();
            let (edges, by) = if is_joined { (vec!["RC>RA"], "2") } else { (Vec::new(), "1") };
            if overlaps != edges || reached != BTreeSet::from([by.to_string()]) {
                wrong.push(format!("graph of {what}: {overlaps:?}, DISPLAY KA reached by {reached:?}"));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&root);
    assert!(wrong.is_empty(), "{} wrong:\n{}", wrong.len(), wrong.join("\n"));
}

/// SHS-246: an EXTERNAL record which a contained program describes again is one storage in the graph (HRLHLHPDF409). `check` compares the items of one
/// program and tells nothing.
#[test]
fn external_record_described_again_in_graph_and_check_hrlhlhpdf409() {
    let root: PathBuf = std::env::temp_dir().join(format!("cobaltite-graph-external-again-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("cobaltite.toml"), "[project]\nname = \"p\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n").unwrap();
    let file = root.join("src/ma.cbl");
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. MA.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 COUNTS EXTERNAL GLOBAL.\n05 K PIC 9.\nPROCEDURE DIVISION.\nCALL \"INNER\".\nSTOP RUN.\n\
        IDENTIFICATION DIVISION.\nPROGRAM-ID. INNER.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 COUNTS EXTERNAL.\n05 N PIC 9.\nPROCEDURE DIVISION.\n\
        MOVE 3 TO K.\nMOVE 4 TO N.\nDISPLAY K.\nMOVE K TO N.\nGOBACK.\nEND PROGRAM INNER.\nEND PROGRAM MA.\n";
    std::fs::write(&file, source).unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["check", "--json", "--for", "run", "--format", "free", "--dialect", "MF"]).arg(&file).output().unwrap();
    let told = String::from_utf8_lossy(&o.stdout).to_string();
    let graph = graph_of(&root, "external-again");
    let _ = std::fs::remove_dir_all(&root);
    assert!(o.status.success() && !told.contains("check.storage.shared"), "{told}");
    let reached: Vec<_> = found(&graph).values().flat_map(|f| f.reach.clone()).filter(|(read, _)| read.ends_with("3:K")).collect();
    assert!(matches!(&reached[..], [(_, by)] if by.len() == 1 && by.first().unwrap().ends_with('2')), "{reached:?}");
}

/// The organization of a file is told as its clause has it, BINARY SEQUENTIAL too (HRLHLHDRMF01U904, HRLHLHPDF206IMG).
#[test]
fn organization_of_a_file_hrlhlhdrmf01u904() {
    let root: PathBuf = std::env::temp_dir().join(format!("cobaltite-graph-organization-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("cobaltite.toml"), "[project]\nname = \"p\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n").unwrap();
    let main = "IDENTIFICATION DIVISION.\nPROGRAM-ID. MA.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
        SELECT F1 ASSIGN \"F1\" ORGANIZATION IS BINARY SEQUENTIAL. SELECT F2 ASSIGN \"F2\" RECORD SEQUENTIAL.\nSELECT F3 ASSIGN \"F3\".\n\
        DATA DIVISION.\nFILE SECTION.\nFD F1.\n01 R1 PIC X.\nFD F2.\n01 R2 PIC X.\nFD F3.\n01 R3 PIC X.\nPROCEDURE DIVISION.\nSTOP RUN.\n";
    std::fs::write(root.join("src/ma.cbl"), main).unwrap();
    let graph = graph_of(&root, "organization");
    let _ = std::fs::remove_dir_all(&root);
    let of = |file: &str| graph.iter().find(|v| v["id"] == format!("fd:MA/{file}")).map(|v| v["properties"]["organization"].clone());
    assert_eq!(["F1", "F2", "F3"].map(of), ["binary-sequential", "record-sequential", "sequential"].map(|o| Some(o.into())));
}

/// `READS` and `WRITES` go to the file of the program which describes it GLOBAL (HRLHLHPDF40A). OPEN, START, UNLOCK and CLOSE move no
/// record.
#[test]
fn files_of_a_containing_program_hrlhlhpdf40a() {
    let root: PathBuf = std::env::temp_dir().join(format!("cobaltite-graph-global-file-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("cobaltite.toml"), "[project]\nname = \"p\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n").unwrap();
    let main = "IDENTIFICATION DIVISION.\nPROGRAM-ID. MA.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
        SELECT F1 ASSIGN \"F1\" ORGANIZATION INDEXED ACCESS DYNAMIC RECORD KEY RK.\nDATA DIVISION.\nFILE SECTION.\nFD F1 GLOBAL.\n01 RA.\n 05 RK PIC X.\n\
        PROCEDURE DIVISION.\nSTOP RUN.\n\
        IDENTIFICATION DIVISION.\nPROGRAM-ID. INN.\nPROCEDURE DIVISION.\nOPEN I-O F1.\nSTART F1.\nREAD F1 NEXT.\nREWRITE RA.\nUNLOCK F1.\nCLOSE F1.\nGOBACK.\n\
        END PROGRAM INN.\nEND PROGRAM MA.\n";
    std::fs::write(root.join("src/ma.cbl"), main).unwrap();
    let graph = graph_of(&root, "global-file");
    let _ = std::fs::remove_dir_all(&root);
    let found: BTreeSet<String> = graph
        .iter()
        .filter(|v| v["label"] == "READS" || v["label"] == "WRITES")
        .map(|v| format!("{} {} {}", statement(v["start"]["id"].as_str().unwrap()), v["label"].as_str().unwrap(), v["end"]["id"].as_str().unwrap()))
        .collect();
    assert_eq!(found, ["INN.3 READS fd:MA/F1", "INN.4 WRITES fd:MA/F1"].map(String::from).into());
}

/// SORT and MERGE execute the USE procedures for their files (HRLHLHPDFC04), the USING files as opened INPUT and the GIVING file as opened
/// OUTPUT: here no OPEN says so. USE names a mode (HRLHLHPDFC0C). Counted are the ways into the procedure, not that from its own end
/// (it can be executed again).
#[test]
fn use_procedures_of_sort_and_merge_hrlhlhpdfc04() {
    let from = |mode: &str, statement: &str| {
        let root: PathBuf = std::env::temp_dir().join(format!("cobaltite-graph-use-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("src")).unwrap();
        std::fs::write(root.join("cobaltite.toml"), "[project]\nname = \"p\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n").unwrap();
        let main = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. MA.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
             SELECT F1 ASSIGN \"F1\". SELECT F2 ASSIGN \"F2\". SELECT F3 ASSIGN \"F3\". SELECT S1 ASSIGN \"S1\".\nDATA DIVISION.\nFILE SECTION.\n\
             FD F1.\n01 R1 PIC X.\nFD F2.\n01 R2 PIC X.\nFD F3.\n01 R3 PIC X.\nSD S1.\n01 SR.\n 05 SK PIC X.\nPROCEDURE DIVISION.\n\
             DECLARATIVES.\nDS SECTION.\nUSE AFTER ERROR PROCEDURE ON {mode}.\nDP.\nDISPLAY 1.\nEND DECLARATIVES.\nMS SECTION.\nM1.\n{statement}.\nSTOP RUN.\n\
             P1.\nRELEASE SR.\n"
        );
        std::fs::write(root.join("src/ma.cbl"), main).unwrap();
        let graph = graph_of(&root, "use");
        let _ = std::fs::remove_dir_all(&root);
        graph.iter().filter(|v| v["label"] == "FLOWS_TO" && v["properties"]["case"] == "declarative" && !v["start"]["id"].as_str().unwrap().contains("/DS/")).count()
    };
    let merge = "MERGE S1 ON ASCENDING KEY SK USING F1 F2 GIVING F3";
    let sort = "SORT S1 ON ASCENDING KEY SK INPUT PROCEDURE P1 GIVING F3";
    assert_eq!([from("INPUT", merge), from("OUTPUT", merge), from("I-O", merge), from("F2", merge)], [1, 1, 0, 1]);
    assert_eq!([from("INPUT", sort), from("OUTPUT", sort), from("F3", sort), from("F1", sort)], [0, 1, 1, 0]);
}

/// NOBOUND and NOBOUNDOPT: a subscript which is not a literal can lead to another item of the record (HRCDRHCDIR1H, HRCDRHCDIR1I). The
/// statement has `unknown`, and `check` does not say that an item of that record is never used; it does for another record, and with BOUND.
#[test]
fn subscripts_outside_their_table_hrcdrhcdir1i() {
    let root: PathBuf = std::env::temp_dir().join(format!("cobaltite-graph-subscripts-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("cobaltite.toml"), "[project]\nname = \"p\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n").unwrap();
    let source = |set: &str| {
        format!(
            "{set}IDENTIFICATION DIVISION.\nPROGRAM-ID. MA.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 G.\n 05 E PIC 9 OCCURS 3.\n 05 Z PIC 9.\n01 Q PIC 9.\n\
             01 I PIC 9 VALUE 4.\nPROCEDURE DIVISION.\nMOVE 1 TO E(I).\nMOVE 2 TO E(I + 1).\nMOVE 3 TO E OF G (I * 1).\nMOVE 4 TO E(2).\nMOVE 5 TO Q.\n\
             DISPLAY Z.\nSTOP RUN.\n"
        )
    };
    let told = |set: &str| {
        std::fs::write(root.join("src/ma.cbl"), source(set)).unwrap();
        let graph = graph_of(&root, "subscripts");
        let marked: BTreeSet<String> = graph
            .iter()
            .filter(|v| v["labels"][0] == "Statement" && v["properties"]["unknown"] == serde_json::json!(["subscript"]))
            .map(|v| v["properties"]["text"].as_str().unwrap().to_string())
            .collect();
        let checked = std::process::Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["check", "--format", "FREE", "--dialect", "MF"]).arg(root.join("src/ma.cbl")).output().unwrap();
        let text = String::from_utf8_lossy(&checked.stdout).to_string() + &String::from_utf8_lossy(&checked.stderr);
        (marked, ["E is given a value, but it is never used", "Q is given a value, but it is never used"].map(|t| text.contains(t)))
    };
    let all: BTreeSet<String> = ["MOVE 1 TO E(I)", "MOVE 2 TO E(I + 1)", "MOVE 3 TO E OF G (I * 1)"].map(String::from).into();
    assert_eq!(told("$SET NOBOUND NOBOUNDOPT\n"), (all, [false, true]));
    for set in ["", "$SET NOBOUND\n"] {
        assert_eq!(told(set), (BTreeSet::new(), [true, true]), "{set}");
    }
    let _ = std::fs::remove_dir_all(&root);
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

/// The program which a CALL names by a literal with a prefix, itself or in an item or a constant: `Z"..."` has a null at its end
/// and `X"..."` the characters in hexadecimal (HRLHLHCLANU014F001), `C"..."` escape sequences (8kfo6_Dgq24rHRNIhKKfRg of 12.0); the
/// name is without the spaces and nulls around it, as `run` takes it (HRLHLHPDF804). PROGRAM-ID (HRLHLHPDFX02) and ENTRY (HRLHLHPDF902) have such names too, and
/// the number of hexadecimal digits may be odd. What
/// is not known is told, and `X"91"` stays a routine of the library.
#[test]
fn names_in_literals_with_a_prefix_hrlhlhpdf804_hrlhlhclanu014f001() {
    let root: PathBuf = std::env::temp_dir().join(format!("cobaltite-graph-prefixes-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("cobaltite.toml"), "[project]\nname = \"p\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"MF:VC-12.0\"\n").unwrap();
    let sub = |name: &str| Some(format!("program:{name}"));
    let routine = |name: &str| Some(format!("routine:{name}"));
    // The statement, and where it goes: None where that is not known.
    let calls = [
        (r#"CALL c"SUB""#, sub("SUB")),
        (r#"CALL C'Sub'"#, sub("SUB")),
        (r#"CALL z"SUB""#, sub("SUB")),
        (r#"CALL X"535542""#, sub("SUB")),
        (r#"CALL x"53554200""#, sub("SUB")),
        (r#"CALL c"SUB\0""#, sub("SUB")),
        (r#"CALL X"0535542""#, sub("SUB")),
        (r#"CALL "PN""#, sub("PN")),
        (r#"CALL "E3""#, sub("PN")),
        (r#"CALL c"""#, None),
        (r#"CALL X"E2E4C2""#, None),
        ("CALL OF-VALUE", sub("SUB")),
        ("CALL OF-MOVE", sub("SUB")),
        ("CALL OF-CONSTANT", sub("SUB")),
        (r#"CALL "E1""#, sub("EN")),
        (r#"CALL "E2""#, sub("EN")),
        (r#"CALL X"91""#, routine("X\"91\"")),
        (r#"CALL z"CBL_TOUPPER""#, routine("CBL_TOUPPER")),
    ];
    let calls_there = calls.len();
    let head = |id: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {id}.\n");
    let data = "DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 OF-VALUE PIC X(8) VALUE z\"SUB\".\n01 OF-MOVE PIC X(8).\n78 OF-CONSTANT VALUE c\"SUB\".\n";
    let statements: String = calls.iter().map(|(c, _)| format!("{c}.\n")).collect();
    // Another name than SUB: the last character is a new line.
    let main = format!("{}{data}PROCEDURE DIVISION.\n{statements}CALL c\"SUB\\n\".\nMOVE X\"535542\" TO OF-MOVE.\nSTOP RUN.\n", head("MA"));
    std::fs::write(root.join("src/ma.cbl"), main).unwrap();
    std::fs::write(root.join("src/sub.cbl"), format!("{}PROCEDURE DIVISION.\nGOBACK.\n", head("SUB"))).unwrap();
    std::fs::write(root.join("src/en.cbl"), format!("{}PROCEDURE DIVISION.\nGOBACK.\nENTRY c\"E1\".\nGOBACK.\nENTRY X\"4532\".\nGOBACK.\n", head("EN"))).unwrap();
    std::fs::write(root.join("src/pn.cbl"), format!("{}PROCEDURE DIVISION.\nGOBACK.\nENTRY z\"E3\".\nGOBACK.\n", head("z\"PN\""))).unwrap();
    // The digits are characters of EBCDIC there, those of the other literals are changed to it.
    let ebcdic = format!("$SET CHARSET\"EBCDIC\"\n{}PROCEDURE DIVISION.\nCALL X\"535542\".\nCALL z\"SUB\".\nCALL c\"SUB\".\nSTOP RUN.\n", head("EB"));
    std::fs::write(root.join("src/eb.cbl"), ebcdic).unwrap();
    let graph = graph_of(&root, "prefixes");
    let _ = std::fs::remove_dir_all(&root);
    let to = |id: &str| -> Vec<String> {
        let edges = graph.iter().filter(|v| v["label"] == "CALLS" && v["start"]["id"] == id);
        edges.map(|v| v["end"]["id"].as_str().unwrap().to_string()).collect()
    };
    let is_unknown = |id: &str| {
        let node = graph.iter().find(|v| v["type"] == "node" && v["id"] == id).unwrap_or_else(|| panic!("{id}"));
        node["properties"]["unknown"].as_array().is_some_and(|u| u.iter().any(|r| r == "call-target"))
    };
    let check = |id: &str, what: &str, expected: Option<String>| {
        assert_eq!((to(id), is_unknown(id)), (expected.clone().into_iter().collect(), expected.is_none()), "{what}");
    };
    for (n, (call, expected)) in calls.into_iter().enumerate() {
        check(&format!("statement:MA//#{}", n + 1), call, expected);
    }
    let other = to(&format!("statement:MA//#{}", calls_there + 1));
    assert!(!other.contains(&"program:SUB".to_string()), "{other:?}");
    for (n, expected) in [(1, None), (2, sub("SUB")), (3, sub("SUB"))] {
        check(&format!("statement:EB//#{n}"), "CHARSET\"EBCDIC\"", expected);
    }
}

/// The name of a program in a hexadecimal literal is that of its characters for the other dialects too, as the run takes it: cobc 3.2
/// finds `X"535542"` by CALL "SUB", and Enterprise COBOL has an alphanumeric literal there (6.4 Language Reference, p. 102).
#[test]
fn names_of_programs_in_hexadecimal_of_other_dialects() {
    for dialect in ["gc", "ibm", "fujitsu"] {
        let root: PathBuf = std::env::temp_dir().join(format!("cobaltite-graph-hexadecimal-{dialect}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("src")).unwrap();
        std::fs::write(root.join("cobaltite.toml"), format!("[project]\nname = \"p\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"{dialect}\"\n")).unwrap();
        let program = |id: &str, statements: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {id}.\nPROCEDURE DIVISION.\n{statements}\nGOBACK.\n");
        std::fs::write(root.join("src/ma.cbl"), program("MA", "CALL \"SUB\".\nCALL X\"535542\".")).unwrap();
        std::fs::write(root.join("src/sub.cbl"), program("X\"535542\"", "DISPLAY \"S\".")).unwrap();
        let graph = graph_of(&root, &format!("hexadecimal-{dialect}"));
        let _ = std::fs::remove_dir_all(&root);
        for id in ["statement:MA//#1", "statement:MA//#2"] {
            let to: Vec<&str> = graph.iter().filter(|v| v["label"] == "CALLS" && v["start"]["id"] == id).map(|v| v["end"]["id"].as_str().unwrap()).collect();
            assert_eq!(to, ["program:SUB"], "{dialect} {id}");
        }
        assert!(graph.iter().any(|v| v["type"] == "node" && v["id"] == "program:SUB" && v["properties"]["found"] != false), "{dialect}");
    }
}

/// `uses`, `unknown` of the statements and `reach` of a program P with these paragraphs, in the project of `folder`.
fn graph_of_statements(name: &str, folder: &str, data: &str, procedure: &str) -> Found {
    let root: PathBuf = std::env::temp_dir().join(format!("cobaltite-graph-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::copy(cases().join(folder).join("cobaltite.toml"), root.join("cobaltite.toml")).unwrap();
    std::fs::write(root.join("src/p.cbl"), format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. PPPPPP.\n{data}{procedure}\n")).unwrap();
    let out = found(&graph_of(&root, name)).remove("PPPPPP").unwrap();
    let _ = std::fs::remove_dir_all(&root);
    out
}

/// DFL-846 to 850, 882 and 884, each for Db2 and for OpenESQL, and with and without a colon: the same uses, and `address` where the
/// statement uses what the SQLDA names (SC27-8859-02, pp. 1979, 1981, 1985, 2165; ELF1742952514882 of Enterprise Developer 11.0).
#[test]
fn an_sqlda_in_each_statement_sc27_8859_p1985() {
    let data = "DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 DA.\n   05 SQLN PIC S9(4) COMP.\n   05 SQLD PIC S9(4) COMP.\n01 D PIC X(18).\nPROCEDURE DIVISION.\n";
    let set = |all: &[&str]| all.iter().map(|s| s.to_string()).collect::<BTreeSet<String>>();
    let forms = [
        ("DESCRIBE S2 INTO @", "u:DA", false), ("PREPARE S2 INTO @ FROM 'SELECT 1 FROM T'", "u:DA", false), ("OPEN C4 USING DESCRIPTOR @", "r:DA", true), ("FETCH C4 USING DESCRIPTOR @", "r:DA", true),
        ("FETCH C4 INTO DESCRIPTOR @", "r:DA", true), ("EXECUTE S2 USING DESCRIPTOR @", "r:DA", true), ("EXECUTE S2 INTO DESCRIPTOR @", "r:DA", true),
        ("DESCRIBE SELECT LIST FOR S2 INTO @", "u:DA", false), ("DESCRIBE BIND VARIABLES FOR S2 INTO @", "u:DA", false), ("DESCRIBE CURSOR C4 INTO @", "u:DA", false),
        ("OPEN C4 USING SQL DESCRIPTOR :D", "a:D", false), ("EXECUTE S2 INTO DESCRIPTOR GLOBAL :D", "a:D", false), ("DESCRIBE S2 USING DESCRIPTOR :D", "a:D", false),
    ];
    for folder in ["db2", "oes"] {
        let of = |name: &str| {
            let statements: String = forms.iter().map(|(f, ..)| format!("EXEC SQL {} END-EXEC.\n", f.replace('@', name))).collect();
            graph_of_statements(&format!("sqlda-{folder}"), folder, data, &format!("{statements}STOP RUN."))
        };
        for name in [":DA", "DA"] {
            let f = of(name);
            for (i, (form, uses, has_address)) in forms.iter().enumerate() {
                let at = (i + 1).to_string();
                let explicit: BTreeSet<String> = f.uses.get(&at).into_iter().flatten().filter(|u| !u.starts_with('i')).cloned().collect();
                assert_eq!(explicit, set(&[uses]), "{folder} {form} {name}");
                let told = f.unknown.iter().find_map(|u| u.strip_prefix(&format!("{at}:"))).unwrap_or_default();
                assert_eq!(told.split(',').filter(|w| *w == "address").count(), usize::from(*has_address), "{folder} {form} {name}: {told}");
            }
        }
    }
}

/// HANDLE ABEND RESET on ways which DFL-859 to 865 do not have: to a label of HANDLE CONDITION and of HANDLE AID, by a fall through, by GO TO
/// DEPENDING ON, out of a performed range, and in a declarative section; not behind a PERFORM which does not come back
/// (SC34-7401-00, p. 372; SC34-7402-00, pp. 314, 315).
#[test]
fn ways_to_handle_abend_reset_sc34_7401_p372() {
    let data = "DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC 9(4).\nPROCEDURE DIVISION.\n";
    let reset = "EXEC CICS HANDLE ABEND RESET END-EXEC.";
    let label = "EXEC CICS HANDLE ABEND LABEL(P8) END-EXEC.";
    let told = |procedure: String| {
        let f = graph_of_statements("reset", "ibm", data, &procedure);
        f.unknown.iter().filter(|u| u.split_once(':').unwrap().1.split(',').any(|r| r == "abend-program")).map(|u| u.split_once(':').unwrap().0.to_string()).collect::<Vec<_>>()
    };
    assert_eq!(told(format!("EXEC CICS HANDLE CONDITION ERROR(P7) END-EXEC. STOP RUN. P7. {reset} STOP RUN.")), ["P7.1"]);
    assert_eq!(told(format!("EXEC CICS HANDLE AID PF1(P7) END-EXEC. STOP RUN. P7. {reset} STOP RUN.")), ["P7.1"]);
    assert_eq!(told(format!("DISPLAY A. P7. {reset} STOP RUN.")), ["P7.1"]);
    assert_eq!(told(format!("GO TO P6 P7 DEPENDING ON A. STOP RUN. P6. STOP RUN. P7. {reset} STOP RUN.")), ["P7.1"]);
    assert_eq!(told(format!("PERFORM P1 THRU P2. STOP RUN. P1. GO TO P7. P2. DISPLAY A. P7. {reset} STOP RUN.")), ["P7.1"]);
    assert_eq!(told(format!("PERFORM P1. {reset} STOP RUN. P1. DISPLAY A.")), ["2"]);
    assert_eq!(told(format!("PERFORM P1. {reset} STOP RUN. P1. STOP RUN.")), NONE);
    // To the label of its own exit.
    assert_eq!(told(format!("{label} STOP RUN. P8. {reset} STOP RUN.")), NONE);
    // RESET twice, and one behind another program of its own.
    assert_eq!(told(format!("{reset} {label} {reset} STOP RUN. P8. STOP RUN.")), ["1"]);
}

const NONE: [&str; 0] = [];

/// The same in a declarative section, which is entered at a statement of a file that fails.
#[test]
fn handle_abend_reset_in_a_declarative_sc34_7401_p372() {
    let data = "ENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT F ASSIGN TO F.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 R PIC X.\nWORKING-STORAGE SECTION.\n01 A PIC 9.\nPROCEDURE DIVISION.\n";
    let procedure = "DECLARATIVES.\nD1 SECTION. USE AFTER ERROR PROCEDURE ON F.\nD2. EXEC CICS HANDLE ABEND RESET END-EXEC.\nEND DECLARATIVES.\nM SECTION.\nM1. OPEN INPUT F. STOP RUN.";
    let f = graph_of_statements("reset-declarative", "ibm", data, procedure);
    assert!(f.unknown.iter().any(|u| u.starts_with("D2.1:") && u.contains("abend-program")), "{:?}", f.unknown);
}

/// GRF-112 (HRLHLHPDFX02, HRLHLHCLANU008): [MF] with CASE a contained program is that of a CALL of its container in any letters, and not of a separate
/// file; it comes before a separate program of the name. As `run`.
#[test]
fn letters_of_a_contained_program_hrlhlhpdfx02_hrlhlhclanu008() {
    let case = |source: String, id: &str, name: &str| format!("$set case\n{}", source.replace(&format!("PROGRAM {id}."), &format!("PROGRAM {name}.")).replace(&format!("PROGRAM-ID. {id}."), &format!("PROGRAM-ID. {name}.")));
    let main = case(named("MAIN", "", &(call("\"in1\"") + &call("\"outer\"")), ""), "MAIN", "\"MAIN\"");
    let inner = named("OUTER/IN1", "", "", "").replace("PROGRAM IN1.", "PROGRAM In1.").replace("PROGRAM-ID. IN1.", "PROGRAM-ID. In1.");
    let outer = case(named("OUTER", "", &call("\"in1\""), &inner), "OUTER", "\"outer\"");
    let (graph, run, all) = who_calls("letters-contained", "mf", &[main, outer]);
    let expected = set_of("MAIN>none MAIN>OUTER OUTER>OUTER/IN1");
    assert_eq!((&graph, &run), (&expected, &expected));
    assert!(!all.iter().any(|v| v["label"] == "CALLS" && v["properties"]["ambiguous"] == true));
    let main = case(named("MAIN", "", &call("\"sub\""), &named("MAIN/SUB", "", "", "")), "MAIN", "\"MAIN\"");
    let separate = case(named("SUB", "", "", ""), "SUB", "sub");
    let (graph, run, _) = who_calls("letters-contained-first", "mf", &[main, separate]);
    let expected = set_of("MAIN>MAIN/SUB");
    assert_eq!((&graph, &run), (&expected, &expected));
}

/// DFL-894 (HRCDRHCDIR1R, HRLHLHPDF601): [MF] with CASE a CALL changes its argument by the program whose name is written so: the CALL has the item with
/// `update`, and what is read behind it comes from the CALL.
#[test]
fn argument_of_a_program_with_small_letters_hrcdrhcdir1r() {
    let root: PathBuf = std::env::temp_dir().join(format!("cobaltite-graph-small-letters-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("cobaltite.toml"), "[project]\nname = \"p\"\nsources = [\"src\"]\n\n[source]\nformat = \"fixed\"\ndialect = \"mf\"\n").unwrap();
    std::fs::copy(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/flow/programs/small-letters.cbl"), root.join("src/m.cbl")).unwrap();
    let graph = graph_of(&root, "small-letters");
    let _ = std::fs::remove_dir_all(&root);
    let uses: Vec<&str> = graph.iter().filter(|v| v["label"] == "USES" && v["start"]["id"] == "statement:LETTERS//#2" && v["end"]["id"] == "data:LETTERS/X").map(|v| v["properties"]["access"].as_str().unwrap()).collect();
    assert_eq!(uses, ["update"]);
    let writer = graph.iter().find(|v| v["label"] == "DEFINES_INTO" && v["start"]["id"] == "statement:LETTERS//#2" && v["end"]["id"].as_str().unwrap().contains("X")).expect("the CALL gives X a value");
    assert!(graph.iter().any(|v| v["label"] == "REACHES" && v["start"]["id"] == writer["end"]["id"] && v["end"]["id"] == "statement:LETTERS//#3"));
    // The first of the two programs, and not the other.
    let called: Vec<(&str, bool)> = graph.iter().filter(|v| v["label"] == "CALLS").map(|v| (v["end"]["id"].as_str().unwrap(), v["properties"]["ambiguous"] == true)).collect();
    assert_eq!(called, [("program:SUB", false)]);
}

/// The graph of a case of a table in free format, with its copybooks.
fn graph_of_case(table: &str, id: &str) -> Vec<serde_json::Value> {
    let case = table.split("=== ").find(|c| c.starts_with(&format!("{id} "))).unwrap_or_else(|| panic!("no {id}"));
    let program = case.split_once("--- status ").unwrap().1.split_once('\n').unwrap().1.split("--- out\n").next().unwrap();
    let mut parts = program.split("--- file ");
    let source: String = parts.next().unwrap().lines().filter(|l| !l.starts_with("--- ")).map(|l| format!("{l}\n")).collect();
    let copybooks: Vec<(String, String)> = parts.map(|p| p.split_once('\n').unwrap()).filter(|(name, _)| name.ends_with(".cpy")).map(|(name, text)| (format!("copy/{name}"), text.to_string())).collect();
    graph_of_files(id, &[("src/m.cbl".to_string(), source)].into_iter().chain(copybooks).collect::<Vec<_>>())
}

fn graph_of_files(name: &str, files: &[(String, String)]) -> Vec<serde_json::Value> {
    let root: PathBuf = std::env::temp_dir().join(format!("cobaltite-graph-files-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::create_dir_all(root.join("copy")).unwrap();
    std::fs::write(root.join("cobaltite.toml"), "[project]\nname = \"p\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n\n[copybooks]\npaths = [\"copy\"]\n").unwrap();
    files.iter().for_each(|(file, text)| std::fs::write(root.join(file), text).unwrap());
    let graph = graph_of(&root, name);
    let _ = std::fs::remove_dir_all(&root);
    graph
}

fn id_of(v: &serde_json::Value) -> String {
    v.as_str().unwrap().to_string()
}

/// The statements with this verb, in the order of the program.
fn with_verb(graph: &[serde_json::Value], verb: &str) -> Vec<String> {
    let number = |id: &String| id.rsplit_once('#').unwrap().1.parse::<usize>().unwrap();
    let mut all: Vec<String> = graph.iter().filter(|v| v["type"] == "node" && v["properties"]["verb"] == verb).map(|v| id_of(&v["id"])).collect();
    all.sort_by_key(number);
    all
}

/// How a statement uses an item.
fn uses_of(graph: &[serde_json::Value], statement: &str, item: &str) -> Vec<String> {
    graph.iter().filter(|v| v["label"] == "USES" && v["start"]["id"] == statement && v["end"]["id"] == item).map(|v| id_of(&v["properties"]["access"])).collect()
}

/// The statements whose value of the item gets to this one.
fn writers_of(graph: &[serde_json::Value], statement: &str, item: &str) -> BTreeSet<String> {
    let of_item: BTreeSet<String> = graph.iter().filter(|v| v["type"] == "node" && v["properties"]["item"] == item).map(|v| id_of(&v["id"])).collect();
    let reach: BTreeSet<String> = graph.iter().filter(|v| v["label"] == "REACHES" && v["end"]["id"] == statement).map(|v| id_of(&v["start"]["id"])).filter(|d| of_item.contains(d)).collect();
    graph.iter().filter(|v| v["label"] == "DEFINES_INTO" && reach.contains(&id_of(&v["end"]["id"]))).map(|v| id_of(&v["start"]["id"])).collect()
}

fn writes_a_file(graph: &[serde_json::Value], statement: &str) -> bool {
    graph.iter().any(|v| v["label"] == "WRITES" && v["start"]["id"] == statement)
}

/// GRF-114 (HRLHLHCLANU045F012, HRLHLHCLANU008; ours: what a pointer has is not followed, and that is told): the graph of PGA-132 and 133: `CALL P` has
/// `call-target` and no edge, also where only a contained program has the name, and `CALL "S"` goes to the contained S alone.
#[test]
fn calls_of_a_pointer_beside_a_contained_program_hrlhlhclanu045f012_hrlhlhclanu008() {
    let table = include_str!("program_address_cases.txt");
    for (id, expected) in [("PGA-132", ""), ("PGA-133", "M>M/S")] {
        let graph = graph_of_case(table, id);
        let calls: BTreeSet<String> = graph.iter().filter(|v| v["label"] == "CALLS").map(|v| format!("{}>{}", id_of(&v["start"]["id"]).trim_start_matches("statement:").split("//").next().unwrap(), id_of(&v["end"]["id"]).trim_start_matches("program:"))).collect();
        assert_eq!(calls, set_of(expected), "{id}");
        let told = graph.iter().filter(|v| v["properties"]["unknown"].as_array().is_some_and(|u| u.iter().any(|r| r == "call-target"))).count();
        assert_eq!(told, 1, "{id}");
    }
}

/// DFL-897: the name of a program in an item is read by SET ... TO ADDRESS OF PROGRAM N, and what it has comes from the MOVE before (HRLHLHCLANU045F012).
#[test]
fn the_name_of_a_program_comes_from_the_move_hrlhlhclanu045f012() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 P USAGE PROCEDURE-POINTER.\n01 N PIC X(8).\nPROCEDURE DIVISION.\nMOVE \"S\" TO N.\nSET P TO ADDRESS OF PROGRAM N.\nCALL P.\nSTOP RUN.\nEND PROGRAM M.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nPROCEDURE DIVISION.\nGOBACK.\nEND PROGRAM S.\n";
    let graph = graph_of_files("name-in-item", &[("src/m.cbl".to_string(), source.to_string())]);
    assert_eq!(uses_of(&graph, "statement:M//#2", "data:M/N"), ["read"]);
    assert_eq!(writers_of(&graph, "statement:M//#2", "data:M/N"), set_of("statement:M//#1"));
}

/// The graphs of REPORT-180 to 184. A GENERATE of a report whose RD is in a copybook reads the item of WORKING-STORAGE (HRLHLHRWRI0Q) and writes the file; what
/// the item has comes from the program with the same letters of the literal (HRLHLHCLANU005), from the CALL of a pointer which passes it
/// (HRLHLHCLANU045F012), and from the ADD before it; and JSON GENERATE is no GENERATE of the report.
#[test]
fn reports_in_copybooks_beside_other_statements_hrlhlhrwri0q_hrlhlhclanu005_hrlhlhclanu045f012() {
    let table = include_str!("report_copy_cases.txt");
    for (case, is_one) in [("REPORT-180", true), ("REPORT-181", false)] {
        let graph = graph_of_case(table, case);
        let moves = with_verb(&graph, "MOVE");
        let of_main = moves.iter().find(|m| m.starts_with("statement:M/")).unwrap();
        let of_called = moves.iter().find(|m| m.starts_with("statement:S/")).unwrap();
        let generates = with_verb(&graph, "GENERATE");
        assert_eq!(generates.len(), 2, "{case}");
        for generate in &generates {
            let writers = writers_of(&graph, generate, "data:M/D1.V");
            assert_eq!(uses_of(&graph, generate, "data:M/D1.V"), ["read"], "{case} {generate}");
            assert!(writes_a_file(&graph, generate), "{case} {generate}");
            assert_eq!(writers.contains(of_called), is_one, "{case} {generate}: {writers:?}");
            assert!(is_one || writers == set_of(of_main), "{case} {generate}: {writers:?}");
        }
    }
    let graph = graph_of_case(table, "REPORT-182");
    let [sets, calls, generates] = ["SET", "CALL", "GENERATE"].map(|verb| with_verb(&graph, verb));
    assert_eq!([sets.len(), calls.len(), generates.len()], [2, 2, 2]);
    assert!(!graph.iter().any(|v| v["label"] == "CALLS"));
    for n in 0..2 {
        assert_eq!((uses_of(&graph, &sets[n], "data:M/N"), uses_of(&graph, &sets[n], "data:M/P")), (vec!["read".to_string()], vec!["write".to_string()]), "{n}");
        assert_eq!(uses_of(&graph, &calls[n], "data:M/A"), ["update"], "{n}");
        let call = graph.iter().find(|v| v["id"] == calls[n]).unwrap();
        assert!(call["properties"]["unknown"].as_array().is_some_and(|u| u.iter().any(|r| r == "call-target")), "{call}");
        assert_eq!(uses_of(&graph, &generates[n], "data:M/A"), ["read"], "{n}");
        assert!(writers_of(&graph, &generates[n], "data:M/A").contains(&calls[n]), "{n}: {:?}", writers_of(&graph, &generates[n], "data:M/A"));
    }
    let graph = graph_of_case(table, "REPORT-184");
    let [json, adds, generates] = ["JSON", "ADD", "GENERATE"].map(|verb| with_verb(&graph, verb));
    assert_eq!([json.len(), adds.len(), generates.len()], [2, 2, 2]);
    for n in 0..2 {
        assert_eq!(["data:M/T", "data:M/N"].map(|d| uses_of(&graph, &json[n], d)), [["write"], ["write"]], "{n}");
        assert!(["data:M/G", "data:M/G.A"].iter().any(|d| uses_of(&graph, &json[n], d) == ["read"]) && !writes_a_file(&graph, &json[n]), "{n}");
        assert_eq!(uses_of(&graph, &generates[n], "data:M/G.A"), ["read"], "{n}");
        assert_eq!(writers_of(&graph, &generates[n], "data:M/G.A"), set_of(&adds[n]), "{n}");
        assert!(writes_a_file(&graph, &generates[n]), "{n}");
    }
}

/// The graph of one source `src/m.cbl` in fixed or free format with these settings of `[source]`, and the copybooks in `copy`.
fn graph_with(name: &str, settings: &str, source: &str, copybooks: &[(&str, &str)]) -> Vec<serde_json::Value> {
    let root: PathBuf = std::env::temp_dir().join(format!("cobaltite-graph-with-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::create_dir_all(root.join("copy")).unwrap();
    std::fs::write(root.join("cobaltite.toml"), format!("[project]\nname = \"p\"\nsources = [\"src\"]\n\n[source]\ndialect = \"mf\"\n{settings}\n[copybooks]\npaths = [\"copy\"]\n")).unwrap();
    std::fs::write(root.join("src/m.cbl"), source).unwrap();
    copybooks.iter().for_each(|(file, text)| std::fs::write(root.join("copy").join(file), text).unwrap());
    let graph = graph_of(&root, name);
    let _ = std::fs::remove_dir_all(&root);
    graph
}

/// How a statement uses an item: the accesses of the edges with `implicit`, and those without.
fn implicit_and_told(graph: &[serde_json::Value], statement: &str, item: &str) -> (Vec<String>, Vec<String>) {
    let of = |is: bool| graph.iter().filter(|v| v["label"] == "USES" && v["start"]["id"] == statement && v["end"]["id"] == item && (v["properties"]["implicit"] == true) == is).map(|v| id_of(&v["properties"]["access"])).collect();
    (of(true), of(false))
}

/// DFL-960, DFL-961: a host variable behind a table with DEPENDING ON. With ODOSLIDE its place depends on the number of occurrences (HRLHLHPDF40F), so
/// the SELECT reads that, and so does LOB COPY, which reads its amount (Pro*COBOL Programmer's Guide 26, 13.4.4); without it nothing is read.
#[test]
fn host_variables_behind_a_variable_table_hrlhlhpdf40f_13_4_4() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("source_cases.json")).unwrap();
    let files = |id: &str| {
        let case = rows.as_array().unwrap().iter().find(|c| c["id"] == id).unwrap();
        let text = |name: &str| case["files"][name].as_array().map(|l| l.iter().map(|l| format!("{}\n", l.as_str().unwrap())).collect::<String>());
        (text("a.cbl").unwrap(), text("TPART.cpy").unwrap_or_default())
    };
    let sql = "sql = \"oracle\"\n";
    let read = vec!["read".to_string()];
    for (id, slides) in [("PHC-123a", true), ("PHC-123b", true), ("PHC-123c", true), ("PHC-124a", false), ("PHC-124b", false), ("PHC-124c", false)] {
        let (source, part) = files(id);
        let graph = graph_with(id, sql, &source, &[("TPART.cpy", &part)]);
        let [moves, selects] = ["MOVE", "EXEC SQL"].map(|v| with_verb(&graph, v));
        assert_eq!((moves.len(), selects.len()), (3, 1), "{id}: {moves:?} {selects:?}");
        assert_eq!(uses_of(&graph, &selects[0], "data:A/G.TAIL"), ["write"], "{id}");
        let expected = if slides { (read.clone(), vec![]) } else { (vec![], vec![]) };
        assert_eq!(implicit_and_told(&graph, &selects[0], "data:A/G.N"), expected, "{id}");
        let writers = writers_of(&graph, &selects[0], "data:A/G.N");
        assert!(writers.contains(&moves[1]) == slides && !writers.contains(&moves[2]), "{id}: {writers:?}");
    }
    let source = "$SET ODOSLIDE\nIDENTIFICATION DIVISION.\nPROGRAM-ID. LO.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\nEXEC SQL INCLUDE SQLCA END-EXEC.\n01 A-CLOB SQL-CLOB.\n01 B-CLOB SQL-CLOB.\n01 G.\n05 N PIC 9.\n05 T PIC X OCCURS 1 TO 8 DEPENDING ON N.\n05 AMT PIC S9(9) COMP.\nPROCEDURE DIVISION.\nMOVE 2 TO N\nMOVE 3 TO AMT\nEXEC SQL LOB COPY :AMT FROM :A-CLOB TO :B-CLOB END-EXEC\nGOBACK.\n";
    let graph = graph_with("lob-copy-slides", &format!("format = \"free\"\n{sql}"), source, &[]);
    let [moves, copies] = ["MOVE", "EXEC SQL"].map(|v| with_verb(&graph, v));
    assert_eq!((moves.len(), copies.len()), (2, 1));
    assert_eq!(implicit_and_told(&graph, &copies[0], "data:LO/G.AMT"), (vec![], read.clone()));
    assert_eq!(implicit_and_told(&graph, &copies[0], "data:LO/G.N"), (read, vec![]));
    assert!(writers_of(&graph, &copies[0], "data:LO/G.N").contains(&moves[0]));
    assert!(!graph.iter().any(|v| v["id"].as_str().is_some_and(|id| id.starts_with("copybook:?"))), "LOB COPY is no COPY statement");
}

/// DFL-962: a copybook with a table and an item behind it is copied twice: with ODOSLIDE the MOVE from one TAIL to the other reads the number of each
/// record, and each comes from the MOVE to that one alone (HRLHLHPDF40F); without ODOSLIDE none is read.
#[test]
fn two_copies_of_a_variable_table_hrlhlhpdf40f() {
    let table = include_str!("data_cases.txt");
    for (case, slides) in [("DAT-900", true), ("DAT-901", false)] {
        let graph = graph_of_case(table, case);
        let moves = with_verb(&graph, "MOVE");
        assert_eq!(moves.len(), 4, "{case}: {moves:?}");
        for (item, from) in [("data:M/A-REC.A-N", &moves[0]), ("data:M/B-REC.B-N", &moves[1])] {
            let expected = if slides { vec!["read".to_string()] } else { vec![] };
            assert_eq!(implicit_and_told(&graph, &moves[3], item), (expected, vec![]), "{case} {item}");
            assert_eq!(writers_of(&graph, &moves[3], item), if slides { set_of(from) } else { BTreeSet::new() }, "{case} {item}");
        }
    }
}

/// A program M which calls the recursive program AGAIN with the item F, whose first run has the statements `first` and whose second one `second`.
/// AGAIN has a LOCAL-STORAGE item, as Micro Focus refuses its second call else.
fn again(items: &str, length: usize, first: &str, second: &str) -> String {
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 F PIC X({length}).\nPROCEDURE DIVISION.\nCALL \"AGAIN\" USING F\nGOBACK.\nEND PROGRAM M.\n\
         IDENTIFICATION DIVISION.\nPROGRAM-ID. AGAIN RECURSIVE.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{items}01 D PIC 9 VALUE 0.\nLOCAL-STORAGE SECTION.\n01 LO PIC X.\nLINKAGE SECTION.\n01 GIVEN PIC X({length}).\n\
         PROCEDURE DIVISION USING GIVEN.\nADD 1 TO D\nIF D = 1\n{first}ELSE\n{second}END-IF\nGOBACK.\nEND PROGRAM AGAIN.\n"
    )
}

/// DFL-965: a program gives itself its own item, and the second run accepts the parameter from the screen: the value of the item is shown
/// (HRLHLHPDF801), but not with SECURE (HRLHLHPDF50Q). That the two names are one storage is for the run alone: the CALL keeps `alias`.
#[test]
fn an_own_item_which_the_second_run_accepts_hrlhlhpdf801_hrlhlhpdf50q() {
    for (options, is_shown) in [("", true), ("WITH SECURE", false), ("WITH UPDATE", true)] {
        let source = again("01 KEPT PIC X(8).\n", 8, "MOVE \"Tokyo\" TO KEPT\nCALL \"AGAIN\" USING KEPT\n", &format!("ACCEPT GIVEN AT 0101 {options}\n"));
        let folder = std::env::temp_dir().join(format!("cobaltite-accept-again-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("m.cbl"), &source).unwrap();
        for command in ["check", "lint"] {
            let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args([command, "--format", "free", "--dialect", "MF", "m.cbl"]).current_dir(&folder).output().unwrap();
            let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
            assert_eq!(text.contains("KEPT is given a value, but it is never used [DAT001]"), !is_shown, "{command} {options}: {text}");
        }
        let _ = std::fs::remove_dir_all(&folder);
        let graph = graph_with("accept-again", "format = \"free\"\n", &source, &[]);
        let of_again = |verb: &str| with_verb(&graph, verb).into_iter().filter(|s| s.starts_with("statement:AGAIN/")).collect::<Vec<_>>();
        let ([accept], [call]) = (&of_again("ACCEPT")[..], &of_again("CALL")[..]) else { panic!("{options}: {graph:?}") };
        let (implicit, told) = implicit_and_told(&graph, accept, "data:AGAIN/GIVEN");
        // `update` is both.
        let all: BTreeSet<&str> = implicit.iter().chain(&told).flat_map(|a| if a == "update" { vec!["read", "write"] } else { vec![a.as_str()] }).collect();
        assert_eq!(all, if is_shown { BTreeSet::from(["read", "write"]) } else { BTreeSet::from(["write"]) }, "{options}");
        assert!(!options.is_empty() || implicit == ["read"] && told == ["write"], "{implicit:?} {told:?}");
        let call = graph.iter().find(|v| v["id"] == *call).unwrap();
        assert!(call["properties"]["unknown"].as_array().is_some_and(|u| u.iter().any(|r| r == "alias")), "{options}: {call}");
    }
}

/// DFL-966: an item behind a table with DEPENDING ON, which shares storage with the parameter. With ODOSLIDE the second MOVE to it reads the number of
/// occurrences, which the MOVE before it gives (HRLHLHPDF40F); without it none.
#[test]
fn a_shared_item_behind_a_variable_table_hrlhlhpdf40f() {
    let items = "01 KEPT.\n05 N PIC 9.\n05 T PIC X OCCURS 1 TO 8 DEPENDING ON N.\n05 TAIL PIC X(3).\n";
    let source = again(items, 12, "MOVE \"8abcdefghXYZ\" TO KEPT\nCALL \"AGAIN\" USING KEPT\nDISPLAY KEPT\nMOVE 0 TO D\n", "MOVE GIVEN(4:3) TO TAIL\nDISPLAY \"[\" GIVEN \"]\"\nMOVE 1 TO N\nMOVE GIVEN(4:3) TO TAIL\nDISPLAY \"[\" GIVEN \"]\"\n");
    for (directive, slides) in [("$SET ODOSLIDE\n", true), ("", false)] {
        let graph = graph_with("shared-behind-table", "format = \"free\"\n", &format!("{directive}{source}"), &[]);
        let moves: Vec<String> = with_verb(&graph, "MOVE").into_iter().filter(|s| s.starts_with("statement:AGAIN/")).collect();
        let [_, _, _, number, last] = &moves[..] else { panic!("{moves:?}") };
        assert_eq!(uses_of(&graph, last, "data:AGAIN/KEPT.TAIL"), ["write"], "{directive}");
        assert_eq!(implicit_and_told(&graph, last, "data:AGAIN/KEPT.N"), (if slides { vec!["read".to_string()] } else { vec![] }, vec![]), "{directive}");
        assert_eq!(writers_of(&graph, last, "data:AGAIN/KEPT.N").contains(number), slides, "{directive}");
    }
}

/// A project of src/m.cbl and the others: what `run` shows first, the names in the errors of `check` on the size of an argument, and the programs to which the
/// CALLs of the graph go. The caller passes 2 bytes, and each program uses 5. `toml`: what stands behind the settings of the project, in Micro Focus.
fn joined_in_project(name: &str, toml: &str, sources: &[String]) -> (String, BTreeSet<String>, BTreeSet<String>) {
    let root: PathBuf = std::env::temp_dir().join(format!("cobaltite-graph-joined-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("cobaltite.toml"), format!("[project]\nname = \"p\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n{toml}")).unwrap();
    let files: Vec<String> = (0..sources.len()).map(|i| format!("src/s{i}.cbl")).collect();
    for (file, source) in files.iter().zip(sources) {
        std::fs::write(root.join(file), source).unwrap();
    }
    let does = |command: &[&str]| Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(command).args(&files).current_dir(&root).output().unwrap();
    let run = does(&["run", "--project", "."]);
    let errors = String::from_utf8_lossy(&run.stderr).to_string();
    let first = String::from_utf8_lossy(&run.stdout).lines().next().map(str::to_string);
    let shown = match first {
        Some(first) => first,
        None if errors.contains("UCA082 unspecified") => "UCA082".to_string(),
        // The program was found, but the run stops there: for a program of another dialect the size of its RETURN-CODE is not known.
        None if errors.to_uppercase().contains("THE SIZE OF THE SYSTEM AREA OF SUB IS NOT KNOWN") => "found".to_string(),
        None if errors.contains("there is no program \"SUB\"") => "missing:SUB".to_string(),
        None => errors,
    };
    let check = does(&["check", "--json", "--project", "."]);
    let document: serde_json::Value = serde_json::from_slice(&check.stdout).unwrap_or_else(|e| panic!("{name}: {e}: {}", String::from_utf8_lossy(&check.stderr)));
    let of_size = document["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == "check.calls.size");
    let told = of_size.map(|d| d["text"].as_str().unwrap().split(' ').next().unwrap().to_string()).collect();
    let graph = graph_of(&root, &format!("joined-{name}"));
    let calls = graph.iter().filter(|v| v["label"] == "CALLS").map(|v| v["end"]["id"].as_str().unwrap().trim_start_matches("program:").to_string() + if v["properties"]["ambiguous"] == true { "?" } else { "" }).collect();
    let _ = std::fs::remove_dir_all(&root);
    (shown, told, calls)
}

/// M passes 2 bytes in the CALL of `name`, with ON EXCEPTION if it has a `phrase`.
fn passes_two(first: &str, name: &str, phrase: bool) -> String {
    let phrase = if phrase { " ON EXCEPTION DISPLAY \"none\" END-CALL" } else { "" };
    format!("{first}IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X(2) VALUE \"ab\".\nPROCEDURE DIVISION.\nCALL {name} USING A{phrase}.\nSTOP RUN.\n")
}

fn uses_five(first: &str, name: &str, shows: &str) -> String {
    format!("{first}IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC X(5).\nLINKAGE SECTION.\n01 L PIC X(5).\nPROCEDURE DIVISION USING L.\nDISPLAY \"{shows}\".\nMOVE L TO X.\nGOBACK.\n")
}

const CASE: &str = "$set case\n";

/// CALLS-1431, GRF-122 (HRCDRHCDIR1R, HRLHLHCLANU005; Enterprise COBOL 6.4 Programming Guide, "PGMNAME"; cobc 3.2): files of two dialects, each with the names of
/// its own rules, as `run` has them: IBM in capitals, GnuCOBOL and CASE as written. A program of IBM finds an ENTRY of Micro Focus by the letters of the file with it.
#[test]
fn letters_in_files_of_two_dialects_hrcdrhcdir1r_hrlhlhclanu005() {
    let other = |file: usize, dialect: &str| format!("\n[[override]]\nfiles = \"src/s{file}.cbl\"\ndialect = \"{dialect}\"\n");
    let entry = |name: &str| format!("{CASE}IDENTIFICATION DIVISION.\nPROGRAM-ID. \"P\".\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC X(5).\nLINKAGE SECTION.\n01 L PIC X(5).\nPROCEDURE DIVISION.\nGOBACK.\nENTRY \"{name}\" USING L.\nDISPLAY \"entry\".\nMOVE L TO X.\nGOBACK.\n");
    let after_p = |source: String| source.replace("PROCEDURE DIVISION.\n", "PROCEDURE DIVISION.\nCALL \"P\".\n");
    let mut wrong = Vec::new();
    for (n, (toml, main, sub, shown, told, calls)) in [
        (other(1, "ibm"), passes_two(CASE, "\"sub\"", true), uses_five("", "SUB", "sub"), "none", "", ""),
        (other(1, "ibm"), passes_two(CASE, "\"SUB\"", true), uses_five("", "sub", "sub"), "found", "SUB", "SUB"),
        (other(1, "gc"), passes_two(CASE, "\"SUB\"", true), uses_five("", "sub", "sub"), "none", "", ""),
        (other(1, "gc"), passes_two(CASE, "\"sub\"", true), uses_five("", "sub", "sub"), "found", "SUB", "SUB"),
        (other(0, "ibm"), passes_two("", "\"sub\"", true), uses_five(CASE, "\"sub\"", "sub"), "none", "", ""),
        (other(0, "ibm"), passes_two("", "\"sub\"", true), uses_five(CASE, "\"SUB\"", "sub"), "sub", "SUB", "SUB"),
        (other(0, "gc"), passes_two("", "\"SUB\"", true), uses_five(CASE, "\"sub\"", "sub"), "none", "", ""),
        (other(0, "gc"), passes_two("", "\"sub\"", true), uses_five("$set nocase\n", "sub", "sub"), "none", "", ""),
        (other(0, "ibm"), after_p(passes_two("", "\"E\"", true)), entry("e"), "none", "", "P"),
        (other(0, "ibm"), after_p(passes_two("", "\"e\"", true)), entry("e"), "entry", "E", "P"),
    ].into_iter().enumerate() {
        let found = joined_in_project(&format!("dialects-{n}"), &toml, &[main.clone(), sub.clone()]);
        if found != (shown.to_string(), set_of(told), set_of(calls)) {
            wrong.push(format!("{n}: {found:?}, not {shown} {told} {calls}{toml}\n{main}\n{sub}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}

/// M with an item of 2 bytes which it passes in the CALL of `name`, with ON EXCEPTION.
fn passes_with(first: &str, data: &str, statements: &str, name: &str) -> String {
    passes_two(first, name, true).replacen("PROCEDURE DIVISION.\n", &format!("{data}\nPROCEDURE DIVISION.\n{statements}\n"), 1)
}

/// CALLS-1630 to 1633, 1635, 1640 to 1643, 1654 and 1764, GRF-138, 139 and 141 (HRLHLHPDF804, HRCDRHCDIR1R; Enterprise COBOL 6.4 Programming Guide, "PGMNAME";
/// cobc 3.2): with CASE a name in an item has its letters, by whatever it came there: `check` compares the argument with the program which `run` calls, and the
/// graph joins that. Of "sub" and "SUB" in one item each finds its own program.
#[test]
fn letters_of_a_name_in_an_item_hrlhlhpdf804_hrcdrhcdir1r() {
    let toml = |file: usize, dialect: &str| format!("\n[[override]]\nfiles = \"src/s{file}.cbl\"\ndialect = \"{dialect}\"\n");
    let mf = String::new;
    let quoted = || uses_five(CASE, "\"sub\"", "sub");
    let table = |name: &str| format!("01 F.\n02 F1 PIC X(4) VALUE \"{name}\".\n02 F2 PIC X(4) VALUE \"{name}\".\n01 T REDEFINES F.\n02 E PIC X(4) OCCURS 2.");
    let mut rows: Vec<(&str, String, String, Vec<String>, &str, &str, &str)> = Vec::new();
    for (name, hex, shown, told) in [("sub", "737562", "sub", "SUB"), ("SUB", "535542", "none", "")] {
        let i = "01 I PIC X(8).";
        for (row, data, statements, called) in [
            ("1630", format!("01 I PIC X(8) VALUE \"{name}\"."), String::new(), "I"),
            ("1630", i.to_string(), format!("MOVE \"{name}\" TO I."), "I"),
            ("1630", format!("{i}\n01 J PIC X(8) VALUE \"{name}\"."), "MOVE J TO I.".to_string(), "I"),
            ("1630", format!("{i}\n78 K VALUE \"{name}\"."), "MOVE K TO I.".to_string(), "I"),
            ("1631", format!("78 K VALUE \"{name}\"."), String::new(), "K"),
            ("1631", format!("78 K VALUE X\"{hex}\"."), String::new(), "K"),
            ("1632", table(name), String::new(), "E (1)"),
            ("1633", format!("01 G.\n02 G1 PIC X VALUE \"{}\".\n02 G2 PIC X(3) VALUE \"{}\".", &name[..1], &name[1..]), String::new(), "G"),
        ] {
            rows.push((row, mf(), passes_with(CASE, &data, &statements, called), vec![quoted()], shown, told, told));
        }
        // With NOCASE each finds it.
        rows.push(("1632", mf(), passes_with("$set nocase\n", &table(name), "", "E (1)"), vec![uses_five("$set nocase\n", "SUB", "sub")], "sub", "SUB", "SUB"));
        // Without quotation marks the program's name is sub; the item keeps its letters, with every level of UCA082.
        let item = || passes_with(CASE, &format!("01 I PIC X(8) VALUE \"{name}\"."), "", "I");
        rows.push(("1640", mf(), item(), vec![uses_five(CASE, "sub", "sub")], shown, told, told));
        rows.push(("1640", "\n[unspecified]\nrules = { UCA082 = \"unguaranteed\" }\n".to_string(), item(), vec![uses_five(CASE, "sub", "sub")], shown, told, told));
        // IBM has its names in capitals.
        let (shown, told) = if name == "SUB" { ("found", "SUB") } else { ("none", "") };
        rows.push(("1641", toml(1, "ibm"), item(), vec![uses_five("", "SUB", "sub")], shown, told, told));
    }
    let two = |then: &str| passes_with(CASE, "01 I PIC X(8) VALUE \"sub\".", &format!("CALL I USING A ON EXCEPTION DISPLAY \"none\" END-CALL.\nMOVE \"SUB\" TO I.{then}"), "I");
    let small = || quoted().replace("X(5)", "X(2)");
    rows.push(("1635", mf(), two(""), vec![small(), uses_five(CASE, "\"SUB\"", "SUB")], "sub", "SUB", "SUB@src/s1.cbl SUB@src/s2.cbl"));
    rows.push(("1642", mf(), two(""), vec![small()], "sub", "", "SUB"));
    // Not yet: the letters between files which are not of Micro Focus.
    rows.push(("1643", toml(0, "gc") + &toml(1, "gc"), passes_with("", "01 I PIC X(8) VALUE \"SUB\".", "", "I"), vec![uses_five("", "\"sub\"", "sub")], "none", "SUB", "SUB"));
    for (dialect, own) in [("ibm", "SUBB"), ("gc", "\"subb\"")] {
        rows.push(("1654", toml(0, dialect) + &toml(1, dialect), passes_with("", &table("subb"), "", "E (1)"), vec![uses_five("", own, "sub")], "sub", "SUBB", "SUBB"));
    }
    // Beside a name in other letters, GnuCOBOL calls none.
    rows.push(("1764", toml(0, "gc") + &toml(1, "gc"), passes_with("", &table("subb"), "", "E (1)"), vec![uses_five("", "\"SUBB\"", "sub")], "none", "SUBB", "SUBB"));
    let mut wrong = Vec::new();
    for (n, (row, toml, main, others, shown, told, calls)) in rows.into_iter().enumerate() {
        let sources: Vec<String> = [main].into_iter().chain(others).collect();
        let found = joined_in_project(&format!("items-{n}"), &toml, &sources);
        if found != (shown.to_string(), set_of(told), set_of(calls)) {
            wrong.push(format!("CALLS-{row} {n}: {found:?}, not {shown} {told} {calls}{toml}\n{}", sources.join("\n")));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}

/// GRF-138, 139 (HRLHLHPDF804, HRCDRHCDIR1R): where one of the names in an item finds no program, the statement has `not-found` beside the CALLS of the other, and
/// the missing one is `missing:SUB`, as the program that is there has the id.
#[test]
fn a_name_in_an_item_which_finds_no_program_hrcdrhcdir1r() {
    let case = |source: String, id: &str, name: &str| format!("$set case\n{}", source.replace(&format!("PROGRAM {id}."), &format!("PROGRAM {name}.")).replace(&format!("PROGRAM-ID. {id}."), &format!("PROGRAM-ID. {name}.")));
    let sub = case(named("SUB", "", "", ""), "SUB", "\"sub\"");
    let table = "01 F.\n02 F1 PIC X(4) VALUE \"SUB\".\n02 F2 PIC X(4) VALUE \"sub\".\n01 T REDEFINES F.\n02 E PIC X(4) OCCURS 2.\n01 ME ";
    let item = "01 PN PIC X(8) VALUE \"sub\".\n01 ME ";
    let both = format!("{}MOVE \"SUB\" TO PN.\n{}", call("PN"), call("PN"));
    for (n, (data, body, expected)) in [(table, call("E (1)"), "MAIN>none"), (table, call("E (2)"), "MAIN>SUB"), (item, both.clone(), "MAIN>SUB MAIN>none")].into_iter().enumerate() {
        let main = case(named("MAIN", "", &body, "").replacen("01 ME ", data, 1), "MAIN", "\"MAIN\"");
        let (graph, run, all) = who_calls(&format!("item-missing-{n}"), "mf", &[main, sub.clone()]);
        assert_eq!((&graph, &run), (&set_of(expected), &set_of(expected)), "{n}");
        assert_eq!(all.iter().any(|v| v["id"] == "missing:SUB"), expected.contains("none"), "{n}");
    }
    // GRF-141: a contained program is found in any letters, once for each CALL, and CICS finds a program in any.
    let main = case(named("MAIN", "", &both, &named("MAIN/SUB", "", "", "")).replacen("01 ME ", item, 1), "MAIN", "\"MAIN\"");
    let (graph, run, all) = who_calls("item-contained", "mf", &[main, sub.clone()]);
    assert_eq!((&graph, &run), (&set_of("MAIN>MAIN/SUB"), &set_of("MAIN>MAIN/SUB")));
    assert_eq!(all.iter().filter(|v| v["label"] == "CALLS").count(), 2);
    let link = named("MAIN", "", "EXEC CICS LINK PROGRAM(PN) END-EXEC.\n", "").replacen("01 ME ", "01 PN PIC X(8) VALUE \"SUB\".\n01 ME ", 1);
    assert_eq!(who_calls("item-link", "mf", &[case(link, "MAIN", "\"MAIN\""), sub]).0, set_of("MAIN>SUB"));
}

/// CALLS-1432, GRF-123 (HRCDRHCDIR1R): with UCA082 at `unguaranteed` the name is as it is written, also for check and the graph, where the run goes on without a
/// program. A CALL without a phrase which only the name in capitals finds is still made, as the run would end by the other.
#[test]
fn letters_of_an_accepted_name_hrcdrhcdir1r() {
    let accepted = "\n[unspecified]\nrules = { UCA082 = \"unguaranteed\" }\n";
    let small = || uses_five(CASE, "sub", "small");
    let two = || vec![small(), uses_five(CASE, "\"SUB\"", "capitals")];
    for (n, (toml, name, phrase, others, shown, told, calls)) in [
        ("", "\"SUB\"", true, vec![small()], "none", "", ""),
        (accepted, "\"SUB\"", true, vec![small()], "none", "", ""),
        ("", "\"sub\"", true, vec![small()], "small", "SUB", "SUB"),
        (accepted, "\"sub\"", true, vec![small()], "small", "SUB", "SUB"),
        ("", "\"SUB\"", false, vec![small()], "missing:SUB", "", ""),
        (accepted, "\"SUB\"", false, vec![small()], "missing:SUB", "", ""),
        ("", "\"SUB\"", true, two(), "capitals", "SUB", "SUB@src/s2.cbl"),
        (accepted, "\"SUB\"", true, two(), "capitals", "SUB", "SUB@src/s2.cbl"),
        ("", "\"SUB\"", false, two(), "capitals", "SUB", "SUB@src/s2.cbl"),
        (accepted, "\"SUB\"", false, two(), "capitals", "SUB", "SUB@src/s2.cbl"),
    ].into_iter().enumerate() {
        let sources: Vec<String> = [passes_two(CASE, name, phrase)].into_iter().chain(others).collect();
        let found = joined_in_project(&format!("accepted-{n}"), toml, &sources);
        assert_eq!(found, (shown.to_string(), set_of(told), set_of(calls)), "{n}: {name} {phrase}");
    }
    // The routine has the name too, so the run goes on by the name as it is written: the program does not get the CALL.
    let source = passes_two(CASE, "\"CBL_OR\"", false);
    let (_, told, calls) = joined_in_project("accepted-routine", accepted, &[source, uses_five(CASE, "cbl_or", "small")]);
    assert!(told.is_empty() && !calls.contains("CBL_OR"), "{told:?} {calls:?}");
}

/// CALLS-1433 (ours: as `cobaltite run`; the pages give no order, HRLHLHPDF804): check compares a CALL with a program and not with an ENTRY of its name in another
/// one, as the graph does (GRF-110), whatever the order of the files.
#[test]
fn check_takes_a_program_before_an_entry_as_run() {
    for case in ["$set nocase\n", CASE] {
        let entry = format!("{case}IDENTIFICATION DIVISION.\nPROGRAM-ID. \"P\".\nDATA DIVISION.\nLINKAGE SECTION.\n01 L PIC X(2).\nPROCEDURE DIVISION.\nGOBACK.\nENTRY \"SUB\" USING L.\nDISPLAY L.\nGOBACK.\n");
        let main = passes_two(case, "\"SUB\"", true);
        let program = uses_five(case, "\"SUB\"", "program");
        for (n, sources) in [[main.clone(), entry.clone(), program.clone()], [main, program, entry]].iter().enumerate() {
            let found = joined_in_project(&format!("before-entry-{n}"), "", sources);
            assert_eq!(found, ("program".to_string(), set_of("SUB"), set_of("SUB")), "{case}{n}");
        }
    }
}

/// DFL-991 (HRLHLHPDF40F; cdz1742952471651 of Visual COBOL 12.0; HRDBRHESQL0L of 11.0): the item which a call of OpenESQL gives a value stands behind a table with
/// DEPENDING ON N OF G. With ODOSLIDE each statement which uses it reads N of G, and never the N of another record; without it no N is read.
#[test]
fn values_of_calls_behind_a_variable_table_hrlhlhpdf40f_cdz1742952471651() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("source_cases.json")).unwrap();
    for (id, slides) in [("PHC-129a", true), ("PHC-129b", false), ("PHC-130a", true), ("PHC-130b", false)] {
        let case = rows.as_array().unwrap().iter().find(|c| c["id"] == id).unwrap();
        let source: String = case["files"]["a.cbl"].as_array().unwrap().iter().map(|l| format!("{}\n", l.as_str().unwrap())).collect();
        let graph = graph_with(&id.to_lowercase(), "sql = \"openesql\"\n", &source, &[]);
        let [moves, sql] = ["MOVE", "EXEC SQL"].map(|v| with_verb(&graph, v));
        assert_eq!(moves.len(), 3, "{id}: {moves:?}");
        let of_tail: Vec<&String> = sql.iter().filter(|s| !uses_of(&graph, s, "data:A/G.TAIL").is_empty()).collect();
        assert!(!of_tail.is_empty(), "{id}: no statement uses TAIL");
        for s in of_tail {
            let (implicit, told) = implicit_and_told(&graph, s, "data:A/G.N");
            assert_eq!((implicit.contains(&"read".to_string()), told.is_empty()), (slides, true), "{id} {s}");
            let writers = writers_of(&graph, s, "data:A/G.N");
            assert!(writers.contains(&moves[1]) == slides && !writers.contains(&moves[2]), "{id} {s}: {writers:?}");
        }
        assert!(sql.iter().all(|s| uses_of(&graph, s, "data:A/H.N").is_empty()), "{id}: N of H");
    }
}

/// The data of the rows on tables which a count moves: G is A, T with N occurrences, TAIL and TAIL2.
fn moving_data(t: &str, tail: &str, clauses: &str) -> String {
    format!("DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC 9 VALUE 3{clauses}.\n{OTHERS}01 G{clauses}.\n05 A PIC X.\n05 T PIC {t} OCCURS 2 TO 5 DEPENDING ON N.\n05 TAIL PIC {tail}.\n05 TAIL2 PIC XX.\n")
}

const OTHERS: &str = "01 M PIC 9 VALUE 2.\n01 I PIC 9.\n01 J PIC 9.\n01 Y PIC 9.\n01 X PIC X(20).\n01 YY.\n05 YE PIC X OCCURS 9.\n01 EE.\n05 K PIC X OCCURS 5 INDEXED BY IX IY.\n";

/// G with a second table behind TAIL, counted by M, and TAIL2 behind that.
fn two_tables(clauses: &str) -> String {
    let own = format!("01 N PIC 9 VALUE 3{clauses}.\n01 M PIC 9 VALUE 2{clauses}.\n");
    format!("DATA DIVISION.\nWORKING-STORAGE SECTION.\n{own}01 G{clauses}.\n05 A PIC X.\n05 T PIC X OCCURS 2 TO 5 DEPENDING ON N.\n05 TAIL PIC X.\n05 T2 PIC X OCCURS 1 TO 3 DEPENDING ON M.\n05 TAIL2 PIC XX.\n")
}

/// A group TG behind T, with a table which M counts from outside: what M does not count stays when TG is written. The data and the statements.
fn with_group(clauses: &str, first: &str) -> (String, String) {
    let data = format!("DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC 9 VALUE 2{clauses}.\n01 M PIC 9 VALUE 3{clauses}.\n01 G{clauses}.\n05 T PIC X OCCURS 2 TO 5 DEPENDING ON N.\n05 TG.\n10 B PIC X.\n10 T2 PIC X OCCURS 1 TO 3 DEPENDING ON M.\n");
    (data, format!("{first}MOVE \"z\" TO T2(3). MOVE 1 TO M. MOVE \"ab\" TO TG. MOVE 3 TO M. DISPLAY T2(3). DISPLAY B. STOP RUN."))
}

/// A program of a row: its row, the folder with the settings, the line before it, what stands behind its name, its data with the header, its statements, the programs
/// behind them, and what the graph has to have.
struct Moving<'a>(&'a str, &'a str, &'a str, &'a str, String, &'a str, &'a str, &'a [&'a str]);

/// What is wrong with the rows.
fn wrong_of(rows: Vec<Moving>) -> Vec<String> {
    let selection = selection::Selection::given();
    let mut wrong = Vec::new();
    for (n, Moving(row, folder, before, clauses, data, statements, others, expected)) in rows.into_iter().enumerate().filter(|(_, m)| selection.has(m.0)) {
        let root: PathBuf = std::env::temp_dir().join(format!("cobaltite-graph-moving-{row}-{n}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("src")).unwrap();
        std::fs::copy(cases().join(folder).join("cobaltite.toml"), root.join("cobaltite.toml")).unwrap();
        let header = if data.contains("PROCEDURE DIVISION") { "" } else { "PROCEDURE DIVISION.\n" };
        let source = format!("{before}IDENTIFICATION DIVISION.\nPROGRAM-ID. PPPPPP{clauses}.\n{data}{header}{statements}\n{others}");
        std::fs::write(root.join("src/p.cbl"), &source).unwrap();
        let found = found(&graph_of(&root, &format!("moving-{row}-{n}"))).remove("PPPPPP").unwrap();
        let _ = std::fs::remove_dir_all(&root);
        wrong.extend(expected.iter().filter_map(|e| Some(format!("{row} {folder} {statements}\n    {e}: {}", difference(&found, e)?))));
    }
    wrong
}

const SLIDES: &str = "$SET ODOSLIDE\n";
const P206: &str = "MOVE 4 TO N. MOVE \"1\" TO T(1). MOVE \"3\" TO T(3). MOVE \"4\" TO T(4). MOVE 2 TO N. DISPLAY TAIL. STOP RUN.";

/// DFL-993 to 1002, 1006, 1007, 1010, 1029, 1059 to 1061, 1068, 1069, 1072 to 1079 (Enterprise COBOL 6.4 Language Reference SC27-8713-03, p. 206; HRLHLHPDF40F of Enterprise Developer 2.1): an item behind a table with
/// DEPENDING ON shows what was written where a new count puts it, and only what is still there.
#[test]
fn items_which_a_count_moves_sc27_8713_03_p_206_hrlhlhpdf40f() {
    let x = |tail: &str| moving_data("X", tail, "");
    let nested = "DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 M PIC 9 VALUE 1.\n01 H.\n05 E OCCURS 3.\n10 C PIC X OCCURS 1 TO 5 DEPENDING ON M.\n10 K PIC XX.\n".to_string();
    let file = "ENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT F ASSIGN TO \"F\".\n";
    let records = format!("{file}DATA DIVISION.\nFILE SECTION.\nFD F.\n01 H.\n05 E OCCURS 3.\n10 C PIC X OCCURS 1 TO 5 DEPENDING ON M.\n10 K PIC XX.\n01 H2.\n05 FILLER PIC XXX.\n05 P2 PIC X.\n05 FILLER PIC XXX.\n05 P7 PIC X.\nWORKING-STORAGE SECTION.\n01 M PIC 9 VALUE 1.\n");
    let two_records = format!("{file}DATA DIVISION.\nFILE SECTION.\nFD F.\n01 G.\n05 A PIC X.\n05 T PIC X OCCURS 2 TO 5 DEPENDING ON N.\n05 TAIL PIC X.\n01 G2.\n05 T2 PIC X OCCURS 1 TO 3 DEPENDING ON M.\n05 Z2 PIC X.\nWORKING-STORAGE SECTION.\n01 N PIC 9.\n01 M PIC 9.\n");
    let counted = "DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC X(20).\n01 G.\n05 N PIC 9.\n05 T PIC X OCCURS 2 TO 5 DEPENDING ON N.\n05 TAIL PIC XX.\n".to_string();
    let renamed = format!("{}66 R1 RENAMES A THRU T.\n66 R2 RENAMES TAIL.\n", x("XX"));
    let nested_odo = "DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC 9 VALUE 3.\n01 M PIC 9 VALUE 2.\n01 G.\n05 A PIC X.\n05 U OCCURS 2 TO 5 DEPENDING ON N.\n10 T PIC X OCCURS 1 TO 3 DEPENDING ON M.\n05 TAIL PIC X.\n".to_string();
    let redef_odo = "DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC 9 VALUE 3.\n01 G.\n05 A PIC X.\n05 B PIC X(4).\n05 R REDEFINES B PIC X(4).\n05 U OCCURS 2 TO 5 DEPENDING ON N.\n10 T PIC X(3).\n05 TAIL PIC X.\n".to_string();
    let sync_odo = "DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC 9 VALUE 3.\n01 G.\n05 A PIC X.\n05 U OCCURS 2 TO 5 DEPENDING ON N.\n10 T PIC X(3).\n05 S PIC X SYNCHRONIZED.\n05 TAIL PIC X.\n".to_string();
    let long_redef = "DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC 9 VALUE 3.\n01 G.\n05 A PIC X.\n05 B PIC X(2).\n05 R REDEFINES B PIC X(9).\n05 U OCCURS 2 TO 5 DEPENDING ON N.\n10 T PIC X(3).\n05 TAIL PIC X.\n".to_string();
    let bit_tail = "DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC 9 VALUE 3.\n01 G.\n05 A PIC X.\n05 T PIC X OCCURS 2 TO 5 DEPENDING ON N.\n05 TAIL PIC 1 BIT.\n".to_string();
    let bit_table = "DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC 9 VALUE 3.\n01 G.\n05 A PIC X.\n05 U OCCURS 2 TO 5 DEPENDING ON N.\n10 V PIC 1(4) BIT OCCURS 2.\n".to_string();
    let group = "MOVE 4 TO N. MOVE \"3\" TO T(3). MOVE \"aa\" TO TAIL. MOVE X TO G. DISPLAY TAIL. STOP RUN.";
    let of_m = "MOVE 2 TO N. MOVE \"a\" TO TAIL. MOVE 3 TO M. MOVE \"b\" TO TAIL. DISPLAY TAIL. STOP RUN.";
    let wrong = wrong_of(vec![
        Moving("DFL-993", "ibm", "", "", x("XX"), P206, "", &["reach 6:TAIL<3,4"]),
        Moving("DFL-994", "mf", SLIDES, "", x("XX"), P206, "", &["reach 6:TAIL<3,4"]),
        Moving("DFL-995", "ibm", "", "", x("XX"), "MOVE 2 TO N. MOVE \"bb\" TO TAIL. MOVE 5 TO N. DISPLAY T(3). DISPLAY T(1). DISPLAY A. STOP RUN.", "", &["reach 4:T<2", "reach 5:T<", "reach 6:A<"]),
        Moving("DFL-996", "ibm", "", "", x("XXX"), "MOVE 4 TO N. MOVE \"aaa\" TO TAIL. MOVE 2 TO N. MOVE \"bbb\" TO TAIL. MOVE 3 TO N. DISPLAY TAIL. STOP RUN.", "", &["reach 6:TAIL<2,4"]),
        Moving("DFL-997", "ibm", "", "", x("XX"), "MOVE 2 TO N. MOVE \"aa\" TO TAIL. MOVE \"bb\" TO TAIL. DISPLAY TAIL. MOVE 4 TO N. DISPLAY TAIL. STOP RUN.", "", &["reach 4:TAIL<3", "reach 6:TAIL<3"]),
        Moving("DFL-998", "ibm", "", "", x("XX"), "MOVE \"3\" TO T(3). MOVE \"aa\" TO TAIL. MOVE \"bb\" TO TAIL. DISPLAY TAIL. DISPLAY T(3). STOP RUN.", "", &["reach 4:TAIL<3", "reach 5:T<1"]),
        Moving("DFL-999", "mf", "", "", x("XX"), P206, "", &["reach 6:TAIL<"]),
        Moving("DFL-1000", "ibm", "", "", x("XX"), "MOVE 2 TO N. MOVE \"aa\" TO TAIL2. MOVE 4 TO N. DISPLAY TAIL. STOP RUN.", "", &["reach 4:TAIL<2"]),
        Moving("DFL-1001", "ibm", "", "", x("XX"), "PERFORM VARYING N FROM 5 BY -1 UNTIL N < 3 MOVE N TO T(N) DISPLAY TAIL END-PERFORM. STOP RUN.", "", &["reach 3:TAIL<2"]),
        Moving("DFL-1002", "ibm", "", "", counted.clone(), group, "", &["reach 5:TAIL<4"]),
        Moving("DFL-1002", "mf", SLIDES, "", counted, group, "", &["reach 5:TAIL<4"]),
        Moving("DFL-1006", "ibm", "", "", nested, "MOVE 4 TO M. MOVE \"x\" TO C(1 4). MOVE 2 TO M. DISPLAY K(1). MOVE 1 TO M. DISPLAY C(2 1). STOP RUN.", "", &["reach 4:K<2", "reach 6:C<2"]),
        Moving("DFL-1007", "fj", "", "", x("XX"), P206, "", &["reach 6:TAIL<3,4"]),
        Moving("DFL-1010", "ibm", "", "", x("XX"), "MOVE 4 TO N. MOVE \"aa\" TO TAIL. MOVE 2 TO N. MOVE \"bb\" TO TAIL. DISPLAY G. STOP RUN.", "", &["reach 5:G<2,4"]),
        Moving("DFL-1029", "ibm", "", "", two_tables(""), of_m, "", &["reach 5:TAIL<4"]),
        Moving("DFL-1029", "ibm", "", "", two_records, of_m, "", &["reach 5:TAIL<4"]),
        Moving("DFL-1029", "ibm", "", "", two_tables(""), "MOVE 2 TO N. MOVE \"a\" TO TAIL2. MOVE 3 TO M. MOVE \"b\" TO TAIL2. MOVE 2 TO M. DISPLAY TAIL2. STOP RUN.", "", &["reach 6:TAIL2<2,4"]),
        Moving("DFL-1059", "ibm", "", "", renamed, "MOVE 4 TO N. MOVE \"x\" TO R1. MOVE 2 TO N. DISPLAY TAIL. DISPLAY A. MOVE \"yy\" TO R2. DISPLAY TAIL. STOP RUN.", "", &["reach 4:TAIL<2", "reach 5:A<2", "reach 7:TAIL<6"]),
        Moving("DFL-1060", "ibm", "", "", x("XX"), "PERFORM 3 TIMES MOVE I TO N MOVE \"aa\" TO TAIL MOVE \"bb\" TO TAIL DISPLAY TAIL END-PERFORM. STOP RUN.", "", &["reach 5:TAIL<4"]),
        // A mark holds in the loop, though the way into it has none (B1).
        Moving("DFL-1060", "ibm", "", "", x("XX"), "MOVE \"3\" TO T(3). MOVE \"cc\" TO TAIL. PERFORM 3 TIMES DISPLAY TAIL MOVE I TO N MOVE \"bb\" TO TAIL END-PERFORM. STOP RUN.", "", &["reach 4:TAIL<2,6"]),
        Moving("DFL-1061", "ibm", "", "", x("X"), "PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3 MOVE I TO T(I) DISPLAY TAIL ADD 1 TO N END-PERFORM. STOP RUN.", "", &["reach 3:TAIL<2"]),
        Moving("DFL-1061", "ibm", "", "", x("X"), "PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3 MOVE I TO TAIL ADD 1 TO N END-PERFORM. DISPLAY T(3). STOP RUN.", "", &["reach 4:T<2"]),
        Moving("DFL-1068", "ibm", "", "", x("XXX"), "MOVE 4 TO N. MOVE \"aaa\" TO TAIL. MOVE 2 TO N. MOVE \"bbb\" TO TAIL. DISPLAY TAIL. STOP RUN.", "", &["reach 5:TAIL<4"]),
        // ACCEPT can leave the item as it was, so it hides nothing (B2).
        Moving("DFL-1068", "ibm", "", "", x("XXX"), "MOVE 4 TO N. MOVE \"aaa\" TO TAIL. MOVE 2 TO N. ACCEPT TAIL. DISPLAY TAIL. STOP RUN.", "", &["reach 5:TAIL<2,4"]),
        // A group which moves leaves what its table does not count (P. 205: the length by the count outside of it).
        Moving("DFL-1068", "ibm", "", "", with_group("", "").0, &with_group("", "").1, "", &["reach 5:T2<1,3", "reach 6:B<3"]),
        Moving("DFL-1068", "mf", SLIDES, "", with_group("", "").0, &with_group("", "").1, "", &["reach 5:T2<1,3", "reach 6:B<3"]),
        Moving("DFL-1069", "ibm", "", "", records.clone(), "MOVE \"z\" TO C(2 1). DISPLAY P2. STOP RUN.", "", &["reach 2:P2<1"]),
        Moving("DFL-1072", "ibm", "", "", records, "MOVE \"a\" TO P7. MOVE \"z\" TO C(2 1). DISPLAY P7. STOP RUN.", "", &["reach 3:P7<1,2"]),
        // Nested tables which depend on a count: the room is computed recursively, the least totals of the tables' elements times their counts.
        Moving("DFL-1073", "ibm", "", "", nested_odo.clone(), "MOVE \"a\" TO A. MOVE 4 TO N. DISPLAY TAIL. STOP RUN.", "", &["reach 3:TAIL<"]),
        Moving("DFL-1074", "ibm", "", "", nested_odo, "MOVE \"z\" TO T(1 1). MOVE 4 TO N. DISPLAY TAIL. STOP RUN.", "", &["reach 3:TAIL<"]),
        // A REDEFINES adds no storage and starts at the item it redefines; a SYNCHRONIZED item has no computed least place.
        Moving("DFL-1075", "ibm", "", "", redef_odo, "MOVE \"a\" TO A. MOVE 4 TO N. DISPLAY TAIL. STOP RUN.", "", &["reach 3:TAIL<"]),
        Moving("DFL-1076", "ibm", "", "", sync_odo, "MOVE \"a\" TO A. MOVE 4 TO N. DISPLAY TAIL. STOP RUN.", "", &["reach 3:TAIL<1"]),
        // A longer redefinition extends the least place of what follows.
        Moving("DFL-1077", "ibm", "", "", long_redef, "MOVE \"r\" TO R. MOVE 4 TO N. DISPLAY TAIL. STOP RUN.", "", &["reach 3:TAIL<"]),
        // A USAGE BIT item behind a table has room ANYWHERE; a USAGE BIT table inside a clean outer table gets the outer room.
        Moving("DFL-1078", "mf", SLIDES, "", bit_tail, "MOVE \"a\" TO A. MOVE 4 TO N. DISPLAY TAIL. STOP RUN.", "", &["reach 3:TAIL<1"]),
        Moving("DFL-1079", "mf", SLIDES, "", bit_table, "MOVE \"a\" TO A. MOVE 4 TO N. DISPLAY V(1 1). STOP RUN.", "", &["reach 3:V<"]),
    ]);
    assert!(wrong.is_empty(), "{} wrong:\n{}", wrong.len(), wrong.join("\n"));
}

/// DFL-1003, 1005, 1009, 1036 to 1038, 1058 and 1062 (SC27-8713-03, p. 206; HRLHLHPDF40F): each statement which can change the count, and the way to the next call.
#[test]
fn what_changes_the_count_of_a_table_sc27_8713_03_p_206() {
    let x = || moving_data("X", "XX", "");
    let nine = || moving_data("9", "9", "");
    let table = "01 G.\n05 A PIC X.\n05 T PIC X OCCURS 2 TO 5 DEPENDING ON N.\n05 TAIL PIC XX.\n";
    let with = |before: &str, count: &str, linkage: &str| format!("{before}WORKING-STORAGE SECTION.\n01 X PIC X(20).\n{count}{table}{linkage}");
    let file = "ENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT F ASSIGN TO \"F\".\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 R.\n05 N PIC 9.\n05 R2 PIC X(9).\n";
    let linked = "LINKAGE SECTION.\n01 L.\n05 N PIC 9.\n01 P POINTER.\n";
    let changed = |statement: &str| format!("MOVE \"3\" TO T(3). {statement} DISPLAY TAIL. STOP RUN.");
    let one = &["reach 3:TAIL<1"][..];
    let inner = "IDENTIFICATION DIVISION.\nPROGRAM-ID. INN.\nPROCEDURE DIVISION.\nMOVE 2 TO N.\nEXIT PROGRAM.\nEND PROGRAM INN.\nEND PROGRAM PPPPPP.\n";
    let (accepts, calls, reads, moves, sets, given, inside) =
        (changed("ACCEPT N."), changed("CALL \"S\" USING N."), changed("READ F."), changed("MOVE X TO H."), changed("SET ADDRESS OF L TO ADDRESS OF Q."), changed("SET ADDRESS OF L TO P."), changed("CALL \"INN\"."));
    let global = x().replace("01 N PIC 9 VALUE 3.", "01 N PIC 9 VALUE 3 GLOBAL.");
    let called = "DISPLAY TAIL. MOVE \"3\" TO T(3). GOBACK.";
    let wrong = wrong_of(vec![
        Moving("DFL-1003", "ibm", "", "", x(), &accepts, "", one),
        Moving("DFL-1003", "ibm", "", "", x(), &calls, "", one),
        Moving("DFL-1003", "ibm", "", "", with(file, "", ""), &reads, "", one),
        Moving("DFL-1003", "ibm", "", "", with("DATA DIVISION.\n", "01 H.\n05 N PIC 9.\n05 H2 PIC X.\n", ""), &moves, "", one),
        Moving("DFL-1003", "ibm", "", "", with("DATA DIVISION.\n", "01 Q PIC X.\n", linked), &sets, "", one),
        Moving("DFL-1062", "ibm", "", "", with("DATA DIVISION.\n", "", linked) + "PROCEDURE DIVISION USING P.\n", &given, "", &["reach 3:TAIL<1", "among 2=address"]),
        Moving("DFL-1005", "ibm", "", "", global, &inside, inner, one),
        Moving("DFL-1009", "ibm", "", "", with("DATA DIVISION.\n", "", "LINKAGE SECTION.\n01 N PIC 9.\n") + "PROCEDURE DIVISION USING N.\n", called, "", &["reach 1:TAIL<2"]),
        Moving("DFL-1036", "ibm", "", "", nine(), "MOVE 2 TO N. CALL \"S\" USING TAIL N. DISPLAY T(3). STOP RUN.", "", &["reach 3:T<2"]),
        Moving("DFL-1037", "ibm", "", "", nine(), "MOVE 2 TO N. CALL \"S\" USING N TAIL. DISPLAY T(3). STOP RUN.", "", &["reach 3:T<2"]),
        Moving("DFL-1038", "ibm", "", "", nine(), "MOVE 2 TO N. UNSTRING X DELIMITED BY SPACE INTO TAIL N. DISPLAY T(3). STOP RUN.", "", &["reach 3:T<2"]),
        Moving("DFL-1038", "ibm", "", "", with(file, "", ""), "MOVE 2 TO N. READ F INTO G. DISPLAY T(3). STOP RUN.", "", &["reach 3:T<2"]),
        Moving(
            "DFL-1058",
            "mf",
            "$SET ODOSLIDE STICKY-LINKAGE\"2\"\n",
            " INITIAL",
            format!("DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC 9 VALUE 2.\nLINKAGE SECTION.\n01 Z PIC X.\n{table}PROCEDURE DIVISION USING Z.\n"),
            "DISPLAY TAIL. MOVE 4 TO N. MOVE \"3\" TO T(3). GOBACK.",
            "",
            &["reach 1:TAIL<3"],
        ),
    ]);
    assert!(wrong.is_empty(), "{} wrong:\n{}", wrong.len(), wrong.join("\n"));
}

/// DFL-1008, 1028, 1030, 1035, 1039, 1040, 1042 to 1049, 1055 to 1057 and 1063 (SC27-8713-03, pp. 206, 298, 401, 436; HRLHLHPDFA02, HRLHLHPDF90B, HRLHLHPDFB01; RM/COBOL Language Reference 12, pp. 405, 406): a statement
/// which changes the count and uses an item behind the table, by the order of the two.
#[test]
fn order_in_a_statement_which_changes_the_count_sc27_8713_03_p_298() {
    let nine = || moving_data("9", "9", "");
    let x = || moving_data("X", "X", "").replace("05 TAIL2 PIC XX.", "05 TAIL2 PIC X.");
    let groups = |h: &str, count: &str| format!("DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 H.\n{h}01 G.\n05 N PIC 9.\n05 A PIC X.\n05 T PIC 9 OCCURS 2 TO 5 DEPENDING ON N OF {count}.\n05 TAIL PIC 9.\n");
    let (tail_first, n_first) = ("05 TAIL PIC 9.\n05 N PIC 9.\n", "05 N PIC 9.\n05 TAIL PIC 9.\n");
    let file = "ENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT F ASSIGN TO \"F\".\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 R.\n05 N PIC 9.\n05 R2 PIC X(9).\n";
    let written = || nine().replace("DATA DIVISION.\n", file).replace("01 N PIC 9 VALUE 3.\n", "");
    let corresponding = "MOVE 2 TO N OF G. MOVE CORRESPONDING H TO G. DISPLAY T(3). STOP RUN.";
    let wrong = wrong_of(vec![
        Moving("DFL-1008", "ibm", "", "", nine(), "MOVE 4 TO N. MOVE 3 TO T(3). SUBTRACT 2 FROM N TAIL. STOP RUN.", "", &["reach 3:TAIL<2"]),
        Moving("DFL-1028", "ibm", "", "", nine(), "MOVE 2 TO N. MOVE 4 TO TAIL N. DISPLAY T(3). STOP RUN.", "", &["reach 3:T<2"]),
        Moving("DFL-1035", "ibm", "", "", nine(), "MOVE 2 TO N. MOVE 4 TO N TAIL. DISPLAY T(3). STOP RUN.", "", &["reach 3:T<"]),
        Moving("DFL-1039", "mf", SLIDES, "", nine(), "MOVE 2 TO N. INITIALIZE TAIL N REPLACING NUMERIC BY 4. DISPLAY T(3). STOP RUN.", "", &["reach 3:T<2"]),
        Moving("DFL-1040", "ibm", "", "", nine(), "MOVE 4 TO N. MOVE 3 TO T(3). SUBTRACT 2 FROM TAIL N. STOP RUN.", "", &["reach 3:TAIL<"]),
        Moving("DFL-1030", "ibm", "", "", nine(), "MOVE 4 TO N. MOVE 3 TO T(3). MOVE 5 TO TAIL. MOVE TAIL TO N Y. DISPLAY Y. STOP RUN.", "", &["reach 4:TAIL<3"]),
        Moving("DFL-1042", "ibm", "", "", x(), "MOVE 2 TO N. MOVE \"3\" TO TAIL2. MOVE \"a\" TO TAIL. SET IX TO 1. SEARCH K VARYING N WHEN TAIL = \"3\" CONTINUE END-SEARCH. STOP RUN.", "", &["reach 5:TAIL<2,3"]),
        Moving("DFL-1043", "ibm", "", "", groups(tail_first, "G"), corresponding, "", &["reach 3:T<2"]),
        Moving("DFL-1043", "ibm", "", "", groups(n_first, "G"), corresponding, "", &["reach 3:T<2"]),
        Moving("DFL-1044", "ibm", "", "", x(), "MOVE 2 TO N. MOVE \"b\" TO TAIL2. INSPECT TAIL TALLYING N FOR ALL \"a\" REPLACING ALL \"b\" BY \"c\". STOP RUN.", "", &["reach 3:TAIL<2"]),
        Moving("DFL-1045", "mf", SLIDES, "", nine(), "MOVE 4 TO N. MOVE 3 TO T(3). PERFORM VARYING N FROM 2 BY 1 UNTIL N > 2 AFTER J FROM TAIL BY 1 UNTIL J > 5 CONTINUE END-PERFORM. STOP RUN.", "", &["reach 3:TAIL<2"]),
        Moving("DFL-1046", "mf", SLIDES, "", nine(), "MOVE 4 TO N. MOVE 3 TO T(3). INITIALIZE N Y REPLACING NUMERIC BY TAIL. STOP RUN.", "", &["reach 3:TAIL<2"]),
        Moving("DFL-1047", "ibm", "", "", groups(n_first, "H"), "MOVE 4 TO N OF H. MOVE 2 TO N OF G. MOVE 3 TO T(3). MOVE CORRESPONDING G TO H. STOP RUN.", "", &["reach 4:G.TAIL<3"]),
        Moving("DFL-1048", "ibm", "", "", nine(), "MOVE 4 TO N. MOVE 3 TO T(3). MOVE 2 TO M. STRING A TAIL DELIMITED BY SIZE INTO X WITH POINTER N. STOP RUN.", "", &["reach 4:TAIL<2"]),
        Moving("DFL-1049", "ibm", "", "", nine(), "MOVE 4 TO N. MOVE 3 TO T(3). COMPUTE N Y = TAIL + 1. STOP RUN.", "", &["reach 3:TAIL<"]),
        Moving("DFL-1049", "ibm", "", "", nine(), "MOVE 4 TO N. MOVE 3 TO T(3). CALL \"S\" USING N BY CONTENT TAIL. STOP RUN.", "", &["reach 3:TAIL<"]),
        Moving("DFL-1049", "ibm", "", "", written(), "MOVE 4 TO N. MOVE 3 TO T(3). WRITE R FROM TAIL. STOP RUN.", "", &["reach 3:TAIL<"]),
        Moving("DFL-1055", "ibm", "", "", nine(), "MOVE 4 TO N. MOVE 3 TO T(3). MOVE 1 TO TAIL. MOVE 2 TO N YE(TAIL). STOP RUN.", "", &["reach 4:TAIL<2,3"]),
        Moving("DFL-1055", "ibm", "", "", nine(), "MOVE 4 TO N. MOVE 3 TO T(3). MOVE 1 TO TAIL. MOVE 2 TO YE(TAIL) N. STOP RUN.", "", &["reach 4:TAIL<3"]),
        Moving("DFL-1056", "ibm", "", "", written(), "MOVE 4 TO N. MOVE 3 TO T(3). WRITE R FROM TAIL2 AFTER ADVANCING TAIL LINES. STOP RUN.", "", &["reach 3:TAIL<2", "reach 3:TAIL2<"]),
        Moving("DFL-1057", "rm", "", "", nine(), "MOVE 4 TO N. MOVE 3 TO T(3). MOVE 1 TO TAIL. SET N TO IX IY TO TAIL. STOP RUN.", "", &["reach 4:TAIL<2,3"]),
        Moving("DFL-1063", "ibm", "", "", groups(n_first, "G"), "MOVE 2 TO N OF G. MOVE 1 TO TAIL OF G. MOVE CORRESPONDING H TO G. MOVE 3 TO N OF G. DISPLAY T(3). STOP RUN.", "", &["reach 5:T<2,3"]),
    ]);
    assert!(wrong.is_empty(), "{} wrong:\n{}", wrong.len(), wrong.join("\n"));
}

/// DFL-1004, 1041, 1070 and 1071 (SC27-8713-03, p. 206): the table is GLOBAL or EXTERNAL. The order of the changes is not looked at there, so an edge can be too much and none too little.
#[test]
fn shared_items_which_a_count_moves_sc27_8713_03_p_206() {
    let global = |t: &str, tail: &str| moving_data(t, tail, " GLOBAL");
    let inner = |statement: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. INN.\nPROCEDURE DIVISION.\n{statement}\nEXIT PROGRAM.\nEND PROGRAM INN.\nEND PROGRAM PPPPPP.\n");
    let (changes, idle) = (inner("MOVE 2 TO N."), inner("CONTINUE."));
    let external = "END PROGRAM PPPPPP.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC 9 EXTERNAL.\nPROCEDURE DIVISION.\nMOVE 2 TO N.\nEXIT PROGRAM.\nEND PROGRAM S.\n";
    let table = "01 G GLOBAL.\n05 A PIC X.\n05 T PIC X OCCURS 2 TO 5 DEPENDING ON N.\n05 TAIL PIC XX.\n";
    let passed = |linkage: &str, header: &str| format!("DATA DIVISION.\nWORKING-STORAGE SECTION.\n{table}LINKAGE SECTION.\n{linkage}PROCEDURE DIVISION USING {header}.\n");
    let wrong = wrong_of(vec![
        Moving("DFL-1004", "ibm", "", "", global("X", "XX"), "MOVE \"3\" TO T(3). CALL \"INN\". DISPLAY TAIL. STOP RUN.", &changes, &["reach 3:TAIL<1"]),
        Moving("DFL-1004", "ibm", "", "", moving_data("X", "XX", " EXTERNAL").replace(" VALUE 3 EXTERNAL", " EXTERNAL"), "MOVE \"3\" TO T(3). CALL \"S\". DISPLAY TAIL. STOP RUN.", external, &["reach 3:TAIL<1"]),
        Moving("DFL-1041", "ibm", "", "", global("9", "9"), "MOVE 2 TO N. MOVE 4 TO TAIL N. DISPLAY T(3). STOP RUN.", &idle, &["reach 3:T<2"]),
        Moving("DFL-1041", "ibm", "", "", two_tables(" GLOBAL"), "MOVE 2 TO N. MOVE \"a\" TO TAIL. MOVE 3 TO M. MOVE \"b\" TO TAIL. DISPLAY TAIL. STOP RUN.", &idle, &["reach 5:TAIL<2,4"]),
        Moving("DFL-1041", "ibm", "", "", two_tables(" GLOBAL"), "MOVE \"a\" TO TAIL. MOVE 3 TO M. MOVE \"b\" TO TAIL. DISPLAY TAIL. STOP RUN.", &idle, &["reach 4:TAIL<3"]),
        Moving("DFL-1041", "ibm", "", "", global("9", "9"), "MOVE 4 TO N. MOVE 3 TO T(3). MOVE 5 TO TAIL. MOVE TAIL TO N Y. DISPLAY Y. STOP RUN.", &idle, &["reach 4:TAIL<2,3"]),
        Moving("DFL-1041", "ibm", "", "", with_group(" GLOBAL", "").0, &with_group(" GLOBAL", "").1, &idle, &["reach 5:T2<1,3", "reach 6:B<3"]),
        // N changes by the name of an item of the linkage section alone.
        Moving("DFL-1071", "ibm", "", "", format!("DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC 9 VALUE 4.\n{table}LINKAGE SECTION.\n01 L PIC 9.\n"), "SET ADDRESS OF L TO ADDRESS OF N. MOVE \"3\" TO T(3). MOVE 2 TO L. DISPLAY TAIL. STOP RUN.", &idle, &["reach 4:TAIL<2"]),
        Moving("DFL-1070", "ibm", "", "", passed("01 N PIC 9.\n", "N"), "DISPLAY TAIL. MOVE \"3\" TO T(3). GOBACK.", &idle, &["reach 1:TAIL<2"]),
        Moving("DFL-1071", "ibm", "", "", passed("01 L.\n05 N PIC 9.\n01 P POINTER.\n", "P"), "MOVE \"3\" TO T(3). SET ADDRESS OF L TO P. DISPLAY TAIL. STOP RUN.", &idle, &["reach 3:TAIL<1"]),
    ]);
    assert!(wrong.is_empty(), "{} wrong:\n{}", wrong.len(), wrong.join("\n"));
}

/// DFL-1031 (ours): 300 and 3000 items behind a table, 3000 MOVE to and from them and 30 changes of the count, in own and in GLOBAL storage, with one count and with three:
/// the time beside that without ODOSLIDE. Our bound, measured: at most 2.5 times the time and 500 MB of peak memory for 300 items with up to three
/// counts, including GLOBAL, and at most 1.5 times for 3,000 items (the ratio depends on machine load; the bounds leave margin). Ignored by default: run it by name in release with
/// `cargo test --release -p cobaltite-cli --test graph_cases -- --ignored --nocapture cost_of_items_which_a_count_moves`.
#[test]
#[ignore = "cost: run by name in release"]
fn cost_of_items_which_a_count_moves() {
    let source = |tables: usize, fields: usize, clauses: &str| {
        let counts: String = (0..tables).map(|t| format!("01 N{t} PIC 9 VALUE 3{clauses}.\n")).collect();
        let own: String = (0..tables).map(|t| format!("05 T{t} PIC X OCCURS 2 TO 5 DEPENDING ON N{t}.\n")).collect();
        let items: String = (0..fields).map(|i| format!("05 I{i} PIC X.\n")).collect();
        let moves: String = (0..3000).map(|k| format!("{}{}", if k % 100 == 0 { format!("MOVE {} TO N{}.\n", 2 + k / 100 % 4, k / 100 % tables) } else { String::new() }, if k % 2 == 0 { format!("MOVE \"a\" TO I{}.\n", k * 7 % fields) } else { format!("MOVE I{} TO X.\n", k * 11 % fields) })).collect();
        let inner = if clauses.is_empty() { "" } else { "IDENTIFICATION DIVISION.\nPROGRAM-ID. INN.\nPROCEDURE DIVISION.\nEXIT PROGRAM.\nEND PROGRAM INN.\nEND PROGRAM PPPPPP.\n" };
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. PPPPPP.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC X.\n{counts}01 G{clauses}.\n{own}{items}PROCEDURE DIVISION.\n{moves}STOP RUN.\n{inner}")
    };
    let folder = |name: &str, text: &str| {
        let root: PathBuf = std::env::temp_dir().join(format!("cobaltite-graph-cost-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("src")).unwrap();
        std::fs::copy(cases().join("mf/cobaltite.toml"), root.join("cobaltite.toml")).unwrap();
        std::fs::write(root.join("src/p.cbl"), text).unwrap();
        root
    };
    // The time of `cobaltite analyze` itself, not of reading its output in the test, best of 7 alternating pairs.
    let analyze_once = |name: &str, root: &Path| {
        let out = std::env::temp_dir().join(format!("cobaltite-graph-cost-out-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&out);
        let start = std::time::Instant::now();
        let done = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["analyze", "--compress", "none", "--project"]).arg(root).arg("-o").arg(&out).output().unwrap();
        let elapsed = start.elapsed().as_secs_f64();
        assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
        let _ = std::fs::remove_dir_all(&out);
        elapsed
    };
    let time_pair = |text: String, with_text: String| {
        let (root_without, root_with) = (folder("without", &text), folder("with", &with_text));
        let (mut without, mut with) = (f64::MAX, f64::MAX);
        for _ in 0..7 {
            without = without.min(analyze_once("without", &root_without));
            with = with.min(analyze_once("with", &root_with));
        }
        let _ = std::fs::remove_dir_all(&root_without);
        let _ = std::fs::remove_dir_all(&root_with);
        (without, with)
    };
    // The peak resident set of the analyze process, where `/usr/bin/time -v` is there (Linux).
    let peak = |name: &str, text: String| -> Option<f64> {
        if !cfg!(target_os = "linux") || !Path::new("/usr/bin/time").exists() {
            return None;
        }
        let root = folder(name, &text);
        let out = std::env::temp_dir().join(format!("cobaltite-graph-cost-out-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&out);
        let done = Command::new("/usr/bin/time").arg("-v").arg(env!("CARGO_BIN_EXE_cobaltite")).args(["analyze", "--compress", "none", "--project"]).arg(&root).arg("-o").arg(&out).output().ok()?;
        let mb = String::from_utf8_lossy(&done.stderr).lines().find_map(|l| l.split("Maximum resident set size (kbytes):").nth(1)?.trim().parse::<f64>().ok()).map(|kb| kb / 1024.0);
        let _ = std::fs::remove_dir_all(&root);
        let _ = std::fs::remove_dir_all(&out);
        mb
    };
    let mut wrong = Vec::new();
    for (tables, fields, clauses) in [(1, 300, ""), (3, 300, ""), (1, 300, " GLOBAL"), (3, 300, " GLOBAL"), (1, 3000, ""), (3, 3000, ""), (1, 3000, " GLOBAL")] {
        let text = source(tables, fields, clauses);
        let with_text = format!("{SLIDES}{text}");
        let (without, with) = time_pair(text, with_text.clone());
        // The ratio depends on machine load; the bounds are our own aim with margin (design, "What it costs").
        let limit = if fields <= 300 { 2.5 } else { 1.5 };
        println!("{tables} counts, {fields} items{clauses}: {without:.2} s without ODOSLIDE, {with:.2} s with it: {:.2} (bound {limit})", with / without);
        if with > without * limit {
            wrong.push(format!("{tables} counts, {fields} items{clauses}: {without:.2} s, {with:.2} s, over {limit} times"));
        }
        if fields <= 300 {
            if let Some(mb) = peak("memory", with_text) {
                println!("{tables} counts, {fields} items{clauses}: {mb:.0} MB peak");
                if mb > 500.0 {
                    wrong.push(format!("{tables} counts, {fields} items{clauses}: {mb:.0} MB, over 500 MB"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// CALLS-1199 (Enterprise COBOL 6.4 Language Reference, p. 264): SET ADDRESS OF an item which redefines another: the graph has one
/// holder of the address for A and B, so a write through B reaches the read of W, as DFL-820 for SET ADDRESS OF A.
#[test]
fn set_address_of_a_redefining_item_p264() {
    let root: PathBuf = std::env::temp_dir().join(format!("cobaltite-graph-t1140-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::copy(cases().join("ibm/cobaltite.toml"), root.join("cobaltite.toml")).unwrap();
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. MA.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 W PIC X(4).\nLINKAGE SECTION.\n01 A PIC X(4).\n01 B REDEFINES A PIC X(4).\n01 C PIC X(4).\nPROCEDURE DIVISION USING C.\nSET ADDRESS OF B TO ADDRESS OF W.\nMOVE \"Q\" TO B.\nDISPLAY W.\n";
    std::fs::write(root.join("src/ma.cbl"), source).unwrap();
    let graph = graph_of(&root, "t1140-redefining-address");
    let _ = std::fs::remove_dir_all(&root);
    let of = &found(&graph)["MA"];
    let set = |names: &[&str]| names.iter().map(|n| n.to_string()).collect::<BTreeSet<_>>();
    assert_eq!(of.reach["3:W"], set(&["2"]), "{:?}", of.reach);
    assert!(of.unknown.is_empty() && of.told.is_empty(), "unknown: {:?} told: {:?}", of.unknown, of.told);
}

/// GRF-170 to GRF-173: MOVE of an address does what SET does (HRLHLHPDFA02 of Enterprise Developer 2.1), so the graph has the same ways of
/// the data through the pointer, for each pair of the two statements, and the same `unknown`.
#[test]
fn addresses_of_move_are_those_of_set_hrlhlhpdfa02() {
    // The edges between statements and definitions, and what is told as unknown.
    let ways = |name: &str, dialect: &str, statements: &[&str]| {
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X(4) VALUE \"aaaa\".\n01 X8 PIC X(8).\n01 PG.\n 03 P POINTER.\n\
             LINKAGE SECTION.\n01 L PIC X(4).\nPROCEDURE DIVISION.\n{}\nMOVE \"bbbb\" TO L\nDISPLAY A\nGOBACK.\nEND PROGRAM M.\n",
            statements.join("\n")
        );
        let files = [("src/m.cbl".to_string(), source), ("cobaltite.toml".to_string(), format!("[project]\nname = \"m\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"{dialect}\"\n"))];
        let graph = graph_of_files(name, &files);
        let edges: BTreeSet<String> = graph
            .iter()
            .filter(|v| v["label"] == "DEFINES_INTO" || v["label"] == "REACHES")
            .map(|v| [&v["start"]["id"], &v["label"], &v["end"]["id"]].map(id_of).join(" "))
            .collect();
        let unknown: BTreeSet<String> = graph.iter().filter(|v| v["properties"]["unknown"].is_array()).map(|v| format!("{} {}", v["id"], v["properties"]["unknown"])).collect();
        (edges, unknown)
    };
    let statements = |to_p: &str, to_l: &str| {
        let to_p = if to_p == "SET" { "SET P TO ADDRESS OF A" } else { "MOVE ADDRESS OF A TO P" };
        let to_l = if to_l == "SET" { "SET ADDRESS OF L TO P" } else { "MOVE P TO ADDRESS OF L" };
        [to_p, to_l]
    };
    let as_set = ways("addresses-set", "mf", &statements("SET", "SET"));
    // The MOVE to L, statement 3, changes A, which DISPLAY, statement 4, shows.
    let changes = |edges: &BTreeSet<String>| edges.iter().any(|e| e.starts_with("statement:M//#3 DEFINES_INTO ") && e.contains("M/A")) && edges.iter().any(|e| e.ends_with(" REACHES statement:M//#4") && e.contains("M/A"));
    assert!(changes(&as_set.0) && !as_set.1.iter().any(|u| u.contains("address")), "{as_set:?}");
    for (name, to_p, to_l) in [("addresses-move", "MOVE", "MOVE"), ("addresses-set-move", "SET", "MOVE"), ("addresses-move-set", "MOVE", "SET")] {
        assert_eq!(ways(name, "mf", &statements(to_p, to_l)), as_set, "{name}");
    }
    // GnuCOBOL has MOVE of an address too, but not to ADDRESS OF.
    let of_gnucobol = ways("addresses-gc-move", "gc", &statements("MOVE", "SET"));
    assert_eq!(of_gnucobol.0, ways("addresses-gc-set", "gc", &statements("SET", "SET")).0);
    assert!(changes(&of_gnucobol.0) && !of_gnucobol.1.iter().any(|u| u.contains("address")), "{of_gnucobol:?}");
    // What the bytes of the group are is not followed, nor what a program does with an argument.
    for (name, between) in [("addresses-group", "MOVE X8 TO PG"), ("addresses-call", "CALL \"X\" USING P")] {
        let [first, _] = statements("SET", "SET");
        let [set, moved] = ["SET", "MOVE"].map(|to_l| ways(&format!("{name}-{to_l}"), "mf", &[first, between, statements("SET", to_l)[1]]));
        assert!(set.1.iter().any(|u| u.contains("address")), "{name}: {set:?}");
        assert_eq!(moved, set, "{name}");
    }
}
