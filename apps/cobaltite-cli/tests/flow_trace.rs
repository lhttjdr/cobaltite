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
const NOTHING_TO_COMPARE: [&str; 34] = [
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
    println!("{} programs: {total:#?}", found.len());
    assert!(wrong.is_empty(), "{} differences between the runs and the graph:\n{}", wrong.len(), wrong.join("\n"));
    // They are some MB, and of use only when something is wrong.
    fs::remove_dir_all(&work).unwrap();
}

/// A line of `known.tsv` whose program no longer shows the defect is to go.
#[test]
fn a_known_defect_which_is_gone_is_found() {
    let wrong = flow::differences(&[("index-names".to_string(), Vec::new())].into());
    assert_eq!(wrong.len(), 2, "{wrong:?}");
    assert!(wrong.iter().all(|w| w.starts_with("no longer so") && w.contains("\tindex-names")), "{wrong:?}");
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

/// The line for the number of occurrences of a table does not cover a statement which names that item. The graph has that number
/// for a statement which needs it only for the length of the table too.
#[test]
fn a_lost_read_of_a_count_is_found() {
    let (work, file) = small("count", "count-named");
    assert!(flow::compare(&file).unwrap().0.is_empty());
    let all = fs::read_to_string(&file).unwrap();
    changed(&file, &all, |l| l["label"] != "USES" || !l["end"]["id"].as_str().unwrap().ends_with("/N"));
    let findings = flow::compare(&file).unwrap().0;
    assert!(findings.iter().any(|f| f.kind == "count" && f.example == "N at 14:12"), "{findings:?}");
    let wrong = wrong_in("count-named", &file);
    assert_eq!(wrong.len(), 2, "{wrong:?}");
    for (verb, place) in [("MOVE", "N at 12:12"), ("DISPLAY", "N at 13:12")] {
        assert!(wrong.iter().any(|w| w.contains(&format!("read\t-\t{verb}\t")) && w.ends_with(place)), "{wrong:?}");
    }
    fs::remove_dir_all(&work).unwrap();
}

/// The lines for GLOBAL items do not cover an argument which the CALL passes.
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
