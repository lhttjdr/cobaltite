//! MLF-120 to MLF-123 of `design/cases/program-structure.tsv`: a COPY before the program which was not
//! read (HHCLCHCALL17, HRLHLHPDFX01, HRLHLHPDF101). The program behind a leading COPY keeps its
//! PROGRAM-ID; prototypes, a COPY before ENVIRONMENT DIVISION and COPY alone keep the result they had.

use std::path::PathBuf;
use std::process::Command;

mod native;

struct Folder(PathBuf);

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// How a command ended: the diagnostic lines, without the warning of the rules which are only assumed
/// and with the path of the test folder taken from the file names.
#[derive(Debug)]
struct Done {
    status: Option<i32>,
    out: String,
    err: String,
}

impl Done {
    fn all(&self) -> String {
        format!("{}{}", self.out, self.err)
    }
}

impl Folder {
    fn new(name: &str, files: &[(&str, &str)]) -> Folder {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("copy-before-program-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let folder = Folder(dir);
        std::fs::create_dir_all(&folder.0).unwrap();
        for (file, text) in files {
            folder.write(file, text);
        }
        folder
    }

    fn write(&self, file: &str, text: &str) {
        let path = self.0.join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    fn command(&self, args: &[&str]) -> Done {
        let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        for name in ["COBDIR", "COBOPT", "COBCPY", "ORACLE_HOME"] {
            c.env_remove(name);
        }
        let o = c.args(args).current_dir(&self.0).output().unwrap();
        let err = String::from_utf8_lossy(&o.stderr).replace("\r\n", "\n");
        let err: String = err.lines().filter(|l| !l.starts_with("What the program does may depend on rules which are only assumed")).map(|l| format!("{l}\n")).collect();
        let here = format!("{}/", self.0.canonicalize().unwrap().display());
        Done { status: o.status.code(), out: String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n").replace(&here, ""), err: err.replace(&here, "") }
    }
}

const MYMAIN: &str = "       COPY \"cblproto.cpy\".\n       PROGRAM-ID. MYMAIN.\n       PROCEDURE DIVISION.\n           DISPLAY \"HI\".\n           GOBACK.\n";
const WITH_ID: &str = "       COPY \"cblproto.cpy\".\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. MYMAIN.\n       PROCEDURE DIVISION.\n           DISPLAY \"HI\".\n           GOBACK.\n";
const WITH_ID_END: &str = "       COPY \"cblproto.cpy\".\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. MYMAIN.\n       PROCEDURE DIVISION.\n           DISPLAY \"HI\".\n           GOBACK.\n       END PROGRAM MYMAIN.\n";
const ID_NO_PID: &str = "       COPY \"cblproto.cpy\".\n       IDENTIFICATION DIVISION.\n       PROCEDURE DIVISION.\n           DISPLAY \"HI\".\n           GOBACK.\n";
const FREE: &str = "COPY \"cblproto.cpy\".\nPROGRAM-ID. MYMAIN.\nPROCEDURE DIVISION.\n    DISPLAY \"HI\".\n    GOBACK.\n";
const BOOK: &str = "* comment\n";

const NOT_READ: &str = "COPY \"cblproto.cpy\". in line 1 was not read, so what it brings in is not known here: give --preprocess, or in a project remove expand = false";
const NOT_FOUND: &str = "Missing copybook \"cblproto.cpy\"";
const MISSING: &str = "something is missing here: COPY \"cblproto.cpy\". (its text is not in the program: copybooks are read with --preprocess, or in a project without expand = false; where they are read, another message tells why this one was not taken)";
const MISSING_NO_DOT: &str = "something is missing here: COPY MISSING (its text is not in the program: copybooks are read with --preprocess, or in a project without expand = false; where they are read, another message tells why this one was not taken)";
const MISSING_MISSING: &str = "something is missing here: COPY MISSING. (its text is not in the program: copybooks are read with --preprocess, or in a project without expand = false; where they are read, another message tells why this one was not taken)";
const BEFORE_M: &str = "the text before PROGRAM-ID M is a program of its own without PROGRAM-ID and PROCEDURE DIVISION, which does nothing: the divisions of a source unit are in the order Identification, Environment, Data and Procedure Division (HRLHLHPDF101); write it behind PROGRAM-ID M, each part in the division it belongs to, which is there once";
const NO_PROGRAM_ID: &str = "not supported: what starts here is not a program, as it has no PROGRAM-ID, and only the first one of a file can have the name of the file (HRLHLHPDFX01)";
const FUNCTION_PROTO: &str = "not supported yet: the function F1 is a prototype; define the function in front of the program";

/// MLF-120: with `--preprocess` the leading COPY is expanded from the copybook and the program runs; the
/// COPY is not a unit of its own (HHCLCHCALL17).
#[test]
fn copy_before_program_is_read_mlf_120() {
    let f = Folder::new("read", &[("cpy/cblproto.cpy", BOOK), ("MYMAIN.cbl", MYMAIN), ("WITHID.cbl", WITH_ID), ("WITHIDEND.cbl", WITH_ID_END), ("IDNOPID.cbl", ID_NO_PID), ("FREE.cbl", FREE)]);
    for (file, format) in [("MYMAIN.cbl", &[][..]), ("WITHID.cbl", &[][..]), ("WITHIDEND.cbl", &[][..]), ("IDNOPID.cbl", &[][..]), ("FREE.cbl", &["--free-format"][..])] {
        let args = [&["run", "--dialect", "MF", "--preprocess", "-I", "cpy"][..], format, &[file]].concat();
        let done = f.command(&args);
        assert_eq!((done.status, &*done.out, &*done.err), (Some(0), "HI\n", ""), "{file}: {done:?}");
        let args = [&["check", "--dialect", "MF", "--preprocess", "-I", "cpy"][..], format, &[file]].concat();
        let done = f.command(&args);
        assert_eq!((done.status, &*done.out, &*done.err), (Some(0), "", ""), "{file}: {done:?}");
        let args = [&["lint", "--dialect", "MF", "--preprocess", "-I", "cpy"][..], format, &[file]].concat();
        let done = f.command(&args);
        assert_eq!((done.status, &*done.out, &*done.err), (Some(0), "", ""), "{file}: {done:?}");
    }
}

/// MLF-121: the MYMAIN shape (COPY then PROGRAM-ID, without IDENTIFICATION DIVISION), the COPY not
/// read: the PROGRAM-ID is the program's own everywhere; check and lint tell only the preprocessing
/// warning, and run, compile and java only the missing COPY (HHCLCHCALL17, HRLHLHPDFX01).
#[test]
fn program_id_behind_unread_copy_mlf_121() {
    let f = Folder::new(
        "mymain",
        &[
            ("MYMAIN.cbl", MYMAIN),
            ("FREE.cbl", FREE),
            ("TWO.cbl", "       COPY A.\n       COPY B.\n       PROGRAM-ID. MYMAIN.\n       PROCEDURE DIVISION.\n           GOBACK.\n"),
            ("DIRECTIVE.cbl", "       COPY A.\n      $SET NOCOPYDIR\n       PROGRAM-ID. MYMAIN.\n       PROCEDURE DIVISION.\n           GOBACK.\n"),
            ("COMMENT.cbl", "       COPY A.\n      * note\n       PROGRAM-ID. MYMAIN.\n       PROCEDURE DIVISION.\n           GOBACK.\n"),
        ],
    );
    let check_line = format!("MYMAIN.cbl: preprocessing: {NOT_READ}\n");
    for command in ["check", "lint"] {
        let done = f.command(&[command, "--dialect", "MF", "MYMAIN.cbl"]);
        assert_eq!((done.status, &*done.all()), (Some(0), &*check_line), "{command}: {done:?}");
    }
    // The JSON check and --for: only the preprocessing warning and the run refusal at the COPY.
    let done = f.command(&["check", "--dialect", "MF", "--json", "MYMAIN.cbl"]);
    assert_eq!(done.status, Some(0), "{done:?}");
    let document: serde_json::Value = serde_json::from_str(&done.out).unwrap_or_else(|e| panic!("{e}: {done:?}"));
    let diagnostics = document["diagnostics"].as_array().unwrap();
    assert_eq!(diagnostics.len(), 1, "{document}");
    assert_eq!(diagnostics[0]["id"], "check.preprocessing.problem");
    assert_eq!(diagnostics[0]["text"], NOT_READ);
    let done = f.command(&["check", "--dialect", "MF", "--json", "--for", "run,compile,java", "MYMAIN.cbl"]);
    assert_eq!(done.status, Some(1), "{done:?}");
    let document: serde_json::Value = serde_json::from_str(&done.out).unwrap_or_else(|e| panic!("{e}: {done:?}"));
    let diagnostics = document["diagnostics"].as_array().unwrap();
    assert_eq!(diagnostics.len(), 2, "{document}");
    assert_eq!(diagnostics[1]["id"], "run.program.not-executable");
    assert_eq!(diagnostics[1]["text"], MISSING);
    for way in ["run", "compile", "java"] {
        assert_eq!(document["for"][way]["refused"], 1, "{way}: {document}");
        assert_eq!(document["for"][way]["withheld"], 0, "{way}: {document}");
    }
    // run, Java and compile tell only the missing COPY text.
    let refused = format!("MYMAIN.cbl:1:8: {MISSING}\n");
    let done = f.command(&["run", "--dialect", "MF", "MYMAIN.cbl"]);
    assert_eq!((done.status, &*done.out, &*done.err), (Some(1), "", &*refused), "run: {done:?}");
    let done = f.command(&["java", "--dialect", "MF", "-o", "made", "MYMAIN.cbl"]);
    assert_eq!((done.status, &*done.out, &*done.err), (Some(1), "", &*refused), "java: {done:?}");
    match native::options() {
        Ok(o) => {
            let mut args = vec!["compile", "--dialect", "MF"];
            args.extend(o.iter().map(String::as_str));
            args.extend(["-o", "made.exe", "MYMAIN.cbl"]);
            let done = f.command(&args);
            assert_eq!((done.status, &*done.out, &*done.err), (Some(1), "", &*refused), "compile: {done:?}");
            assert!(!f.0.join("made.exe").exists());
        }
        Err(why) => eprintln!("Skipped: compile: {why}"),
    }
    // format formats it unchanged.
    let done = f.command(&["format", "--dialect", "MF", "--check", "MYMAIN.cbl"]);
    assert_eq!((done.status, &*done.all()), (Some(0), "1 files, 0 would be changed, 0 not formatted\n"), "{done:?}");
    // Free format, two COPYs, a directive or a comment before PROGRAM-ID.
    let done = f.command(&["check", "--dialect", "MF", "--free-format", "FREE.cbl"]);
    assert_eq!((done.status, &*done.all()), (Some(0), &*format!("FREE.cbl: preprocessing: {NOT_READ}\n")), "{done:?}");
    for (file, first) in [
        ("TWO.cbl", "COPY A. in line 1 and 1 more statement of COPY, REPLACE or EXEC SQL INCLUDE were not read"),
        ("DIRECTIVE.cbl", "COPY A. in line 1 was not read"),
        ("COMMENT.cbl", "COPY A. in line 1 was not read"),
    ] {
        let done = f.command(&["check", "--dialect", "MF", file]);
        let what = if file == "TWO.cbl" { "what they bring in" } else { "what it brings in" };
        let line = format!("{file}: preprocessing: {first}, so {what} is not known here: give --preprocess, or in a project remove expand = false\n");
        assert_eq!((done.status, &*done.all()), (Some(0), &*line), "{file}: {done:?}");
    }
    // Every dialect reads the leading COPY the same way.
    for dialect in ["GC", "IBM"] {
        let done = f.command(&["check", "--dialect", dialect, "MYMAIN.cbl"]);
        assert_eq!((done.status, &*done.all()), (Some(0), &*check_line), "{dialect}: {done:?}");
    }
    let done = f.command(&["check", "--dialect", "GC", "--rules", "MF", "MYMAIN.cbl"]);
    assert_eq!((done.status, &*done.all()), (Some(0), &*check_line), "GC --rules MF: {done:?}");
    // --preprocess with a copybook which is not found: the same plus the missing copybook line.
    let found_missing = format!("MYMAIN.cbl: preprocessing: {NOT_FOUND}\n");
    for command in ["check", "lint"] {
        let done = f.command(&[command, "--dialect", "MF", "--preprocess", "MYMAIN.cbl"]);
        assert_eq!((done.status, &*done.all()), (Some(0), &*found_missing), "{command}: {done:?}");
    }
    let done = f.command(&["run", "--dialect", "MF", "--preprocess", "MYMAIN.cbl"]);
    assert_eq!((done.status, &*done.out, &*done.err), (Some(1), "", &*format!("{found_missing}{refused}")), "{done:?}");

    // expand = false in a project: the same as without --preprocess.
    let p = Folder::new(
        "mymain-project",
        &[("cobaltite.toml", "[project]\nname = \"p\"\nsources = [\".\"]\n\n[source]\ndialect = \"mf\"\n\n[copybooks]\nexpand = false\n"), ("MYMAIN.cbl", MYMAIN)],
    );
    let done = p.command(&["check", "--project", ".", "MYMAIN.cbl"]);
    assert_eq!((done.status, &*done.all()), (Some(0), &*check_line), "expand=false: {done:?}");

    // analyze, the graph and export name the program MYMAIN.
    let p = Folder::new(
        "mymain-export",
        &[("cobaltite.toml", "[project]\nname = \"p\"\nsources = [\".\"]\n\n[source]\ndialect = \"mf\"\n\n[copybooks]\nexpand = false\n"), ("MYMAIN.cbl", MYMAIN)],
    );
    let done = p.command(&["export", "-o", "out"]);
    assert_eq!(done.status, Some(0), "{done:?}");
    let missing = std::fs::read_to_string(p.0.join("out/missing-copybooks.csv")).unwrap();
    assert_eq!(missing, "copybook,library,file,programs,copied in,line\ncblproto.cpy,,MYMAIN.cbl,MYMAIN,MYMAIN.cbl,1\n", "{missing}");
    let done = p.command(&["analyze", "--compress", "none", "-o", "graph"]);
    assert_eq!(done.status, Some(0), "{done:?}");
    let graph = std::fs::read_to_string(p.0.join("graph/graph.ndjson")).unwrap();
    let program = graph.lines().filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok()).find(|v| v["type"] == "node" && v["labels"][0] == "Program").unwrap_or_else(|| panic!("no Program in {graph}"));
    assert_eq!(program["id"], "program:MYMAIN", "{program}");
    assert_eq!(program["properties"]["name"], "MYMAIN", "{program}");
}

/// MLF-122: a COPY before IDENTIFICATION DIVISION, with or without PROGRAM-ID, is not a source unit of
/// its own: one program, named by its PROGRAM-ID or by its file, whose text is the COPY not read
/// (HHCLCHCALL17, HRLHLHPDFX01).
#[test]
fn copy_before_identification_division_mlf_122() {
    let nopid = "       COPY MISSING.\n       IDENTIFICATION DIVISION.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 A PIC X.\n       PROCEDURE DIVISION.\n           GOBACK.\n";
    let f = Folder::new("withid", &[("MYMAIN.cbl", WITH_ID), ("MYMAINEND.cbl", WITH_ID_END), ("NOPID.cbl", nopid)]);
    for (file, program, copy, book, missing_line) in [
        ("MYMAIN.cbl", "MYMAIN", "\"cblproto.cpy\".", "\"cblproto.cpy\"", MISSING),
        ("MYMAINEND.cbl", "MYMAIN", "\"cblproto.cpy\".", "\"cblproto.cpy\"", MISSING),
        ("NOPID.cbl", "NOPID", "MISSING.", "MISSING", MISSING_MISSING),
    ] {
        let check_line = format!("{file}: preprocessing: COPY {copy} in line 1 was not read, so what it brings in is not known here: give --preprocess, or in a project remove expand = false\n");
        for command in ["check", "lint"] {
            let done = f.command(&[command, "--dialect", "MF", file]);
            assert_eq!((done.status, &*done.all()), (Some(0), &*check_line), "{command} {file}: {done:?}");
        }
        let refused = format!("{file}:1:8: {missing_line}\n");
        let done = f.command(&["run", "--dialect", "MF", file]);
        assert_eq!((done.status, &*done.out, &*done.err), (Some(1), "", &*refused), "run {file}: {done:?}");
        let done = f.command(&["java", "--dialect", "MF", "-o", "made", file]);
        assert_eq!((done.status, &*done.out, &*done.err), (Some(1), "", &*refused), "java {file}: {done:?}");
        match native::options() {
            Ok(o) => {
                let mut args = vec!["compile", "--dialect", "MF"];
                args.extend(o.iter().map(String::as_str));
                args.extend(["-o", "made.exe", file]);
                let done = f.command(&args);
                assert_eq!((done.status, &*done.out, &*done.err), (Some(1), "", &*refused), "compile {file}: {done:?}");
            }
            Err(why) => eprintln!("Skipped: compile: {why}"),
        }
        // --preprocess with a copybook that is not found: the same missing COPY text.
        let not_found = format!("{file}: preprocessing: Missing copybook {book}\n");
        let done = f.command(&["check", "--dialect", "MF", "--preprocess", file]);
        assert_eq!((done.status, &*done.all()), (Some(0), &*not_found), "check --preprocess {file}: {done:?}");
        let done = f.command(&["run", "--dialect", "MF", "--preprocess", file]);
        assert_eq!((done.status, &*done.out, &*done.err), (Some(1), "", &*format!("{not_found}{refused}")), "run --preprocess {file}: {done:?}");
        // The program has its name in the export.
        let source = std::fs::read_to_string(f.0.join(file)).unwrap();
        f.write(&format!("p/{file}"), &source);
        f.write("p/cobaltite.toml", "[project]\nname = \"p\"\nsources = [\".\"]\n\n[source]\ndialect = \"mf\"\n\n[copybooks]\nexpand = false\n");
        let done = f.command(&["export", "--project", "p", "-o", "out"]);
        assert_eq!(done.status, Some(0), "{done:?}");
        let missing_csv = std::fs::read_to_string(f.0.join("out/missing-copybooks.csv")).unwrap();
        assert!(missing_csv.contains(&format!("{file},{program},")), "{file} {program}: {missing_csv}");
    }

    // expand = false in a project: the same.
    let p = Folder::new(
        "withid-project",
        &[("cobaltite.toml", "[project]\nname = \"p\"\nsources = [\".\"]\n\n[source]\ndialect = \"mf\"\n\n[copybooks]\nexpand = false\n"), ("MYMAIN.cbl", WITH_ID)],
    );
    let line = format!("MYMAIN.cbl: preprocessing: {NOT_READ}\n");
    for command in ["check", "lint"] {
        let done = p.command(&[command, "--project", ".", "MYMAIN.cbl"]);
        assert_eq!((done.status, &*done.all()), (Some(0), &*line), "{command}: {done:?}");
    }
}

/// MLF-123: the other shapes keep the result they had: DATA DIVISION, SPECIAL-NAMES, ENVIRONMENT DIVISION
/// with and without PROGRAM-ID, call, program and FUNCTION-ID prototypes, COPY alone, a class, nested
/// programs, REPLACE, a COPY inside the program and no COPY (HHCLCHCALL17, HRLHLHPDF101).
#[test]
fn other_shapes_keep_their_result_mlf_123() {
    let f = Folder::new(
        "others",
        &[
            ("DATA.cbl", "       COPY MISSING.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 A PIC X.\n       PROCEDURE DIVISION.\n           GOBACK.\n"),
            ("SPEC.cbl", "       COPY MISSING.\n       SPECIAL-NAMES. DECIMAL-POINT IS COMMA.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 A PIC X.\n       PROCEDURE DIVISION.\n           GOBACK.\n"),
            ("ENV.cbl", "       COPY MISSING.\n       ENVIRONMENT DIVISION.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 A PIC X.\n       PROCEDURE DIVISION.\n           GOBACK.\n"),
            ("ENVPID.cbl", "       COPY MISSING.\n       ENVIRONMENT DIVISION.\n       PROGRAM-ID. M.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 A PIC X.\n       PROCEDURE DIVISION.\n           GOBACK.\n"),
            ("PROTO.cbl", "       COPY MISSING.\n       PROGRAM-ID. P IS EXTERNAL.\n       DATA DIVISION.\n       LINKAGE SECTION.\n       01 A PIC X.\n       PROCEDURE DIVISION USING A.\n           GOBACK.\n       END PROGRAM P.\n       PROGRAM-ID. MAIN.\n       PROCEDURE DIVISION.\n           DISPLAY \"M\".\n           GOBACK.\n       END PROGRAM MAIN.\n"),
            ("PONLY.cbl", "       COPY MISSING.\n       PROGRAM-ID. P IS EXTERNAL.\n       PROCEDURE DIVISION.\n           GOBACK.\n       END PROGRAM P.\n"),
            ("PROGT.cbl", "       COPY MISSING.\n       PROGRAM-ID. P IS PROTOTYPE.\n       DATA DIVISION.\n       LINKAGE SECTION.\n       01 A PIC X.\n       PROCEDURE DIVISION USING A.\n           GOBACK.\n       END PROGRAM P.\n       PROGRAM-ID. MAIN.\n       PROCEDURE DIVISION.\n           DISPLAY \"M\".\n           GOBACK.\n       END PROGRAM MAIN.\n"),
            ("COPYIDPROTO.cbl", "       COPY MISSING.\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P IS EXTERNAL.\n       DATA DIVISION.\n       LINKAGE SECTION.\n       01 A PIC X.\n       PROCEDURE DIVISION USING A.\n           GOBACK.\n       END PROGRAM P.\n       PROGRAM-ID. MAIN.\n       PROCEDURE DIVISION.\n           DISPLAY \"M\".\n           GOBACK.\n       END PROGRAM MAIN.\n"),
            ("COPYIDPROGT.cbl", "       COPY MISSING.\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P IS PROTOTYPE.\n       DATA DIVISION.\n       LINKAGE SECTION.\n       01 A PIC X.\n       PROCEDURE DIVISION USING A.\n           GOBACK.\n       END PROGRAM P.\n       PROGRAM-ID. MAIN.\n       PROCEDURE DIVISION.\n           DISPLAY \"M\".\n           GOBACK.\n       END PROGRAM MAIN.\n"),
            ("PIDONLY.cbl", "       COPY MISSING.\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P IS EXTERNAL.\n       DATA DIVISION.\n       LINKAGE SECTION.\n       01 A PIC X.\n       PROCEDURE DIVISION USING A.\n           GOBACK.\n       END PROGRAM P.\n"),
            ("FUNCPROTO.cbl", "       COPY MISSING.\n       IDENTIFICATION DIVISION.\n       FUNCTION-ID. F1 IS PROTOTYPE.\n       END FUNCTION F1.\n"),
            ("FUNCNOID.cbl", "       COPY MISSING.\n       FUNCTION-ID. F1 IS PROTOTYPE.\n       END FUNCTION F1.\n"),
            ("BARECOPY.cbl", "       COPY MISSING.\n"),
            ("COPYCLASS.cbl", "       COPY MISSING.\n       IDENTIFICATION DIVISION.\n       CLASS-ID. FOO.\n       END CLASS FOO.\n"),
            ("NESTEDCOPY.cbl", "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. MAIN.\n       PROCEDURE DIVISION.\n           DISPLAY \"A\"\n           COPY MISSING.\n       PROGRAM-ID. SUB.\n       PROCEDURE DIVISION.\n           DISPLAY \"B\"\n           GOBACK.\n       END PROGRAM SUB.\n       END PROGRAM MAIN.\n"),
            ("NESTEDMAIN.cbl", "       COPY MISSING.\n       PROGRAM-ID. MAIN.\n       PROCEDURE DIVISION.\n           DISPLAY \"A\"\n       PROGRAM-ID. SUB.\n       PROCEDURE DIVISION.\n           DISPLAY \"B\"\n           GOBACK.\n       END PROGRAM SUB.\n       END PROGRAM MAIN.\n"),
            ("REPLACE.cbl", "       REPLACE ==A== BY ==B==.\n       PROGRAM-ID. MYMAIN.\n       PROCEDURE DIVISION.\n           DISPLAY \"A\".\n           GOBACK.\n"),
            ("NOID.cbl", "       PROGRAM-ID. MYMAIN.\n       PROCEDURE DIVISION.\n           DISPLAY \"HI\".\n           GOBACK.\n"),
            ("INSIDE.cbl", "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. M.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 A PIC X.\n       COPY MISSING.\n       PROCEDURE DIVISION.\n           GOBACK.\n"),
        ],
    );
    // DATA DIVISION and SPECIAL-NAMES: one program by its file, check only preprocessing, run only the COPY.
    for file in ["DATA.cbl", "SPEC.cbl"] {
        let check_line = format!("{file}: preprocessing: COPY MISSING. in line 1 was not read, so what it brings in is not known here: give --preprocess, or in a project remove expand = false\n");
        let done = f.command(&["check", "--dialect", "MF", file]);
        assert_eq!((done.status, &*done.all()), (Some(0), &*check_line), "{file}: {done:?}");
        let done = f.command(&["run", "--dialect", "MF", file]);
        assert_eq!((done.status, &*done.out, &*done.err), (Some(1), "", &*format!("{file}:1:8: {MISSING_MISSING}\n")), "{file}: {done:?}");
        f.write(&format!("p/{file}"), &std::fs::read_to_string(f.0.join(file)).unwrap());
    }
    f.write("p/cobaltite.toml", "[project]\nname = \"p\"\nsources = [\".\"]\n\n[source]\ndialect = \"mf\"\n\n[copybooks]\nexpand = false\n");
    let done = f.command(&["export", "--project", "p", "-o", "out"]);
    assert_eq!(done.status, Some(0), "{done:?}");
    let csv = std::fs::read_to_string(f.0.join("out/missing-copybooks.csv")).unwrap();
    for name in ["DATA", "SPEC"] {
        assert!(csv.contains(&format!("{name}.cbl,{name},")), "{name}: {csv}");
    }
    // ENVIRONMENT DIVISION without PROGRAM-ID: two units, HRLHLHPDFX01, DAT010 and SCP002 in lint.
    let check_line = format!("ENV.cbl: preprocessing: COPY MISSING. in line 1 was not read, so what it brings in is not known here: give --preprocess, or in a project remove expand = false\n");
    let done = f.command(&["check", "--dialect", "MF", "ENV.cbl"]);
    assert_eq!((done.status, &*done.out, &*done.err), (Some(0), &*format!("ENV.cbl:2:8: uncertain: {NO_PROGRAM_ID}\n"), &*check_line), "{done:?}");
    let done = f.command(&["lint", "--dialect", "MF", "ENV.cbl"]);
    assert_eq!(
        (done.status, &*done.out, &*done.err),
        (
            Some(1),
            &*format!("ENV.cbl:2:8: uncertain: {NO_PROGRAM_ID}\nENV.cbl:5:11: info: data item A is never referenced [DAT010]\nENV.cbl:1:8: warning: program ENV has no END PROGRAM [SCP002]\n"),
            &*check_line
        ),
        "{done:?}"
    );
    let done = f.command(&["run", "--dialect", "MF", "ENV.cbl"]);
    assert_eq!((done.status, &*done.out, &*done.err), (Some(1), "", &*format!("ENV.cbl:1:8: {MISSING_MISSING}\nENV.cbl:2:8: {NO_PROGRAM_ID}\n")), "{done:?}");
    // ENVIRONMENT DIVISION then PROGRAM-ID M: HRLHLHPDF101.
    let envid_line = check_line.replacen("ENV.cbl:", "ENVPID.cbl:", 1);
    let done = f.command(&["check", "--dialect", "MF", "ENVPID.cbl"]);
    assert_eq!((done.status, &*done.out, &*done.err), (Some(1), &*format!("ENVPID.cbl:2:8: problem: {BEFORE_M}\n"), &*envid_line), "{done:?}");
    let done = f.command(&["run", "--dialect", "MF", "ENVPID.cbl"]);
    assert_eq!((done.status, &*done.out, &*done.err), (Some(1), "", &*format!("ENVPID.cbl:1:8: {MISSING_MISSING}\nENVPID.cbl:2:8: {BEFORE_M}\n")), "{done:?}");

    // Call and program prototypes without IDENTIFICATION DIVISION: the skipped PROGRAM-ID problem.
    let proto_check = format!("PROTO.cbl:2:8: problem: PROGRAM-ID. P IS EXTERNAL. is not known in the INPUT-OUTPUT SECTION: the grammar skips it\n");
    let proto_pre = "PROTO.cbl: preprocessing: COPY MISSING. in line 1 was not read, so what it brings in is not known here: give --preprocess, or in a project remove expand = false\n";
    let done = f.command(&["check", "--dialect", "MF", "PROTO.cbl"]);
    assert_eq!((done.status, &*done.out, &*done.err), (Some(1), &*proto_check, proto_pre), "{done:?}");
    let proto_run = format!(
        "PROTO.cbl:2:8: not understood: PROGRAM-ID. P IS EXTERNAL\nPROTO.cbl:1:8: {MISSING_MISSING}\nPROTO.cbl:2:8: something is missing here: PROGRAM-ID\nPROTO.cbl:2:20: something is missing here: P\nPROTO.cbl:2:22: something is missing here: IS\nPROTO.cbl:2:25: something is missing here: EXTERNAL\nPROTO.cbl:2:8: PROGRAM-ID. P IS EXTERNAL. is not known in the INPUT-OUTPUT SECTION: the grammar skips it\n"
    );
    let done = f.command(&["run", "--dialect", "MF", "PROTO.cbl"]);
    assert_eq!((done.status, &*done.out, &*done.err), (Some(1), "", &*proto_run), "{done:?}");
    let done = f.command(&["check", "--dialect", "MF", "PONLY.cbl"]);
    assert!(done.status == Some(1) && done.all().contains("PONLY.cbl:2:8: problem: PROGRAM-ID. P IS EXTERNAL. is not known in the INPUT-OUTPUT SECTION: the grammar skips it"), "{done:?}");
    let done = f.command(&["run", "--dialect", "MF", "PONLY.cbl"]);
    assert!(done.status == Some(1) && done.out.is_empty() && done.err.contains("PONLY.cbl:2:8: not understood: PROGRAM-ID. P IS EXTERNAL") && done.err.contains("PROGRAM-ID. P IS EXTERNAL. is not known in the INPUT-OUTPUT SECTION"), "{done:?}");
    let done = f.command(&["check", "--dialect", "MF", "PROGT.cbl"]);
    assert!(done.status == Some(1) && done.all().contains("PROGT.cbl:2:8: problem: PROGRAM-ID. P IS PROTOTYPE. is not known in the INPUT-OUTPUT SECTION: the grammar skips it"), "{done:?}");
    let done = f.command(&["run", "--dialect", "MF", "PROGT.cbl"]);
    assert!(done.status == Some(1) && done.out.is_empty() && done.err.contains("PROGT.cbl:2:8: not understood: PROGRAM-ID. P IS PROTOTYPE") && done.err.contains("PROGRAM-ID. P IS PROTOTYPE. is not known in the INPUT-OUTPUT SECTION"), "{done:?}");

    // Call and program prototypes behind IDENTIFICATION DIVISION: today's copybook fallback.
    for file in ["COPYIDPROTO.cbl", "COPYIDPROGT.cbl", "PIDONLY.cbl"] {
        let parse = f.command(&["parse", "--dialect", "MF", file]);
        assert!(parse.status == Some(0) && parse.out.contains("<copybook>") && !parse.out.contains("<compilationGroup>"), "{file}: {parse:?}");
        let line = format!("{file}: preprocessing: COPY MISSING. in line 1 was not read, so what it brings in is not known here: give --preprocess, or in a project remove expand = false\n");
        for command in ["check", "lint"] {
            let done = f.command(&[command, "--dialect", "MF", file]);
            assert_eq!((done.status, &*done.all()), (Some(0), &*line), "{command} {file}: {done:?}");
        }
    }
    for file in ["COPYIDPROTO.cbl", "COPYIDPROGT.cbl"] {
        let done = f.command(&["run", "--dialect", "MF", file]);
        assert_eq!((done.status, &*done.out, &*done.err), (Some(0), "M\n", ""), "{file}: {done:?}");
    }
    let done = f.command(&["run", "--dialect", "MF", "PIDONLY.cbl"]);
    assert_eq!((done.status, &*done.out, &*done.err), (Some(1), "", "PIDONLY.cbl:0:0: there is no program, only prototypes, which are never executed (HRLHLHPDF601)\n"), "{done:?}");

    // FUNCTION-ID prototypes, with and without IDENTIFICATION DIVISION: a compilation group and its message.
    for (file, line_of_prototype, name) in [("FUNCPROTO.cbl", 3, "FUNCPROTO"), ("FUNCNOID.cbl", 2, "FUNCNOID")] {
        let parse = f.command(&["parse", "--dialect", "MF", file]);
        assert!(parse.status == Some(0) && parse.out.contains("<compilationGroup>") && !parse.out.contains("<copybook>"), "{file}: {parse:?}");
        let check_line = format!("{file}: preprocessing: COPY MISSING. in line 1 was not read, so what it brings in is not known here: give --preprocess, or in a project remove expand = false\n");
        let uncertain = format!("{file}:{line_of_prototype}:8: uncertain: {FUNCTION_PROTO}\n");
        let done = f.command(&["check", "--dialect", "MF", file]);
        assert_eq!((done.status, &*done.out, &*done.err), (Some(0), &*uncertain, &*check_line), "{file}: {done:?}");
        let lint = format!("{uncertain}{file}:1:8: warning: program {name} has no END PROGRAM [SCP002]\n");
        let done = f.command(&["lint", "--dialect", "MF", file]);
        assert_eq!((done.status, &*done.out, &*done.err), (Some(1), &*lint, &*check_line), "{file}: {done:?}");
        let run = format!("{file}:{line_of_prototype}:8: {FUNCTION_PROTO}\n");
        let done = f.command(&["run", "--dialect", "MF", file]);
        assert_eq!((done.status, &*done.out, &*done.err), (Some(1), "", &*run), "{file}: {done:?}");
    }

    // COPY alone keeps the sentences-alone refusal.
    let parse = f.command(&["parse", "--dialect", "MF", "BARECOPY.cbl"]);
    assert!(parse.status == Some(0) && parse.out.contains("<procedureWithoutHeader") && parse.out.contains("<copyStatement>"), "{parse:?}");
    let done = f.command(&["check", "--dialect", "MF", "BARECOPY.cbl"]);
    assert_eq!((done.status, &*done.all()), (Some(0), "BARECOPY.cbl: preprocessing: COPY MISSING. in line 1 was not read, so what it brings in is not known here: give --preprocess, or in a project remove expand = false\n"), "{done:?}");
    let done = f.command(&["run", "--dialect", "MF", "BARECOPY.cbl"]);
    assert_eq!((done.status, &*done.out, &*done.err), (Some(1), "", "BARECOPY.cbl:1:8: not supported: a program of sentences alone, without the header of its Procedure Division (HRLHLHPDF601)\n"), "{done:?}");

    // COPY before a class: the same words and exit; the COPY node is under identificationDivision.
    let parse = f.command(&["parse", "--dialect", "MF", "COPYCLASS.cbl"]);
    let inside = parse.out.split("<identificationDivision>").nth(1).and_then(|s| s.split("</identificationDivision>").next()).unwrap_or("");
    assert!(parse.status == Some(0) && inside.contains("<copyStatement>"), "{parse:?}");
    let copy_line = "COPYCLASS.cbl: preprocessing: COPY MISSING. in line 1 was not read, so what it brings in is not known here: give --preprocess, or in a project remove expand = false\n";
    let done = f.command(&["check", "--dialect", "MF", "COPYCLASS.cbl"]);
    assert_eq!((done.status, &*done.all()), (Some(0), copy_line), "{done:?}");
    let done = f.command(&["lint", "--dialect", "MF", "COPYCLASS.cbl"]);
    assert_eq!((done.status, &*done.out, &*done.err), (Some(1), "COPYCLASS.cbl:1:8: warning: program COPYCLASS has no END PROGRAM [SCP002]\n", copy_line), "{done:?}");
    let done = f.command(&["run", "--dialect", "MF", "COPYCLASS.cbl"]);
    assert_eq!((done.status, &*done.out, &*done.err), (Some(1), "", &*format!("COPYCLASS.cbl:1:8: {MISSING_MISSING}\nCOPYCLASS.cbl:3:18: FOO is not a class in the CLASS-CONTROL paragraph\n")), "{done:?}");

    // Nested programs: a COPY before a nested program is unchanged; a main program with a leading COPY
    // is read, and its nested program is as without COPY.
    let done = f.command(&["check", "--dialect", "MF", "NESTEDCOPY.cbl"]);
    assert_eq!(
        (done.status, &*done.all()),
        (Some(0), "NESTEDCOPY.cbl: preprocessing: COPY MISSING. in line 5 was not read, so what it brings in is not known here: give --preprocess, or in a project remove expand = false\n"),
        "{done:?}"
    );
    let done = f.command(&["run", "--dialect", "MF", "NESTEDCOPY.cbl"]);
    assert_eq!((done.status, &*done.out, &*done.err), (Some(1), "", &*format!("NESTEDCOPY.cbl:5:12: {MISSING_NO_DOT}\n")), "{done:?}");
    let done = f.command(&["check", "--dialect", "MF", "NESTEDMAIN.cbl"]);
    assert_eq!(
        (done.status, &*done.out, &*done.err),
        (
            Some(0),
            "NESTEDMAIN.cbl:6:8: uncertain: not supported: what starts here is not a program, as it has no PROGRAM-ID, and only the first one of a file can have the name of the file (HRLHLHPDFX01)\n",
            "NESTEDMAIN.cbl: preprocessing: COPY MISSING. in line 1 was not read, so what it brings in is not known here: give --preprocess, or in a project remove expand = false\n"
        ),
        "{done:?}"
    );
    let done = f.command(&["run", "--dialect", "MF", "NESTEDMAIN.cbl"]);
    assert_eq!((done.status, &*done.out, &*done.err), (Some(1), "", &*format!("NESTEDMAIN.cbl:1:8: {MISSING_MISSING}\nNESTEDMAIN.cbl:6:8: {NO_PROGRAM_ID}\n")), "{done:?}");

    // REPLACE before PROGRAM-ID, no COPY, and a COPY inside the program: unchanged.
    let replace_line = "REPLACE.cbl: preprocessing: REPLACE ==A== BY ==B==. in line 1 was not read, so what it brings in is not known here: give --preprocess, or in a project remove expand = false\n";
    let done = f.command(&["check", "--dialect", "MF", "REPLACE.cbl"]);
    assert_eq!((done.status, &*done.all()), (Some(0), replace_line), "{done:?}");
    let done = f.command(&["lint", "--dialect", "MF", "REPLACE.cbl"]);
    assert_eq!((done.status, &*done.out, &*done.err), (Some(1), "REPLACE.cbl:1:8: warning: program REPLACE has no END PROGRAM [SCP002]\n", replace_line), "{done:?}");
    let done = f.command(&["run", "--dialect", "MF", "REPLACE.cbl"]);
    assert_eq!((done.status, &*done.out, &*done.err), (Some(1), "", "REPLACE.cbl:1:8: something is missing here: REPLACE ==A== BY ==B==. (it was not done: that needs --preprocess, or a project without expand = false)\n"), "{done:?}");
    let done = f.command(&["check", "--dialect", "MF", "NOID.cbl"]);
    assert_eq!((done.status, &*done.all()), (Some(0), ""), "{done:?}");
    let done = f.command(&["run", "--dialect", "MF", "NOID.cbl"]);
    assert_eq!((done.status, &*done.out, &*done.err), (Some(0), "HI\n", ""), "{done:?}");
    let done = f.command(&["format", "--dialect", "MF", "--check", "NOID.cbl"]);
    assert_eq!((done.status, &*done.all()), (Some(0), "1 files, 0 would be changed, 0 not formatted\n"), "{done:?}");
    let done = f.command(&["check", "--dialect", "MF", "--preprocess", "INSIDE.cbl"]);
    assert_eq!((done.status, &*done.all()), (Some(0), "INSIDE.cbl: preprocessing: Missing copybook MISSING\n"), "{done:?}");
    let done = f.command(&["run", "--dialect", "MF", "--preprocess", "INSIDE.cbl"]);
    assert_eq!(
        (done.status, &*done.out, &*done.err),
        (Some(1), "", &*format!("INSIDE.cbl: preprocessing: Missing copybook MISSING\nINSIDE.cbl:6:8: {MISSING_MISSING}\n")),
        "{done:?}"
    );
}
