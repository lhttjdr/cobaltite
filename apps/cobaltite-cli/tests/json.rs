//! `--json`: the machine-readable output of check and run (docs/using/json.md). The positions and the
//! exit codes are what other tools rely on.

mod native;

use std::path::{Path, PathBuf};
use std::process::Command;

use cobaltite_semantics::ids;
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
    document_of(Command::new(env!("CARGO_BIN_EXE_cobaltite")).current_dir(folder).args(args))
}

fn document_of(command: &mut Command) -> (Value, String, Option<i32>) {
    let out = command.env_remove("ORACLE_HOME").output().unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    let document: Value = serde_json::from_str(&text).unwrap_or_else(|e| panic!("{e}: {text}"));
    // Every diagnostic has one of the IDs (docs/using/json.md, "IDs").
    for d in document["diagnostics"].as_array().unwrap() {
        let id = d["id"].as_str().unwrap_or_default();
        assert!(ids::ALL.iter().any(|(i, _)| *i == id) || cobaltite_semantics::remarks::ALL.contains(&id) || cobaltite_lint::rule(id).is_some(), "{d}");
    }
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
    assert_eq!((&d["severity"], &d["kind"], &d["id"]), (&json!("error"), &json!("problem"), &json!("check.names.undefined")), "{d}");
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
    assert!(all.iter().any(|d| d["id"] == "check.syntax.error"), "{document}");
    assert_eq!(all.last().unwrap()["id"], "check.syntax.unparsable");
    assert!(all.iter().any(|d| d["severity"] == "error" && d["position"]["line"] == 3 && d["text"].as_str().unwrap().contains("starts at 3:11")), "{document}");
    let last = all.last().unwrap();
    assert_eq!((&last["text"], &last["position"]), (&json!("Could not parse BAD.cbl"), &json!({ "file": "BAD.cbl", "copy": [] })), "{document}");
}

/// The exit codes which do not come with a document: 2 for the command line.
#[test]
fn only_for_check_and_run() {
    let f = Folder::new("usage", &[("X.cbl", "")]);
    let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).env_remove("ORACLE_HOME").current_dir(&f.0).args(["parse", "--json", "X.cbl"]).output().unwrap();
    assert_eq!((out.status.code(), out.stdout.is_empty()), (Some(2), true));
    assert!(String::from_utf8_lossy(&out.stderr).starts_with("--json is only for check, lint, run, test and rules."));
}

/// A file which cannot be read: 3, without a document.
#[test]
fn a_file_which_is_not_there() {
    let f = Folder::new("missing", &[("X.cbl", "")]);
    let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).env_remove("ORACLE_HOME").current_dir(&f.0).args(["check", "--json", "NOT-THERE.cbl"]).output().unwrap();
    assert_eq!((out.status.code(), out.stdout.is_empty()), (Some(3), true));
}

/// A remark is an info with the ID of its lint rule (docs/using/lint.md), and does not fail.
#[test]
fn a_remark_has_its_rule() {
    let program = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       PROCEDURE DIVISION.\n           STOP RUN.\n       P1.\n           DISPLAY 'X'.\n";
    let f = Folder::new("remark", &[("T.cbl", program)]);
    let (document, errors, code) = run(&f.0, &["check", "--json", "T.cbl"]);
    assert_eq!((errors.as_str(), code), ("", Some(0)), "{document}");
    let d = &document["diagnostics"][0];
    assert_eq!((&d["severity"], &d["kind"], &d["id"]), (&json!("info"), &json!("remark"), &json!("FLW001")), "{document}");
    assert_eq!((&d["name"], &d["group"], &d["source"]), (&json!("lint.flow.never-executed"), &json!("flow"), &json!("check")), "{d}");
    assert_eq!((&d["position"]["line"], &d["position"]["column"]), (&json!(5), &json!(8)), "{d}");
    assert_eq!(document["summary"], json!({ "errors": 0, "warnings": 0, "infos": 1 }));
    // The same with --project, the file relative to the project.
    std::fs::write(f.0.join("cobaltite.toml"), "[source]\nformat = \"fixed\"\n").unwrap();
    let (same, errors, code) = run(&f.0, &["check", "--json", "--project", ".", "T.cbl"]);
    assert_eq!((errors.as_str(), code), ("", Some(0)), "{same}");
    assert_eq!((&same["files"], &same["diagnostics"]), (&json!(["T.cbl"]), &document["diagnostics"]), "{same}");
}

/// A program which ends: what it displayed, upon SYSERR as well, and its return code, which is the
/// exit code.
#[test]
fn run_a_program_which_ends() {
    let program = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. HELLO.
       PROCEDURE DIVISION.
           DISPLAY \"HELLO\".
           DISPLAY \"OOPS\" UPON SYSERR.
           MOVE 4 TO RETURN-CODE.
           STOP RUN.
";
    let f = Folder::new("hello", &[("HELLO.cbl", program)]);
    let (document, errors, code) = run(&f.0, &["run", "--json", "HELLO.cbl"]);
    assert_eq!((errors.as_str(), code), ("", Some(4)), "{document}");
    let expected = json!({
        "version": 1, "command": "run", "files": ["HELLO.cbl"], "diagnostics": [],
        "end": "returned", "return_code": 4, "failure": null, "unspecified": [], "sql": null, "output": "HELLO\n", "errors": "OOPS\n", "exit": 4,
    });
    assert_eq!(document, expected);
}

/// A return code which has more than 8 bits, or a sign: Windows takes all of it, the others its low 8 bits. The process and `exit`
/// have the same, with and without --json, as the table of docs/using/status.md tells (HRLHLHPDFC06).
#[test]
fn run_ends_with_what_the_system_keeps_of_the_return_code_hrlhlhpdfc06() {
    let guides = [include_str!("../../../docs/using/status.md"), include_str!("../../../docs/zh/using/status.md"), include_str!("../../../docs/ja/using/status.md")];
    for (number, low, whole) in [("300", 44, 300), ("256", 0, 256), ("-1", 255, -1)] {
        let statement = format!("MOVE {number} TO RETURN-CODE");
        guides.iter().for_each(|g| assert!(g.contains(&format!("| `{statement}` | {low} | {whole} | {low} |")), "{statement}"));
        let program = format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. CODES.\n       PROCEDURE DIVISION.\n           {statement}.\n           STOP RUN.\n");
        let f = Folder::new(&format!("codes{number}"), &[("CODES.cbl", &program)]);
        let expected = if cfg!(windows) { whole } else { low };
        let (document, errors, code) = run(&f.0, &["run", "--json", "--dialect", "MF", "CODES.cbl"]);
        assert_eq!((errors.as_str(), code), ("", Some(expected)), "{document}");
        assert_eq!((&document["end"], &document["return_code"], &document["exit"]), (&json!("returned"), &json!(whole), &json!(expected)), "{document}");
        let text = Command::new(env!("CARGO_BIN_EXE_cobaltite")).env_remove("ORACLE_HOME").current_dir(&f.0).args(["run", "--dialect", "MF", "CODES.cbl"]).output().unwrap();
        assert_eq!(text.status.code(), Some(expected), "{}", String::from_utf8_lossy(&text.stderr));
    }
}

/// An error at run time, in a copybook: where it is, with the COPY statement it came through, what
/// it displayed before, and exit code 3, as without --json.
#[test]
fn run_a_program_which_fails() {
    let program = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. FAIL.
       PROCEDURE DIVISION.
           DISPLAY \"BEFORE\".
           COPY FAILING.
           STOP RUN.
";
    let f = Folder::new("fail", &[("FAIL.cbl", program), ("FAILING.cpy", "           CALL \"NOT-THERE\".\n")]);
    let (document, errors, code) = run(&f.0, &["run", "--json", "--preprocess", "FAIL.cbl"]);
    assert_eq!((errors.as_str(), code), ("", Some(3)), "{document}");
    assert_eq!((&document["end"], &document["return_code"], &document["output"], &document["exit"]), (&json!("error"), &Value::Null, &json!("BEFORE\n"), &json!(3)));
    let failure = json!({ "text": "there is no program \"NOT-THERE\"", "id": null, "position": { "file": "FAILING.cpy", "line": 1, "column": 12, "copy": [{ "file": "FAIL.cbl", "line": 5, "column": 12 }] } });
    assert_eq!(document["failure"], failure);
    let text = Command::new(env!("CARGO_BIN_EXE_cobaltite")).env_remove("ORACLE_HOME").current_dir(&f.0).args(["run", "--preprocess", "FAIL.cbl"]).output().unwrap();
    assert_eq!(text.status.code(), Some(3));
}

/// A source with mistakes: nothing is executed, the diagnostics are those of check, exit code 1.
#[test]
fn run_a_program_which_cannot_be_parsed() {
    let f = Folder::new("not-run", &[("BAD.cbl", "       IDENTIFICATION DIVISION.\n       PROGRAM-ID BAD\n       XYZ.\n")]);
    let (document, errors, code) = run(&f.0, &["run", "--json", "BAD.cbl"]);
    assert_eq!((errors.as_str(), code), ("", Some(1)), "{document}");
    assert_eq!((&document["end"], &document["exit"], &document["output"]), (&json!("not-run"), &json!(1), &json!("")));
    let (check, _, _) = run(&f.0, &["check", "--json", "BAD.cbl"]);
    assert_eq!(document["diagnostics"], check["diagnostics"]);
}

/// What is not UTF-8 is given in hex.
#[test]
fn run_a_program_which_displays_bytes() {
    let program = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. BYTES.\n       PROCEDURE DIVISION.\n           DISPLAY X\"41FF\".\n           STOP RUN.\n";
    let f = Folder::new("bytes", &[("BYTES.cbl", program)]);
    let (document, _, code) = run(&f.0, &["run", "--json", "BYTES.cbl"]);
    assert_eq!(code, Some(0));
    assert_eq!((&document["output"], &document["output_hex"]), (&Value::Null, &json!("41ff0a")));
}

#[cfg(unix)]
const UNIX: &str = "format = 1\nname = 'unix-mf'\nextends = ['MF']\nplatform = 'unix'\n";

/// What a command writes which the name of a file starts (BKFHFHNAMES013) is in the document, not before it: to the standard
/// output and the standard error, also where its exit code is refused at CLOSE (UFI020).
#[cfg(unix)]
#[test]
fn run_keeps_what_a_command_writes_bkfhfhnames013_ufi020() {
    let program = |command: &str| {
        format!(
            "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       ENVIRONMENT DIVISION.\n       INPUT-OUTPUT SECTION.\n       FILE-CONTROL.\n\
             \x20          SELECT F ASSIGN TO \"{command}\"\n           LINE SEQUENTIAL.\n       DATA DIVISION.\n       FILE SECTION.\n       FD F.\n\
             \x20      01 R PIC X(5).\n       PROCEDURE DIVISION.\n           DISPLAY 'BEFORE'\n           OPEN OUTPUT F\n\
             \x20          WRITE R FROM 'PIPED'\n           CLOSE F\n           DISPLAY 'AFTER'\n           STOP RUN.\n"
        )
    };
    for (command, end, code, output) in [(">cat; echo told >&2", "returned", 0, "BEFORE\nPIPED\nAFTER\n"), (">cat; echo told >&2; exit 3", "error", 3, "BEFORE\nPIPED\n")] {
        let f = Folder::new(&format!("pipe-{code}"), &[("P.cbl", &program(command)), ("unix.toml", UNIX)]);
        let (document, errors, exit) = run(&f.0, &["run", "--json", "--dialect", "mf", "--rules", "unix.toml", "P.cbl"]);
        assert_eq!((errors.as_str(), exit), ("", Some(code)), "{document}");
        assert_eq!((&document["end"], &document["output"], &document["errors"]), (&json!(end), &json!(output), &json!("told\n")), "{document}");
        assert_eq!(document["failure"]["text"].as_str().is_some_and(|t| t.contains("(UFI020 ")), code == 3, "{document}");
    }
}

/// A pipe which no CLOSE ended (HRLHLHPDFC06, HRLHLHPDF805): the end of the run and CANCEL refuse the exit code of its command
/// (UFI020), as an error without a position; what the command wrote is in the document. `test --json` has it as `error`.
#[cfg(unix)]
#[test]
fn a_pipe_left_open_is_in_the_document_ufi020_hrlhlhpdfc06_hrlhlhpdf805() {
    let program = |name: &str, procedure: &str| {
        format!(
            "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. {name}.\n       ENVIRONMENT DIVISION.\n       INPUT-OUTPUT SECTION.\n       FILE-CONTROL.\n\
             \x20          SELECT F ASSIGN TO \">cat; exit 3\"\n           LINE SEQUENTIAL.\n       DATA DIVISION.\n       FILE SECTION.\n       FD F.\n\
             \x20      01 R PIC X(5).\n       PROCEDURE DIVISION.\n{procedure}           GOBACK.\n       END PROGRAM {name}.\n"
        )
    };
    let write = "           OPEN OUTPUT F\n           WRITE R FROM 'PIPED'\n";
    let canceled = format!("{}{}", program("P", "           CALL 'Q'\n           CANCEL 'Q'\n           DISPLAY 'NOT HERE'\n"), program("Q", write));
    for (name, source) in [("end", program("P", write)), ("cancel", canceled)] {
        let f = Folder::new(&format!("pipe-left-{name}"), &[("P.cbl", &source), ("unix.toml", UNIX)]);
        let (document, errors, exit) = run(&f.0, &["run", "--json", "--dialect", "mf", "--rules", "unix.toml", "P.cbl"]);
        assert_eq!((errors.as_str(), exit), ("", Some(3)), "{name}: {document}");
        assert_eq!((&document["end"], &document["output"], &document["return_code"]), (&json!("error"), &json!("PIPED\n"), &Value::Null), "{name}: {document}");
        let failure = &document["failure"];
        assert_eq!((&failure["id"], &failure["position"]), (&json!("UFI020"), &Value::Null), "{name}: {document}");
        assert!(failure["text"].as_str().is_some_and(|t| t.starts_with("not supported: closing the file F, whose command cat; exit 3")), "{name}: {document}");
    }
}

/// A test suite of the Micro Focus Unit Testing Framework, as in tests/unit_test.rs.
fn suite(procedure: &str) -> String {
    let lines = format!(
        "$set case\nprogram-id. TestCases.\ndata division.\nworking-storage section.\ncopy \"mfunit.cpy\".\nprocedure division.\ngoback.\n{procedure}\nend program TestCases.\n"
    );
    lines.lines().map(|l| if l.starts_with('$') { format!("      {l}\n") } else { format!("       {l}\n") }).collect()
}

/// `test --json` keeps what a command writes (BKFHFHNAMES013) with the test case, as `run --json` does.
#[cfg(unix)]
#[test]
fn a_test_case_keeps_what_a_command_writes_bkfhfhnames013() {
    let source = suite("entry MFU-TC-PREFIX & \"Pipes\".\ndisplay \"before\"\nopen output f\nwrite r from \"piped\"\nclose f\ngoback returning MFU-PASS-RETURN-CODE.")
        .replace("       data division.\n", "       environment division.\n       input-output section.\n       file-control.\n           select f assign to \">cat\"\n           line sequential.\n       data division.\n       file section.\n       fd f.\n       01 r pic x(5).\n");
    let f = Folder::new("suite-pipe", &[("suite.cbl", &source), ("unix.toml", UNIX)]);
    let (document, errors, code) = run(&f.0, &["test", "--json", "--rules", "unix.toml", "-report:noprintfile", "suite.cbl"]);
    assert_eq!((errors.as_str(), code, &document["cases"][0]["output"]), ("", Some(0), &json!("before\npiped\n")), "{document}");
}

/// That CLOSE could not save a file is in the document of `run --json` and `test --json`, once, though the program does not look at the status: what
/// it wrote is lost (docs/using/json.md).
#[cfg(unix)]
#[test]
fn changes_which_close_cannot_save_are_in_the_document() {
    // The file, of 13 million bytes, is larger than what a process may write into one, which only CLOSE meets: one which may only be read has 37 at OPEN
    // (HRLHLPDF613U907).
    let limited = |folder: &Path, args: &[&str]| {
        let mut c = Command::new("sh");
        c.args(["-c", "trap '' XFSZ && ulimit -f 8192 && exec \"$@\"", "sh", env!("CARGO_BIN_EXE_cobaltite")]).args(args);
        document_of(c.current_dir(folder))
    };
    let files = "       environment division.\n       input-output section.\n       file-control.\n           select f assign to \"kept/data\"\n\
                 \x20          organization relative access dynamic relative key n\n           file status s.\n\
                 \x20      data division.\n       file section.\n       fd f.\n       01 r pic x(9000).\n\
                 \x20      working-storage section.\n       01 n pic 9(4).\n       01 s pic x(2).\n";
    let steps = "perform 2 times\n  open i-o f\n  move 1 to n\n  write r from \"piped\"\n  close f\n  display s\nend-perform";
    let lines: String = steps.lines().map(|l| format!("           {l}\n")).collect();
    let program = format!("       identification division.\n       program-id. p.\n{files}       procedure division.\n{lines}           stop run.\n");
    let case = suite(&format!("entry MFU-TC-PREFIX & \"Saves\".\n{steps}\ngoback returning MFU-PASS-RETURN-CODE."))
        .replace("       data division.\n       working-storage section.\n", files);
    let makes = program.replace(&lines, "           open output f\n           move 1500 to n\n           write r from \"last\"\n           close f\n           display s\n");
    let f = Folder::new("unsaved", &[("P.cbl", &program), ("makes.cbl", &makes), ("suite.cbl", &case), ("kept/none", "")]);
    assert_eq!(run(&f.0, &["run", "--json", "--dialect", "MF", "makes.cbl"]).0["output"], "00\n");
    let documents: Vec<Value> = [
        &["run", "--json", "--dialect", "MF", "P.cbl"][..],
        &["test", "--json", "-report:noprintfile", "suite.cbl"],
        &["test", "--json", "-report:noprintfile", "--java", "suite.cbl"],
    ]
    .iter()
    .map(|args| limited(&f.0, args).0)
    .collect();
    for document in documents {
        let ran = if document["command"] == "run" { &document } else { &document["cases"][0] };
        assert_eq!(ran["output"], "30\n30\n", "{document}");
        let errors = ran["errors"].as_str().unwrap().to_lowercase();
        assert_eq!(errors.matches("warning: the file f (kept/data) could not be saved, so the changes made to it since open are lost: ").count(), 1, "{document}");
    }
}

/// Each test case: how it ended, its return code, the messages of the unit test routines, the error
/// with its place, and what it displayed. The exit codes stay those of GUID-C5A44CCA.
#[test]
fn test_cases_of_each_outcome() {
    let cases = "entry MFU-TC-PREFIX & \"Passes\".\ndisplay \"fine\"\ngoback returning MFU-PASS-RETURN-CODE.\n\
                 entry MFU-TC-PREFIX & \"Code\".\ngoback returning 4.\n\
                 entry MFU-TC-PREFIX & \"Asserts\".\ncall MFU-ASSERT-FAIL-Z using\n  by reference z\"Condition 6 has failed.\"\ngoback.\n\
                 entry MFU-TC-PREFIX & \"Errs\".\ndisplay \"before\" upon syserr\ncall \"NoSuchProgram\"\ngoback.";
    let f = Folder::new("suite", &[("suite.cbl", &suite(cases))]);
    // A report of a test case which failed is refused (docs/execution/mfunit.md), so without one.
    let (document, errors, code) = run(&f.0, &["test", "--json", "-report:noprintfile", "suite.cbl"]);
    assert_eq!((errors.as_str(), code), ("", Some(1)), "{document}");
    assert_eq!((&document["version"], &document["command"], &document["files"], &document["exit"]), (&json!(1), &json!("test"), &json!(["suite.cbl"]), &json!(1)));
    assert_eq!(document["summary"], json!({ "run": 4, "passed": 1, "failed": 2, "errored": 1 }));
    let cases = document["cases"].as_array().unwrap();
    let without_time = |c: &Value| {
        let mut c = c.clone();
        assert!(c["millis"].is_u64(), "{c}");
        c.as_object_mut().unwrap().remove("millis");
        c
    };
    let expected = [
        json!({ "name": "MFUT_Passes", "outcome": "passed", "return_code": 0, "messages": [], "error": null, "output": "fine\n", "errors": "", "unspecified": [] }),
        json!({ "name": "MFUT_Code", "outcome": "failed", "return_code": 4, "messages": [], "error": null, "output": "", "errors": "", "unspecified": [] }),
        json!({ "name": "MFUT_Asserts", "outcome": "failed", "return_code": 0, "messages": ["Condition 6 has failed."], "error": null, "output": "", "errors": "", "unspecified": [] }),
        json!({ "name": "MFUT_Errs", "outcome": "errored", "return_code": null, "messages": [],
                "error": { "text": "there is no program \"NoSuchProgram\"", "id": null, "position": { "file": "suite.cbl", "line": 19, "column": 8, "copy": [] } },
                "output": "", "errors": "before\n", "unspecified": [] }),
    ];
    assert_eq!(cases.iter().map(without_time).collect::<Vec<_>>(), expected);
}

/// A test suite which cannot be parsed: the diagnostics, no test case, and 36 of GUID-C5A44CCA.
#[test]
fn a_test_suite_with_mistakes() {
    let f = Folder::new("bad-suite", &[("suite.cbl", "       IDENTIFICATION DIVISION.\n       PROGRAM-ID BAD\n       XYZ.\n")]);
    let (document, errors, code) = run(&f.0, &["test", "--json", "suite.cbl"]);
    assert_eq!((errors.as_str(), code), ("", Some(36)), "{document}");
    assert_eq!((&document["cases"], &document["exit"]), (&json!([]), &json!(36)));
    let last = document["diagnostics"].as_array().unwrap().last().unwrap().clone();
    assert_eq!((&last["severity"], &last["kind"], &last["text"]), (&json!("error"), &json!("syntax"), &json!("Could not parse suite.cbl")));
}

/// Compiled and in Java the test cases run as processes of their own: what they display goes into
/// the document too, and it is the same as interpreted, but for the times, the place of an error,
/// which the text of the error has then, and `unspecified`, which is null.
#[test]
fn test_cases_compiled_and_in_java() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let cases = "entry MFU-TC-PREFIX & \"Passes\".\ndisplay \"fine\"\ngoback returning MFU-PASS-RETURN-CODE.\n\
                 entry MFU-TC-PREFIX & \"Asserts\".\ndisplay \"said\" upon syserr\ncall MFU-ASSERT-FAIL-Z using\n  by reference z\"Condition 6 has failed.\"\ngoback.";
    let f = Folder::new("suite-compiled", &[("suite.cbl", &suite(cases))]);
    let cases_of = |document: &Value, unspecified: Value| {
        let mut cases = document["cases"].clone();
        for c in cases.as_array_mut().unwrap() {
            let c = c.as_object_mut().unwrap();
            c.remove("millis");
            assert_eq!(c.remove("unspecified"), Some(unspecified.clone()), "{document}");
        }
        cases
    };
    let (interpreted, _, code) = run(&f.0, &["test", "--json", "-report:noprintfile", "suite.cbl"]);
    assert_eq!(code, Some(1), "{interpreted}");
    assert_eq!(interpreted["cases"][0]["output"], "fine\n");
    assert_eq!(interpreted["cases"][1]["errors"], "said\n");
    let mut compiled_args = vec!["test", "--json", "-report:noprintfile", "--compiled"];
    compiled_args.extend(options.iter().map(String::as_str));
    compiled_args.push("suite.cbl");
    for (how, args) in [("compiled", compiled_args), ("in Java", vec!["test", "--json", "-report:noprintfile", "--java", "suite.cbl"])] {
        let (document, errors, code) = run(&f.0, &args);
        assert_eq!((errors.as_str(), code), ("", Some(1)), "{how}: {document}");
        assert_eq!(cases_of(&document, Value::Null), cases_of(&interpreted, json!([])), "{how}");
    }
}

/// `lint --json` (docs/using/lint.md, Output): the document of check with "command": "lint"; a finding
/// of a rule is of kind `lint`, its ID the rule, its position as `check --json` gives it.
#[test]
fn lint_document() {
    let program = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       PROCEDURE DIVISION.\n           STOP RUN.\n       P1.\n           DISPLAY 'X'.\n";
    let f = Folder::new("lint", &[("T.cbl", program)]);
    let (document, errors, code) = run(&f.0, &["lint", "--json", "T.cbl"]);
    assert_eq!((errors.as_str(), code), ("", Some(1)), "{document}");
    let position = json!({ "file": "T.cbl", "line": 5, "column": 8, "end_line": 5, "end_column": 9, "copy": [] });
    let expected = json!({
        "version": 1, "command": "lint", "files": ["T.cbl"],
        "diagnostics": [{
            "severity": "warning", "kind": "lint", "id": "FLW001", "name": "lint.flow.never-executed", "group": "flow", "source": "check",
            "text": "paragraph P1 is never executed", "position": position,
        }],
        "summary": { "errors": 0, "warnings": 1, "infos": 0 },
        "exit": 1,
    });
    assert_eq!(document, expected);
    // As info it does not fail; check --json gives the same place.
    let (info, _, code) = run(&f.0, &["lint", "--json", "--rule", "lint.flow.never-executed=info", "T.cbl"]);
    assert_eq!(code, Some(0), "{info}");
    assert_eq!((&info["diagnostics"][0]["severity"], &info["diagnostics"][0]["position"], &info["summary"]["infos"], &info["exit"]), (&json!("info"), &position, &json!(1), &json!(0)));
    let (checked, _, _) = run(&f.0, &["check", "--json", "T.cbl"]);
    assert_eq!(checked["diagnostics"][0]["position"], position);
    // A comment turns it off: no diagnostics, exit 0.
    std::fs::write(f.0.join("T.cbl"), program.replace("P1.", "P1. *> cobaltite-lint: allow lint.flow.never-executed")).unwrap();
    let (quiet, _, code) = run(&f.0, &["lint", "--json", "T.cbl"]);
    assert_eq!((&quiet["diagnostics"], code), (&json!([]), Some(0)), "{quiet}");
}

/// The rules on the tree in the document: the COPY chain of a copybook, an error of check which
/// lint reports as check does (kind `problem`, no ID), and a suppression which turns off nothing.
#[test]
fn lint_document_with_copy() {
    let main = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. S.\n       PROCEDURE DIVISION.\n           EXEC SQL DELETE FROM T END-EXEC.\n           COPY C1.\n           STOP RUN.\n";
    let copy = "       P9. *> cobaltite-lint: allow lint.sql.no-where\n           DISPLAY UNDEFINED-ONE.\n";
    let f = Folder::new("lint-copy", &[("S.cbl", main), ("C1.cpy", copy)]);
    let (document, errors, code) = run(&f.0, &["lint", "--json", "--preprocess", "S.cbl"]);
    assert_eq!((errors.as_str(), code), ("", Some(1)), "{document}");
    assert_eq!((&document["command"], &document["exit"]), (&json!("lint"), &json!(1)));
    let all = document["diagnostics"].as_array().unwrap();
    let of = |id: &Value, kind: &Value| all.iter().find(|d| &d["id"] == id && &d["kind"] == kind).unwrap_or_else(|| panic!("{id} in {document}"));
    let chain = json!([{ "file": "S.cbl", "line": 5, "column": 12 }]);
    let problem = of(&json!("check.names.undefined"), &json!("problem"));
    assert_eq!((&problem["severity"], &problem["position"]), (&json!("error"), &json!({ "file": "C1.cpy", "line": 2, "column": 20, "end_line": 2, "end_column": 32, "copy": chain })), "{document}");
    let no_where = of(&json!("SQL003"), &json!("lint"));
    assert_eq!((&no_where["severity"], &no_where["position"]), (&json!("warning"), &json!({ "file": "S.cbl", "line": 4, "column": 21, "end_line": 4, "end_column": 33, "copy": [] })), "{document}");
    let unused = of(&json!("MET001"), &json!("lint"));
    assert_eq!((&unused["severity"], &unused["position"]["file"], &unused["position"]["line"], &unused["position"]["column"]), (&json!("warning"), &json!("C1.cpy"), &json!(1), &json!(12)), "{document}");
    let count = |s: &str| all.iter().filter(|d| d["severity"] == s).count();
    assert_eq!(document["summary"], json!({ "errors": count("error"), "warnings": count("warning"), "infos": count("info") }));
}

/// The table of IDs in docs/using/json.md, and in zh and ja, is that of the code, in the same order.
#[test]
fn ids_in_the_docs() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let expected: Vec<&str> = ids::ALL.iter().map(|(id, _)| *id).collect();
    for (doc, heading) in [("docs/using/json.md", "## IDs"), ("docs/zh/using/json.md", "## ID"), ("docs/ja/using/json.md", "## ID")] {
        let text = std::fs::read_to_string(root.join(doc)).unwrap().replace("\r\n", "\n");
        let start = text.find(&format!("\n{heading}\n")).unwrap_or_else(|| panic!("{doc}: no {heading}"));
        let section = &text[start + 1..];
        let section = &section[..section[1..].find("\n## ").map_or(section.len(), |e| e + 1)];
        let listed: Vec<&str> = section.lines().filter_map(|l| l.strip_prefix("| `")).filter_map(|l| l.split_once("` |").map(|(id, _)| id)).collect();
        assert_eq!(listed, expected, "{doc}");
    }
}

/// An error at run time in a copybook which another one copies: the COPY statements, the one in the
/// program first, as check gives them.
#[test]
fn run_a_program_which_fails_in_a_nested_copybook() {
    let outer = "           MOVE 'A' TO A\n             COPY INNER.\n";
    let f = Folder::new("fail-nested", &[("MAIN.cbl", MAIN), ("OUTER.cpy", outer), ("INNER.cpy", "           CALL \"NOT-THERE\".\n")]);
    let (document, errors, code) = run(&f.0, &["run", "--json", "--preprocess", "MAIN.cbl"]);
    assert_eq!((errors.as_str(), code), ("", Some(3)), "{document}");
    let copy = json!([{ "file": "MAIN.cbl", "line": 7, "column": 12 }, { "file": "OUTER.cpy", "line": 2, "column": 14 }]);
    assert_eq!(document["failure"]["position"], json!({ "file": "INNER.cpy", "line": 1, "column": 12, "copy": copy }), "{document}");
}

/// The EXEC SQL statements which were executed: how many ended with each SQLCODE and SQLSTATE, and
/// the last one with an error, where it is and what the database told.
#[test]
fn run_a_program_with_sql() {
    let program = "IDENTIFICATION DIVISION.
PROGRAM-ID. M.
PROCEDURE DIVISION.
    EXEC SQL WHENEVER SQLERROR CONTINUE END-EXEC.
    EXEC SQL COMMIT END-EXEC.
    EXEC SQL DELETE FROM T END-EXEC.
    EXEC SQL UPDATE T SET A = 1 END-EXEC.
    EXEC SQL COMMIT END-EXEC.
    STOP RUN.
";
    let input = "format = 1\nother-sql = { sqlcode = 0 }\n\
        [[sql]]\nstatement = 'DELETE ...'\nsqlcode = -404\nsqlstate = '22001'\nmessage = 'KFPA'\n\
        [[sql]]\nstatement = 'UPDATE ...'\nsqlcode = 100\nsqlstate = '02000'\n";
    let f = Folder::new("sql", &[("m.cob", program), ("in.toml", input)]);
    let (document, errors, code) = run(&f.0, &["run", "--json", "--format", "FREE", "--sql", "hirdb", "--input", "in.toml", "m.cob"]);
    assert_eq!((errors.as_str(), code), ("", Some(0)), "{document}");
    let sql = json!({
        "executed": 4,
        "codes": [
            { "sqlcode": -404, "sqlstate": "22001", "count": 1 },
            { "sqlcode": 0, "sqlstate": null, "count": 2 },
            { "sqlcode": 100, "sqlstate": "02000", "count": 1 },
        ],
        "last_error": {
            "sqlcode": -404, "sqlstate": "22001", "message": "KFPA", "statement": "DELETE FROM T",
            "position": { "file": "m.cob", "line": 6, "column": 5, "copy": [] },
        },
    });
    assert_eq!(document["sql"], sql);
}

/// The SQLCA which goes as a whole to a copy: one warning for the program, with the fields which are not filled, in check, run and java, as
/// text and as JSON, for Pro*COBOL (Programmer's Guide 19 and 23, 8.3.4.5, p. 8-9), OpenESQL (HRDBRHESQL15 of Visual COBOL 11.0) and Db2 (SQL
/// Reference SC27-8859-02, Table 236, p. 2423). The program runs. That of compile is in compile.rs.
#[test]
fn a_copy_of_the_sqlca_is_a_warning_of_each_command_8_3_4_5() {
    let program = "IDENTIFICATION DIVISION.
PROGRAM-ID. M.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 SQLCA.
   05 SQLCODE PIC S9(9) COMP-5.
   05 SQLERRM.
      49 SQLERRML PIC S9(4) COMP-5.
      49 SQLERRMC PIC X(70).
   05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.
   05 SQLSTATE PIC X(5).
01 SAVED PIC X(105).
PROCEDURE DIVISION.
    EXEC SQL COMMIT END-EXEC.
    MOVE SQLCA TO SAVED.
    MOVE SQLCA TO SAVED.
    DISPLAY 'DONE'.
    STOP RUN.
";
    let program: String = program.lines().map(|l| format!("       {l}\n")).collect();
    let f = Folder::new("sqlca-copy", &[("m.cob", &program), ("in.toml", "format = 1\nother-sql = { sqlcode = 0 }\n")]);
    let text_of = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).env_remove("ORACLE_HOME").current_dir(&f.0).args(args).output().unwrap();
        (out.status.code(), String::from_utf8_lossy(&out.stdout).into_owned(), String::from_utf8_lossy(&out.stderr).into_owned())
    };
    for (sql, fields) in [
        ("oracle", "SQLERRD(1), SQLERRD(2), SQLERRD(4) and SQLERRD(6) are not filled, which Pro*COBOL reserves for future use (Programmer's Guide 19 and 23, 8.3.4.5, p. 8-9)"),
        ("openesql", "SQLERRD(1), SQLERRD(2), SQLERRD(4), SQLERRD(5) and SQLERRD(6) are not filled"),
        ("db2", "SQLERRD(1), SQLERRD(4), SQLERRD(5) and SQLERRD(6) are not filled"),
    ] {
        let options = ["--format", "FIXED", "--sql", sql];
        for (command, more, code) in [("check", &[][..], 0), ("run", &["--input", "in.toml"][..], 0)] {
            let (document, errors, exit) = run(&f.0, &[&[command, "--json"][..], &options, more, &["m.cob"]].concat());
            assert_eq!((errors.as_str(), exit), ("", Some(code)), "{command} {sql}: {document}");
            let found: Vec<&Value> = document["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == ids::SQL_SQLCA_NOT_FILLED).collect();
            assert_eq!(found.len(), 1, "{command} {sql}: {document}");
            let d = found[0];
            assert_eq!((&d["severity"], &d["kind"]), (&json!("warning"), &json!("uncertain")), "{command} {sql}: {d}");
            assert_eq!((&d["position"]["line"], &d["position"]["column"]), (&json!(15), &json!(17)), "{command} {sql}: {d}");
            assert!(d["text"].as_str().is_some_and(|t| t.contains(fields)), "{command} {sql}: {d}");
        }
        let (code, out, errors) = text_of(&[&["run"][..], &options, &["--input", "in.toml", "m.cob"]].concat());
        assert_eq!((code, out.as_str()), (Some(0), "DONE\n"), "{sql}: {errors}");
        let is_it = |l: &&str| l.contains("m.cob:15:17: warning: the SQLCA goes as a whole to a copy or to another program.") && l.contains(fields);
        assert_eq!(errors.lines().filter(is_it).count(), 1, "run {sql}: {errors}");
        let (code, _, errors) = text_of(&[&["java"][..], &options, &["-o", "java", "m.cob"]].concat());
        assert_eq!((code, errors.lines().filter(is_it).count()), (Some(0), 1), "java {sql}: {errors}");
    }
}

/// RETURN-CODE shown, moved to characters and written without a platform: a warning at each place in check, run and java, as text and as JSON, and the
/// program runs; RETURN-CODE moved to a group is refused before anything runs (HRCDRHCDIR5S). With NOP64 or RTNCODE-SIZE there is no warning.
/// That of compile is `return-code-untold-mf` in compile.rs.
#[test]
fn digits_of_a_return_code_of_untold_size_are_a_warning_of_each_command_hrcdrhcdir5s() {
    let source = |set: &str, last: &str| {
        format!("{set}IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN 'f.dat'.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 R PIC X(20).\n\
                 WORKING-STORAGE SECTION.\n01 C PIC X(20).\n01 N PIC 9(4).\n01 G.\n    05 GA PIC X(20).\nPROCEDURE DIVISION.\n    MOVE 0 TO RETURN-CODE\n    DISPLAY RETURN-CODE\n    MOVE RETURN-CODE TO N C\n    OPEN OUTPUT F\n    WRITE R FROM RETURN-CODE\n    CLOSE F\n{last}    STOP RUN.\n")
    };
    let files = [("m.cob", source("", "")), ("nop64.cob", source("$SET NOP64\n", "")), ("size.cob", source("$SET RTNCODE-SIZE\"4\"\n", "")), ("group.cob", source("", "    MOVE RETURN-CODE TO G\n"))];
    let f = Folder::new("untold-return-code", &files.each_ref().map(|(name, text)| (*name, text.as_str())));
    let expected = [
        (18, "DISPLAY shows RETURN-CODE with 9 digits, and with 18 where it has 8 bytes, as addresses and RETURN-CODE have 8 bytes with P64"),
        (19, "C gets RETURN-CODE with 9 digits, and with 18 where it has 8 bytes, so that others can be cut off, as addresses"),
        (21, "R gets RETURN-CODE with 9 digits, and with 18 where it has 8 bytes, so that others can be cut off, as addresses"),
    ];
    let options = ["--format", "FREE", "--dialect", "MF"];
    for command in ["check", "run"] {
        let found = |file: &str| {
            let (document, errors, code) = run(&f.0, &[&[command, "--json"][..], &options, &[file]].concat());
            assert_eq!((errors.as_str(), code), ("", Some(0)), "{command} {file}: {document}");
            let all = document["diagnostics"].as_array().cloned().unwrap_or_default();
            all.into_iter().filter(|d| d["id"] == ids::LAYOUT_RETURN_CODE).collect::<Vec<Value>>()
        };
        let all = found("m.cob");
        assert_eq!(all.len(), expected.len(), "{command}: {all:?}");
        for (d, (line, text)) in all.iter().zip(expected) {
            assert_eq!((&d["severity"], &d["kind"], &d["position"]["line"]), (&json!("warning"), &json!("uncertain"), &json!(line)), "{command}: {d}");
            assert!(d["text"].as_str().is_some_and(|t| t.starts_with(text)), "{command}: {d}");
        }
        assert_eq!((found("nop64.cob").len(), found("size.cob").len()), (0, 0), "{command}");
    }
    let text_of = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).current_dir(&f.0).args(args).output().unwrap();
        (out.status.code(), String::from_utf8_lossy(&out.stdout).into_owned(), String::from_utf8_lossy(&out.stderr).into_owned())
    };
    for (command, more) in [("run", &["m.cob"][..]), ("java", &["-o", "java", "m.cob"])] {
        let (code, out, errors) = text_of(&[&[command][..], &options, more].concat());
        assert_eq!(code, Some(0), "{command}: {errors}");
        assert!(command == "java" || out == "+000000000\n", "{out}");
        for (line, text) in expected {
            let is_it = |l: &&str| l.contains(&format!("m.cob:{line}:")) && l.contains(&format!(": warning: {text}"));
            assert_eq!(errors.lines().filter(is_it).count(), 1, "{command} {line}: {errors}");
        }
    }
    for (command, more) in [("check", &["group.cob"][..]), ("run", &["group.cob"]), ("java", &["-o", "java-group", "group.cob"])] {
        let (code, out, errors) = text_of(&[&[command][..], &options, more].concat());
        let text = "not supported: moving RETURN-CODE to the group G, which gets its 4 or 8 bytes, as addresses and RETURN-CODE have 8 bytes with P64";
        assert!(code != Some(0) && !out.contains("+000000000") && format!("{out}{errors}").contains(text), "{command}: {code:?} {out} {errors}");
    }
}

/// The last statement with an error is shown without its password when it is a CONNECT (CONNECT, bcj1764777205979 of Visual
/// COBOL 12.0).
#[test]
fn run_shows_no_password_of_connect_bcj1764777205979() {
    let program = "IDENTIFICATION DIVISION.
PROGRAM-ID. M.
PROCEDURE DIVISION.
    EXEC SQL CONNECT TO 'D' USER 'APP.Secret9' END-EXEC.
    STOP RUN.
";
    let input = "format = 1\n[[sql]]\nstatement = \"CONNECT TO 'D' USER 'APP.Secret9'\"\nsqlcode = -19703\n";
    let f = Folder::new("sql-password", &[("m.cob", program), ("in.toml", input)]);
    let (document, errors, code) = run(&f.0, &["run", "--json", "--format", "FREE", "--sql", "openesql", "--input", "in.toml", "m.cob"]);
    assert_eq!((errors.as_str(), code), ("", Some(0)), "{document}");
    assert_eq!(document["sql"]["last_error"]["statement"], "CONNECT TO 'D' USER 'APP.***'", "{document}");
    assert!(!document.to_string().contains("Secret9"), "{document}");
}

/// The password of ALTER USER (SQL Language Reference 26, chapter 12) is not in what `sql`, `unknown` and `run --json` print, and
/// neither is that of a CONNECT in a statement of COBOL which `ir` refuses with its text.
#[test]
fn commands_show_no_password() {
    let alter = "ALTER USER U IDENTIFIED BY Secret9";
    let program = format!(
        "       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SQLCA.
          05 SQLCAID PIC X(8).
          05 SQLCABC PIC S9(9) COMP-5.
          05 SQLCODE PIC S9(9) COMP-5.
          05 SQLERRM.
             49 SQLERRML PIC S9(4) COMP-5.
             49 SQLERRMC PIC X(70).
          05 SQLERRP PIC X(8).
          05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.
          05 SQLWARN PIC X(8).
          05 SQLEXT PIC X(8).
       01 Q PIC X(80).
       PROCEDURE DIVISION.
           MOVE \"{alter}\" TO Q.
           EXEC SQL EXECUTE IMMEDIATE :Q END-EXEC.
           EXEC SQL EXECUTE IMMEDIATE
             '{alter}' END-EXEC.
           EXEC SQL {alter} END-EXEC.
           STOP RUN.
"
    );
    let input = format!("format = 1\n{}", format!("[[sql]]\nstatement = \"{alter}\"\nsqlcode = 0\n").repeat(2) + &format!("[[sql]]\nstatement = \"{alter}\"\nsqlcode = -1031\n"));
    let read = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. R.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO \"F\" ORGANIZATION INDEXED
               ACCESS DYNAMIC RECORD KEY R.
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 R PIC X(4).
       PROCEDURE DIVISION.
           READ F PREVIOUS AT END
             EXEC SQL CONNECT 'U/Secret9' END-EXEC
           END-READ
           STOP RUN.
";
    let f = Folder::new("no-password", &[("m.cbl", program.as_str()), ("in.toml", input.as_str()), ("r.cbl", read)]);
    let said = |args: &[&str]| {
        let run = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(args).current_dir(&f.0).output().unwrap();
        format!("{}{}", String::from_utf8_lossy(&run.stdout), String::from_utf8_lossy(&run.stderr))
    };
    for (args, shown) in [
        (&["sql", "--sql", "oracle", "--input", "in.toml", "m.cbl"][..], "      ALTER USER U IDENTIFIED BY ***\n"),
        (&["unknown", "--sql", "oracle", "m.cbl"][..], "USER U IDENTIFIED BY ***"),
        (&["run", "--json", "--sql", "oracle", "--input", "in.toml", "m.cbl"][..], "ALTER USER U IDENTIFIED BY ***"),
        (&["ir", "--dialect", "ibm", "--sql", "openesql", "r.cbl"][..], "READ F PREVIOUS AT END EXEC SQL CONNECT 'U/***' END-EXEC"),
    ] {
        let said = said(args);
        assert!(said.contains(shown) && !said.contains("Secret9"), "{args:?}: {said}");
    }
}

/// No command shows the password of a statement of SQL Server or Db2 (Transact-SQL reference; Db2 11.5 SQL Reference, PDF p. 1881), but
/// `parse` and `query`, which give the program as it is written.
#[test]
fn commands_show_no_password_of_sql_server_and_db2() {
    let head = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SQLCODE PIC S9(9) COMP-5.
       01 Q PIC X(80).
       PROCEDURE DIVISION.
";
    let known = "      *> EXEC SQL CREATE LOGIN C WITH PASSWORD = 'Secret9' END-EXEC
           EXEC SQL CREATE LOGIN L WITH
      * PASSWORD = 'Secret9'
             PASSWORD =
             'Secret9', CHECK_POLICY = OFF END-EXEC.
           EXEC SQL SET ENCRYPTION PASSWORD = 'Secret9' END-EXEC.
           EXEC SQL UPDATE T SET A = ENCRYPT(:Q, 'Secret9') END-EXEC.
           EXEC SQL EXECUTE IMMEDIATE
             'CREATE LOGIN L WITH PASSWORD = ''Secret9''' END-EXEC.
           STOP RUN.
";
    let unknown = "           EXEC SQL EXEC sp_setapprole 'R', 'Secret9' END-EXEC.
           STOP RUN.
";
    let (known, unknown) = (format!("{head}{known}"), format!("{head}{unknown}"));
    let copy = format!("{head}           EXEC SQL COPY INTO T FROM 'F' WITH (CREDENTIAL =\n             (IDENTITY = 'U', SECRET = 'Secret9')) END-EXEC.\n           STOP RUN.\n");
    let answers = "format = 1\nother-sql = { sqlcode = 0 }\n";
    let f = Folder::new("no-password-sqlserver", &[("m.cbl", known.as_str()), ("u.cbl", unknown.as_str()), ("c.cbl", copy.as_str()), ("in.toml", answers), ("none.toml", "format = 1\n"), ("fails.toml", "format = 1\nother-sql = { sqlcode = -100 }\n")]);
    let said = |args: &[&str]| {
        let run = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(args).args(["--dialect", "mf", "--sql", "openesql"]).current_dir(&f.0).output().unwrap();
        format!("{}{}", String::from_utf8_lossy(&run.stdout), String::from_utf8_lossy(&run.stderr))
    };
    for (args, shown) in [
        (&["ir", "m.cbl"][..], "SET ENCRYPTION PASSWORD = '***'"),
        (&["unknown", "m.cbl"][..], "LOGIN L WITH PASSWORD = '***', CHECK_POLICY = OFF"),
        (&["format", "--check", "m.cbl"][..], "ENCRYPTION PASSWORD = '***'"),
        (&["sql", "--input", "in.toml", "m.cbl"][..], "CREATE LOGIN L WITH PASSWORD = '***'"),
        (&["run", "--json", "--input", "fails.toml", "m.cbl"][..], "'CREATE LOGIN L WITH PASSWORD = ''***'''"),
        (&["run", "--input", "none.toml", "m.cbl"][..], "CREATE LOGIN L WITH PASSWORD = '***'"),
        (&["check", "--json", "--for", "run,compile,java", "u.cbl"][..], "EXEC sp_setapprole '***', '***'"),
        (&["run", "u.cbl"][..], "EXEC sp_setapprole '***', '***'"),
        (&["ir", "u.cbl"][..], "EXEC sp_setapprole '***', '***'"),
        (&["java", "u.cbl"][..], "EXEC sp_setapprole '***', '***'"),
        (&["compile", "u.cbl", "-o", "u"][..], "EXEC sp_setapprole '***', '***'"),
    ] {
        let said = said(args);
        assert!(said.contains(shown) && !said.contains("Secret9"), "{args:?}: {said}");
    }
    // COPY INTO of Transact-SQL, which the reader of COPY statements can take for one and then tells.
    let copied = said(&["check", "--preprocess", "c.cbl"]);
    assert!(!copied.contains("Secret9") && (copied.trim().is_empty() || copied.contains("SECRET = '***'")), "{copied}");
    // The example of the guide.
    for guide in [include_str!("../../../docs/using/input/sql.md"), include_str!("../../../docs/zh/using/input/sql.md"), include_str!("../../../docs/ja/using/input/sql.md")] {
        let example = guide.split("```cobol\n").find(|t| t.contains("CREATE LOGIN L WITH")).expect("the example");
        let (statement, rest) = example.split_once("```").unwrap();
        let shown = rest.split("```text\n").nth(1).and_then(|t| t.split("```").next()).unwrap().trim();
        std::fs::write(f.0.join("g.cbl"), format!("{head}{statement}           STOP RUN.\n")).unwrap();
        let said = said(&["ir", "g.cbl"]);
        assert!(said.contains(shown) && !said.contains("Secret9"), "{shown}: {said}");
    }
    // These have no text of a statement.
    for command in ["check", "lint", "flow", "uses", "layout", "dialects", "batch"] {
        let said = said(&[command, "m.cbl", "u.cbl"]);
        assert!(!said.contains("Secret9"), "{command}: {said}");
    }
    // The class of the Java translation has the statement which it executes, and no password in its comments.
    let java = said(&["java", "m.cbl"]);
    assert!(java.contains("/** EXEC SQL SET ENCRYPTION PASSWORD = '***' */"), "{java}");
    // Nor in those of the program, which it keeps.
    assert!(java.contains("// EXEC SQL CREATE LOGIN C WITH PASSWORD = '***' END-EXEC") && java.contains("// ***"), "{java}");
    assert!(java.lines().filter(|l| l.contains("Secret9")).all(|l| l.contains("CobolSql.statement(")), "{java}");
}

/// A comment line within a statement of EXEC SQL, with `*`, `D`, `*>` or `--`, whose words are a password by the statement around it, and a
/// CONNECT in a comment without EXEC SQL: no command shows them (OpenESQL, bcj1764777205979; Transact-SQL reference, CREATE LOGIN; Db2 11.5
/// SQL Reference, PDF p. 1881). Of a statement without a password the comment stays.
#[test]
fn comment_lines_within_a_statement_show_no_password() {
    let head = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       PROCEDURE DIVISION.
";
    let connect = "           EXEC SQL CONNECT TO 'db'
      D      USER 'u.Secret9'
      *      USER 'u.Secret9'
             USER 'u.Own7'
           END-EXEC.
";
    let login = "           EXEC SQL CREATE LOGIN BOB WITH PASSWORD =
      D      'Secret9'
      *      'Secret9'
      *      Secret9
             'Own7'
           END-EXEC.
";
    let beside = "           EXEC SQL SET ENCRYPTION PASSWORD = *> 'Secret9'
             'Own7'
           END-EXEC.
";
    let alone = "      *    CONNECT TO 'db' USER 'u.Secret9'
           DISPLAY 'A'.
      *    CONNECT TO DB USER U USING 'Secret9'
           DISPLAY 'B'.
      *    EXEC SQL CONNECT TO DB USER U
      *      USING 'Secret9' END-EXEC
           DISPLAY 'C'.
      *    It isn't http://U:Secret9@H/P any more.
           DISPLAY 'D'.
";
    let kept = "           EXEC SQL DELETE FROM T
      *      Only the old ones of 'K'.
             WHERE A = 'x'
           END-EXEC.
";
    for (name, body, comments) in [("connect", connect, 2), ("login", login, 3), ("beside", beside, 1), ("alone", alone, 4), ("kept", kept, 0)] {
        let program = format!("{head}{body}           STOP RUN.\n");
        let f = Folder::new(&format!("no-password-in-comments-{name}"), &[("m.cbl", program.as_str()), ("in.toml", "format = 1\nother-sql = { sqlcode = 0 }\n")]);
        let said = |args: &[&str]| {
            let run = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(args).args(["--dialect", "mf", "--sql", "openesql"]).current_dir(&f.0).output().unwrap();
            format!("{}{}", String::from_utf8_lossy(&run.stdout), String::from_utf8_lossy(&run.stderr))
        };
        for args in [
            &["ir", "m.cbl"][..],
            &["unknown", "m.cbl"],
            &["format", "--check", "m.cbl"],
            &["lint", "m.cbl"],
            &["check", "--json", "--for", "run,compile,java", "m.cbl"],
            &["run", "--json", "--input", "in.toml", "m.cbl"],
            &["sql", "--all", "--input", "in.toml", "m.cbl"],
            &["flow", "m.cbl"],
            &["uses", "m.cbl"],
        ] {
            let said = said(args);
            assert!(!said.contains("Secret9"), "{name} {args:?}: {said}");
        }
        let java = said(&["java", "m.cbl"]);
        assert!(java.contains("class M") && !java.contains("Secret9"), "{name}: {java}");
        let hidden = java.lines().filter(|l| l.trim_start().starts_with("//") && l.contains("***")).count();
        assert_eq!(hidden, comments, "{name}: {java}");
        assert!(name != "kept" || java.contains("Only the old ones of 'K'."), "{java}");
        // The index of the desktop application, and the graph.
        std::fs::write(f.0.join("cobaltite.toml"), "[project]\nname = \"p\"\nsources = [\".\"]\n\n[source]\ndialect = \"mf\"\nsql = \"openesql\"\n").unwrap();
        for args in [&["export", "--project", ".", "-o", "out"][..], &["analyze", "--project", ".", "--units-plain", "--compress", "none", "-o", "graph"]] {
            let run = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(args).current_dir(&f.0).output().unwrap();
            assert!(run.status.success(), "{name} {args:?}: {}", String::from_utf8_lossy(&run.stderr));
        }
        let mut folders: Vec<_> = [".cobaltite", "out", "graph"].iter().map(|n| f.0.join(n)).collect();
        while let Some(folder) = folders.pop() {
            for path in std::fs::read_dir(&folder).unwrap().map(|e| e.unwrap().path()) {
                if path.is_dir() {
                    folders.push(path);
                } else {
                    assert!(!String::from_utf8_lossy(&std::fs::read(&path).unwrap()).contains("Secret9"), "{name}: {}", path.display());
                }
            }
        }
    }
}

/// Each form of a statement with a password (`tests/data` of cobaltite-core: the statements of Oracle, SQL Server and Db2), in one
/// program: whatever part of it the grammar skips, no command shows the password, nor does the index which the desktop application
/// reads. OPENROWSET has it in a part without its name.
#[test]
fn no_part_of_a_statement_which_was_skipped_shows_a_password() {
    let mut program = "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\n".to_string();
    let mut forms = 0;
    for form in [include_str!("../../../crates/cobaltite-core/tests/data/statement-passwords.txt"), include_str!("../../../crates/cobaltite-core/tests/data/sqlserver-db2-passwords.txt")].concat().lines() {
        if !form.starts_with('#') {
            program += &format!("    EXEC SQL {form} END-EXEC.\n    IF 1 = 1 EXEC SQL {form} END-EXEC END-IF.\n");
            forms += 1;
        }
    }
    assert!(forms > 100, "{forms}");
    let project = "[project]\nname = \"passwords\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\n";
    let f = Folder::new("no-password-in-parts", &[("cobaltite.toml", project)]);
    std::fs::create_dir_all(f.0.join("src")).unwrap();
    std::fs::write(f.0.join("src/p.cbl"), program + "    STOP RUN.\n").unwrap();
    for args in [
        &["unknown", "src/p.cbl", "--format", "free"][..],
        &["unknown", "src/p.cbl", "--format", "free", "--dialect", "mf", "--sql", "openesql"],
        &["format", "--check", "src/p.cbl", "--format", "free"],
        &["ir", "src/p.cbl", "--format", "free"],
        &["java", "src/p.cbl", "--format", "free"],
        &["check", "--json", "--for", "run,compile,java", "src/p.cbl", "--format", "free"],
        &["lint", "src/p.cbl", "--format", "free"],
        &["export", "--project", ".", "-o", "out"],
    ] {
        let run = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(args).current_dir(&f.0).output().unwrap();
        let said = format!("{}{}", String::from_utf8_lossy(&run.stdout), String::from_utf8_lossy(&run.stderr));
        let shown: Vec<&str> = said.lines().filter(|l| l.contains("Secret9")).collect();
        assert!(shown.is_empty(), "{args:?}: {shown:?}");
        assert!(said.contains("***") || matches!(args[0], "lint" | "export"), "{args:?}: {said}");
    }
    // What export keeps of the project, the skipped parts among it.
    let mut read = 0;
    let mut folders = vec![f.0.join(".cobaltite"), f.0.join("out")];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).unwrap_or_else(|e| panic!("{}: {e}", folder.display())) {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
                continue;
            }
            let text = String::from_utf8_lossy(&std::fs::read(&path).unwrap()).into_owned();
            assert!(!text.contains("Secret9"), "{}", path.display());
            read += usize::from(text.contains("***"));
        }
    }
    assert_eq!(read, 1, "no skipped part is in the index");
}

/// A password which COPY or REPLACE brings into a part which the grammar skips is hidden too, by the whole statement (Transact-SQL
/// reference, OPENROWSET: `'datasource'; 'user'; 'password'`).
#[test]
fn a_password_which_copy_or_replace_brings_is_not_shown() {
    let program = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. P.
       PROCEDURE DIVISION.
           REPLACE ==XXX== BY =='Secret9'==.
           EXEC SQL SELECT A FROM OPENROWSET('P', 'S'; 'U';
             XXX, 'SELECT 1') END-EXEC.
           EXEC SQL SELECT A FROM OPENROWSET('P', 'S'; 'U';
             COPY PW. , 'SELECT 1') END-EXEC.
           STOP RUN.
";
    let f = Folder::new("no-password-by-copy", &[("p.cbl", program), ("PW.cpy", "             'Secret9'\n")]);
    for command in ["unknown", "ir", "java"] {
        let run = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args([command, "--preprocess", "p.cbl"]).current_dir(&f.0).output().unwrap();
        let said = format!("{}{}", String::from_utf8_lossy(&run.stdout), String::from_utf8_lossy(&run.stderr));
        let shown: Vec<&str> = said.lines().filter(|l| l.contains("Secret9") && (command != "java" || l.contains("/**"))).collect();
        assert!(shown.is_empty() && said.contains("***"), "{command}: {said}");
    }
}

/// A lowering error (run.program.not-executable) in a copybook has the COPY chain too, as the
/// errors of the statements and of check do (docs/using/json.md, Positions).
#[test]
fn a_lowering_error_in_a_copybook() {
    let program = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           COPY BROKEN.
       PROCEDURE DIVISION.
           DISPLAY WS-A.
           STOP RUN.
";
    let broken = "           01 WS-REC.
              05 WS-A PIC X.
              05 WS-B PIC 9(3
              05 WS-C PIC X.
";
    let f = Folder::new("lower-copy", &[("M.cbl", program), ("BROKEN.cpy", broken)]);
    let (document, errors, code) = run(&f.0, &["run", "--json", "--preprocess", "-I", ".", "M.cbl"]);
    assert_eq!((errors.as_str(), code), ("", Some(1)), "{document}");
    assert_eq!((&document["end"], &document["exit"]), (&json!("not-run"), &json!(1)));
    let d = document["diagnostics"].as_array().unwrap();
    assert!(d.iter().all(|x| x["id"] == ids::RUN_NOT_EXECUTABLE), "{document}");
    let in_copy: Vec<&Value> = d.iter().filter(|x| x["position"]["file"] == "BROKEN.cpy").collect();
    assert_eq!(in_copy.len(), 2, "{document}");
    for x in &in_copy {
        assert_eq!(x["position"]["copy"], json!([{ "file": "M.cbl", "line": 5, "column": 12 }]), "{document}");
    }
    let not_understood = in_copy.iter().find(|x| x["text"].as_str().is_some_and(|t| t.starts_with("not understood"))).unwrap_or_else(|| panic!("{document}"));
    assert_eq!((&not_understood["position"]["line"], &not_understood["position"]["column"]), (&json!(4), &json!(15)), "{document}");
}

/// Pro*COBOL: check reports a WHENEVER ... DO PERFORM or GOTO whose paragraph the program does not have,
/// where a statement in its scope uses it, as the run refuses it: an error with the ID
/// check.names.no-procedure at the label, with the same text (Pro*COBOL Programmer's Guide 26,
/// GUID-CA276F71, GUID-3BA38460; COBCH0348, Visual COBOL 12.0 Messages, ovb1742952362934). Without such
/// a statement there is no PERFORM (12.2, 8-14), and nothing is reported.
#[test]
fn check_a_whenever_of_pro_cobol_without_its_paragraph() {
    let program = |action: &str, rest: &str| {
        format!(
            "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       PROCEDURE DIVISION.\n           EXEC SQL WHENEVER SQLERROR {action} SEC-X END-EXEC.\n{rest}           STOP RUN.\n"
        )
    };
    let commit = "           EXEC SQL COMMIT END-EXEC.\n";
    let missing = |document: &Value| -> Vec<Value> {
        document["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == ids::NAMES_NO_PROCEDURE).cloned().collect()
    };
    for (action, performs, column) in [("DO PERFORM", true, 50), ("GOTO", false, 44), ("GO TO", false, 45)] {
        // The label SEC-X, to its last character.
        let end = column + 4;
        let f = Folder::new("whenever-missing", &[("P.cob", program(action, commit).as_str())]);
        let (document, errors, code) = run(&f.0, &["check", "--json", "--preprocess", "--sql", "oracle", "P.cob"]);
        assert_eq!((errors.as_str(), code), ("", Some(1)), "{document}");
        let text = cobaltite_semantics::pro_cobol::missing_whenever_target("SEC-X", performs);
        let position = json!({ "file": "P.cob", "line": 4, "column": column, "end_line": 4, "end_column": end, "copy": [] });
        let expected = json!([{ "severity": "error", "kind": "problem", "id": ids::NAMES_NO_PROCEDURE, "text": text, "position": position }]);
        assert_eq!(Value::Array(missing(&document)), expected, "{document}");
        // With the paragraph, and without a statement in the scope, there is nothing to report.
        let with = format!("{}       SEC-X.\n           DISPLAY 'X'.\n", program(action, commit));
        let g = Folder::new("whenever-there", &[("P.cob", with.as_str())]);
        assert_eq!(missing(&run(&g.0, &["check", "--json", "--preprocess", "--sql", "oracle", "P.cob"]).0), Vec::<Value>::new());
        let h = Folder::new("whenever-unused", &[("P.cob", program(action, "").as_str())]);
        assert_eq!(missing(&run(&h.0, &["check", "--json", "--preprocess", "--sql", "oracle", "P.cob"]).0), Vec::<Value>::new());
    }
}
