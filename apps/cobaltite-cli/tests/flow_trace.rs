//! What a run reads and writes against the data flow graph (design/flow-trace.md): the programs of `tests/compile`,
//! and in `tests/flow/programs` a small one for each cause of `tests/flow/known.tsv` which those do not show.
//! `tests/nist.rs` does the same with the programs of the COBOL 85 suite.

mod flow;
mod parallel;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const PROGRAMS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/compile");
const SMALL: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/flow/programs");

/// Those which `run` refuses, so that nothing is recorded.
const REFUSED: &[&str] = &["description-messages-refused-shift-jis"];

fn words(programs: &str, name: &str, extension: &str) -> Vec<String> {
    let text = fs::read_to_string(Path::new(programs).join(format!("{name}.{extension}"))).unwrap_or_default();
    text.split_whitespace().map(|w| w.replace("{programs}", programs)).collect()
}

/// Runs a program as `tests/compile.rs` does, and gives the file of the recorder.
fn recorded(programs: &str, name: &str, work: &Path) -> PathBuf {
    let folder = work.join(name);
    fs::create_dir_all(&folder).unwrap();
    let at = |file: String| Some(Path::new(programs).join(file)).filter(|p| p.exists());
    let (debugging, arguments): (Vec<String>, Vec<String>) = words(programs, name, "execute").into_iter().partition(|w| w == "--debugging");
    let mut command = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
    command.env_remove("ORACLE_HOME").arg("run");
    let mcs = words(programs, name, "mcs").first().and_then(|m| at(m.clone()));
    for (option, file) in [("--input", at(format!("{name}.toml"))), ("--mcs", mcs), ("--rules", at(format!("rules/{name}.toml")))] {
        if let Some(file) = file {
            command.arg(option).arg(file);
        }
    }
    let environment = fs::read_to_string(Path::new(programs).join(format!("{name}.env"))).unwrap_or_default();
    let environment = environment.lines().filter_map(|l| l.split_once('=')).map(|(n, v)| (n, v.replace('@', &folder.display().to_string()).replace("{programs}", programs)));
    let trace = work.join(format!("{name}.flow"));
    let input = fs::File::open(Path::new(programs).join(format!("{name}.in"))).map_or_else(|_| Stdio::null(), Stdio::from);
    command
        .args(words(programs, name, "args"))
        .args(&debugging)
        .arg(Path::new(programs).join(format!("{name}.cbl")))
        .args(words(programs, name, "sources").iter().map(|s| Path::new(programs).join(s)))
        .arg("--")
        .args(&arguments)
        .envs(environment)
        .env("COBALTITE_FLOW_TRACE", &trace)
        .current_dir(&folder)
        .stdin(input)
        .output()
        .unwrap();
    trace
}

fn names(programs: &str) -> Vec<String> {
    fs::read_dir(programs).unwrap().flatten().filter_map(|e| e.file_name().to_str()?.strip_suffix(".cbl").map(String::from)).collect()
}

#[test]
fn the_graph_has_what_the_runs_show() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("flow-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let all: Vec<(&str, String)> = [PROGRAMS, SMALL].iter().flat_map(|p| names(p).into_iter().map(|n| (*p, n))).collect();
    let results = parallel::each(&all, || (), |_, (programs, name)| flow::compare(&recorded(programs, name, &work)));
    let (mut found, mut total, mut wrong) = (flow::Found::new(), flow::Counts::default(), Vec::new());
    for ((_, name), result) in all.iter().zip(results) {
        match result {
            Some((findings, counts)) => {
                total.add(&counts);
                found.insert(name.clone(), findings);
            }
            None if REFUSED.contains(&name.as_str()) => {}
            None => wrong.push(format!("{name}: nothing was recorded")),
        }
    }
    // The others are of the COBOL 85 suite.
    let is_nist = |p: &str| p.len() >= 6 && p.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit());
    wrong.extend(flow::needed().iter().filter(|p| !found.contains_key(**p) && !is_nist(p)).map(|p| format!("{p} of tests/flow/known.tsv is no program")));
    wrong.extend(flow::differences(&found));
    println!("{} programs: {total:?}", found.len());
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

/// Without an edge which the run needs the comparison says so.
#[test]
fn an_edge_taken_out_is_found() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("flow-out-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let file = recorded(SMALL, "edges", &work);
    // STOP RUN reads RETURN-CODE.
    assert!(flow::compare(&file).unwrap().0.iter().all(|f| f.kind == "register"));
    let all = fs::read_to_string(&file).unwrap();
    for (label, edge) in [("\"label\":\"USES\"", "write"), ("\"label\":\"REACHES\"", "reaches")] {
        fs::write(&file, all.lines().filter(|l| !l.contains(label)).map(|l| format!("{l}\n")).collect::<String>()).unwrap();
        let findings = flow::compare(&file).unwrap().0;
        assert!(findings.iter().any(|f| f.edge == edge), "{label}: {findings:?}");
        let wrong = flow::differences(&[("edges".to_string(), findings)].into());
        assert!(wrong.iter().any(|w| w.starts_with("not in the graph: edges")), "{wrong:?}");
    }
    fs::remove_dir_all(&work).unwrap();
}
