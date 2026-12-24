//! A source whose lines end in CR LF and in LF alike, as a file edited on Windows and on UNIX, or
//! with a CR which ends no line (T0411); the search: docs/evidence/README.md, "The line endings of a
//! source".
//! - GnuCOBOL 3.2, measured, ends a line at each LF, with a CR before it or not, and at no lone CR:
//!   the rule for GC.
//! - Micro Focus: under SOURCEFORMAT"TERMINAL" a line ends at a CR or a new-line (GUID-69AC447D), so
//!   such a file is no point there (that format is refused as not read, HRCDRHCDIR63). In the other
//!   formats no page speaks: the point USR001, refused by default; with `unguaranteed` a lone CR ends a
//!   line too, as on that page.
//! - The other dialects (ISO/IEC FCD 1989:2001, 6 rule 1c, leaves lines to the implementor): the point
//!   USR002, refused by default, read as GnuCOBOL does with `unguaranteed`.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{json, Value};

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str, file: &str, text: &[u8]) -> Folder {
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

fn cobaltite_with(folder: &Path, args: &[&str], endings: Option<&str>) -> (Option<i32>, String, String) {
    let mut command = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
    command.current_dir(folder).args(args).env_remove("COBALTITE_LINE_ENDINGS").env_remove("COBALTITE_LINE_ENDINGS_STICKY");
    if let Some(e) = endings {
        command.env("COBALTITE_LINE_ENDINGS", e);
    }
    let out = command.output().unwrap();
    (out.status.code(), String::from_utf8_lossy(&out.stdout).into_owned(), String::from_utf8_lossy(&out.stderr).into_owned())
}

fn cobaltite(folder: &Path, args: &[&str]) -> (Option<i32>, String, String) {
    cobaltite_with(folder, args, None)
}

fn document(out: &str) -> Value {
    serde_json::from_str(out).unwrap_or_else(|e| panic!("{e}: {out}"))
}

fn with_id<'a>(document: &'a Value, id: &str) -> Vec<&'a Value> {
    document["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == id).collect()
}

/// Line 4, a comment line, ends in a lone LF, the first ending which is not that of line 1;
/// line 6 is a comment line with a lone CR at column 18 and text after it, so `DISPLAY "HIDDEN"`
/// is still comment; line 7 ends in a lone LF. `last` is line 8.
const COMMENT: &str = "      * A COMMENT LINE ENDED BY A LONE LF";

fn program(last: &str) -> String {
    [
        ("       IDENTIFICATION DIVISION.", "\r\n"),
        ("       PROGRAM-ID. MIX.", "\r\n"),
        ("       PROCEDURE DIVISION.", "\r\n"),
        (COMMENT, "\n"),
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

const UNDEFINED: &str = "           MOVE UNDEFINED-ONE TO UNDEFINED-TWO.";
const CALL: &str = "           CALL \"NOT-THERE\".";

const MF: &[&str] = &["--dialect", "MF"];

/// By default, MF (USR001) and the IBM dialect (USR002): check tells the point as an error at the first
/// other ending, and run executes nothing.
#[test]
fn mixed_endings_are_refused_by_default_usr001_usr002() {
    let f = Folder::new("refused", "MIX.cbl", program(CALL).as_bytes());
    let column = COMMENT.len() as i64 + 1;
    for (dialect, code_of, name) in [(&[][..], "USR002", "unspecified.source.mixed-line-endings-other"), (MF, "USR001", "unspecified.source.mixed-line-endings")] {
        let (code, out, err) = cobaltite(&f.0, &[&["check"][..], dialect, &["MIX.cbl"]].concat());
        assert_eq!(code, Some(1), "{dialect:?}: {out}{err}");
        assert!(format!("{out}{err}").contains(&format!("MIX.cbl:4:{column}: a source with lines which do not all end in the same way, from here on ({code_of} ")), "{dialect:?}: {out}{err}");
        let (code, out, err) = cobaltite(&f.0, &[&["check", "--json"][..], dialect, &["MIX.cbl"]].concat());
        assert_eq!((code, err.as_str()), (Some(1), ""), "{dialect:?}: {out}");
        let d = document(&out);
        let refused = with_id(&d, code_of);
        assert_eq!(refused.len(), 1, "{dialect:?}: {d}");
        assert_eq!((&refused[0]["severity"], &refused[0]["kind"], &refused[0]["level"]), (&json!("error"), &json!("unspecified"), &json!("refuse")), "{d}");
        assert_eq!(refused[0]["position"], json!({ "file": "MIX.cbl", "line": 4, "column": column, "copy": [] }), "{d}");
        // Refused, the file is not read, so its lone CR gets no warning of its own.
        assert!(with_id(&d, "check.source.lone-cr").is_empty(), "{d}");
        let (code, out, err) = cobaltite(&f.0, &[&["run"][..], dialect, &["MIX.cbl"]].concat());
        assert_eq!((code, out.as_str()), (Some(1), ""), "{dialect:?}: {err}");
        assert!(err.contains(&format!("({code_of} {name}, unknown:")), "{dialect:?}: {err}");
        let (code, out, err) = cobaltite(&f.0, &[&["run", "--json"][..], dialect, &["MIX.cbl"]].concat());
        assert_eq!((code, err.as_str()), (Some(1), ""), "{dialect:?}: {out}");
        let d = document(&out);
        assert_eq!(with_id(&d, code_of).len(), 1, "{dialect:?}: {d}");
        assert_eq!((&d["end"], &d["output"], &d["failure"]), (&json!("not-run"), &json!(""), &Value::Null), "{d}");
    }
    // A lone CR alone is the point too, at its place.
    let lone = "       IDENTIFICATION DIVISION.\r\n       PROGRAM-ID. CR.\r\n      * A\r B\r\n       PROCEDURE DIVISION.\r\n           STOP RUN.\r\n";
    let f = Folder::new("lone", "CR.cbl", lone.as_bytes());
    for (dialect, code_of) in [(&[][..], "USR002"), (MF, "USR001")] {
        let (code, out, err) = cobaltite(&f.0, &[&["check"][..], dialect, &["CR.cbl"]].concat());
        assert_eq!(code, Some(1), "{dialect:?}: {out}{err}");
        assert!(format!("{out}{err}").contains(&format!("CR.cbl:3:10: a source with a CR which ends no line, from here on ({code_of} ")), "{dialect:?}: {out}{err}");
    }
}

/// The diagnostics of a source read as GnuCOBOL reads it: an undefined name on line 8, where an editor
/// shows it, and the warning at the lone CR of line 6.
fn read_as_measured(f: &Folder, options: &[&str]) -> Value {
    let (code, out, err) = cobaltite(&f.0, &[&["check", "--json"][..], options, &["MIX.cbl"]].concat());
    assert_eq!((code, err.as_str()), (Some(1), ""), "{options:?}: {out}");
    let d = document(&out);
    let found: Vec<&Value> = d["diagnostics"].as_array().unwrap().iter().filter(|d| d["text"].as_str().unwrap().contains("UNDEFINED-ONE")).collect();
    assert_eq!(found.len(), 1, "{options:?}: {d}");
    assert_eq!(found[0]["position"], json!({ "file": "MIX.cbl", "line": 8, "column": 17, "end_line": 8, "end_column": 29, "copy": [] }), "{options:?}: {d}");
    let lone = with_id(&d, "check.source.lone-cr");
    assert_eq!(lone.len(), 1, "{options:?}: {d}");
    assert_eq!((&lone[0]["severity"], &lone[0]["position"]), (&json!("warning"), &json!({ "file": "MIX.cbl", "line": 6, "column": 18, "copy": [] })), "{d}");
    // No other error: the comment lines took no statement with them, nor gave one.
    assert!(d["diagnostics"].as_array().unwrap().iter().all(|d| d["severity"] != "error" || d["text"].as_str().unwrap().contains("UNDEFINED-")), "{options:?}: {d}");
    d
}

/// The run of such a source: A and B, not HIDDEN, and the failure on line 8.
fn runs_as_measured(f: &Folder, options: &[&str]) -> Value {
    let (code, out, err) = cobaltite(&f.0, &[&["run"][..], options, &["MIX.cbl"]].concat());
    assert_eq!((code, out.as_str()), (Some(3), "A\nB\n"), "{options:?}: {err}");
    assert!(err.contains("MIX.cbl:8:12"), "{options:?}: {err}");
    assert!(err.contains("MIX.cbl:6:18: warning: this CR ends no line"), "{options:?}: {err}");
    let (code, out, err) = cobaltite(&f.0, &[&["run", "--json"][..], options, &["MIX.cbl"]].concat());
    assert_eq!((code, err.as_str()), (Some(3), ""), "{options:?}: {out}");
    let d = document(&out);
    assert_eq!(d["output"], json!("A\nB\n"), "{options:?}: {d}");
    assert_eq!(d["failure"]["position"], json!({ "file": "MIX.cbl", "line": 8, "column": 12, "copy": [] }), "{options:?}: {d}");
    d
}

/// The IBM dialect with USR002 `unguaranteed`: read as GnuCOBOL does, with the warning of the point.
#[test]
fn mixed_endings_unguaranteed_usr002() {
    let check = Folder::new("unguaranteed-check", "MIX.cbl", program(UNDEFINED).as_bytes());
    let run = Folder::new("unguaranteed-run", "MIX.cbl", program(CALL).as_bytes());
    let options = ["--unspecified", "USR002=unguaranteed"];
    let d = read_as_measured(&check, &options);
    let point = with_id(&d, "USR002");
    assert_eq!(point.len(), 1, "{d}");
    assert_eq!((&point[0]["severity"], &point[0]["level"]), (&json!("warning"), &json!("unguaranteed")), "{d}");
    assert!(point[0]["text"].as_str().unwrap().contains("as GnuCOBOL 3.2 does (measured)"), "{d}");
    let d = runs_as_measured(&run, &options);
    assert_eq!(with_id(&d, "USR002").len(), 1, "{d}");
    // USR001 is that of Micro Focus: here it changes nothing.
    let (code, _, err) = cobaltite(&check.0, &["check", "--unspecified", "USR001=unguaranteed", "MIX.cbl"]);
    assert!(code == Some(1) && err.contains("(USR002 "), "{err}");
}

/// MF with USR001 `unguaranteed`: a lone CR ends a line too, as the page of SOURCEFORMAT"TERMINAL" says
/// of that format (GUID-69AC447D), so the DISPLAY after the CR of the comment line 6 is a line of its own,
/// line 7, and is executed; the lines after it are counted as an editor which ends a line at a CR counts
/// them. The warning of the point names the page; no CR is left that ends no line.
#[test]
fn micro_focus_unguaranteed_ends_lines_at_a_cr_usr001_guid_69ac447d() {
    let check = Folder::new("mf-check", "MIX.cbl", program(UNDEFINED).as_bytes());
    let run = Folder::new("mf-run", "MIX.cbl", program(CALL).as_bytes());
    let options = [MF, &["--unspecified", "USR001=unguaranteed"]].concat();
    let (code, out, err) = cobaltite(&check.0, &[&["check", "--json"][..], &options, &["MIX.cbl"]].concat());
    assert_eq!((code, err.as_str()), (Some(1), ""), "{out}");
    let d = document(&out);
    let found: Vec<&Value> = d["diagnostics"].as_array().unwrap().iter().filter(|d| d["text"].as_str().unwrap().contains("UNDEFINED-ONE")).collect();
    assert_eq!(found.len(), 1, "{d}");
    assert_eq!(found[0]["position"], json!({ "file": "MIX.cbl", "line": 9, "column": 17, "end_line": 9, "end_column": 29, "copy": [] }), "{d}");
    assert!(with_id(&d, "check.source.lone-cr").is_empty(), "{d}");
    let point = with_id(&d, "USR001");
    assert_eq!(point.len(), 1, "{d}");
    assert_eq!((&point[0]["severity"], &point[0]["level"]), (&json!("warning"), &json!("unguaranteed")), "{d}");
    assert!(point[0]["text"].as_str().unwrap().contains("GUID-69AC447D"), "{d}");
    assert!(d["diagnostics"].as_array().unwrap().iter().all(|d| d["severity"] != "error" || d["text"].as_str().unwrap().contains("UNDEFINED-")), "{d}");
    let (code, out, err) = cobaltite(&run.0, &[&["run"][..], &options, &["MIX.cbl"]].concat());
    assert_eq!((code, out.as_str()), (Some(3), "A\nHIDDEN\nB\n"), "{err}");
    assert!(err.contains("MIX.cbl:9:12"), "{err}");
    let (code, out, err) = cobaltite(&run.0, &[&["run", "--json"][..], &options, &["MIX.cbl"]].concat());
    assert_eq!((code, err.as_str()), (Some(3), ""), "{out}");
    let d = document(&out);
    assert_eq!(d["failure"]["position"], json!({ "file": "MIX.cbl", "line": 9, "column": 12, "copy": [] }), "{d}");
    assert_eq!(with_id(&d, "USR001").len(), 1, "{d}");
    // A file of CRs only ends all its lines alike: no point.
    let cr = Folder::new("mf-cr", "CR.cbl", b"       IDENTIFICATION DIVISION.\r       PROGRAM-ID. CR.\r       PROCEDURE DIVISION.\r           DISPLAY \"C\".\r           STOP RUN.\r");
    let (code, out, err) = cobaltite(&cr.0, &[&["run", "--json"][..], &options, &["CR.cbl"]].concat());
    assert_eq!((code, err.as_str()), (Some(0), ""), "{out}");
    let d = document(&out);
    assert_eq!(d["output"], json!("C\n"), "{d}");
    assert!(with_id(&d, "USR001").is_empty(), "{d}");
}

/// MF, SOURCEFORMAT"TERMINAL": its lines end at a CR or a new-line (GUID-69AC447D), so a lone CR is no
/// point USR001; the format is refused as it is not read here (HRCDRHCDIR63): check tells that as
/// an unsupported feature, and run executes nothing.
#[test]
fn terminal_format_ends_lines_at_a_cr_guid_69ac447d() {
    let text = "      $SET SOURCEFORMAT\"TERMINAL\"\r\n       IDENTIFICATION DIVISION.\r\n       PROGRAM-ID. T.\r\n      * A\r B\r\n       PROCEDURE DIVISION.\r\n           DISPLAY \"T\".\r\n           STOP RUN.\r\n";
    let f = Folder::new("terminal", "T.cbl", text.as_bytes());
    let refused = "as only the formats FIXED, FREE and VARIABLE are read here (HRCDRHCDIR63)";
    let (code, out, err) = cobaltite(&f.0, &["check", "--json", "--dialect", "MF", "T.cbl"]);
    assert_eq!((code, err.as_str()), (Some(0), ""), "{out}");
    let d = document(&out);
    assert!(with_id(&d, "USR001").is_empty() && with_id(&d, "check.source.lone-cr").is_empty(), "{d}");
    assert!(d["diagnostics"].as_array().unwrap().iter().any(|d| d["id"] == "check.unsupported.feature" && d["text"].as_str().unwrap().contains(refused)), "{d}");
    let (code, out, err) = cobaltite(&f.0, &["run", "--dialect", "MF", "T.cbl"]);
    assert!(code != Some(0) && out.is_empty() && err.contains(refused) && !err.contains("USR001"), "{code:?} {out} {err}");
}

/// GnuCOBOL: the reading is the rule, measured with cobc 3.2, so no point is told.
#[test]
fn gnucobol_reads_mixed_endings_as_measured() {
    let check = Folder::new("gc-check", "MIX.cbl", program(UNDEFINED).as_bytes());
    let run = Folder::new("gc-run", "MIX.cbl", program(CALL).as_bytes());
    let none = |d: &Value| with_id(d, "USR001").is_empty() && with_id(d, "USR002").is_empty();
    let d = read_as_measured(&check, &["--dialect", "GC"]);
    assert!(none(&d), "{d}");
    let d = runs_as_measured(&run, &["--dialect", "GC"]);
    assert!(none(&d), "{d}");
}

/// A copybook is read the same way: refused by default at its first other ending; with `unguaranteed` the
/// undefined name on its third line, after a line which ends in a lone LF, is told there, with the COPY
/// statement it came through (USR002; under MF see T0417).
#[test]
fn a_copybook_with_mixed_endings_usr002() {
    let main = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. MAIN.\n       PROCEDURE DIVISION.\n           COPY MIXC.\n           STOP RUN.\n";
    let f = Folder::new("copy", "MAIN.cbl", main.as_bytes());
    std::fs::write(f.0.join("MIXC.cpy"), "      * FIRST\r\n      * SECOND\n           MOVE UNDEFINED-ONE TO UNDEFINED-TWO.\r\n").unwrap();
    let (code, out, err) = cobaltite(&f.0, &["check", "--json", "--preprocess", "MAIN.cbl"]);
    assert_eq!((code, err.as_str()), (Some(1), ""), "{out}");
    let d = document(&out);
    let refused = with_id(&d, "USR002");
    assert_eq!(refused.len(), 1, "{d}");
    assert_eq!(refused[0]["position"], json!({ "file": "MIXC.cpy", "line": 2, "column": 15, "copy": [] }), "{d}");
    let (code, out, err) = cobaltite(&f.0, &["check", "--json", "--preprocess", "--unspecified", "USR002=unguaranteed", "MAIN.cbl"]);
    assert_eq!((code, err.as_str()), (Some(1), ""), "{out}");
    let d = document(&out);
    let found: Vec<&Value> = d["diagnostics"].as_array().unwrap().iter().filter(|d| d["text"].as_str().unwrap().contains("UNDEFINED-ONE")).collect();
    assert_eq!(found.len(), 1, "{d}");
    let copy = json!([{ "file": "MAIN.cbl", "line": 4, "column": 12 }]);
    assert_eq!(found[0]["position"], json!({ "file": "MIXC.cpy", "line": 3, "column": 17, "end_line": 3, "end_column": 29, "copy": copy }), "{d}");
}

/// The places of bytes which are no character of the encoding count lines with the line endings of
/// COBALTITE_LINE_ENDINGS, as the tokens do: with CR alone, X'FF' in the comment of line 4 is told there.
#[test]
fn bad_bytes_follow_cobaltite_line_endings() {
    let text = b"       IDENTIFICATION DIVISION.\r       PROGRAM-ID. CR.\r       PROCEDURE DIVISION.\r      * \xff\r           STOP RUN.\r";
    let f = Folder::new("bad-bytes", "CR.cbl", text);
    let (code, out, err) = cobaltite_with(&f.0, &["check", "--json", "CR.cbl"], Some("13"));
    assert_eq!((code, err.as_str()), (Some(0), ""), "{out}");
    let d = document(&out);
    let bad = with_id(&d, "check.encoding.bytes");
    assert_eq!(bad.len(), 1, "{d}");
    assert_eq!((&bad[0]["position"]["line"], &bad[0]["position"]["column"]), (&json!(4), &json!(9)), "{d}");
    // All its lines end alike, in the endings given, so it is no point.
    assert!(with_id(&d, "USR001").is_empty() && with_id(&d, "USR002").is_empty(), "{d}");
}
