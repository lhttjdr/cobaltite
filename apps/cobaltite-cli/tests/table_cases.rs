//! Tables, OCCURS DEPENDING ON, SEARCH, SORT and MERGE of Micro Focus: the rows of `design/cases/tables-sort.tsv`, each a program
//! in `table_cases.txt` with the page it rests on. `run`, the compiled program and Java have to show the same, end with the
//! same status of the process, and tell the same where the run stops. The cases `report-…` are the rows of `design/cases/reports.tsv`:
//! they read the file of the report and display its lines.
//!
//! A case starts with `=== <id> <name>: <what it is> (<page>)`; `table-012` is the row TABLE-012 of the table. The line after it
//! has the status (`stops`: any but that of a program which ended well), the dialect, and for `run`, compiled programs, Java,
//! `check` and the graph one of these:
//! - `yes`;
//! - `no`: refused there as not yet, with the words of `--- not yet` (`not_yet/mod.rs`); for `check --for run`, that the run stops without having shown anything, which only the run tells;
//! - `stops`, for Java: the program is translated, and its run stops where the others go on, not yet, with the words of `--- not yet`;
//! - `wrong`: a known defect, `defect` in the table. It is executed too, and the test fails when it is right, so that who
//!   corrects it writes `yes`;
//! - `unknown`, for the graph: it tells that it does not know something.
//!
//! The graph is compared with the items behind `--- items`, the last part of the case, with their lengths (`graph_items/mod.rs`): `no` if it
//! lacks one or its length, `wrong` if it has another length, both known defects. Without items it would not be known whether the graph is
//! right, so `graph_has_items` refuses such a case. The table has the same marks (`rows_have_the_marks_of_the_graph`).
//!
//! `level UAR001=unguaranteed` at its end gives `--unspecified`: the level of a point which no manual settles.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

mod graph_items;
mod native;
mod not_yet;
mod parallel;
mod selection;

use not_yet::NotYet;

const RULES: &str = "format = 1\nname = 'unix-mf'\nextends = ['MF']\nplatform = 'unix'\n";
/// The rules of RM/COBOL have none for these questions of files, which a user has to answer.
const FILES_OF_RM: &str = "format = 1\nname = 'files-rm'\nextends = ['RM']\nplatform = 'unix'\n[run.files]\nassigned-name = 'item-or-name'\n\
    length-of-record = 'micro-focus'\nrest-of-area = 'spaces'\nstatus = 'ibm'\nrecord-contains = 'fixed'\n";

struct Case {
    title: String,
    status: Option<i32>,
    dialect: String,
    run: String,
    compiled: String,
    java: String,
    check: String,
    graph: String,
    level: Option<String>,
    source: String,
    out: String,
    told: Option<String>,
    items: Vec<graph_items::Item>,
}

impl Case {
    /// Whether something is executed: a program which is refused before that shows nothing.
    fn is_accepted(&self) -> bool {
        self.status.is_some() || !self.out.is_empty()
    }
}

fn cases() -> Vec<Case> {
    let text = not_yet::cases_of("table_cases.txt");
    let mut all = Vec::new();
    for case in text.split("=== ").skip(1) {
        let (title, rest) = case.split_once('\n').unwrap();
        let (facts, rest) = rest.split_once('\n').unwrap();
        let facts: Vec<&str> = facts.strip_prefix("--- ").unwrap().split(' ').collect();
        let known = |name: &str| facts.iter().position(|f| *f == name).map(|at| facts[at + 1].to_string());
        let fact = |name: &str| known(name).unwrap_or_else(|| panic!("{title}: no {name}"));
        let (rest, items) = rest.split_once("--- items\n").unwrap_or((rest, ""));
        let (source, rest) = rest.split_once("--- out\n").unwrap();
        let (out, told) = rest.split_once("--- told\n").map_or((rest, None), |(out, told)| (out, Some(told.trim_end().to_string())));
        all.push(Case {
            title: title.to_string(),
            status: fact("status").parse().ok(),
            dialect: fact("dialect"),
            run: fact("run"),
            compiled: fact("compiled"),
            java: fact("java"),
            check: fact("check"),
            graph: fact("graph"),
            level: known("level"),
            source: source.to_string(),
            out: out.trim_end_matches('\n').to_string(),
            told,
            items: graph_items::items(items),
        });
    }
    all
}

fn shown(o: &Output) -> String {
    format!("{:?}\n{}{}", o.status.code(), String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

/// Whether the program did what the case has.
fn fits(case: &Case, o: &Output) -> bool {
    let is_status = match case.status {
        Some(status) => o.status.code() == Some(status),
        None => !o.status.success(),
    };
    let out = String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n");
    is_status && out.trim_end_matches('\n') == case.out && case.told.as_ref().is_none_or(|t| String::from_utf8_lossy(&o.stderr).contains(t.as_str()))
}

fn javac(folder: &Path, classes: Option<&Path>, files: &[String]) -> Output {
    let mut c = Command::new("javac");
    c.args(["-J-XX:TieredStopAtLevel=1", "-J-XX:+UseSerialGC", "-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", "-d", "."]);
    if let Some(classes) = classes {
        c.arg("-cp").arg(classes);
    }
    c.args(files).current_dir(folder).output().expect("javac has to be on the PATH")
}

/// Whether the mark for the graph tells which items it is about.
fn has_items(case: &Case) -> bool {
    match case.graph.as_str() {
        "yes" | "no" | "wrong" => !case.items.is_empty(),
        mark => mark == "unknown",
    }
}

#[test]
fn graph_has_items() {
    let mut cases = cases();
    let without: Vec<&str> = cases.iter().filter(|c| !has_items(c)).map(|c| c.title.as_str()).collect();
    assert!(without.is_empty(), "`graph yes` without `--- items` compares nothing, and there is no other mark than `no`, `wrong` and `unknown`: {without:#?}");
    let case = &mut cases[0];
    (case.graph, case.items) = ("yes".into(), Vec::new());
    assert!(!has_items(case));
    for (mark, holds) in [("no", false), ("wrong", false), ("read", false), ("unknown", true)] {
        case.graph = mark.into();
        assert_eq!(has_items(case), holds, "{mark}");
    }
}

/// The column `graph` of a row has the mark of its case, where `yes` tells of `wrong` and `unknown` too that a test runs it, and a row whose
/// graph is not right is a `defect`.
#[test]
fn rows_have_the_marks_of_the_graph() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../design/cases");
    let tables = ["tables-sort.tsv", "reports.tsv"].map(|t| fs::read_to_string(folder.join(t)).unwrap().replace("\r\n", "\n"));
    let rows: Vec<Vec<&str>> = tables.iter().flat_map(|t| t.lines().skip(1)).map(|l| l.split('\t').collect()).collect();
    let mut wrong = Vec::new();
    for case in cases() {
        let id = case.title.split(' ').next().unwrap().to_uppercase();
        let Some(row) = rows.iter().find(|r| r[0] == id) else {
            wrong.push(format!("{id} has no row"));
            continue;
        };
        let is_defect = ["no", "wrong"].contains(&case.graph.as_str());
        let column = if case.graph == "no" { "no" } else { "yes" };
        if row[11] != column || is_defect && row[8] != "defect" {
            wrong.push(format!("{id} has {} and {} in the table, and `graph {}` in its case", row[11], row[8], case.graph));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn table_cases() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("table-cases-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    let runtime = work.join("runtime");
    fs::create_dir_all(&runtime).unwrap();
    let rules = work.join("unix-mf.toml");
    fs::write(&rules, RULES).unwrap();
    let files_of_rm = work.join("files-rm.toml");
    fs::write(&files_of_rm, FILES_OF_RM).unwrap();
    let cases = cases();
    assert!(cases.len() > 200, "{} cases", cases.len());
    let cobaltite = |command: &str, case: &Case, folder: &Path| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        // GC+IBM is a standard of GnuCOBOL: the rules of cobc with -std=ibm.
        let (dialect, standard) = case.dialect.split_once('+').map_or((case.dialect.as_str(), None), |(d, _)| (d, Some(&case.dialect)));
        c.arg(command).args(["--format", "FREE", "--dialect", dialect]);
        if let Some(standard) = standard {
            c.arg("--rules").arg(format!("{dialect},{standard}"));
        }
        if case.dialect.starts_with("MF") {
            c.arg("--rules").arg(&rules);
        }
        if case.dialect == "RM" {
            c.arg("--rules").arg(&files_of_rm);
        }
        if let Some(level) = &case.level {
            c.args(["--unspecified", level]);
        }
        c.arg("../m.cbl").current_dir(folder).stdin(Stdio::null());
        c
    };
    // The runtime of Java is the same for all: it is compiled once, from the first case which writes files. A part which
    // that case has no use for, as CobolSort, is compiled with the case which has it.
    let is_runtime = |name: &str| ["Cobol", "Functions.java", "HexFloat.java", "Unspecified.java"].iter().any(|r| name.starts_with(r));
    let with_files = cases.iter().find(|c| c.java == "yes" && c.source.contains("file-control")).expect("a case with files");
    let folder = runtime.join("j");
    fs::create_dir_all(&folder).unwrap();
    fs::write(runtime.join("m.cbl"), &with_files.source).unwrap();
    let made = cobaltite("java", with_files, &folder).args(["-o", "."]).output().unwrap();
    assert!(made.status.success(), "{}", shown(&made));
    let files: Vec<String> = fs::read_dir(&folder).unwrap().flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|n| n.ends_with(".java") && is_runtime(n)).collect();
    let made = javac(&folder, None, &files);
    assert!(made.status.success(), "{}", shown(&made));
    let not_yet = NotYet::of(&["table_cases.txt"]);
    let options = native::options();
    if let Err(why) = options {
        eprintln!("Skipped: compiled programs: {why}.");
    }

    let cases = selection::selected(cases, |c| c.title.split(' ').next().unwrap());
    let wrong: Vec<String> = parallel::each(&cases, || (), |_, case| {
        let mut wrong = Vec::new();
        // The warning for an accepted point is told when the program is made, not when it runs.
        let with_told = |mut ran: Output, made: &Output| {
            if case.is_accepted() {
                ran.stderr.extend_from_slice(&made.stderr);
            }
            ran
        };
        let here = work.join(case.title.split(' ').next().unwrap());
        let [run, compiled, java] = ["r", "c", "j"].map(|f| here.join(f));
        [&run, &compiled, &java].iter().for_each(|f| fs::create_dir_all(f).unwrap());
        fs::write(here.join("m.cbl"), &case.source).unwrap();
        let ran = cobaltite("run", case, &run).output().unwrap();
        let mut refused_otherwise = Vec::new();
        let mut is_not_yet = |way: &str, o: &Output| {
            let differs = not_yet.differs(case.title.split(' ').next().unwrap(), way, o);
            let is_right = differs.is_none() && !fits(case, o);
            refused_otherwise.extend(differs);
            is_right
        };
        // What it shows before that is compared too.
        let stops_not_yet = |o: &Output| {
            let differs = not_yet.stops_otherwise(case.title.split(' ').next().unwrap(), "java", o);
            let is_right = differs.is_none() && !fits(case, o);
            (is_right, differs)
        };
        let mut tell = |way: &str, known: &str, is_right: bool, o: &Output| {
            if is_right == (known == "wrong") {
                wrong.push(format!("{way}, which is {known} in the case: {}", shown(o)));
            }
        };
        tell("run", &case.run, fits(case, &ran), &ran);
        if let Ok(options) = options {
            let made = cobaltite("compile", case, &compiled).args(options).args(["-o", "program"]).output().unwrap();
            // What run refuses before anything is executed, compile refuses too.
            let ran = if made.status.success() { with_told(Command::new(compiled.join("program")).current_dir(&compiled).stdin(Stdio::null()).output().unwrap(), &made) } else { made };
            let is_right = if case.compiled == "no" { is_not_yet("compiled", &ran) } else { fits(case, &ran) };
            tell("compiled", &case.compiled, is_right, &ran);
        }
        let made = cobaltite("java", case, &java).args(["-o", "."]).output().unwrap();
        let is_made = made.status.success();
        let translated = made.clone();
        let ran = if is_made {
            let files: Vec<String> = fs::read_dir(&java).unwrap().flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|n| n.ends_with(".java") && !folder.join(n).with_extension("class").exists()).collect();
            let made = javac(&java, Some(&folder), &files);
            if made.status.success() {
                let classes = std::env::join_paths([java.as_path(), folder.as_path()]).unwrap();
                Command::new("java").args(["-XX:TieredStopAtLevel=1", "-XX:+UseSerialGC", "-XX:-UsePerfData", "-cp"]).arg(classes).arg("M").current_dir(&java).stdin(Stdio::null()).output().map(|ran| with_told(ran, &translated)).unwrap()
            } else {
                made
            }
        } else {
            made
        };
        let is_right = match case.java.as_str() {
            "no" => is_not_yet("java", &ran),
            "stops" => {
                let (is_right, differs) = stops_not_yet(&ran);
                refused_otherwise.extend(differs);
                is_made && is_right
            }
            _ => fits(case, &ran),
        };
        tell("java", &case.java, is_right, &ran);
        // A program which runs has no error in `check`, which with `--for run` tells all that `run` refuses before it executes anything
        // (docs/using/json.md); and the graph has nothing unknown for it.
        let checked = cobaltite("check", case, &run).args(["--json", "--for", "run"]).output().unwrap();
        let tells = checked.status.success() == case.is_accepted();
        tell("check", &case.check, if case.check == "no" { !tells } else { tells }, &checked);
        // `analyze` reads a project. The graph is the same at each level.
        let (graph, project) = (here.join("graph"), here.join("p"));
        fs::create_dir_all(&project).unwrap();
        fs::write(project.join("m.cbl"), &case.source).unwrap();
        let (dialect, standard) = case.dialect.split_once('+').map_or((case.dialect.as_str(), None), |(d, _)| (d, Some(&case.dialect)));
        // A project writes a dialect in small letters, but with a version as it is.
        let named = if dialect.starts_with("MF:") { dialect.to_string() } else { dialect.to_lowercase() };
        let more = match standard {
            Some(standard) => vec![dialect.to_string(), standard.clone()],
            None if case.dialect.starts_with("MF") => vec![rules.display().to_string()],
            None if case.dialect == "RM" => vec![files_of_rm.display().to_string()],
            None => Vec::new(),
        };
        fs::write(project.join("cobaltite.toml"), format!("[project]\nname = 'm'\nsources = ['.']\n[source]\nformat = 'free'\ndialect = '{named}'\nrules = {more:?}\n")).unwrap();
        let mut analyze = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        let analyzed = analyze.args(["analyze", "--compress", "none", "--project"]).arg(&project).arg("-o").arg(&graph).stdin(Stdio::null()).output().unwrap();
        // It has the program, and tells what it does not know of it. That a caller from outside can come again is no question here.
        let written = fs::read_to_string(graph.join("graph.ndjson")).unwrap_or_default();
        let has_unknown = written.lines().any(|l| l.contains("\"unknown") && !l.contains("\"unknown\":[\"next-call\"]"));
        let is_told = written.contains("\"Program\"") && if case.graph == "unknown" { has_unknown } else { !has_unknown || !case.is_accepted() };
        let (mark, other) = graph_items::mark(&graph_items::nodes(&written), &case.items);
        let is_as_marked = match case.graph.as_str() {
            "no" | "wrong" => written.contains("\"Program\"") && mark == case.graph,
            _ => is_told && mark == "yes",
        };
        if !analyzed.status.success() || !is_as_marked {
            wrong.push(format!("graph, which is {} in the case, and by its items {mark}: {other}\n{}", case.graph, shown(&analyzed)));
        }
        wrong.extend(refused_otherwise);
        (!wrong.is_empty()).then(|| format!("{}\n{}", case.title, wrong.join("\n")))
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(wrong.is_empty(), "{} of {} cases differ:\n{}", wrong.len(), cases.len(), wrong.join("\n\n"));
    fs::remove_dir_all(&work).unwrap();
}
