//! A source whose lines end in CR LF and in LF alike, as a file edited on Windows and on UNIX
//! (T0411): each LF ends a line, with a CR before it or not, and a lone CR ends none. So the
//! lines of check, run and --json are those of an editor, and a comment line keeps to itself.
//! - ISO/IEC FCD 1989:2001, 6 Reference format, rule 1c: the implementor specifies the meaning of
//!   lines.
//! - Micro Focus: LF is the record terminator "on all environments" by default; CR alone was one
//!   on DOS and Windows only before V3.1 (Server Express 4.0 SP2 classic/fhcnfg.htm, 6.3.1 L2;
//!   Object COBOL 4.1 fhmisc.htm, 12.2.2); line sequential files are for "source or text files",
//!   and those of UNIX and Windows are read on either (Server Express 4.0 SP2 classic/fhfile.htm).
//! - GnuCOBOL 3.2, measured: the same lines, a lone CR inside a comment line takes the rest of
//!   the line into the comment.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{json, Value};

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str, file: &str, text: &str) -> Folder {
        let f = Folder(std::env::temp_dir().join(format!("cobaltite-line-endings-{name}-{}", std::process::id())));
        let _ = std::fs::remove_dir_all(&f.0);
        std::fs::create_dir_all(&f.0).unwrap();
        std::fs::write(f.0.join(file), text).unwrap();
        f
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn cobaltite(folder: &Path, args: &[&str]) -> (Option<i32>, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).current_dir(folder).args(args).env_remove("COBALTITE_LINE_ENDINGS").env_remove("COBALTITE_LINE_ENDINGS_STICKY").output().unwrap();
    (out.status.code(), String::from_utf8_lossy(&out.stdout).into_owned(), String::from_utf8_lossy(&out.stderr).into_owned())
}

/// Lines 1 to 9 with their endings: line 4, a comment line, ends in a lone LF; line 6 is a comment
/// line with a lone CR inside, so `DISPLAY "HIDDEN"` is still comment; line 7 ends in a lone LF.
/// `last` is line 8.
fn program(last: &str) -> String {
    [
        ("       IDENTIFICATION DIVISION.", "\r\n"),
        ("       PROGRAM-ID. MIX.", "\r\n"),
        ("       PROCEDURE DIVISION.", "\r\n"),
        ("      * A COMMENT LINE ENDED BY A LONE LF", "\n"),
        ("           DISPLAY \"A\".", "\r\n"),
        ("      * A LONE CR\r           DISPLAY \"HIDDEN\".", "\r\n"),
        ("           DISPLAY \"B\".", "\n"),
        (last, "\r\n"),
        ("           STOP RUN.", "\r\n"),
    ]
    .iter()
    .map(|(line, end)| format!("{line}{end}"))
    .collect()
}

const DIALECTS: [&[&str]; 2] = [&[], &["--dialect", "MF"]];

/// check and check --json tell an undefined name on line 8, where an editor shows it.
#[test]
fn check_tells_the_lines_of_a_mixed_file_fhcnfg_l2() {
    let f = Folder::new("check", "MIX.cbl", &program("           MOVE UNDEFINED-ONE TO UNDEFINED-TWO."));
    for dialect in DIALECTS {
        let (code, out, err) = cobaltite(&f.0, &[&["check"][..], dialect, &["MIX.cbl"]].concat());
        assert_eq!(code, Some(1), "{dialect:?}: {out}{err}");
        assert!(format!("{out}{err}").contains("MIX.cbl:8:17:"), "{dialect:?}: {out}{err}");
        let (code, out, err) = cobaltite(&f.0, &[&["check", "--json"][..], dialect, &["MIX.cbl"]].concat());
        assert_eq!((code, err.as_str()), (Some(1), ""), "{dialect:?}: {out}");
        let document: Value = serde_json::from_str(&out).unwrap();
        let found: Vec<&Value> = document["diagnostics"].as_array().unwrap().iter().filter(|d| d["text"].as_str().unwrap().contains("UNDEFINED-ONE")).collect();
        assert_eq!(found.len(), 1, "{dialect:?}: {document}");
        assert_eq!(found[0]["position"], json!({ "file": "MIX.cbl", "line": 8, "column": 17, "end_line": 8, "end_column": 29, "copy": [] }), "{dialect:?}: {document}");
        // No other problem: the comment lines took no statement with them, nor gave one.
        assert!(document["diagnostics"].as_array().unwrap().iter().all(|d| d["severity"] != "error" || d["text"].as_str().unwrap().contains("UNDEFINED-")), "{dialect:?}: {document}");
    }
}

/// run displays A and B, not HIDDEN, and tells its failure on line 8, as run --json does.
#[test]
fn run_keeps_the_lines_and_comments_of_a_mixed_file_fhcnfg_l2() {
    let f = Folder::new("run", "MIX.cbl", &program("           CALL \"NOT-THERE\"."));
    for dialect in DIALECTS {
        let (code, out, err) = cobaltite(&f.0, &[&["run"][..], dialect, &["MIX.cbl"]].concat());
        assert_eq!((code, out.as_str()), (Some(3), "A\nB\n"), "{dialect:?}: {err}");
        assert!(err.contains("MIX.cbl:8:12"), "{dialect:?}: {err}");
        let (code, out, err) = cobaltite(&f.0, &[&["run", "--json"][..], dialect, &["MIX.cbl"]].concat());
        assert_eq!((code, err.as_str()), (Some(3), ""), "{dialect:?}: {out}");
        let document: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(document["output"], json!("A\nB\n"), "{dialect:?}: {document}");
        assert_eq!(document["failure"]["position"], json!({ "file": "MIX.cbl", "line": 8, "column": 12, "copy": [] }), "{dialect:?}: {document}");
    }
}

/// A copybook is read the same way: the undefined name on its third line, after a line which ends
/// in a lone LF, is told there, with the COPY statement it came through.
#[test]
fn a_copybook_with_mixed_endings_fhcnfg_l2() {
    let main = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. MAIN.\n       PROCEDURE DIVISION.\n           COPY MIXC.\n           STOP RUN.\n";
    let f = Folder::new("copy", "MAIN.cbl", main);
    std::fs::write(f.0.join("MIXC.cpy"), "      * FIRST\r\n      * SECOND\n           MOVE UNDEFINED-ONE TO UNDEFINED-TWO.\r\n").unwrap();
    let (code, out, err) = cobaltite(&f.0, &["check", "--json", "--preprocess", "MAIN.cbl"]);
    assert_eq!((code, err.as_str()), (Some(1), ""), "{out}");
    let document: Value = serde_json::from_str(&out).unwrap();
    let found: Vec<&Value> = document["diagnostics"].as_array().unwrap().iter().filter(|d| d["text"].as_str().unwrap().contains("UNDEFINED-ONE")).collect();
    assert_eq!(found.len(), 1, "{document}");
    let copy = json!([{ "file": "MAIN.cbl", "line": 4, "column": 12 }]);
    assert_eq!(found[0]["position"], json!({ "file": "MIXC.cpy", "line": 3, "column": 17, "end_line": 3, "end_column": 29, "copy": copy }), "{document}");
}
