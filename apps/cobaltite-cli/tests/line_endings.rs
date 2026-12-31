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

/// The exit status of a run-time error of Micro Focus (emrunt, 4.2.6 of Server Express 2.0).
const RUN_TIME_ERROR: i32 = if cfg!(windows) { 32 } else { 255 };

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
    assert_eq!((code, out.as_str()), (Some(RUN_TIME_ERROR), "A\nHIDDEN\nB\n"), "{err}");
    assert!(err.contains("MIX.cbl:9:12"), "{err}");
    let (code, out, err) = cobaltite(&run.0, &[&["run", "--json"][..], &options, &["MIX.cbl"]].concat());
    assert_eq!((code, err.as_str()), (Some(RUN_TIME_ERROR), ""), "{out}");
    let d = document(&out);
    assert_eq!(d["failure"]["position"], json!({ "file": "MIX.cbl", "line": 9, "column": 12, "copy": [] }), "{d}");
    assert_eq!(with_id(&d, "USR001").len(), 1, "{d}");
    // A file of CRs only ends all its lines alike, but as the policy chose (a lone CR ends a line): the warning too.
    let cr = Folder::new("mf-cr", "CR.cbl", b"       IDENTIFICATION DIVISION.\r       PROGRAM-ID. CR.\r       PROCEDURE DIVISION.\r           DISPLAY \"C\".\r           STOP RUN.\r");
    let (code, out, err) = cobaltite(&cr.0, &[&["run", "--json"][..], &options, &["CR.cbl"]].concat());
    assert_eq!((code, err.as_str()), (Some(0), ""), "{out}");
    let d = document(&out);
    assert_eq!(d["output"], json!("C\n"), "{d}");
    let point = with_id(&d, "USR001");
    assert_eq!(point.len(), 1, "{d}");
    assert_eq!(point[0]["position"], json!({ "file": "CR.cbl", "line": 1, "column": 32, "copy": [] }), "{d}");
    // By default it is refused, at its first CR, which ends no line there.
    let (code, out, err) = cobaltite(&cr.0, &["run", "--dialect", "MF", "CR.cbl"]);
    assert!(code == Some(1) && out.is_empty() && err.contains("CR.cbl:1:32: a source with a CR which ends no line, from here on (USR001 "), "{code:?} {out} {err}");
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

/// Every command which reads source decides the point once a file: java and compile translate nothing of a refused
/// file; check, lint, flow, uses and layout tell the refusal and nothing else of it (not the undefined name of a
/// reading which is refused); with `unguaranteed`, java translates it, with the warning.
#[test]
fn every_command_decides_the_line_endings_usr001_usr002() {
    let f = Folder::new("commands", "MIX.cbl", program(UNDEFINED).as_bytes());
    let run = Folder::new("commands-run", "MIX.cbl", program(CALL).as_bytes());
    for (dialect, code_of) in [(&[][..], "USR002"), (MF, "USR001")] {
        let point = format!("({code_of} ");
        let (code, out, err) = cobaltite(&run.0, &[&["java"][..], dialect, &["MIX.cbl"]].concat());
        assert!(code.is_some_and(|c| c != 0) && out.is_empty() && err.contains(&point), "java {dialect:?}: {code:?} {out} {err}");
        let (code, out, err) = cobaltite(&run.0, &[&["compile"][..], dialect, &["-o", "mix", "MIX.cbl"]].concat());
        assert!(code.is_some_and(|c| c != 0) && err.contains(&point) && !run.0.join("mix").exists(), "compile {dialect:?}: {code:?} {out} {err}");
        let (code, out, err) = cobaltite(&f.0, &[&["check", "--json"][..], dialect, &["MIX.cbl"]].concat());
        assert_eq!((code, err.as_str()), (Some(1), ""), "{out}");
        let d = document(&out);
        let ids: Vec<&Value> = d["diagnostics"].as_array().unwrap().iter().map(|d| &d["id"]).collect();
        assert_eq!(ids, [&json!(code_of)], "check {dialect:?}: {d}");
        for command in ["lint", "flow", "uses", "layout"] {
            let (code, out, err) = cobaltite(&f.0, &[&[command][..], dialect, &["MIX.cbl"]].concat());
            assert!(code != Some(0) && format!("{out}{err}").contains(&point) && !format!("{out}{err}").contains("UNDEFINED-ONE"), "{command} {dialect:?}: {code:?} {out} {err}");
        }
    }
    let (code, out, err) = cobaltite(&run.0, &["java", "--dialect", "MF", "--unspecified", "USR001=unguaranteed", "MIX.cbl"]);
    assert!(code == Some(0) && !out.is_empty() && err.contains("GUID-69AC447D") && !err.contains("this CR ends no line"), "{code:?} {err}");
    let (code, out, err) = cobaltite(&run.0, &["java", "--unspecified", "USR002=unguaranteed", "MIX.cbl"]);
    assert!(code == Some(0) && !out.is_empty() && err.contains("(measured)") && err.contains("this CR ends no line"), "{code:?} {err}");
}

/// A project whose files have dialects of their own: the policy and the reading go with each file, so an MF file with
/// USR001 accepted is read with a CR ending a line, while an IBM file beside it is refused by USR002 (the reading is
/// set for the parse of each file, not for the run).
#[test]
fn a_project_decides_each_file_with_its_dialect_usr001_usr002() {
    let f = Folder::new("project", "MIX.cbl", program(CALL).as_bytes());
    std::fs::write(f.0.join("IBM.cbl"), program(CALL)).unwrap();
    let toml = "[project]\nname = \"endings\"\nsources = [\".\"]\n\n[source]\nformat = \"fixed\"\ndialect = \"mf\"\n\n[unspecified]\nrules = { USR001 = \"unguaranteed\" }\n\n[[override]]\nfiles = \"IBM.cbl\"\ndialect = \"ibm\"\n";
    std::fs::write(f.0.join("cobaltite.toml"), toml).unwrap();
    let (code, out, err) = cobaltite(&f.0, &["run", "--project", ".", "MIX.cbl"]);
    assert_eq!((code, out.as_str()), (Some(RUN_TIME_ERROR), "A\nHIDDEN\nB\n"), "{err}");
    assert!(err.contains("MIX.cbl:9:12") && err.contains("GUID-69AC447D"), "{err}");
    let (code, out, err) = cobaltite(&f.0, &["run", "--project", ".", "IBM.cbl"]);
    assert!(code == Some(1) && out.is_empty() && err.contains("(USR002 "), "{code:?} {out} {err}");
    let (code, out, err) = cobaltite(&f.0, &["check", "--json", "--project", ".", "MIX.cbl", "IBM.cbl"]);
    assert_eq!((code, err.as_str()), (Some(1), ""), "{out}");
    let d = document(&out);
    assert_eq!(with_id(&d, "USR001").len(), 1, "{d}");
    assert_eq!(with_id(&d, "USR001")[0]["severity"], json!("warning"), "{d}");
    assert_eq!(with_id(&d, "USR002").len(), 1, "{d}");
    assert_eq!(with_id(&d, "USR002")[0]["severity"], json!("error"), "{d}");
}

/// COBALTITE_LINE_ENDINGS gives the line endings itself: they are read, and no point is asked, so no warning names
/// GUID-69AC447D for a reading which is not used.
#[test]
fn cobaltite_line_endings_asks_no_point() {
    let f = Folder::new("given", "MIX.cbl", program(UNDEFINED).as_bytes());
    let (code, out, err) = cobaltite_with(&f.0, &["check", "--json", "--dialect", "MF", "--unspecified", "USR001=unguaranteed", "MIX.cbl"], Some("13-10,10"));
    assert_eq!((code, err.as_str()), (Some(1), ""), "{out}");
    let d = document(&out);
    assert!(with_id(&d, "USR001").is_empty() && !out.contains("GUID-69AC447D"), "{d}");
    assert_eq!(with_id(&d, "check.source.lone-cr").len(), 1, "{d}");
}

/// SOURCEFORMAT"TERMINAL" from outside the source (--directives) settles the line endings as in it (GUID-69AC447D):
/// no USR001; the format is refused (HRCDRHCDIR63).
#[test]
fn terminal_format_from_outside_guid_69ac447d() {
    let f = Folder::new("terminal-outside", "MIX.cbl", program(CALL).as_bytes());
    let (code, out, err) = cobaltite(&f.0, &["run", "--dialect", "MF", "--directives", "SOURCEFORMAT\"TERMINAL\"", "MIX.cbl"]);
    assert!(code != Some(0) && out.is_empty() && err.contains("HRCDRHCDIR63") && !err.contains("USR001"), "{code:?} {out} {err}");
}

/// The cobaltite.toml of a project of MIX.cbl in `dialect`, with the policy `unspecified` (as `USR001 = "unguaranteed"`).
fn project(f: &Folder, dialect: &str, unspecified: &str) {
    let policy = if unspecified.is_empty() { String::new() } else { format!("\n[unspecified]\nrules = {{ {unspecified} }}\n") };
    let toml = format!("[project]\nname = \"endings\"\nsources = [\".\"]\n\n[source]\nformat = \"fixed\"\ndialect = \"{dialect}\"\n{policy}");
    std::fs::write(f.0.join("cobaltite.toml"), toml).unwrap();
}

/// The entry of MIX.cbl in the manifest of `analyze -o <out>`.
fn unit_entry(f: &Folder, out: &str) -> Value {
    let manifest = document(&std::fs::read_to_string(f.0.join(out).join("manifest.json")).unwrap());
    manifest["units"]["MIX.cbl"].clone()
}

/// analyze (the graph for the indexer, read through the backend): a refused file gives no graph, only why, at its
/// place, as the error of its unit; with USR001 accepted it is read with a CR ending a line, as run reads it, and the
/// warning of the point is the list `warnings` of its unit in the manifest, as `check --json` names it, and on
/// standard error (T0429). GC reads it as GnuCOBOL 3.2 does, with the warning at the lone CR (check.source.lone-cr).
#[test]
fn analyze_decides_the_line_endings_usr001() {
    let f = Folder::new("analyze", "MIX.cbl", program(CALL).as_bytes());
    project(&f, "mf", "");
    let (_, out, err) = cobaltite(&f.0, &["analyze", "--project", ".", "-o", "graph"]);
    let column = COMMENT.len() + 1;
    let refusal = format!("MIX.cbl:4:{column}: a source with lines which do not all end in the same way, from here on (USR001 ");
    assert!(err.contains(&refusal), "{out} {err}");
    let unit = unit_entry(&f, "graph");
    assert!(unit["errors"].as_array().unwrap().iter().any(|e| e.as_str().unwrap().contains(&refusal)), "{unit}");
    assert_eq!((&unit["programs"], &unit["warnings"]), (&json!([]), &json!([])), "{unit}");
    project(&f, "mf", "USR001 = \"unguaranteed\"");
    let (code, out, err) = cobaltite(&f.0, &["analyze", "--project", ".", "-o", "graph2"]);
    assert_eq!(code, Some(0), "{out} {err}");
    let unit = unit_entry(&f, "graph2");
    assert_eq!((&unit["errors"], &unit["programs"]), (&json!([]), &json!(["program:MIX"])), "{unit}");
    let warnings = unit["warnings"].as_array().unwrap();
    assert_eq!(warnings.len(), 1, "{unit}");
    // The shape of the warning of check --json, as the indexer reads both.
    let (_, out, _) = cobaltite(&f.0, &["check", "--json", "--dialect", "MF", "--unspecified", "USR001=unguaranteed", "MIX.cbl"]);
    let d = document(&out);
    assert_eq!(warnings[0], *with_id(&d, "USR001")[0], "{unit} {d}");
    let w = &warnings[0];
    assert_eq!((&w["severity"], &w["kind"], &w["name"], &w["class"], &w["level"], &w["source"]), (&json!("warning"), &json!("unspecified"), &json!("unspecified.source.mixed-line-endings"), &json!("unknown"), &json!("unguaranteed"), &Value::Null), "{w}");
    assert_eq!((&w["position"]["file"], &w["position"]["copy"]), (&json!("MIX.cbl"), &json!([])), "{w}");
    assert!(w["text"].as_str().unwrap().contains("GUID-69AC447D"), "{w}");
    assert!(err.contains(&format!("MIX.cbl:{}:{}: warning: USR001 ", w["position"]["line"], w["position"]["column"])), "{err}");
    project(&f, "gc", "");
    let (code, out, err) = cobaltite(&f.0, &["analyze", "--project", ".", "-o", "graph3"]);
    assert_eq!(code, Some(0), "{out} {err}");
    let unit = unit_entry(&f, "graph3");
    let lone = json!({ "severity": "warning", "kind": "source", "id": "check.source.lone-cr", "text": "this CR ends no line, so what follows it is part of this line, though an editor may show it on a line of its own", "position": { "file": "MIX.cbl", "line": 6, "column": 18, "copy": [] } });
    assert_eq!(unit["warnings"], json!([lone]), "{unit}");
    let (_, out, _) = cobaltite(&f.0, &["check", "--json", "--dialect", "GC", "MIX.cbl"]);
    assert_eq!(*with_id(&document(&out), "check.source.lone-cr")[0], lone, "{out}");
    // An upper layer (--base): a unit analyzed again tells its warnings too; one reused keeps them in the manifest.
    let base = f.0.join("graph3").join("manifest.json");
    std::fs::write(f.0.join("MIX.cbl"), program("           CALL \"NOT-HERE\".")).unwrap();
    let (code, out, err) = cobaltite(&f.0, &["analyze", "--project", ".", "-o", "upper", "--base", base.to_str().unwrap()]);
    assert_eq!(code, Some(0), "{out} {err}");
    assert!(err.contains("MIX.cbl:6:18: warning: this CR ends no line"), "{err}");
    assert_eq!(unit_entry(&f, "upper")["warnings"], json!([lone]));
    let (code, out, err) = cobaltite(&f.0, &["analyze", "--project", ".", "-o", "graph4"]);
    assert_eq!(code, Some(0), "{out} {err}");
    let (code, out, err) = cobaltite(&f.0, &["analyze", "--project", ".", "-o", "upper2", "--base", f.0.join("graph4").join("manifest.json").to_str().unwrap()]);
    assert!(code == Some(0) && !err.contains("this CR ends no line"), "{out} {err}");
    assert_eq!(unit_entry(&f, "upper2")["warnings"], json!([lone]));
}

/// export (and find, through the same index of the backend): a refused file gives nothing of its calls, only why, at
/// its place; with USR001 accepted its calls are there and the warning of the point is on standard error, as export
/// writes no document (T0429).
#[test]
fn export_decides_the_line_endings_usr001() {
    let f = Folder::new("export", "MIX.cbl", program(CALL).as_bytes());
    project(&f, "mf", "");
    let (code, out, err) = cobaltite(&f.0, &["export", "--project", ".", "--no-cache", "-o", "csv"]);
    let column = COMMENT.len() + 1;
    assert!(err.contains(&format!("MIX.cbl:4:{column}: a source with lines which do not all end in the same way, from here on (USR001 ")), "{code:?} {out} {err}");
    let external = std::fs::read_to_string(f.0.join("csv").join("external.csv")).unwrap();
    assert!(!external.contains("NOT-THERE"), "{external}");
    let (_, out, err) = cobaltite(&f.0, &["find", "callees", "MIX", "--project", ".", "--no-cache"]);
    assert!(err.contains("(USR001 ") && !out.contains("NOT-THERE"), "{out} {err}");
    project(&f, "mf", "USR001 = \"unguaranteed\"");
    let (code, out, err) = cobaltite(&f.0, &["export", "--project", ".", "--no-cache", "-o", "csv2"]);
    assert_eq!(code, Some(0), "{out} {err}");
    let external = std::fs::read_to_string(f.0.join("csv2").join("external.csv")).unwrap();
    assert!(external.contains("NOT-THERE"), "{external}");
    assert!(err.contains(": warning: USR001 ") && err.contains("GUID-69AC447D") && !err.contains("a source with"), "{err}");
    let (code, out, err) = cobaltite(&f.0, &["find", "callees", "MIX", "--project", ".", "--no-cache"]);
    assert!(code == Some(0) && out.contains("NOT-THERE") && err.contains(": warning: USR001 "), "{code:?} {out} {err}");
}

/// parse, query, batch, unknown and dialects decide it as check does (T0429): refused, the refusal is all that is
/// told of the file, not the messages, the tree, the hits or the row of a reading which is refused, even where that
/// reading does not parse. They take no --unspecified, so only GC reads such a file, as GnuCOBOL 3.2 does, with the
/// warning at a lone CR with text after it.
#[test]
fn parse_and_query_decide_the_line_endings_usr001_usr002() {
    let text = "       IDENTIFICATION DIVISION.\r\n       PROGRAM-ID. U.\r\n      * X\r       PROCEDURE DIVISION.\r\n           DISPLAY \"U\".\r\n           STOP RUN.\r\n";
    let f = Folder::new("parse", "U.cbl", text.as_bytes());
    for (dialect, code_of) in [(&[][..], "USR002"), (MF, "USR001")] {
        let point = format!("U.cbl:3:10: a source with a CR which ends no line, from here on ({code_of} ");
        for command in [&["parse"][..], &["query", "//displayStatement"]] {
            let (code, out, err) = cobaltite(&f.0, &[command, dialect, &["U.cbl"]].concat());
            assert!(code == Some(1) && out.is_empty() && err.contains(&point), "{command:?} {dialect:?}: {code:?} {out} {err}");
            assert_eq!(err.lines().count(), 1, "{command:?} {dialect:?}: {err}");
        }
        // These end with a summary on standard error: the file failed, and nothing else of it is told.
        for command in ["unknown", "dialects", "batch"] {
            let (code, out, err) = cobaltite(&f.0, &[&[command][..], dialect, &["U.cbl"]].concat());
            assert_eq!(code, Some(1), "{command} {dialect:?}");
            assert!(err.lines().next().is_some_and(|l| l.contains(&point)) && err.contains("1 files, 1 failed to parse") && !err.contains("Could not parse"), "{command} {dialect:?}: {err}");
            assert!(!out.contains("U.cbl"), "{command} {dialect:?}: {out}");
        }
        // With --expected too: a refused file has no row to compare, and fails the run.
        std::fs::write(f.0.join("expected.tsv"), "header\nU.cbl\tanything\n").unwrap();
        let (code, _, err) = cobaltite(&f.0, &[&["batch", "--expected", "expected.tsv"][..], dialect, &["U.cbl"]].concat());
        assert!(code == Some(1) && err.contains(&point), "batch --expected {dialect:?}: {code:?} {err}");
    }
    let mix = Folder::new("parse-gc", "MIX.cbl", program(CALL).as_bytes());
    let (code, out, err) = cobaltite(&mix.0, &["query", "--dialect", "GC", "//displayStatement", "MIX.cbl"]);
    assert!(code == Some(0) && out.contains("MIX.cbl:7\tdisplayStatement") && !out.contains("HIDDEN"), "{code:?} {out} {err}");
    assert!(err.contains("MIX.cbl:6:18: warning: this CR ends no line") && !err.contains("(USR00"), "{err}");
}

/// The refusal comes before the parse is told: a lone CR which takes PROCEDURE DIVISION into a comment makes the
/// refused reading unparsable, yet run, run --json and java tell the refusal and nothing of that reading.
#[test]
fn the_refusal_comes_before_the_parse_usr001_usr002() {
    let text = "       IDENTIFICATION DIVISION.\r\n       PROGRAM-ID. U.\r\n      * X\r       PROCEDURE DIVISION.\r\n           DISPLAY \"U\".\r\n           STOP RUN.\r\n";
    let f = Folder::new("before-parse", "U.cbl", text.as_bytes());
    for (dialect, code_of) in [(&[][..], "USR002"), (MF, "USR001")] {
        let point = format!("U.cbl:3:10: a source with a CR which ends no line, from here on ({code_of} ");
        for command in ["run", "java"] {
            let (code, out, err) = cobaltite(&f.0, &[&[command][..], dialect, &["U.cbl"]].concat());
            assert!(code.is_some_and(|c| c != 0) && out.is_empty() && err.contains(&point), "{command} {dialect:?}: {code:?} {out} {err}");
            assert_eq!(err.lines().count(), 1, "{command} {dialect:?}: {err}");
        }
        let (code, out, err) = cobaltite(&f.0, &[&["run", "--json"][..], dialect, &["U.cbl"]].concat());
        assert_eq!((code, err.as_str()), (Some(1), ""), "{out}");
        let d = document(&out);
        let ids: Vec<&Value> = d["diagnostics"].as_array().unwrap().iter().map(|d| &d["id"]).collect();
        assert_eq!(ids, [&json!(code_of)], "{dialect:?}: {d}");
    }
}

/// A line with only x"00" is read as an empty line, and told, as x"00" at the end of a line is not supported with NULL-ESCAPE
/// (GUID-4B78F3D5): `run` executes nothing, `compile` and `java` write nothing, `check` and `lint` warn, and the graph has the
/// program with its lines. That `analyze` warns too: `line_which_is_not_supported_is_told_guid_4b78f3d5` in `graph_warnings.rs`.
#[test]
fn a_line_with_only_null_guid_4b78f3d5() {
    let source = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       PROCEDURE DIVISION.\n\0\n           DISPLAY \"A\".\n           STOP RUN.\n";
    let folder = Folder::new("null-line", "P.cbl", source.as_bytes());
    let told = "line 4: not supported: a NUL character before the end of a line with NULL-ESCAPE";
    let (code, out, err) = cobaltite(&folder.0, &["run", "--dialect", "MF", "P.cbl"]);
    assert_eq!((code, out.as_str()), (Some(1), ""), "{err}");
    assert!(err.contains(told), "{err}");
    for command in ["compile", "java"] {
        let (code, out, err) = cobaltite(&folder.0, &[command, "--dialect", "MF", "-o", "made", "P.cbl"]);
        assert_eq!((code, out.as_str()), (Some(1), ""), "{command}: {err}");
        assert!(err.contains(told) && !folder.0.join("made").exists(), "{command}: {err}");
    }
    for command in ["check", "lint"] {
        let (code, out, err) = cobaltite(&folder.0, &[command, "--dialect", "MF", "P.cbl"]);
        assert_eq!(code, Some(0), "{command}: {out}{err}");
        assert!(format!("{out}{err}").contains(told), "{command}: {out}{err}");
    }
    std::fs::create_dir(folder.0.join("src")).unwrap();
    std::fs::copy(folder.0.join("P.cbl"), folder.0.join("src/P.cbl")).unwrap();
    std::fs::write(folder.0.join("cobaltite.toml"), "[project]\nname = \"null\"\nsources = [\"src\"]\n\n[source]\nformat = \"fixed\"\ndialect = \"mf\"\n").unwrap();
    let (code, out, err) = cobaltite(&folder.0, &["analyze", "--project", ".", "-o", "out", "--compress", "none"]);
    assert_eq!(code, Some(0), "{out}{err}");
    let manifest = document(&std::fs::read_to_string(folder.0.join("out/manifest.json")).unwrap());
    assert_eq!(manifest["units"]["src/P.cbl"]["errors"], json!([]));
    assert_eq!(manifest["units"]["src/P.cbl"]["programs"], json!(["program:P"]));
    let graph = std::fs::read_to_string(folder.0.join("out/graph.ndjson")).unwrap();
    let nodes: Vec<Value> = graph.lines().map(document).collect();
    let display = nodes.iter().find(|n| n["properties"]["verb"] == "DISPLAY").unwrap();
    assert_eq!(display["properties"]["line"], json!(5));
}

/// `format` does not lose a x"00" which the reader leaves out (GUID-4B78F3D5): where it is no text of the program, in the columns
/// before and behind it and in a comment, it stays, and the other lines are laid out; where it is, the file is refused with its
/// place and stays byte for byte.
#[test]
fn format_keeps_a_null_guid_4b78f3d5() {
    const HEAD: &str = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       PROCEDURE DIVISION.\n";
    const REST: &str = "           STOP RUN.\n";
    let far = format!("{}\0\n", " ".repeat(72));
    let shown = |display: &str| format!("           DISPLAY {display}\n");
    for (name, before, after, end) in [
        ("column-1", "\0\n", "\0\n", ""),
        ("column-7", "      \0\n", "      \0\n", ""),
        ("column-73", &far, &far, ""),
        ("comment", "", "", " *> x\0"),
        ("crlf", "\0\r\n", "\0\r\n", ""),
    ] {
        let source = format!("{HEAD}{before}{}{REST}", shown(&format!("  \"A\".{end}")));
        let folder = Folder::new(&format!("format-null-{name}"), "P.cbl", source.as_bytes());
        let (code, _, err) = cobaltite(&folder.0, &["format", "--dialect", "MF", "P.cbl"]);
        assert_eq!(code, Some(0), "{name}: {err}");
        let expected = format!("{HEAD}{after}{}{REST}", shown(&format!("\"A\".{end}")));
        assert_eq!(std::fs::read(folder.0.join("P.cbl")).unwrap().escape_ascii().to_string(), expected.as_bytes().escape_ascii().to_string(), "{name}: {err}");
    }
    for (name, before, end, place) in [("column-8", "       \0\n", "", "4:8"), ("end", "", "\0", "4:"), ("behind-spaces", "", "  \0", "4:")] {
        let source = format!("{HEAD}{before}{}{REST}", shown(&format!("  \"A\".{end}")));
        let folder = Folder::new(&format!("format-null-{name}"), "P.cbl", source.as_bytes());
        let (code, _, err) = cobaltite(&folder.0, &["format", "--dialect", "MF", "P.cbl"]);
        assert_eq!(code, Some(1), "{name}: {err}");
        assert!(err.contains("P.cbl: not formatted, as ") && err.contains(place) && err.contains("1 files, 0 changed, 1 not formatted"), "{name}: {err}");
        assert_eq!(std::fs::read(folder.0.join("P.cbl")).unwrap(), source.as_bytes(), "{name}");
    }
}
