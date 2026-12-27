//! A scan of a whole repository: `check` of the made up Pro*COBOL repository of
//! crates/cobaltite-parser/tests/common/corpus.rs, a small one. What it shows must not change
//! with the number of threads (`--jobs`), nor by work on how fast it is: `tests/scan/check.txt`
//! has it, with `<corpus>` for the folder. `COBALTITE_WRITE_SCAN=1` writes that file again, after
//! a change which is meant to change what `check` finds.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

#[path = "../../../crates/cobaltite-parser/tests/common/corpus.rs"]
mod corpus;

fn corpus(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cobaltite-scan-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    // Records as members of EXEC SQL INCLUDE, as Pro*COBOL reads host variables only there (GUID-0499C071), but one.
    corpus::write_corpus_with(&dir, 12, 600, true);
    // One with a copybook which is not there, among the others: its message comes in its place.
    let missing = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. MISSING.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n           COPY NOSUCH.\n       PROCEDURE DIVISION.\n           GOBACK.\n";
    std::fs::write(dir.join("PGM0005A.pco"), missing).unwrap();
    // By its canonical name, which is that of the positions: the folder for temporary files of Windows may be given by a
    // short one (`RUNNER~1`).
    PathBuf::from(&*cobaltite_core::sources::canonical_name(&dir))
}

fn check(dir: &Path, jobs: &str, json: bool) -> Output {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir).unwrap().flatten().map(|e| e.path()).filter(|p| p.is_file()).collect();
    files.sort();
    let mut command = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
    command.env_remove("ORACLE_HOME").args(["check", "--jobs", jobs]).args(json.then_some("--json")).args(["--dialect", "MF", "--sql", "oracle", "--preprocess", "-I"]).arg(dir.join("copy")).args(&files);
    command.output().unwrap()
}

fn shown(o: &Output, dir: &Path) -> String {
    let text = format!("exit {:?}\n---- stdout\n{}---- stderr\n{}", o.status.code(), String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
    text.replace(&dir.display().to_string(), "<corpus>").replace('\\', "/")
}

/// The same with one thread as with several, also more threads than files; and as before.
#[test]
fn check_of_a_repository_is_the_same_with_any_number_of_threads() {
    let dir = corpus("jobs");
    let one = shown(&check(&dir, "1", false), &dir);
    for jobs in ["4", "32"] {
        assert_eq!(shown(&check(&dir, jobs, false), &dir), one, "--jobs {jobs}");
    }
    let _ = std::fs::remove_dir_all(&dir);
    let expected = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/scan/check.txt");
    if std::env::var_os("COBALTITE_WRITE_SCAN").is_some() {
        std::fs::create_dir_all(expected.parent().unwrap()).unwrap();
        std::fs::write(&expected, &one).unwrap();
    }
    let expected = std::fs::read_to_string(&expected).unwrap().replace("\r\n", "\n");
    assert!(one == expected, "check of the corpus changed; COBALTITE_WRITE_SCAN=1 writes tests/scan/check.txt again:\n{}", first_difference(&one, &expected));
    assert!(one.contains("<corpus>/PGM0005A.pco: preprocessing: Missing copybook NOSUCH"), "{one}");
    // The one record of a COPY whose items the SQL uses (GUID-0499C071).
    assert!(one.contains("<corpus>/PGM0000.pco:401:29: uncertain: not supported: the host variable T0-ID, declared in a copybook of COPY (<corpus>/copy/REC04.cpy: line 3)"), "{one}");
}

/// As `--json`: one document for all files, the same with any number of threads.
#[test]
fn check_json_is_the_same_with_any_number_of_threads() {
    let dir = corpus("json");
    let one = check(&dir, "1", true);
    let document: serde_json::Value = serde_json::from_slice(&one.stdout).unwrap();
    assert_eq!(document["command"], "check");
    assert_eq!(document["files"].as_array().unwrap().len(), 13);
    assert!(document["diagnostics"].as_array().unwrap().iter().any(|d| d["kind"] == "preprocessing" && d["text"].as_str().is_some_and(|t| t.contains("Missing copybook NOSUCH"))), "{document}");
    assert!(document["diagnostics"].as_array().unwrap().iter().any(|d| d["kind"] == "remark"), "{document}");
    for jobs in ["4", "32"] {
        let other = check(&dir, jobs, true);
        assert_eq!(other.status.code(), one.status.code(), "--jobs {jobs}");
        assert_eq!(String::from_utf8_lossy(&other.stdout), String::from_utf8_lossy(&one.stdout), "--jobs {jobs}");
        assert!(other.stderr.is_empty(), "--jobs {jobs}: {}", String::from_utf8_lossy(&other.stderr));
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn jobs_are_at_least_one() {
    let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["check", "--jobs", "0", "x.cbl"]).output().unwrap();
    assert!(String::from_utf8_lossy(&o.stderr).contains("--jobs takes a number of files, at least 1: 0"), "{o:?}");
}

fn first_difference(got: &str, expected: &str) -> String {
    let at = got.lines().zip(expected.lines()).position(|(a, b)| a != b).unwrap_or(got.lines().count().min(expected.lines().count()));
    format!("line {}:\n  got      {:?}\n  expected {:?}", at + 1, got.lines().nth(at), expected.lines().nth(at))
}
