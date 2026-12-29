//! CALL, parameters, return values, state, ENTRY, EXTERNAL, scope and recursion of Micro Focus: the rows of `design/cases/calls.tsv`
//! which are right, each a program in `call_cases.txt` with the page it rests on. `run`, the compiled program and Java have to
//! show the same, end with the same status of the process, and tell the same where the run stops.
//!
//! A case starts with `=== <id> <what it is> (<page>)`; `calls-012` is the row CALLS-012 of the table. The line after it has the status (`stops`: any but that of a program which ended
//! well; with `windows` behind it that of Windows, which takes all of the number, where the others keep its low 8 bits), the dialect, and for compiled programs and Java `yes`, `no` (refused there, not yet, with the words of `--- not yet`: `not_yet/mod.rs`) or `wrong` (a known defect,
//! `defect` in the table: not run here; who corrects it writes `yes`).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

mod native;
mod not_yet;
mod parallel;
mod selection;

use not_yet::NotYet;

const RULES: &str = "format = 1\nname = 'unix-mf'\nextends = ['MF']\nplatform = 'unix'\n";

struct Case {
    title: String,
    status: Option<i32>,
    dialect: String,
    compiled: String,
    java: String,
    source: String,
    out: String,
    told: Option<String>,
}

fn cases() -> Vec<Case> {
    let text = not_yet::cases_of("call_cases.txt");
    let mut all = Vec::new();
    for case in text.split("=== ").skip(1) {
        let (title, rest) = case.split_once('\n').unwrap();
        let (facts, rest) = rest.split_once('\n').unwrap();
        let facts: Vec<&str> = facts.strip_prefix("--- ").unwrap().split(' ').collect();
        let fact = |name: &str| facts[facts.iter().position(|f| *f == name).unwrap_or_else(|| panic!("{title}: no {name}")) + 1].to_string();
        let (source, rest) = rest.split_once("--- out\n").unwrap();
        let (out, told) = rest.split_once("--- told\n").map_or((rest, None), |(out, told)| (out, Some(told.trim_end().to_string())));
        all.push(Case {
            title: title.to_string(),
            status: match facts.iter().position(|f| *f == "windows").filter(|_| cfg!(windows)) {
                Some(at) => Some(facts[at + 1].parse().unwrap()),
                None => fact("status").parse().ok(),
            },
            dialect: fact("dialect"),
            compiled: fact("compiled"),
            java: fact("java"),
            source: source.to_string(),
            out: out.trim_end_matches('\n').to_string(),
            told,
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

#[test]
fn call_cases() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("call-cases-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    let runtime = work.join("runtime");
    fs::create_dir_all(&runtime).unwrap();
    let rules = work.join("unix-mf.toml");
    fs::write(&rules, RULES).unwrap();
    let cases = cases();
    assert!(cases.len() > 150, "{} cases", cases.len());
    let cobaltite = |command: &str, case: &Case, folder: &Path| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        c.arg(command).args(["--format", "FREE", "--dialect"]).arg(&case.dialect);
        if case.dialect == "MF" {
            c.arg("--rules").arg(&rules);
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
    let not_yet = NotYet::of(&["call_cases.txt"]);
    let options = native::options();
    if let Err(why) = options {
        eprintln!("Skipped: compiled programs: {why}.");
    }

    let cases = selection::selected(cases, |c| c.title.split(' ').next().unwrap());
    let wrong: Vec<String> = parallel::each(&cases, || (), |_, case| {
        let mut wrong = Vec::new();
        // A refusal which is what the case has is `yes`.
        let holds = |way: &str, o: &Output| fits(case, o).then(|| format!("{way}, which is no in the case, holds"));
        let here = work.join(case.title.split(' ').next().unwrap());
        let [run, compiled, java] = ["r", "c", "j"].map(|f| here.join(f));
        [&run, &compiled, &java].iter().for_each(|f| fs::create_dir_all(f).unwrap());
        fs::write(here.join("m.cbl"), &case.source).unwrap();
        let ran = cobaltite("run", case, &run).output().unwrap();
        if !fits(case, &ran) {
            wrong.push(format!("run: {}", shown(&ran)));
        }
        if let (Ok(options), true) = (options, case.compiled != "wrong") {
            let made = cobaltite("compile", case, &compiled).args(options).args(["-o", "program"]).output().unwrap();
            // What run refuses before anything is executed, compile refuses too.
            let ran = if made.status.success() { Command::new(compiled.join("program")).current_dir(&compiled).stdin(Stdio::null()).output().unwrap() } else { made };
            if case.compiled == "no" {
                wrong.extend(not_yet.differs(case.title.split(' ').next().unwrap(), "compiled", &ran).or_else(|| holds("compiled", &ran)));
            } else if !fits(case, &ran) {
                wrong.push(format!("compiled: {}", shown(&ran)));
            }
        }
        if case.java != "wrong" {
            let made = cobaltite("java", case, &java).args(["-o", "."]).output().unwrap();
            if case.java == "no" {
                wrong.extend(not_yet.differs(case.title.split(' ').next().unwrap(), "java", &made).or_else(|| holds("java", &made)));
            } else if !made.status.success() {
                // What run refuses before anything is executed, java refuses too.
                if !fits(case, &made) {
                    wrong.push(format!("java: {}", shown(&made)));
                }
            } else {
                let files: Vec<String> = fs::read_dir(&java).unwrap().flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|n| n.ends_with(".java") && !folder.join(n).with_extension("class").exists()).collect();
                let made = javac(&java, Some(&folder), &files);
                let ran = if made.status.success() {
                    let classes = std::env::join_paths([java.as_path(), folder.as_path()]).unwrap();
                    Command::new("java").args(["-XX:TieredStopAtLevel=1", "-XX:+UseSerialGC", "-XX:-UsePerfData", "-cp"]).arg(classes).arg("M").current_dir(&java).stdin(Stdio::null()).output().unwrap()
                } else {
                    made
                };
                if !fits(case, &ran) {
                    wrong.push(format!("java: {}", shown(&ran)));
                }
            }
        }
        (!wrong.is_empty()).then(|| format!("{}\n{}", case.title, wrong.join("\n")))
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(wrong.is_empty(), "{} of {} cases differ:\n{}", wrong.len(), cases.len(), wrong.join("\n\n"));
    fs::remove_dir_all(&work).unwrap();
}

/// The programs of docs/using/move.md are the cases CALLS-605, CALLS-617 and CALLS-615, which `call_cases` runs in the three ways, in each
/// language, and the page has what they show (measured with cobc 3.2).
#[test]
fn the_guide_on_move_measured() {
    let cases = cases();
    let case = |id: &str| cases.iter().find(|c| c.title.starts_with(&format!("{id} "))).unwrap();
    for page in [include_str!("../../../docs/using/move.md"), include_str!("../../../docs/zh/using/move.md"), include_str!("../../../docs/ja/using/move.md")] {
        let page = page.replace("\r\n", "\n");
        let programs: Vec<&str> = page.split("```cobol\n").skip(1).map(|b| b.split("```").next().unwrap()).collect();
        let expected = [case("calls-605"), case("calls-617"), case("calls-615")];
        assert_eq!(programs, expected.map(|c| c.source.as_str()));
        assert!(expected.iter().flat_map(|c| c.out.lines()).all(|line| page.contains(&format!("`{line}`"))));
    }
}
