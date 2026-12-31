//! What the lowered programs use against the data flow graph (design/reads.md): each operation and each end of a block, whether
//! a run would execute it or not. The programs are those of `tests/compile`, `tests/flow/programs` and, without the folders which
//! are about EXEC SQL, `tests/graph/cases`.

mod flow;
mod parallel;
#[path = "flow/running.rs"]
mod running;
mod selection;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use flow::{By, Unusable};
use serde_json::{json, Value};

const TESTS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests");
const VARIABLE: &str = "COBALTITE_READS";

/// The folders of `tests/graph/cases`. In the others each program is about EXEC SQL, whose host variables cobaltite-ir does not
/// tell before a run.
const CASES: [&str; 5] = ["gc", "ibm", "mf", "mf-inside", "rm"];

/// The programs which are not lowered, with a part of the message.
const NOT_LOWERED: &str = include_str!("reads/not-lowered.tsv");
/// The parts of statements for which `access` in cobaltite-semantics has no answer: the statement, the part, a program which shows
/// it, and why it is so.
const ANY: &str = include_str!("reads/any.tsv");

fn rows(table: &'static str, columns: usize) -> Vec<Vec<&'static str>> {
    let row = |l: &'static str| {
        let all: Vec<&str> = l.split('\t').collect();
        assert_eq!(all.len(), columns, "{l}");
        all
    };
    table.lines().skip(1).map(row).collect()
}

fn work(name: &str) -> PathBuf {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("reads-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    work
}

fn programs_in(folder: &str) -> Vec<String> {
    let folder = Path::new(TESTS).join(folder);
    let mut all: Vec<String> = fs::read_dir(&folder).unwrap().flatten().filter_map(|e| e.file_name().to_str()?.strip_suffix(".cbl").map(String::from)).collect();
    all.sort();
    all
}

/// The file for a program of `tests/graph/cases`, and the errors of the command.
fn of_case(folder: &str, name: &str, work: &Path) -> (PathBuf, String) {
    let cases = Path::new(TESTS).join("graph/cases").join(folder);
    let settings = fs::read_to_string(cases.join("cobaltite.toml")).unwrap();
    let setting = |key: &str| {
        let line = settings.lines().find(|l| l.starts_with(key)).unwrap_or_else(|| panic!("{folder} has no {key}"));
        line.split('"').nth(1).unwrap().to_string()
    };
    let own = work.join(format!("{folder}-{name}"));
    fs::create_dir_all(&own).unwrap();
    let file = own.join("reads.ndjson");
    let mut command = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
    command.args(["run", "--dialect", &setting("dialect"), "--format", &setting("format")]).arg(cases.join("src").join(format!("{name}.cbl")));
    let output = command.env_remove("ORACLE_HOME").env(VARIABLE, &file).current_dir(&own).stdin(Stdio::null()).output().unwrap();
    (file, String::from_utf8_lossy(&output.stderr).into_owned())
}

/// The statement parts under `any` of the last line.
fn undecided(file: &Path) -> BTreeSet<(String, String)> {
    let all = fs::read_to_string(file).unwrap();
    let last: Value = serde_json::from_str(all.lines().last().unwrap()).unwrap();
    let text = |v: &Value| v.as_str().unwrap().to_string();
    last["any"].as_array().unwrap().iter().map(|a| (text(&a[0]), text(&a[1]))).collect()
}

/// What is wrong with the parts of statements which were found: one without a line in `any.tsv`, and a line which its program
/// does not show. `is_taken`: whether a program was looked at.
fn wrong_parts(found: &BTreeMap<String, BTreeSet<(String, String)>>, is_taken: impl Fn(&str) -> bool) -> Vec<String> {
    let lines = rows(ANY, 4);
    let has_line = |part: &(String, String)| lines.iter().any(|l| l[0] == part.0 && l[1] == part.1);
    let mut first: BTreeMap<&(String, String), &str> = BTreeMap::new();
    for (program, parts) in found {
        parts.iter().filter(|p| !has_line(p)).for_each(|p| {
            first.entry(p).or_insert(program);
        });
    }
    let mut out: Vec<String> = first.iter().map(|((statement, part), program)| format!("`access` has no answer, and tests/reads/any.tsv no line: {statement}\t{part}\t{program}")).collect();
    for l in lines.iter().filter(|l| is_taken(l[2])) {
        let is_shown = found.get(l[2]).is_some_and(|parts| parts.iter().any(|(statement, part)| statement == l[0] && part == l[1]));
        if !is_shown {
            out.push(format!("no longer so, take it out of tests/reads/any.tsv: {}", l.join("\t")));
        }
    }
    out
}

/// The graph has each item which the lowered program reads or writes there, with that access.
#[test]
fn the_graph_has_what_the_lowered_programs_use() {
    let work = work("all");
    let mut all: Vec<(&str, String)> = Vec::new();
    for folder in ["compile", "flow/programs"].into_iter().chain(CASES) {
        let of = if CASES.contains(&folder) { format!("graph/cases/{folder}/src") } else { folder.to_string() };
        all.extend(programs_in(&of).into_iter().map(|n| (folder, n)));
    }
    let all = selection::selected(all, |(_, name)| name);
    let is_whole = selection::Selection::given().is_whole();
    let results = parallel::each(&all, || (), |_, (folder, name)| {
        let (file, errors) = if CASES.contains(folder) { of_case(folder, name, &work) } else { running::recorded(&format!("{TESTS}/{folder}"), name, &work, VARIABLE) };
        let compared = flow::compare(&file);
        let parts = if matches!(compared, Err(Unusable::Missing)) { BTreeSet::new() } else { undecided(&file) };
        let forms: Vec<String> = fs::read_to_string(&file)
            .map(|all| {
                all.lines()
                    .filter_map(|l| serde_json::from_str::<Value>(l).ok())
                    .filter(|v| v["labels"][0] == "Statement" && v["properties"]["unknown"].as_array().is_some_and(|u| u.iter().any(|r| r == "form")))
                    .map(|v| v["id"].as_str().unwrap_or_default().to_string())
                    .collect()
            })
            .unwrap_or_default();
        (compared, parts, errors, forms)
    });
    let not_lowered = rows(NOT_LOWERED, 2);
    let (mut found, mut total, mut parts, mut wrong) = (flow::Found::new(), flow::Counts::default(), BTreeMap::new(), Vec::new());
    let mut without_items = 0;
    for ((folder, name), (compared, own, errors, forms)) in all.iter().zip(results) {
        let id = if CASES.contains(folder) { format!("{folder}/{name}") } else { name.clone() };
        let refused = not_lowered.iter().find(|l| l[0] == id);
        if !forms.is_empty() {
            wrong.push(format!("form in unknown of a statement of {id}: {:?}", forms));
        }
        match compared {
            Err(Unusable::Missing) => match refused {
                Some(l) if errors.contains(l[1]) => {}
                _ => wrong.push(format!("not lowered, and tests/reads/not-lowered.tsv does not tell why: {id}\t{}", errors.lines().next().unwrap_or("no message"))),
            },
            _ if refused.is_some() => wrong.push(format!("lowered now, take it out of tests/reads/not-lowered.tsv: {id}")),
            // It uses no item.
            Err(Unusable::Empty) => {
                without_items += 1;
                parts.insert(id, own);
            }
            Err(Unusable::Cut) => unreachable!("only a run is cut"),
            Ok((findings, counts)) => {
                total.add(&counts);
                found.insert(id.clone(), findings);
                parts.insert(id, own);
            }
        }
    }
    if is_whole {
        let is_there = |id: &str| found.contains_key(id) || parts.contains_key(id);
        wrong.extend(flow::needed(By::Reads).iter().filter(|p| !is_there(p)).map(|p| format!("{p} of tests/flow/known.tsv is no program")));
        let ids: BTreeSet<String> = all.iter().map(|(folder, name)| if CASES.contains(folder) { format!("{folder}/{name}") } else { name.clone() }).collect();
        wrong.extend(not_lowered.iter().filter(|l| !ids.contains(l[0])).map(|l| format!("{} of tests/reads/not-lowered.tsv is no program", l[0])));
    }
    wrong.extend(wrong_parts(&parts, |p| is_whole || parts.contains_key(p)));
    wrong.extend(flow::differences_by(&found, By::Reads));
    println!("{} programs, {without_items} without items, {} not lowered: {total:#?}", found.len(), not_lowered.len());
    assert!(wrong.is_empty(), "{} differences between the lowered programs and the graph:\n{}", wrong.len(), wrong.join("\n"));
    // They are some MB, and of use only when something is wrong.
    fs::remove_dir_all(&work).unwrap();
}

/// A free source in a file, what the command writes for it, and its output, which is empty as nothing is executed.
fn small(work: &Path, source: &str) -> PathBuf {
    let (program, file) = (work.join("small.cbl"), work.join("small.ndjson"));
    fs::write(&program, source).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["run", "--dialect", "mf", "--format", "free"]).arg(&program).env(VARIABLE, &file).current_dir(work).stdin(Stdio::null()).output().unwrap();
    assert!(output.status.success() && output.stdout.is_empty(), "{output:?}");
    file
}

/// The findings which no line covers, for the file without the `USES` of the item at the statement on the line.
fn without(file: &Path, all: &str, line: u64, item: &str) -> Vec<String> {
    let of = |l: &str| serde_json::from_str::<Value>(l).unwrap();
    let statement = all.lines().map(of).find(|l| l["labels"][0] == "Statement" && l["properties"]["line"] == line).unwrap()["id"].clone();
    let is_it = |l: &Value| l["label"] == "USES" && l["start"]["id"] == statement && l["end"]["id"].as_str().unwrap().ends_with(item);
    assert!(all.lines().map(of).any(|l| is_it(&l)), "the graph has {item} on line {line}");
    fs::write(file, all.lines().filter(|l| !is_it(&of(l))).map(|l| format!("{l}\n")).collect::<String>()).unwrap();
    let found = [("small".to_string(), flow::compare(file).unwrap().0)].into();
    flow::differences_by(&found, By::Reads).into_iter().filter(|w| w.starts_with("not in the graph")).collect()
}

/// A use which the graph lacks is found also where no run would come: a condition, both operands of AND, a subscript, the
/// target, an argument, and what STRING takes and fills.
#[test]
fn a_use_taken_out_is_found() {
    let work = work("out");
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. SMALL.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X VALUE 'A'.\n01 B PIC X VALUE 'B'.\n\
                  01 C PIC X(4).\n01 I PIC 9 VALUE 1.\n01 G.\n   05 T PIC X OCCURS 3.\nPROCEDURE DIVISION.\nSTOP RUN.\nNEVER.\n\
                  IF A = 'X' AND B = 'Y'\nMOVE A TO T(I)\nEND-IF.\nSTRING A B DELIMITED BY SIZE INTO C.\nCALL 'S' USING BY REFERENCE A.\n";
    let file = small(&work, source);
    let all = fs::read_to_string(&file).unwrap();
    assert_eq!(flow::differences_by(&[("small".to_string(), flow::compare(&file).unwrap().0)].into(), By::Reads).into_iter().filter(|w| w.starts_with("not in")).collect::<Vec<_>>(), [""; 0]);
    for (line, item, edge) in [(14, "/A", "read"), (14, "/B", "read"), (15, "/A", "read"), (15, "/I", "read"), (15, ".T", "write"), (17, "/A", "read"), (17, "/B", "read"), (17, "/C", "write"), (18, "/A", "use")] {
        let wrong = without(&file, &all, line, item);
        assert_eq!(wrong.len(), 1, "{line} {item}: {wrong:?}");
        assert!(wrong[0].contains(&format!("small: {edge}\t-\t")), "{line} {item}: {wrong:?}");
    }
    fs::remove_dir_all(&work).unwrap();
}

/// A special register which the source names and the graph lost is found; one which it does not name has no item in the graph
/// (docs/ai/graph-export/README.md, "Data flow"), and is counted.
#[test]
fn a_register_is_asked_for_where_the_source_names_it() {
    let work = work("register");
    let head = "IDENTIFICATION DIVISION.\nPROGRAM-ID. SMALL.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X VALUE 'A'.\nPROCEDURE DIVISION.\n";
    let file = small(&work, &format!("{head}MOVE 3 TO RETURN-CODE.\nDISPLAY A.\nSTOP RUN.\n"));
    assert!(flow::compare(&file).unwrap().0.is_empty());
    let all = fs::read_to_string(&file).unwrap();
    let is_of_register = |l: &Value| [&l["id"], &l["start"]["id"], &l["end"]["id"]].iter().any(|id| id.as_str().is_some_and(|id| id.ends_with("/RETURN-CODE")));
    let (graph, run) = all.trim_end().rsplit_once('\n').unwrap();
    let kept: String = graph.lines().filter(|l| !is_of_register(&serde_json::from_str(l).unwrap())).map(|l| format!("{l}\n")).collect();
    fs::write(&file, format!("{kept}{run}\n")).unwrap();
    let lost: Vec<String> = flow::compare(&file).unwrap().0.iter().map(|f| format!("{} {} {} {}", f.edge, f.has, f.verb, f.kind)).collect();
    assert!(lost.contains(&"write - MOVE register".to_string()), "{lost:?}");

    // A report has PAGE-COUNTER and LINE-COUNTER, which GENERATE uses.
    let report = "IDENTIFICATION DIVISION.\nPROGRAM-ID. SMALL.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT F ASSIGN TO 'F'.\nDATA DIVISION.\nFILE SECTION.\nFD F REPORT IS R1.\n\
                  WORKING-STORAGE SECTION.\n01 A PIC X VALUE 'A'.\nREPORT SECTION.\nRD R1 PAGE LIMIT IS 10 LINES.\n01 D1 TYPE DETAIL LINE PLUS 1.\n   05 COLUMN 1 PIC X SOURCE A.\n\
                  PROCEDURE DIVISION.\nOPEN OUTPUT F.\nINITIATE R1.\nGENERATE D1.\nTERMINATE R1.\nCLOSE F.\nSTOP RUN.\n";
    let (found, counts) = flow::compare(&small(&work, report)).unwrap();
    assert!(found.iter().all(|f| f.kind != "register") && counts.skipped.keys().any(|k| k.starts_with("register which no program names: ")), "{found:?} {:?}", counts.skipped);
    fs::remove_dir_all(&work).unwrap();
}

/// What a statement wrote itself, and what it only keeps or looks at, is no read: the record of RELEASE FROM and of READ INTO, the
/// target of STRING and the items of UNSTRING, the name of a file at CLOSE, and the record at DELETE.
#[test]
fn what_a_statement_does_not_use_is_not_asked_for() {
    let work = work("own");
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. SMALL.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
                  SELECT F ASSIGN TO FN ORGANIZATION RELATIVE ACCESS DYNAMIC RELATIVE KEY K.\nSELECT S ASSIGN TO 'S'.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 R PIC X(4).\nSD S.\n01 SR PIC X(4).\n\
                  WORKING-STORAGE SECTION.\n01 FN PIC X(8) VALUE 'F.DAT'.\n01 K PIC 9(4) VALUE 1.\n01 A PIC X(4).\n01 B PIC X(4).\nPROCEDURE DIVISION.\nM1.\nSTOP RUN.\nP1.\n\
                  OPEN I-O F.\nREAD F INTO A.\nDELETE F.\nCLOSE F.\nSTRING A DELIMITED BY SIZE INTO B.\nUNSTRING A DELIMITED BY ' ' INTO B.\nRELEASE SR FROM A.\nP2.\n\
                  SORT S ASCENDING KEY SR INPUT PROCEDURE P1 GIVING F.\n";
    let file = small(&work, source);
    let found = flow::compare(&file).unwrap().0;
    let kept: Vec<&flow::Finding> = found.iter().filter(|f| f.kind != "register").collect();
    assert!(kept.is_empty(), "{kept:?}");
    // They are asked for where they are used.
    let all = fs::read_to_string(&file).unwrap();
    for (line, item, edge) in [(23, "/FN", "read"), (24, "/A", "write"), (27, "/B", "write"), (28, "/B", "write"), (29, "/A", "read"), (29, "/SR", "write")] {
        let wrong = without(&file, &all, line, item);
        assert!(wrong.iter().any(|w| w.contains(&format!("small: {edge}\t-\t"))), "{line} {item}: {wrong:?}");
    }
    fs::remove_dir_all(&work).unwrap();
}

/// RDS-009 to 011. The lines of `known.tsv` for the argument of FUNCTION LENGTH, the index of SEARCH ALL and reports name their programs, so the
/// same in another one is found; and they do not cover an argument of a CALL (HRLHLHPDF70O, HRLHLHPDFC01, HRLHLHRWRI10).
#[test]
fn the_known_lines_cover_only_their_programs() {
    let work = work("lines");
    let wrong = |program: &str, file: &Path| -> Vec<String> {
        let found = [(program.to_string(), flow::compare(file).unwrap().0)].into();
        let start = format!("not in the graph: {program}: ");
        flow::differences_by(&found, By::Reads).into_iter().filter_map(|w| Some(w.strip_prefix(&start)?.to_string())).collect()
    };
    let head = "IDENTIFICATION DIVISION.\nPROGRAM-ID. SMALL.\n";
    let file = small(&work, &format!("{head}DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC X(4).\n01 Y PIC X(4).\nPROCEDURE DIVISION.\nMOVE X(1:FUNCTION LENGTH(X)) TO Y.\nSTOP RUN.\n"));
    assert!(wrong("small", &file).is_empty());
    let all = fs::read_to_string(&file).unwrap();
    let is_read = |l: &str| {
        let l: Value = serde_json::from_str(l).unwrap();
        l["label"] == "USES" && l["properties"]["access"] == "read" && l["end"]["id"].as_str().unwrap().ends_with("/X")
    };
    fs::write(&file, all.lines().filter(|l| !is_read(l)).map(|l| format!("{l}\n")).collect::<String>()).unwrap();
    let lost = wrong("small", &file);
    assert!(lost.len() == 1 && lost[0].starts_with("read\tlength\tMOVE\t-\tworking-storage\tX at "), "{lost:?}");
    assert!(wrong("mf/dfl627", &file).is_empty());

    let search = "01 T.\n   05 E OCCURS 3 ASCENDING KEY IS K INDEXED BY IX.\n      10 K PIC 9.\nPROCEDURE DIVISION.\nSEARCH ALL E WHEN K(IX) = 2 CONTINUE END-SEARCH.\nSTOP RUN.\n";
    let file = small(&work, &format!("{head}DATA DIVISION.\nWORKING-STORAGE SECTION.\n{search}"));
    let found = wrong("small", &file);
    assert!(found.len() == 1 && found[0].starts_with("read\twrite\tSEARCH\t-\tindex\tIX at "), "{found:?}");
    assert!(wrong("mf/dfl005", &file).is_empty());

    let report = "ENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT F ASSIGN TO 'F'.\nDATA DIVISION.\nFILE SECTION.\nFD F REPORT IS R1.\nWORKING-STORAGE SECTION.\n01 A PIC X VALUE 'A'.\n01 X PIC X.\n\
                  REPORT SECTION.\nRD R1 PAGE LIMIT IS 10 LINES.\n01 D1 TYPE DETAIL LINE PLUS 1.\n   05 COLUMN 1 PIC X SOURCE A.\nPROCEDURE DIVISION.\nOPEN OUTPUT F.\nINITIATE R1.\nGENERATE D1.\nTERMINATE R1.\nCLOSE F.\nCALL 'S' USING X.\nSTOP RUN.\n";
    let file = small(&work, &format!("{head}{report}"));
    assert!(wrong("small", &file).iter().any(|w| w.starts_with("read\tno-statement\t")));
    assert!(wrong("report-mf", &file).is_empty(), "{:?}", wrong("report-mf", &file));
    let all = fs::read_to_string(&file).unwrap();
    let is_of_call = |l: &str| {
        let l: Value = serde_json::from_str(l).unwrap();
        l["label"] == "USES" && l["end"]["id"].as_str().unwrap().ends_with("/X")
    };
    fs::write(&file, all.lines().filter(|l| !is_of_call(l)).map(|l| format!("{l}\n")).collect::<String>()).unwrap();
    let lost = wrong("report-mf", &file);
    assert!(lost.len() == 1 && lost[0].starts_with("use\t-\tCALL\t-\tworking-storage\tX at "), "{lost:?}");
    fs::remove_dir_all(&work).unwrap();
}

/// A use which the graph has only as `any`, or in the other direction, is found too.
#[test]
fn a_use_with_another_access_is_found() {
    let work = work("access");
    let file = small(&work, "IDENTIFICATION DIVISION.\nPROGRAM-ID. SMALL.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X.\n01 B PIC X.\nPROCEDURE DIVISION.\nMOVE A TO B.\nSTOP RUN.\n");
    let all = fs::read_to_string(&file).unwrap();
    for (access, wrong) in [("any", ["read\tany", "write\tany"]), ("length", ["read\tlength", "write\tlength"])] {
        let change = |l: &str| {
            let mut l: Value = serde_json::from_str(l).unwrap();
            if l["label"] == "USES" && !l["end"]["id"].as_str().unwrap().contains("RETURN-CODE") {
                l["properties"]["access"] = json!(access);
            }
            format!("{l}\n")
        };
        fs::write(&file, all.lines().map(change).collect::<String>()).unwrap();
        let has: Vec<String> = flow::compare(&file).unwrap().0.iter().filter(|f| f.verb == "MOVE").map(|f| format!("{}\t{}", f.edge, f.has)).collect();
        assert_eq!(has, wrong, "{access}");
    }
    fs::remove_dir_all(&work).unwrap();
}

/// A part of a statement without a line, and a line without a program which shows it, are both told.
#[test]
fn a_part_of_a_statement_without_an_answer_needs_a_line() {
    let new = || ("newStatement".to_string(), "identifier".to_string());
    let wrong = wrong_parts(&[("p".to_string(), BTreeSet::from([new()]))].into(), |_| true);
    assert_eq!(wrong.iter().filter(|w| w.starts_with("`access` has no answer")).collect::<Vec<_>>(), ["`access` has no answer, and tests/reads/any.tsv no line: newStatement\tidentifier\tp"]);
    assert_eq!(wrong.iter().filter(|w| w.starts_with("no longer so")).count(), rows(ANY, 4).len());
}

/// A file which cannot be written is a message and the exit status 2; nothing is executed.
#[test]
fn a_file_which_cannot_be_written_is_told() {
    let work = work("nowhere");
    let program = work.join("small.cbl");
    fs::write(&program, "IDENTIFICATION DIVISION.\nPROGRAM-ID. SMALL.\nPROCEDURE DIVISION.\nDISPLAY 'RUNS'.\nSTOP RUN.\n").unwrap();
    let file = work.join("no-such-folder").join("reads");
    let output = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["run", "--dialect", "mf", "--format", "free"]).arg(&program).env(VARIABLE, &file).current_dir(&work).stdin(Stdio::null()).output().unwrap();
    assert_eq!((output.status.code(), output.stdout.is_empty()), (Some(2), true));
    assert!(String::from_utf8_lossy(&output.stderr).contains("no-such-folder"), "{output:?}");
    fs::remove_dir_all(&work).unwrap();
}
