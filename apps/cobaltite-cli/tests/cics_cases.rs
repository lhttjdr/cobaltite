//! Browses, READ and the names in the EIB of `EXEC CICS`: the rows of `design/cases/cics-dli.tsv` (design/cics-files-queues.md). Their
//! programs are in `cics_cases.txt`, in the form of `library/mod.rs`. The pages are those of the CICS TS 5.3 Application Programming
//! Reference (SC34-7402-00) and Guide (SC34-7401-00), and of the CICS/MVS 2.1.2 Application Programmer's Reference (SC33-0512-1, 1991).

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::{Command, Output, Stdio};

mod library;
mod native;
mod parallel;
mod selection;

use library::{cases, cobaltite, folder, run_and_compiled, shown, work, Case, Java};

const FILES: &[&str] = &["cics_cases.txt"];
const TEST: &str = "apps/cobaltite-cli/tests/cics_cases.rs::cics_cases";

/// The word which names a case: `cdl-130-rba`.
fn id(case: &Case) -> &str {
    case.title.split(' ').next().unwrap()
}

/// Each program with `run` and compiled: what it displays, how it ends and the words of a refusal. Java does not translate EXEC CICS.
#[test]
fn cics_cases() {
    let work = work("cics-cases");
    let options = native::options();
    if let Err(why) = options {
        eprintln!("Skipped: compiled programs: {why}.");
    }
    let cases = selection::selected(cases(FILES), id);
    let wrong: Vec<String> = parallel::each(&cases, || (), |_, case| {
        let mut wrong = run_and_compiled(&work, case, options);
        let java = cobaltite("java", case, &folder(&work, case)).args(["-o", "java"]).output().unwrap();
        if java.status.success() || !shown(&java).contains(case.told_by_java.as_ref().unwrap().as_str()) {
            wrong = Some(format!("{}\njava: {}", wrong.unwrap_or_else(|| case.title.clone()), shown(&java)));
        }
        wrong
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(wrong.is_empty(), "{} of {} cases differ:\n{}", wrong.len(), cases.len(), wrong.join("\n\n"));
    fs::remove_dir_all(&work).unwrap();
}

/// The table and the programs have the same rows, with the same pages. A row is `refused` if one of its programs is, and `unsettled` only
/// where no page decides a result which is as it was.
#[test]
fn rows_and_programs() {
    let selection = selection::Selection::given();
    let table = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../design/cases/cics-dli.tsv")).unwrap().replace("\r\n", "\n");
    let mut programs: BTreeMap<String, Vec<Case>> = BTreeMap::new();
    for case in cases(FILES) {
        assert!(case.compiled && case.java == Java::Refused && (case.ends_well || case.told.is_some()), "{}", case.title);
        programs.entry(id(&case)[..7].to_uppercase()).or_default().push(case);
    }
    let mut ids: Vec<&str> = programs.values().flatten().map(id).collect();
    let all = ids.len();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), all, "an id twice");
    for line in table.lines().skip(1) {
        let row: Vec<&str> = line.split('\t').collect();
        let Some(of) = programs.remove(row[0]) else {
            assert!(row[7] != TEST && row[8] == "defect", "{} has no program", row[0]);
            continue;
        };
        if !selection.has(row[0]) {
            continue;
        }
        assert_eq!(row[4..8], ["yes", "yes", "no", TEST], "{}", row[0]);
        let is_refused = of.iter().any(|c| c.told.as_ref().is_some_and(|t| t.starts_with("not supported")));
        assert!(row[8] == if is_refused { "refused" } else { "ok" } || row[8] == "unsettled" && !is_refused, "{}: {}", row[0], row[8]);
        assert!(of.iter().all(|c| c.title.ends_with(&format!("({})", row[3]))), "{}: other pages", row[0]);
    }
    assert!(programs.is_empty(), "programs without a row: {:?}", programs.keys());
}

/// The points of browses are refused with each level, as no level accepts them (docs/unspecified-behaviour.md): UCI053 (SC34-7402-00,
/// pp. 459-460 and SC34-7401-00, pp. 595-597), UCI054 (SC34-7402-00, pp. 459, 694) and both places of UCI056 (p. 457; p. 534).
#[test]
fn points_are_refused_at_each_level() {
    let work = work("cics-levels");
    let all = cases(FILES);
    for (name, point) in [("cdl-117", "UCI053"), ("cdl-121-startbr", "UCI054"), ("cdl-121-readnext", "UCI054"), ("cdl-158-readnext", "UCI056"), ("cdl-172-endbr", "UCI056")] {
        let case = all.iter().find(|c| id(c) == name).unwrap();
        let here = folder(&work, case);
        for level in ["refuse", "measured", "unguaranteed"] {
            let out = cobaltite("run", case, &here).args(["--unspecified", &format!("{point}={level}"), "--input", "in.toml"]).output().unwrap();
            let text = shown(&out);
            let is_named = text.contains(&format!("({point} unspecified.cics.")) && text.contains("no level accepts it");
            assert!(!library::differs(case, case.told.as_ref(), &out) && is_named, "{name} {level}: {text}");
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// The examples of docs/execution/cics.md, "Browses which stop or give something else than before", the same in the three languages: the
/// description, the start of the program, and for each stop the statements which stop, the message, and what to write instead.
#[test]
fn examples_of_the_guide() {
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
    let blocks = |page: &str| -> Vec<String> {
        let text = fs::read_to_string(docs.join(page)).unwrap().replace('\r', "");
        let section = text.split("<a id=\"browses-which-changed\"></a>").nth(1).unwrap().split("\n#### ").nth(1).unwrap();
        section.split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1.to_string()).collect()
    };
    let all = blocks("execution/cics.md");
    assert_eq!(all, blocks("zh/execution/cics.md"));
    assert_eq!(all, blocks("ja/execution/cics.md"));
    let (input, start) = (&all[0], &all[1]);
    assert_eq!(all[2..].len(), 7 * 3, "statements, message and statements for each stop");
    let work = work("cics-guide");
    fs::write(work.join("in.toml"), input).unwrap();
    let of = |command: &str, name: &str| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        c.args([command, "--dialect", "IBM"]).arg(name).current_dir(&work).stdin(Stdio::null()).env_remove("COBALTITE_INPUT");
        c
    };
    // How it goes with `run` and compiled.
    let runs = |name: &str, statements: &str| -> Vec<Output> {
        let file = format!("{name}.cbl");
        fs::write(work.join(&file), format!("{start}{statements}           GOBACK.\n")).unwrap();
        let mut out = vec![of("run", &file).args(["--input", "in.toml"]).output().unwrap()];
        if let Ok(options) = native::options() {
            let made = of("compile", &file).args(options).args(["-o", name]).output().unwrap();
            assert!(made.status.success(), "{name}: {}", shown(&made));
            out.push(Command::new(work.join(name)).current_dir(&work).stdin(Stdio::null()).env("COBALTITE_INPUT", work.join("in.toml")).output().unwrap());
        }
        out
    };
    for (n, stop) in all[2..].chunks(3).enumerate() {
        let [stops, message, instead] = stop else { unreachable!() };
        for out in runs(&format!("stops{n}"), stops) {
            assert!(!out.status.success() && shown(&out).contains(message.trim_end()), "{n}: {}", shown(&out));
        }
        // The program goes to its end, and gets the record which the text names.
        let record = instead.lines().find_map(|l| l.split("*> ").nth(1)).unwrap_or_else(|| panic!("{n}: no record"));
        for out in runs(&format!("instead{n}"), &format!("{instead}           DISPLAY REC\n")) {
            assert!(out.status.success(), "{n}: {}", shown(&out));
            assert_eq!(String::from_utf8_lossy(&out.stdout).trim_end(), record, "{n}: {}", shown(&out));
        }
    }
    fs::remove_dir_all(&work).unwrap();
}
