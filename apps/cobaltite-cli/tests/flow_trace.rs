//! What a run reads and writes against the data flow graph (design/flow-trace.md): the programs of `tests/compile`,
//! and in `tests/flow/programs` a small one for each cause of `tests/flow/known.tsv` which those do not show.
//! `tests/nist.rs` does the same with the programs of the COBOL 85 suite.

mod flow;
mod parallel;
mod selection;
#[path = "flow/running.rs"]
mod running;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use flow::Unusable;
use running::recorded;
use serde_json::{json, Value};

const PROGRAMS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/compile");
const SMALL: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/flow/programs");
/// Programs which are there for one test of this file, with the record as it is and changed: not among all programs.
const CONTROLS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/flow/controls");

/// Those which `run` refuses before a statement read or wrote anything, so that there is nothing to compare.
const REFUSED: &[&str] = &[
    "calls-ebcdic-refused-mf",
    "cics-called-ibm",
    "cics-eib-argument-mf",
    "cics-eib-down-mf",
    "cics-eib-inside-mf",
    "cics-eib-invoke-mf",
    "cics-eib-on-mf",
    "cics-eib-sqllib-mf",
    "cics-eib-unit-mf",
    "cics-texts-refused-mf",
    "cobfstatconv-described-mf",
    "cobfstatconv-set-mf",
    "cobfstatconv-variable-mf",
    "command-line-linkage-ebcdic-mf",
    "description-arguments-refused-mf",
    "description-messages-refused-shift-jis",
    "description-texts-refused-mf",
    "entries-before-mf",
    "extfh-convertstatus-mf",
    "extfh-idxformat-external-first-mf",
    "extfh-idxformat-external-mf",
    "extfh-idxformat-global-mf",
    "extfh-idxformat-mf",
    "extfh-idxformat-sort-mf",
    "extfh-option-mf",
    "giving-part-status-mf",
    "hostfd-exit-giving-mf",
    "hostfd-ufi039-mf",
    "oo-threaded-mf",
    "parameters-wrong",
    "screens-accept-iso-2022-jp-mf",
    "screens-display-gc",
    "screens-unspecified-level-mf",
    "screens-unspecified-mf",
    "sql-no-input",
    "sql-oracle-comp-refused-mf",
];

/// Refused on UNIX alone, for a byte of a file name which is its separator (UFI015). On Windows it has a record, but uses no item (FLT-022);
/// that it writes the file there is seen by `run_time_names_assign_kanji_with_separator_byte_on_windows_bkfhfhnameu002` of cobaltite-interp.
const REFUSED_ON_UNIX: &str = "names-iso-2022-jp-separator-mf";

fn is_refused(name: &str) -> bool {
    REFUSED.contains(&name) || cfg!(unix) && name == REFUSED_ON_UNIX
}

/// They run, but all they use is what the recorder has no item for: registers, literals, the EIB. Two are refused at
/// their GOBACK GIVING, before it reads the item: `hostfd-status-part-mf`, `status-size-called-mf`. Others end at their first
/// CALL, or before anything is executed: `needs-description-…`.
const NOTHING_TO_COMPARE: [&str; 36] = [
    "call-missing-gc",
    "call-missing-ibm",
    "call-missing-mf",
    "called-again-without-parameter-ibm",
    "cics-abcode-ibm",
    "cics-eib-xctl-mf",
    "cics-iso-2022-jp-mf",
    "cics-paging-ibm",
    "cics-unspecified-ibm",
    "dialect-mf-sx22-quote-mf",
    "entries-initial-mf",
    "entries-mapname-mf",
    "eof-1a-mf",
    "exit-giving-parameter-mf",
    "exit-goes-back-giving-mf",
    "hostfd-status-part-mf",
    "invoke-again-position-init-mf",
    "linkage-table-circular-gc",
    "linkage-table-circular-ibm",
    "linkage-table-circular-mf",
    "needs-description-both-ibm",
    "needs-description-cics-ibm",
    "needs-description-commarea-ibm",
    "needs-description-dli-ibm",
    "needs-description-unreached-ibm",
    "one-path-external-exclusive-first-mf",
    "one-path-external-exclusive-mf",
    "return-code-untold-set-mf",
    "returned-object-1024-omitted-mf",
    "returning-end-mf",
    "returning-part-size-mf",
    "screens-console-gc",
    "sql-oracle-unsigned-8-bytes-mf",
    "status-size-called-mf",
    "switches",
    "unit-routine-alone-mf",
];

fn has_nothing(name: &str) -> bool {
    NOTHING_TO_COMPARE.contains(&name) || cfg!(windows) && name == REFUSED_ON_UNIX
}

fn names(programs: &str) -> Vec<String> {
    fs::read_dir(programs).unwrap().flatten().filter_map(|e| e.file_name().to_str()?.strip_suffix(".cbl").map(String::from)).collect()
}

#[test]
fn the_graph_has_what_the_runs_show() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("flow-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let all: Vec<(&str, String)> = [PROGRAMS, SMALL].iter().flat_map(|p| names(p).into_iter().map(|n| (*p, n))).collect();
    let all = selection::selected(all, |(_, name)| name);
    let results = parallel::each(&all, || (), |_, (programs, name)| {
        let file = recorded(programs, name, &work, "COBALTITE_FLOW_TRACE").0;
        (flow::compare(&file), flow::unlisted(&file))
    });
    let mut unlisted = flow::Unlisted::new();
    let (mut found, mut total, mut wrong) = (flow::Found::new(), flow::Counts::default(), Vec::new());
    for ((_, name), (result, without_check)) in all.iter().zip(results) {
        unlisted.extend(without_check);
        match result {
            Ok(_) if is_refused(name) => wrong.push(format!("{name}: it has a record now, take it out of REFUSED")),
            Ok(_) if has_nothing(name) => wrong.push(format!("{name}: it can be compared now, take it out of NOTHING_TO_COMPARE")),
            Ok((findings, counts)) => {
                total.add(&counts);
                found.insert(name.clone(), findings);
            }
            Err(Unusable::Missing | Unusable::Empty) if is_refused(name) => {}
            Err(Unusable::Empty) if has_nothing(name) => {}
            Err(why) => wrong.push(format!("{name}: there is nothing to compare: {why:?}")),
        }
    }
    // The others are of the COBOL 85 suite.
    let is_nist = |p: &str| p.len() >= 6 && p.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit());
    if selection::Selection::given().is_whole() {
        wrong.extend(flow::needed(flow::By::Run).iter().filter(|p| !found.contains_key(**p) && !is_nist(p)).map(|p| format!("{p} of tests/flow/known.tsv is no program")));
    }
    wrong.extend(flow::differences(&found));
    wrong.extend(flow::unlisted_differences(&unlisted, selection::Selection::given().is_whole()));
    if selection::Selection::given().is_whole() {
        wrong.extend(flow::unneeded(&total));
    }
    println!("{} programs: {total:#?}", found.len());
    assert!(wrong.is_empty(), "{} differences between the runs and the graph:\n{}", wrong.len(), wrong.join("\n"));
    // They are some MB, and of use only when something is wrong.
    fs::remove_dir_all(&work).unwrap();
}

/// A line of `known.tsv` whose program no longer shows the defect is to go.
#[test]
fn a_known_defect_which_is_gone_is_found() {
    let wrong = flow::differences(&[("debugging".to_string(), Vec::new())].into());
    assert_eq!(wrong.len(), 2, "{wrong:?}");
    assert!(wrong.iter().all(|w| w.starts_with("no longer so") && w.contains("tsv: debugging\t") && w.ends_with("\tdebugging")), "{wrong:?}");
}

/// The folder for a test, and the record of a small program in it.
fn small(test: &str, program: &str) -> (PathBuf, PathBuf) {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("flow-{test}-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let file = recorded(SMALL, program, &work, "COBALTITE_FLOW_TRACE").0;
    (work, file)
}

/// The record with each line as `change` leaves it, or without it.
fn changed(file: &Path, all: &str, change: impl Fn(&mut Value) -> bool) {
    let keep = |l: &str| {
        let mut line: Value = serde_json::from_str(l).unwrap();
        change(&mut line).then(|| format!("{line}\n"))
    };
    fs::write(file, all.lines().filter_map(keep).collect::<String>()).unwrap();
}

/// What `differences` says of the record of a program.
fn wrong_in(program: &str, file: &Path) -> Vec<String> {
    // Only what the graph lacks: the program does not show all that is known.
    let all = flow::differences(&[(program.to_string(), flow::compare(file).unwrap().0)].into());
    all.into_iter().filter(|w| w.starts_with("not in the graph")).collect()
}

/// CPT-032 (design/flow-trace.md; design/copied-text.md): each text of a member which COPY and EXEC SQL INCLUDE copy in has sites of its own, whose `copy` is that of its
/// statement in the graph. `the_graph_has_what_the_runs_show` compares what they read and write.
#[test]
fn a_member_included_twice_has_its_own_sites() {
    let record = Record::of("included-twice", SMALL, "included-twice");
    let of = |copy: &Value| -> String { copy.as_array().unwrap().iter().map(|c| c.as_str().unwrap().rsplit('/').next().unwrap()).collect() };
    let is_member = |v: &Value| v["file"].as_str().is_some_and(|f| f.ends_with("COUNTED.cpy")) && v["line"] == 1;
    let in_run = record.run();
    let sites: std::collections::BTreeSet<String> = in_run["sites"].as_array().unwrap().iter().filter(|s| is_member(s)).map(|s| of(&s["copy"])).collect();
    let lines = record.lines();
    let graph: std::collections::BTreeSet<String> = lines.iter().filter(|l| l["labels"][0] == "Statement" && is_member(&l["properties"])).map(|l| of(&l["properties"]["copy"])).collect();
    assert_eq!(sites.iter().collect::<Vec<_>>(), ["included-twice.cbl:10:12", "included-twice.cbl:11:12", "included-twice.cbl:9:12"]);
    assert_eq!(graph, sites);
    record.done();
}

/// Without an edge which the run needs, or without the statements themselves, the comparison says so.
#[test]
fn an_edge_taken_out_is_found() {
    let (work, file) = small("out", "edges");
    assert!(flow::compare(&file).unwrap().0.is_empty());
    assert_eq!(wrong_in("edges", &file), [""; 0]);
    let all = fs::read_to_string(&file).unwrap();
    for (label, edge) in [("USES", "write"), ("REACHES", "reaches")] {
        changed(&file, &all, |l| l["label"] != label);
        let findings = flow::compare(&file).unwrap().0;
        assert!(findings.iter().any(|f| f.edge == edge), "{label}: {findings:?}");
        assert!(!wrong_in("edges", &file).is_empty(), "{label}");
    }
    changed(&file, &all, |l| l["labels"][0] != "Statement");
    let findings = flow::compare(&file).unwrap().0;
    assert!(findings.iter().all(|f| f.has == "no-statement"), "{findings:?}");
    for (edge, item) in [("write", "A at 9:12"), ("read", "A at 10:12"), ("write", "B at 10:12"), ("read", "B at 11:12")] {
        assert!(findings.iter().any(|f| f.edge == edge && f.example == item), "{edge} {item}: {findings:?}");
    }
    assert_eq!(wrong_in("edges", &file).len(), findings.len());
    fs::remove_dir_all(&work).unwrap();
}

/// A record which is missing, empty or cut is no comparison without findings.
#[test]
fn a_record_with_nothing_to_compare_is_found() {
    let (work, file) = small("empty", "edges");
    let all = fs::read_to_string(&file).unwrap();
    let with = |key: &str, value: Value| {
        changed(&file, &all, |l| {
            if l["type"] == "run" {
                l[key] = value.clone();
            }
            true
        });
        flow::compare(&file).unwrap_err()
    };
    assert_eq!(with("uses", json!([])), Unusable::Empty);
    // Something was used, but nothing which can be compared.
    let of = json!({ "program": 0, "item": null, "name": "(times)", "area": "Own", "from": 0, "to": 1 });
    assert_eq!(with("uses", json!([{ "site": 0, "of": of, "writes": true, "count": false, "below": false, "global": false }])), Unusable::Empty);
    assert_eq!(with("cut", json!(true)), Unusable::Cut);
    fs::remove_file(&file).unwrap();
    assert_eq!(flow::compare(&file).unwrap_err(), Unusable::Missing);
    fs::remove_dir_all(&work).unwrap();
}

/// What the lists of checks do not have is found in the record. The count N before a FILE STATUS is read after OPEN was done: that does
/// not cover an N which OPEN reads before, as that of LINAGE IS N.
#[test]
fn a_read_without_a_check_is_found() {
    let (work, file) = small("unlisted", "edges");
    let all = fs::read_to_string(&file).unwrap();
    changed(&file, &all, |l| {
        if l["type"] == "run" {
            l["unlisted"] = json!([
                { "site": 0, "of": "Always", "check": "defined", "role": "", "name": "A" },
                { "site": 0, "of": "Open", "check": "defined", "role": "", "name": "N" },
                { "site": 0, "of": "Open", "check": "defined", "role": "after", "name": "N" },
            ]);
        }
        true
    });
    let wrong = flow::unlisted_differences(&flow::unlisted(&file), false);
    assert!(wrong.len() == 2 && wrong[0].contains("defined\tAlways\t-\tA\tat ") && wrong[1].contains("defined\tOpen\t-\tN\tat "), "{wrong:?}");
    fs::remove_dir_all(&work).unwrap();
}

/// A lost read of the number of occurrences of a table is found, where a statement names that item and where it needs it only for the
/// length of the table.
#[test]
fn a_lost_read_of_a_count_is_found() {
    let (work, file) = small("count", "count-named");
    assert!(flow::compare(&file).unwrap().0.is_empty());
    let all = fs::read_to_string(&file).unwrap();
    changed(&file, &all, |l| l["label"] != "USES" || !l["end"]["id"].as_str().unwrap().ends_with("/N"));
    let wrong = wrong_in("count-named", &file);
    assert_eq!(wrong.len(), 3, "{wrong:?}");
    for (verb, place) in [("MOVE", "N at 12:12"), ("DISPLAY", "N at 13:12"), ("MOVE", "N at 14:12")] {
        assert!(wrong.iter().any(|w| w.contains(&format!("read\t-\t{verb}\t")) && w.ends_with(place)), "{wrong:?}");
    }
    fs::remove_dir_all(&work).unwrap();
}

/// The rule for what a called program does by itself does not cover an argument which the CALL passes.
#[test]
fn a_lost_argument_is_found() {
    let (work, file) = small("argument", "argument");
    assert_eq!(wrong_in("argument", &file), [""; 0]);
    let all = fs::read_to_string(&file).unwrap();
    let call = all.lines().map(|l| serde_json::from_str::<Value>(l).unwrap()).find(|l| l["properties"]["verb"] == "CALL").unwrap()["id"].clone();
    changed(&file, &all, |l| l["label"] != "USES" || l["start"]["id"] != call);
    let wrong = wrong_in("argument", &file);
    assert_eq!(wrong.len(), 2, "{wrong:?}");
    for edge in ["read", "write"] {
        assert!(wrong.iter().any(|w| w.contains(&format!("{edge}\t-\tCALL\t-\tbelow:working-storage\tA at 10:12"))), "{wrong:?}");
    }
    fs::remove_dir_all(&work).unwrap();
}

/// What `unknown` of the graph tells is no finding, and is counted (docs/ai/graph-export).
#[test]
fn what_the_graph_tells_is_counted_as_told() {
    let (work, file) = small("told", "edges");
    let all = fs::read_to_string(&file).unwrap();
    // Without the edges with this label; `vertex` gets the property.
    let told = |label: &str, vertex: &str, key: &str, value: Value| {
        changed(&file, &all, |l| {
            if l["labels"][0] == vertex {
                l["properties"][key] = value.clone();
            }
            l["label"] != label
        });
        (wrong_in("edges", &file).len(), flow::compare(&file).unwrap().1.told)
    };
    let (uses, none) = told("USES", "Statement", "none", json!(true));
    assert!(uses > 0 && none == 0);
    let (reaches, none) = told("REACHES", "Statement", "none", json!(true));
    assert!(reaches > 0 && none == 0);
    for (vertex, key, value) in [("Statement", "unknown", json!(["sql-text"])), ("Statement", "unknown", json!(["mq-arguments"])), ("Statement", "unknown", json!(["subscript"])), ("DataItem", "unknown", json!(["layout"])), ("Program", "analysed", json!(false))] {
        for (label, least) in [("USES", uses), ("REACHES", reaches)] {
            let (wrong, told) = told(label, vertex, key, value.clone());
            assert!(wrong == 0 && told >= least, "{label} {vertex} {value}: {wrong} wrong, {told} told");
        }
    }
    // ALTER changes the ways, not what a statement uses.
    let alter = || json!(["alter"]);
    let (wrong, count) = told("REACHES", "Statement", "unknown", alter());
    assert!(wrong == 0 && count >= reaches, "{wrong} wrong, {count} told");
    assert_eq!(told("USES", "Statement", "unknown", alter()), (uses, 0));
    // A program which is not analysed has no statements.
    changed(&file, &all, |l| {
        if l["labels"][0] == "Program" {
            l["properties"]["analysed"] = json!(false);
        }
        l["labels"][0] != "Statement"
    });
    assert!(wrong_in("edges", &file).is_empty() && flow::compare(&file).unwrap().1.told >= uses);
    // Another reason tells nothing of these edges.
    assert_eq!(told("USES", "Statement", "unknown", json!(["assign"])), (uses, 0));
    fs::remove_dir_all(&work).unwrap();
}

/// What the recorder has no item for is counted by verb.
#[test]
fn what_is_not_compared_is_counted() {
    let (work, file) = small("skipped", "later-call");
    let counts = flow::compare(&file).unwrap().1;
    assert!(counts.skipped.get("no place: GOBACK reads").is_some_and(|n| *n > 0), "{:?}", counts.skipped);
    let mut twice = counts.clone();
    twice.add(&counts);
    assert_eq!(twice.skipped["no place: GOBACK reads"], 2 * counts.skipped["no place: GOBACK reads"]);
    fs::remove_dir_all(&work).unwrap();
}

/// Runs the small program `messages`, with the environment variables.
fn messages(work: &Path, variables: &[(&str, &Path)], options: &[&str]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
    command.env_remove("COBALTITE_FLOW_TRACE").env_remove("COBALTITE_COVERAGE").arg("run").args(options);
    command.arg(Path::new(SMALL).join("messages.cbl")).envs(variables.iter().copied()).current_dir(work).stdin(Stdio::null()).output().unwrap()
}

/// The recorder changes neither what a run writes nor its messages nor how it ends; when its file cannot be written, the run
/// says so and goes on as without it.
#[test]
fn the_recorder_does_not_change_the_run() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("flow-same-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let plain = messages(&work, &[], &[]);
    let (out, errors) = (String::from_utf8_lossy(&plain.stdout), String::from_utf8_lossy(&plain.stderr));
    assert!(out.starts_with("TO THE OUTPUT\n") && !out.contains("NOT REACHED"), "{out}");
    assert!(errors.contains("TO THE ERRORS\n") && errors.contains("messages.cbl:13:12"), "{errors}");
    assert!(!plain.status.success());
    let file = work.join("messages.flow");
    let recorded = messages(&work, &[("COBALTITE_FLOW_TRACE", &file)], &[]);
    assert_eq!((&recorded.stdout, &recorded.stderr, recorded.status), (&plain.stdout, &plain.stderr, plain.status));
    assert!(flow::compare(&file).is_ok());

    let nowhere = work.join("no-such-folder").join("messages.flow");
    let unwritten = messages(&work, &[("COBALTITE_FLOW_TRACE", &nowhere)], &[]);
    assert_eq!((&unwritten.stdout, unwritten.status), (&plain.stdout, plain.status));
    let told = String::from_utf8_lossy(&unwritten.stderr).into_owned();
    let (of_file, others): (Vec<&str>, Vec<&str>) = told.lines().partition(|l| l.contains("messages.flow: "));
    assert_eq!((of_file.len(), others), (1, errors.lines().collect()), "{told}");
    fs::remove_dir_all(&work).unwrap();
}

/// A run records its flow or its coverage: with both nothing is executed, and no file is written.
#[test]
fn a_run_does_not_record_flow_and_coverage() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("flow-both-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let (file, counts) = (work.join("messages.flow"), work.join("coverage.json"));
    let agent = PathBuf::from(format!("destfile={}", counts.display()));
    let option = format!("--coverage={}", counts.display());
    for (variables, options) in [(vec![("COBALTITE_FLOW_TRACE", file.as_path())], vec![option.as_str()]), (vec![("COBALTITE_FLOW_TRACE", file.as_path()), ("COBALTITE_COVERAGE", agent.as_path())], vec![])] {
        let o = messages(&work, &variables, &options);
        assert_eq!(o.status.code(), Some(2));
        assert!(o.stdout.is_empty());
        assert_eq!(String::from_utf8_lossy(&o.stderr), "COBALTITE_FLOW_TRACE cannot be used with --coverage or COBALTITE_COVERAGE: a run records the one or the other.\n");
        assert!(!file.exists() && !counts.exists());
    }
    fs::remove_dir_all(&work).unwrap();
}

// -- what is right although the edge is missing ------------------------------

/// The record of a program, whose lines a test takes out or changes.
struct Record {
    work: PathBuf,
    file: PathBuf,
    program: String,
    all: String,
}

impl Record {
    fn of(test: &str, programs: &str, program: &str) -> Record {
        let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("flow-{test}-{}", std::process::id()));
        fs::create_dir_all(&work).unwrap();
        let file = recorded(programs, program, &work, "COBALTITE_FLOW_TRACE").0;
        let all = fs::read_to_string(&file).unwrap();
        Record { work, file, program: program.into(), all }
    }

    fn lines(&self) -> Vec<Value> {
        self.all.lines().map(|l| serde_json::from_str(l).unwrap()).collect()
    }

    /// The last line, about the run.
    fn run(&self) -> Value {
        self.lines().pop().unwrap()
    }

    fn statement(&self, line: u64) -> Value {
        let is_it = |l: &Value| l["labels"][0] == "Statement" && l["properties"]["line"] == line;
        self.lines().into_iter().find(is_it).unwrap_or_else(|| panic!("no statement on line {line}"))["id"].clone()
    }

    /// The site of a line of the run.
    fn site(&self, line: u64) -> usize {
        self.run()["sites"].as_array().unwrap().iter().position(|s| s["line"] == line).unwrap_or_else(|| panic!("nothing on line {line}"))
    }

    /// What is wrong, by edge, what the graph has, verb, writer, kind and place, with each line as `change` leaves it, or without it.
    fn wrong(&self, change: impl Fn(&mut Value) -> bool) -> Vec<String> {
        changed(&self.file, &self.all, change);
        let start = format!("not in the graph: {}: ", self.program);
        wrong_in(&self.program, &self.file).into_iter().map(|w| w.strip_prefix(&start).unwrap().replace('\t', " ")).collect()
    }

    /// The same without these `USES`: the line of the statement and the end of the id of the item.
    fn without_uses(&self, line: u64, item: &str) -> Vec<String> {
        let of = self.statement(line);
        let is_it = |l: &Value| l["label"] == "USES" && l["start"]["id"] == of && l["end"]["id"].as_str().unwrap().ends_with(item);
        assert!(self.lines().iter().any(is_it), "the graph has {item} on line {line}");
        self.wrong(|l| !is_it(l))
    }

    /// The same without the `REACHES` of an item from one line to another.
    fn without_edge(&self, item: &str, from: u64, to: u64) -> Vec<String> {
        let is_it = self.edge(item, &self.statement(from), &self.statement(to));
        self.wrong(|l| !is_it(l))
    }

    /// Which line is the `REACHES` of an item from one statement to another.
    fn edge(&self, item: &str, from: &Value, to: &Value) -> impl Fn(&Value) -> bool + use<> {
        let lines = self.lines();
        let writers = |definitions: &Value| lines.iter().any(|l| l["label"] == "DEFINES_INTO" && l["end"]["id"] == *definitions && l["start"]["id"] == *from);
        let is_of = |definitions: &Value| lines.iter().any(|l| l["labels"][0] == "Definitions" && l["id"] == *definitions && l["properties"]["item"].as_str().unwrap().ends_with(item));
        let is_it = |l: &&Value| l["label"] == "REACHES" && l["end"]["id"] == *to && is_of(&l["start"]["id"]) && writers(&l["start"]["id"]);
        let all: Vec<Value> = lines.iter().filter(is_it).cloned().collect();
        assert!(!all.is_empty(), "the graph has {item} from {from} to {to}");
        move |l| all.contains(l)
    }

    fn block_of(&self, statement: &Value) -> Value {
        let has = |l: &Value| l["properties"]["statements"].as_array().is_some_and(|all| all.contains(statement));
        self.lines().into_iter().find(has).unwrap()["id"].clone()
    }

    /// A block and those to which it goes without a statement between, as that of a branch with a GO TO alone.
    fn blocks_from(&self, block: &Value) -> Vec<Value> {
        let next = self.lines().into_iter().filter(|l| l["label"] == "FLOWS_TO" && l["start"]["id"] == *block).map(|l| l["end"]["id"].clone());
        std::iter::once(block.clone()).chain(next).collect()
    }

    fn right(&self) -> std::collections::BTreeMap<&'static str, usize> {
        fs::write(&self.file, &self.all).unwrap();
        flow::compare(&self.file).unwrap().1.right
    }

    fn done(self) {
        fs::remove_dir_all(&self.work).unwrap();
    }
}

/// `change` for the line of the run only.
fn in_run(change: impl Fn(&mut Value)) -> impl Fn(&mut Value) -> bool {
    move |l| {
        if l["type"] == "run" {
            change(l);
        }
        true
    }
}

const NOTHING: [&str; 0] = [];

/// FLT-044. An index-name is compared like an item (HRLHLHPDF40F).
#[test]
fn index_names_are_compared() {
    let r = Record::of("index", SMALL, "index-names");
    assert_eq!(r.wrong(|_| true), NOTHING);
    let lost = r.wrong(|l| l["label"] != "USES" || !l["end"]["id"].as_str().unwrap().ends_with("/IX"));
    // What the PERFORM reads it wrote itself.
    let expected = ["read - DISPLAY - index IX at 10:12", "read - SEARCH - index IX at 11:12", "write - PERFORM - index IX at 12:12", "write - SEARCH - index IX at 11:12", "write - SET - index IX at 9:12"];
    assert_eq!(lost, expected);
    let pairs = r.wrong(|l| l["label"] != "REACHES");
    for pair in ["DISPLAY SET index IX from 9:12 to 10:12", "SEARCH SET index IX from 9:12 to 11:12"] {
        assert!(pairs.iter().any(|w| w.starts_with("reaches") && w.ends_with(pair)), "{pair}: {pairs:?}");
    }
    assert!(r.right()["index-name"] > 0);
    r.done();
}

/// FLT-023. What one call leaves in a parameter for the next is a flow from CALL to CALL of the program which called.
#[test]
fn a_flow_to_the_next_call_is_that_of_the_calls() {
    let r = Record::of("later", PROGRAMS, "calls");
    assert_eq!(r.wrong(|_| true), NOTHING);
    assert!(r.right()["later-call"] > 0);
    let lost = r.without_edge("/A", 11, 13);
    assert!(lost.len() == 1 && lost[0].starts_with("reaches") && lost[0].ends_with("CALL CALL working-storage A from 11:12 to 13:12"), "{lost:?}");
    // Without the pair of the two CALLs in the record nothing says that it is compared there.
    let (first, second) = (r.site(11), r.site(13));
    let lost = r.wrong(in_run(|l| l["reaches"].as_array_mut().unwrap().retain(|p| p["writer"] != first || p["reader"] != second)));
    assert!(!lost.is_empty() && lost.iter().all(|w| w.starts_with("reaches later-call") && w.contains(" linkage X ")), "{lost:?}");
    r.done();
}

/// FLT-024. What only the called program names by its GLOBAL name is asked for at its statement (HRLHLHPDF40A).
#[test]
fn a_global_item_is_asked_for_below_the_call() {
    let r = Record::of("global", SMALL, "global-inside");
    assert_eq!(r.wrong(|_| true), NOTHING);
    let right = r.right();
    assert!(right["inside"] > 0 && right["inside, pairs"] > 0, "{right:?}");
    // At the statement and at the CALL, none for the IF of the same program. The CALL has the read of the IF by that statement, so
    // it is the DISPLAY, which names the item on its own way.
    assert_eq!(r.without_uses(21, "/G"), ["read - CALL - global:working-storage G at 10:12", "read - DISPLAY - working-storage G at 21:12"]);
    // The one edge between the two programs, though the IF has one too.
    let lost = r.without_edge("/G", 15, 21);
    assert_eq!(lost.len(), 1, "{lost:?}");
    assert!(lost[0].starts_with("reaches") && lost[0].ends_with("CALL CALL working-storage G from 9:12 to 10:12"), "{lost:?}");
    r.done();
}

/// FLT-025. An EXTERNAL item which the called program describes itself is told at the item; one which is passed is asked for at the CALL.
#[test]
fn an_external_item_is_excused_only_where_it_is_not_passed() {
    let r = Record::of("external", PROGRAMS, "invoke-returning-asked-mf");
    assert_eq!(r.wrong(|_| true), NOTHING);
    assert!(r.right()["external"] > 0);
    let lost = r.wrong(|l| {
        if l["labels"][0] == "DataItem" {
            l["properties"]["unknown"] = json!([]);
        }
        true
    });
    assert!(lost.iter().any(|w| w.starts_with("write read INVOKE - below:working-storage I at ")), "{lost:?}");
    r.done();
    let r = Record::of("external-passed", SMALL, "external-passed");
    assert_eq!(r.wrong(|_| true), NOTHING);
    for (line, name) in [(10, "SPAR"), (11, "SOWN")] {
        let lost = r.without_uses(line, "/X");
        assert_eq!(lost, [format!("read - CALL - below:working-storage X at {line}:12"), format!("write - CALL - below:working-storage X at {line}:12")], "{name}");
    }
    r.done();
}

/// FLT-026. EXEC CICS XCTL passes a copy, and the program does not go on (SC34-7401-00, p. 308): not LINK, not an item of LINKAGE.
#[test]
fn the_commarea_of_xctl_is_a_copy() {
    let r = Record::of("xctl", PROGRAMS, "cics-link-described-ebcdic-mf");
    assert_eq!(r.wrong(|_| true), NOTHING);
    assert_eq!(r.right()["xctl"], 1);
    let write = "write read EXEC CICS - working-storage CA at 21:12";
    let xctl = r.statement(21);
    let as_link = |l: &mut Value| {
        if l["id"] == xctl {
            l["properties"]["text"] = json!("EXEC CICS LINK PROGRAM('OTHER') COMMAREA(CA) END-EXEC");
        }
        true
    };
    assert_eq!(r.wrong(as_link), [write]);
    assert_eq!(r.without_uses(21, "/CA"), ["write - EXEC CICS - working-storage CA at 21:12"]);
    let in_linkage = |l: &mut Value| {
        if l["labels"][0] == "DataItem" {
            l["properties"]["section"] = json!("linkage");
        }
        true
    };
    assert_eq!(r.wrong(in_linkage), [write.replace("working-storage", "linkage")]);
    r.done();
}

/// FLT-027. An address is no item of the graph: the lines `address-of` of `known.tsv` cover it, and no rule does.
#[test]
fn an_address_is_covered_by_no_rule() {
    let r = Record::of("address", SMALL, "address-beside");
    assert_eq!(r.wrong(|_| true), NOTHING);
    let (found, counts) = flow::compare(&r.file).unwrap();
    assert!(found.iter().any(|f| f.kind.ends_with("address") && f.verb == "CALL"), "{found:?}");
    assert!(counts.right.is_empty(), "{:?}", counts.right);
    // The item beside it is asked for.
    let lost = r.without_uses(17, "/LX");
    assert!(lost.iter().any(|w| w.starts_with("write - CALL - below:linkage LX")), "{lost:?}");
    r.done();
}

/// FLT-028. Two sources in different folders have one name: a statement is found by its program too.
#[test]
fn two_sources_of_one_name_are_told_apart() {
    let r = Record::of("one-name", SMALL, "address-passed");
    let mut places: Vec<String> = Vec::new();
    for l in r.lines().iter().filter(|l| l["labels"][0] == "Statement") {
        places.push(format!("{}:{}", l["properties"]["line"], l["properties"]["column"]));
    }
    let all = places.len();
    places.sort();
    places.dedup();
    assert!(places.len() < all, "no two statements have one place, so this tests nothing");
    let found = flow::compare(&r.file).unwrap().0;
    assert!(found.iter().all(|f| f.kind.ends_with("address") && f.verb == "CALL"), "{found:?}");
    r.done();
}

/// FLT-029. What a run reads at the entry of a group is asked for at GENERATE and TERMINATE (HRLHLHRWRI10, HRLHLHRWRI11).
#[test]
fn an_entry_of_a_report_is_asked_for_at_its_statement() {
    let r = Record::of("report", PROGRAMS, "report-mf");
    assert_eq!(r.wrong(|_| true), NOTHING);
    let right = r.right();
    assert!(right["report"] > 0 && right["control"] > 0, "{right:?}");
    let reads = |lost: Vec<String>, name: &str| {
        assert!(!lost.is_empty() && lost.iter().all(|w| w.starts_with(&format!("read no-statement - - working-storage {name} at "))), "{lost:?}");
        lost.len()
    };
    // The entry with SOURCE and that with SUM; the control at the first entry and at that with SOURCE.
    assert_eq!(reads(r.without_uses(44, "/AMOUNT"), "AMOUNT"), 2);
    assert_eq!(reads(r.without_uses(44, "/REGION"), "REGION"), 2);
    let lost = r.without_edge("/AMOUNT", 43, 44);
    assert!(!lost.is_empty() && lost.iter().all(|w| w.starts_with("reaches ") && w.contains(" GENERATE COMPUTE working-storage AMOUNT from 43:")), "{lost:?}");
    r.done();
}

/// FLT-030. Only the controls of the report itself, at its first entry, and at TERMINATE at those of its footings (HRLHLHRWRI11).
#[test]
fn only_a_control_is_put_back_at_the_first_entry() {
    let r = Record::of("control", PROGRAMS, "report-mf");
    let run = r.run();
    let report = run["programs"][0]["reports"][0].clone();
    let of_place = |place: &Value| run["sites"].as_array().unwrap().iter().position(|s| s == place).unwrap();
    let first = of_place(&report["first"]);
    let region = |u: &Value| u["of"]["name"] == "REGION";
    let is_write = |u: &Value| u["site"] == first && u["writes"] == true && region(u);
    assert!(run["uses"].as_array().unwrap().iter().any(is_write));
    let change = |what: &dyn Fn(&mut Value)| r.wrong(in_run(|l| l["uses"].as_array_mut().unwrap().iter_mut().filter(|u| is_write(u)).for_each(what)));
    let amount = run["uses"].as_array().unwrap().iter().find(|u| u["of"]["name"] == "AMOUNT").unwrap()["of"].clone();
    let line = run["sites"][first]["line"].as_u64().unwrap();
    let is_found = |lost: Vec<String>, what: &str| assert!(!lost.is_empty() && lost.iter().all(|w| w.starts_with(what)), "{what}: {lost:?}");
    is_found(change(&|u| u["of"] = amount.clone()), &format!("write no-statement - - working-storage AMOUNT at {line}:"));
    // At the entry of the DETAIL.
    let detail = r.site(32);
    is_found(change(&|u| u["site"] = json!(detail)), "write no-statement - - working-storage REGION at 32:");
    // The control of another report.
    let other = in_run(|l| {
        let own = l["programs"][0]["reports"][0].clone();
        l["programs"][0]["reports"] = json!([{ "controls": [], "first": own["first"], "footings": own["footings"] }, { "controls": own["controls"], "first": run["sites"][detail], "footings": [] }]);
    });
    let lost = r.wrong(other);
    assert!(lost.iter().any(|w| w.starts_with(&format!("write no-statement - - working-storage REGION at {line}:"))), "{lost:?}");
    // TERMINATE reads the control for the footings and at the first entry, not at another entry of the page heading.
    let terminate = r.site(46);
    let is_last = |u: &Value| u["site"] == first && u["writes"] == false && region(u) && u["by"] == terminate;
    assert!(run["uses"].as_array().unwrap().iter().any(is_last));
    let heading = r.site(26);
    let lost = r.wrong(in_run(|l| l["uses"].as_array_mut().unwrap().iter_mut().filter(|u| is_last(u)).for_each(|u| u["site"] = json!(heading))));
    is_found(lost, "read no-statement - - working-storage REGION at 26:");
    r.done();
}

/// FLT-031 and 039. In place of the area of a CD each of its fields is asked for which has a name, or which a record behind the CD
/// describes again (The Communication Module, as DFL-667 to 672).
#[test]
fn each_field_of_a_cd_is_asked_for() {
    let r = Record::of("cd", PROGRAMS, "mcs");
    assert_eq!(r.wrong(|_| true), NOTHING);
    assert!(r.right()["fields"] > 0);
    // Without a name in the CD: the sub-queues, the source.
    assert_eq!(r.without_uses(13, "IN-QUEUE"), ["read - ACCEPT - communication QUEUE of INQ at 13:12"]);
    assert_eq!(r.without_uses(15, "IN-STATUS"), ["write - RECEIVE - communication STATUS of INQ at 15:12"]);
    r.done();
    // One of each kind of CD: I for INPUT, O for OUTPUT, B for I-O with a record behind it.
    let r = Record::of("cd-kinds", CONTROLS, "cd-kinds");
    assert_eq!(r.wrong(|_| true), NOTHING);
    let run = r.run();
    let line = |verb: &str| r.lines().iter().find(|l| l["labels"][0] == "Statement" && l["properties"]["verb"] == verb).unwrap()["properties"]["line"].as_u64().unwrap();
    for (verb, item, lost) in [("RECEIVE", "ILEN", "write - RECEIVE - communication LENGTH of I"), ("SEND", "ODEST", "read - SEND - communication DESTINATION of O"), ("SEND", "OERR", "write - SEND - communication ERROR of O")] {
        assert_eq!(r.without_uses(line(verb), item), [format!("{lost} at {}:12", line(verb))]);
    }
    // ENABLE reads the queue which MOVE gave it, and not the source.
    let (queue, enable) = (line("MOVE"), line("ENABLE"));
    let lost = r.without_edge(".IQ", queue, enable);
    assert!(!lost.is_empty() && lost.iter().all(|w| w.starts_with("reaches ") && w.contains(&format!(" MOVE communication I from {queue}:"))), "{lost:?}");
    // The fields of B have no names of their own, and the record behind it has one name for most of them.
    let purge = r.statement(line("PURGE"));
    let is_of_purge = |l: &Value| l["label"] == "USES" && l["start"]["id"] == purge;
    let lost = r.wrong(|l| !is_of_purge(l));
    assert_eq!(lost, [format!("read - PURGE - communication TERMINAL of B at {}:12", line("PURGE")), format!("write - PURGE - communication STATUS of B at {}:12", line("PURGE"))]);
    // Without that record nobody has a name for them.
    assert_eq!(r.wrong(|l| {
        if l["type"] == "run" {
            let items = l["programs"][0]["items"].as_array_mut().unwrap();
            items.retain(|i| !i["id"].as_str().unwrap().contains("BREC"));
        }
        !is_of_purge(l)
    }), NOTHING);
    // A pair of two such statements: the queue which RECEIVE leaves is what the next one reads, and SEND sets nothing which PURGE reads.
    let (accept, receive) = (r.site(line("ACCEPT")), r.site(line("RECEIVE")));
    let is_pair = |p: &&Value| p["writer"] == accept && p["reader"] == receive;
    assert!(run["reaches"].as_array().unwrap().iter().any(|p| is_pair(&p)), "ACCEPT leaves the area for RECEIVE");
    let turned = in_run(|l| {
        for p in l["reaches"].as_array_mut().unwrap().iter_mut().filter(|p| p["writer"] == accept && p["reader"] == receive) {
            (p["writer"], p["reader"], p["by_writer"], p["by_reader"]) = (json!(receive), json!(accept), json!(receive), json!(accept));
        }
    });
    let lost = r.wrong(turned);
    assert!(lost.len() == 1 && lost[0].starts_with("reaches ") && lost[0].contains(" ACCEPT RECEIVE communication I from "), "{lost:?}");
    r.done();
}

/// FLT-032. What a FETCH puts at the addresses of an SQLDA is told by `address` at the statement (SC27-8859-02, p. 1985).
#[test]
fn what_lies_at_the_addresses_of_an_sqlda_is_told() {
    let r = Record::of("sqlda", PROGRAMS, "sql-ibm");
    assert_eq!(r.wrong(|_| true), NOTHING);
    let lost = r.wrong(|l| {
        if let Some(unknown) = l["properties"]["unknown"].as_array_mut() {
            unknown.retain(|u| u != "address");
        }
        true
    });
    assert!(!lost.is_empty() && lost.iter().all(|w| w.starts_with("write - EXEC SQL - register SQLVAR(")), "{lost:?}");
    r.done();
}

/// FLT-033. After HANDLE ABEND RESET the exit program is entered again with the COMMAREA as it left it (SC34-7402-00, pp. 314, 315;
/// SC34-7401-00, p. 372): told by `abend-program` at that statement, for what is written on a way with it.
#[test]
fn an_exit_program_which_is_entered_again_is_told() {
    let r = Record::of("reset", PROGRAMS, "cics-abend-exit-reset-ibm");
    assert_eq!(r.wrong(|_| true), NOTHING);
    let is_reset = |l: &Value| l["properties"]["text"].as_str().is_some_and(|t| t.starts_with("EXEC CICS HANDLE ABEND RESET"));
    let untold = |l: &mut Value| {
        if is_reset(l) {
            l["properties"]["unknown"] = json!([]);
        }
        true
    };
    let lost = r.wrong(untold);
    assert!(lost.len() == 1 && lost[0].starts_with("reaches no-path DISPLAY MOVE linkage DFHCOMMAREA from "), "{lost:?}");
    // A RESET to which the writer has no way, and which has none to it.
    let blocks: Vec<Value> = r.lines().into_iter().filter(|l| l["labels"][0] == "Statement" && is_reset(l)).map(|l| l["id"].clone()).collect();
    let apart = |l: &mut Value| {
        if let Some(statements) = l["properties"]["statements"].as_array_mut() {
            statements.retain(|s| !blocks.contains(s));
        }
        true
    };
    assert_eq!(r.wrong(apart), lost);
    r.done();
}

/// FLT-035. A rule which no program needs is told, and none when each was needed.
#[test]
fn a_rule_which_nothing_needs_is_found() {
    let mut all = flow::Counts::default();
    assert_eq!(flow::unneeded(&all).len(), flow::RULES.len());
    all.right.extend(flow::RULES.iter().map(|r| (*r, 1)));
    assert_eq!(flow::unneeded(&all), NOTHING);
    all.right.remove("xctl");
    assert_eq!(flow::unneeded(&all), ["no program needs the rule xctl of design/flow-trace.md"]);
}

/// FLT-036. Each entry has the GENERATE of its own report (HRLHLHRWRI10, HRLHLHRWRI11).
#[test]
fn two_reports_are_told_apart() {
    let r = Record::of("reports", CONTROLS, "two-reports");
    assert_eq!(r.wrong(|_| true), NOTHING);
    let lost = r.without_uses(54, "/A");
    assert!(lost.len() == 1 && lost[0].starts_with("read no-statement - - working-storage A at 36:"), "{lost:?}");
    let lost = r.without_uses(53, "/A");
    assert!(lost.len() == 1 && lost[0].starts_with("read no-statement - - working-storage A at 26:"), "{lost:?}");
    r.done();
}

/// FLT-029. A line is printed at its LINE clause, which is in the entry and not at its start: it is by the GENERATE too (HRLHLHRWRI0K).
#[test]
fn a_line_clause_is_in_its_entry() {
    let r = Record::of("line-counter", CONTROLS, "line-counter");
    assert_eq!(r.wrong(|_| true), NOTHING);
    let lost = r.without_uses(25, "R1.LINE-COUNTER");
    assert!(lost.len() == 2 && ["read", "write"].iter().all(|a| lost.iter().any(|w| w.starts_with(&format!("{a} no-statement - - register LINE-COUNTER at 19:")))), "{lost:?}");
    r.done();
}

/// The uses of an item, by its name, at a line of the run.
fn uses_at(run: &Value, line: u64, name: &str) -> Vec<Value> {
    let at = |u: &&Value| run["sites"][u["site"].as_u64().unwrap() as usize]["line"] == line && u["of"]["name"] == name;
    run["uses"].as_array().unwrap().iter().filter(at).cloned().collect()
}

/// FLT-037. Which statement a use is by, and the way down to it.
#[test]
fn the_record_has_the_way_to_the_statement() {
    let r = Record::of("paths", SMALL, "paths");
    let run = r.run();
    let line = |site: &Value| run["sites"][site.as_u64().unwrap() as usize]["line"].as_u64().unwrap();
    let way = |u: &Value| u["path"].as_array().unwrap().iter().map(|b| (line(&b["by"]), b["name"].as_str().unwrap_or("-").to_string())).collect::<Vec<_>>();
    let own = |s: &str| s.to_string();
    // A statement by itself.
    for u in uses_at(&run, 10, "G") {
        assert_eq!((line(&u["by"]), way(&u)), (10, vec![]));
    }
    // By its GLOBAL name two programs below: only the lower one names it.
    let g = uses_at(&run, 12, "G");
    assert!(g.len() == 2 && g.iter().all(|u| line(&u["by"]) == 12 && way(u) == [(19, own("-")), (24, own("G"))]), "{g:?}");
    // As the parameter of a parameter: nobody below names X.
    let x = uses_at(&run, 13, "X");
    assert!(x.len() == 2 && x.iter().all(|u| way(u) == [(34, own("M")), (44, own("L"))]), "{x:?}");
    let pair = run["reaches"].as_array().unwrap().iter().find(|p| p["of"]["name"] == "G" && line(&p["writer"]) == 12 && line(&p["reader"]) == 14).unwrap();
    assert_eq!(pair["writer_path"].as_array().unwrap().iter().map(line).collect::<Vec<_>>(), [19, 24]);
    assert_eq!((line(&pair["by_writer"]), line(&pair["by_reader"]), pair["reader_path"].as_array().unwrap().len()), (12, 14, 0));
    r.done();
    // At an entry the GENERATE or TERMINATE, also after a USE BEFORE REPORTING procedure, whose own statement counts for itself.
    let r = Record::of("by-reports", CONTROLS, "two-reports");
    let run = r.run();
    let by = |at: u64, name: &str, writes: bool| uses_at(&run, at, name).iter().filter(|u| u["writes"] == writes).map(|u| run["sites"][u["by"].as_u64().unwrap() as usize]["line"].as_u64().unwrap()).collect::<std::collections::BTreeSet<_>>();
    assert_eq!(by(26, "A", false), [53].into());
    assert_eq!(by(36, "A", false), [54].into());
    assert_eq!(by(39, "C2", false), [56].into());
    assert_eq!(by(45, "SEEN", true), [45].into());
    r.done();
}

/// FLT-038. What a statement passes by reference, with its item of RETURNING or GIVING: no copy.
#[test]
fn the_record_has_what_is_passed() {
    let passed = |r: &Record, line: u64| {
        let run = r.run();
        let at = |p: &&Value| run["sites"][p["site"].as_u64().unwrap() as usize]["line"] == line;
        run["passes"].as_array().unwrap().iter().filter(at).map(|p| p["of"]["name"].as_str().unwrap().to_string()).collect::<std::collections::BTreeSet<_>>()
    };
    let set = |all: &[&str]| all.iter().map(|s| s.to_string()).collect::<std::collections::BTreeSet<_>>();
    let r = Record::of("passes", SMALL, "passes");
    assert_eq!(passed(&r, 17), set(&["G", "R"]));
    assert_eq!(passed(&r, 19), set(&["E"]));
    // The part G2 is changed, and the CALL passes G. Each element of the table is one.
    assert_eq!(r.wrong(|_| true), NOTHING);
    assert_eq!(r.without_uses(17, "/G"), ["read - CALL - below:working-storage G at 17:12", "write - CALL - below:working-storage G at 17:12"]);
    assert_eq!(r.without_uses(19, "T.E"), ["read - CALL - below:working-storage E at 19:16", "write - CALL - below:working-storage E at 19:16"]);
    r.done();
    let r = Record::of("passes-link", PROGRAMS, "cics-abend-exit-reset-ibm");
    assert_eq!(passed(&r, 11), set(&["STEP"]));
    r.done();
    let r = Record::of("passes-invoke", PROGRAMS, "invoke-returning-asked-mf");
    // The object is no argument.
    assert_eq!(passed(&r, 41), set(&["K1", "V"]));
    r.done();
}

/// FLT-040 and 041. A side with its own USES stands for itself: the edge goes from the CALL which passes G to the statement below the
/// next CALL which reads it (HRLHLHPDF40A).
#[test]
fn only_the_excused_side_of_a_pair_is_replaced() {
    let r = Record::of("sides", SMALL, "global-and-passed");
    assert_eq!(r.wrong(|_| true), NOTHING);
    assert!(r.right()["inside, pairs"] > 0);
    let lost = r.without_edge("/G", 9, 15);
    assert!(lost.len() == 1 && lost[0].starts_with("reaches ") && lost[0].ends_with("CALL CALL working-storage G from 9:12 to 10:12"), "{lost:?}");
    r.done();
}

/// FLT-042 and 043. The innermost statement below the CALL which names the item counts, also one which passes it on.
#[test]
fn a_call_which_passes_the_item_on_is_asked() {
    for (program, inner, at_outer) in [("giving-global", 18, true), ("giving-external", 21, false)] {
        let r = Record::of(program, SMALL, program);
        assert_eq!(r.wrong(|_| true), NOTHING, "{program}");
        let right = r.right();
        assert!(right.contains_key(if at_outer { "inside" } else { "external" }), "{right:?}");
        let mut expected = vec![format!("read - CALL - below:working-storage I at {inner}:12"), format!("write - CALL - below:working-storage I at {inner}:12")];
        if at_outer {
            expected.push("write read CALL - below:working-storage I at 12:12".into());
        }
        assert_eq!(r.without_uses(inner, "/I"), expected, "{program}");
        r.done();
    }
}

/// The record of a program in which `word` in `unknown` stays only where `keep` says.
fn without_word(r: &Record, word: &str, keep: impl Fn(&Value) -> bool) -> Vec<String> {
    let has = |l: &Value| l["properties"]["unknown"].as_array().is_some_and(|all| all.iter().any(|u| u == word));
    assert!(r.lines().iter().any(has), "nothing tells {word}");
    r.wrong(|l| {
        if has(l) && !keep(l) {
            l["properties"]["unknown"].as_array_mut().unwrap().retain(|u| u != word);
        }
        true
    })
}

/// FLT-045 to 049. The graph tells `use-global` for what goes through a USE GLOBAL procedure, performed for a statement of a contained program
/// (HRLHLHPDFC0C): not for the edges inside of the procedure, and not where it has an open way.
#[test]
fn through_a_use_global_procedure_no_edge_is_asked_for() {
    let r = Record::of("use-global", CONTROLS, "use-global");
    assert_eq!(r.wrong(|_| true), NOTHING);
    let lost = without_word(&r, "use-global", |_| false);
    let has = |lost: &[String], start: &str, end: &str| lost.iter().any(|w| w.starts_with(start) && w.ends_with(end));
    // 045: from the CALL; 046: from the OPEN itself; 047: from one execution of the procedure to the next.
    for (start, end) in [
        ("reaches no-path DISPLAY CALL working-storage G ", "from 32:12 to 33:12"),
        ("reaches no-path DISPLAY CALL working-storage N ", "from 32:12 to 33:12"),
        ("reaches no-path DISPLAY OPEN working-storage G ", "from 38:12 to 39:12"),
        ("reaches later-call ADD ADD working-storage N ", "from 27:12 to 27:12"),
    ] {
        assert!(has(&lost, start, end), "{start}{end}: {lost:?}");
    }
    // 048 and 049: ADD to MOVE is an edge of the graph, by the GO TO, in one execution and from one to the next.
    let lost = r.without_edge("/G", 25, 24);
    assert_eq!(lost.len(), 2, "{lost:?}");
    assert!(has(&lost, "reaches - MOVE ADD working-storage G ", "from 25:12 to 24:12") && has(&lost, "reaches later-call MOVE ADD working-storage G ", "from 25:12 to 24:12"), "{lost:?}");
    // 048, without the way of the GO TO too: in one execution the OPEN of the contained program is no answer, only from one to the next.
    let (add, read) = (r.statement(25), r.statement(24));
    let (from, to) = (r.block_of(&r.statement(26)), r.block_of(&read));
    let is_edge = r.edge("/G", &add, &read);
    let is_way = |l: &Value| l["label"] == "FLOWS_TO" && r.blocks_from(&from).contains(&l["start"]["id"]) && l["end"]["id"] == to;
    assert!(r.lines().iter().any(is_way), "the GO TO goes to the start of the procedure");
    let lost = r.wrong(|l| !is_edge(l) && !is_way(l));
    assert_eq!(lost, ["reaches no-path MOVE ADD working-storage G from 25:12 to 24:12"]);
    r.done();
}

/// FLT-050. What a USE BEFORE REPORTING procedure leaves for its group is told by `use-reporting` of a statement for that report
/// (HRLHLHRWRI11), not what has no side in the section, and not where a way is open.
#[test]
fn through_a_use_before_reporting_procedure_no_edge_is_asked_for() {
    let r = Record::of("use-reporting", CONTROLS, "use-reporting");
    assert_eq!(r.wrong(|_| true), NOTHING);
    let lost = without_word(&r, "use-reporting", |_| false);
    assert!(lost.len() == 1 && lost[0].starts_with("reaches no-path GENERATE MOVE working-storage A from 28:12 to "), "{lost:?}");
    // Neither side in the section, without the edge and without a way: DISPLAY C is in no block.
    let (gives, shows) = (r.statement(32), r.statement(33));
    let is_edge = r.edge("/C", &gives, &shows);
    let apart = r.wrong(|l| {
        let stays = !is_edge(l);
        if let Some(statements) = l["properties"]["statements"].as_array_mut() {
            statements.retain(|s| *s != shows);
        }
        stays
    });
    assert_eq!(apart, ["reaches no-path DISPLAY MOVE working-storage C from 32:12 to 33:12"]);
    // Both in the section, and the way is open.
    assert_eq!(r.without_edge("/B", 27, 28), ["reaches - MOVE MOVE working-storage B from 27:12 to 28:12"]);
    r.done();
}

/// FLT-054. Two programs of one run have a group D1: the word at the GENERATE of the one tells nothing of the other (HRLHLHRWRI11).
#[test]
fn use_reporting_is_of_the_program_of_the_report() {
    let r = Record::of("reporting-two", CONTROLS, "reporting-two-programs");
    assert_eq!(r.wrong(|_| true), NOTHING);
    for (own, line) in [("FIRSTR", 25), ("SECONDR", 60)] {
        let lost = without_word(&r, "use-reporting", |l| !l["id"].as_str().unwrap().starts_with(&format!("statement:{own}/")));
        assert!(lost.len() == 1 && lost[0].starts_with(&format!("reaches no-path GENERATE MOVE working-storage A from {line}:12 to ")), "{own}: {lost:?}");
    }
    r.done();
}

/// FLT-055. A group of one name in two reports: `D1 OF R2` is that of R2 (HRLHLHRWRI17: "can be qualified by a report-name").
#[test]
fn use_reporting_respects_the_report_after_of() {
    let r = Record::of("reporting-qualified", CONTROLS, "reporting-qualified");
    assert_eq!(r.wrong(|_| true), NOTHING);
    // The word only at the GENERATE for the other report.
    let lost = r.wrong(|l| {
        if l["labels"][0] == "Statement" {
            l["properties"]["unknown"] = if l["properties"]["text"] == "GENERATE D1 OF R1" { json!(["use-reporting"]) } else { json!([]) };
        }
        true
    });
    assert_eq!(lost, ["reaches no-path GENERATE MOVE working-storage B from 35:12 to 29:14"]);
    r.done();
}

/// FLT-056. Each destination of an output CD is asked for (The Communication Module, SEND, as DFL-670).
#[test]
fn each_destination_of_a_cd_is_asked_for() {
    let r = Record::of("cd-table", CONTROLS, "cd-table");
    assert_eq!(r.wrong(|_| true), NOTHING);
    for line in [18, 19] {
        let of = r.statement(line);
        let lost = r.wrong(|l| l["label"] != "DEFINES_INTO" || l["start"]["id"] != of);
        assert!(lost.len() == 1 && lost[0].starts_with("reaches ") && lost[0].ends_with(&format!(" SEND MOVE communication O from {line}:12 to 20:12")), "{lost:?}");
    }
    // One for each destination: the bytes of the second one are between those of the other item of the table.
    assert_eq!(r.without_uses(20, ".ODEST"), ["read - SEND - communication DESTINATION of O at 20:12", "read write SEND - communication DESTINATION of O at 20:12"]);
    assert_eq!(r.without_uses(20, ".OERR"), ["write - SEND - communication ERROR of O at 20:12", "write read SEND - communication ERROR of O at 20:12"]);
    r.done();
}

/// FLT-051. A GENERATE which prints at two entries does not reach itself; executed again it does (HRLHLHRWRI0K).
#[test]
fn a_generate_does_not_reach_itself() {
    let r = Record::of("lines-twice", CONTROLS, "lines-twice");
    assert_eq!(r.wrong(|_| true), NOTHING);
    let run = r.run();
    let (once, looped) = (r.site(38), r.site(40));
    let from = |site: usize| run["reaches"].as_array().unwrap().iter().filter(|p| p["of"]["name"] == "LINE-COUNTER" && p["by_writer"] == site && p["by_reader"] == site).count();
    // Also behind the procedure of USE BEFORE REPORTING; what that one gives to the group is a pair.
    assert_eq!(from(once), 0);
    assert!(run["reaches"].as_array().unwrap().iter().any(|p| p["of"]["name"] == "A" && p["by_writer"] == r.site(32) && p["by_reader"] == once));
    assert!(from(looped) > 0);
    // Its USES are there all the same.
    let uses = |site: usize| run["uses"].as_array().unwrap().iter().filter(|u| u["of"]["name"] == "LINE-COUNTER" && u["by"] == site).count();
    assert!(uses(once) >= 4, "a read and a write at each of the two lines: {}", uses(once));
    let lost = r.without_edge("LINE-COUNTER", 40, 40);
    assert!(!lost.is_empty() && lost.iter().all(|w| w.starts_with("reaches ") && w.contains(" GENERATE GENERATE register LINE-COUNTER ")), "{lost:?}");
    r.done();
}

/// FLT-052 and 053. What has no item of the run is the same one below a CALL by its name: an index-name (HRLHLHPDF40F), and the record area of a
/// GLOBAL file (HRLHLHPDF40A).
#[test]
fn a_global_name_without_an_item_is_asked_for_below_the_call() {
    let r = Record::of("global-index", SMALL, "global-index");
    assert_eq!(r.wrong(|_| true), NOTHING);
    assert!(r.right()["inside"] > 0);
    let lost = r.without_uses(16, "/IX");
    for w in ["read - CALL - below:index IX at 10:12", "write - CALL - below:index IX at 10:12", "read - SET - index IX at 16:12", "write - SET - index IX at 16:12"] {
        assert!(lost.contains(&w.to_string()), "{w}: {lost:?}");
    }
    r.done();
    let r = Record::of("global-file", PROGRAMS, "undefined-global-read-ibm");
    assert_eq!(r.wrong(|_| true), NOTHING);
    let read = r.statement(28);
    let lost = r.wrong(|l| l["label"] != "USES" || l["start"]["id"] != read);
    assert!(lost.contains(&"write - CALL - global:file F at 19:12".to_string()) && lost.contains(&"write - READ - file F at 28:12".to_string()), "{lost:?}");
    r.done();
}

// -- one control for each condition ------------------------------------------

/// FLT-057. An index-name is the one of its name and of its program, and it ends a write as an item does.
#[test]
fn an_index_name_is_of_its_name_and_program() {
    let r = Record::of("two-indexes", SMALL, "two-indexes");
    assert_eq!(r.wrong(|_| true), NOTHING);
    assert_eq!(r.without_uses(12, "/IX"), ["read - MOVE - index IX at 12:12"]);
    // The pair of the first SET, which the second one ends.
    let (first, second, reader) = (r.site(9), r.site(10), r.site(12));
    let ended = in_run(|l| {
        for p in l["reaches"].as_array_mut().unwrap().iter_mut().filter(|p| p["writer"] == second && p["reader"] == reader) {
            (p["writer"], p["by_writer"]) = (json!(first), json!(first));
        }
    });
    assert_eq!(r.wrong(ended), ["reaches ended MOVE SET index IX from 9:12 to 12:12"]);
    r.done();
    let r = Record::of("index-of-each", SMALL, "index-of-each");
    assert_eq!(r.wrong(|_| true), NOTHING);
    let set = r.statement(20);
    let of_the_other = r.wrong(|l| {
        if l["label"] == "USES" && l["start"]["id"] == set {
            l["end"]["id"] = json!("data:OUTX/IX");
        }
        true
    });
    assert!(of_the_other.contains(&"write - SET - index IX at 20:12".to_string()), "{of_the_other:?}");
    r.done();
}

/// FLT-058. The innermost statement below a CALL which names the item itself is asked: not one which has only its bytes or names it as a
/// subscript, and what is passed is so in its own storage only (HRLHLHPDF40A).
#[test]
fn the_innermost_statement_with_the_name_is_asked() {
    // Correct graphs. MIDN names G as a subscript, and MIDQ passes what is at the same place of its own storage.
    for program in ["giving-nested", "passed-beside", "passed-area", "global-group", "global-indexes", "global-passed-too"] {
        let r = Record::of(program, SMALL, program);
        assert_eq!(r.wrong(|_| true), NOTHING, "{program}");
        r.done();
    }
    // Into DEEP and out of it: the edges are those of its ADD, though the CALL above it names G too.
    let r = Record::of("nested", SMALL, "giving-nested");
    for (from, to, pair) in [(25, 11, "DISPLAY CALL working-storage G from 10:12 to 11:12"), (9, 25, "CALL MOVE working-storage G from 9:12 to 10:12")] {
        let lost = r.without_edge("/G", from, to);
        assert!(lost.iter().any(|w| w.starts_with("reaches ") && w.ends_with(pair)), "{pair}: {lost:?}");
    }
    r.done();
    // MIDG passes the group and has the USES of it; the ADD of its part is the one which counts for the CALL above.
    let r = Record::of("group", SMALL, "global-group");
    let lost = r.without_uses(25, ".G1");
    assert!(lost.contains(&"write - CALL - global:working-storage G1 at 11:12".to_string()), "{lost:?}");
    r.done();
    // MIDI writes another index-name by the same CALL.
    let r = Record::of("indexes", SMALL, "global-indexes");
    let lost = r.without_edge("/IX", 27, 11);
    assert!(lost.len() == 1 && lost[0].starts_with("reaches ") && lost[0].ends_with(" DISPLAY CALL index IX from 10:12 to 11:12"), "{lost:?}");
    r.done();
    // The CALL has the USES itself, so the edge is asked for from it, though SG names G too.
    let r = Record::of("passed-too", SMALL, "global-passed-too");
    let lost = r.without_edge("/G", 9, 10);
    assert!(lost.len() == 1 && lost[0].ends_with(" DISPLAY CALL working-storage G from 9:12 to 10:12"), "{lost:?}");
    r.done();
}

/// FLT-059. An EXTERNAL item which the contained program has by its GLOBAL name is asked for there.
#[test]
fn an_external_item_by_its_global_name_is_asked_for() {
    let r = Record::of("external-global", SMALL, "external-global");
    assert_eq!(r.wrong(|_| true), NOTHING);
    let lost = r.without_uses(15, "/X");
    for w in ["write - ADD - working-storage X at 15:12", "write - CALL - global:working-storage X at 9:12"] {
        assert!(lost.contains(&w.to_string()), "{w}: {lost:?}");
    }
    r.done();
}

/// FLT-060. The pair of the caller excuses a pair of a later call, of a parameter, with the same two statements only.
#[test]
fn only_a_later_pair_of_a_parameter_is_that_of_the_calls() {
    let r = Record::of("later-each", PROGRAMS, "calls");
    let of_x = |p: &Value| p["later"] == true && p["of"]["name"] == "X";
    assert!(r.run()["reaches"].as_array().unwrap().iter().any(of_x));
    let each = |change: &dyn Fn(&mut Value)| r.wrong(in_run(|l| l["reaches"].as_array_mut().unwrap().iter_mut().for_each(change)));
    let x = |lost: Vec<String>, what: &str| assert!(!lost.is_empty() && lost.iter().all(|w| w.starts_with("reaches ") && w.contains(" linkage X ")), "{what}: {lost:?}");
    x(each(&|p| if of_x(p) { p["later"] = json!(false) }), "not a later one");
    x(each(&|p| if of_x(p) { p["of"]["area"] = json!("Based(0)") }), "not a parameter");
    let (first, second, other) = (r.site(11), r.site(13), r.site(31));
    for path in ["writer_path", "reader_path"] {
        let lost = each(&|p| {
            if p["writer"] == first && p["reader"] == second {
                p[path] = if path == "writer_path" { json!([other]) } else { json!([{ "by": other }]) };
            }
        });
        x(lost, path);
    }
    r.done();
}

/// FLT-061. What SEND sends is no CD, whatever its length, and ENABLE with TERMINAL reads the source (as DFL-669, 670).
#[test]
fn only_the_area_of_the_cd_is_asked_for_by_its_fields() {
    let r = Record::of("cd-sent", CONTROLS, "cd-table");
    // 33 bytes, as a CD for I-O.
    assert_eq!(r.without_uses(20, "/X"), ["read - SEND - working-storage X at 20:12"]);
    r.done();
    let r = Record::of("cd-terminal", CONTROLS, "cd-kinds");
    let line = r.lines().iter().find(|l| l["properties"]["text"].as_str().is_some_and(|t| t.starts_with("ENABLE INPUT TERMINAL"))).unwrap()["properties"]["line"].as_u64().unwrap();
    assert_eq!(r.without_uses(line, ".ISRC"), [format!("read - ENABLE - communication SOURCE of I at {line}:12")]);
    r.done();
}

/// FLT-065 and 066. A record behind a CD has the bytes of its area, and is an item as any other where a statement names it.
#[test]
fn a_record_behind_a_cd_is_not_the_cd() {
    let r = Record::of("cd-records", CONTROLS, "cd-records");
    assert_eq!(r.wrong(|_| true), NOTHING);
    // The date is no field which SEND uses of a CD for I-O, and the first bytes are none which ACCEPT sets in one for INPUT.
    assert_eq!(r.without_edge("BREC", 24, 25), ["reaches - SEND MOVE communication BREC from 24:12 to 25:12"]);
    let lost = r.without_edge(".IHEAD", 27, 28);
    assert!(lost.len() == 1 && lost[0].starts_with("reaches - DISPLAY ACCEPT communication ") && lost[0].ends_with(" from 27:12 to 28:12"), "{lost:?}");
    assert_eq!(r.without_uses(25, "/BREC"), ["read - SEND - communication BREC at 25:12"]);
    r.done();
}

/// FLT-067 to 069. MIDR passes G, and the CALL in XR has G as its parameter and as a subscript: the CALL in MIDR counts, and that in XR
/// passes the parameter (HRLHLHPDF40A, HRLHLHPDF804).
#[test]
fn a_call_with_the_item_as_a_subscript_does_not_count() {
    let r = Record::of("passed-then-subscript", CONTROLS, "passed-then-subscript");
    assert_eq!(r.wrong(|_| true), NOTHING);
    for (from, to, pair) in [(7, 14, "CALL MOVE working-storage G from 7:12 to 8:12"), (14, 9, "DISPLAY CALL working-storage G from 8:12 to 9:12")] {
        let lost = r.without_edge("/G", from, to);
        assert!(lost.iter().any(|w| w.starts_with("reaches ") && w.ends_with(pair)), "{pair}: {lost:?}");
    }
    let lost = r.without_uses(25, "/L");
    assert!(lost.contains(&"write - CALL - below:linkage L at 25:12".to_string()), "{lost:?}");
    // The CALL itself reads the subscript by its own name.
    let run = r.run();
    assert!(uses_at(&run, 25, "G").iter().any(|u| u["writes"] == false && u["below"] == false));
    // The same if the way has the CALL in XR with the name of the subscript: it does not pass G, so that in MIDR counts.
    let (inner, g) = (r.site(25), uses_at(&run, 25, "G")[0]["of"].clone());
    let by_subscript = |edge: bool| {
        let lost = r.edge("/G", &r.statement(14), &r.statement(9));
        let (inner, g) = (inner, g.clone());
        r.wrong(move |l| {
            let stays = edge || !lost(l);
            if l["type"] == "run" {
                for kind in ["uses", "reaches"] {
                    for x in l[kind].as_array_mut().unwrap() {
                        for path in ["path", "reader_path"] {
                            for b in x[path].as_array_mut().into_iter().flatten().filter(|b| b["by"] == inner) {
                                (b["program"], b["item"], b["name"], b["area"]) = (g["program"].clone(), g["item"].clone(), g["name"].clone(), g["area"].clone());
                            }
                        }
                    }
                }
            }
            stays
        })
    };
    assert_eq!(by_subscript(true), NOTHING);
    assert!(by_subscript(false).iter().any(|w| w.ends_with("DISPLAY CALL working-storage G from 8:12 to 9:12")));
    r.done();
}

/// FLT-062. `use-global` counts at the file statement whose procedure is in a program around its own, and where each way is ended too.
#[test]
fn use_global_is_of_a_program_around() {
    let r = Record::of("use-global-at", CONTROLS, "use-global");
    let call = r.statement(32);
    let at_the_call = r.wrong(|l| {
        if l["labels"][0] == "Statement" {
            l["properties"]["unknown"] = if l["id"] == call { json!(["use-global"]) } else { json!([]) };
        }
        true
    });
    assert!(at_the_call.iter().any(|w| w.ends_with(" DISPLAY CALL working-storage N from 32:12 to 33:12")), "{at_the_call:?}");
    r.done();
    let r = Record::of("use-global-ended", CONTROLS, "use-global-ended");
    assert_eq!(r.wrong(|_| true), NOTHING);
    assert_eq!(without_word(&r, "use-global", |_| false), ["reaches later-call MOVE MOVE working-storage P from 24:12 to 23:12"]);
    r.done();
}

/// FLT-063. `use-reporting` at a statement for another report of the program tells nothing.
#[test]
fn use_reporting_at_another_report_tells_nothing() {
    let r = Record::of("reporting-other", CONTROLS, "reporting-of");
    let lost = r.wrong(|l| {
        if l["labels"][0] == "Statement" {
            l["properties"]["unknown"] = if l["properties"]["text"] == "GENERATE D1" { json!(["use-reporting"]) } else { json!([]) };
        }
        true
    });
    assert!(lost.len() == 1 && lost[0].starts_with("reaches no-path GENERATE MOVE working-storage B from 35:12 to "), "{lost:?}");
    r.done();
}

/// FLT-064. HANDLE ABEND RESET tells only a pair without a way, of an item of LINKAGE.
#[test]
fn a_reset_tells_only_what_has_no_way() {
    let r = Record::of("reset-each", PROGRAMS, "cics-abend-exit-reset-ibm");
    let in_working = r.wrong(|l| {
        if l["labels"][0] == "DataItem" && l["id"].as_str().unwrap().starts_with("data:CXPC/") {
            l["properties"]["section"] = json!("working-storage");
        }
        true
    });
    assert!(in_working.len() == 1 && in_working[0].starts_with("reaches no-path DISPLAY MOVE working-storage DFHCOMMAREA from "), "{in_working:?}");
    // The word at a statement which is no RESET, as it is at HANDLE ABEND PROGRAM.
    let elsewhere = r.wrong(|l| {
        if l["labels"][0] == "Statement" && l["id"].as_str().unwrap().starts_with("statement:CXPC/") {
            let is_abend = l["properties"]["text"].as_str().unwrap().starts_with("EXEC CICS ABEND");
            l["properties"]["unknown"] = if is_abend { json!(["abend-program"]) } else { json!([]) };
        }
        true
    });
    assert!(elsewhere.len() == 1 && elsewhere[0].starts_with("reaches no-path DISPLAY MOVE linkage DFHCOMMAREA from "), "{elsewhere:?}");
    // With a way from the block of the RESET, which ends in an abend, to the start of the program.
    let entry = |l: &Value| l["labels"][0] == "Statement" && l["properties"]["text"].as_str().is_some_and(|t| t.starts_with("EXEC CICS ASSIGN ABCODE")) && l["id"].as_str().unwrap().starts_with("statement:CXPC/");
    let reset = |l: &Value| l["properties"]["text"].as_str().is_some_and(|t| t.starts_with("EXEC CICS HANDLE ABEND RESET")) && l["id"].as_str().unwrap().starts_with("statement:CXPC/");
    let of = |is_it: &dyn Fn(&Value) -> bool| r.block_of(&r.lines().into_iter().find(|l| l["labels"][0] == "Statement" && is_it(l)).unwrap()["id"]);
    let (from, to) = (of(&reset), of(&entry));
    let open = r.wrong(|l| {
        if l["label"] == "FLOWS_TO" && l["start"]["id"] == to {
            (l["start"]["id"], l["end"]["id"]) = (from.clone(), to.clone());
        }
        true
    });
    assert!(open.iter().any(|w| w.starts_with("reaches - DISPLAY MOVE linkage DFHCOMMAREA from ")), "{open:?}");
    r.done();
}
