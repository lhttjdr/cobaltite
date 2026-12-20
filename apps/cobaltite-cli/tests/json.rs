//! `--json`: the machine-readable output of check (docs/json.md). The positions and the
//! exit codes are what other tools rely on.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{json, Value};

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str, files: &[(&str, &str)]) -> Folder {
        let f = Folder(std::env::temp_dir().join(format!("cobaltite-json-{name}-{}", std::process::id())));
        let _ = std::fs::remove_dir_all(&f.0);
        for (name, text) in files {
            let file = f.0.join(name);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, text).unwrap();
        }
        f
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The document on standard output, what is on standard error, and the exit code.
fn run(folder: &Path, args: &[&str]) -> (Value, String, Option<i32>) {
    let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).current_dir(folder).args(args).output().unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    let document = serde_json::from_str(&text).unwrap_or_else(|e| panic!("{e}: {text}"));
    (document, String::from_utf8(out.stderr).unwrap(), out.status.code())
}

const MAIN: &str = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  A PIC X.
       PROCEDURE DIVISION.
           COPY OUTER.
           STOP RUN.
";

/// OUTER copies INNER in its second line.
const OUTER: &str = "           MOVE 'A' TO A
             COPY INNER.
";

const INNER: &str = "           MOVE A TO UNDEFINED-ONE.
";

/// A problem in a copybook which another copybook copies: the place in the copybook, and the
/// COPY statements it came through, the one in the program first.
#[test]
fn a_problem_in_a_nested_copybook() {
    let f = Folder::new("nested", &[("src/MAIN.cbl", MAIN), ("src/OUTER.cpy", OUTER), ("src/INNER.cpy", INNER)]);
    let (document, errors, code) = run(&f.0, &["check", "--json", "--preprocess", "-I", "src", "src/MAIN.cbl"]);
    assert_eq!((errors.as_str(), code), ("", Some(1)), "{document}");
    assert_eq!(document["version"], 1);
    assert_eq!(document["command"], "check");
    assert_eq!(document["files"], json!(["src/MAIN.cbl"]));
    assert_eq!(document["exit"], 1);
    let found: Vec<&Value> = document["diagnostics"].as_array().unwrap().iter().filter(|d| d["text"].as_str().unwrap().contains("UNDEFINED-ONE")).collect();
    assert_eq!(found.len(), 1, "{document}");
    let d = found[0];
    assert_eq!((&d["severity"], &d["kind"], &d["id"]), (&json!("error"), &json!("problem"), &Value::Null), "{d}");
    let copy = json!([
        { "file": "src/MAIN.cbl", "line": 7, "column": 12 },
        { "file": "src/OUTER.cpy", "line": 2, "column": 14 },
    ]);
    assert_eq!(d["position"], json!({ "file": "src/INNER.cpy", "line": 1, "column": 22, "end_line": 1, "end_column": 34, "copy": copy }), "{d}");
    assert_eq!(document["summary"]["errors"], document["diagnostics"].as_array().unwrap().iter().filter(|d| d["severity"] == "error").count());
}

/// Nothing found: no diagnostics, exit 0. With --project the files are relative to the project.
#[test]
fn nothing_found() {
    let program = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. FINE.\n       PROCEDURE DIVISION.\n           STOP RUN.\n";
    let f = Folder::new("fine", &[("src/FINE.cbl", program)]);
    let (document, errors, code) = run(&f.0, &["check", "--json", "src/FINE.cbl"]);
    assert_eq!((errors.as_str(), code), ("", Some(0)), "{document}");
    assert_eq!(document["diagnostics"], json!([]));
    assert_eq!(document["summary"], json!({ "errors": 0, "warnings": 0, "infos": 0 }));
    assert_eq!(document["exit"], 0);
}

/// Text which cannot be parsed: an error of the syntax at the text, and one for the file.
#[test]
fn text_which_cannot_be_parsed() {
    let program = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID BAD\n       XYZ.\n";
    let f = Folder::new("bad", &[("BAD.cbl", program)]);
    let (document, errors, code) = run(&f.0, &["check", "--json", "BAD.cbl"]);
    assert_eq!((errors.as_str(), code), ("", Some(1)), "{document}");
    let all = document["diagnostics"].as_array().unwrap();
    assert!(all.iter().all(|d| d["kind"] == "syntax" && d["position"]["file"] == "BAD.cbl"), "{document}");
    assert!(all.iter().any(|d| d["severity"] == "error" && d["position"]["line"] == 3 && d["text"].as_str().unwrap().contains("starts at 3:11")), "{document}");
    let last = all.last().unwrap();
    assert_eq!((&last["text"], &last["position"]), (&json!("Could not parse BAD.cbl"), &json!({ "file": "BAD.cbl", "copy": [] })), "{document}");
}

/// The exit codes which do not come with a document: 2 for the command line.
#[test]
fn only_for_check() {
    let f = Folder::new("usage", &[("X.cbl", "")]);
    let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).current_dir(&f.0).args(["parse", "--json", "X.cbl"]).output().unwrap();
    assert_eq!((out.status.code(), out.stdout.is_empty()), (Some(2), true));
    assert!(String::from_utf8_lossy(&out.stderr).starts_with("--json is only for check."));
}

/// A file which cannot be read: 3, without a document.
#[test]
fn a_file_which_is_not_there() {
    let f = Folder::new("missing", &[("X.cbl", "")]);
    let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).current_dir(&f.0).args(["check", "--json", "NOT-THERE.cbl"]).output().unwrap();
    assert_eq!((out.status.code(), out.stdout.is_empty()), (Some(3), true));
}

/// A remark is an info with the ID of its lint rule (docs/lint.md), and does not fail.
#[test]
fn a_remark_has_its_rule() {
    let program = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       PROCEDURE DIVISION.\n           STOP RUN.\n       P1.\n           DISPLAY 'X'.\n";
    let f = Folder::new("remark", &[("T.cbl", program)]);
    let (document, errors, code) = run(&f.0, &["check", "--json", "T.cbl"]);
    assert_eq!((errors.as_str(), code), ("", Some(0)), "{document}");
    let d = &document["diagnostics"][0];
    assert_eq!((&d["severity"], &d["kind"], &d["id"]), (&json!("info"), &json!("remark"), &json!("lint.flow.never-executed")), "{document}");
    assert_eq!((&d["position"]["line"], &d["position"]["column"]), (&json!(5), &json!(8)), "{d}");
    assert_eq!(document["summary"], json!({ "errors": 0, "warnings": 0, "infos": 1 }));
    // The same with --project, the file relative to the project.
    std::fs::write(f.0.join("cobaltite.toml"), "[source]\nformat = \"fixed\"\n").unwrap();
    let (same, errors, code) = run(&f.0, &["check", "--json", "--project", ".", "T.cbl"]);
    assert_eq!((errors.as_str(), code), ("", Some(0)), "{same}");
    assert_eq!((&same["files"], &same["diagnostics"]), (&json!(["T.cbl"]), &document["diagnostics"]), "{same}");
}
