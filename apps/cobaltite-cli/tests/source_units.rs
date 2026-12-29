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
/// With the way out for a copybook which has the extension of a program.
const NO_PROGRAM_CHECKED: &str = "there is no program; if this is a copybook, give its folder with -I, or in paths of [copybooks] in cobaltite.toml";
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

    /// Runs the translation in `made`, which starts with the class.
    fn java(&self, class: &str) -> std::process::Output {
        let made = self.0.join("made");
        let files: Vec<PathBuf> = std::fs::read_dir(&made).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "java")).collect();
        let compiled = Command::new("javac").args(["-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", "-d"]).arg(&made).args(files).output().unwrap();
        assert!(compiled.status.success(), "{compiled:?}");
        Command::new("java").args(["-XX:-UsePerfData", "-cp"]).arg(&made).arg(class).output().unwrap()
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
    let texts = [(CLASS_CONTROL, true, "put it behind the Identification Division of PROGRAM-ID M"), ("ENVIRONMENT DIVISION.\n", false, "put it behind the Identification Division of PROGRAM-ID M"), ("DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X.\n", false, "put it behind the Identification Division of PROGRAM-ID M"), ("IDENTIFICATION DIVISION.\n", false, "leave it out")];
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
    let without_header = "put it behind the Identification Division of PROGRAM-ID M, without its header IDENTIFICATION DIVISION";
    for (k, (wrong, remedy, right, runs)) in [
        (format!("{own_header}{environment}PROGRAM-ID. M.\n{body}"), without_header, format!("PROGRAM-ID. M.\n{environment}{body}"), &["run", "java", "compile"][..]),
        (format!("{own_header}{environment}{own_header}PROGRAM-ID. M.\n{body}"), without_header, format!("{own_header}PROGRAM-ID. M.\n{environment}{body}"), &["run", "java", "compile"][..]),
        (format!("{own_header}AUTHOR. ME.\n{own_header}PROGRAM-ID. M.\n{body}"), without_header, format!("{own_header}PROGRAM-ID. M.\nAUTHOR. ME.\n{body}"), &["run", "java", "compile"][..]),
        (format!("{CLASS_CONTROL}{class}END CLASS C.\n"), "put it behind the Identification Division of CLASS-ID C", format!("{class}{CLASS_CONTROL}END CLASS C.\n"), &[]),
        (format!("{environment}{}{}PROGRAM-ID. M.\n{body}", function.0, function.1), "put it behind the Identification Division of FUNCTION-ID F", format!("{}{environment}{}PROGRAM-ID. M.\n{body}", function.0, function.1), &["run", "compile"]),
        (format!("{environment}{}{}PROGRAM-ID. M.\n{body}", prototype.0, prototype.1), "put it behind the Identification Division of PROGRAM-ID P", format!("{}{environment}{}PROGRAM-ID. M.\n{body}", prototype.0, prototype.1), &["run", "java", "compile"]),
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
    let told = lost("PROGRAM-ID M", true, "put it behind the Identification Division of PROGRAM-ID M");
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
                assert_eq!(done.err.matches(&format!("src/N.cbl: warning: {NO_PROGRAM_CHECKED}\n")).count(), 1, "{dialect} {name} {command}: {done:?}");
                let (diagnostics, status) = f.json(command, dialect, &["src/N.cbl"]);
                let told: Vec<&Value> = diagnostics.iter().filter(|d| d["id"] == "check.program.none").collect();
                assert!(status == Some(0) && told.len() == 1 && told[0]["severity"] == "warning" && told[0]["text"] == NO_PROGRAM_CHECKED, "{dialect} {name} {command}: {diagnostics:?}");
            }
            if dialect == "MF" {
                let (diagnostics, status) = f.json("check", dialect, &["--for", "run,compile,java", "src/N.cbl"]);
                let [one] = &diagnostics[..] else { panic!("{name}: {diagnostics:?}") };
                assert_eq!((status, &one["text"], &one["refused_by"]), (Some(1), &json!(NO_PROGRAM), &json!(["run", "compile", "java"])), "{name}");
            }
            let (units, _, err) = f.analyze(dialect);
            let warnings = units["src/N.cbl"]["warnings"].as_array().unwrap().clone();
            assert!(warnings.iter().any(|w| w["id"] == "check.program.none" && w["position"] == json!({ "file": "src/N.cbl", "copy": [] })), "{dialect} {name}: {warnings:?}");
            assert!(err.contains(&format!("src/N.cbl: warning: {NO_PROGRAM_CHECKED}\n")), "{dialect} {name}: {err}");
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

/// STR-247: a member named `.cob` beside the programs, as EXEC SQL INCLUDE takes it: the warning, and no word after what it says.
#[test]
fn a_copybook_named_like_a_program_is_told_the_way_out() {
    let f = Folder::new("named", &[("src/P.cbl", M), ("src/CUSTNAME.cob", "01 CUSTNAME PIC X(20).\n")]);
    let without = project("MF");
    let with = without.replace("paths = [\"copy\"]", "paths = [\"src\"]");
    let warned = format!("src/CUSTNAME.cob: warning: {NO_PROGRAM_CHECKED}\n");
    for command in ["check", "lint"] {
        for given in ["src", "src/CUSTNAME.cob"] {
            let done = f.free(&[command], "MF", &[given]);
            assert_eq!((done.status, &*done.out, &*done.err), (Some(0), "", &*warned), "{command} {given}");
            let done = f.free(&[command, "-I", "src"], "MF", &[given]);
            assert_eq!((done.status, &*done.out, &*done.err), (Some(0), "", ""), "{command} {given} with -I");
            for (toml, told) in [(&without, &*warned), (&with, "")] {
                f.write("cobaltite.toml", toml);
                let done = f.command(&[command, "--project", ".", given]);
                assert_eq!((done.status, &*done.out, &*done.err), (Some(0), "", told), "{command} {given} of the project");
            }
            std::fs::remove_file(f.0.join("cobaltite.toml")).unwrap();
        }
    }
    for (toml, told) in [(&without, &*warned), (&with, "")] {
        f.write("cobaltite.toml", toml);
        let done = f.command(&["analyze", "-o", "graph"]);
        assert_eq!((done.status, &*done.err), (Some(0), told));
    }
}

/// STR-248 (HRLHLHPDF101): text before a program with a COPY which is missing: only that is told, as what the text lacks can be there.
#[test]
fn a_missing_copybook_in_the_text_is_told_alone() {
    let entry = "DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 K PIC X.\n";
    let f = Folder::new("missing", &[("ITEM.cbl", &format!("{entry}{M}")), ("COPY.cbl", &format!("{entry}COPY MISSING.\n{M}"))]);
    let lost = lost("PROGRAM-ID M", false, "put it behind the Identification Division of PROGRAM-ID M");
    for preprocess in [&[][..], &["--preprocess"]] {
        for (way, _) in ways() {
            let done = f.free(&[&way[..], preprocess].concat(), "MF", &["ITEM.cbl"]);
            assert_eq!((done.status, &*done.out, &*done.err), (Some(1), "", &*format!("ITEM.cbl:1:1: {lost}\n")), "{way:?}");
            let done = f.free(&[&way[..], preprocess].concat(), "MF", &["COPY.cbl"]);
            assert!(done.status == Some(1) && done.out.is_empty() && done.err.contains("something is missing here: COPY MISSING.") && !done.err.contains("the text before"), "{way:?}: {done:?}");
        }
        let done = f.free(&[&["check"], preprocess].concat(), "MF", &["COPY.cbl"]);
        assert!(done.err.contains("COPY") && !done.out.contains("the text before"), "{done:?}");
    }
}

/// STR-239 (HRLHLHPDF101): text before the program is refused in the source which starts; in another one of the run it is told with the
/// same words, and the run goes on. A source without a program is refused wherever it stands. check does not know which one starts.
#[test]
fn one_of_several_sources_has_no_program() {
    let f = Folder::new("several", &[("P.cbl", M), ("NONE.cbl", ""), ("LOST.cbl", &format!("{CLASS_CONTROL}{}", M.replace(" M.", " L.")))]);
    let told = lost("PROGRAM-ID L", true, "put it behind the Identification Division of PROGRAM-ID L");
    for (way, _) in ways() {
        for files in [["NONE.cbl", "P.cbl"], ["P.cbl", "NONE.cbl"]] {
            let done = f.free(&way, "MF", &files);
            assert_eq!((done.status, &*done.out, &*done.err), (Some(1), "", &*format!("NONE.cbl:0:0: {NO_PROGRAM}\n")), "{way:?} {files:?}");
        }
        let done = f.free(&way, "MF", &["LOST.cbl", "P.cbl"]);
        assert_eq!((done.status, &*done.out, &*done.err), (Some(1), "", &*format!("LOST.cbl:1:1: {told}\n")), "{way:?}");
        let done = f.free(&way, "MF", &["P.cbl", "LOST.cbl"]);
        assert_eq!((done.status, &*done.out, &*done.err), (Some(0), if way[0] == "run" { "A\n" } else { "" }, &*format!("LOST.cbl:1:1: warning: {told}\n")), "{way:?}");
    }
    // With --for each source is told once: by check, or by each command which refuses it.
    for (files, id, refused) in [(["NONE.cbl", "P.cbl"], "run.program.not-executable", true), (["P.cbl", "NONE.cbl"], "run.program.not-executable", true), (["LOST.cbl", "P.cbl"], "check.program.lost-text", true), (["P.cbl", "LOST.cbl"], "check.program.lost-text", false)] {
        for jobs in ["1", "4"] {
            for asked in ["run", "compile", "java", "run,java", "run,compile,java"] {
                let done = f.free(&["check", "--json", "-j", jobs, "--for", asked], "MF", &files);
                let document: Value = serde_json::from_str(&done.out).unwrap();
                let [one] = &document["diagnostics"].as_array().unwrap()[..] else { panic!("{files:?} {asked}: {document}") };
                let by: Vec<Value> = asked.split(',').map(Value::from).collect();
                assert_eq!((&one["id"], &one["refused_by"], done.status), (&json!(id), &if refused { json!(by) } else { Value::Null }, Some(1)), "{files:?} {asked}");
                assert!(asked.split(',').all(|c| document["for"][c]["complete"] == !refused), "{files:?} {asked}: {document}");
            }
        }
    }
    let done = f.free(&["run", "--json"], "MF", &["P.cbl", "LOST.cbl"]);
    let document: Value = serde_json::from_str(&done.out).unwrap();
    let one = document["diagnostics"].as_array().unwrap().iter().find(|d| d["id"] == "check.program.lost-text").unwrap();
    assert_eq!((&one["severity"], &one["kind"], &one["text"]), (&json!("warning"), &json!("uncertain"), &json!(told)));
}

/// STR-255 (HRLHLHPDF101): what else is refused in a source which does not start the run is refused there as without the warning: a
/// paragraph directly before PROGRAM-ID, text behind another program, a class without its own name in CLASS-CONTROL, a prototype behind
/// the text.
#[test]
fn other_sources_which_are_refused_stay_refused() {
    let body = "PROCEDURE DIVISION.\nDISPLAY \"A\"\nGOBACK.\n";
    let other = |text: &str| format!("PROGRAM-ID. A.\n{body}END PROGRAM A.\n{text}");
    let direct = "PROGRAM-ID. L. is not known in the ENVIRONMENT DIVISION: the grammar skips it";
    for (k, (source, words)) in [
        (format!("{CLASS_CONTROL}PROGRAM-ID. L.\n{body}"), direct),
        (format!("SPECIAL-NAMES. DECIMAL-POINT IS COMMA.\nPROGRAM-ID. L.\n{body}"), "PROGRAM-ID. L. is not known in"),
        (format!("CONFIGURATION SECTION.\nPROGRAM-ID. L.\n{body}"), "PROGRAM-ID. L. is not known in"),
        (other(&format!("ENVIRONMENT DIVISION.\nPROGRAM-ID. L.\n{body}")), "the text before PROGRAM-ID L"),
        (other(&format!("ENVIRONMENT DIVISION.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. L.\n{body}")), "the text before PROGRAM-ID L"),
        (format!("{CLASS_CONTROL}CLASS-ID. C INHERITS FROM K.\nEND CLASS C.\n"), "K is not a class in the CLASS-CONTROL paragraph"),
        ("ENVIRONMENT DIVISION.\nPROGRAM-ID. P IS EXTERNAL.\nPROCEDURE DIVISION.\nEND PROGRAM P.\n".to_string(), "the prototype P comes after"),
    ].into_iter().enumerate() {
        let f = Folder::new(&format!("refused-{k}"), &[("P.cbl", M), ("LIB.cbl", &source)]);
        for (way, _) in ways() {
            for files in [["P.cbl", "LIB.cbl"], ["LIB.cbl", "P.cbl"]] {
                let done = f.free(&way, "MF", &files);
                assert!(done.status == Some(1) && done.out.is_empty() && done.err.contains(words), "{source} {way:?} {files:?}: {done:?}");
                // The cause is told besides, once.
                assert_eq!(done.err.matches("the text before ").count() + done.err.matches("the Identification Division comes before the other").count(), 1, "{source} {way:?} {files:?}: {done:?}");
            }
        }
    }
}

/// STR-256 (HRLHLHPDF101): a class, a function and the program which uses it behind the text in another source are found, as without it.
#[test]
fn what_is_behind_the_text_in_another_source_is_found() {
    let client = "PROGRAM-ID. MAIN.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\nGreeter IS CLASS \"greeter\".\nPROCEDURE DIVISION.\nINVOKE Greeter \"greet\"\nDISPLAY \"END\"\nGOBACK.\n";
    let class = "CLASS-ID. Greeter INHERITS FROM Base.\nOBJECT SECTION.\nCLASS-CONTROL.\nGreeter IS CLASS \"greeter\"\nBase IS CLASS \"base\".\nMETHOD-ID. \"greet\".\nPROCEDURE DIVISION.\nDISPLAY \"HELLO\"\nEXIT METHOD.\nEND METHOD \"greet\".\nOBJECT.\nEND OBJECT.\nEND CLASS Greeter.\n";
    let caller = "PROGRAM-ID. MAIN.\nPROCEDURE DIVISION.\nCALL \"S\"\nDISPLAY \"END\"\nGOBACK.\n";
    let function = "FUNCTION-ID. F.\nDATA DIVISION.\nLINKAGE SECTION.\n01 X PIC 9.\nPROCEDURE DIVISION RETURNING X.\nMOVE 1 TO X\nGOBACK.\nEND FUNCTION F.\nPROGRAM-ID. S.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY. FUNCTION F.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 R PIC 9.\nPROCEDURE DIVISION.\nMOVE F TO R\nDISPLAY \"S\" R\nGOBACK.\nEND PROGRAM S.\n";
    // Java does not take functions of the user yet.
    for (k, (main, library, shown, has_java)) in [(client, class, "HELLO\nEND\n", true), (caller, function, "S1\nEND\n", false)].into_iter().enumerate() {
        for text in ["", "ENVIRONMENT DIVISION.\n"] {
            let f = Folder::new(&format!("found-{k}-{}", text.len()), &[("MAIN.cbl", main), ("LIB.cbl", &format!("{text}{library}"))]);
            for (way, _) in ways().iter().filter(|(way, _)| has_java || way[0] != "java") {
                let done = f.free(way, "MF", &["MAIN.cbl", "LIB.cbl"]);
                assert_eq!((done.status, done.err.contains(": warning: the text before ")), (Some(0), !text.is_empty()), "{way:?} {text}: {done:?}");
                let out = match way[0] {
                    "run" => done.out,
                    "java" => {
                        let done = f.java("Main");
                        assert!(done.status.success(), "{text}: {done:?}");
                        String::from_utf8(done.stdout).unwrap()
                    }
                    _ => String::from_utf8(Command::new(f.0.join("made.exe")).output().unwrap().stdout).unwrap(),
                };
                assert_eq!(out.replace('\r', ""), shown, "{way:?} {text}");
            }
        }
    }
}

/// STR-257 (HRLHLHPDF101): a paragraph or section of the Environment Division directly before PROGRAM-ID: the remedy in the message.
#[test]
fn the_remedy_where_program_id_is_skipped() {
    let body = "PROCEDURE DIVISION.\nDISPLAY \"A\"\nGOBACK.\n";
    let remedy = ": the grammar skips it; the Identification Division comes before the other divisions (HRLHLHPDF101), so put it before the Environment Division";
    for (k, text) in [CLASS_CONTROL, "SPECIAL-NAMES. DECIMAL-POINT IS COMMA.\n", "CONFIGURATION SECTION.\n", "CONFIGURATION SECTION.\nSOURCE-COMPUTER. PC.\n"].into_iter().enumerate() {
        let f = Folder::new(&format!("skipped-{k}"), &[("WRONG.cbl", &format!("{text}PROGRAM-ID. M.\n{body}")), ("RIGHT.cbl", &format!("PROGRAM-ID. M.\n{text}{body}"))]);
        for (way, _) in ways() {
            let done = f.free(&way, "MF", &["WRONG.cbl"]);
            assert!(done.status == Some(1) && done.err.lines().any(|l| l.contains("PROGRAM-ID. M. is not known in ") && l.ends_with(remedy)), "{text} {way:?}: {done:?}");
            let done = f.free(&way, "MF", &["RIGHT.cbl"]);
            assert_eq!((done.status, &*done.out), (Some(0), if way[0] == "run" { "A\n" } else { "" }), "{text} {way:?}: {done:?}");
        }
        let done = f.free(&["check"], "MF", &["WRONG.cbl"]);
        assert!(done.status == Some(1) && done.out.contains(remedy), "{text}: {done:?}");
    }
}

/// STR-258: another dialect with the rules of Micro Focus: refused as there, in the source which starts, and told in another one,
/// without a page of Micro Focus.
#[test]
fn other_dialects_with_the_rules_of_micro_focus() {
    let f = Folder::new("rules", &[("P.cbl", M), ("LOST.cbl", &format!("ENVIRONMENT DIVISION.\n{}", M.replace(" M.", " L.")))]);
    let told = lost("PROGRAM-ID L", false, "put it behind the Identification Division of PROGRAM-ID L").replace(" (HRLHLHPDF101)", "");
    for dialect in DIALECTS.into_iter().filter(|d| *d != "MF") {
        for (way, _) in ways() {
            let way = [&way[..], &["--rules", "MF"]].concat();
            let done = f.free(&way, dialect, &["LOST.cbl"]);
            assert!(done.status == Some(1) && done.out.is_empty() && done.err.ends_with(&format!("LOST.cbl:1:1: {told}\n")), "{dialect} {way:?}: {done:?}");
            let done = f.free(&way, dialect, &["P.cbl", "LOST.cbl"]);
            assert!(done.status == Some(0) && done.err.contains(&format!("LOST.cbl:1:1: warning: {told}\n")), "{dialect} {way:?}: {done:?}");
        }
        let done = f.free(&["check", "--rules", "MF"], dialect, &["LOST.cbl"]);
        assert!(done.status == Some(1) && done.out.contains(&format!("LOST.cbl:1:1: problem: {told}\n")), "{dialect}: {done:?}");
    }
    // The other messages of units, and Micro Focus itself with its rules named.
    let sources = [("SENTENCES.cbl", "DISPLAY \"A\".\n".to_string()), ("BEHIND.cbl", format!("{M}END PROGRAM M.\nDISPLAY \"B\".\n")), ("IDLE.cbl", format!("PROGRAM-ID. E.\n{M}")), ("IN.cbl", format!("PROGRAM-ID. E.\n{M}END PROGRAM M.\nEND PROGRAM E.\n")), ("ALONE.cbl", "ENVIRONMENT DIVISION.\n".to_string()), ("SKIPPED.cbl", format!("{CLASS_CONTROL}{}", M.replace("IDENTIFICATION DIVISION.\n", ""))), ("CONTROL.cbl", format!("{CLASS_CONTROL}{M}"))];
    for (file, source) in &sources {
        f.write(file, source);
        for (dialect, has_page) in [("IBM", false), ("MF", true)] {
            let done = f.free(&["check", "--rules", "MF"], dialect, &[file]);
            assert!(!done.out.is_empty() && done.out.contains("(HRLHLH") == has_page, "{file} {dialect}: {done:?}");
        }
    }
}

/// STR-253 (HRLHLHPDF101): no CALL finds the text before a program in another source by the name of the file: ON EXCEPTION is executed,
/// or the run stops, as for a program which is not there. A program with the header IDENTIFICATION DIVISION is contained in the text, so
/// that only the text could call it; one without that header is found.
#[test]
fn no_call_finds_the_text_before_a_program() {
    let caller = |call: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. N.\nPROCEDURE DIVISION.\nDISPLAY \"N\"\n{call}DISPLAY \"END\"\nGOBACK.\n");
    let text = format!("{CLASS_CONTROL}{M}");
    let behind = format!("ENVIRONMENT DIVISION.\nPROGRAM-ID. S.\nPROCEDURE DIVISION.\nDISPLAY \"S\"\nGOBACK.\n");
    for (k, (library, source, called)) in [("LIB.cbl", &text, "M"), ("LIB.cbl", &text, "LIB"), ("M.cbl", &text, "M"), ("LIB.cbl", &behind, "LIB")].into_iter().enumerate() {
        for (call, shown) in [
            (String::new(), "N\nEND\n"),
            (format!("CALL \"{called}\" ON EXCEPTION DISPLAY \"NONE\" END-CALL\n"), "N\nNONE\nEND\n"),
            (format!("CALL \"{called}\"\n"), "N\n"),
        ] {
            let ends = shown.ends_with("END\n");
            let f = Folder::new(&format!("called-{k}-{}", call.len()), &[("N.cbl", &caller(&call)), (library, source)]);
            for (way, _) in ways() {
                let done = f.free(&way, "MF", &["N.cbl", library]);
                assert!(done.err.contains(&format!("{library}:1:1: warning: the text before ")), "{way:?} {call}: {done:?}");
                let (is_well, out, err) = if way[0] == "run" {
                    (done.status == Some(0), done.out, done.err)
                } else {
                    assert_eq!(done.status, Some(0), "{way:?} {call}: {done:?}");
                    let o = if way[0] == "java" { f.java("N") } else { Command::new(f.0.join("made.exe")).output().unwrap() };
                    (o.status.success(), String::from_utf8_lossy(&o.stdout).replace('\r', ""), String::from_utf8_lossy(&o.stderr).into_owned())
                };
                assert!(is_well == ends && out == shown, "{library} {way:?} {call}: {out} {err}");
                assert!(ends || err.contains(&format!("there is no program \"{called}\"")), "{library} {way:?} {call}: {err}");
            }
        }
    }
    // Without the header it is a program of its own.
    let f = Folder::new("called-behind", &[("N.cbl", &caller("CALL \"S\"\n")), ("LIB.cbl", &behind)]);
    let done = f.free(&["run"], "MF", &["N.cbl", "LIB.cbl"]);
    assert_eq!((done.status, &*done.out), (Some(0), "N\nS\nEND\n"), "{done:?}");
}

/// STR-254 (HRLHLHPDF101): where the unit behind the text has the division itself, or other paragraphs behind PROGRAM-ID, the message
/// tells the place which is right: each remedy is tried, in all ways.
#[test]
fn the_remedy_where_the_program_has_the_division_itself() {
    let identification = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\n";
    let body = "PROCEDURE DIVISION.\nDISPLAY \"A\"\nGOBACK.\n";
    let environment = "ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\n";
    let computer = "SOURCE-COMPUTER. PC.\n";
    let names = "SPECIAL-NAMES. DECIMAL-POINT IS COMMA.\n";
    let data = "DATA DIVISION.\nWORKING-STORAGE SECTION.\n";
    let (first, own) = ("01 FIRST-ITEM PIC X.\n", "01 OWN-ITEM PIC X.\n");
    let author = "AUTHOR. ME.\n";
    let put = |what: &str| format!("put {what} of PROGRAM-ID M");
    let once = ", which has each header and paragraph once";
    let class = "CLASS-ID. C INHERITS FROM K.\n";
    let own_control = "CLASS-CONTROL.\nC IS CLASS \"c\"";
    for (k, (wrong, remedy, right)) in [
        (format!("{CLASS_CONTROL}{identification}{environment}{names}{body}"), put("its paragraphs into the Environment Division") + once, format!("{identification}{environment}{names}{CLASS_CONTROL}{body}")),
        (format!("{names}{identification}{environment}{computer}{body}"), put("its paragraphs into the Environment Division") + once, format!("{identification}{environment}{computer}{names}{body}")),
        (format!("{environment}{names}{identification}{environment}{computer}{body}"), put("its paragraphs into the Environment Division") + once, format!("{identification}{environment}{computer}{names}{body}")),
        (format!("{data}{first}{identification}{data}{own}{body}"), put("its entries into the Data Division") + once, format!("{identification}{data}{own}{first}{body}")),
        (format!("{data}{first}{identification}{environment}{names}{body}"), put("it behind the Environment Division"), format!("{identification}{environment}{names}{data}{first}{body}")),
        (format!("{names}{identification}{data}{own}{body}"), put("it behind the Identification Division"), format!("{identification}{names}{data}{own}{body}")),
        (format!("{names}{identification}{author}{body}"), put("it behind the Identification Division"), format!("{identification}{author}{names}{body}")),
        (format!("{data}{first}{identification}{author}{body}"), put("it behind the Identification Division"), format!("{identification}{author}{data}{first}{body}")),
        (format!("{names}{data}{first}{identification}{body}"), put("it behind the Identification Division"), format!("{identification}{names}{data}{first}{body}")),
        (format!("{names}{data}{first}{identification}{environment}{computer}{data}{own}{body}"), put("its paragraphs into the Environment Division") + ", and " + &put("its entries into the Data Division") + once, format!("{identification}{environment}{computer}{names}{data}{own}{first}{body}")),
        (format!("{names}{data}{first}{identification}{environment}{computer}{body}"), put("its paragraphs into the Environment Division") + ", and " + &put("its Data Division behind the Environment Division") + once, format!("{identification}{environment}{computer}{names}{data}{first}{body}")),
        (format!("{names}{data}{first}{identification}{data}{own}{body}"), put("its Environment Division behind the Identification Division") + ", and " + &put("its entries into the Data Division") + once, format!("{identification}{names}{data}{own}{first}{body}")),
        (format!("{CLASS_CONTROL}{class}{own_control}.\nEND CLASS C.\n"), "put its paragraphs into the Environment Division of CLASS-ID C".to_string() + once, format!("{class}{own_control}\nK IS CLASS \"k\".\nEND CLASS C.\n")),
    ].into_iter().enumerate() {
        let f = Folder::new(&format!("division-{k}"), &[("WRONG.cbl", &wrong), ("RIGHT.cbl", &right)]);
        let done = f.free(&["check"], "MF", &["WRONG.cbl"]);
        assert!(done.status == Some(1) && done.out.lines().any(|l| l.starts_with("WRONG.cbl:1:1: problem: the text before ") && l.ends_with(&format!("; {remedy}"))), "{wrong}{remedy}\n{done:?}");
        let done = f.free(&["check"], "MF", &["RIGHT.cbl"]);
        assert!(done.status == Some(0) && !done.out.contains(": problem: "), "{right}: {done:?}");
        for (way, _) in ways().iter().filter(|_| right.contains("PROGRAM-ID")) {
            let done = f.free(way, "MF", &["RIGHT.cbl"]);
            assert_eq!((done.status, &*done.out), (Some(0), if way[0] == "run" { "A\n" } else { "" }), "{right} {way:?}: {done:?}");
        }
    }
}

/// STR-240 (HRLHLHPDF101): `cobaltite test` refuses such sources as `run` does.
#[test]
fn cobaltite_test_refuses_them() {
    let f = Folder::new("test", &[("NONE.cbl", ""), ("LOST.cbl", &format!("{CLASS_CONTROL}{M}"))]);
    let told = lost("PROGRAM-ID M", true, "put it behind the Identification Division of PROGRAM-ID M");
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

/// STR-249: just outside of what is told as text before a program, or as a unit which is none: each source differs in one point
/// from one of the other tests, and has another message or none.
#[test]
fn what_is_just_outside() {
    let body = "PROCEDURE DIVISION.\nDISPLAY \"A\"\nGOBACK.\n";
    let own = "not supported: what starts here is not a program, as it has no PROGRAM-ID";
    let put = |remedy: &str| lost("PROGRAM-ID M", false, remedy);
    let last = "PROCEDURE DIVISION.\nGOBACK.\nEND PROGRAM F.\n";
    let class = "CLASS-ID. C INHERITS FROM Base.\nCLASS-CONTROL.\nC IS CLASS \"c\"\nBase IS CLASS \"base\".\nFACTORY.\nEND FACTORY.\nOBJECT.\nEND OBJECT.\nEND CLASS C.\n";
    let mut wrong = Vec::new();
    for (dialect, source, expected) in [
        // Sentences alone before another program: not text before it, which has no statements.
        ("MF", format!("DISPLAY \"A\".\nEND PROGRAM.\n{M}"), vec!["1:1: uncertain: not supported: a program of sentences alone, without the header of its Procedure Division (HRLHLHPDF601)".to_string()]),
        // Its own END PROGRAM behind the program does not make the order right.
        ("MF", format!("ENVIRONMENT DIVISION.\n{M}END PROGRAM M.\nEND PROGRAM.\n"), vec![format!("1:1: problem: {}", put("put it behind the Identification Division of PROGRAM-ID M"))]),
        // A program without a name with a Procedure Division: the first of the file is one for Micro Focus alone.
        ("MF", format!("ENVIRONMENT DIVISION.\n{body}"), vec![]),
        ("IBM", format!("ENVIRONMENT DIVISION.\n{body}"), vec![format!("1:1: uncertain: {own}")]),
        ("GC", body.to_string(), vec![format!("1:1: uncertain: {own}")]),
        // ACUCOBOL-GT can leave out PROGRAM-ID (p. 3-2 of its Reference Manual 8.1.3), and nothing is told of what does nothing.
        ("ACU", body.to_string(), vec![]),
        ("ACU", "ENVIRONMENT DIVISION.\n".to_string(), vec![]),
        ("ACU", format!("PROGRAM-ID. E.\n{M}"), vec![]),
        ("IBM", format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. E.\n{M}"), vec![]),
        // A version of Micro Focus whose storage rules are not known is Micro Focus.
        ("MF:LEVEL-12", format!("ENVIRONMENT DIVISION.\n{M}"), vec![format!("1:1: problem: {}", put("put it behind the Identification Division of PROGRAM-ID M"))]),
        // A paragraph besides the header.
        ("MF", format!("IDENTIFICATION DIVISION.\nOPTIONS.\nARITHMETIC IS NATIVE.\n{M}"), vec![format!("1:1: problem: {}", put("put it behind the Identification Division of PROGRAM-ID M, without its header IDENTIFICATION DIVISION"))]),
        // In a contained program: the last one, which does nothing and has its end, and one before another.
        ("MF", format!("{M}PROGRAM-ID. E.\nEND PROGRAM E.\nPROGRAM-ID. F.\n{last}END PROGRAM M.\n"), vec![]),
        ("MF", format!("{M}PROGRAM-ID. E.\nPROGRAM-ID. F.\n{last}END PROGRAM M.\n"), vec!["6:1: uncertain: E has neither a PROCEDURE DIVISION nor END PROGRAM before PROGRAM-ID F, so it does nothing: a source unit before another one has its end marker (HRLHLHPDF102)".to_string()]),
        // The parts of a class have no PROGRAM-ID, and are no programs.
        ("MF", class.to_string(), vec![]),
        // Another word than PROGRAM-ID which the Environment Division does not know, and PROGRAM-ID for a dialect without that page.
        ("MF", format!("{}SPECIAL-NAMES.\nWIBBLE WOBBLE.\n{body}", "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\n"), vec!["6:1: problem: WIBBLE WOBBLE. is not known in SPECIAL-NAMES: the grammar skips it".to_string()]),
    ] {
        let f = Folder::new(&format!("outside-{}", dialect.replace(':', "-")), &[("S.cbl", &source)]);
        let done = f.free(&["check"], dialect, &["S.cbl"]);
        let told: Vec<&str> = done.out.lines().filter(|l| !l.contains(": remark: ")).map(|l| l.trim_start_matches("S.cbl:")).collect();
        if told != expected {
            wrong.push(format!("{dialect}: {source}{expected:?}\n{done:?}\n"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    let f = Folder::new("outside-skipped", &[("S.cbl", &format!("{CLASS_CONTROL}PROGRAM-ID. M.\n{body}"))]);
    let done = f.free(&["check"], "ACU", &["S.cbl"]);
    assert!(done.out.contains("PROGRAM-ID. M. is not known in the ENVIRONMENT DIVISION: the grammar skips it\n"), "{done:?}");
    // REPLACE which was done is a part of the text, so its header alone is not all of it.
    f.write("R.cbl", &format!("IDENTIFICATION DIVISION.\nREPLACE ==X== BY ==Y==.\n{M}"));
    let done = f.free(&["check", "--preprocess"], "MF", &["R.cbl"]);
    assert!(done.out.contains(&put("put it behind the Identification Division of PROGRAM-ID M, without its header IDENTIFICATION DIVISION")), "{done:?}");
    // Rules of one's own which want the Procedure Division: the program lacks it, and no page of Micro Focus is told.
    f.write("own.toml", "format = 1\nname = \"OWN\"\nextends = [\"MF\"]\n\n[types]\noptional-procedure-division = false\n");
    f.write("S.cbl", "DISPLAY \"A\".\n");
    let done = f.free(&["run", "--rules", "own.toml"], "MF", &["S.cbl"]);
    assert!(done.status == Some(1) && done.err.contains("S has no PROCEDURE DIVISION") && !done.err.contains("sentences alone"), "{done:?}");
    // In fixed format the numbers of the lines are no words of the text.
    let numbered: String = format!("*A NOTE\n ENVIRONMENT DIVISION.\n{}", M.lines().map(|l| format!(" {l}\n")).collect::<String>()).lines().enumerate().map(|(n, l)| format!("{:06}{l}\n", n + 1)).collect();
    f.write("N.cbl", &numbered);
    let done = f.command(&["run", "--dialect", "MF", "N.cbl"]);
    assert_eq!(done.err, format!("N.cbl:2:8: {}\n", put("put it behind the Identification Division of PROGRAM-ID M")));
}

/// STR-250: a COPY which is not read, in a later unit without a name, and between two programs: nothing is told of the unit, as what it
/// lacks can be there. And a source which could not be parsed has the error of the parser alone.
#[test]
fn what_is_missing_or_not_parsed_is_told_alone() {
    let f = Folder::new("alone", &[
        ("LATER.cbl", &format!("{M}END PROGRAM M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 K PIC X.\nCOPY MISSING.\n{}", M.replace(" M.", " N."))),
        ("BETWEEN.cbl", &format!("{M}END PROGRAM M.\nCOPY MISSING.\n{}", M.replace(" M.", " N."))),
        ("src/BROKEN.cbl", "hello world this is no cobol\n"),
    ]);
    for file in ["LATER.cbl", "BETWEEN.cbl"] {
        let done = f.free(&["check"], "MF", &[file]);
        assert!(!done.out.contains("what starts here") && !done.out.contains("the text before") && done.err.contains("COPY"), "{file}: {done:?}");
        let done = f.free(&["run"], "MF", &[file]);
        assert!(done.err.contains("something is missing here: COPY MISSING.") && !done.err.contains("the text before"), "{file}: {done:?}");
    }
    let done = f.free(&["check"], "MF", &["src/BROKEN.cbl"]);
    assert!(done.status == Some(1) && !done.err.contains(NO_PROGRAM), "{done:?}");
    let (units, _, err) = f.analyze("MF");
    assert!(!err.contains(NO_PROGRAM) && units["src/BROKEN.cbl"]["warnings"].as_array().unwrap().iter().all(|w| w["kind"] == "syntax"), "{err} {units}");
}

/// STR-251: `analyze` has the place of text which is copied as `check --json` has it: in the member, with the COPY it came through.
#[test]
fn analyze_has_the_place_of_copied_text() {
    let f = Folder::new("copied", &[("copy/HEAD.cpy", &format!("*> THE CLASSES\n{CLASS_CONTROL}")), ("src/L.cbl", &format!("COPY HEAD.\n{M}"))]);
    let (units, _, _) = f.analyze("MF");
    let done = f.command(&["check", "--json", "--project", ".", "src/L.cbl"]);
    let document: Value = serde_json::from_str(&done.out).unwrap();
    assert_eq!(units["src/L.cbl"]["warnings"], document["diagnostics"]);
    let at = &document["diagnostics"][0]["position"];
    assert_eq!((&at["file"], &at["line"], &at["copy"][0]["line"]), (&json!("copy/HEAD.cpy"), &json!(2), &json!(1)), "{at}");
    // Other findings about a program are those of check alone.
    let f = Folder::new("others", &[("src/U.cbl", &M.replace("DISPLAY \"A\"", "DISPLAY NOWHERE"))]);
    assert_eq!(f.free(&["check"], "MF", &["src/U.cbl"]).status, Some(1));
    let (units, _, err) = f.analyze("MF");
    assert_eq!((&units["src/U.cbl"]["warnings"], &*err), (&json!([]), ""));
}

/// STR-252: a file in a folder of copybooks which names PROGRAM-ID is a program for the list of a project, so it is told; the folders of
/// `--cobcpy` count as those of `-I`.
#[test]
fn what_is_a_copybook_by_its_folder() {
    let f = Folder::new("folder", &[("copy/OLD.cbl", "*> PROGRAM-ID. OLD, REMOVED.\n"), ("copy/ROW.cbl", "01 ROW PIC X(4).\n")]);
    for command in ["check", "lint"] {
        for option in ["-I", "--cobcpy"] {
            let done = f.free(&[command, option, "copy"], "MF", &["copy/OLD.cbl"]);
            assert_eq!(done.err, format!("copy/OLD.cbl: warning: {NO_PROGRAM_CHECKED}\n"), "{command} {option}");
            let done = f.free(&[command, option, "copy"], "MF", &["copy/ROW.cbl"]);
            assert_eq!(done.err, "", "{command} {option}");
        }
        for (toml, told) in [("cobcpy = [\"copy\"]", String::new()), ("", format!("copy/ROW.cbl: warning: {NO_PROGRAM_CHECKED}\n"))] {
            f.write("cobaltite.toml", &project("MF").replace("paths = [\"copy\"]", toml));
            assert_eq!(f.command(&[command, "--project", ".", "copy/ROW.cbl"]).err, told, "{command} {toml}");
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
