//! Where diagnostics of a program with COPY members are told: in the file which has the text (the
//! program or a copybook) and at the line and column there, also after Shift_JIS text, with REPLACING,
//! nested COPY statements, and in a condition which goes on over lines (T0407).

use std::path::PathBuf;
use std::process::Command;

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str, files: &[(&str, Vec<u8>)]) -> Folder {
        let f = Folder(std::env::temp_dir().join(format!("cobaltite-copy-positions-{name}-{}", std::process::id())));
        let _ = std::fs::remove_dir_all(&f.0);
        std::fs::create_dir_all(&f.0).unwrap();
        for (file, bytes) in files {
            std::fs::write(f.0.join(file), bytes).unwrap();
        }
        f
    }

    /// What `cobaltite` gives with these arguments, run in this folder.
    fn run(&self, args: &[&str]) -> (Vec<u8>, String, Option<i32>) {
        let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).current_dir(&self.0).args(args).output().unwrap();
        (out.stdout, String::from_utf8_lossy(&out.stderr).into_owned(), out.status.code())
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// 日本語 in Shift_JIS.
const NIHONGO: &[u8] = b"\x93\xfa\x96\x7b\x8c\xea";

/// Lines, each ended by a line feed, with `@` standing for [`NIHONGO`].
fn lines(all: &[&str]) -> Vec<u8> {
    let mut out = Vec::new();
    for line in all {
        for (i, part) in line.split('@').enumerate() {
            if i > 0 {
                out.extend_from_slice(NIHONGO);
            }
            out.extend_from_slice(part.as_bytes());
        }
        out.push(b'\n');
    }
    out
}

/// Micro Focus on Windows, where DBCS"3" is the default (HRCDRHCDIR2I).
fn rules() -> Vec<u8> {
    b"format = 1\nname = 'win'\nextends = ['MF']\nplatform = 'windows'\n".to_vec()
}

const DBCS: &str = "an item of class DBCS can only be compared with another";

/// The DBCS comparison refused by HRLHLHDBCS0ZU902 and HRLHLHDBCS01U777 (N is PIC N, X and Y are PIC X)
/// is told at the relation which has it, in the file which has its text: in a copybook after a
/// comment in Shift_JIS, in one copied with REPLACING, in one copied by another, in the second line of
/// the UNTIL of a PERFORM VARYING and of an IF (where it was told at the start of the condition, lines
/// before: T0407), and at the object of an abbreviated relation. Nothing is executed.
#[test]
fn dbcs_refusals_name_the_file_and_line_hrlhlhdbcs0zu902() {
    let f = Folder::new(
        "dbcs",
        &[
            ("r.toml", rules()),
            ("WSA.cpy", lines(&["       01 N PIC N(2).", "       01 X PIC X(4).", "       01 IX-U1 PIC 9(2)."])),
            ("PA.cpy", lines(&["      * PA @", "           IF N = X DISPLAY \"A\" END-IF"])),
            ("PB.cpy", lines(&["      * PB @", "      * two", "           IF N = :V: DISPLAY \"B\" END-IF"])),
            ("PN.cpy", lines(&["           COPY PQ.", "           IF X = N DISPLAY \"C\" END-IF"])),
            ("PQ.cpy", lines(&["           IF N = X DISPLAY \"Q\" END-IF"])),
            (
                "PV.cpy",
                lines(&[
                    "      * PV @",
                    "           PERFORM VARYING IX-U1 FROM 1 BY 1 UNTIL IX-U1 > 9",
                    "                   OR N = X",
                    "              CONTINUE",
                    "           END-PERFORM",
                ]),
            ),
            (
                "MAIN.cbl",
                lines(&[
                    "       IDENTIFICATION DIVISION.",
                    "       PROGRAM-ID. T.",
                    "       DATA DIVISION.",
                    "       WORKING-STORAGE SECTION.",
                    "       COPY WSA.",
                    "       01 Y PIC X(4).",
                    "      * @ comment",
                    "       PROCEDURE DIVISION.",
                    "           DISPLAY \"STARTED\"",
                    "           COPY PA.",
                    "           COPY PB REPLACING ==:V:== BY ==X==.",
                    "           COPY PN.",
                    "           COPY PV.",
                    "      * @",
                    "           PERFORM VARYING IX-U1 FROM 1 BY 1 UNTIL IX-U1 > 9",
                    "                   OR N = Y",
                    "              CONTINUE",
                    "           END-PERFORM",
                    "           IF X = \"AB\" AND",
                    "              N = Y DISPLAY \"M\" END-IF",
                    "           MOVE \"@\" TO Y",
                    "           IF X = \"AB\" OR N DISPLAY \"M\" END-IF",
                    "           STOP RUN.",
                ]),
            ),
        ],
    );
    let options = ["run", "--dialect", "MF", "--rules", "r.toml", "--encoding", "Shift_JIS", "--preprocess", "-I", ".", "MAIN.cbl"];
    let (out, err, code) = f.run(&options);
    assert_ne!(code, Some(0), "{err}");
    assert!(out.is_empty(), "nothing is executed: {}", String::from_utf8_lossy(&out));
    let told: Vec<&str> = err.lines().filter(|l| l.contains(DBCS)).map(|l| l.split(": ").next().unwrap()).collect();
    let expected = ["PA.cpy:2:15", "PB.cpy:3:15", "PQ.cpy:1:15", "PN.cpy:2:15", "PV.cpy:3:23", "MAIN.cbl:16:23", "MAIN.cbl:20:15", "MAIN.cbl:22:27"];
    assert_eq!(told, expected, "{err}");

    // With --json, the COPY statements which brought each copybook in, outermost first.
    let mut json = options.to_vec();
    json.insert(1, "--json");
    let (out, err, _) = f.run(&json);
    let document: serde_json::Value = serde_json::from_slice(&out).unwrap_or_else(|e| panic!("{e}: {}{err}", String::from_utf8_lossy(&out)));
    let at = |p: &serde_json::Value| format!("{}:{}:{}", p["file"].as_str().unwrap(), p["line"], p["column"]);
    let told: Vec<(String, Vec<String>)> = document["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|d| d["text"].as_str().is_some_and(|t| t.contains(DBCS)))
        .map(|d| (at(&d["position"]), d["position"]["copy"].as_array().unwrap().iter().map(at).collect()))
        .collect();
    let chain = |p: &str, copies: &[&str]| (p.to_string(), copies.iter().map(|c| c.to_string()).collect::<Vec<_>>());
    assert_eq!(
        told,
        [
            chain("PA.cpy:2:15", &["MAIN.cbl:10:12"]),
            chain("PB.cpy:3:15", &["MAIN.cbl:11:12"]),
            chain("PQ.cpy:1:15", &["MAIN.cbl:12:12", "PN.cpy:1:12"]),
            chain("PN.cpy:2:15", &["MAIN.cbl:12:12"]),
            chain("PV.cpy:3:23", &["MAIN.cbl:13:12"]),
            chain("MAIN.cbl:16:23", &[]),
            chain("MAIN.cbl:20:15", &[]),
            chain("MAIN.cbl:22:27", &[]),
        ],
        "{document}"
    );
}

/// An error of the semantic check in a copybook is told in the copybook, after a comment in Shift_JIS,
/// with `check` and `run`, and with the COPY statement in `--json`.
#[test]
fn check_errors_name_the_copybook_and_line() {
    let f = Folder::new(
        "check",
        &[
            ("r.toml", rules()),
            ("WSA.cpy", lines(&["       01 X PIC X(4)."])),
            ("SA.cpy", lines(&["      * SA @", "           MOVE UNDEF1 TO X"])),
            (
                "SEM.cbl",
                lines(&[
                    "       IDENTIFICATION DIVISION.",
                    "       PROGRAM-ID. S.",
                    "       DATA DIVISION.",
                    "       WORKING-STORAGE SECTION.",
                    "       COPY WSA.",
                    "       PROCEDURE DIVISION.",
                    "           COPY SA.",
                    "      * @",
                    "           MOVE UNDEF2 TO X",
                    "           STOP RUN.",
                ]),
            ),
        ],
    );
    let options = ["--dialect", "MF", "--rules", "r.toml", "--encoding", "Shift_JIS", "--preprocess", "-I", "."];
    let with = |command: &str, json: bool| {
        let mut all = vec![command];
        if json {
            all.push("--json");
        }
        all.extend(options);
        all.push("SEM.cbl");
        f.run(&all)
    };
    // `check` tells on standard output, `run` on standard error.
    let (out, err, code) = with("check", false);
    let err = String::from_utf8_lossy(&out).into_owned() + &err;
    assert_ne!(code, Some(0), "{err}");
    let has = |text: &str, place: &str, what: &str| text.lines().any(|l| l.contains(what) && (l.starts_with(place) || l.contains(&format!("{}{place}", std::path::MAIN_SEPARATOR))));
    assert!(has(&err, "SA.cpy:2:17:", "UNDEF1 is not defined"), "{err}");
    assert!(has(&err, "SEM.cbl:9:17:", "UNDEF2 is not defined"), "{err}");
    let (out, err, code) = with("run", false);
    assert_ne!(code, Some(0), "{err}");
    assert!(out.is_empty(), "{}", String::from_utf8_lossy(&out));
    assert!(has(&err, "SA.cpy:2:17:", "UNDEF1 is not defined"), "{err}");
    assert!(has(&err, "SEM.cbl:9:17:", "UNDEF2 is not defined"), "{err}");

    let (out, err, _) = with("check", true);
    let document: serde_json::Value = serde_json::from_slice(&out).unwrap_or_else(|e| panic!("{e}: {}{err}", String::from_utf8_lossy(&out)));
    let undefined = document["diagnostics"].as_array().unwrap().iter().find(|d| d["text"] == "UNDEF1 is not defined").expect("told");
    let p = &undefined["position"];
    assert_eq!((p["file"].as_str(), p["line"].as_i64(), p["column"].as_i64()), (Some("SA.cpy"), Some(2), Some(17)), "{document}");
    assert_eq!(p["copy"], serde_json::json!([{ "file": "SEM.cbl", "line": 7, "column": 12 }]), "{document}");
}

/// Errors told at the operand they are about, not where the statement or the object starts (T0410): the second
/// operand of a range in a WHEN of EVALUATE (each operand of a range is compared with the subject, HRLHLHPDF903; the
/// DBCS comparison is refused by HRLHLHDBCS0ZU902), the object of a partial expression, an alphanumeric item in
/// parentheses as an operand (HRLHLHPDF60A, HRLHLPDF603), and the receiver of STRING (HRLHLHPDFC07). Nothing is
/// executed.
#[test]
fn operand_errors_are_told_at_the_operand_hrlhlhpdf903() {
    let f = Folder::new(
        "operands",
        &[
            ("r.toml", rules()),
            (
                "OPS.cbl",
                lines(&[
                    "       IDENTIFICATION DIVISION.",
                    "       PROGRAM-ID. T.",
                    "       DATA DIVISION.",
                    "       WORKING-STORAGE SECTION.",
                    "       01 N PIC N(2).",
                    "       01 X PIC X(4).",
                    "       01 K PIC 9(4).",
                    "       PROCEDURE DIVISION.",
                    "           DISPLAY \"STARTED\"",
                    "           EVALUATE N",
                    "              WHEN N\"@\"",
                    "                 THRU X DISPLAY \"R\"",
                    "           END-EVALUATE",
                    "           EVALUATE N",
                    "              WHEN = N OR",
                    "                 X DISPLAY \"A\"",
                    "           END-EVALUATE",
                    "           IF X = \"AB\" AND (X) = \"AB\" DISPLAY \"Q\" END-IF",
                    "           STRING X DELIMITED BY SIZE INTO K",
                    "           STOP RUN.",
                ]),
            ),
        ],
    );
    let (out, err, code) = f.run(&["run", "--dialect", "MF", "--rules", "r.toml", "--encoding", "Shift_JIS", "OPS.cbl"]);
    assert_ne!(code, Some(0), "{err}");
    assert!(out.is_empty(), "nothing is executed: {}", String::from_utf8_lossy(&out));
    let told = |what: &str| -> Vec<&str> { err.lines().filter(|l| l.contains(what)).map(|l| l.split(": ").next().unwrap()).collect() };
    assert_eq!(told(DBCS), ["OPS.cbl:12:23", "OPS.cbl:16:18"], "{err}");
    assert_eq!(told("(X) is an arithmetic expression"), ["OPS.cbl:18:28"], "{err}");
    assert_eq!(told("K cannot be the target of STRING: "), ["OPS.cbl:19:44"], "{err}");
}
