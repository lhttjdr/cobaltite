//! Bytes of a source or a copybook which are no character of the encoding (`--encoding`, or
//! `encoding` of the project), as `check --json`, `run --json` and the manifest of `analyze` tell
//! them (docs/using/input/README.md, "Encodings"; docs/using/json.md, `check.encoding.bytes`): a warning where the
//! parser has their U+FFFD, and an error which executes nothing when running.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{json, Value};

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str, files: &[(&str, Vec<u8>)]) -> Folder {
        let f = Folder(std::env::temp_dir().join(format!("cobaltite-bad-bytes-{name}-{}", std::process::id())));
        let _ = std::fs::remove_dir_all(&f.0);
        std::fs::create_dir_all(&f.0).unwrap();
        for (name, bytes) in files {
            std::fs::write(f.0.join(name), bytes).unwrap();
        }
        f
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn cobaltite(folder: &Path, args: &[&str]) -> (String, String, Option<i32>) {
    let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).current_dir(folder).args(args).output().unwrap();
    (String::from_utf8(out.stdout).unwrap(), String::from_utf8_lossy(&out.stderr).into_owned(), out.status.code())
}

fn document(folder: &Path, args: &[&str]) -> Value {
    let (out, errors, _) = cobaltite(folder, args);
    serde_json::from_str(&out).unwrap_or_else(|e| panic!("{e}: {out} {errors}"))
}

/// "漢字" in Shift_JIS: four bytes which are no character of UTF-8, each on its own.
const KANJI_SJIS: &[u8] = b"\x8A\xBF\x8E\x9A";

/// A program whose literal on line 5 has `value` from column 29 on, and which copies `copy` after it.
fn program(value: &[u8], copy: &str) -> Vec<u8> {
    let mut bytes = b"       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 A PIC X(4) VALUE '".to_vec();
    bytes.extend_from_slice(value);
    bytes.extend_from_slice(format!("'.\n{copy}       PROCEDURE DIVISION.\n           DISPLAY 'RAN'.\n           STOP RUN.\n").as_bytes());
    bytes
}

/// A copybook whose literal on line 1 has the first two bytes from column 29 on.
fn copybook() -> Vec<u8> {
    let mut bytes = b"       01 B PIC X(2) VALUE '".to_vec();
    bytes.extend_from_slice(&KANJI_SJIS[..2]);
    bytes.extend_from_slice(b"'.\n");
    bytes
}

/// The diagnostics of the bytes: severity, file, line, column and the hex of the bytes.
fn bad_bytes(document: &Value) -> Vec<(String, String, u64, u64, String)> {
    let all = document["diagnostics"].as_array().unwrap();
    let found = all.iter().filter(|d| d["id"] == "check.encoding.bytes");
    found
        .map(|d| {
            assert_eq!(d["kind"], "encoding", "{d}");
            let p = &d["position"];
            let hex = d["text"].as_str().unwrap().split('\'').nth(1).unwrap().to_string();
            (d["severity"].as_str().unwrap().into(), p["file"].as_str().unwrap().into(), p["line"].as_u64().unwrap(), p["column"].as_u64().unwrap(), hex)
        })
        .collect()
}

fn at(severity: &str, file: &str, line: u64, column: u64, hex: &str) -> (String, String, u64, u64, String) {
    (severity.into(), file.into(), line, column, hex.into())
}

#[test]
fn check_json_tells_the_bytes_of_the_source_and_its_copybooks() {
    let f = Folder::new("check", &[("P.cbl", program(KANJI_SJIS, "           COPY BOOK.\n")), ("BOOK.cpy", copybook())]);
    let d = document(&f.0, &["check", "--json", "--preprocess", "-I", ".", "P.cbl"]);
    let w = |file, line, column, hex| at("warning", file, line, column, hex);
    let expected = [w("P.cbl", 5, 29, "8A"), w("P.cbl", 5, 30, "BF"), w("P.cbl", 5, 31, "8E"), w("P.cbl", 5, 32, "9A"), w("BOOK.cpy", 1, 29, "8A"), w("BOOK.cpy", 1, 30, "BF")];
    assert_eq!(bad_bytes(&d), expected, "{d}");
    let text = d["diagnostics"].as_array().unwrap().iter().find(|d| d["id"] == "check.encoding.bytes").unwrap()["text"].clone();
    assert_eq!(text, json!("bytes X'8A' are no character of UTF-8, the encoding of the sources (--encoding, or `encoding` of the project)"));
    // Read as Shift_JIS, they are characters.
    let d = document(&f.0, &["check", "--json", "--preprocess", "-I", ".", "--encoding", "Shift_JIS", "P.cbl"]);
    assert_eq!(bad_bytes(&d), [], "{d}");
    // In a project too.
    std::fs::write(f.0.join("cobaltite.toml"), "[source]\nformat = \"fixed\"\n").unwrap();
    let d = document(&f.0, &["check", "--json", "--project", ".", "P.cbl"]);
    assert_eq!(bad_bytes(&d)[..4], expected[..4], "{d}");
}

#[test]
fn run_json_executes_nothing_with_such_bytes() {
    let f = Folder::new("run", &[("P.cbl", program(KANJI_SJIS, ""))]);
    for args in [&["run", "--json", "P.cbl"][..], &["run", "--json", "--project", ".", "P.cbl"]] {
        if args.contains(&"--project") {
            std::fs::write(f.0.join("cobaltite.toml"), "[source]\nformat = \"fixed\"\n").unwrap();
        }
        let d = document(&f.0, args);
        let e = |column, hex| at("error", "P.cbl", 5, column, hex);
        assert_eq!(bad_bytes(&d), [e(29, "8A"), e(30, "BF"), e(31, "8E"), e(32, "9A")], "{args:?} {d}");
        assert!(!d["output"].as_str().unwrap_or_default().contains("RAN"), "{args:?} {d}");
        assert_ne!(d["exit"], json!(0), "{args:?} {d}");
    }
}

/// The manifest of `analyze` has them for the unit, for the indexer (docs/ai/graph-export/README.md).
#[test]
fn analyze_tells_them_in_the_manifest() {
    let f = Folder::new("analyze", &[("P.cbl", program(KANJI_SJIS, "")), ("cobaltite.toml", b"[source]\nformat = \"fixed\"\n".to_vec())]);
    let (_, errors, code) = cobaltite(&f.0, &["analyze", "--project", ".", "-o", "out"]);
    assert_eq!(code, Some(0), "{errors}");
    let manifest: Value = serde_json::from_str(&std::fs::read_to_string(f.0.join("out/manifest.json")).unwrap()).unwrap();
    let bad = &manifest["units"]["P.cbl"]["bad_bytes"];
    let text = |hex: &str| format!("bytes X'{hex}' are no character of UTF-8, the encoding of the sources (--encoding, or `encoding` of the project)");
    assert_eq!(bad[0], json!({ "file": "P.cbl", "line": 5, "column": 29, "text": text("8A"), "in": "program" }), "{manifest}");
    assert_eq!(bad.as_array().map(Vec::len), Some(4), "{manifest}");
}

/// In a comment they cannot change what runs: `in` is `comment`, a warning also for `run`, which runs
/// the program; in program text `in` is `program` (the PM's decision of 2026-12-23).
#[test]
fn bytes_in_a_comment_are_a_warning_and_the_program_runs() {
    let mut source = b"       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n      *\xFF A COMMENT\n".to_vec();
    source.extend_from_slice(b"       PROCEDURE DIVISION.\n           DISPLAY 'RAN'. *> \xFF\n           STOP RUN.\n");
    let f = Folder::new("comment", &[("P.cbl", source)]);
    let d = document(&f.0, &["run", "--json", "P.cbl"]);
    let w = |line, column| at("warning", "P.cbl", line, column, "FF");
    assert_eq!(bad_bytes(&d), [w(3, 8), w(5, 30)], "{d}");
    let all = d["diagnostics"].as_array().unwrap();
    assert!(all.iter().filter(|d| d["id"] == "check.encoding.bytes").all(|d| d["in"] == "comment"), "{d}");
    assert!(d["output"].as_str().unwrap_or_default().contains("RAN"), "{d}");
    assert_eq!(d["exit"], json!(0), "{d}");
    let d = document(&f.0, &["check", "--json", "P.cbl"]);
    assert_eq!(bad_bytes(&d), [w(3, 8), w(5, 30)], "{d}");
    let f = Folder::new("program", &[("P.cbl", program(KANJI_SJIS, ""))]);
    let d = document(&f.0, &["check", "--json", "P.cbl"]);
    assert!(d["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == "check.encoding.bytes").all(|d| d["in"] == "program"), "{d}");
}
