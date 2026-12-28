//! Copybooks in an encoding of their own, which an `[[override]]` of a `cobaltite.toml` gives them by their
//! own paths (docs/using/input/README.md, "The encoding of the source"), and `--encoding` against the encoding of a project.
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
    // The documents have it for each file, in the order of their names, whichever was read first (docs/using/json.md).
    let texts = |d: &Value| -> Vec<String> {
        let told = d["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == "check.encoding.environment-disagrees");
        told.map(|d| {
            assert!(d["position"].is_null() && d["severity"] == "warning" && d["kind"] == "uncertain", "{d}");
            d["text"].as_str().unwrap().to_string()
        })
        .collect()
    };
    let is_of = |text: &str, name: &str| text.contains(&format!("{name} is read in Shift_JIS, the encoding which")) && text.ends_with("not in EUC-JP of COBALTITE_ENCODING");
    for args in [&check[..], &["lint", "--json", "--project", ".", "P.cbl", "Q.cbl"]] {
        let (d, errors) = json(args, Some("EUC-JP"));
        let told = texts(&d);
        assert!(told.len() == 2 && is_of(&told[0], "P.cbl") && is_of(&told[1], "Q.cbl"), "{args:?} {told:?}");
        assert_eq!(errors.matches("COBALTITE_ENCODING").count(), 1, "{errors}");
    }
    let suite = "       identification division.\n       program-id. S.\n       procedure division.\n           goback.\n       entry \"MFUT_One\".\n           goback returning 0.\n";
    std::fs::write(f.0.join("S.cbl"), suite).unwrap();
    std::fs::write(f.0.join("cobaltite.toml"), "[source]\nformat = \"fixed\"\ndialect = \"mf\"\nencoding = \"Shift_JIS\"\n").unwrap();
    for (args, name) in [
        (&["run", "--json", "--project", ".", "P.cbl"][..], "P.cbl"),
        (&["test", "--json", "--project", ".", "-report:noprintfile", "S.cbl"], "S.cbl"),
    ] {
        let (d, errors) = json(args, Some("EUC-JP"));
        let told = texts(&d);
        assert!(told.len() == 1 && is_of(&told[0], name), "{args:?} {told:?} {errors}");
        assert_eq!(errors.matches("COBALTITE_ENCODING").count(), 1, "{errors}");
    }
    // The same encoding by another label is not told, nor is one where the cobaltite.toml gives none.
    let (_, errors) = json(&check, Some("sjis"));
    assert!(!errors.contains("COBALTITE_ENCODING"), "{errors}");
    std::fs::write(f.0.join("cobaltite.toml"), "[source]\nformat = \"fixed\"\n").unwrap();
    let (d, errors) = json(&check, Some("Shift_JIS"));
    assert_eq!(bad_bytes(&d), 0, "{d}");
    assert!(!errors.contains("COBALTITE_ENCODING"), "{errors}");
}

const MARK: &[u8] = b"\xEF\xBB\xBF";

/// What a file whose byte order mark makes it UTF-8 under a program of another encoding is told.
const MARKED: &str = "not supported when executing: characters other than ASCII in a file which is read in UTF-8, by its byte order mark";

/// A copybook which begins with the byte order mark of UTF-8, under a program in Shift_JIS without any `[[override]]`:
/// the mark overrides SOURCE-ENCODING for its file (GUID-8D8BB85B of Visual COBOL 11.0, eY4vVVGe4sV0CftO_viVtA of
/// 12.0), so that it is read in UTF-8, with the columns of its bytes there, as a copybook with an `[[override]]` of
/// UTF-8 is; with characters other than ASCII in program text it is not executed, only in a comment it runs.
#[test]
fn copybook_with_a_byte_order_mark_under_a_shift_jis_program_guid_8d8bb85b() {
    let f = Folder::new("bom-under-sjis", &[("P.cbl", PROGRAM.to_vec()), ("copy/BOOK.cpy", [MARK, &copybook_with_comment("UTF-8")].concat()), ("cobaltite.toml", project("Shift_JIS", None))]);
    let d = document(&f.0, &["run", "--json", "--project", ".", "P.cbl"]);
    assert_eq!(bad_bytes(&d), 0, "{d}");
    assert!(!texts(&d).iter().any(|(_, t)| t.contains(MARKED) || t.contains(OWN)), "{d}");
    assert!(d["output"].as_str().unwrap_or_default().contains("RAN"), "{d}");
    assert_eq!(d["exit"], json!(0), "{d}");
    // With the kanji in a literal: read in UTF-8 (no bad bytes), its columns bytes of UTF-8, beyond column 72.
    std::fs::write(f.0.join("copy/BOOK.cpy"), [MARK, &copybook_with_literal("UTF-8")].concat()).unwrap();
    let d = document(&f.0, &["check", "--json", "--project", ".", "P.cbl"]);
    assert_eq!(bad_bytes(&d), 0, "{d}");
    let all = texts(&d);
    let marked: Vec<_> = all.iter().filter(|(_, t)| t.contains(MARKED)).collect();
    assert_eq!(marked.len(), 1, "{d}");
    assert_eq!(marked[0].0, "warning", "{d}");
    assert!(marked[0].1.contains("while the program is read in Shift_JIS"), "{d}");
    assert!(all.iter().any(|(_, t)| t.contains("column 72") || t.contains("across")), "{d}");
    let d = document(&f.0, &["run", "--json", "--project", ".", "P.cbl"]);
    assert!(texts(&d).iter().any(|(s, t)| s == "error" && t.contains(MARKED)), "{d}");
    assert!(!d["output"].as_str().unwrap_or_default().contains("RAN"), "{d}");
    assert_ne!(d["exit"], json!(0), "{d}");
    // The mark beats an `[[override]]` of the copybook, the last word on its file.
    std::fs::write(f.0.join("cobaltite.toml"), project("Shift_JIS", Some("EUC-JP"))).unwrap();
    let d = document(&f.0, &["check", "--json", "--project", ".", "P.cbl"]);
    assert_eq!(bad_bytes(&d), 0, "{d}");
    assert!(texts(&d).iter().any(|(_, t)| t.contains(MARKED)), "{d}");
    // Under a program in UTF-8 the mark changes nothing, and the program runs.
    std::fs::write(f.0.join("cobaltite.toml"), project("UTF-8", None)).unwrap();
    std::fs::write(f.0.join("copy/BOOK.cpy"), [MARK, b"       01 B PIC X(6) VALUE '", "漢字".as_bytes(), b"'.\n"].concat()).unwrap();
    let d = document(&f.0, &["run", "--json", "--project", ".", "P.cbl"]);
    assert!(!texts(&d).iter().any(|(_, t)| t.contains(MARKED) || t.contains(OWN)), "{d}");
    assert!(d["output"].as_str().unwrap_or_default().contains("RAN"), "{d}");
}

/// The program file itself with the byte order mark of UTF-8 in a project in Shift_JIS: the mark overrides
/// SOURCE-ENCODING for it (GUID-8D8BB85B), so the program is read, checked and run in UTF-8, its literals UTF-8. Its
/// copybooks without the mark are still read in Shift_JIS, the encoding of the sources: with characters other than
/// ASCII in program text they are files of another encoding than the program (as with an `[[override]]`), refused
/// when executing; only in a comment, or with a mark of their own, they run. Bad bytes of the program are named as
/// bytes of UTF-8, by its mark, and COBALTITE_ENCODING is told against the mark.
#[test]
fn program_with_a_byte_order_mark_guid_8d8bb85b() {
    let program = |text: &str, copy: bool| {
        let copy = if copy { "       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n           COPY BOOK.\n" } else { "" };
        let lines = format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n      *漢字\n{copy}       PROCEDURE DIVISION.\n           DISPLAY '{text}'.\n           STOP RUN.\n");
        [MARK, lines.as_bytes()].concat()
    };
    let f = Folder::new("bom-program", &[("P.cbl", program("RAN漢字", false)), ("cobaltite.toml", project("Shift_JIS", None))]);
    let d = document(&f.0, &["check", "--json", "--project", ".", "P.cbl"]);
    assert_eq!(bad_bytes(&d), 0, "{d}");
    assert!(!texts(&d).iter().any(|(_, t)| t.contains(MARKED) || t.contains("not supported")), "{d}");
    let d = document(&f.0, &["run", "--json", "--project", ".", "P.cbl"]);
    assert!(d["output"].as_str().unwrap_or_default().contains("RAN漢字"), "{d}");
    assert_eq!(d["exit"], json!(0), "{d}");

    // A copybook without the mark, in Shift_JIS: only in a comment it runs, read in Shift_JIS (no bad bytes).
    let book = |text: &[u8]| [&b"      *"[..], text, b"\n       01 B PIC X VALUE 'B'.\n"].concat();
    std::fs::write(f.0.join("P.cbl"), program("RAN漢字", true)).unwrap();
    std::fs::create_dir_all(f.0.join("copy")).unwrap();
    std::fs::write(f.0.join("copy/BOOK.cpy"), book(&kanji("Shift_JIS")[..8])).unwrap();
    let d = document(&f.0, &["run", "--json", "--project", ".", "P.cbl"]);
    assert_eq!(bad_bytes(&d), 0, "{d}");
    assert!(d["output"].as_str().unwrap_or_default().contains("RAN漢字"), "{d}");
    // With the kanji of Shift_JIS in a literal it is not executed.
    std::fs::write(f.0.join("copy/BOOK.cpy"), copybook_with_literal("Shift_JIS")).unwrap();
    let sources = "not supported when executing: characters other than ASCII in a copybook which is read in Shift_JIS, the encoding of the sources, as it has no byte order mark, while the program is read in UTF-8";
    let d = document(&f.0, &["check", "--json", "--project", ".", "P.cbl"]);
    assert_eq!(bad_bytes(&d), 0, "{d}");
    assert!(texts(&d).iter().any(|(s, t)| s == "warning" && t.contains(sources)), "{d}");
    let d = document(&f.0, &["run", "--json", "--project", ".", "P.cbl"]);
    assert!(texts(&d).iter().any(|(s, t)| s == "error" && t.contains(sources)), "{d}");
    assert_ne!(d["exit"], json!(0), "{d}");
    // With a mark of its own the copybook is UTF-8 too, and the program runs.
    std::fs::write(f.0.join("copy/BOOK.cpy"), [MARK, b"       01 B PIC X(6) VALUE '", "漢字".as_bytes(), b"'.\n"].concat()).unwrap();
    let d = document(&f.0, &["run", "--json", "--project", ".", "P.cbl"]);
    assert!(!texts(&d).iter().any(|(_, t)| t.contains("not supported")), "{d}");
    assert!(d["output"].as_str().unwrap_or_default().contains("RAN漢字"), "{d}");

    // Bytes of the program which are no character of UTF-8, named by its mark.
    let mut bytes = program("RAN", false);
    let at = bytes.windows(2).position(|w| w == b"*\xE6").unwrap() + 1;
    bytes.insert(at, 0xFF);
    std::fs::write(f.0.join("P.cbl"), bytes).unwrap();
    let d = document(&f.0, &["check", "--json", "--project", ".", "P.cbl"]);
    assert_eq!(bad_bytes(&d), 1, "{d}");
    assert!(texts(&d).iter().any(|(_, t)| t.contains("bytes X'FF' are no character of UTF-8, the encoding of the file by its byte order mark (GUID-8D8BB85B)")), "{d}");

    // COBALTITE_ENCODING against the project names the mark.
    std::fs::write(f.0.join("P.cbl"), program("RAN", false)).unwrap();
    let (_, errors, _) = with_environment(&f.0, &["check", "--json", "--project", ".", "P.cbl"], Some("EUC-JP"));
    assert!(errors.contains("is read in UTF-8 by its byte order mark (GUID-8D8BB85B), and its copybooks without one in Shift_JIS") && errors.contains("not in EUC-JP of COBALTITE_ENCODING"), "{errors}");
}

/// A file which begins with the byte order mark of UTF-16 (X'FFFE', X'FEFF') would be UTF-16 for Micro Focus
/// (GUID-8D8BB85B); read in another encoding it is refused, naming the mark, not read as text which it is not.
#[test]
fn byte_order_mark_of_utf16_is_refused_guid_8d8bb85b() {
    for (mark, name) in [(&b"\xFF\xFE"[..], "UTF-16LE"), (&b"\xFE\xFF"[..], "UTF-16BE")] {
        let f = Folder::new("utf16-mark", &[("P.cbl", [mark, PROGRAM].concat()), ("copy/BOOK.cpy", b"       01 B PIC X.\n".to_vec()), ("cobaltite.toml", project("Shift_JIS", None))]);
        let (out, errors, code) = cobaltite(&f.0, &["check", "--project", ".", "P.cbl"]);
        assert_ne!(code, Some(0), "{out} {errors}");
        assert!(format!("{out}{errors}").contains(&format!("the byte order mark of {name}, which makes it {name} for Micro Focus")), "{out} {errors}");
    }
}

/// The currency string of Micro Focus has at most 32 bytes (HRLHLHPDF205), bytes of the encoding of the file it is
/// in: eleven kanji are 22 bytes of Shift_JIS and 33 of UTF-8. A copybook with the byte order mark of UTF-8 under a
/// program in Shift_JIS counts them in UTF-8 (GUID-8D8BB85B), and one with an `[[override]]` in its own encoding.
#[test]
fn currency_string_counts_bytes_of_its_file_hrlhlhpdf205_guid_8d8bb85b() {
    let eleven = "漢字漢字漢字漢字漢字漢";
    let sjis: Vec<u8> = eleven.chars().flat_map(|c| if c == '漢' { [0x8A, 0xBF] } else { [0x8E, 0x9A] }).collect();
    let book = |mark: &[u8], literal: &[u8]| [mark, b"       SPECIAL-NAMES.\n           CURRENCY SIGN IS\n               '", literal, b"'\n               WITH PICTURE SYMBOL '#'.\n"].concat();
    let program = b"       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       ENVIRONMENT DIVISION.\n       CONFIGURATION SECTION.\n           COPY BOOK.\n       PROCEDURE DIVISION.\n           STOP RUN.\n";
    let long = "can only have 32 bytes, by HRLHLHPDF205";
    let f = Folder::new("currency", &[("P.cbl", program.to_vec()), ("copy/BOOK.cpy", book(b"", &sjis)), ("cobaltite.toml", project("Shift_JIS", None))]);
    let check = |f: &Folder| texts(&document(&f.0, &["check", "--json", "--project", ".", "P.cbl"]));
    // In Shift_JIS, 22 bytes.
    let all = check(&f);
    assert!(!all.iter().any(|(_, t)| t.contains(long) || t.contains("no character")), "{all:?}");
    // With the mark, in UTF-8: 33 bytes.
    std::fs::write(f.0.join("copy/BOOK.cpy"), book(MARK, eleven.as_bytes())).unwrap();
    let all = check(&f);
    assert!(all.iter().any(|(_, t)| t.contains(long)), "{all:?}");
    // With an `[[override]]` of UTF-8, without the mark: 33 bytes too.
    std::fs::write(f.0.join("copy/BOOK.cpy"), book(b"", eleven.as_bytes())).unwrap();
    std::fs::write(f.0.join("cobaltite.toml"), project("Shift_JIS", Some("UTF-8"))).unwrap();
    let all = check(&f);
    assert!(all.iter().any(|(_, t)| t.contains(long)), "{all:?}");
    // And one of Shift_JIS under a program in UTF-8: 22 bytes.
    std::fs::write(f.0.join("copy/BOOK.cpy"), book(b"", &sjis)).unwrap();
    std::fs::write(f.0.join("cobaltite.toml"), project("UTF-8", Some("Shift_JIS"))).unwrap();
    let all = check(&f);
    assert!(!all.iter().any(|(_, t)| t.contains(long) || t.contains("no character")), "{all:?}");
}

/// A program file with the byte order mark of UTF-8 in a project in Shift_JIS is a program in UTF-8 (SOURCE-ENCODING
/// is overridden by the mark, GUID-8D8BB85B of Visual COBOL 11.0) also when it is translated to Java: its literals
/// are bytes of UTF-8, the six of 漢字, as `run` gives them (docs/using/input/README.md, "Byte order mark").
#[test]
fn program_with_a_byte_order_mark_in_java_guid_8d8bb85b() {
    if Command::new("javac").arg("-version").output().is_err() {
        return eprintln!("Skipped: javac is not on the PATH.");
    }
    let text = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 A PIC X(6) VALUE '漢字'.\n       PROCEDURE DIVISION.\n           DISPLAY A '|'.\n           DISPLAY '漢字'.\n           STOP RUN.\n";
    let f = Folder::new("bom-java", &[("P.cbl", [MARK, text.as_bytes()].concat()), ("cobaltite.toml", project("Shift_JIS", None))]);
    let expected = "漢字|\n漢字\n".as_bytes().to_vec();
    let without_cr = |b: &[u8]| b.iter().copied().filter(|&c| c != b'\r').collect::<Vec<u8>>();
    let run = Command::new(env!("CARGO_BIN_EXE_cobaltite")).current_dir(&f.0).env_remove("COBALTITE_ENCODING").args(["run", "--project", ".", "P.cbl"]).output().unwrap();
    assert_eq!(without_cr(&run.stdout), expected, "{}", String::from_utf8_lossy(&run.stderr));
    let (_, errors, code) = cobaltite(&f.0, &["java", "--project", ".", "-o", "java", "P.cbl"]);
    assert_eq!(code, Some(0), "{errors}");
    let folder = f.0.join("java");
    let sources: Vec<PathBuf> = std::fs::read_dir(&folder).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "java")).collect();
    let made = Command::new("javac").args(["-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", "-d"]).arg(&folder).args(&sources).output().unwrap();
    assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
    let java = Command::new("java").arg("-XX:-UsePerfData").arg("-cp").arg(&folder).arg("P").current_dir(&f.0).output().expect("java has to be on the PATH");
    assert_eq!(without_cr(&java.stdout), expected, "{}", String::from_utf8_lossy(&java.stderr));
}

/// COBALTITE_ENCODING with a label which is no encoding is refused at its source, naming the variable, as
/// `--encoding` with one is: before any file is read, for check and run, with and without a project, never read
/// as UTF-8 (T0308). A known label by it is still taken.
#[test]
fn an_unknown_cobaltite_encoding_is_refused_not_utf8() {
    let program = b"       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       PROCEDURE DIVISION.\n           DISPLAY 'OK'.\n           STOP RUN.\n";
    let f = Folder::new("unknown-environment", &[("P.cbl", program.to_vec())]);
    for args in [&["check", "P.cbl"][..], &["check", "--json", "P.cbl"], &["run", "P.cbl"], &["run", "--project", ".", "P.cbl"], &["check", "--project", ".", "P.cbl"]] {
        let (out, errors, code) = with_environment(&f.0, args, Some("bogus"));
        assert_eq!(code, Some(2), "{args:?}: {out} {errors}");
        assert_eq!(errors.trim(), "Unknown encoding in COBALTITE_ENCODING: bogus", "{args:?}");
        assert!(!out.contains("OK"), "{args:?}: {out}");
    }
    // --encoding is refused alike, by its own message.
    let (_, errors, code) = cobaltite(&f.0, &["check", "--encoding", "bogus", "P.cbl"]);
    assert_eq!(code, Some(2), "{errors}");
    assert!(errors.starts_with("Unknown encoding: bogus"), "{errors}");
    // A known one, and an empty one (none), run.
    for encoding in ["Shift_JIS", ""] {
        let (out, errors, code) = with_environment(&f.0, &["run", "P.cbl"], Some(encoding));
        assert_eq!((code, out.trim()), (Some(0), "OK"), "{encoding:?}: {errors}");
    }
}
