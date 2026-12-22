//! Copybooks in an encoding of their own, which an `[[override]]` of a `cobaltite.toml` gives them by their
//! own paths (docs/input.md, "The encoding of the source"), and `--encoding` against the encoding of a project.
//!
//! Micro Focus reads the files of a compilation in one SOURCE-ENCODING, which only a byte order mark of a file
//! overrides (GUID-8D8BB85B of Visual COBOL 11.0); no manual tells of a copybook in another encoding than its
//! program. So such a copybook is read, and its columns counted, in its own encoding, and a program whose
//! copybook of another encoding has characters other than ASCII in program text is not executed.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{json, Value};

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str, files: &[(&str, Vec<u8>)]) -> Folder {
        let f = Folder(std::env::temp_dir().join(format!("cobaltite-project-encoding-{name}-{}", std::process::id())));
        let _ = std::fs::remove_dir_all(&f.0);
        for (name, bytes) in files {
            let p = f.0.join(name);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, bytes).unwrap();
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
    with_environment(folder, args, None)
}

/// With COBALTITE_ENCODING set to `encoding`, else without it.
fn with_environment(folder: &Path, args: &[&str], encoding: Option<&str>) -> (String, String, Option<i32>) {
    let mut command = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
    command.current_dir(folder).args(args).env_remove("COBALTITE_ENCODING");
    if let Some(e) = encoding {
        command.env("COBALTITE_ENCODING", e);
    }
    let out = command.output().unwrap();
    (String::from_utf8_lossy(&out.stdout).into_owned(), String::from_utf8_lossy(&out.stderr).into_owned(), out.status.code())
}

fn document(folder: &Path, args: &[&str]) -> Value {
    let (out, errors, _) = cobaltite(folder, args);
    serde_json::from_str(&out).unwrap_or_else(|e| panic!("{e}: {out} {errors}"))
}

/// "漢字" ten times: 40 bytes in Shift_JIS, 60 in UTF-8.
fn kanji(encoding: &str) -> Vec<u8> {
    let text = "漢字".repeat(10);
    match encoding {
        "Shift_JIS" => b"\x8A\xBF\x8E\x9A".repeat(10),
        _ => text.into_bytes(),
    }
}

/// A copybook whose literal has the kanji from column 30 on: up to column 71 in Shift_JIS, beyond 72 in UTF-8.
fn copybook_with_literal(encoding: &str) -> Vec<u8> {
    let mut bytes = b"       01 B PIC X(40) VALUE '".to_vec();
    bytes.extend_from_slice(&kanji(encoding));
    bytes.extend_from_slice(b"'.\n");
    bytes
}

/// A copybook with the kanji only in a comment line.
fn copybook_with_comment(encoding: &str) -> Vec<u8> {
    let mut bytes = b"      *".to_vec();
    bytes.extend_from_slice(&kanji(encoding)[..kanji(encoding).len() / 5]);
    bytes.extend_from_slice(b"\n       01 B PIC X VALUE 'B'.\n");
    bytes
}

const PROGRAM: &[u8] = b"       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n           COPY BOOK.\n       PROCEDURE DIVISION.\n           DISPLAY 'RAN'.\n           STOP RUN.\n";

fn project(program: &str, copybooks: Option<&str>) -> Vec<u8> {
    let mut text = format!("[source]\nformat = \"fixed\"\ndialect = \"mf\"\nencoding = \"{program}\"\n[copybooks]\nexpand = true\npaths = [\"copy\"]\n");
    if let Some(e) = copybooks {
        text.push_str(&format!("[[override]]\nfiles = \"copy/*.cpy\"\nencoding = \"{e}\"\n"));
    }
    text.into_bytes()
}

fn texts(d: &Value) -> Vec<(String, String)> {
    d["diagnostics"].as_array().unwrap().iter().map(|d| (d["severity"].as_str().unwrap_or_default().to_string(), d["text"].as_str().unwrap_or_default().to_string())).collect()
}

fn bad_bytes(d: &Value) -> usize {
    d["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == "check.encoding.bytes").count()
}

const OWN: &str = "not supported when executing: characters other than ASCII in a copybook which is read in";

/// A copybook in Shift_JIS under a program in UTF-8: read in Shift_JIS, with the columns of its bytes there,
/// so that its literal ends before column 72 (in UTF-8 it would run beyond it); not executed, as its literal
/// would be converted (GUID-8D8BB85B).
#[test]
fn shift_jis_copybook_under_a_utf8_program_guid_8d8bb85b() {
    let f = Folder::new("sjis-under-utf8", &[("P.cbl", PROGRAM.to_vec()), ("copy/BOOK.cpy", copybook_with_literal("Shift_JIS")), ("cobaltite.toml", project("UTF-8", Some("Shift_JIS")))]);
    let d = document(&f.0, &["check", "--json", "--project", ".", "P.cbl"]);
    assert_eq!(bad_bytes(&d), 0, "{d}");
    let all = texts(&d);
    assert!(!all.iter().any(|(_, t)| t.contains("column 72") || t.contains("across")), "{d}");
    let own: Vec<_> = all.iter().filter(|(_, t)| t.contains(OWN)).collect();
    assert_eq!(own.len(), 1, "{d}");
    assert_eq!(own[0].0, "warning", "{d}");
    assert!(own[0].1.contains("read in Shift_JIS") && own[0].1.contains("while the program is read in UTF-8"), "{d}");
    // Executed, it is refused.
    let d = document(&f.0, &["run", "--json", "--project", ".", "P.cbl"]);
    assert!(texts(&d).iter().any(|(s, t)| s == "error" && t.contains(OWN)), "{d}");
    assert!(!d["output"].as_str().unwrap_or_default().contains("RAN"), "{d}");
    assert_ne!(d["exit"], json!(0), "{d}");
    // Without the override it is read in UTF-8, where its bytes are no characters.
    std::fs::write(f.0.join("cobaltite.toml"), project("UTF-8", None)).unwrap();
    let d = document(&f.0, &["check", "--json", "--project", ".", "P.cbl"]);
    assert!(bad_bytes(&d) > 0, "{d}");
}

/// The reverse: a copybook in UTF-8 under a program in Shift_JIS. Characters other than ASCII only in a comment
/// line do not change what runs, and the program runs.
#[test]
fn utf8_copybook_under_a_shift_jis_program_guid_8d8bb85b() {
    let f = Folder::new("utf8-under-sjis", &[("P.cbl", PROGRAM.to_vec()), ("copy/BOOK.cpy", copybook_with_comment("UTF-8")), ("cobaltite.toml", project("Shift_JIS", Some("UTF-8")))]);
    let d = document(&f.0, &["run", "--json", "--project", ".", "P.cbl"]);
    assert_eq!(bad_bytes(&d), 0, "{d}");
    assert!(!texts(&d).iter().any(|(_, t)| t.contains(OWN)), "{d}");
    assert!(d["output"].as_str().unwrap_or_default().contains("RAN"), "{d}");
    assert_eq!(d["exit"], json!(0), "{d}");
    // Read in Shift_JIS, the UTF-8 of the comment has bytes which are no characters there.
    std::fs::write(f.0.join("cobaltite.toml"), project("Shift_JIS", None)).unwrap();
    let d = document(&f.0, &["check", "--json", "--project", ".", "P.cbl"]);
    assert!(bad_bytes(&d) > 0, "{d}");
    // With the kanji in a literal: its columns are bytes of UTF-8 (beyond column 72), and it is not executed.
    std::fs::write(f.0.join("copy/BOOK.cpy"), copybook_with_literal("UTF-8")).unwrap();
    std::fs::write(f.0.join("cobaltite.toml"), project("Shift_JIS", Some("UTF-8"))).unwrap();
    let d = document(&f.0, &["check", "--json", "--project", ".", "P.cbl"]);
    assert_eq!(bad_bytes(&d), 0, "{d}");
    assert!(texts(&d).iter().any(|(_, t)| t.contains(OWN) && t.contains("read in UTF-8") && t.contains("while the program is read in Shift_JIS")), "{d}");
    let d = document(&f.0, &["run", "--json", "--project", ".", "P.cbl"]);
    assert!(texts(&d).iter().any(|(s, t)| s == "error" && t.contains(OWN)), "{d}");
    assert_ne!(d["exit"], json!(0), "{d}");
}

/// A copybook in `sjis` of a program in `Shift_JIS`, the same encoding by another label: the copybook has no
/// encoding of its own, and the program runs.
#[test]
fn the_same_encoding_by_another_label() {
    let mut book = b"       01 B PIC X(4) VALUE '".to_vec();
    book.extend_from_slice(b"\x8A\xBF\x8E\x9A'.\n");
    let f = Folder::new("same-label", &[("P.cbl", PROGRAM.to_vec()), ("copy/BOOK.cpy", book), ("cobaltite.toml", project("Shift_JIS", Some("sjis")))]);
    let d = document(&f.0, &["run", "--json", "--project", ".", "P.cbl"]);
    assert!(!texts(&d).iter().any(|(_, t)| t.contains(OWN)), "{d}");
    assert!(d["output"].as_str().unwrap_or_default().contains("RAN"), "{d}");
}

/// COBALTITE_ENCODING against a project (`--encoding` is refused with `--project`): a `cobaltite.toml` which gives
/// the file an encoding keeps it, and the other one of COBALTITE_ENCODING is told once; without a
/// `cobaltite.toml`, whose encoding detect only guessed from the programs, COBALTITE_ENCODING is taken.
#[test]
fn cobaltite_encoding_and_the_encoding_of_the_project() {
    let mut book = b"       01 B PIC X(4) VALUE '".to_vec();
    book.extend_from_slice(b"\x8A\xBF\x8E\x9A'.\n");
    let program = b"       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n           COPY BOOK.\n       PROCEDURE DIVISION.\n           STOP RUN.\n";
    let f = Folder::new("environment", &[("P.cbl", program.to_vec()), ("Q.cbl", program.to_vec()), ("BOOK.cpy", book)]);
    let json = |args: &[&str], encoding| {
        let (out, errors, _) = with_environment(&f.0, args, encoding);
        (serde_json::from_str::<Value>(&out).unwrap_or_else(|e| panic!("{e}: {out} {errors}")), errors)
    };
    let check = ["check", "--json", "--project", ".", "P.cbl", "Q.cbl"];
    // No cobaltite.toml: the guess (UTF-8, from the programs, which are ASCII) gives way to COBALTITE_ENCODING.
    let (d, errors) = json(&check, Some("Shift_JIS"));
    assert_eq!(bad_bytes(&d), 0, "{d}");
    assert!(!errors.contains("COBALTITE_ENCODING"), "{errors}");
    let (d, _) = json(&check, None);
    assert!(bad_bytes(&d) > 0, "{d}");
    // A cobaltite.toml with Shift_JIS keeps it against EUC-JP, and says so once.
    std::fs::write(f.0.join("cobaltite.toml"), "[source]\nformat = \"fixed\"\nencoding = \"Shift_JIS\"\n").unwrap();
    let (d, errors) = json(&check, Some("EUC-JP"));
    assert_eq!(bad_bytes(&d), 0, "{d}");
    let told: Vec<&str> = errors.lines().filter(|l| l.starts_with("warning:") && l.contains("not in EUC-JP of COBALTITE_ENCODING")).collect();
    assert_eq!(told.len(), 1, "{errors}");
    assert!(told[0].contains("is read in Shift_JIS, the encoding which"), "{errors}");
    // The same encoding by another label is not told, nor is one where the cobaltite.toml gives none.
    let (_, errors) = json(&check, Some("sjis"));
    assert!(!errors.contains("COBALTITE_ENCODING"), "{errors}");
    std::fs::write(f.0.join("cobaltite.toml"), "[source]\nformat = \"fixed\"\n").unwrap();
    let (d, errors) = json(&check, Some("Shift_JIS"));
    assert_eq!(bad_bytes(&d), 0, "{d}");
    assert!(!errors.contains("COBALTITE_ENCODING"), "{errors}");
}
