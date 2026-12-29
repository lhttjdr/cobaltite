//! What counts as a program: text before the header of a program, sources without a program, and programs which do nothing, in every
//! command which takes a source. design/program-structure.md, "Units which do nothing"; the rows are in
//! design/cases/program-structure.tsv, and those which are one program with one result in `structure_cases.txt`.

use std::path::PathBuf;
use std::process::Command;

use serde_json::{json, Value};

mod native;

const M: &str = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nPROCEDURE DIVISION.\nDISPLAY \"A\"\nGOBACK.\n";
const CLASS_CONTROL: &str = "CLASS-CONTROL.\nK IS CLASS \"k\".\n";
const NO_PROGRAM: &str = "there is no program";
/// The ten dialects of `--dialect`.
const DIALECTS: [&str; 10] = ["MF", "IBM", "ILE", "GC", "ACU", "RM", "FUJITSU", "HITACHI", "TANDEM", "ISO"];

struct Folder(PathBuf);

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// How a command ended.
#[derive(Debug)]
struct Done {
    status: Option<i32>,
    out: String,
    err: String,
}

impl Folder {
    fn new(name: &str, files: &[(&str, &str)]) -> Folder {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("source-units-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let folder = Folder(dir);
        std::fs::create_dir_all(&folder.0).unwrap();
        files.iter().for_each(|(file, text)| folder.write(file, text));
        folder
    }

    fn write(&self, file: &str, text: &str) {
        let path = self.0.join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    fn command(&self, args: &[&str]) -> Done {
        let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        for name in ["COBDIR", "COBOPT", "COBCPY", "MFCROW_DISABLE", "MFCROW_CONFIG", "ORACLE_HOME"] {
            c.env_remove(name);
        }
        let o = c.args(args).current_dir(&self.0).output().unwrap();
        // Which rules are only assumed is told for the dialect, not for the source.
        let err = String::from_utf8_lossy(&o.stderr).replace("\r\n", "\n");
        let err: String = err.lines().filter(|l| !l.starts_with("What the program does may depend on rules which are only assumed")).map(|l| format!("{l}\n")).collect();
        // Some commands name a file by its whole path.
        let here = format!("{}/", self.0.canonicalize().unwrap().display());
        Done { status: o.status.code(), out: String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n").replace(&here, ""), err: err.replace(&here, "") }
    }

    /// `way` with a source in free format.
    fn free(&self, way: &[&str], dialect: &str, files: &[&str]) -> Done {
        self.command(&[way, &["--format", "free", "--dialect", dialect], files].concat())
    }

    /// The diagnostics of `check --json`, and its exit status.
    fn json(&self, command: &str, dialect: &str, more: &[&str]) -> (Vec<Value>, Option<i32>) {
        let done = self.free(&[command, "--json"], dialect, more);
        let document: Value = serde_json::from_str(&done.out).unwrap_or_else(|e| panic!("{e}: {done:?}"));
        assert_eq!(document["exit"].as_i64(), done.status.map(i64::from));
        (document["diagnostics"].as_array().unwrap().clone(), done.status)
    }

    /// The manifest of `analyze` of a project whose sources are in `src`, the ids of its graph, and standard error.
    fn analyze(&self, dialect: &str) -> (Value, Vec<String>, String) {
        self.write("cobaltite.toml", &project(dialect));
        let done = self.command(&["analyze", "--compress", "none", "-o", "graph"]);
        assert_eq!(done.status, Some(0), "{done:?}");
        let manifest: Value = serde_json::from_str(&std::fs::read_to_string(self.0.join("graph/manifest.json")).unwrap()).unwrap();
        let text = std::fs::read_to_string(self.0.join("graph/graph.ndjson")).unwrap();
        let ids = text.lines().filter_map(|l| serde_json::from_str::<Value>(l).ok()).filter_map(|n| n["id"].as_str().map(str::to_string)).collect();
        (manifest["units"].clone(), ids, done.err)
    }
}

fn project(dialect: &str) -> String {
    // The rules of some dialects are not known, so a project takes only their syntax.
    let source = match dialect {
        "ILE" | "ACU" | "TANDEM" | "ISO" => format!("dialect = \"ibm\"\nsyntax = \"{dialect}\"\n"),
        _ => format!("dialect = \"{}\"\n", dialect.to_lowercase()),
    };
    format!("[project]\nname = \"t\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\n{source}\n[copybooks]\npaths = [\"copy\"]\n")
}

/// The ways which execute or translate a program, and the file or folder which each may write.
fn ways() -> Vec<(Vec<&'static str>, &'static str)> {
    let mut all = vec![(vec!["run"], "none"), (vec!["java", "-o", "made"], "made")];
    match native::options() {
        Ok(o) => all.push(([vec!["compile", "-o", "made.exe"], o.iter().map(|o| &**o).collect()].concat(), "made.exe")),
        Err(why) => eprintln!("Skipped: compile, {why}"),
    }
    all
}

fn lost(before: &str, class_control: bool, remedy: &str) -> String {
    let class_control = if class_control { ", and CLASS-CONTROL belongs to the Environment Division (HRLHLHOOXT04)" } else { "" };
    format!("the text before {before} is a program of its own without PROGRAM-ID and PROCEDURE DIVISION, which does nothing: the divisions of a source unit are in the order Identification, Environment, Data and Procedure Division (HRLHLHPDF101){class_control}; {remedy}")
}

/// STR-229 (HRLHLHPDF101): run, compile and java tell it with the same words, end with 1 and write nothing, check and lint as a
/// problem, `check --json --for` as one error of the three commands, analyze in `warnings` as `check --json`, with both units in
/// the graph; flow and uses show both units too.
#[test]
fn text_before_a_program_is_told_in_the_same_words() {
    let texts = [(CLASS_CONTROL, true, "put it behind PROGRAM-ID M"), ("ENVIRONMENT DIVISION.\n", false, "put it behind PROGRAM-ID M"), ("DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X.\n", false, "put it behind PROGRAM-ID M"), ("IDENTIFICATION DIVISION.\n", false, "leave it out")];
    for (k, (text, class_control, remedy)) in texts.into_iter().enumerate() {
        let f = Folder::new(&format!("lost-{k}"), &[("src/L.cbl", &format!("{text}{M}"))]);
        let told = lost("PROGRAM-ID M", class_control, remedy);
        for (way, made) in ways() {
            let done = f.free(&way, "MF", &["src/L.cbl"]);
            assert_eq!((done.status, &*done.out, &*done.err), (Some(1), "", &*format!("src/L.cbl:1:1: {told}\n")), "{way:?}");
            assert!(!f.0.join(made).exists() || std::fs::read_dir(f.0.join(made)).is_ok_and(|mut d| d.next().is_none()), "{way:?} wrote");
        }
        for command in ["check", "lint"] {
            let done = f.free(&[command], "MF", &["src/L.cbl"]);
            assert_eq!(done.status, Some(1), "{command}");
            assert!(done.out.lines().any(|l| l.ends_with(&format!("L.cbl:1:1: problem: {told}"))), "{command}: {done:?}");
        }
        let (diagnostics, status) = f.json("check", "MF", &["--for", "run,compile,java", "src/L.cbl"]);
        let [one] = &diagnostics[..] else { panic!("{diagnostics:?}") };
        assert_eq!((status, &one["severity"], &one["id"], &one["text"], &one["refused_by"]), (Some(1), &json!("error"), &json!("check.program.lost-text"), &json!(told), &json!(["run", "compile", "java"])));
        let (units, ids, err) = f.analyze("MF");
        let (diagnostics, _) = f.json("check", "MF", &["src/L.cbl"]);
        assert_eq!(units["src/L.cbl"]["warnings"], json!(diagnostics));
        assert_eq!(err, format!("src/L.cbl:1:1: error: {told}\n"));
        let programs: Vec<&String> = ids.iter().filter(|i| i.starts_with("program:L")).collect();
        assert!(programs.len() >= 2, "{ids:?}");
        for command in ["flow", "uses"] {
            let done = f.free(&[command], "MF", &["src/L.cbl"]);
            assert!(done.status == Some(0) && done.out.contains("PROGRAM L\n") && done.out.contains("PROGRAM M\n"), "{command}: {done:?}");
        }
    }
}

/// STR-246 (HRLHLHPDF101, HRLHLHOOXT04): what the message tells to do is right for each kind of unit behind the text, and for text
/// with a header of its own: the source is a program or class then, and what runs shows its line.
#[test]
fn the_remedy_is_right_for_each_unit() {
    let environment = "ENVIRONMENT DIVISION.\n";
    let own_header = "IDENTIFICATION DIVISION.\n";
    let body = "PROCEDURE DIVISION.\nDISPLAY \"A\"\nGOBACK.\n";
    let class = "CLASS-ID. C INHERITS FROM K.\n";
    let function = ("FUNCTION-ID. F.\n", "DATA DIVISION.\nLINKAGE SECTION.\n01 X PIC 9.\nPROCEDURE DIVISION RETURNING X.\nMOVE 1 TO X\nGOBACK.\nEND FUNCTION F.\n");
    let prototype = ("PROGRAM-ID. P IS EXTERNAL.\n", "PROCEDURE DIVISION.\nEND PROGRAM P.\n");
    // Java does not take functions of the user yet, and a class alone is not started.
    let without_header = "put it behind PROGRAM-ID M, without its header IDENTIFICATION DIVISION";
    for (k, (wrong, remedy, right, runs)) in [
        (format!("{own_header}{environment}PROGRAM-ID. M.\n{body}"), without_header, format!("PROGRAM-ID. M.\n{environment}{body}"), &["run", "java", "compile"][..]),
        (format!("{own_header}{environment}{own_header}PROGRAM-ID. M.\n{body}"), without_header, format!("{own_header}PROGRAM-ID. M.\n{environment}{body}"), &["run", "java", "compile"][..]),
        (format!("{own_header}AUTHOR. ME.\n{own_header}PROGRAM-ID. M.\n{body}"), without_header, format!("{own_header}PROGRAM-ID. M.\nAUTHOR. ME.\n{body}"), &["run", "java", "compile"][..]),
        (format!("{CLASS_CONTROL}{class}END CLASS C.\n"), "put it behind CLASS-ID C", format!("{class}{CLASS_CONTROL}END CLASS C.\n"), &[]),
        (format!("{environment}{}{}PROGRAM-ID. M.\n{body}", function.0, function.1), "put it behind FUNCTION-ID F", format!("{}{environment}{}PROGRAM-ID. M.\n{body}", function.0, function.1), &["run", "compile"]),
        (format!("{environment}{}{}PROGRAM-ID. M.\n{body}", prototype.0, prototype.1), "put it behind PROGRAM-ID P", format!("{}{environment}{}PROGRAM-ID. M.\n{body}", prototype.0, prototype.1), &["run", "java", "compile"]),
    ].into_iter().enumerate() {
        let f = Folder::new(&format!("remedy-{k}"), &[("WRONG.cbl", &wrong), ("RIGHT.cbl", &right)]);
        let done = f.free(&["check"], "MF", &["WRONG.cbl"]);
        let is_told = done.out.lines().any(|l| l.contains("WRONG.cbl:1:1: problem: the text before ") && l.ends_with(&format!("; {remedy}")));
        assert!(done.status == Some(1) && is_told, "{wrong}: {done:?}");
        let done = f.free(&["check"], "MF", &["RIGHT.cbl"]);
        assert!(done.status == Some(0) && !done.out.contains("the text before"), "{right}: {done:?}");
        for (way, _) in ways().iter().filter(|(way, _)| runs.contains(&way[0])) {
            let done = f.free(way, "MF", &["RIGHT.cbl"]);
            assert_eq!(done.status, Some(0), "{right} {way:?}: {done:?}");
            assert_eq!(done.out, if way[0] == "run" { "A\n" } else { "" }, "{right} {way:?}");
        }
    }
}

/// STR-230 (HRLHLHPDF101): the place told is that of the text: in the copybook, or behind comments and directives.
#[test]
fn the_place_is_that_of_the_text() {
    let f = Folder::new("places", &[
        ("HEAD.cpy", &format!("*> THE CLASSES\n{CLASS_CONTROL}")),
        ("COPIED.cbl", &format!("COPY HEAD.\n{M}")),
        ("BEHIND.cbl", &format!("$SET NOTRUNC\n*> A NOTE\n\n  {CLASS_CONTROL}{M}")),
        ("PART.cbl", &format!("$IF NOWHERE DEFINED\nDATA DIVISION.\n$ELSE\n{CLASS_CONTROL}$END\n{M}")),
    ]);
    let told = lost("PROGRAM-ID M", true, "put it behind PROGRAM-ID M");
    for (file, place) in [("COPIED.cbl", "HEAD.cpy:2:1"), ("BEHIND.cbl", "BEHIND.cbl:4:3"), ("PART.cbl", "PART.cbl:4:1")] {
        for (way, _) in ways() {
            let done = f.free(&[&way[..], &["--preprocess"]].concat(), "MF", &[file]);
            assert_eq!((done.status, &*done.err), (Some(1), &*format!("{place}: {told}\n")), "{file} {way:?}");
        }
        let done = f.free(&["check", "--preprocess"], "MF", &[file]);
        assert!(done.status == Some(1) && done.out.lines().any(|l| l.ends_with(&format!("{place}: problem: {told}"))), "{file}: {done:?}");
    }
}

/// STR-231 (HRLHLHPDF101): what may stand before a program: REPLACE, and a part which `$IF` leaves out.
#[test]
fn what_may_stand_before_a_program() {
    let f = Folder::new("before", &[("R.cbl", &format!("REPLACE ==XX== BY ==YY==.\n{M}")), ("I.cbl", &format!("$IF NOWHERE DEFINED\n{CLASS_CONTROL}$END\n{M}"))]);
    for file in ["R.cbl", "I.cbl"] {
        let done = f.free(&["run", "--preprocess"], "MF", &[file]);
        assert_eq!((done.status, &*done.out, &*done.err), (Some(0), "A\n", ""), "{file}");
        let done = f.free(&["check", "--preprocess"], "MF", &[file]);
        assert_eq!((done.status, &*done.out, &*done.err), (Some(0), "", ""), "{file}");
    }
}

/// STR-232 and STR-233: a program without a Procedure Division is valid (HRLHLHPDF601) and does nothing. Where it has no name, or
/// contains or precedes another one without its end marker (HRLHLHPDF102), each command warns; with a name and its end none does.
#[test]
fn a_program_which_does_nothing_is_told() {
    let unended = "E has neither a PROCEDURE DIVISION nor END PROGRAM before PROGRAM-ID M, so it does nothing: a source unit before another one has its end marker (HRLHLHPDF102)";
    let contains = "E has no PROCEDURE DIVISION, so it does nothing, and PROGRAM-ID M in it is not executed: a program contains others only in its Procedure Division (HRLHLHPDF101)";
    let nameless = "a program without PROGRAM-ID and PROCEDURE DIVISION, which does nothing (HRLHLHPDF601)";
    let e = "PROGRAM-ID. E.\n";
    for (k, (source, told)) in [
        (format!("{e}PROGRAM-ID. M.\nPROCEDURE DIVISION.\nGOBACK.\n"), Some(unended)),
        (format!("{e}{M}"), Some(unended)),
        (format!("{e}{M}END PROGRAM M.\nEND PROGRAM E.\n"), Some(contains)),
        ("ENVIRONMENT DIVISION.\n".to_string(), Some(nameless)),
        (format!("ENVIRONMENT DIVISION.\nEND PROGRAM.\n{M}"), Some(nameless)),
        (e.to_string(), None),
        (format!("{e}END PROGRAM E.\n{M}"), None),
    ].into_iter().enumerate() {
        let f = Folder::new(&format!("idle-{k}"), &[("src/E.cbl", &source)]);
        let warned = told.map(|t| format!("src/E.cbl:1:1: warning: {t}\n")).unwrap_or_default();
        for (way, _) in ways() {
            let done = f.free(&way, "MF", &["src/E.cbl"]);
            assert_eq!(done.status, Some(0), "{source}: {done:?}");
            assert!(done.out.is_empty() && done.err == warned, "{source} {way:?}: {done:?}");
        }
        let done = f.free(&["check"], "MF", &["src/E.cbl"]);
        assert_eq!(done.status, Some(0), "{done:?}");
        assert_eq!(done.out.lines().filter(|l| told.is_some_and(|t| l.ends_with(&format!("E.cbl:1:1: uncertain: {t}")))).count(), usize::from(told.is_some()), "{done:?}");
        assert!(told.is_some() || done.out.is_empty(), "{done:?}");
        let (diagnostics, status) = f.json("check", "MF", &["--for", "run,compile,java", "src/E.cbl"]);
        assert!(status == Some(0) && diagnostics.iter().filter(|d| d["id"] == "check.program.does-nothing").count() == usize::from(told.is_some()), "{diagnostics:?}");
        let (units, _, err) = f.analyze("MF");
        assert_eq!((units["src/E.cbl"]["warnings"].as_array().unwrap().len(), &*err), (usize::from(told.is_some()), &*warned));
    }
}

/// STR-234 and STR-235: a unit without PROGRAM-ID, before the program or behind it. The dialects which can be executed refuse it; only
/// Micro Focus gives a page of its own. check, lint and analyze tell it for every dialect.
#[test]
fn each_dialect_tells_a_unit_without_program_id() {
    let own = "not supported: what starts here is not a program, as it has no PROGRAM-ID";
    let by_file = ", and only the first one of a file can have the name of the file (HRLHLHPDFX01)";
    for dialect in DIALECTS {
        for (name, source, place) in [("FRONT", format!("ENVIRONMENT DIVISION.\n{M}"), "1:1"), ("BEHIND", format!("{M}END PROGRAM M.\nDISPLAY \"B\".\n"), "7:1")] {
            if dialect == "MF" && name == "FRONT" {
                continue;
            }
            let f = Folder::new(&format!("units-{dialect}-{name}"), &[("src/U.cbl", &source)]);
            let told = format!("{own}{}", if dialect == "MF" { by_file } else { "" });
            for (way, _) in ways() {
                let done = f.free(&way, dialect, &["src/U.cbl"]);
                assert!(done.status.is_some_and(|s| s != 0) && done.out.is_empty(), "{dialect} {name} {way:?}: {done:?}");
                // The others have no rules for executing programs, which is told first.
                if ["MF", "IBM", "GC", "RM"].contains(&dialect) {
                    assert_eq!(done.err, format!("src/U.cbl:{place}: {told}\n"), "{dialect} {name} {way:?}");
                }
            }
            for command in ["check", "lint"] {
                let done = f.free(&[command], dialect, &["src/U.cbl"]);
                assert!(done.out.lines().any(|l| l.ends_with(&format!("U.cbl:{place}: uncertain: {told}"))), "{dialect} {name} {command}: {done:?}");
                assert!(command == "lint" || done.status == Some(0), "{dialect} {name}: {done:?}");
            }
            let (units, _, err) = f.analyze(dialect);
            let warnings = units["src/U.cbl"]["warnings"].as_array().unwrap().clone();
            assert!(warnings.iter().any(|w| w["id"] == "check.program.not-executed" && w["text"] == told), "{dialect} {name}: {warnings:?}");
            assert!(err.contains(&format!("src/U.cbl:{place}: warning: {told}\n")), "{dialect} {name}: {err}");
        }
    }
}

/// STR-236: Enterprise COBOL draws contained programs also behind a program without a Procedure Division (Language Reference 6.4,
/// p. 84), so check has nothing to tell of the order.
#[test]
fn a_contained_program_of_ibm_is_not_told() {
    let f = Folder::new("ibm", &[("E.cbl", &format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. E.\n{M}END PROGRAM M.\nEND PROGRAM E.\n"))]);
    let done = f.free(&["check"], "IBM", &["E.cbl"]);
    assert_eq!((done.status, &*done.out, &*done.err), (Some(0), "", ""));
}

/// STR-237: a compilation group can have no source unit (HRLHLHPDF101), so check, lint and analyze only warn; run, compile and java
/// have nothing to execute. In every dialect.
#[test]
fn no_program_is_told_by_every_command() {
    let sources = [("EMPTY", ""), ("LINES", "\n\n"), ("NOTE", "*> ONLY A NOTE\n"), ("ENTRIES", "01 A PIC X.\n01 B PIC X.\n")];
    for dialect in DIALECTS {
        for (name, source) in sources.into_iter().chain((dialect == "MF").then_some(("SET", "$SET NOTRUNC\n"))) {
            let f = Folder::new(&format!("none-{dialect}-{name}"), &[("src/N.cbl", source)]);
            for (way, _) in ways() {
                let done = f.free(&way, dialect, &["src/N.cbl"]);
                assert!(done.status.is_some_and(|s| s != 0) && done.out.is_empty() && !done.err.is_empty(), "{dialect} {name} {way:?}: {done:?}");
                if ["MF", "IBM", "GC", "RM"].contains(&dialect) {
                    assert_eq!((done.status, &*done.err), (Some(1), &*format!("src/N.cbl:0:0: {NO_PROGRAM}\n")), "{dialect} {name} {way:?}");
                }
            }
            for command in ["check", "lint"] {
                let done = f.free(&[command], dialect, &["src/N.cbl"]);
                assert_eq!((done.status, &*done.out), (Some(0), ""), "{dialect} {name} {command}: {done:?}");
                assert_eq!(done.err.matches(&format!("src/N.cbl: warning: {NO_PROGRAM}\n")).count(), 1, "{dialect} {name} {command}: {done:?}");
                let (diagnostics, status) = f.json(command, dialect, &["src/N.cbl"]);
                let told: Vec<&Value> = diagnostics.iter().filter(|d| d["id"] == "check.program.none").collect();
                assert!(status == Some(0) && told.len() == 1 && told[0]["severity"] == "warning" && told[0]["text"] == NO_PROGRAM, "{dialect} {name} {command}: {diagnostics:?}");
            }
            if dialect == "MF" {
                let (diagnostics, status) = f.json("check", dialect, &["--for", "run,compile,java", "src/N.cbl"]);
                let [one] = &diagnostics[..] else { panic!("{name}: {diagnostics:?}") };
                assert_eq!((status, &one["text"], &one["refused_by"]), (Some(1), &json!(NO_PROGRAM), &json!(["run", "compile", "java"])), "{name}");
            }
            let (units, _, err) = f.analyze(dialect);
            let warnings = units["src/N.cbl"]["warnings"].as_array().unwrap().clone();
            assert!(warnings.iter().any(|w| w["id"] == "check.program.none" && w["position"] == json!({ "file": "src/N.cbl", "copy": [] })), "{dialect} {name}: {warnings:?}");
            assert!(err.contains(&format!("src/N.cbl: warning: {NO_PROGRAM}\n")), "{dialect} {name}: {err}");
        }
    }
}

/// STR-238: a copybook has no program, and nothing is told of it: by its extension, by the folder of copybooks, in a folder with
/// programs, and with the extensions of a project.
#[test]
fn copybooks_are_no_fault() {
    let entry = "01 REC PIC X(4).\n";
    let f = Folder::new("copybooks", &[("copy/REC.cpy", entry), ("copy/NOTE.cpy", "*> A NOTE\n"), ("copy/ROW.cbl", entry), ("all/P.cbl", M), ("all/REC.cpy", entry), ("src/P.cbl", M), ("src/REC.inc", entry)]);
    f.write("cobaltite.toml", &format!("{}extensions = [\"inc\", \"cpy\"]\n", project("MF")));
    for command in ["check", "lint"] {
        for given in [&["copy/REC.cpy"][..], &["copy/NOTE.cpy"], &["-I", "copy", "copy/ROW.cbl"], &["all"]] {
            for dialect in ["MF", "IBM"] {
                let done = f.free(&[command], dialect, given);
                assert_eq!((done.status, &*done.out, &*done.err), (Some(0), "", ""), "{command} {given:?} {dialect}");
            }
        }
        for given in ["copy/REC.cpy", "copy/ROW.cbl", "src/REC.inc", "src/P.cbl"] {
            let done = f.command(&[command, "--project", ".", given]);
            assert_eq!((done.status, &*done.out, &*done.err), (Some(0), "", ""), "{command} {given} of the project");
        }
    }
    let done = f.command(&["analyze", "-o", "graph"]);
    assert_eq!((done.status, &*done.err), (Some(0), ""));
}

/// STR-239 (HRLHLHPDF101): the source without a program is named, wherever it stands among the others.
#[test]
fn one_of_several_sources_has_no_program() {
    let f = Folder::new("several", &[("P.cbl", M), ("NONE.cbl", ""), ("LOST.cbl", &format!("{CLASS_CONTROL}{}", M.replace(" M.", " L.")))]);
    for files in [["P.cbl", "NONE.cbl"], ["NONE.cbl", "P.cbl"]] {
        for (way, _) in ways() {
            let done = f.free(&way, "MF", &files);
            assert_eq!((done.status, &*done.out, &*done.err), (Some(1), "", &*format!("NONE.cbl:0:0: {NO_PROGRAM}\n")), "{way:?} {files:?}");
        }
        let done = f.free(&["check"], "MF", &files);
        assert_eq!((done.status, &*done.out, &*done.err), (Some(0), "", &*format!("NONE.cbl: warning: {NO_PROGRAM}\n")), "{files:?}");
    }
    let told = lost("PROGRAM-ID L", true, "put it behind PROGRAM-ID L");
    for files in [["P.cbl", "LOST.cbl"], ["LOST.cbl", "P.cbl"]] {
        for (way, _) in ways() {
            let done = f.free(&way, "MF", &files);
            assert_eq!((done.status, &*done.out, &*done.err), (Some(1), "", &*format!("LOST.cbl:1:1: {told}\n")), "{way:?} {files:?}");
        }
    }
}

/// STR-240 (HRLHLHPDF101): `cobaltite test` refuses such sources as `run` does.
#[test]
fn cobaltite_test_refuses_them() {
    let f = Folder::new("test", &[("NONE.cbl", ""), ("LOST.cbl", &format!("{CLASS_CONTROL}{M}"))]);
    let told = lost("PROGRAM-ID M", true, "put it behind PROGRAM-ID M");
    for (file, told) in [("NONE.cbl", NO_PROGRAM), ("LOST.cbl", &*told)] {
        let done = f.free(&["test"], "MF", &[file]);
        assert!(done.status.is_some_and(|s| s != 0) && format!("{}{}", done.out, done.err).contains(told) && format!("{}{}", done.out, done.err).contains(file), "{file}: {done:?}");
    }
}

/// STR-241: a project in which no source is found.
#[test]
fn a_project_without_a_source_is_told() {
    let f = Folder::new("no-source", &[("src/REC.cpy", "01 REC PIC X(4).\n")]);
    let (units, _, err) = f.analyze("MF");
    assert_eq!((units, &*err), (json!({}), "warning: the project has no source, so its graph is empty\n"));
}

/// STR-242 (HRLHLHPDF601): sentences without the header of their division, which run refuses.
#[test]
fn sentences_alone_are_told_by_check() {
    let f = Folder::new("sentences", &[("src/S.cbl", "DISPLAY \"A\".\n")]);
    let told = "not supported: a program of sentences alone, without the header of its Procedure Division (HRLHLHPDF601)";
    for (way, _) in ways() {
        let done = f.free(&way, "MF", &["src/S.cbl"]);
        assert_eq!((done.status, &*done.out, &*done.err), (Some(1), "", &*format!("src/S.cbl:1:1: {told}\n")), "{way:?}");
    }
    for command in ["check", "lint"] {
        let done = f.free(&[command], "MF", &["src/S.cbl"]);
        assert!(done.status == Some(0) && done.out.lines().filter(|l| l.ends_with(&format!("S.cbl:1:1: uncertain: {told}"))).count() == 1, "{command}: {done:?}");
    }
    let (_, _, err) = f.analyze("MF");
    assert_eq!(err, format!("src/S.cbl:1:1: warning: {told}\n"));
    // The other dialects have no program without PROGRAM-ID.
    for dialect in DIALECTS.into_iter().filter(|d| *d != "MF") {
        for command in ["check", "lint"] {
            let done = f.free(&[command], dialect, &["src/S.cbl"]);
            assert!(done.out.contains("src/S.cbl:1:1: uncertain: not supported: what starts here is not a program, as it has no PROGRAM-ID\n"), "{dialect} {command}: {done:?}");
        }
    }
}

/// STR-243: the formatter works on the text, and asks for no program.
#[test]
fn the_formatter_asks_for_no_program() {
    let f = Folder::new("format", &[("NONE.cbl", ""), ("NOTE.cbl", "*> A NOTE\n"), ("LOST.cbl", &format!("{CLASS_CONTROL}{M}")), ("REC.cpy", "01 REC PIC X(4).\n")]);
    for file in ["NONE.cbl", "NOTE.cbl", "LOST.cbl", "REC.cpy"] {
        let done = f.free(&["format"], "MF", &[file]);
        assert!(done.status == Some(0) && !done.err.contains("program"), "{file}: {done:?}");
    }
}
