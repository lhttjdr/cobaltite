//! The case table of the statements of Pro*COBOL, `design/cases/procobol-statements.tsv`, as far as no database is needed:
//! each row has its program and what it expects, and the programs which the manual has refused are refused by `run`,
//! `compile`, `java` and `check`. The others run at a database: `statements_of_pro_cobol` in `tests/oracle.rs`.

mod native;
mod parallel;
mod selection;
mod statements;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use statements::{cases, file, options, Case, PROGRAMS};

fn cobaltite(command: &str, case: &Case, more: &[&str]) -> Output {
    let mut own = options(&case.id);
    // `flow` and `uses` execute nothing and have no levels of points.
    if ["flow", "uses"].contains(&command) {
        while let Some(at) = own.iter().position(|o| o == "--unspecified") {
            own.drain(at..at + 2);
        }
    }
    Command::new(env!("CARGO_BIN_EXE_cobaltite"))
        .arg(command)
        .args(["--dialect", "ibm", "--sql", "oracle"])
        .args(own)
        .args(more)
        .arg(Path::new(PROGRAMS).join(format!("{}.cbl", case.id)))
        .env_remove("ORACLE_HOME")
        .output()
        .unwrap()
}

fn shown(o: &Output) -> String {
    format!("exit {:?}\n{}{}", o.status.code(), String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr)).chars().take(3000).collect()
}

/// Every row has its program and either an output or a refusal, every program its row; two rows with the same program
/// and options expect the same.
#[test]
fn every_row_has_its_program_and_expectation() {
    let cases = cases();
    let mut wrong = Vec::new();
    let mut ids = BTreeSet::new();
    let mut same: BTreeMap<(String, Vec<String>), String> = BTreeMap::new();
    for c in &cases {
        if !ids.insert(c.id.clone()) {
            wrong.push(format!("{} is there twice", c.id));
        }
        let Some(program) = file(&c.id, "cbl") else {
            wrong.push(format!("{} has no program", c.id));
            continue;
        };
        if !program.contains(&format!("PROGRAM-ID. {}.", c.id)) {
            wrong.push(format!("the program of {} does not name it", c.id));
        }
        for (what, text) in [("situation", &c.situation), ("expected result", &c.expected), ("source", &c.source)] {
            if text.trim().is_empty() {
                wrong.push(format!("{} has no {what}", c.id));
            }
        }
        let expects = match (file(&c.id, "out"), file(&c.id, "why")) {
            (Some(out), None) => out,
            (None, Some(why)) => format!("refused: {why}"),
            _ => {
                wrong.push(format!("{} needs either .out or .why", c.id));
                continue;
            }
        };
        let (_, test) = c.test.trim_end_matches(" (ignored)").split_once("::").unwrap_or_default();
        let of = if file(&c.id, "why").is_some() { "programs_which_are_refused" } else { "statements_of_pro_cobol" };
        if test != of {
            wrong.push(format!("{} is tested by {of}, not by {test}", c.id));
        }
        if !["ok", "defect", "refused", "unsettled"].contains(&c.state.as_str()) {
            wrong.push(format!("{} has the state {}", c.id, c.state));
        }
        if !c.ways.iter().all(|w| *w) && file(&c.id, "err").is_none() {
            wrong.push(format!("{} is refused in one of the ways and needs .err, a text of the message", c.id));
        }
        if file(&c.id, "quiet").is_some_and(|q| file(&c.id, "err").is_none() || q.split_whitespace().any(|w| !["run", "compiled", "java"].contains(&w))) {
            wrong.push(format!("{}.quiet has the ways, of run, compiled and java, which do not give the warning of .err", c.id));
        }
        if file(&format!("{}-after", c.id), "cbl").is_some() != file(&format!("{}-after", c.id), "out").is_some() {
            wrong.push(format!("{}-after needs .cbl and .out", c.id));
        }
        // Without the names which only tell the rows apart.
        let text = program.replace(&c.id, "").replace(&c.id.replace("PST", "CBL_PS"), "").replace(&c.id.replace("PST", "PS"), "");
        let text: String = text.lines().filter(|l| l.as_bytes().get(6) != Some(&b'*')).collect::<Vec<_>>().join("\n");
        if let Some(other) = same.insert((text, options(&c.id)), expects.clone()) {
            if other != expects {
                wrong.push(format!("{} expects something else than the same program before it", c.id));
            }
        }
    }
    if std::env::var_os("COBALTITE_STATEMENTS").is_none() {
        for e in std::fs::read_dir(PROGRAMS).unwrap().flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            let id = name.split(['.', '-']).next().unwrap();
            if !ids.contains(id) {
                wrong.push(format!("{name} belongs to no row"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// What the manual has refused is refused before anything runs, by `run`, `compile`, `java` and `check`, with the text of
/// `<id>.why`; where the state is `defect`, one of them does not.
#[test]
fn programs_which_are_refused() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("statements-{}", std::process::id()));
    std::fs::create_dir_all(&work).unwrap();
    let native = native::options();
    let cases: Vec<Case> = selection::selected(cases().into_iter().filter(|c| file(&c.id, "why").is_some()).collect(), |c| &c.id);
    let wrong = parallel::each(&cases, || (), |(), c| {
        let why = file(&c.id, "why").unwrap();
        let out = work.join(&c.id);
        let mut all = vec![("run", cobaltite("run", c, &[])), ("java", cobaltite("java", c, &["-o", &out.display().to_string()])), ("check", cobaltite("check", c, &["--json", "--for", "run,compile,java"]))];
        if let Ok(native) = native {
            let output = out.with_extension("exe").display().to_string();
            let mut more: Vec<&str> = native.iter().map(String::as_str).collect();
            more.extend(["-o", &output]);
            all.push(("compile", cobaltite("compile", c, &more)));
        }
        let failed: Vec<String> = all.iter().filter(|(_, o)| o.status.success() || !shown(o).contains(why.trim())).map(|(how, o)| format!("{} is not refused by {how} with \"{}\":\n{}", c.id, why.trim(), shown(o))).collect();
        match c.state.as_str() {
            "defect" if failed.is_empty() => Some(format!("{} is a defect no more: set its state to refused", c.id)),
            "defect" => None,
            _ if failed.is_empty() => None,
            _ => Some(failed.join("\n")),
        }
    });
    let wrong: Vec<String> = wrong.into_iter().flatten().collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
    std::fs::remove_dir_all(&work).unwrap();
}

/// `check --for`, `flow` and `uses` take the programs which run.
#[test]
fn check_flow_and_uses_take_the_programs_which_run() {
    let cases: Vec<Case> = selection::selected(cases().into_iter().filter(|c| file(&c.id, "why").is_none()).collect(), |c| &c.id);
    let wrong = parallel::each(&cases, || (), |(), c| {
        // `check --for` tells a refusal which `run`, `compile` or `java` gives before anything is executed.
        let failed: Vec<String> = [("check", &["--json", "--for", "run,compile,java"][..]), ("flow", &[]), ("uses", &[])].iter().map(|(how, more)| (how, cobaltite(how, c, more))).filter(|(_, o)| !o.status.success()).map(|(how, o)| format!("{} {how}:\n{}", c.id, shown(&o))).collect();
        // A program which is refused as not yet is a defect whose check tells it as well.
        if failed.is_empty() || c.state == "defect" { None } else { Some(failed.join("\n")) }
    });
    let wrong: Vec<String> = wrong.into_iter().flatten().collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}
