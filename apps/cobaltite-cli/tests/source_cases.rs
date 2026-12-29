//! COPY, REPLACE, conditional compilation and source formats: the programs of `design/cases/copy-replace.tsv`, each with the page it
//! rests on, run with `run`. All of it is done before run, compiled programs and Java part.
//!
//! `source_cases.json` has for each row its files (`a.cbl` is the program), what it shows, or for a program which has to be refused
//! what is told; both for a message which does not stop it. A row whose state is `wrong` is a known defect, `defect` in the table. It is run too: one which holds fails the
//! test, so who corrects the defect writes `holds` here and `ok` or `refused` there.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::Value;

mod parallel;

fn cases() -> Vec<Value> {
    let text = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/source_cases.json")).unwrap();
    serde_json::from_str(&text).unwrap()
}

fn text<'a>(case: &'a Value, name: &str) -> &'a str {
    case[name].as_str().unwrap_or_else(|| panic!("{case}: no {name}"))
}

/// The lines of a list, with `\n` between them.
fn lines(list: &Value) -> String {
    list.as_array().unwrap().iter().map(|l| l.as_str().unwrap()).collect::<Vec<_>>().join("\n")
}

/// The output without the spaces at the end of its lines and without empty lines at its end.
fn trimmed(output: &str) -> String {
    output.trim_end().lines().map(|l| l.trim_end_matches(' ')).collect::<Vec<_>>().join("\n")
}

#[test]
fn source_cases() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("source-cases-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    let faults: Vec<Option<String>> = parallel::each(&cases(), || (), |_, case| {
        let id = text(case, "id");
        let options: Vec<&str> = case["options"].as_array().unwrap().iter().map(|o| o.as_str().unwrap()).collect();
        let encoding = options.iter().position(|o| *o == "--encoding").map(|at| options[at + 1]);
        let folder = work.join(id);
        fs::create_dir_all(&folder).unwrap();
        for (name, contents) in case["files"].as_object().unwrap() {
            fs::create_dir_all(folder.join(name).parent().unwrap()).unwrap();
            fs::write(folder.join(name), cobaltite_core::util::encode_with(&lines(contents), encoding).unwrap()).unwrap();
        }
        let mut run = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        run.args(["run", "a.cbl", "--dialect", "MF", "--preprocess", "-I", "."]).args(&options).current_dir(&folder).stdin(Stdio::null());
        if options.contains(&"--sql") {
            if !folder.join("in.toml").exists() {
                fs::write(folder.join("in.toml"), "format = 1\nname = \"x\"\n").unwrap();
            }
            run.args(["--input", "in.toml"]);
        }
        let o = run.output().unwrap();
        let out = cobaltite_core::util::decode_bytes_with(&o.stdout, encoding);
        let told = String::from_utf8_lossy(&o.stderr);
        let holds = if case["shows"].is_array() {
            // What is told, too, where the row is about a message.
            o.status.code() == Some(0) && trimmed(&out) == trimmed(&lines(&case["shows"])) && case["told"].as_str().is_none_or(|t| told.contains(t))
        } else {
            o.status.code().is_some_and(|c| c != 0) && out.is_empty() && told.contains(text(case, "told"))
        };
        match text(case, "state") {
            "holds" if !holds => Some(format!("{id} ({}): {:?}\n{out}{told}", text(case, "page"), o.status.code())),
            "wrong" if holds => Some(format!("{id}: the defect is gone: write `holds` here, and `ok` or `refused` in the table")),
            "holds" | "wrong" => None,
            other => Some(format!("{id}: no state {other}")),
        }
    });
    let faults: Vec<String> = faults.into_iter().flatten().collect();
    assert!(faults.is_empty(), "{} rows:\n{}", faults.len(), faults.join("\n\n"));
    let _ = fs::remove_dir_all(&work);
}

/// The programs and the table are of the same rows: each program has its row, and each row which a page settles its program. The
/// rows about `check` alone, with `n/a` for run, have none.
#[test]
fn every_row_has_its_program() {
    let table = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../design/cases/copy-replace.tsv")).unwrap();
    let rows = table.lines().skip(1).map(|l| l.split('\t').collect::<Vec<_>>());
    let rows: BTreeSet<(String, bool)> = rows.filter(|r| r[8] != "unsettled" && r[4] != "n/a").map(|r| (r[0].to_string(), r[8] == "defect")).collect();
    let programs: Vec<(String, bool)> = cases().iter().map(|c| (text(c, "id").to_string(), text(c, "state") == "wrong")).collect();
    assert_eq!(programs.len(), rows.len());
    assert_eq!(programs.into_iter().collect::<BTreeSet<_>>(), rows);
}
