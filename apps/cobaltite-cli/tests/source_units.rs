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
        self.command_with(args, None)
    }

    /// With COBOPT in the environment.
    fn command_with(&self, args: &[&str], cobopt: Option<&str>) -> Done {
        let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        for name in ["COBDIR", "COBOPT", "COBCPY", "MFCROW_DISABLE", "MFCROW_CONFIG", "ORACLE_HOME"] {
            c.env_remove(name);
        }
        let o = c.args(args).envs(cobopt.map(|v| ("COBOPT", v))).current_dir(&self.0).output().unwrap();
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

    /// Starts what `way` makes of the sources, of which the first program is `class` in Java: how it ends, what it shows, and what was
    /// told of it, by the command and by the program.
    fn starts(&self, way: &[&str], dialect: &str, files: &[&str], class: &str) -> Done {
        self.started(way, &[way, &["--format", "free", "--dialect", dialect], files].concat(), class)
    }

    /// The same with all arguments of the command.
    fn started(&self, way: &[&str], args: &[&str], class: &str) -> Done {
        let done = self.command(args);
        if way[0] == "run" {
            return done;
        }
        assert_eq!((done.status, &*done.out), (Some(0), ""), "{args:?}: {done:?}");
        let o = if way[0] == "java" { self.java(class) } else { Command::new(self.0.join("made.exe")).output().unwrap() };
        let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).replace('\r', "");
        Done { status: o.status.code(), out: text(&o.stdout), err: done.err + &text(&o.stderr) }
    }

    /// Runs the translation in `made`, which starts with the class. The runtime is compiled once for all.
    fn java(&self, class: &str) -> std::process::Output {
        static RUNTIME: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
        let made = self.0.join("made");
        let sources = || -> Vec<PathBuf> { std::fs::read_dir(&made).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "java")).collect() };
        let compile = |files: &[PathBuf], into: &PathBuf, with: Option<&PathBuf>| {
            let mut c = Command::new("javac");
            c.args(["-J-XX:-UsePerfData", "-J-XX:TieredStopAtLevel=1", "-encoding", "UTF-8", "-nowarn", "-d"]).arg(into);
            if let Some(with) = with {
                c.arg("-cp").arg(with);
            }
            let o = c.args(files).output().unwrap();
            assert!(o.status.success(), "{o:?}");
        };
        let runtime = RUNTIME.get_or_init(|| {
            let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("source-units-runtime-{}", std::process::id()));
            std::fs::create_dir_all(&folder).unwrap();
            let is_runtime = |p: &PathBuf| ["Cobol", "Functions.", "HexFloat.", "Unspecified."].iter().any(|n| p.file_name().unwrap().to_string_lossy().starts_with(n));
            let of_runtime: Vec<PathBuf> = sources().into_iter().filter(is_runtime).collect();
            compile(&of_runtime, &folder, None);
            for p in &of_runtime {
                std::fs::copy(p, folder.join(p.file_name().unwrap())).unwrap();
            }
            folder
        });
        // Those which the runtime does not have already.
        let own: Vec<PathBuf> = sources().into_iter().filter(|p| std::fs::read(runtime.join(p.file_name().unwrap())).ok() != std::fs::read(p).ok()).collect();
        compile(&own, &made, Some(runtime));
        let path = std::env::join_paths([&made, runtime]).unwrap();
        Command::new("java").args(["-XX:-UsePerfData", "-XX:TieredStopAtLevel=1", "-cp"]).arg(path).arg(class).output().unwrap()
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
    lost_as(before, "is a program of its own without PROGRAM-ID and PROCEDURE DIVISION, which does nothing", class_control, remedy)
}

/// The same where the text takes in the PROGRAM-ID, which has no header of its own.
fn taken_in(before: &str, class_control: bool, remedy: &str) -> String {
    lost_as(before, "takes it in, so that the program has no name", class_control, remedy)
}

fn lost_as(before: &str, what: &str, class_control: bool, remedy: &str) -> String {
    let class_control = if class_control { ", and CLASS-CONTROL belongs to the Environment Division (HRLHLHOOXT04)" } else { "" };
    format!("the text before {before} {what}: the divisions of a source unit are in the order Identification, Environment, Data and Procedure Division (HRLHLHPDF101){class_control}; {remedy}")
}

/// STR-229 (HRLHLHPDF101): run, compile and java tell it with the same words, end with 1 and write nothing, check and lint as a
/// problem, `check --json --for` as one error of the three commands, analyze in `warnings` as `check --json`, with both units in
/// the graph; flow and uses show both units too.
#[test]
fn text_before_a_program_is_told_in_the_same_words() {
    let texts = [(CLASS_CONTROL, true, "write it behind PROGRAM-ID M, each part in the division it belongs to, which is there once"), ("ENVIRONMENT DIVISION.\n", false, "write it behind PROGRAM-ID M, each part in the division it belongs to, which is there once"), ("DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X.\n", false, "write it behind PROGRAM-ID M, each part in the division it belongs to, which is there once"), ("IDENTIFICATION DIVISION.\n", false, "leave it out")];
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
    let behind_m = "write it behind PROGRAM-ID M, each part in the division it belongs to, which is there once";
    for (k, (wrong, remedy, right, runs)) in [
        (format!("{own_header}{environment}PROGRAM-ID. M.\n{body}"), behind_m, format!("PROGRAM-ID. M.\n{environment}{body}"), &["run", "java", "compile"][..]),
        (format!("{own_header}{environment}{own_header}PROGRAM-ID. M.\n{body}"), behind_m, format!("{own_header}PROGRAM-ID. M.\n{environment}{body}"), &["run", "java", "compile"][..]),
        (format!("{own_header}AUTHOR. ME.\n{own_header}PROGRAM-ID. M.\n{body}"), behind_m, format!("{own_header}PROGRAM-ID. M.\nAUTHOR. ME.\n{body}"), &["run", "java", "compile"][..]),
        (format!("{CLASS_CONTROL}{class}END CLASS C.\n"), "write it behind CLASS-ID C, each part in the division it belongs to, which is there once", format!("{class}{CLASS_CONTROL}END CLASS C.\n"), &[]),
        (format!("{environment}{}{}PROGRAM-ID. M.\n{body}", function.0, function.1), "write it behind FUNCTION-ID F, each part in the division it belongs to, which is there once", format!("{}{environment}{}PROGRAM-ID. M.\n{body}", function.0, function.1), &["run", "compile"]),
        (format!("{environment}{}{}PROGRAM-ID. M.\n{body}", prototype.0, prototype.1), "write it behind PROGRAM-ID P, each part in the division it belongs to, which is there once", format!("{}{environment}{}PROGRAM-ID. M.\n{body}", prototype.0, prototype.1), &["run", "java", "compile"]),
    ].into_iter().enumerate() {
        let f = Folder::new(&format!("remedy-{k}"), &[("WRONG.cbl", &wrong), ("RIGHT.cbl", &right)]);
        let done = f.free(&["check"], "MF", &["WRONG.cbl"]);
        let is_told = done.out.lines().any(|l| l.contains("WRONG.cbl:1:1: problem: the text before ") && l.ends_with(&format!("; {remedy}")));
        assert!(done.status == Some(1) && is_told, "{wrong}: {done:?}");
        let done = f.free(&["check"], "MF", &["RIGHT.cbl"]);
        assert!(done.status == Some(0) && !done.out.contains("the text before"), "{right}: {done:?}");
        for (way, _) in ways().iter().filter(|(way, _)| runs.contains(&way[0])) {
            let done = f.starts(way, "MF", &["RIGHT.cbl"], "M");
            assert_eq!((done.status, &*done.out), (Some(0), "A\n"), "{right} {way:?}: {done:?}");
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
    let told = lost("PROGRAM-ID M", true, "write it behind PROGRAM-ID M, each part in the division it belongs to, which is there once");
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
        for (way, _) in ways() {
            let done = f.starts(&[&way[..], &["--preprocess"]].concat(), "MF", &[file], "M");
            assert_eq!((done.status, &*done.out, &*done.err), (Some(0), "A\n", ""), "{file} {way:?}");
        }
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
    for (way, _) in ways() {
        let done = f.free(&way, "IBM", &["E.cbl"]);
        assert_eq!((done.status, &*done.out, &*done.err), (Some(1), "", "E.cbl:1:1: E has no PROCEDURE DIVISION\n"), "{way:?}");
    }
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

/// Copybooks which are only a part of an entry or a statement.
const PARTS: [(&str, &str); 7] = [
    ("NAMEPIC", "PIC X(20).\n"),
    ("OPEN", "05 A PIC X\n"),
    ("TIMES", "OCCURS 5.\n"),
    ("VERB", "MOVE 1 TO\n"),
    ("PHRASE", "REPLACING ==A== BY ==B==.\n"),
    ("PSEUDO", ":P:-A PIC X.\n"),
    ("QUERY", "EXEC SQL SELECT A\n"),
];
const COPYBOOK_PART: &str = "this copybook cannot be read alone: it is only a part of an entry or a statement, or a program without PROGRAM-ID and without the header of a division, or it has a mistake. Check a program that copies it with --preprocess or --project. ";

/// `check` or `lint` with the arguments says nothing and ends with 0, and with --json has one information, at `file`, and no more.
fn is_information(f: &Folder, args: &[&str], file: &str) {
    is_information_with(f, args, file, None, 0);
}

/// The same with COBOPT, where `settings` warnings tell of the settings and not of the file.
fn is_information_with(f: &Folder, args: &[&str], file: &str, cobopt: Option<&str>, settings: usize) {
    let of_settings = |l: &str| l.starts_with("warning: ") && l.contains("set COBCPY=");
    let done = f.command_with(args, cobopt);
    assert_eq!((done.status, &*done.out, done.err.lines().count(), done.err.lines().filter(|l| of_settings(l)).count()), (Some(0), "", settings, settings), "{args:?}: {}", done.err);
    let done = f.command_with(&[&args[..1], &["--json"], &args[1..]].concat(), cobopt);
    let document: Value = serde_json::from_str(&done.out).unwrap_or_else(|e| panic!("{e}: {done:?}"));
    let (told, all): (Vec<&Value>, Vec<&Value>) = document["diagnostics"].as_array().unwrap().iter().partition(|d| d["id"] == "check.dialect.cobcpy-replaced");
    let [one] = &all[..] else { panic!("{args:?}: {document}") };
    assert_eq!(told.len(), settings, "{document}");
    assert_eq!((&one["severity"], &one["kind"], &one["id"], &one["position"]["file"]), (&json!("info"), &json!("syntax"), &json!("check.syntax.copybook-part"), &json!(file)), "{args:?}");
    let text = one["text"].as_str().unwrap();
    assert!(text.strip_prefix(COPYBOOK_PART).is_some_and(|parser| parser.starts_with("Incomplete parse.") || parser.starts_with("Failed to parse.")), "{text}");
    assert_eq!((&document["summary"], &document["exit"], done.status), (&json!({ "errors": 0, "warnings": settings, "infos": 1 }), &json!(0), Some(0)), "{args:?}");
    assert!(document["files"].as_array().unwrap().contains(&json!(file)), "{document}");
}

/// The file could not be parsed: the error of the parser and the one for the file, status 1.
fn is_not_parsed(f: &Folder, args: &[&str], file: &str) {
    is_not_parsed_with(f, args, file, None);
}

fn is_not_parsed_with(f: &Folder, args: &[&str], file: &str, cobopt: Option<&str>) {
    let done = f.command_with(args, cobopt);
    assert!(done.status == Some(1) && done.err.contains(&format!("{file}: error: ")) && done.err.contains(&format!("Could not parse {file}\n")), "{args:?}: {done:?}");
    let done = f.command_with(&[&args[..1], &["--json"], &args[1..]].concat(), cobopt);
    let document: Value = serde_json::from_str(&done.out).unwrap_or_else(|e| panic!("{e}: {done:?}"));
    let ids: Vec<&Value> = document["diagnostics"].as_array().unwrap().iter().filter(|d| d["position"]["file"] == file && d["severity"] == "error").map(|d| &d["id"]).collect();
    assert_eq!((ids, &document["exit"]), (vec![&json!("check.syntax.error"), &json!("check.syntax.unparsable")], &json!(1)), "{args:?}: {document}");
}

const CUST: &str = "IDENTIFICATION DIVISION.\nPROGRAM-ID. CUST.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N\nCOPY NAMEPIC.\nPROCEDURE DIVISION.\nMOVE \"ab\" TO N\nDISPLAY N\nGOBACK.\n";

/// STR-270 (HRLHLHCOMP02: "The syntactic correctness of the library text cannot be independently determined"): a copybook with only the
/// PICTURE of an entry, however check and lint get it.
#[test]
fn a_copybook_which_is_a_part_is_no_fault_hrlhlhcomp02() {
    let f = Folder::new("part", &[("src/CUST.cbl", CUST), ("src/NAMEPIC.cpy", PARTS[0].1), ("all/P.cbl", M), ("all/NAMEPIC.cpy", PARTS[0].1), ("cobaltite.toml", &project("MF"))]);
    let free = ["--format", "free", "--dialect", "MF"];
    for command in ["check", "lint"] {
        for (given, file) in [(&["all/NAMEPIC.cpy"][..], "all/NAMEPIC.cpy"), (&["all"], "all/NAMEPIC.cpy"), (&["-I", "all", "all"], "all/NAMEPIC.cpy"), (&["--preprocess", "src"], "src/NAMEPIC.cpy"), (&["--strict", "all/NAMEPIC.cpy"], "all/NAMEPIC.cpy"), (&["-j", "2", "all"], "all/NAMEPIC.cpy")] {
            is_information(&f, &[&[command], &free[..], given].concat(), file);
        }
        for given in ["src/NAMEPIC.cpy", "src"] {
            is_information(&f, &[command, "--project", ".", given], "src/NAMEPIC.cpy");
        }
    }
    let done = f.free(&["run", "--preprocess"], "MF", &["src/CUST.cbl"]);
    assert_eq!((done.status, done.out.trim_end()), (Some(0), "ab"), "{done:?}");
}

/// STR-271 (HRLHLHCOMP02): each kind of part, in the dialects.
#[test]
fn each_part_of_an_entry_or_a_statement_is_no_fault() {
    let files: Vec<(String, &str)> = PARTS.iter().map(|(name, text)| (format!("{name}.cpy"), *text)).collect();
    let f = Folder::new("parts", &files.iter().map(|(name, text)| (&**name, *text)).collect::<Vec<_>>());
    for dialect in ["MF", "IBM", "GC"] {
        for command in ["check", "lint"] {
            for (name, _) in &files {
                is_information(&f, &[command, "--format", "free", "--dialect", dialect, name], name);
            }
        }
    }
}

/// STR-272: the extension of a program: a copybook by its folder, else a source which cannot be parsed.
#[test]
fn a_part_named_like_a_program_is_a_copybook_by_its_folder() {
    let f = Folder::new("part-named", &[("copy/NAMEPIC.cbl", PARTS[0].1), ("src/NAMEPIC.cbl", PARTS[0].1), ("cobaltite.toml", &project("MF"))]);
    for command in ["check", "lint"] {
        for option in ["-I", "--cobcpy"] {
            is_information(&f, &[command, "--format", "free", "--dialect", "MF", option, "copy", "copy/NAMEPIC.cbl"], "copy/NAMEPIC.cbl");
        }
        is_information(&f, &[command, "--project", ".", "copy/NAMEPIC.cbl"], "copy/NAMEPIC.cbl");
        for given in [&["--format", "free", "--dialect", "MF", "copy/NAMEPIC.cbl"][..], &["--project", ".", "src/NAMEPIC.cbl"]] {
            is_not_parsed(&f, &[&[command], given].concat(), given.last().unwrap());
        }
    }
}

/// STR-273 (HRLHLHPDF101): a copybook in which a source unit begins can be read alone, so its error is one.
#[test]
fn a_source_unit_in_a_copybook_with_an_error_stays_an_error() {
    let names = ["PROGRAM", "FUNCTION", "CLASS", "INTERFACE", "METHOD", "DELEGATE", "ENUM", "ITERATOR", "OPERATOR", "VALUETYPE", "ATTRIBUTE"].map(|n| format!("{n}-ID. W.\n"));
    let headings = ["IDENTIFICATION DIVISION.\nPROGRAM-ID. W.\n", "ID DIVISION.\nCLASS-ID. W.\n", "IDENTIFICATION DIVISION.\n", "ENVIRONMENT DIVISION.\n", "DATA DIVISION.\n", "PROCEDURE DIVISION USING A.\n", "TITLE \"T\"\nPROGRAM-ID. W.\n", "EJECT\nDATA DIVISION.\n", "000100 PROGRAM-ID. W.\n", "EXEC SQL COMMIT.\nPROGRAM-ID. W.\n", "*> A NOTE\nPROGRAM-ID. W.\n", "$SET ANS85\nPROGRAM-ID. W.\n", "MOVE 1 TO A.\nPROGRAM-ID. W.\n", "EXEC SQL COMMIT END-EXEC.\nPROGRAM-ID. W.\n"];
    for (k, heading) in headings.into_iter().chain(names.iter().map(|n| &**n)).enumerate() {
        let f = Folder::new(&format!("unit-{k}"), &[("W.cpy", &format!("{heading}PIC X(20).\n)( IS NOT COBOL.\n"))]);
        for command in ["check", "lint"] {
            is_not_parsed(&f, &[command, "--format", "free", "--dialect", "MF", "W.cpy"], "W.cpy");
        }
    }
    // The lines of the compiler of IBM before a program.
    for line in ["CBL LIB", "PROCESS LIB", "*CONTROL LIST"] {
        let f = Folder::new("unit-ibm", &[("W.cpy", &format!("       {line}\n       PROGRAM-ID. W.\n       PROCEDURE DIVISION.\n           )( IS NOT COBOL.\n"))]);
        is_not_parsed(&f, &["check", "--format", "fixed", "--dialect", "IBM", "W.cpy"], "W.cpy");
    }
    // A program in free format which is read in fixed format: its heading begins in the sequence number area.
    for text in ["PROGRAM-ID. W.\nPROCEDURE DIVISION.\n    )( IS NOT COBOL.\n", "DATA DIVISION.\n       )( IS NOT COBOL.\n"] {
        let f = Folder::new("unit-margin", &[("W.cpy", text)]);
        is_not_parsed(&f, &["check", "--format", "fixed", "--dialect", "MF", "W.cpy"], "W.cpy");
    }
    // Another error than that of the text which is not read.
    for text in [PARTS[0].1, "01 REC PIC X(4).\n"] {
        let f = Folder::new("two-directives", &[("W.cpy", &format!(">>SET CONSTANT A \"1\" >>SET CONSTANT B \"2\"\n{text}"))]);
        for command in ["check", "lint"] {
            let done = f.free(&[command], "GC", &["W.cpy"]);
            assert!(done.status == Some(1) && done.err.contains("a second directive on the line of one") && done.err.contains("Could not parse W.cpy"), "{done:?}");
        }
    }
}

/// STR-274: the words of a heading where none can stand.
#[test]
fn the_word_program_id_in_a_part_is_no_heading() {
    let texts = ["*> FOR PROGRAM-ID. CUST\nPIC X(20).\n", "MOVE PROGRAM-ID TO\n", "VALUE \"A. PROGRAM-ID. B\"\nPIC X(20).\n", "EXEC SQL SELECT T.PROGRAM-ID FROM T\n", "PIC X(20).\n05 ID PIC X.\n", "PIC X(20).\n05 DIVISION PIC X.\n", "EXEC SQL COMMIT END-EXEC\nEXEC SQL SELECT T.PROGRAM-ID FROM T\n"];
    for (k, text) in texts.iter().enumerate() {
        let f = Folder::new(&format!("word-{k}"), &[("W.cpy", text)]);
        for command in ["check", "lint"] {
            is_information(&f, &[command, "--format", "free", "--dialect", "MF", "W.cpy"], "W.cpy");
        }
    }
}

/// STR-275: a program with an error beside such a copybook is told alone, with status 1.
#[test]
fn a_program_with_an_error_beside_a_part_stays_an_error() {
    let f = Folder::new("beside", &[("all/BAD.cbl", "IDENTIFICATION DIVISION.\nPROGRAM-ID BAD\nXYZ.\n"), ("all/NAMEPIC.cpy", PARTS[0].1)]);
    for command in ["check", "lint"] {
        is_not_parsed(&f, &[command, "--format", "free", "--dialect", "MF", "all"], "all/BAD.cbl");
        let done = f.free(&[command], "MF", &["all"]);
        assert!(!done.err.contains("NAMEPIC") && done.out.is_empty(), "{done:?}");
        let (all, _) = f.json(command, "MF", &["all"]);
        let of: Vec<_> = all.iter().filter(|d| d["position"]["file"] == "all/NAMEPIC.cpy").map(|d| d["severity"].clone()).collect();
        assert_eq!(of, [json!("info")]);
    }
}

/// STR-276: what else is told of the file stays: bytes which are no character, and line endings, refused or accepted.
#[test]
fn what_else_is_told_of_a_part_stays() {
    let f = Folder::new("part-bytes", &[]);
    std::fs::write(f.0.join("BYTES.cpy"), b"PIC X(20). *> \xff\n").unwrap();
    std::fs::write(f.0.join("ENDS.cpy"), b"PIC X(20)\r\nVALUE \"A\"\nOCCURS 5.\r\n").unwrap();
    for command in ["check", "lint"] {
        let done = f.free(&[command], "MF", &["BYTES.cpy"]);
        assert!(done.status == Some(0) && done.err.starts_with("BYTES.cpy: warning: ") && done.err.lines().count() == 1, "{done:?}");
        let (all, status) = f.json(command, "MF", &["BYTES.cpy"]);
        let ids: Vec<&Value> = all.iter().map(|d| &d["id"]).collect();
        assert_eq!((ids, status), (vec![&json!("check.encoding.bytes"), &json!("check.syntax.copybook-part")], Some(0)));
        let (all, status) = f.json(command, "MF", &["ENDS.cpy"]);
        assert_eq!((all.len(), &all[0]["id"], &all[0]["severity"], status), (1, &json!("USR001"), &json!("error"), Some(1)), "{all:?}");
    }
    let (all, status) = f.json("check", "MF", &["--unspecified", "USR001=unguaranteed", "ENDS.cpy"]);
    let told: Vec<(&Value, &Value)> = all.iter().map(|d| (&d["id"], &d["severity"])).collect();
    assert_eq!((told, status), (vec![(&json!("USR001"), &json!("warning")), (&json!("check.syntax.copybook-part"), &json!("info"))], Some(0)));
}

/// STR-277: the commands which execute or translate it, or show what is in it, refuse it as before, and so does check --for.
#[test]
fn other_commands_refuse_a_part() {
    let f = Folder::new("part-run", &[("P.cbl", M), ("NAMEPIC.cpy", PARTS[0].1)]);
    let shows = ["layout", "flow", "uses"].map(|c| (vec![c], ""));
    for (way, _) in ways().into_iter().chain(shows) {
        let done = f.free(&way, "MF", &["P.cbl", "NAMEPIC.cpy"]);
        assert!(done.status == Some(1) && done.err.contains("Could not parse NAMEPIC.cpy"), "{way:?}: {done:?}");
    }
    // Those which are asked for the tree of each file.
    for way in [&["parse", "-o", "trees"][..], &["query", "count(//x)"], &["dialects"], &["batch"]] {
        let done = f.free(way, "MF", &["P.cbl", "NAMEPIC.cpy"]);
        let told = if way[0] == "batch" { "2 files, 1 failed to parse; " } else { "Could not parse NAMEPIC.cpy\n" };
        assert!(done.status == Some(1) && done.err.contains(told), "{way:?}: {done:?}");
    }
    let (all, status) = f.json("check", "MF", &["--for", "run,compile,java", "P.cbl", "NAMEPIC.cpy"]);
    let refused: Vec<&Value> = all.iter().filter(|d| d["id"] == "check.syntax.unparsable").map(|d| &d["refused_by"]).collect();
    assert_eq!((refused, status), (vec![&json!(["run", "compile", "java"])], Some(1)), "{all:?}");
    assert!(all.iter().all(|d| d["severity"] == "error"), "{all:?}");
}

/// STR-278: analyze has no unit for a copybook of the project. Where it has one, as for a source in a folder of COBCPY, the manifest has
/// what check --json tells, and no error.
#[test]
fn analyze_and_check_agree_on_a_part() {
    let row = "01 REC PIC X(4).\n";
    let f = Folder::new("part-graph", &[("src/CUST.cbl", CUST), ("src/NAMEPIC.cpy", PARTS[0].1), ("copy/TIMES.cbl", PARTS[2].1)]);
    let (units, _, err) = f.analyze("MF");
    assert_eq!((units.as_object().unwrap().keys().map(String::as_str).collect::<Vec<_>>(), &*err), (vec!["src/CUST.cbl"], ""));
    f.write("src/PART.cbl", PARTS[0].1);
    f.write("src/ROW.cbl", row);
    let toml = project("MF").replace("paths = [\"copy\"]", "paths = [\"copy\"]\ncobcpy = [\"src\"]");
    f.write("cobaltite.toml", &toml);
    let done = f.command(&["analyze", "--compress", "none", "-o", "cobcpy"]);
    assert_eq!((done.status, &*done.err), (Some(0), ""));
    let manifest: Value = serde_json::from_str(&std::fs::read_to_string(f.0.join("cobcpy/manifest.json")).unwrap()).unwrap();
    for (file, count) in [("src/PART.cbl", 1), ("src/ROW.cbl", 0)] {
        let unit = &manifest["units"][file];
        let done = f.command(&["check", "--json", "--project", ".", file]);
        let document: Value = serde_json::from_str(&done.out).unwrap();
        assert_eq!((&unit["warnings"], unit["warnings"].as_array().map(Vec::len)), (&document["diagnostics"], Some(count)), "{file}");
        // Its graph is not all of the file: `incomplete` stays.
        let incomplete = if count == 1 { json!(true) } else { Value::Null };
        assert_eq!((&unit["errors"], &unit["incomplete"], done.status), (&json!([]), &incomplete, Some(0)), "{unit}");
    }
    // Without the folder it is a source.
    let (units, _, err) = f.analyze("MF");
    assert!(units["src/PART.cbl"]["incomplete"] == true && err.contains("PART.cbl: could not be parsed"), "{units} {err}");
}

/// STR-273 (HRLHLHPDF101, HRLHLHPDFX01): a program of Micro Focus without a name and its Identification Division, in a folder which is one of
/// sources and of copybooks: its error stays, however the folder is given, and analyze loses neither the error nor, on a base, the
/// programs behind it.
#[test]
fn a_program_without_a_name_beside_copybooks_stays_an_error() {
    let ends = "PROCEDURE DIVISION.\nMOVE 1 TO A.\nGOBACK.\n";
    let behind = "END PROGRAM.\nIDENTIFICATION DIVISION.\nFUNCTION-ID. BEHIND.\nDATA DIVISION.\nLINKAGE SECTION.\n01 R PIC 9.\nPROCEDURE DIVISION RETURNING R.\nMOVE 1 TO R\nGOBACK.\nEND FUNCTION BEHIND.\n";
    let whole = format!("DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC 9.\n{ends}{behind}");
    let wrong = whole.replace("GOBACK.\nEND PROGRAM", "MVOE 2 TO A.\nGOBACK.\nEND PROGRAM");
    let f = Folder::new("nameless", &[("src/A.cbl", &whole)]);
    let toml = project("MF").replace("paths = [\"copy\"]", "cobcpy = [\"src\"]");
    f.write("cobaltite.toml", &toml);
    let analyze = |more: &[&str], out: &str| {
        let done = f.command(&[&["analyze", "--compress", "none", "-o", out], more].concat());
        let manifest: Value = serde_json::from_str(&std::fs::read_to_string(f.0.join(out).join("manifest.json")).unwrap()).unwrap();
        (manifest["units"]["src/A.cbl"].clone(), done)
    };
    let (unit, done) = analyze(&[], "base");
    assert!(unit["errors"] == json!([]) && unit["programs"].as_array().is_some_and(|p| p.len() == 2), "{unit} {done:?}");
    f.write("src/A.cbl", &wrong);
    f.write("src/B.cpy", &wrong);
    for command in ["check", "lint"] {
        for option in ["-I", "--cobcpy"] {
            is_not_parsed(&f, &[command, "--format", "free", "--dialect", "MF", option, "src", "src/A.cbl"], "src/A.cbl");
        }
        is_not_parsed(&f, &[command, "--project", ".", "src/A.cbl"], "src/A.cbl");
        is_not_parsed(&f, &[command, "--format", "free", "--dialect", "MF", "src/B.cpy"], "src/B.cpy");
    }
    let is_error = |unit: &Value| unit["incomplete"] == true && unit["errors"].as_array().is_some_and(|e| e.len() == 1);
    let (unit, done) = analyze(&[], "alone");
    assert!(is_error(&unit) && done.err.contains("A.cbl: could not be parsed"), "{unit} {done:?}");
    let (unit, done) = analyze(&["--base", "base/manifest.json"], "upper");
    assert!(is_error(&unit) && unit["kept"].as_array().is_some_and(|k| !k.is_empty()), "{unit} {done:?}");
}

/// STR-272: the folders of COBCPY are those in which COPY looks: `set COBCPY` of COBOPT on UNIX in place of --cobcpy (10.2.2.1.2 of cycobc,
/// Server Express 4.0 SP2), COPYPATH in place of both (HRCDRHCDIRCQ), COPYDIR (nge1742953117033); an empty one is the current folder; IBM does not read COBCPY.
#[test]
fn the_folders_of_copybooks_are_those_of_copy() {
    let f = Folder::new("cobcpy", &[("copy/N.cbl", PARTS[0].1), ("other/N.cbl", PARTS[0].1), ("N.cbl", PARTS[0].1), ("unix.toml", "format = 1\nname = \"unix-mf\"\nextends = [\"MF\"]\nplatform = \"unix\"\n")]);
    for (dialect, more, cobopt, file, is_copybook) in [
        ("MF", &["--cobcpy", "copy"][..], None, "copy/N.cbl", true),
        ("MF", &[], Some("set COBCPY=copy"), "copy/N.cbl", true),
        ("MF", &["--cobcpy", "other"], Some("set COBCPY=copy"), "copy/N.cbl", true),
        ("MF", &["--cobcpy", "other"], Some("set COBCPY=copy"), "other/N.cbl", false),
        ("MF", &["--cobcpy", "other", "--directives", "COPYPATH(copy)"], None, "copy/N.cbl", true),
        ("MF", &["--cobcpy", "other", "--directives", "COPYPATH(copy)"], None, "other/N.cbl", false),
        ("MF", &["--directives", "COPYDIR(copy)"], None, "copy/N.cbl", true),
        ("MF", &["--directives", "COPYDIR(copy)"], None, "other/N.cbl", false),
        ("MF", &["--cobcpy", ":copy"], None, "N.cbl", true),
        ("MF", &["--cobcpy", "copy"], None, "N.cbl", false),
        ("GC", &["--cobcpy", "copy"], None, "copy/N.cbl", true),
        ("IBM", &["--cobcpy", "copy"], None, "copy/N.cbl", false),
        ("IBM", &["-I", "copy"], None, "copy/N.cbl", true),
    ] {
        let rules: &[&str] = if dialect == "MF" { &["--rules", "unix.toml"] } else { &[] };
        // That COBOPT counts in place of --cobcpy is a warning of the settings, once.
        let is_replaced = cobopt.is_some() && more.contains(&"--cobcpy");
        for command in ["check", "lint"] {
            let args = [&[command, "--format", "free", "--dialect", dialect], rules, more, &[file]].concat();
            match is_copybook {
                true => is_information_with(&f, &args, file, cobopt, usize::from(is_replaced)),
                false => is_not_parsed_with(&f, &args, file, cobopt),
            }
        }
    }
}

/// STR-272 (HRLHLHPDF101): a program of Micro Focus without any heading cannot be told from a copybook in a folder of copybooks, so its error
/// is information there. The ways out of the guide: the header of a division, PROGRAM-ID, or a folder which is none of copybooks.
#[test]
fn a_program_without_any_heading_is_a_copybook_in_its_folder() {
    let sentences = "DISPLAY \"A\".\nMVOE 2 TO A.\nSTOP RUN.\n";
    let section = "WORKING-STORAGE SECTION.\n01 A PIC 9.\n)( BAD.\n";
    for (k, (text, header)) in [(sentences, "PROCEDURE DIVISION.\n"), (section, "DATA DIVISION.\n")].into_iter().enumerate() {
        let f = Folder::new(&format!("no-heading-{k}"), &[("h/BAD.cbl", text), ("h/HEAD.cbl", &format!("{header}{text}")), ("h/NAME.cbl", &format!("PROGRAM-ID. NAME.\n{header}{text}")), ("src/BAD.cbl", text)]);
        for command in ["check", "lint"] {
            let with = |file| [command, "--format", "free", "--dialect", "MF", "-I", "h", file];
            is_information(&f, &with("h/BAD.cbl"), "h/BAD.cbl");
            for file in ["h/HEAD.cbl", "h/NAME.cbl", "src/BAD.cbl"] {
                is_not_parsed(&f, &with(file), file);
            }
        }
    }
}

/// STR-279 (HRLHLHCOMP02): a mistake in a copybook is information with the place where the parser stopped; one in a statement is an
/// error of the program which copies it, with --preprocess and as a project.
#[test]
fn a_mistake_in_a_copybook_is_told_in_the_program() {
    let program = "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC 9.\nPROCEDURE DIVISION.\nCOPY STEPS.\nGOBACK.\n";
    let f = Folder::new("mistake", &[("src/P.cbl", program), ("src/STEPS.cpy", "MOVE 1 TO A.\nMVOE 2 TO A.\nADD 1 TO A.\n"), ("cobaltite.toml", &project("MF"))]);
    for command in ["check", "lint"] {
        is_information(&f, &[command, "--format", "free", "--dialect", "MF", "src/STEPS.cpy"], "src/STEPS.cpy");
        let (all, _) = f.json(command, "MF", &["src/STEPS.cpy"]);
        assert_eq!(all[0]["position"]["line"], 2, "{all:?}");
        is_not_parsed(&f, &[command, "--format", "free", "--dialect", "MF", "--preprocess", "src"], "src/P.cbl");
        is_not_parsed(&f, &[command, "--project", ".", "src"], "src/P.cbl");
    }
}

/// STR-270, 272, 273 (HRLHLHCOMP02): the formatter, unknown and detect do not do their work on a copybook which cannot be read alone. They
/// name it, and end with 0; a source and a copybook with a source unit, which cannot be parsed, are refused as before.
#[test]
fn other_readers_name_a_part_and_go_on() {
    let unit = "PROGRAM-ID. W.\nPIC X(20).\n)( IS NOT COBOL.\n";
    let f = Folder::new("part-readers", &[("all/P.cbl", M), ("all/NAMEPIC.cpy", PARTS[0].1), ("copy/NAMEPIC.cbl", PARTS[0].1), ("src/NAMEPIC.cbl", PARTS[0].1), ("unit/W.cpy", unit), ("cobaltite.toml", &project("MF"))]);
    for dialect in ["MF", "IBM", "GC"] {
        let free = ["--format", "free", "--dialect", dialect];
        for (given, file, is_part) in [(&["all"][..], "all/NAMEPIC.cpy", true), (&["-I", "copy", "copy"], "copy/NAMEPIC.cbl", true), (&["copy"], "copy/NAMEPIC.cbl", false), (&["src"], "src/NAMEPIC.cbl", false), (&["unit"], "unit/W.cpy", false)] {
            let status = Some(if is_part { 0 } else { 1 });
            let files = if given == ["all"] { 2 } else { 1 };
            for way in [&["format"][..], &["format", "--check"]] {
                let before = std::fs::read(f.0.join(file)).unwrap();
                // P.cbl is laid out by the first one.
                let done = f.command(&[way, &free, given].concat());
                assert_eq!(done.status, status, "{way:?} {given:?}: {done:?}");
                let why = if is_part { COPYBOOK_PART } else { "it cannot be parsed: " };
                assert!(done.err.contains(&format!("{file}: not formatted, as {why}")) && done.err.contains(", 1 not formatted\n"), "{way:?} {given:?}: {done:?}");
                assert_eq!(std::fs::read(f.0.join(file)).unwrap(), before);
            }
            let done = f.command(&[&["unknown"], &free[..], given].concat());
            assert_eq!(done.status, status, "{given:?}: {done:?}");
            let told = match is_part {
                true => done.err.starts_with(&format!("{file}: {COPYBOOK_PART}")) && done.err.contains(&format!("{files} files, 0 failed to parse, 1 copybooks which cannot be read alone; ")) && !done.err.contains("Could not parse"),
                false => done.err.contains(&format!("Could not parse {file}\n")) && done.err.contains(" files, 1 failed to parse; "),
            };
            assert!(told, "{given:?}: {done:?}");
            let done = f.command(&[&["detect", "--format", "free"], given].concat());
            assert_eq!(done.status, status, "{given:?}: {done:?}");
            let name = file.split('/').next_back().unwrap();
            let line = if is_part { format!("Parts      1 of {files} files are copybooks which cannot be read alone: {name}\n") } else { format!("Failed     1 of {files} files could not be parsed: {name}\n") };
            // Of parts alone it does not say that they could not be parsed.
            let first = if files == 2 { "all: " } else if is_part { "copy: nothing tells which compiler\n" } else { ": nothing could be parsed\n" };
            assert!(done.out.lines().next().is_some_and(|l| format!("{l}\n").contains(first)), "{given:?}: {done:?}");
            assert!(done.out.contains(&line) && !done.out.contains(if is_part { "Failed" } else { "Parts" }), "{given:?}: {done:?}");
        }
    }
    for (file, status) in [("all/NAMEPIC.cpy", 0), ("copy/NAMEPIC.cbl", 0), ("src/NAMEPIC.cbl", 1), ("unit/W.cpy", 1)] {
        let done = f.command(&["format", "--check", "--project", ".", file]);
        assert!(done.status == Some(status) && done.err.contains(COPYBOOK_PART) == (status == 0), "{file}: {done:?}");
    }
}

/// STR-270: detect takes the directives and the comments of such a copybook for hints, as those of a file which could not be parsed, and tells
/// no standard where nothing else was read.
#[test]
fn detect_takes_the_hints_of_a_part() {
    let part = "*> MICRO FOCUS\nPIC X(20).\n";
    let f = Folder::new("part-hints", &[("part/N.cpy", part), ("both/N.cpy", part), ("both/BAD.cbl", "PROGRAM-ID. W.\n)( IS NOT COBOL.\n"), ("with/N.cpy", part), ("with/P.cbl", M)]);
    for (folder, parts, status, has_standard) in [("part", "1 of 1", 0, false), ("both", "1 of 2", 1, false), ("with", "1 of 2", 0, true)] {
        let done = f.command(&["detect", "--format", "free", folder]);
        assert_eq!(done.status, Some(status), "{folder}: {done:?}");
        assert!(done.out.contains(&format!("Parts      {parts} files are copybooks which cannot be read alone: N.cpy\n")), "{folder}: {done:?}");
        assert!(done.out.lines().any(|l| l.starts_with("  Hints") && l.contains("N.cpy:1")), "{folder}: {done:?}");
        assert_eq!(done.out.lines().any(|l| l.starts_with("  Standard")), has_standard, "{folder}: {done:?}");
    }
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
    // Without its own header, so that the text would take PROGRAM-ID in.
    let direct = M.replace("IDENTIFICATION DIVISION.\n", "");
    let entry = "DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 K PIC X.\n";
    let f = Folder::new("missing", &[("ITEM.cbl", &format!("{entry}{M}")), ("COPY.cbl", &format!("{entry}COPY MISSING.\n{M}")), ("TAKEN.cbl", &format!("DATA DIVISION.\nFILE SECTION.\nCOPY MISSING.\n{direct}")), ("NAMES.cbl", &format!("SPECIAL-NAMES. DECIMAL-POINT IS COMMA.\nCOPY MISSING.\n{direct}"))]);
    let lost = lost("PROGRAM-ID M", false, "write it behind PROGRAM-ID M, each part in the division it belongs to, which is there once");
    for preprocess in [&[][..], &["--preprocess"]] {
        for (way, _) in ways() {
            let done = f.free(&[&way[..], preprocess].concat(), "MF", &["ITEM.cbl"]);
            assert_eq!((done.status, &*done.out, &*done.err), (Some(1), "", &*format!("ITEM.cbl:1:1: {lost}\n")), "{way:?}");
            let done = f.free(&[&way[..], preprocess].concat(), "MF", &["COPY.cbl"]);
            assert!(done.status == Some(1) && done.out.is_empty() && done.err.contains("something is missing here: COPY MISSING.") && !done.err.contains("the text before"), "{way:?}: {done:?}");
        }
        for file in ["COPY.cbl", "TAKEN.cbl", "NAMES.cbl"] {
            let done = f.free(&[&["check"], preprocess].concat(), "MF", &[file]);
            assert!((done.err.contains("COPY MISSING. in line ") || done.err.contains("Missing copybook MISSING")) && !done.out.contains("the text before"), "{file}: {done:?}");
            for (way, _) in ways() {
                let done = f.free(&[&way[..], preprocess].concat(), "MF", &[file]);
                assert!(done.status == Some(1) && done.out.is_empty() && done.err.contains("something is missing here: COPY MISSING.") && !done.err.contains("the text before"), "{file} {way:?}: {done:?}");
            }
        }
    }
}

/// STR-239 (HRLHLHPDF101): text before the program is refused in the source which starts; in another one of the run it is told with the
/// same words, and the run goes on. A source without a program is refused wherever it stands. check does not know which one starts.
#[test]
fn one_of_several_sources_has_no_program() {
    let f = Folder::new("several", &[("P.cbl", M), ("NONE.cbl", ""), ("LOST.cbl", &format!("{CLASS_CONTROL}{}", M.replace(" M.", " L.")))]);
    let told = lost("PROGRAM-ID L", true, "write it behind PROGRAM-ID L, each part in the division it belongs to, which is there once");
    for (way, _) in ways() {
        for files in [["NONE.cbl", "P.cbl"], ["P.cbl", "NONE.cbl"]] {
            let done = f.free(&way, "MF", &files);
            assert_eq!((done.status, &*done.out, &*done.err), (Some(1), "", &*format!("NONE.cbl:0:0: {NO_PROGRAM}\n")), "{way:?} {files:?}");
        }
        let done = f.free(&way, "MF", &["LOST.cbl", "P.cbl"]);
        assert_eq!((done.status, &*done.out, &*done.err), (Some(1), "", &*format!("LOST.cbl:1:1: {told}\n")), "{way:?}");
        let done = f.starts(&way, "MF", &["P.cbl", "LOST.cbl"], "M");
        assert_eq!((done.status, &*done.out, &*done.err), (Some(0), "A\n", &*format!("LOST.cbl:1:1: warning: {told}\n")), "{way:?}");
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
    let direct = "the text before PROGRAM-ID L takes it in";
    for (k, (source, words)) in [
        (format!("{CLASS_CONTROL}PROGRAM-ID. L.\n{body}"), direct),
        (format!("SPECIAL-NAMES. DECIMAL-POINT IS COMMA.\nPROGRAM-ID. L.\n{body}"), direct),
        (format!("CONFIGURATION SECTION.\nPROGRAM-ID. L.\n{body}"), direct),
        (format!("DATA DIVISION.\nFILE SECTION.\nPROGRAM-ID. L.\n{body}"), direct),
        (format!("ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nPROGRAM-ID. L.\n{body}"), direct),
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
                assert!(words != direct || done.err.starts_with("LIB.cbl:1:1: the text before ") && done.err.lines().count() == 1, "{source} {way:?} {files:?}: {done:?}");
                assert_eq!(done.err.matches("the text before ").count(), 1, "{source} {way:?} {files:?}: {done:?}");
            }
        }
        let done = f.free(&["check"], "MF", &["P.cbl", "LIB.cbl"]);
        assert!(done.status == Some(1) && done.out.matches("LIB.cbl:").count() >= 1 && done.out.contains("the text before "), "{source}: {done:?}");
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
            let done = f.free(&["check"], "MF", &["MAIN.cbl", "LIB.cbl"]);
            assert_eq!((done.status, done.out.contains("LIB.cbl:1:1: problem: the text before ")), (Some(i32::from(!text.is_empty())), !text.is_empty()), "{text}: {done:?}");
            for (way, _) in ways().iter().filter(|(way, _)| has_java || way[0] != "java") {
                let done = f.starts(way, "MF", &["MAIN.cbl", "LIB.cbl"], "Main");
                assert_eq!((done.status, &*done.out, done.err.contains(": warning: the text before ")), (Some(0), shown, !text.is_empty()), "{way:?} {text}: {done:?}");
            }
        }
    }
}

/// STR-257 (HRLHLHPDF101): every section and paragraph of the Environment and Data Divisions before a program, with and without the
/// header of the division, and with and without a header of the Identification Division for PROGRAM-ID: refused with one message, which
/// tells the cause; and the text where the message puts it.
#[test]
fn every_section_before_a_program() {
    let body = "PROCEDURE DIVISION.\nDISPLAY \"A\"\nGOBACK.\n";
    let configuration = "CONFIGURATION SECTION.\n";
    let environment = [
        "", configuration, "SOURCE-COMPUTER. PC.\n", "OBJECT-COMPUTER. PC.\n", "SPECIAL-NAMES.\n", "SPECIAL-NAMES. DECIMAL-POINT IS COMMA.\n", "REPOSITORY. CLASS K AS \"k\".\n",
        "CONFIGURATION SECTION.\nSOURCE-COMPUTER. PC.\n", "CONFIGURATION SECTION.\nSPECIAL-NAMES. DECIMAL-POINT IS COMMA.\n", "INPUT-OUTPUT SECTION.\n", "INPUT-OUTPUT SECTION.\nFILE-CONTROL.\n", "FILE-CONTROL.\n",
        "INPUT-OUTPUT SECTION.\nI-O-CONTROL.\n", "OBJECT SECTION.\n", CLASS_CONTROL, "OBJECT SECTION.\nCLASS-CONTROL.\nK IS CLASS \"k\".\n",
    ];
    let data = [
        "", "FILE SECTION.\n", "FILE SECTION.\nFD F.\n", "FILE SECTION.\nFD F.\n01 R PIC X.\n", "WORKING-STORAGE SECTION.\n", "WORKING-STORAGE SECTION.\n01 A PIC X.\n", "LOCAL-STORAGE SECTION.\n01 A PIC X.\n",
        "LINKAGE SECTION.\n01 A PIC X.\n", "COMMUNICATION SECTION.\n", "REPORT SECTION.\n", "SCREEN SECTION.\n", "SCREEN SECTION.\n01 S.\n03 LINE 1 COL 1 VALUE \"A\".\n",
    ];
    let divisions = [("ENVIRONMENT DIVISION.\n", &environment[..]), ("DATA DIVISION.\n", &data[..])];
    let texts: Vec<String> = divisions.iter().flat_map(|(header, all)| all.iter().flat_map(move |t| [format!("{header}{t}"), t.to_string()])).filter(|t| !t.is_empty()).collect();
    assert_eq!(texts.len(), 54);
    let next = std::sync::atomic::AtomicUsize::new(0);
    let one = |f: &Folder, text: &String| -> Vec<String> {
        let mut wrong = Vec::new();
        // These take in what stands behind them, if it does not begin a division.
        let takes_in = text.starts_with("ENVIRONMENT DIVISION.\n") && text.len() > "ENVIRONMENT DIVISION.\n".len() || environment.contains(&&**text) || text.contains("FILE SECTION") || text.contains("SCREEN SECTION");
        for header in ["IDENTIFICATION DIVISION.\n", ""] {
            let message = if header.is_empty() && takes_in { taken_in } else { lost };
            let told = message("PROGRAM-ID M", text.contains("CLASS-CONTROL"), "write it behind PROGRAM-ID M, each part in the division it belongs to, which is there once");
            f.write("S.cbl", &format!("{text}{header}PROGRAM-ID. M.\n{body}"));
            for (way, _) in ways() {
                let done = f.free(&way, "MF", &["S.cbl"]);
                if (done.status, &*done.out, &*done.err) != (Some(1), "", &*format!("S.cbl:1:1: {told}\n")) {
                    wrong.push(format!("{text}{header}{way:?}: {done:?}"));
                }
            }
            for command in ["check", "lint"] {
                let done = f.free(&[command], "MF", &["S.cbl"]);
                let problems: Vec<&str> = done.out.lines().filter(|l| l.contains(": problem: ") || l.contains(": uncertain: ")).collect();
                if done.status != Some(1) || problems != [format!("S.cbl:1:1: problem: {told}")] {
                    wrong.push(format!("{text}{header}{command}: {done:?}"));
                }
            }
        }
        f.write("S.cbl", &format!("PROGRAM-ID. M.\n{text}{body}"));
        // An FD needs its SELECT, wherever it stands.
        for (way, _) in ways().iter().filter(|_| !text.contains("FD F")) {
            let done = f.starts(way, "MF", &["S.cbl"], "M");
            if (done.status, &*done.out) != (Some(0), "A\n") {
                wrong.push(format!("the remedy for {text}{way:?}: {done:?}"));
            }
        }
        let done = f.free(&["check"], "MF", &["S.cbl"]);
        if done.status != Some(0) {
            wrong.push(format!("the remedy for {text}: {done:?}"));
        }
        wrong
    };
    // Each thread has a folder of its own.
    let work = |k: usize| -> Vec<String> {
        let f = Folder::new(&format!("sections-{k}"), &[]);
        std::iter::from_fn(|| texts.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed))).flat_map(|text| one(&f, text)).collect()
    };
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get()).min(8);
    let wrong: Vec<String> = std::thread::scope(|s| {
        let all: Vec<_> = (0..threads).map(|k| s.spawn({ let work = &work; move || work(k) })).collect();
        all.into_iter().flat_map(|t| t.join().unwrap()).collect()
    });
    assert!(wrong.is_empty(), "{} are wrong:\n{}", wrong.len(), wrong.join("\n"));
}

/// STR-259 (HRLHLHPDF101): what stands behind a PROGRAM-ID which was taken in, and other forms of it: the place in the message goes by
/// the divisions which the program has itself, and nothing else is told, also where these are another unit of the tree.
#[test]
fn the_program_behind_a_program_id_which_is_taken_in() {
    let body = "PROCEDURE DIVISION.\nDISPLAY \"A\"\nGOBACK.\n";
    let names = "SPECIAL-NAMES. DECIMAL-POINT IS COMMA.\n";
    let file = "DATA DIVISION.\nFILE SECTION.\n";
    let environment = "ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSOURCE-COMPUTER. PC.\n";
    let storage = "WORKING-STORAGE SECTION.\n01 B PIC X.\n";
    let id = "PROGRAM-ID. M.\n";
    for (k, (source, line, right)) in [
        (format!("{names}{id}{environment}{body}"), 1, format!("{id}{environment}{names}{body}")),
        (format!("{names}{id}{environment}DATA DIVISION.\n{storage}{body}"), 1, format!("{id}{environment}{names}DATA DIVISION.\n{storage}{body}")),
        (format!("{names}{id}DATA DIVISION.\n{storage}{body}"), 1, format!("{id}{names}DATA DIVISION.\n{storage}{body}")),
        (format!("{file}{id}DATA DIVISION.\n{storage}{body}"), 1, format!("{id}{file}{storage}{body}")),
        (format!("{file}{id}{storage}{body}"), 1, format!("{id}{file}{storage}{body}")),
        (format!("{file}{id}{environment}{body}"), 1, format!("{id}{environment}{file}{body}")),
        (format!("{names}{file}{id}{body}"), 1, format!("{id}{names}{file}{body}")),
        (format!("{names}PROGRAM-ID. \"M\".\n{body}"), 1, format!("PROGRAM-ID. \"M\".\n{names}{body}")),
        // The period behind the word is not needed for a heading.
        (format!("{names}PROGRAM-ID M.\n{body}"), 1, format!("PROGRAM-ID M.\n{names}{body}")),
        (format!("{file}PROGRAM-ID M.\n{body}"), 1, format!("PROGRAM-ID M.\n{file}{body}")),
        (format!("{names}{id}AUTHOR. ME.\n{body}"), 1, format!("{id}AUTHOR. ME.\n{names}{body}")),
        (format!("IDENTIFICATION DIVISION.\n{names}{id}{body}"), 1, format!("{id}{names}{body}")),
        (format!("PROGRAM-ID. A.\n{body}END PROGRAM A.\n{names}{id}{body}"), 6, format!("PROGRAM-ID. A.\n{body}END PROGRAM A.\n{id}{names}{body}")),
        // The divisions of the next program are not its own.
        (format!("{names}{id}{body}END PROGRAM M.\nPROGRAM-ID. B.\n{environment}{body}"), 1, format!("{id}{names}{body}END PROGRAM M.\nPROGRAM-ID. B.\n{environment}{body}")),
        (format!("{names}{id}END PROGRAM M.\nPROGRAM-ID. B.\n{environment}{body}"), 1, String::new()),
    ].into_iter().enumerate() {
        let f = Folder::new(&format!("behind-{k}"), &[("S.cbl", &source), ("RIGHT.cbl", &right)]);
        let told = taken_in("PROGRAM-ID M", false, "write it behind PROGRAM-ID M, each part in the division it belongs to, which is there once");
        for (way, _) in ways() {
            let done = f.free(&way, "MF", &["S.cbl"]);
            assert_eq!((done.status, &*done.out, &*done.err), (Some(1), "", &*format!("S.cbl:{line}:1: {told}\n")), "{source}{way:?}");
            if !right.is_empty() {
                let done = f.starts(&way, "MF", &["RIGHT.cbl"], if right.starts_with("PROGRAM-ID. A.") { "A" } else { "M" });
                assert_eq!((done.status, &*done.out), (Some(0), "A\n"), "{right}{way:?}: {done:?}");
            }
        }
        let done = f.free(&["check"], "MF", &["S.cbl"]);
        assert_eq!((done.status, done.out.lines().filter(|l| !l.contains(": remark: ")).collect::<Vec<_>>()), (Some(1), vec![&*format!("S.cbl:{line}:1: problem: {told}")]), "{source}");
    }
    // Another program behind it is told by itself: with the same fault, without a name, or one which does nothing; so is a clause
    // which the grammar does not know in the text.
    let told = taken_in("PROGRAM-ID M", false, "write it behind PROGRAM-ID M, each part in the division it belongs to, which is there once");
    let end = "END PROGRAM M.\n";
    let nameless = "not supported: what starts here is not a program, as it has no PROGRAM-ID, and only the first one of a file can have the name of the file (HRLHLHPDFX01)";
    for (k, (source, others)) in [
        (format!("{names}{id}{body}{end}{names}PROGRAM-ID. B.\n{body}"), vec![format!("7:1: problem: {}", told.replace("PROGRAM-ID M", "PROGRAM-ID B"))]),
        (format!("{names}{id}{body}{end}DISPLAY \"B\".\n"), vec![format!("7:1: uncertain: {nameless}")]),
        (format!("{names}{id}IDENTIFICATION DIVISION.\nPROGRAM-ID. B.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. C.\n{body}"), vec!["3:1: uncertain: B has neither a PROCEDURE DIVISION nor END PROGRAM before PROGRAM-ID C, so it does nothing: a source unit before another one has its end marker (HRLHLHPDF102)".to_string()]),
        // A program in the text, which takes in a further one: each is told of its own.
        (format!("{names}{id}{body}{end}ENVIRONMENT DIVISION.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. N.\nSCREEN SECTION.\nPROGRAM-ID. B.\n{body}"), vec![
            format!("7:1: problem: {}", lost("PROGRAM-ID N", false, "write it behind PROGRAM-ID N, each part in the division it belongs to, which is there once")),
            "8:1: problem: PROGRAM-ID N takes in PROGRAM-ID B, as it has no END PROGRAM before that: a source unit before another one has its end marker (HRLHLHPDF102); write END PROGRAM N. before PROGRAM-ID B".to_string(),
        ]),
        (format!("SPECIAL-NAMES. DECIMAL-POINT IS COMMA WIBBLE.\n{id}{body}"), vec!["1:39: problem: WIBBLE. PROGRAM-ID. M. is not known in SPECIAL-NAMES: the grammar skips it".to_string()]),
    ].into_iter().enumerate() {
        let f = Folder::new(&format!("behind-others-{k}"), &[("S.cbl", &source)]);
        let done = f.free(&["check"], "MF", &["S.cbl"]);
        let mut found: Vec<&str> = done.out.lines().filter(|l| !l.contains(": remark: ")).map(|l| l.trim_start_matches("S.cbl:")).collect();
        let first = format!("1:1: problem: {told}");
        let mut expected: Vec<&str> = std::iter::once(&*first).chain(others.iter().map(|o| &**o)).collect();
        found.sort();
        expected.sort();
        assert_eq!(found, expected, "{source}");
        let done = f.free(&["run"], "MF", &["S.cbl"]);
        assert!(done.status == Some(1) && done.err.starts_with(&format!("S.cbl:1:1: {told}\n")), "{source}: {done:?}");
        assert_eq!(done.err.lines().count(), [2, 2, 1, 3, 1][k], "{source}: {done:?}");
    }
    // What is wrong in the text besides is not told by the commands which refuse it for its place.
    let f = Folder::new("behind-data", &[("S.cbl", &format!("DATA DIVISION.\nWORKING-STORAGE SECTION.\n02 A PIC X.\n{id}{body}"))]);
    for (way, _) in ways() {
        let done = f.free(&way, "MF", &["S.cbl"]);
        assert_eq!((done.status, &*done.err), (Some(1), &*format!("S.cbl:1:1: {}\n", lost("PROGRAM-ID M", false, "write it behind PROGRAM-ID M, each part in the division it belongs to, which is there once"))), "{way:?}");
    }
}

/// STR-261 (HRLHLHPDFX01, HRLHLHPDF601): programs without PROGRAM-ID, which have the word elsewhere: the special register, an entry of
/// comments, a data-name, a column of SQL, a text which replaces it; and a copybook which has the end of the program before the word.
/// They run, and nothing is told.
#[test]
fn the_word_program_id_elsewhere_is_no_heading() {
    let body = "PROCEDURE DIVISION.\nDISPLAY \"A\"\nGOBACK.\n";
    let item = "DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 PROGRAM-ID PIC X(3) VALUE \"ITM\".\n";
    let shows = "PROCEDURE DIVISION.\nDISPLAY PROGRAM-ID\nGOBACK.\n";
    let f = Folder::new("word", &[("cp/REST.cpy", "PROCEDURE DIVISION.\nDISPLAY \"FIRST\"\nGOBACK.\nEND PROGRAM.\n")]);
    for (source, options, shown) in [
        (shows.to_string(), &[][..], "S\n"),
        ("PROCEDURE DIVISION.\nDISPLAY \"A\".\nDISPLAY PROGRAM-ID.\nGOBACK.\n".to_string(), &[], "A\nS\n"),
        (format!("IDENTIFICATION DIVISION.\nAUTHOR. SEE PROGRAM-ID OF THE MANUAL.\n{body}"), &[], "A\n"),
        (format!("AUTHOR. SEE PROGRAM-ID OF THE MANUAL.\n{body}"), &[], "A\n"),
        // In an entry of comments it can stand as a heading does.
        (format!("IDENTIFICATION DIVISION.\nAUTHOR. PROGRAM-ID OF THE MANUAL.\n{body}"), &[], "A\n"),
        (format!("IDENTIFICATION DIVISION.\nREMARKS. SEE THE MANUAL. PROGRAM-ID. X IS THERE.\n{body}"), &[], "A\n"),
        (format!("PROGRAM-ID. S.\nREMARKS. SEE THE MANUAL. PROGRAM-ID. X IS THERE.\nENVIRONMENT DIVISION.\n{body}"), &[], "A\n"),
        (format!("IDENTIFICATION DIVISION.\nREMARKS. SEE PROGRAM-ID OF THE MANUAL.\nENVIRONMENT DIVISION.\n{body}"), &[], "A\n"),
        (format!("$SET REMOVE\"PROGRAM-ID\"\n{item}{shows}"), &[], "ITM\n"),
        (format!("$SET REMOVE\"PROGRAM-ID\"\n{item}SCREEN SECTION.\n01 S.\n03 LINE 1 COL 1 PIC X(3) FROM PROGRAM-ID.\n01 T.\n03 LINE 2 COL 1 VALUE \"T\".\n{shows}"), &[], "ITM\n"),
        (format!("$SET REMOVE\"PROGRAM-ID\"\n{item}01 R REDEFINES PROGRAM-ID.\n03 A PIC X(3).\n{shows}"), &[], "ITM\n"),
        (format!("REPLACE ==PROGRAM-ID== BY ==PNAME==.\n{item}{shows}"), &["--preprocess"], "ITM\n"),
        (format!("SPECIAL-NAMES. DECIMAL-POINT IS COMMA.\nCOPY REST.\nPROGRAM-ID. M.\n{body}"), &["--preprocess", "-I", "cp"], "FIRST\n"),
        (format!("DATA DIVISION.\nFILE SECTION.\nCOPY REST.\nPROGRAM-ID. M.\n{body}"), &["--preprocess", "-I", "cp"], "FIRST\n"),
        (format!("{body}PROGRAM-ID. N.\n{body}END PROGRAM N.\nEND PROGRAM.\n"), &[], "A\n"),
    ] {
        f.write("S.cbl", &source);
        for command in ["check", "lint"] {
            let done = f.free(&[&[command], options].concat(), "MF", &["S.cbl"]);
            assert!(done.status == Some(0) || command == "lint", "{source}: {done:?}");
            assert!(!done.out.contains(": problem: ") && !done.out.contains(": uncertain: ") && !done.err.contains("the text before"), "{source} {command}: {done:?}");
        }
        for (way, _) in ways() {
            let done = f.starts(&[&way[..], options].concat(), "MF", &["S.cbl"], "S");
            assert_eq!((done.status, &*done.out), (Some(0), shown), "{source} {way:?}: {done:?}");
        }
    }
    // A column, in a program which needs no database to be read.
    let sql: String = "DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 H PIC X(3).\nPROCEDURE DIVISION.\n    EXEC SQL SELECT PROGRAM-ID INTO :H FROM T END-EXEC.\n    GOBACK.\n".lines().map(|l| format!("       {l}\n")).collect();
    f.write("Q.cbl", &sql);
    for command in ["check", "flow"] {
        let done = f.command(&[command, "--dialect", "MF", "--sql", "oracle", "Q.cbl"]);
        assert!(done.status == Some(0) && !done.out.contains("the text before") && !done.out.contains(": problem: "), "{command}: {done:?}");
    }
}

/// STR-263 (HRLHLHPDFX01): text of the Environment and Data Divisions which is no COBOL has the word behind a period: a cursor of SQL,
/// EXEC HTML, what REPLACE and COPY replace, comments, literals, directives and a part which `$IF` leaves out. The program runs, with a
/// name and without one, and nothing is told.
#[test]
fn the_word_program_id_in_other_text_is_no_heading() {
    let storage = "DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 H PIC X(3).\n";
    let body = "PROCEDURE DIVISION.\nDISPLAY \"A\"\nGOBACK.\n";
    let f = Folder::new("other-text", &[("cp/BOOK.cpy", "       01 X PIC X.\n       01 Y PIC X.\n")]);
    // In fixed format, as Pro*COBOL reads it; `$` and `*` stand in column 7.
    let fixed = |text: &str| -> String { text.lines().map(|l| format!("{}{l}\n", if l.starts_with(['$', '*']) { "      " } else { "       " })).collect() };
    let mut wrong = Vec::new();
    for (text, options) in [
        (format!("{storage}    EXEC SQL DECLARE C CURSOR FOR SELECT T.PROGRAM-ID FROM T\n    END-EXEC.\n"), &["--sql", "oracle"][..]),
        (format!("{storage}    EXEC SQL DECLARE C CURSOR FOR SELECT T . PROGRAM-ID X FROM T\n    END-EXEC.\n01 Z PIC X.\n"), &["--sql", "oracle"]),
        (format!("{storage}    EXEC HTML SEE. PROGRAM-ID. X END-EXEC.\n"), &[]),
        (format!("{storage}REPLACE ==. PROGRAM-ID. Q== BY ==. R==.\n01 Z PIC X.\n"), &["--preprocess"]),
        (format!("{storage}COPY BOOK REPLACING ==X. PROGRAM-ID. Q== BY ==X==.\n"), &["--preprocess", "-I", "cp"]),
        (format!("{storage}* SEE THE MANUAL. PROGRAM-ID. X.\n01 Z PIC X. *> SEE. PROGRAM-ID. X.\n"), &[]),
        (format!("{storage}01 L PIC X(20) VALUE \". PROGRAM-ID. X\".\n01 N PIC Z9.9.\n"), &[]),
        (format!("{storage}$DISPLAY SEE. PROGRAM-ID. X\n01 Z PIC X.\n"), &[]),
        ("SPECIAL-NAMES. DECIMAL-POINT IS COMMA.\n$IF NOWHERE DEFINED\nPROGRAM-ID. X.\n$END\n".to_string(), &[]),
    ] {
        for name in ["", "PROGRAM-ID. S.\n"] {
            f.write("S.cbl", &fixed(&format!("{name}{text}{body}")));
            let command = |way: &[&str]| -> Vec<String> { way.iter().chain(&["--dialect", "MF"]).chain(options).map(|w| w.to_string()).collect() };
            for check in ["check", "lint"] {
                let args = command(&[check]);
                let done = f.command(&args.iter().map(|a| &**a).chain(["S.cbl"]).collect::<Vec<_>>());
                if done.status != Some(0) && check == "check" || done.out.contains(": problem: ") || done.out.contains(": uncertain: ") {
                    wrong.push(format!("{name}{text}{check}: {done:?}"));
                }
            }
            for (way, _) in ways() {
                let args = command(&way);
                let done = f.started(&way, &args.iter().map(|a| &**a).chain(["S.cbl"]).collect::<Vec<_>>(), "S");
                if (done.status, &*done.out) != (Some(0), "A\n") {
                    wrong.push(format!("{name}{text}{way:?}: {done:?}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    // What the statements stand before is still found.
    f.write("S.cbl", &fixed(&format!("PROGRAM-ID. A.\n{storage}SCREEN SECTION.\n    EXEC HTML SEE. PROGRAM-ID. X END-EXEC.\nPROGRAM-ID. B.\n{body}")));
    let done = f.command(&["check", "--dialect", "MF", "S.cbl"]);
    assert!(done.status == Some(1) && done.out.contains("PROGRAM-ID A takes in PROGRAM-ID B,"), "{done:?}");
}

/// STR-262 (HRLHLHPDF102): a program which has a name takes in the PROGRAM-ID of the next one too, if it has no END PROGRAM before that:
/// refused with the cause, in check and lint too; with the end marker which the message asks for each is a program.
#[test]
fn a_program_with_a_name_takes_in_the_next_one() {
    let body = "PROCEDURE DIVISION.\nDISPLAY \"B\"\nGOBACK.\n";
    let told = "PROGRAM-ID A takes in PROGRAM-ID B, as it has no END PROGRAM before that: a source unit before another one has its end marker (HRLHLHPDF102); write END PROGRAM A. before PROGRAM-ID B";
    for (k, text) in ["DATA DIVISION.\nSCREEN SECTION.\n", "DATA DIVISION.\nFILE SECTION.\n", "ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\n", "SPECIAL-NAMES. DECIMAL-POINT IS COMMA.\n"].into_iter().enumerate() {
        let f = Folder::new(&format!("named-{k}"), &[("S.cbl", &format!("PROGRAM-ID. A.\n{text}PROGRAM-ID. B.\n{body}")), ("RIGHT.cbl", &format!("PROGRAM-ID. A.\n{text}END PROGRAM A.\nPROGRAM-ID. B.\n{body}")), ("P.cbl", M), ("CALLER.cbl", "PROGRAM-ID. C.\nPROCEDURE DIVISION.\nCALL \"A\"\nCALL \"B\"\nGOBACK.\n")]);
        for (way, _) in ways() {
            for files in [&["S.cbl"][..], &["P.cbl", "S.cbl"]] {
                let done = f.free(&way, "MF", files);
                assert_eq!((done.status, &*done.out, &*done.err), (Some(1), "", &*format!("S.cbl:1:1: {told}\n")), "{text} {way:?}");
            }
            let done = f.starts(&way, "MF", &["CALLER.cbl", "RIGHT.cbl"], "C");
            assert_eq!((done.status, &*done.out), (Some(0), "B\n"), "{text} {way:?}: {done:?}");
        }
        for command in ["check", "lint"] {
            let done = f.free(&[command], "MF", &["S.cbl"]);
            let problems: Vec<&str> = done.out.lines().filter(|l| l.contains(": problem: ") || l.contains(": uncertain: ")).collect();
            assert_eq!((done.status, problems), (Some(1), vec![&*format!("S.cbl:1:1: problem: {told}")]), "{text} {command}");
        }
        // Another dialect refuses it for what is missing, as before; check tells the cause where the grammar does not tell the word.
        let done = f.free(&["check"], "IBM", &["S.cbl"]);
        assert!(done.out.contains(": uncertain: PROGRAM-ID A takes in PROGRAM-ID B") != done.out.contains("the grammar skips it") && !done.out.contains("HRLHLH"), "{text}: {done:?}");
    }
}

/// STR-260: the other dialects refuse a program without a name: check tells the same cause, without a page, where the grammar does not tell
/// the word itself.
#[test]
fn other_dialects_tell_a_program_id_which_is_taken_in() {
    let body = "PROCEDURE DIVISION.\nDISPLAY \"A\"\nGOBACK.\n";
    let told = taken_in("PROGRAM-ID M", false, "write it behind PROGRAM-ID M, each part in the division it belongs to, which is there once").replace(" (HRLHLHPDF101)", "");
    let f = Folder::new("others-taken-in", &[("FILE.cbl", &format!("DATA DIVISION.\nFILE SECTION.\nPROGRAM-ID. M.\n{body}")), ("NAMES.cbl", &format!("SPECIAL-NAMES. DECIMAL-POINT IS COMMA.\nPROGRAM-ID. M.\n{body}"))]);
    for dialect in DIALECTS.into_iter().filter(|d| *d != "MF") {
        for command in ["check", "lint"] {
            let done = f.free(&[command], dialect, &["FILE.cbl"]);
            assert!(done.out.contains(&format!("FILE.cbl:1:1: uncertain: {told}\n")), "{dialect} {command}: {done:?}");
            let done = f.free(&[command], dialect, &["NAMES.cbl"]);
            assert!(done.status == Some(1) && done.out.contains("PROGRAM-ID. M. is not known in SPECIAL-NAMES: the grammar skips it\n") && !done.out.contains("the text before"), "{dialect} {command}: {done:?}");
        }
        for file in ["FILE.cbl", "NAMES.cbl"] {
            for (way, _) in ways() {
                let done = f.free(&way, dialect, &[file]);
                assert!(done.status.is_some_and(|s| s != 0) && done.out.is_empty(), "{dialect} {way:?}: {done:?}");
                assert!(!["IBM", "GC", "RM"].contains(&dialect) || done.err.contains(&format!("{file}:1:1: {told}\n")), "{dialect} {file} {way:?}: {done:?}");
            }
        }
    }
}

/// STR-258: another dialect with the rules of Micro Focus: refused as there, in the source which starts, and told in another one,
/// without a page of Micro Focus.
#[test]
fn other_dialects_with_the_rules_of_micro_focus() {
    let f = Folder::new("rules", &[("P.cbl", M), ("LOST.cbl", &format!("ENVIRONMENT DIVISION.\n{}", M.replace(" M.", " L.")))]);
    let told = lost("PROGRAM-ID L", false, "write it behind PROGRAM-ID L, each part in the division it belongs to, which is there once").replace(" (HRLHLHPDF101)", "");
    for dialect in DIALECTS.into_iter().filter(|d| *d != "MF") {
        for (way, _) in ways() {
            let way = [&way[..], &["--rules", "MF"]].concat();
            let done = f.free(&way, dialect, &["LOST.cbl"]);
            assert!(done.status == Some(1) && done.out.is_empty() && done.err.ends_with(&format!("LOST.cbl:1:1: {told}\n")), "{dialect} {way:?}: {done:?}");
            let done = f.starts(&way, dialect, &["P.cbl", "LOST.cbl"], "M");
            assert!((done.status, &*done.out) == (Some(0), "A\n") && done.err.contains(&format!("LOST.cbl:1:1: warning: {told}\n")), "{dialect} {way:?}: {done:?}");
        }
        let done = f.free(&["check", "--rules", "MF"], dialect, &["LOST.cbl"]);
        assert!(done.status == Some(1) && done.out.contains(&format!("LOST.cbl:1:1: problem: {told}\n")), "{dialect}: {done:?}");
    }
    // The other messages of units, and Micro Focus itself with its rules named.
    let sources = [("SENTENCES.cbl", "DISPLAY \"A\".\n".to_string()), ("BEHIND.cbl", format!("{M}END PROGRAM M.\nDISPLAY \"B\".\n")), ("IDLE.cbl", format!("PROGRAM-ID. E.\n{M}")), ("IN.cbl", format!("PROGRAM-ID. E.\n{M}END PROGRAM M.\nEND PROGRAM E.\n")), ("ALONE.cbl", "ENVIRONMENT DIVISION.\n".to_string()), ("TAKEN.cbl", format!("{CLASS_CONTROL}{}", M.replace("IDENTIFICATION DIVISION.\n", ""))), ("CONTROL.cbl", format!("{CLASS_CONTROL}{M}"))];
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
                let done = f.starts(&way, "MF", &["N.cbl", library], "N");
                assert!(done.err.contains(&format!("{library}:1:1: warning: the text before ")), "{way:?} {call}: {done:?}");
                let (is_well, out, err) = (done.status == Some(0), done.out, done.err);
                assert!(is_well == ends && out == shown, "{library} {way:?} {call}: {out} {err}");
                assert!(ends || err.contains(&format!("there is no program \"{called}\"")), "{library} {way:?} {call}: {err}");
            }
        }
    }
    // Without the header it is a program of its own.
    let f = Folder::new("called-behind", &[("N.cbl", &caller("CALL \"S\"\n")), ("LIB.cbl", &behind)]);
    for (way, _) in ways() {
        let done = f.starts(&way, "MF", &["N.cbl", "LIB.cbl"], "N");
        assert_eq!((done.status, &*done.out), (Some(0), "N\nS\nEND\n"), "{way:?}: {done:?}");
    }
    let done = f.free(&["check"], "MF", &["N.cbl", "LIB.cbl"]);
    assert!(done.status == Some(1) && done.out.contains("LIB.cbl:1:1: problem: the text before PROGRAM-ID S"), "{done:?}");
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
    let class = "CLASS-ID. C INHERITS FROM K.\n";
    let own_control = "CLASS-CONTROL.\nC IS CLASS \"c\"";
    for (k, (wrong, right)) in [
        (format!("{CLASS_CONTROL}{identification}{environment}{names}{body}"), format!("{identification}{environment}{names}{CLASS_CONTROL}{body}")),
        (format!("{names}{identification}{environment}{computer}{body}"), format!("{identification}{environment}{computer}{names}{body}")),
        (format!("{environment}{names}{identification}{environment}{computer}{body}"), format!("{identification}{environment}{computer}{names}{body}")),
        (format!("{data}{first}{identification}{data}{own}{body}"), format!("{identification}{data}{own}{first}{body}")),
        (format!("{data}{first}{identification}{environment}{names}{body}"), format!("{identification}{environment}{names}{data}{first}{body}")),
        (format!("{names}{identification}{data}{own}{body}"), format!("{identification}{names}{data}{own}{body}")),
        (format!("{names}{identification}{author}{body}"), format!("{identification}{author}{names}{body}")),
        (format!("{data}{first}{identification}{author}{body}"), format!("{identification}{author}{data}{first}{body}")),
        (format!("{names}{data}{first}{identification}{body}"), format!("{identification}{names}{data}{first}{body}")),
        (format!("{names}{data}{first}{identification}{environment}{computer}{data}{own}{body}"), format!("{identification}{environment}{computer}{names}{data}{own}{first}{body}")),
        (format!("{names}{data}{first}{identification}{environment}{computer}{body}"), format!("{identification}{environment}{computer}{names}{data}{first}{body}")),
        (format!("{names}{data}{first}{identification}{data}{own}{body}"), format!("{identification}{names}{data}{own}{first}{body}")),
        (format!("{CLASS_CONTROL}{class}{own_control}.\nEND CLASS C.\n"), format!("{class}{own_control}\nK IS CLASS \"k\".\nEND CLASS C.\n")),
    ].into_iter().enumerate() {
        let next = if wrong.contains("PROGRAM-ID") { "PROGRAM-ID M" } else { "CLASS-ID C" };
        let remedy = format!("write it behind {next}, each part in the division it belongs to, which is there once");
        let f = Folder::new(&format!("division-{k}"), &[("WRONG.cbl", &wrong), ("RIGHT.cbl", &right)]);
        let done = f.free(&["check"], "MF", &["WRONG.cbl"]);
        assert!(done.status == Some(1) && done.out.lines().any(|l| l.starts_with("WRONG.cbl:1:1: problem: the text before ") && l.ends_with(&format!("; {remedy}"))), "{wrong}{remedy}\n{done:?}");
        let done = f.free(&["check"], "MF", &["RIGHT.cbl"]);
        assert!(done.status == Some(0) && !done.out.contains(": problem: "), "{right}: {done:?}");
        for (way, _) in ways().iter().filter(|_| right.contains("PROGRAM-ID")) {
            let done = f.starts(way, "MF", &["RIGHT.cbl"], "M");
            assert_eq!((done.status, &*done.out), (Some(0), "A\n"), "{right} {way:?}: {done:?}");
        }
    }
}

/// STR-240 (HRLHLHPDF101): `cobaltite test` refuses such sources as `run` does.
#[test]
fn cobaltite_test_refuses_them() {
    let f = Folder::new("test", &[("NONE.cbl", ""), ("LOST.cbl", &format!("{CLASS_CONTROL}{M}"))]);
    let told = lost("PROGRAM-ID M", true, "write it behind PROGRAM-ID M, each part in the division it belongs to, which is there once");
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
        ("MF", format!("ENVIRONMENT DIVISION.\n{M}END PROGRAM M.\nEND PROGRAM.\n"), vec![format!("1:1: problem: {}", put("write it behind PROGRAM-ID M, each part in the division it belongs to, which is there once"))]),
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
        ("MF:LEVEL-12", format!("ENVIRONMENT DIVISION.\n{M}"), vec![format!("1:1: problem: {}", put("write it behind PROGRAM-ID M, each part in the division it belongs to, which is there once"))]),
        // A paragraph besides the header.
        ("MF", format!("IDENTIFICATION DIVISION.\nOPTIONS.\nARITHMETIC IS NATIVE.\n{M}"), vec![format!("1:1: problem: {}", put("write it behind PROGRAM-ID M, each part in the division it belongs to, which is there once"))]),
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
    assert!(done.out.contains(&put("write it behind PROGRAM-ID M, each part in the division it belongs to, which is there once")), "{done:?}");
    // Rules of one's own which want the Procedure Division: the program lacks it, and no page of Micro Focus is told.
    f.write("own.toml", "format = 1\nname = \"OWN\"\nextends = [\"MF\"]\n\n[types]\noptional-procedure-division = false\n");
    f.write("S.cbl", "DISPLAY \"A\".\n");
    let done = f.free(&["run", "--rules", "own.toml"], "MF", &["S.cbl"]);
    assert!(done.status == Some(1) && done.err.contains("S has no PROCEDURE DIVISION") && !done.err.contains("sentences alone"), "{done:?}");
    // In fixed format the numbers of the lines are no words of the text.
    let numbered: String = format!("*A NOTE\n ENVIRONMENT DIVISION.\n{}", M.lines().map(|l| format!(" {l}\n")).collect::<String>()).lines().enumerate().map(|(n, l)| format!("{:06}{l}\n", n + 1)).collect();
    f.write("N.cbl", &numbered);
    let done = f.command(&["run", "--dialect", "MF", "N.cbl"]);
    assert_eq!(done.err, format!("N.cbl:2:8: {}\n", put("write it behind PROGRAM-ID M, each part in the division it belongs to, which is there once")));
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

/// STR-265 (HRLHLHPDF101): the run of GRF-113, and what check tells of its two files: the text once, with the words of each way, and nothing at the CALLs.
#[test]
fn a_program_contained_in_the_text_before_it_is_called_by_nobody() {
    let main = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nPROCEDURE DIVISION.\nCALL \"S2\" ON EXCEPTION DISPLAY \"none S2\" END-CALL\nCALL \"TEXT\" ON EXCEPTION DISPLAY \"none TEXT\" END-CALL\nGOBACK.\n";
    let text = "ENVIRONMENT DIVISION.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. S2.\nPROCEDURE DIVISION.\nDISPLAY \"S2\"\nGOBACK.\n";
    let f = Folder::new("contained-in-text", &[("m.cbl", main), ("text.cbl", text)]);
    for (way, _) in ways() {
        let done = f.starts(&way, "MF", &["m.cbl", "text.cbl"], "M");
        assert_eq!((done.status, &*done.out), (Some(0), "none S2\nnone TEXT\n"), "{way:?}: {done:?}");
        assert!(done.err.contains("text.cbl:1:1: warning: the text before "), "{way:?}: {done:?}");
    }
    let (found, status) = f.json("check", "MF", &["m.cbl", "text.cbl"]);
    let errors: Vec<&Value> = found.iter().filter(|d| d["severity"] == "error").collect();
    assert!(status == Some(1) && errors.len() == 1 && errors[0]["position"]["file"] == "text.cbl" && errors[0]["text"].as_str().unwrap().starts_with("the text before "), "{found:?}");
    assert!(!found.iter().any(|d| d["position"]["file"] == "m.cbl"), "{found:?}");
    let (of_ways, _) = f.json("check", "MF", &["--for", "run,compile,java", "m.cbl", "text.cbl"]);
    assert_eq!(of_ways.iter().filter(|d| d["text"].as_str().unwrap().contains("the text before ")).count(), 1, "{of_ways:?}");
}

/// PHC-120 to PHC-122: `format` of a block with the word COPY (Pro*COBOL Programmer's Guide 26, 13.4.4): a second one changes nothing, the text
/// of the block stays, and the program ends and shows what it did before.
#[test]
fn format_keeps_a_block_with_the_word_copy_13_4_4() {
    let rows: Value = serde_json::from_str(include_str!("source_cases.json")).unwrap();
    for id in ["PHC-120a", "PHC-120b", "PHC-121a", "PHC-121b", "PHC-121c", "PHC-122a", "PHC-122b"] {
        let case = rows.as_array().unwrap().iter().find(|c| c["id"] == id).unwrap();
        let files: Vec<(String, String)> = case["files"].as_object().unwrap().iter().map(|(name, lines)| (name.clone(), lines.as_array().unwrap().iter().map(|l| l.as_str().unwrap()).collect::<Vec<_>>().join("\n"))).collect();
        let f = Folder::new(&format!("format-{id}"), &files.iter().map(|(name, text)| (&**name, &**text)).collect::<Vec<_>>());
        f.write("in.toml", "format = 1\nname = \"x\"\n");
        let options: Vec<&str> = case["options"].as_array().unwrap().iter().map(|o| o.as_str().unwrap()).collect();
        let run = || f.command(&[&["run", "--dialect", "MF", "--preprocess", "--input", "in.toml"], &options[..], &["a.cbl"]].concat());
        let words = || std::fs::read_to_string(f.0.join("a.cbl")).unwrap();
        let block = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ").split_once("EXEC SQL LOB ").map(|(_, rest)| rest.split_once("END-EXEC").unwrap().0.to_string());
        let (before, text) = (run(), words());
        let format = ["format", "--dialect", "MF", "--sql", "oracle", "a.cbl"];
        // A program with text which is not understood stays as it is (docs/using/formatter.md): not yet right for the name of a member with a
        // period (FML-140) and for REPLACE OFF behind END-IF (FML-141, HRLHLHCOMP03); LOB DUPL is no statement before REPLACE makes it one.
        let not_understood = match id {
            "PHC-121a" => Some("11:34 \"cpy\""),
            "PHC-121b" | "PHC-122a" => Some("15:20 \"OFF\""),
            "PHC-121c" | "PHC-122b" => Some("12:21 \"LOB DUPL"),
            _ => None,
        };
        let is_done = |done: &Done| match not_understood {
            Some(at) => done.status == Some(1) && done.err.contains(&format!("not formatted, as the parser did not understand the text at {at}")) && words() == text,
            None => done.status == Some(0),
        };
        let done = f.command(&format);
        assert!(is_done(&done), "{id}: {done:?}");
        let formatted = words();
        assert_eq!(block(&formatted), block(&text), "{id}: {formatted}");
        let done = f.command(&format);
        assert!(is_done(&done), "{id}: {done:?}");
        assert_eq!(words(), formatted, "{id}");
        let after = run();
        assert_eq!((after.status, &after.out), (before.status, &before.out), "{id}: {before:?} {after:?}");
        assert_eq!(before.status == Some(0), case["shows"].is_array(), "{id}: {before:?}");
    }
}

/// The lines about this file, by its path at their beginning.
fn lines_about<'a>(done: &'a Done, file: &str) -> Vec<&'a str> {
    done.out.lines().chain(done.err.lines()).filter(|l| l.strip_prefix("./").unwrap_or(l).starts_with(file)).collect()
}

/// `check --json` or `lint --json` with these arguments: its document, whose `exit` is the status.
fn document(f: &Folder, args: &[&str]) -> Value {
    let done = f.command(args);
    let document: Value = serde_json::from_str(&done.out).unwrap_or_else(|e| panic!("{e}: {args:?} {done:?}"));
    assert_eq!(document["exit"].as_i64(), done.status.map(i64::from), "{args:?}");
    document
}

/// The diagnostics at a file: severity and ID.
fn told_at(document: &Value, file: &str) -> Vec<(String, String)> {
    let at = |d: &&Value| d["position"]["file"].as_str().is_some_and(|f| f.ends_with(file));
    document["diagnostics"].as_array().unwrap().iter().filter(at).map(|d| (d["severity"].as_str().unwrap().to_string(), d["id"].as_str().unwrap_or_default().to_string())).collect()
}

/// The one diagnostic of a copybook which cannot be read alone.
fn part() -> Vec<(String, String)> {
    vec![("info".to_string(), "check.syntax.copybook-part".to_string())]
}

const TOTAL: &str = "IDENTIFICATION DIVISION.\nPROGRAM-ID. TOTAL.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 AMOUNT PIC X(5).\nPROCEDURE DIVISION.\nEXEC SQL SELECT A INTO :AMOUNT FROM\nCOPY TAB.\nEND-EXEC.\nDISPLAY AMOUNT.\nGOBACK.\n";
/// The same with the member which Pro*COBOL and Db2 need.
fn total_with_sqlca() -> String {
    TOTAL.replace("01 AMOUNT", "EXEC SQL INCLUDE SQLCA END-EXEC.\n01 AMOUNT")
}
const TAB: &str = "ORDERS WHERE A = 1\n";
/// The example of docs/using/source-units.md with SQL in place of the MOVE.
const CUST_SQL: &str = "IDENTIFICATION DIVISION.\nPROGRAM-ID. CUST.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\nEXEC SQL INCLUDE SQLCA END-EXEC.\n01 CUSTNAME\nCOPY NAMEPIC.\nPROCEDURE DIVISION.\nEXEC SQL SELECT C INTO :CUSTNAME FROM PLACES END-EXEC\nDISPLAY CUSTNAME\nGOBACK.\n";

/// STR-280 (HRLHLHCOMP02): copybooks which only their programs make whole say nothing beside them: a MOVE with `:F:`, a record with `:P:`, the option of an
/// ACCEPT, and the COMMAREA of a LINK, which alone is one information.
#[test]
fn copybooks_of_other_statements_say_nothing_hrlhlhcomp02() {
    let enters = "IDENTIFICATION DIVISION.\nPROGRAM-ID. ENTERS.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 CITY PIC X(10).\nPROCEDURE DIVISION.\nMOVE \"Tokyo\" TO CITY\nACCEPT CITY AT 0101\nCOPY OPTS.\nGOBACK.\n";
    let shift = "IDENTIFICATION DIVISION.\nPROGRAM-ID. SH.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 KEPT PIC X(8) VALUE \"ABCDEFGH\".\n01 GIVEN PIC X(8) VALUE \"12345678\".\nPROCEDURE DIVISION.\nCOPY SHIFT REPLACING ==:F:== BY ==GIVEN==.\nDISPLAY KEPT\nGOBACK.\n";
    let twice = "IDENTIFICATION DIVISION.\nPROGRAM-ID. TW.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\nCOPY CNT REPLACING ==:P:== BY ==A==.\nCOPY CNT REPLACING ==:P:== BY ==B==.\nPROCEDURE DIVISION.\nMOVE 2 TO A-N\nMOVE 4 TO B-N\nMOVE \"xyz\" TO A-TAIL\nMOVE A-TAIL TO B-TAIL\nDISPLAY A-TAIL B-TAIL\nGOBACK.\n";
    let slides = format!("$SET ODOSLIDE\n{twice}");
    let record = "01 :P:-REC.\n05 :P:-N PIC 9.\n05 :P:-T PIC X OCCURS 1 TO 5 DEPENDING ON :P:-N.\n05 :P:-TAIL PIC X(3).\n";
    let link = "IDENTIFICATION DIVISION.\nPROGRAM-ID. CC.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 W PIC X(8) VALUE \"ABCDEFGH\".\nPROCEDURE DIVISION.\nEXEC CICS LINK PROGRAM(\"CD\")\nCOPY CA.\nEND-EXEC\nDISPLAY W\nEXEC CICS RETURN END-EXEC.\n";
    let remark = "CITY is given a value, but it is never used [DAT001]";
    for (name, program, copybook, text, is_silent) in [
        ("shift", shift, "SHIFT.cpy", "MOVE :F:(3:6) TO KEPT(1:6)\n", true),
        ("slides", &slides, "CNT.cpy", record, true),
        ("twice", twice, "CNT.cpy", record, true),
        ("secure", enters, "OPTS.cpy", "WITH SECURE.\n", false),
        ("highlight", enters, "OPTS.cpy", "WITH HIGHLIGHT.\n", true),
        ("link", link, "CA.cpy", "COMMAREA(W)\n", true),
    ] {
        let f = Folder::new(&format!("silent-{name}"), &[("src/P.cbl", program), (&format!("src/{copybook}"), text)]);
        let done = f.free(&["check", "--preprocess"], "MF", &["src"]);
        assert_eq!(done.status, Some(0), "{name}: {done:?}");
        let all = format!("{}{}", done.out, done.err);
        assert!(!all.contains(copybook) && all.contains(remark) != is_silent, "{name}: {all}");
        assert!(name == "link" || all.is_empty() == is_silent, "{name}: {all}");
    }
    for dialect in ["MF", "IBM"] {
        let f = Folder::new(&format!("silent-commarea-{dialect}"), &[("CA.cpy", "COMMAREA(W)\n")]);
        let done = f.free(&["check", "--preprocess"], dialect, &["CA.cpy"]);
        assert_eq!((done.status, &*done.out, &*done.err), (Some(0), "", ""), "{dialect}");
        let (all, status) = f.json("check", dialect, &["--preprocess", "CA.cpy"]);
        assert_eq!((told_at(&serde_json::json!({ "diagnostics": all }), "CA.cpy"), status), (part(), Some(0)), "{dialect}");
    }
}

/// STR-281 (HRLHLHCOMP02; GUID-0499C071; SC27-8845-02, p. 289): a copybook with only the end of an SQL statement, beside the program with the COPY in its
/// block: check and lint of the folder say of the program what they say of it alone, with its status, and nothing of the copybook.
#[test]
fn the_text_of_a_block_in_a_copybook_hrlhlhcomp02_guid_0499c071() {
    for (sql, words) in [("openesql", None), ("oracle", Some(", which is partly in the COPY at ")), ("db2", Some("SC27-8845-02, p. 289"))] {
        let source = total_with_sqlca();
        let f = Folder::new(&format!("block-part-{sql}"), &[("src/TOTAL.cbl", &source), ("src/TAB.cpy", TAB)]);
        let options = ["--format", "free", "--dialect", "MF", "--sql", sql, "--preprocess"];
        let mut texts = Vec::new();
        for command in ["check", "lint"] {
            let (folder, alone) = (f.command(&[&[command], &options[..], &["src"]].concat()), f.command(&[&[command], &options[..], &["src/TOTAL.cbl"]].concat()));
            assert_eq!((folder.status, &folder.out, &folder.err), (alone.status, &alone.out, &alone.err), "{sql} {command}");
            assert_eq!(lines_about(&folder, "src/TAB.cpy"), Vec::<&str>::new(), "{sql} {command}: {folder:?}");
            let all = format!("{}{}", folder.out, folder.err);
            assert!(!all.contains("Could not parse"), "{sql} {command}: {all}");
            match words {
                Some(words) => assert_eq!(all.matches(words).count(), 1, "{sql} {command}: {all}"),
                None => assert!(!all.contains("not supported") && !all.contains("was not read"), "{sql} {command}: {all}"),
            }
            texts.extend(words.and_then(|w| all.lines().find(|l| l.contains(w)).and_then(|l| l.split_once("not supported: ")).map(|(_, text)| text.split(" [").next().unwrap().to_string())));
            let json = document(&f, &[&[command, "--json"], &options[..], &["src"]].concat());
            assert_eq!(told_at(&json, "TAB.cpy"), part(), "{sql} {command}: {json}");
        }
        // Both commands tell it in the same words.
        assert!(texts.windows(2).all(|t| t[0] == t[1]) && texts.len() == if words.is_some() { 2 } else { 0 }, "{sql}: {texts:?}");
    }
}

/// STR-282 (GUID-0499C071; HRLHLHCOMP02): the copybook of the guide with the PICTURE alone, whose item is a host variable. Of the folder the entry is told as
/// uncertain, and nothing of the copybook; for the ways which run it both are refused, with the words of `run` of the folder.
#[test]
fn a_host_variable_beside_the_part_of_its_entry_guid_0499c071() {
    let f = Folder::new("host-part", &[("src/CUST.cbl", CUST_SQL), ("src/NAMEPIC.cpy", "PIC X(20).\n")]);
    let options = ["--format", "free", "--dialect", "MF", "--sql", "oracle", "--preprocess"];
    let done = f.command(&[&["check"], &options[..], &["src"]].concat());
    let all = format!("{}{}", done.out, done.err);
    assert_eq!(lines_about(&done, "src/NAMEPIC.cpy"), Vec::<&str>::new(), "{all}");
    assert!(all.lines().any(|l| l.contains(": uncertain: ") && l.contains("CUSTNAME, whose entry is partly in the COPY")), "{all}");
    let json = document(&f, &[&["check", "--json", "--for", "run,compile,java"], &options[..], &["src"]].concat());
    assert_eq!(json["exit"], 1);
    let ran = f.command(&[&["run"], &options[..], &["src"]].concat());
    assert!(ran.status == Some(1) && ran.out.is_empty(), "{ran:?}");
    let of_part: Vec<&Value> = json["diagnostics"].as_array().unwrap().iter().filter(|d| d["position"]["file"].as_str().is_some_and(|p| p.ends_with("NAMEPIC.cpy"))).collect();
    assert!(!of_part.is_empty() && of_part.iter().all(|d| d["severity"] == "error" && ran.err.contains(d["text"].as_str().unwrap())), "{of_part:?} {ran:?}");
    assert!(of_part.iter().any(|d| d["refused_by"] == json!(["run", "compile", "java"])), "{of_part:?}");
}

/// STR-283 (docs/using/source-units.md, "Without --preprocess"; docs/using/json.md; STR-277, PHC-108): two projects with `expand = false`, whose COPY is in a
/// block and in an entry.
#[test]
fn a_project_which_does_not_read_its_parts() {
    let toml = |sql: &str| format!("[project]\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n{sql}\n[copybooks]\nexpand = false\n");
    let cust = "IDENTIFICATION DIVISION.\nPROGRAM-ID. CUST.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 CUSTNAME\nCOPY NAMEPIC.\nPROCEDURE DIVISION.\nMOVE \"Smith\" TO CUSTNAME\nDISPLAY CUSTNAME\nGOBACK.\n";
    for (name, sql, program, source, part_name, text, line) in [("sql", "sql = \"openesql\"\n", "TOTAL.cbl", TOTAL, "TAB", TAB, 8), ("cust", "", "CUST.cbl", cust, "NAMEPIC", "PIC X(20).\n", 6)] {
        let (source_file, part_file) = (format!("src/{program}"), format!("src/{part_name}.cpy"));
        let f = Folder::new(&format!("not-read-{name}"), &[("cobaltite.toml", &toml(sql)), (&source_file, source), (&part_file, text)]);
        let not_read = format!("COPY {part_name}. in line {line} was not read");
        for command in ["check", "lint"] {
            let done = f.command(&[command, "--project", ".", "src"]);
            let all = format!("{}{}", done.out, done.err);
            // SQL005 is a warning, with which lint ends with 1 (docs/using/lint.md, "Exit code").
            let status = i32::from(command == "lint" && name == "sql");
            assert!(done.status == Some(status) && all.matches(&not_read).count() == 1 && lines_about(&done, &part_file).is_empty(), "{name} {command}: {done:?}");
            assert_eq!(all.contains("[SQL005]"), command == "lint" && name == "sql", "{name} {command}: {all}");
        }
        let json = document(&f, &["check", "--json", "--project", ".", "src"]);
        assert_eq!((&json["exit"], told_at(&json, &part_file)), (&json!(0), part()), "{name}: {json}");
        let warned = |d: &&Value| d["severity"] == "warning" && d["text"].as_str().unwrap().contains(&not_read) && d["position"]["file"].as_str().is_some_and(|p| p.ends_with(program));
        assert_eq!(json["diagnostics"].as_array().unwrap().iter().filter(warned).count(), 1, "{name}: {json}");
        let json = document(&f, &["check", "--json", "--for", "run,compile,java", "--project", ".", "src"]);
        assert_eq!(json["exit"], 1, "{name}: {json}");
        let of_part = told_at(&json, &part_file);
        assert!(of_part.contains(&("error".to_string(), "check.syntax.unparsable".to_string())) && of_part.iter().all(|(severity, _)| severity != "info"), "{name}: {of_part:?}");
        // STR-286: java does not name the program beside a file which cannot be parsed, and says that its list is not complete.
        assert!(["run", "compile", "java"].iter().all(|way| json["for"][way]["complete"] == json!(false)), "{name}: {json}");
        let refused = |d: &&Value| d["severity"] == "error" && d["refused_by"] == json!(["run", "compile"]) && d["position"]["file"].as_str().is_some_and(|p| p.ends_with(program));
        assert!(json["diagnostics"].as_array().unwrap().iter().any(|d| refused(&d)), "{name}: {json}");
        for (way, made) in ways() {
            let done = f.command(&[&way[..], &["--project", ".", &source_file]].concat());
            assert!(done.status == Some(1) && done.out.is_empty() && done.err.contains(&format!("something is missing here: COPY {part_name}.")), "{name} {way:?}: {done:?}");
            assert!(!f.0.join(made).exists() || std::fs::read_dir(f.0.join(made)).is_ok_and(|mut d| d.next().is_none()), "{name} {way:?}: something was written");
        }
    }
}

/// STR-284 (docs/using/source-units.md, "`format`, `unknown` and `detect`"): the other readers of the folders of STR-281 and STR-282 name the copybook and end
/// with 0, and a second `format` changes nothing.
#[test]
fn other_readers_name_the_parts_of_sql_programs() {
    let total = total_with_sqlca();
    for (name, program, source, part_name, text) in [("total", "TOTAL.cbl", total.as_str(), "TAB.cpy", TAB), ("cust", "CUST.cbl", CUST_SQL, "NAMEPIC.cpy", "PIC X(20).\n")] {
        let f = Folder::new(&format!("sql-readers-{name}"), &[(&format!("all/{program}"), source), (&format!("all/{part_name}"), text)]);
        let options = ["--format", "free", "--dialect", "MF", "--sql", "oracle", "all"];
        let read = |file: &str| std::fs::read_to_string(f.0.join("all").join(file)).unwrap();
        let mut texts = Vec::new();
        // The first one lays the program out.
        for way in [&["format"][..], &["format"], &["format", "--check"], &["unknown"]] {
            let done = f.command(&[way, &options[..]].concat());
            assert!(done.status == Some(0) && format!("{}{}", done.out, done.err).contains(part_name), "{name} {way:?}: {done:?}");
            assert_eq!(read(part_name), text, "{name} {way:?}");
            texts.push(read(program));
        }
        assert!(texts.windows(2).all(|t| t[0] == t[1]), "{name}: {texts:?}");
        let copy = if name == "total" { "COPY TAB." } else { "COPY NAMEPIC." };
        assert!(texts[0].contains(copy), "{name}: {}", texts[0]);
        let done = f.command(&["detect", "all"]);
        assert!(done.status == Some(0) && format!("{}{}", done.out, done.err).contains(part_name), "{name}: {done:?}");
    }
}

/// STR-287 (HRLHLHPDF40K, HRLHLHPDF40R; docs/using/source-units.md, "A copybook which is a part of an entry"): a VALUE which a copybook brings under or into a redefinition is told
/// once, at its line of the copybook and with the statement which brought it in. The copybook is no error by itself, and where nothing is redefined nothing is told.
#[test]
fn a_value_in_a_copybook_under_a_redefinition_hrlhlhpdf40r() {
    let bad = "IDENTIFICATION DIVISION.\nPROGRAM-ID. BAD.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 D PIC X(6).\n01 P REDEFINES D.\n   COPY PARTS.\n01 Q PIC X(4).\n01 R REDEFINES Q\n   COPY PICV.\nPROCEDURE DIVISION.\n    DISPLAY \"ran\"\n    STOP RUN.\n";
    let good = "IDENTIFICATION DIVISION.\nPROGRAM-ID. GOOD.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 P.\n   COPY PARTS.\n01 D REDEFINES P PIC X(6).\n01 R\n   COPY PICV.\nPROCEDURE DIVISION.\n    DISPLAY D\n    DISPLAY R\n    STOP RUN.\n";
    let host = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. HBAD.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       EXEC SQL BEGIN DECLARE SECTION END-EXEC.\n       01 D PIC X(5).\n       01 P REDEFINES D.\n       EXEC SQL INCLUDE HOSTF END-EXEC.\n       EXEC SQL END DECLARE SECTION END-EXEC.\n       EXEC SQL INCLUDE SQLCA END-EXEC.\n       PROCEDURE DIVISION.\n           DISPLAY \"ran\"\n           STOP RUN.\n";
    let mf = Folder::new("value-in-copybook", &[("all/BAD.cbl", bad), ("all/GOOD.cbl", good), ("all/PARTS.cpy", "   05 Y PIC 9(4) VALUE 2026.\n   05 M PIC 99 VALUE 12.\n"), ("all/PICV.cpy", "PIC 9(4) VALUE 1.\n")]);
    let sql = Folder::new("value-in-member", &[("all/HOST1.cbl", host), ("all/HOSTF.cpy", "           05 HNAME PIC X(5) VALUE \"ab\".\n")]);
    let free: &[&str] = &["--format", "free", "--dialect", "MF", "--preprocess"];
    let oracle: &[&str] = &["--dialect", "MF", "--sql", "oracle", "--preprocess", "-I", "all"];
    // The file and the line of each VALUE, and the program and the line which brought it in.
    let of_mf = [("PARTS.cpy", 1, "BAD.cbl", 7), ("PARTS.cpy", 2, "BAD.cbl", 7), ("PICV.cpy", 1, "BAD.cbl", 10)];
    for (f, options, wanted) in [(&mf, free, &of_mf[..]), (&sql, oracle, &[("HOSTF.cpy", 1, "HOST1.cbl", 8)])] {
        let json = document(f, &[&["check", "--json"], options, &["all"]].concat());
        assert_eq!(json["exit"], 1, "{json}");
        let errors: Vec<&Value> = json["diagnostics"].as_array().unwrap().iter().filter(|d| d["severity"] == "error").collect();
        assert_eq!(errors.len(), wanted.len(), "{json}");
        for (d, (file, line, program, at)) in errors.iter().zip(wanted) {
            let ends = |v: &Value, name: &str| v.as_str().unwrap().ends_with(name);
            let place = &d["position"];
            assert!(d["id"] == "check.data.value-place" && ends(&place["file"], file) && place["line"] == *line, "{file}: {d}");
            assert!(place["copy"].as_array().unwrap().len() == 1 && ends(&place["copy"][0]["file"], program) && place["copy"][0]["line"] == *at, "{file}: {d}");
        }
        for command in ["check", "lint"] {
            let done = f.command(&[&[command], options, &["all"]].concat());
            assert_eq!((done.status, format!("{}{}", done.out, done.err).matches("cannot have VALUE").count()), (Some(1), wanted.len()), "{command}: {done:?}");
        }
    }
    let done = mf.command(&[&["check"], free, &["all/GOOD.cbl"]].concat());
    assert!(done.status == Some(0) && !format!("{}{}", done.out, done.err).contains("VALUE"), "{done:?}");
}

/// STR-288 (docs/using/json.md, `run.program.routine-address`; HRLHLHCOMP02): the warning of SET ... TO ENTRY of a routine in a copybook is told once, for the copy which has that name, at its
/// line of the copybook and with the COPY.
#[test]
fn a_routine_named_by_replacing_is_told_at_the_copybook_hrlhlhcomp02() {
    let f = Folder::new("routine-in-copybook", &[("M.cbl", "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 P PROCEDURE-POINTER.\nPROCEDURE DIVISION.\n    DISPLAY \"a\"\n    COPY SETP REPLACING ==:N:== BY ==\"MQCONN\"==.\n    COPY SETP REPLACING ==:N:== BY ==\"S\"==.\n    CALL P\n    STOP RUN.\nEND PROGRAM M.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nPROCEDURE DIVISION.\n    DISPLAY \"S\"\n    GOBACK.\nEND PROGRAM S.\n"), ("SETP.cpy", "    SET P TO ENTRY :N:\n")]);
    let json = document(&f, &["check", "--json", "--for", "run,compile", "--format", "free", "--dialect", "MF", "--preprocess", "M.cbl"]);
    let told: Vec<&Value> = json["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == "run.program.routine-address").collect();
    assert_eq!(told.len(), 1, "{json}");
    let place = &told[0]["position"];
    let ends = |v: &Value, name: &str| v.as_str().unwrap().ends_with(name);
    assert!(told[0]["text"].as_str().unwrap().contains("\"MQCONN\"") && ends(&place["file"], "SETP.cpy") && place["line"] == 1, "{json}");
    assert!(place["copy"].as_array().unwrap().len() == 1 && ends(&place["copy"][0]["file"], "M.cbl") && place["copy"][0]["line"] == 8, "{json}");
}

/// OES-090 (docs/using/input/openesql.md, "Host variables with a subscript"; iwu1742952492283 of Visual COBOL 12.0; SC27-8845-02, pp. 289, 290): `:QTY(2)` which a COPY brings into a block is
/// refused before the run, once, with the place of the statement; with Db2 the COPY itself is. Without a precompiler told, the message names NetCOBOL too.
#[test]
fn a_subscript_from_a_copybook_in_a_block_iwu1742952492283() {
    let source = ["IDENTIFICATION DIVISION.", "PROGRAM-ID. A.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "01 T.", "   05 QTY PIC S9(4) COMP OCCURS 3.", "PROCEDURE DIVISION.", "    DISPLAY \"ran\"", "    EXEC SQL INSERT INTO T1 VALUES (", "    COPY ARGS.", "    ) END-EXEC", "    GOBACK."];
    let source: String = source.iter().map(|l| format!("       {l}\n")).collect();
    let f = Folder::new("subscript-in-copybook", &[("a.cbl", &source), ("ARGS.cpy", "           :QTY(2)\n")]);
    let subscript = "as the host variable :QTY(2) has a subscript or is a part of an item, and ";
    let of = |why: &str| format!("{subscript}{why}");
    let refused = [
        (&["--sql", "openesql"][..], of("in OpenESQL \"subscripting is not allowed in SQL statements\""), "a.cbl:9:"),
        (&["--sql", "hirdb"], of("what it means to HiRDB no manual at hand tells"), "a.cbl:9:"),
        (&[], of("no precompiler which it can be for takes that"), "a.cbl:9:"),
        (&["--sql", "db2"], "SC27-8845-02, p. 289".to_string(), "a.cbl"),
    ];
    for (options, told, place) in refused {
        for (way, made) in ways() {
            let done = f.command(&[&way[..], &["--dialect", "MF", "--preprocess", "-I", "."], options, &["a.cbl"]].concat());
            assert!(done.status == Some(1) && done.out.is_empty(), "{options:?} {way:?}: {done:?}");
            let lines: Vec<&str> = done.err.lines().filter(|l| l.contains(&told)).collect();
            assert!(lines.len() == 1 && lines[0].contains(place), "{options:?} {way:?}: {done:?}");
            assert_eq!(done.err.contains("NetCOBOL"), options.is_empty(), "{options:?} {way:?}: {done:?}");
            assert!(!f.0.join(made).exists() || std::fs::read_dir(f.0.join(made)).is_ok_and(|mut d| d.next().is_none()), "{options:?} {way:?}: something was written");
        }
    }
}

/// The beginning of `t.cbl` in the tests of skipped text, up to the entries of its WORKING-STORAGE SECTION, which begin in line 5.
const HEAD: &str = "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n";
const END: &str = "PROCEDURE DIVISION.\nGOBACK.\n";
/// An entry with a mistake: `not understood: "A"` in column 20.
const VALU: &str = "01 N PIC X(4) VALU \"A\".\n";
const FREE: [&str; 4] = ["--format", "free", "--dialect", "MF"];
const PREPROCESSED: [&str; 5] = ["--format", "free", "--dialect", "MF", "--preprocess"];

/// `t.cbl` with these entries.
fn entries(text: &str) -> String {
    format!("{HEAD}{text}\n{END}")
}

/// In fixed format, each line from column 8 on, but those for the columns before.
fn fixed(lines: &str) -> String {
    let is_whole = |l: &str| l.starts_with("-INC") || l.starts_with("      ");
    lines.lines().map(|l| if is_whole(l) { format!("{l}\n") } else { format!("       {l}\n") }).collect()
}

/// The lines of check: the error at a place, its uncertain form, and that of the length of an item.
fn problem(place: &str, text: &str) -> String {
    format!("{place}: problem: not understood: {text}")
}

fn uncertain(place: &str, text: &str) -> String {
    format!("{place}: uncertain: not understood: {text}")
}

fn no_length(place: &str, name: &str) -> String {
    format!("t.cbl:{place}: uncertain: the length of {name} is not known: part of this entry was not understood")
}

/// `check` tells these lines and no other, where `…` at the end of one stands for its rest; `lint` tells them too, in their order; both
/// end with 1 where one is a problem, else with 0. With `--json` they have the same number of errors, and each skipped text has its ID,
/// severity and place.
fn checked(f: &Folder, options: &[&str], lines: &[String], row: &str) {
    let status = Some(i32::from(lines.iter().any(|l| l.contains(": problem: "))));
    let is = |told: &str, line: &String| line.strip_suffix('…').map_or(told == line, |start| told.starts_with(start));
    // A warning of lint about the block of a row would end it with 1.
    for (command, more) in [("check", &[][..]), ("lint", &["--rule", "SQL005=off"])] {
        let done = f.command(&[&[command], more, options, &["t.cbl"]].concat());
        let told: Vec<&str> = done.err.lines().chain(done.out.lines()).collect();
        assert_eq!(done.status, status, "{row} {command}: {told:#?}");
        if command == "check" {
            assert!(told.len() == lines.len() && told.iter().zip(lines).all(|(t, l)| is(t, l)), "{row}: {told:#?}\nexpected {lines:#?}");
        } else {
            let mut rest = told.iter();
            assert!(lines.iter().all(|l| rest.any(|t| is(t, l))), "{row} lint: {told:#?}\nexpected {lines:#?}");
            assert_eq!(told.iter().filter(|t| t.contains("not understood: ")).count(), lines.iter().filter(|l| l.contains("not understood: ")).count(), "{row} lint: {told:#?}");
        }
        let json = document(f, &[&[command, "--json"], more, options, &["t.cbl"]].concat());
        let of_text = |d: &&Value| d["id"] == "check.syntax.not-understood";
        let found: Vec<String> = json["diagnostics"].as_array().unwrap().iter().filter(of_text).map(|d| {
            let word = match (d["severity"].as_str().unwrap(), d["kind"].as_str().unwrap()) {
                ("error", "problem") => "problem",
                ("warning", "uncertain") => "uncertain",
                other => panic!("{row}: {other:?}"),
            };
            format!("{}:{}:{}: {word}: {}", d["position"]["file"].as_str().unwrap(), d["position"]["line"], d["position"]["column"], d["text"].as_str().unwrap())
        }).collect();
        let expected: Vec<&String> = lines.iter().filter(|l| l.contains(": not understood: ")).collect();
        assert_eq!(found.iter().collect::<Vec<_>>(), expected, "{row} {command} --json: {json}");
        assert_eq!((&json["exit"], json["summary"]["errors"].as_u64()), (&json!(status), Some(lines.iter().filter(|l| l.contains(": problem: ")).count() as u64)), "{row} {command} --json: {json}");
    }
}

/// `run` shows nothing, ends with 1 and tells each skipped text of these lines of check once, in the same words and at the same place.
fn refused_by_run(f: &Folder, options: &[&str], lines: &[String], row: &str) {
    let done = f.command(&[&["run"], options, &["t.cbl"]].concat());
    assert!(done.status == Some(1) && done.out.is_empty(), "{row}: {done:?}");
    for line in lines.iter().filter(|l| l.contains(": not understood: ")) {
        let words = line.replacen(": problem: ", ": ", 1).replacen(": uncertain: ", ": ", 1);
        assert_eq!(done.err.lines().filter(|l| l.contains(&words)).count(), 1, "{row}: {words}: {done:?}");
    }
}

/// A program `t.cbl`, checked and refused by run.
fn told_as_run(row: &str, text: &str, options: &[&str], lines: &[String]) {
    let f = Folder::new(&format!("skipped-{}", row.replace([' ', '"', '+'], "-")), &[("t.cbl", text)]);
    checked(&f, options, lines, row);
    refused_by_run(&f, options, lines, row);
}

const PARTS_WITH_MISTAKES: [(&str, &str, &str, &str); 3] = [
    ("PIC X(20) VALU \"A\".\n", "PIC X(20) VALUE \"A\".\n", "1:16", "\"A\""),
    ("PIX X(20).\n", "PIC X(20).\n", "1:6", "(20)"),
    ("PIC X(20) OCURS 5.\n", "PIC X(20) OCCURS 5.\n", "1:17", "5"),
];

/// STR-331, 344 (HRLHLHCOMP02: the text of the copybook is part of the program): a mistake in a copybook which is a part of an entry is an error of
/// the program which copies it, at its place in the copybook, however check and lint get it. The word put right, nothing is told; and without
/// --preprocess the copybook is not read.
#[test]
fn a_mistake_in_a_part_of_an_entry_is_an_error_hrlhlhcomp02() {
    let program = format!("{HEAD}01 N\nCOPY PART.\n{END}");
    for dialect in ["MF", "IBM", "GC"] {
        for (part, right, place, text) in PARTS_WITH_MISTAKES {
            let row = format!("STR-331 {dialect} {text}");
            let options = ["--format", "free", "--dialect", dialect, "--preprocess"];
            let f = Folder::new("mistake-entry", &[("t.cbl", &program), ("PART.cpy", part)]);
            let lines = [problem(&format!("PART.cpy:{place}"), text), no_length("5:1", "N")];
            checked(&f, &options, &lines, &row);
            refused_by_run(&f, &options, &lines, &row);
            let json = document(&f, &[&["check", "--json"], &options[..], &["t.cbl"]].concat());
            let error = &json["diagnostics"].as_array().unwrap().iter().find(|d| d["severity"] == "error").unwrap()["position"];
            let copy = error["copy"].as_array().unwrap();
            assert!(copy.len() == 1 && copy[0]["file"] == "t.cbl" && copy[0]["line"] == 6, "{row}: {json}");
            // Rules of lint come behind it, and none of their settings takes it away.
            let lint = |more: &[&str]| f.command(&[&["lint"], more, &options[..], &["t.cbl"]].concat());
            let (all, less) = (lint(&[]), lint(&["--rule", "DAT010=off", "--rule", "DAT=off"]));
            assert_eq!(less.status, Some(1), "{row}: {less:?}");
            assert!(all.out.starts_with(&lines[0]) && less.out.starts_with(&lines[0]), "{row}: {all:?} {less:?}");
            assert_eq!(less.out.lines().collect::<Vec<_>>(), lines, "{row}");
            // As a project, which reads the copybook by itself.
            f.write("p/src/t.cbl", &program);
            f.write("p/copy/PART.cpy", part);
            f.write("p/cobaltite.toml", &project(dialect));
            for command in ["check", "lint"] {
                let done = f.command(&[command, "--project", "p", "p/src"]);
                assert!(done.status == Some(1) && done.out.replace('\\', "/").contains(&format!("copy/PART.cpy:{place}: problem: not understood: {text}\n")) && done.out.matches("not understood: ").count() == 1, "{row} {command}: {done:?}");
            }
            // The copybook is not read.
            for command in ["check", "lint"] {
                let done = f.command(&[command, "--format", "free", "--dialect", dialect, "t.cbl"]);
                assert!(done.status == Some(0) && done.err.starts_with("t.cbl: preprocessing: COPY PART. in line 6 was not read") && !format!("{}{}", done.out, done.err).contains("not understood"), "STR-344 {command}: {done:?}");
            }
            is_information(&f, &["check", "--format", "free", "--dialect", dialect, "PART.cpy"], "PART.cpy");
            f.write("PART.cpy", right);
            let done = f.command(&[&["check"], &options[..], &["t.cbl"]].concat());
            assert_eq!((done.status, &*done.out, &*done.err), (Some(0), "", ""), "{row}");
        }
    }
    // STR-344: a whole entry in a copybook alone is in no program.
    let f = Folder::new("mistake-whole", &[("t.cbl", VALU), ("WHOLE.cpy", VALU)]);
    for command in ["check", "lint"] {
        let done = f.free(&[command], "MF", &["WHOLE.cpy"]);
        assert!(done.status == Some(0) && !format!("{}{}", done.out, done.err).contains("not understood"), "{command}: {done:?}");
    }
}

/// STR-336: a copybook copied twice in a source is told once, at the first COPY, as run tells it; in each of two sources once.
#[test]
fn a_mistake_in_a_copybook_copied_twice_is_told_once() {
    let part = PARTS_WITH_MISTAKES[0].0;
    let error = problem("PART.cpy:1:16", "\"A\"");
    let twice = format!("{HEAD}01 N1\nCOPY PART.\n01 N2\nCOPY PART.\n{END}");
    let two = format!("{HEAD}01 N1\nCOPY PART.\n{END}END PROGRAM P.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. Q.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N2\nCOPY PART.\n{END}END PROGRAM Q.\n");
    for (row, text, second) in [("STR-336 one", twice, "7:1"), ("STR-336 two", two, "14:1")] {
        let f = Folder::new("mistake-twice", &[("t.cbl", &text), ("PART.cpy", part)]);
        let lines = [error.clone(), no_length("5:1", "N1"), no_length(second, "N2")];
        checked(&f, &PREPROCESSED, &lines, row);
        refused_by_run(&f, &PREPROCESSED, &lines, row);
        let json = document(&f, &[&["check", "--json", "--for", "run,compile,java"], &PREPROCESSED[..], &["t.cbl"]].concat());
        let errors: Vec<&Value> = json["diagnostics"].as_array().unwrap().iter().filter(|d| d["severity"] == "error").collect();
        assert!(errors.len() == 1 && errors[0]["position"]["copy"][0]["line"] == 6 && errors[0]["refused_by"] == json!(["run", "compile", "java"]), "{row}: {json}");
    }
    let one = |name: &str| format!("{HEAD}01 N\nCOPY PART.\n{END}").replace("PROGRAM-ID. P.", &format!("PROGRAM-ID. {name}."));
    let f = Folder::new("mistake-sources", &[("A.cbl", &one("A")), ("B.cbl", &one("B")), ("PART.cpy", part)]);
    let done = f.command(&[&["check"], &PREPROCESSED[..], &["A.cbl", "B.cbl"]].concat());
    assert!(done.status == Some(1) && done.out.matches(&error).count() == 2, "STR-336 sources: {done:?}");
    for more in [&[][..], &["--for", "run,compile,java"]] {
        let json = document(&f, &[&["check", "--json"], more, &PREPROCESSED[..], &["A.cbl", "B.cbl"]].concat());
        let copied: Vec<&Value> = json["diagnostics"].as_array().unwrap().iter().filter(|d| d["severity"] == "error").map(|d| &d["position"]["copy"][0]["file"]).collect();
        assert_eq!(copied, ["A.cbl", "B.cbl"], "STR-336 sources: {json}");
    }
}

/// STR-332, 335, 337, 340: a mistake in an entry of the program itself, wherever the entry is, is told by check in the words and at the place of run; so
/// is a form which the grammar does not have yet (HRCDRHCDIRCJ; p. 5-37 of the ACUCOBOL-GT Reference Manual 8.1.3).
#[test]
fn a_mistake_in_a_data_entry_of_the_program_hrcdrhcdircj() {
    let a = |place: &str| problem(&format!("t.cbl:{place}"), "\"A\"");
    let at = |place: &str, text: &str| problem(&format!("t.cbl:{place}"), text);
    let nested = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\nGOBACK.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. Q.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{VALU}{END}END PROGRAM Q.\nEND PROGRAM P.\n");
    let class = format!("IDENTIFICATION DIVISION.\nCLASS-ID. C.\nOBJECT.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{VALU}END OBJECT.\nEND CLASS C.\n");
    let of_file = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT F ASSIGN \"f\".\nDATA DIVISION.\nFILE SECTION.\nFD F.\n{VALU}{END}");
    let linkage = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L PIC X VALU \"A\".\n{END}");
    for (row, text, lines) in [
        ("STR-332 two", entries("01 N PIC X(4) VALU \"A\".\n01 M PIC 9(3) VALU 1."), vec![a("5:20"), at("6:20", "1"), no_length("5:1", "N"), no_length("6:1", "M")]),
        ("STR-332 group", entries("01 G.\n   05 A PIC X(4) VALU \"A\"."), vec![a("6:23"), no_length("6:4", "A")]),
        ("STR-332 table", entries("01 T OCCURS 5 PIC X(4) VALU \"A\"."), vec![a("5:29"), no_length("5:1", "T")]),
        ("STR-332 redefines", entries("01 Y PIC X(4).\n01 R REDEFINES Y PIC X(4) VALU \"A\"."), vec![a("6:32"), no_length("6:1", "R")]),
        ("STR-332 declare", entries("EXEC SQL BEGIN DECLARE SECTION END-EXEC.\n01 H PIC X VALU \"A\".\nEXEC SQL END DECLARE SECTION END-EXEC."), vec![a("6:17"), no_length("6:1", "H")]),
        ("STR-332 linkage", linkage, vec![a("5:17"), no_length("5:1", "L")]),
        ("STR-332 fd", of_file, vec![a("10:20"), no_length("10:1", "N")]),
        ("STR-332 contained", nested, vec![a("9:20"), no_length("9:1", "N")]),
        ("STR-332 class", class, vec![a("6:20"), no_length("6:1", "N")]),
        ("STR-335 78", entries("78 G ?."), vec![at("5:4", "G ?")]),
        ("STR-335 88", entries("01 A PIC X.\n88 F ?."), vec![at("6:4", "F ?")]),
        ("STR-335 66", entries("01 A PIC X.\n66 C ?."), vec![at("6:4", "C ?")]),
        ("STR-335 05", entries("05 D PIC X ?."), vec!["t.cbl:5:1: problem: level 05 item without a level 01 item".into(), at("5:12", "?"), no_length("5:1", "D")]),
        ("STR-335 sql", entries("01 N PIC X(4) EXEC SQL FROB T1 END-EXEC."), vec![at("5:15", "EXEC SQL FROB T1 END-EXEC"), no_length("5:1", "N")]),
        ("STR-335 copy-x", entries("01 X PIC X(4) ?? COPY-X."), vec![at("5:15", "?? COPY-X"), no_length("5:1", "X")]),
        ("STR-335 literal", entries("01 X PIC X(4) VALU \"A\" \"COPY\"."), vec![at("5:20", "\"A\" \"COPY\""), no_length("5:1", "X")]),
        ("STR-335 names", entries("01 X PIC X(4) ?? MY_COPY T1 REPLACE_A."), vec![at("5:15", "?? MY_COPY T1 REPLACE_A"), no_length("5:1", "X")]),
        ("STR-335 placeholder", entries("01 WS-(TAG)-X PIC X(4)."), vec![at("5:6", &format!("-(TAG)-X PIC X(4); {}", "(TAG) looks like a placeholder which COPY REPLACING or REPLACE fills in, and nothing filled it in: check a source which others copy through a program which copies it")), no_length("5:1", "WS")]),
        ("STR-335 copy", entries("01 X PIC X.\n88 F VALU COPY."), vec![at("6:4", "F VALU COPY")]),
        ("STR-335 include", entries("01 X PIC X.\n88 REC-OK VALU INCLUDE."), vec![at("6:4", "REC-OK VALU INCLUDE")]),
        ("STR-335 include name", entries("01 X PIC X.\n88 REC-OK VALU INCLUDE T1."), vec![at("6:4", "REC-OK VALU INCLUDE T1")]),
        ("STR-335 include variable", entries("01 N PIC X(4) EXEC SQL INCLUDE :T1 END-EXEC."), vec![at("5:15", "EXEC SQL INCLUDE :T1 END-EXEC"), no_length("5:1", "N")]),
        ("STR-337", entries("01 d1 type \"System.DateTime\"."), vec![at("5:7", "type \"System.DateTime\""), no_length("5:1", "D1")]),
    ] {
        told_as_run(row, &text, &FREE, &lines);
    }
    // The rules of ACUCOBOL-GT are not known, so run needs others.
    let f = Folder::new("skipped-acu", &[("t.cbl", &entries("01 DN1 SPECIAL-NAMES CHART STATUS."))]);
    let lines = [at("5:8", "SPECIAL-NAMES CHART STATUS"), no_length("5:1", "DN1")];
    checked(&f, &["--format", "free", "--dialect", "ACU"], &lines, "STR-340");
    refused_by_run(&f, &["--format", "free", "--dialect", "ACU", "--rules", "MF"], &lines, "STR-340");
}

/// STR-334 (HRLHLHPDFX01): a unit without PROGRAM-ID behind a program has the error of its entry too; run refuses the unit and tells nothing of the entry.
#[test]
fn a_mistake_in_an_entry_of_what_is_no_program_hrlhlhpdfx01() {
    let text = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\nGOBACK.\nEND PROGRAM P.\nIDENTIFICATION DIVISION.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{VALU}{END}");
    let f = Folder::new("skipped-no-program", &[("t.cbl", &text)]);
    let unit = "what starts here is not a program, as it has no PROGRAM-ID";
    checked(&f, &FREE, &[problem("t.cbl:9:20", "\"A\""), no_length("9:1", "N"), format!("t.cbl:6:1: uncertain: not supported: {unit}…")], "STR-334");
    let done = f.free(&["run"], "MF", &["t.cbl"]);
    assert!(done.status == Some(1) && done.out.is_empty() && done.err.contains(unit) && !done.err.contains("not understood"), "{done:?}");
    let json = document(&f, &[&["check", "--json", "--for", "run"], &FREE[..], &["t.cbl"]].concat());
    let error = json["diagnostics"].as_array().unwrap().iter().find(|d| d["id"] == "check.syntax.not-understood").unwrap();
    assert!(error["severity"] == "error" && error["refused_by"].is_null(), "{json}");
}

/// STR-346, 347, 349: entries whose text is known have no such line, whatever their length, and text skipped elsewhere has none; a branch of conditional
/// lines which is not taken is not in the program; a name with `#` is told once (HRLHLHCLANU002, HRLHLHCLANU005).
#[test]
fn what_is_no_skipped_text_of_an_entry_hrlhlhclanu002() {
    for (row, entry) in [("DYNAMIC", "01 A DYNAMIC LENGTH."), ("ANY", "01 A ANY LENGTH."), ("GROUP-USAGE", "01 G GROUP-USAGE BIT."), ("TYPEDEF", "01 A PIC X(20) TYPEDEF."), ("VALUE", "01 A PIC X(20) VALUE \"A\" OCCURS 5.")] {
        let f = Folder::new("known-entry", &[("t.cbl", &entries(entry))]);
        let expected = match row {
            "DYNAMIC" => vec!["t.cbl:5:1: uncertain: the length of A is not known: it has DYNAMIC LENGTH, so its length varies at run time…".to_string()],
            "ANY" => vec!["t.cbl:5:1: uncertain: the length of A is not known: ANY LENGTH is not supported here".to_string()],
            "GROUP-USAGE" => vec!["t.cbl:5:1: uncertain: the length of G is not known: GROUP-USAGE is not supported here".to_string()],
            _ => Vec::new(),
        };
        checked(&f, &FREE, &expected, &format!("STR-346 {row}"));
    }
    let statement = format!("{HEAD}01 N PIC 9.\nPROCEDURE DIVISION.\nMOVE 1 TO N B 5 C.\nGOBACK.\n");
    let clause = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT F ASSIGN \"f\".\nDATA DIVISION.\nFILE SECTION.\nFD F WIBBLE 3.\n01 R PIC X(4).\n{END}");
    let screen = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nSCREEN SECTION.\n01 S.\n  05 VALU \"A\".\n{END}");
    let report = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT F ASSIGN \"f\".\nDATA DIVISION.\nFILE SECTION.\nFD F REPORT IS R.\nREPORT SECTION.\nRD R.\n01 G TYPE DETAIL.\n  05 LINE 1 COLUMN 1 PIC X VALU \"A\".\n{END}");
    for (row, text, expected) in [("statement", statement, &["check.names.undefined"][..]), ("clause", clause, &["check.syntax.skipped"]), ("screen", screen, &[]), ("report", report, &["check.syntax.error", "check.syntax.unparsable"])] {
        let f = Folder::new("skipped-elsewhere", &[("t.cbl", &text)]);
        let (all, status) = f.json("check", "MF", &["t.cbl"]);
        let ids: Vec<&str> = all.iter().filter(|d| d["severity"] == "error").map(|d| d["id"].as_str().unwrap()).collect();
        assert_eq!((&*ids, status), (expected, Some(i32::from(!expected.is_empty()))), "STR-346 {row}: {all:?}");
        assert!(all.iter().all(|d| d["id"] != "check.syntax.not-understood"), "STR-346 {row}: {all:?}");
    }
    let mf = format!("{HEAD}$SET CONSTANT A(1)\n01 N PIC X(4)\n$IF A = 1\n   VALUE \"A\"\n$ELSE\n   FROB \"B\"\n$END\n   .\n{END}");
    let gc = format!("{HEAD}>>DEFINE A AS 1\n01 N PIC X(4)\n>>IF A = 1\n   VALUE \"A\"\n>>ELSE\n   FROB \"B\"\n>>END-IF\n   .\n{END}");
    let oracle = fixed(&format!("{HEAD}EXEC ORACLE DEFINE A END-EXEC.\nEXEC ORACLE IFDEF A END-EXEC.\n01 N PIC X(4) VALUE \"A\".\nEXEC ORACLE ELSE END-EXEC.\n01 N PIC X(4) FROB \"A\".\nEXEC ORACLE ENDIF END-EXEC.\n{END}"));
    for (row, text, options) in [("$IF", mf, &FREE[..]), (">>IF", gc, &["--format", "free", "--dialect", "GC"]), ("IFDEF", oracle, &["--format", "fixed", "--dialect", "MF", "--sql", "oracle"])] {
        for more in [&[][..], &["--preprocess"]] {
            let f = Folder::new("skipped-branch", &[("t.cbl", &text)]);
            checked(&f, &[options, more].concat(), &[], &format!("STR-347 {row} {more:?}"));
        }
    }
    // The skipped text begins at the sign, or before the name.
    for (entry, told) in [("01 Y# PIC X.", "t.cbl:6:4: problem: Y# is no name: …"), ("01 A?B# PIC X.", "t.cbl:6:6: problem: B# is no name: …")] {
        let f = Folder::new("skipped-sign", &[("t.cbl", &entries(&format!("01 X PIC X.\n{entry}")))]);
        checked(&f, &FREE, &[told.into()], &format!("STR-349 {entry}"));
    }
}

/// STR-333, 341 to 343, 345, 348 (HRLHLHCOMP02, HRLHLHCOMP03: copied text is part of the program, and REPLACE changes the text behind it): where a COPY,
/// REPLACE or include which was not done stands in the entry or before it, the skipped text is uncertain, in the same words; else it is an error.
#[test]
fn what_was_not_done_leaves_it_uncertain_hrlhlhcomp03() {
    let replace = "REPLACE ==VALU== BY ==VALUE==.\n";
    let not_read = |statement: &str, line: usize| format!("t.cbl: preprocessing: {statement} in line {line} was not read…");
    let may = |place: &str, text: &str| uncertain(&format!("t.cbl:{place}"), text);
    let is = |place: &str, text: &str| problem(&format!("t.cbl:{place}"), text);
    let include = "EXEC SQL INCLUDE NOTHERE END-EXEC";
    let no_member = "t.cbl: preprocessing: Missing SQL include file NOTHERE".to_string();
    let no_copy = |name: &str| format!("t.cbl: preprocessing: Missing copybook {name}");
    // With the lines of the preprocessing without and with --preprocess.
    for (row, text, warned, warned_with, lines) in [
        ("STR-341 88", "01 X PIC X.\n88 T1 COPY NOTHERE.".to_string(), not_read("COPY NOTHERE.", 6), no_copy("NOTHERE"), vec![may("6:4", "T1 COPY NOTHERE")]),
        ("STR-341 include", format!("01 X PIC X(4) {include}."), not_read(include, 5), no_member.clone(), vec![may("5:15", include), no_length("5:1", "X")]),
        ("STR-341 88 include", format!("01 X PIC X.\n88 F {include}."), not_read(include, 6), no_member.clone(), vec![may("6:4", &format!("F {include}"))]),
        ("STR-341 value", "01 N PIC X(4) VALUE COPY P1..".to_string(), not_read("COPY P1.", 5), no_copy("P1"), vec![may("5:15", "VALUE COPY P1"), no_length("5:1", "N")]),
        ("STR-343 copy before", format!("COPY NOTHERE.\n{VALU}"), not_read("COPY NOTHERE.", 5), no_copy("NOTHERE"), vec![may("6:20", "\"A\""), no_length("6:1", "N")]),
        ("STR-343 copy behind", format!("{VALU}COPY NOTHERE."), not_read("COPY NOTHERE.", 6), no_copy("NOTHERE"), vec![is("5:20", "\"A\""), no_length("5:1", "N")]),
        ("STR-343 include before", format!("{include}.\n{VALU}"), not_read(include, 5), no_member.clone(), vec![may("6:20", "\"A\""), no_length("6:1", "N")]),
        ("STR-343 include behind", format!("{VALU}{include}."), not_read(include, 6), no_member.clone(), vec![is("5:20", "\"A\""), no_length("5:1", "N")]),
        ("STR-343 sqlca", format!("EXEC SQL INCLUDE SQLCA END-EXEC.\n{VALU}"), String::new(), no_member.replace("NOTHERE", "SQLCA"), vec![is("6:20", "\"A\""), no_length("6:1", "N")]),
        ("STR-343 sqlca inside", "01 N PIC X(4) EXEC SQL INCLUDE SQLCA END-EXEC.".into(), String::new(), no_member.replace("NOTHERE", "SQLCA"), vec![is("5:15", "EXEC SQL INCLUDE SQLCA END-EXEC"), no_length("5:1", "N")]),
        ("STR-343 block", format!("EXEC SQL DECLARE C1 CURSOR FOR\nCOPY NOPE.\nEND-EXEC.\n{VALU}"), not_read("COPY NOPE.", 6), no_copy("NOPE"), vec![may("8:20", "\"A\""), no_length("8:1", "N")]),
        ("STR-343 replace off", format!("REPLACE OFF.\n{VALU}"), String::new(), String::new(), vec![is("6:20", "\"A\""), no_length("6:1", "N")]),
        ("STR-343 cursor", format!("EXEC SQL DECLARE C1 CURSOR FOR SELECT REPLACE(A, 'x', 'y') FROM T1 END-EXEC.\n{VALU}"), String::new(), String::new(), vec![is("6:20", "\"A\""), no_length("6:1", "N")]),
        ("STR-345", format!("{VALU}78 G ?.\nREPLACE ==XX== BY ==YY==."), not_read("REPLACE ==XX== BY ==YY==.", 7), String::new(), vec![is("5:20", "\"A\""), is("6:4", "G ?"), no_length("5:1", "N")]),
    ] {
        for (options, warned) in [(&FREE[..], warned), (&PREPROCESSED, warned_with)] {
            let lines: Vec<String> = [warned].into_iter().filter(|w| !w.is_empty()).chain(lines.iter().cloned()).collect();
            told_as_run(row, &entries(&text), options, &lines);
        }
    }
    // A REPLACE which was done makes the entry right, or it is certain that it does not.
    let made_right = entries(&format!("{replace}{VALU}"));
    told_as_run("STR-342", &made_right, &FREE, &[not_read(replace.trim_end(), 5), may("6:20", "\"A\""), no_length("6:1", "N")]);
    let f = Folder::new("replaced", &[("t.cbl", &made_right)]);
    checked(&f, &PREPROCESSED, &[], "STR-342");
    assert_eq!(f.command(&[&["run"], &PREPROCESSED[..], &["t.cbl"]].concat()).status, Some(0));
    told_as_run("STR-333", &entries(&format!("REPLACE ==XX== BY ==YY==.\n{VALU}")), &PREPROCESSED, &[is("6:20", "\"A\""), no_length("6:1", "N")]);
    let f = Folder::new("copied-before", &[("t.cbl", &entries(&format!("COPY OK.\n{VALU}"))), ("OK.cpy", "01 K PIC X.\n")]);
    checked(&f, &PREPROCESSED, &[is("6:20", "\"A\""), no_length("6:1", "N")], "STR-343 a copy which was done");
    let f = Folder::new("resource-before", &[("t.cbl", &entries(&format!("COPY RESOURCE \"a.bmp\".\n{VALU}")))]);
    checked(&f, &["--format", "free", "--dialect", "ACU"], &[is("6:20", "\"A\""), no_length("6:1", "N")], "STR-343 COPY RESOURCE");
    // Wherever the grammar leaves a REPLACE.
    let program = |environment: &str, data: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\n{environment}DATA DIVISION.\n{data}WORKING-STORAGE SECTION.\n{VALU}{END}");
    let files = "ENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n";
    let (select, file) = ("SELECT F ASSIGN \"f\".\n", "FILE SECTION.\nFD F.\n01 REC PIC X.\n");
    let replaced_file = file.replace("FD F.", &format!("{replace}FD F."));
    let second = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. Q.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{VALU}{END}END PROGRAM Q.\n");
    for (place, text, line, before_line) in [
        ("top", format!("{replace}{}", program("", "")), 6, 1),
        ("environment", program(&format!("ENVIRONMENT DIVISION.\n{replace}"), ""), 7, 4),
        ("special-names", program(&format!("ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES.\n{replace}DECIMAL-POINT IS COMMA.\n"), ""), 10, 6),
        ("source-computer", program(&format!("ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSOURCE-COMPUTER. X.\n{replace}OBJECT-COMPUTER. X.\n"), ""), 10, 6),
        ("before select", program(&format!("{files}{replace}{select}"), file), 13, 6),
        ("behind select", program(&format!("{files}{select}{replace}"), file), 13, 7),
        ("before fd", program(&format!("{files}{select}"), &replaced_file), 13, 9),
        ("between", format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\n{END}END PROGRAM P.\n{replace}{second}"), 11, 6),
        ("earlier", format!("{HEAD}{replace}01 M PIC X.\n{END}END PROGRAM P.\n{second}"), 14, 5),
    ] {
        let row = format!("STR-348 {place}");
        assert!(text.lines().nth(before_line - 1).is_some_and(|l| l.starts_with("REPLACE")) && text.lines().nth(line - 1).is_some_and(|l| l.starts_with("01 N")), "{row}");
        let f = Folder::new("replace-left", &[("t.cbl", &text)]);
        let (all, _) = f.json("check", "MF", &["t.cbl"]);
        let told: Vec<_> = all.iter().filter(|d| d["id"] == "check.syntax.not-understood" && d["position"]["line"] == line).map(|d| (d["severity"].as_str().unwrap(), &d["position"]["column"], d["text"].as_str().unwrap())).collect();
        assert_eq!(told, [("warning", &json!(20), "not understood: \"A\"")], "{row}: {all:?}");
        // What these sources tell beside it: the REPLACE in the divisions which know no other text.
        let errors = all.iter().filter(|d| d["severity"] == "error").count();
        assert_eq!(errors, usize::from(["special-names", "source-computer", "before select", "behind select"].contains(&place)), "{row}: {all:?}");
    }
    let inside = entries(&format!("01 K PIC X(3) VALUE \"A\"\n{replace}.\n{VALU}"));
    told_as_run("STR-348 inside", &inside, &FREE, &[not_read(replace.trim_end(), 6), may("6:1", "REPLACE ==VALU== BY ==VALUE=="), may("8:20", "\"A\""), no_length("5:1", "K"), no_length("8:1", "N")]);
}

/// STR-351 to 356, 369: comment text with the words REPLACE and COPY changes nothing (HRLHLHPDFX01), nor do statements which IGNOREEXEC makes comments (GUID-BD48A3B0);
/// a `-INC` or `++INCLUDE` before the entry or in it which was not applied leaves it uncertain (HRCDRHCDIR8W, HRCDRHCDIR93).
#[test]
fn what_was_not_done_and_what_is_comment_text_hrcdrhcdir8w_hrcdrhcdir93() {
    let head = |set: &str, name: &str| format!("{set}IDENTIFICATION DIVISION.\nPROGRAM-ID. P.{name}\n");
    let data = "DATA DIVISION.\nWORKING-STORAGE SECTION.\n";
    let second = format!("END PROGRAM P.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. Q.\n{data}{VALU}{END}END PROGRAM Q.\n");
    let exec = "EXEC SQL SELECT REPLACE(A) INTO :M FROM T END-EXEC.\nEXEC CICS COPY REPLACE END-EXEC.\n";
    let k: &[(&str, &str)] = &[("K.cpy", "       01 K PIC X.\n")];
    let with = |set: &str, include: &str| format!("{}{data}{include}\n{VALU}{END}", head(set, ""));
    let behind = |set: &str, include: &str| format!("{}{data}{VALU}{include}\n{END}", head(set, ""));
    // The entry goes on behind the include: its text could be VALUE.
    let inside = |set: &str, include: &str| format!("{}{data}01 N PIC X(4) VALU\n{include}\n              \"A\".\n{END}", head(set, ""));
    let (librarian, panvalet) = ("      $SET LIBRARIAN\n", "      $SET PANVALET\n");
    let (without, with_it): (&[bool], &[bool]) = (&[false], &[true]);
    for (row, text, files, preprocess, is_certain) in [
        ("STR-351 remarks", format!("{}REMARKS. TO REPLACE THE OLD PROGRAM.\nAUTHOR. COPY OF X.\n{data}{VALU}{END}", head("", "")), &[][..], &[false, true][..], true),
        ("STR-351 name", format!("{}{data}{VALU}{END}", head("", " REPLACE THE OLD.")), &[], &[false, true], true),
        ("STR-351 note", format!("{}PROCEDURE DIVISION.\nNOTE REPLACE THE OLD.\nGOBACK.\n{second}", head("", "")), &[], &[false, true], true),
        ("STR-352", format!("{}{data}01 M PIC X.\nPROCEDURE DIVISION.\n{exec}GOBACK.\n{second}", head("      $SET IGNOREEXEC\n", "")), &[], &[false, true], true),
        ("STR-353 not read", with(librarian, "-INC K"), k, without, false),
        ("STR-353 not found", with(librarian, "-INC K"), &[], with_it, false),
        ("STR-353 no directive", with("", "-INC K"), k, without, false),
        ("STR-354 line", with(panvalet, "++INCLUDE K"), k, without, false),
        ("STR-354 comment", with(panvalet, "      *++INCLUDE K"), k, without, false),
        ("STR-354 comment not found", with(panvalet, "      *++INCLUDE K"), &[], with_it, false),
        ("STR-355 -INC", with(librarian, "-INC K"), k, with_it, true),
        ("STR-355 ++INCLUDE", with(panvalet, "++INCLUDE K"), k, with_it, true),
        ("STR-355 level 1", with("      $SET LIBRARIAN\"1\"\n", "-INC K"), k, with_it, true),
        ("STR-355 level 1 not read", with("      $SET LIBRARIAN\"1\"\n", "-INC K"), k, without, false),
        ("STR-369 -INC", inside(librarian, "-INC K"), k, without, false),
        ("STR-369 ++INCLUDE", inside(panvalet, "++INCLUDE K"), k, without, false),
        ("STR-356 -INC", behind(librarian, "-INC K"), k, without, true),
        ("STR-356 ++INCLUDE", behind(panvalet, "++INCLUDE K"), k, without, true),
    ] {
        let text = fixed(&text);
        let line = 1 + text.lines().position(|l| l.contains("VALU")).unwrap();
        for preprocess in preprocess {
            let files: Vec<(&str, &str)> = [("t.cbl", &*text)].into_iter().chain(files.iter().copied()).collect();
            let f = Folder::new("not-applied", &files);
            let options = [&["--format", "fixed", "--dialect", "MF"][..], if *preprocess { &["--preprocess"] } else { &[] }].concat();
            let done = f.command(&[&["check"], &options[..], &["t.cbl"]].concat());
            let place = if row.starts_with("STR-369") { format!("t.cbl:{}:15", line + 2) } else { format!("t.cbl:{line}:27") };
            // The preprocessing tells that it could not parse such a REPLACE, and that COPY in a block without a period is none.
            let is_certain = is_certain && !(matches!(row, "STR-351 name" | "STR-351 note" | "STR-352") && *preprocess);
            let told = if is_certain { problem(&place, "\"A\"") } else { uncertain(&place, "\"A\"") };
            let skipped: Vec<&str> = done.out.lines().filter(|l| l.contains(": not understood: ")).collect();
            assert_eq!((skipped, done.status), (vec![&*told], Some(i32::from(is_certain))), "{row} {preprocess}: {done:?}");
            assert!(done.out.contains(&no_length(&format!("{line}:8"), "N")), "{row} {preprocess}: {done:?}");
            assert_eq!(done.out.contains("as its file was not included"), !is_certain && !row.starts_with("STR-351") && row != "STR-352" || row.starts_with("STR-356"), "{row} {preprocess}: {done:?}");
            refused_by_run(&f, &options, &[told], row);
        }
    }
}

/// STR-339, 341: with --for the error is one with that of the commands, and what follows from it is withheld; an uncertain text stands beside the error of
/// the command.
#[test]
fn check_for_with_a_mistake_in_a_data_entry() {
    let used = format!("{HEAD}01 N\nCOPY PART.\nPROCEDURE DIVISION.\nMOVE \"ab\" TO N\nDISPLAY N\nGOBACK.\n");
    for (row, text, options, withheld, place) in [("STR-339 used", used, &PREPROCESSED[..], 3, ("PART.cpy", 1, 16)), ("STR-339 not used", entries(VALU), &FREE, 1, ("t.cbl", 5, 20))] {
        let f = Folder::new("for-entry", &[("t.cbl", &text), ("PART.cpy", PARTS_WITH_MISTAKES[0].0)]);
        let json = document(&f, &[&["check", "--json", "--for", "run,compile,java"], options, &["t.cbl"]].concat());
        let all = json["diagnostics"].as_array().unwrap();
        let [error, length] = &all[..] else { panic!("{row}: {json}") };
        assert_eq!((&error["severity"], &error["id"], &error["refused_by"]), (&json!("error"), &json!("check.syntax.not-understood"), &json!(["run", "compile", "java"])), "{row}: {json}");
        assert_eq!((&error["position"]["file"], &error["position"]["line"], &error["position"]["column"]), (&json!(place.0), &json!(place.1), &json!(place.2)), "{row}: {json}");
        assert_eq!((&length["severity"], &length["id"]), (&json!("warning"), &json!("check.layout.length")), "{row}: {json}");
        for way in ["run", "compile", "java"] {
            assert_eq!((&json["for"][way]["refused"], &json["for"][way]["withheld"]), (&json!(1), &json!(withheld)), "{row} {way}: {json}");
        }
        assert_eq!(json["exit"], 1, "{row}: {json}");
    }
    let f = Folder::new("for-uncertain", &[("t.cbl", &entries("01 X PIC X.\n88 T1 COPY NOTHERE."))]);
    let json = document(&f, &[&["check", "--json", "--for", "run"], &FREE[..], &["t.cbl"]].concat());
    let told: Vec<_> = json["diagnostics"].as_array().unwrap().iter().filter(|d| d["text"].as_str().unwrap().starts_with("not understood: T1 COPY NOTHERE")).map(|d| (d["severity"].as_str().unwrap(), d["refused_by"].is_null())).collect();
    assert_eq!((told, &json["exit"]), (vec![("warning", true), ("error", false)], &json!(1)), "STR-341: {json}");
}

/// STR-350: run, compile, java and test tell the mistake once, and nothing runs or is written; the graph says that the layout is not known; unknown names the
/// text, format leaves the file, and detect works.
#[test]
fn the_other_commands_with_a_mistake_in_a_data_entry() {
    let program = format!("{HEAD}01 N\nCOPY PART.\nPROCEDURE DIVISION.\nDISPLAY \"shown\"\nMOVE \"ab\" TO N\nGOBACK.\n");
    let f = Folder::new("ways-entry", &[("src/t.cbl", &program), ("copy/PART.cpy", PARTS_WITH_MISTAKES[0].0), ("cobaltite.toml", &project("MF"))]);
    let told = "PART.cpy:1:16: not understood: \"A\"";
    for (way, made) in ways() {
        let done = f.command(&[&way[..], &["--project", ".", "src/t.cbl"]].concat());
        assert!(done.status == Some(1) && done.out.is_empty() && done.err.matches("not understood: ").count() == 1 && done.err.contains(told), "{way:?}: {done:?}");
        assert!(!f.0.join(made).exists() || std::fs::read_dir(f.0.join(made)).is_ok_and(|mut d| d.next().is_none()), "{way:?}: something was written");
    }
    let g = Folder::new("ways-test", &[("t.cbl", &program), ("PART.cpy", PARTS_WITH_MISTAKES[0].0)]);
    let done = g.command(&[&["test"], &PREPROCESSED[..], &["t.cbl"]].concat());
    let all = format!("{}{}", done.out, done.err);
    assert!(done.status.is_some_and(|s| s != 0) && all.matches(told).count() == 1 && !all.contains("shown"), "{done:?}");
    let done = g.command(&[&["unknown"], &PREPROCESSED[..], &["t.cbl"]].concat());
    assert!(done.status == Some(0) && format!("{}{}", done.out, done.err).contains("PART.cpy:1:16: dataDescriptionEntry: \"A\""), "{done:?}");
    f.write("inline.cbl", &entries(VALU));
    let done = f.command(&[&["format", "--check"], &FREE[..], &["inline.cbl"]].concat());
    assert!(done.status == Some(1) && done.err.contains("inline.cbl: not formatted"), "{done:?}");
    let done = f.command(&["detect", "--format", "free", "inline.cbl"]);
    assert_eq!(done.status, Some(0), "{done:?}");
    f.analyze("MF");
    let graph = std::fs::read_to_string(f.0.join("graph/graph.ndjson")).unwrap();
    let item = graph.lines().filter_map(|l| serde_json::from_str::<Value>(l).ok()).find(|n| n["id"] == "data:P/N").unwrap_or_else(|| panic!("{graph}"));
    assert_eq!(item["properties"]["unknown"], json!(["layout"]), "{item}");
}

/// STR-357 to 361 (HRLHLHCOMP0N, GUID-1A4F8633, GUID-FA468BC8): a condition which has no value here leaves all its branches in the text, so two beginnings of an
/// entry stand before one end: what is skipped there or behind it is uncertain, and the program is right with the value. A mistake before the
/// condition, and one behind a condition with a value, stay certain.
#[test]
fn a_condition_without_a_value_leaves_it_uncertain_hrlhlhcomp0n_guid_1a4f8633() {
    let warned = |line: usize, directive: &str| format!("t.cbl: warning: t.cbl: line {line}: {directive}: not supported: …");
    let may = |place: &str, text: &str| uncertain(&format!("t.cbl:{place}"), text);
    let is = |place: &str, text: &str| problem(&format!("t.cbl:{place}"), text);
    let heads = |open: &str, other: &str, end: &str| format!("{HEAD}{open}\n01 N PIC X(4)\n{other}\n01 N PIC X(8)\n{end}\n VALUE \"A\".\n{END}");
    let dollar = |before: &str, one: &str, two: &str, tail: &str| format!("{HEAD}{before}$IF NOSUCH = 1\n{one}\n$ELSE\n{two}\n$END\n {tail}.\n{END}");
    for (row, text, lines) in [
        ("STR-357 PIC", heads("$IF NOSUCH = 1", "$ELSE", "$END"), vec![warned(5, "$IF NOSUCH = 1"), may("8:1", "01 N PIC X(8) VALUE \"A\""), no_length("6:1", "N")]),
        ("STR-357 88", dollar("01 X PIC X.\n", "88 F", "88 G", "VALUE \"A\""), vec![warned(6, "$IF NOSUCH = 1"), may("7:4", "F 88 G VALUE \"A\"")]),
        ("STR-357 EXTERNAL", dollar("", "01 N", "01 N EXTERNAL", "PIC X(4)"), vec![warned(5, "$IF NOSUCH = 1"), may("8:1", "01 N EXTERNAL PIC X(4)"), no_length("6:1", "N")]),
    ] {
        let f = Folder::new("condition-heads", &[("t.cbl", &text)]);
        for options in [&FREE[..], &PREPROCESSED] {
            checked(&f, options, &lines, row);
            let done = f.command(&[&["run"], options, &["t.cbl"]].concat());
            assert!(done.status == Some(1) && done.out.is_empty() && done.err.contains("$IF NOSUCH = 1: not supported: NOSUCH is not defined"), "{row}: {done:?}");
            // With the value one branch is left, and the program runs.
            let given = [options, &["--directives", "CONSTANT NOSUCH(1)"]].concat();
            checked(&f, &given, &[], row);
            let done = f.command(&[&["run"], &given[..], &["t.cbl"]].concat());
            assert_eq!((done.status, &*done.out), (Some(0), ""), "{row}: {done:?}");
        }
    }
    // The others calculate, which is not done here.
    for (dialect, condition) in [("MF", "NOSUCH = 1"), ("GC", "1 + 1 = 2"), ("IBM", "1 + 1 = 2")] {
        let options = ["--format", "free", "--dialect", dialect];
        let f = Folder::new("condition-iso", &[("t.cbl", &heads(&format!(">>IF {condition}"), ">>ELSE", ">>END-IF"))]);
        checked(&f, &options, &[warned(5, &format!(">>IF {condition}")), may("8:1", "01 N PIC X(8) VALUE \"A\""), no_length("6:1", "N")], &format!("STR-358 >>IF {dialect}"));
        f.write("t.cbl", &heads(&format!(">>EVALUATE TRUE\n>>WHEN {condition}"), ">>WHEN OTHER", ">>END-EVALUATE"));
        checked(&f, &options, &[warned(6, &format!(">>WHEN {condition}")), may("9:1", "01 N PIC X(8) VALUE \"A\""), no_length("7:1", "N")], &format!("STR-358 >>EVALUATE {dialect}"));
    }
    // The platform is not known, so neither is what the compiler defines itself (the note of an opened block, and of a branch).
    // The text is read as on UNIX, where the entry is whole, so the refusal for the platform is all which is told.
    for (open, other, end, place) in [
        ("$IF __unix DEFINED", "$ELSE", "$END", "5:2"),
        ("$SET CONSTANT A(1)\n$IF A = 2\n01 N PIC X\n$ELIF __unix DEFINED", "$ELSE", "$END", "8:2"),
        (">>IF __unix DEFINED", ">>ELSE", ">>END-IF", "5:1"),
    ] {
        let f = Folder::new("condition-platform", &[("t.cbl", &heads(open, other, end))]);
        let done = f.free(&["check"], "MF", &["t.cbl"]);
        let told: Vec<&str> = done.out.lines().filter(|l| l.contains(": uncertain: ") || l.contains(": problem: ")).collect();
        let is_platform = |l: &str| l.starts_with(&format!("t.cbl:{place}: uncertain: not supported: ")) && l.contains("by the platform which compiles") && l.ends_with("; read as on UNIX: the branch for Windows was not checked");
        assert!(done.status == Some(0) && matches!(told[..], [one] if is_platform(one)), "STR-358 {open}: {done:?}");
        let done = f.free(&["check", "--define", "__unix"], "MF", &["t.cbl"]);
        assert_eq!((done.status, &*done.out), (Some(0), ""), "STR-358 {open}: {done:?}");
    }
    let block = |open: &str| format!("{open}\n01 M PIC X.\n$END\n");
    for (row, text, lines) in [
        ("STR-359 before", format!("{VALU}{}", block("$IF NOSUCH = 1")), vec![warned(6, "$IF NOSUCH = 1"), is("5:20", "\"A\""), no_length("5:1", "N")]),
        ("STR-359 behind", format!("{}{VALU}", block("$IF NOSUCH = 1")), vec![warned(5, "$IF NOSUCH = 1"), may("8:20", "\"A\""), no_length("8:1", "N")]),
        ("STR-359 known", format!("$SET CONSTANT A(1)\n{}{VALU}", block("$IF A = 1")), vec![is("9:20", "\"A\""), no_length("9:1", "N")]),
        ("STR-360 no end", format!("$SET CONSTANT A(1)\n$IF A = 1\n{VALU}"), vec![warned(6, "$IF A = 1"), may("7:20", "\"A\""), no_length("7:1", "N")]),
        ("STR-360 >>ELSE alone", format!(">>ELSE\n{VALU}"), vec![warned(5, ">>ELSE"), may("6:20", "\"A\""), no_length("6:1", "N")]),
        ("STR-360 second $ELSE", format!("$SET CONSTANT A(1)\n$IF A = 1\n01 M PIC X.\n$ELSE\n01 M PIC 9.\n$ELSE\n01 M PIC XX.\n$END\n{VALU}"), vec![warned(10, "$ELSE"), may("13:20", "\"A\""), no_length("13:1", "N")]),
        ("STR-360 $DISPLAY", format!("$DISPLAY HELLO\n{VALU}"), vec!["t.cbl: warning: t.cbl: line 5: $DISPLAY: HELLO".into(), may("6:20", "\"A\""), no_length("6:1", "N")]),
        ("STR-360 $ELSE alone", format!("$ELSE\n{VALU}"), vec!["t.cbl: warning: t.cbl: line 5: $ELSE: COBCH0650 No matching $IF - ignored".into(), may("6:20", "\"A\""), no_length("6:1", "N")]),
        ("STR-361 $END indented", "01 N PIC X(4)\n  $END\n VALUE \"A\".\n".to_string(), vec!["t.cbl: warning: t.cbl: line 6: not supported: a line of $END indented in free format…".into(), may("6:3", "$END VALUE \"A\""), no_length("5:1", "N")]),
    ] {
        let f = Folder::new("condition-places", &[("t.cbl", &format!("{HEAD}{text}{END}"))]);
        checked(&f, &FREE, &lines, row);
    }
    // What is reported for a line behind the entry leaves the mistake certain: a block in a copybook, which Pro*COBOL does not read, COPY in a
    // block for Db2, and an END-EXEC past column 72.
    let with = |statement: &str| format!("{}{statement}           GOBACK.\n", fixed(&format!("{HEAD}{VALU}PROCEDURE DIVISION.\n")));
    let cut = format!("           EXEC SQL COMMIT{}END-EXEC.\n           END-EXEC.\n", " ".repeat(41));
    assert_eq!(cut.find("END-EXEC"), Some(67));
    for (row, statement, options, told) in [
        ("STR-359 copybook", "           COPY SQ.\n", &["--sql", "oracle", "--preprocess"][..], "line 1"),
        ("STR-359 Db2", "           EXEC SQL SELECT A INTO :N FROM\n           COPY TAB.\n           END-EXEC.\n", &["--sql", "db2"], "COPY TAB. in the block of EXEC SQL"),
        ("STR-359 cut", &*cut, &["--sql", "oracle"], "END-EXEC goes on past column 72"),
    ] {
        let f = Folder::new("reported-behind", &[("t.cbl", &with(statement)), ("SQ.cpy", "           EXEC SQL COMMIT END-EXEC.\n")]);
        let done = f.command(&[&["check", "--format", "fixed", "--dialect", "MF"], options, &["t.cbl"]].concat());
        assert!(done.status == Some(1) && done.out.contains(&is("5:27", "\"A\"")) && done.err.contains(told), "{row}: {done:?}");
    }
    // EXEC ORACLE: a symbol which Pro*COBOL may define itself, one taken as not defined, and no Pro*COBOL.
    for (symbol, more, told) in [("UNIX", &["--sql", "oracle"][..], "it is not known whether Pro*COBOL defines UNIX"), ("FOO", &["--sql", "oracle"], "take FOO as not defined"), ("FOO", &[], "which is of Pro*COBOL")] {
        let text = fixed(&format!("{HEAD}EXEC ORACLE IFDEF {symbol} END-EXEC.\n01 M PIC X.\nEXEC ORACLE ENDIF END-EXEC.\n{VALU}{END}"));
        let f = Folder::new("condition-oracle", &[("t.cbl", &text)]);
        let done = f.command(&[&["check", "--format", "fixed", "--dialect", "MF"], more, &["t.cbl"]].concat());
        assert!(done.status == Some(0) && done.out.contains(&may("8:27", "\"A\"")) && done.out.contains(told), "STR-360 {symbol} {more:?}: {done:?}");
    }
}

/// STR-362, 363 (HRCDRHCDIR56, HRCDRHCDIR63, HRLHLHCOMP0N, HHBUCHCOMP09; SC27-8714-03): behind a directive or option which is refused, whatever it is, the skipped text is
/// uncertain, and before it an error: it can tell how the source is read, or give a condition its value.
#[test]
fn a_refused_directive_leaves_it_uncertain_hrcdrhcdir56_hrcdrhcdir63() {
    let tells = |row: &str, text: &str, options: &[&str], place: &str, is_certain: bool, refused: &str| {
        let f = Folder::new("refused-directive", &[("t.cbl", text)]);
        for command in ["check", "lint"] {
            let done = f.command(&[&[command], options, &["t.cbl"]].concat());
            let line = if is_certain { problem(place, "\"A\"") } else { uncertain(place, "\"A\"") };
            assert!(done.status == Some(i32::from(is_certain)) && done.out.contains(&line) && done.out.contains(refused), "{row} {command}: {done:?}");
        }
    };
    let program = |directive: &str| fixed(&format!("{directive}\n{HEAD}{VALU}{END}"));
    let mf = ["--format", "fixed", "--dialect", "MF"];
    let ibm = ["--format", "fixed", "--dialect", "IBM"];
    for directive in [
        "PREPROCESS(XX)", "P(XX)", "SOURCEFORMAT\"TERMINAL\"", "SOURCE-ENCODING\"UTF16\"", "DIALECT\"XX\"", "ISO2002", "LIBRARIAN\"9\"", "PANVALET\"9\"", "COPYPATH\"x\"",
        "FOLD-COPY-NAME\"X\"", "CURRENCY-SIGN\"65\"", "USE\"no.dir\"", "DIRECTIVES\"no.dir\"", "DIR\"no.dir\"", "A=B", "NOTRUNC.", "HOSTRW", "XX",
    ] {
        tells(&format!("STR-362 {directive}"), &program(&format!("      $SET {directive}")), &mf, "t.cbl:6:27", false, "uncertain: ");
    }
    for directive in ["WORD(XX)", "WD(XX)", "EXIT(INEXIT(A))", "EX(INEXIT(A))", "SRCFORMAT(EXTEND)", "CURRENCY(X)", "CURR(X)", "MDECK"] {
        tells(&format!("STR-363 {directive}"), &program(&format!("CBL {directive}")), &ibm, "t.cbl:6:27", false, &format!("not supported: the option {directive}"));
    }
    for (options, dialect) in [(&mf, "MF"), (&ibm, "IBM")] {
        for (line, name) in [("BASIS X", "BASIS"), ("INSERT 000100", "INSERT"), ("DELETE 000100", "DELETE")] {
            tells(&format!("STR-363 {name} {dialect}"), &program(line), options, "t.cbl:6:27", false, &format!("not supported: the directive {name}"));
        }
    }
    let before = fixed(&format!("{HEAD}{VALU}      $SET PREPROCESS(XX)\n{END}"));
    tells("STR-362 before", &before, &mf, "t.cbl:5:27", true, "not supported: the option PREPROCESS(XX)");
    for directive in ["PREPROCESS(XX)", "HOSTRW"] {
        tells(&format!("STR-362 outside {directive}"), &entries(VALU), &[&FREE[..], &["--directives", directive]].concat(), "t.cbl:5:20", false, &format!("not supported: the option {directive}"));
    }
    // cobol.dir: a directive which the release does not have is passed over where its page has the compiler go on without it (HHBUCHCOMP09; cycobc of
    // Server Express 4.0 SP2), so the text is read the same. One which is refused leaves the mistake uncertain, also beside such a one.
    let passed = "the directive EBC-COL-SEQ of cobol.dir is passed over";
    for (release, directives, is_certain, told) in [
        ("MF:VC-2.1", "EBC-COL-SEQ", true, passed),
        ("MF:VC-2.3", "EBC-COL-SEQ", true, passed),
        ("MF:SX-4.0-SP2", "EBC-COL-SEQ", true, passed),
        ("MF", "EBC-COL-SEQ", false, "not supported: the option EBC-COL-SEQ"),
        ("MF:VC-2.3", "SOURCEFORMAT\"TERMINAL\"", false, "not supported: the option SOURCEFORMAT"),
        ("MF:VC-2.3", "PREPROCESS(XX)", false, "not supported: the option PREPROCESS(XX)"),
        ("MF:VC-2.3", "CONSTANT K 1", false, "not supported: CONSTANT K"),
        ("MF:VC-2.3", "EBC-COL-SEQ\nPREPROCESS(XX)", false, passed),
    ] {
        let f = Folder::new("directive-of-cobol-dir", &[("t.cbl", &entries(VALU)), ("cobol.dir", &format!("{directives}\n"))]);
        for command in ["check", "lint"] {
            let done = f.command(&[command, "--format", "free", "--dialect", release, "t.cbl"]);
            let line = if is_certain { problem("t.cbl:5:20", "\"A\"") } else { uncertain("t.cbl:5:20", "\"A\"") };
            // The directive passed over is a warning of lint, with which it ends with 1.
            let status = i32::from(is_certain || command == "lint" && directives.starts_with("EBC-COL-SEQ") && told == passed);
            assert!(done.status == Some(status) && done.out.contains(&line) && done.out.contains(told), "STR-362 {release} {directives} {command}: {done:?}");
        }
    }
    // COBSQL is chosen by the first line of the source: later it is refused, else the mistake is certain.
    let cobsql = program("      $SET PREPROCESS(cobsql) ENDP");
    tells("STR-362 COBSQL late", &fixed(&format!("{HEAD}      $SET PREPROCESS(cobsql) ENDP\n{VALU}{END}")), &mf, "t.cbl:6:27", false, "not supported: the option PREPROCESS(cobsql), which is only allowed before the program");
    let behind_if = fixed(&format!("      $SET CONSTANT A(1)\n      $IF A = 1\n      $SET PREPROCESS(cobsql) ENDP\n      $END\n{HEAD}{VALU}{END}"));
    tells("STR-362 COBSQL behind $IF", &behind_if, &mf, "t.cbl:9:27", false, "not supported: PREPROCESS(cobsql) in a copybook, after $IF");
    tells("STR-362 COBSQL", &cobsql, &mf, "t.cbl:6:27", true, "");
    // A CR which ends no line: an editor shows its text on a line of its own. In Micro Focus check refuses such a source and tells nothing else.
    let gc = ["--format", "fixed", "--dialect", "GC"];
    let lone = "01 M PIC X(4).\r *> B\n";
    tells("STR-362 CR before", &fixed(&format!("{HEAD}{VALU}{lone}{END}")), &gc, "t.cbl:5:27", true, "");
    tells("STR-362 CR", &fixed(&format!("{HEAD}{lone}{VALU}{END}")), &gc, "t.cbl:6:27", false, "");
    // One which would give the condition its value: the entry is in the branch which is taken without it. One which is taken leaves no doubt.
    let branch = |directive: &str| fixed(&format!("{directive}\n{HEAD}      $IF K DEFINED\n01 M PIC X.\n      $ELSE\n{VALU}      $END\n{END}"));
    for directive in ["CONSTANT K 1", "CONSTANT 'K' \"1\"", "DEFINE K"] {
        tells(&format!("STR-362 {directive}"), &branch(&format!("      $SET {directive}")), &mf, "t.cbl:9:27", false, "t.cbl:1:8: uncertain: ");
    }
    tells("STR-362 taken", &branch("      $SET CONSTANT J(1)"), &mf, "t.cbl:9:27", true, "");
    let process = fixed(&format!("CBL DEFINE(K)\n{HEAD}>>DEFINE K AS PARAMETER\n>>IF K DEFINED\n01 M PIC X.\n>>ELSE\n{VALU}>>END-IF\n{END}"));
    tells("STR-362 CBL", &process, &["--format", "fixed", "--dialect", "GC", "--rules", "IBM"], "t.cbl:10:27", false, "t.cbl:1:8: uncertain: ");
}

/// STR-364 to 368 (HRLHLHDEBU06): text which check does not read as the compiler does. Debugging lines behind WITH DEBUGGING MODE are text for both, and
/// leave nothing open. Bytes which are no character leave their entry open. A character across the end of an area, a NUL character, x"1A", columns in
/// UTF-16 and a COPY which OLDCOPY refuses are reported, and leave all behind them open.
#[test]
fn text_which_is_not_read_as_the_compiler_does_leaves_it_uncertain() {
    let source = |mode: &str, entries: &str| HEAD.replace("DATA DIVISION.\n", &format!("ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSOURCE-COMPUTER. X{mode}.\nDATA DIVISION.\n")) + entries + END;
    let on = " WITH DEBUGGING MODE";
    let lines = "01 N\n      D    PIC\n             X(4)\n             VALUE \"ABCD\".\n";
    for dialect in ["MF", "IBM", "GC"] {
        for (mode, options) in [(on, ["--format", "fixed", "--dialect", dialect]), ("", ["--format", "fixed", "--dialect", dialect])] {
            let row = format!("STR-364 {dialect}{mode}");
            let f = Folder::new("debugging", &[("t.cbl", &fixed(&source(mode, lines)))]);
            if mode.is_empty() {
                let told = [problem("t.cbl:10:15", "(4) VALUE \"ABCD\""), no_length("8:8", "N")];
                checked(&f, &options, &told, &row);
                refused_by_run(&f, &options, &told, &row);
            } else {
                checked(&f, &options, &[], &row);
                assert_eq!(f.command(&[&["run"], &options[..], &["t.cbl"]].concat()).status, Some(0), "{row}");
            }
        }
    }
    let f = Folder::new("debugging-free", &[("t.cbl", &source(on, "01 N\n>>D  PIC\n  X(4)\n VALUE \"ABCD\".\n"))]);
    checked(&f, &["--format", "free", "--dialect", "GC"], &[], "STR-364 >>D");
    // Before the line, behind it and in a later program the mistake is certain, as run tells it, and a comment line in an entry is no debugging
    // line. A COPY, REPLACE or INCLUDE on the line which is not done can change all behind it.
    let mf = ["--format", "fixed", "--dialect", "MF"];
    f.write("t.cbl", &fixed(&source(on, "01 N PIC X(4)\n      * A COMMENT\n              VALU \"A\".\n      D01 M PIC X.\n01 O PIC X VALU \"B\".\n")));
    let both = [problem("t.cbl:10:20", "\"A\""), problem("t.cbl:12:24", "\"B\""), no_length("8:8", "N"), no_length("12:8", "O")];
    checked(&f, &mf, &both, "STR-364 a whole entry");
    refused_by_run(&f, &mf, &both, "STR-364 a whole entry");
    f.write("t.cbl", &fixed(&format!("{}END PROGRAM P.\n{}END PROGRAM Q.\n", source(on, "01 M PIC X.\n").replace("GOBACK.", "      D    DISPLAY \"D\".\nGOBACK."), entries(VALU).replace("PROGRAM-ID. P.", "PROGRAM-ID. Q."))));
    let later = [problem("t.cbl:17:27", "\"A\""), no_length("17:8", "N")];
    checked(&f, &mf, &later, "STR-364 a later program");
    refused_by_run(&f, &mf, &later, "STR-364 a later program");
    for (statement, start) in [("COPY K.", "COPY K"), ("REPLACE ==VALU== BY ==VALUE==.", "REPLACE ==VALU=="), ("EXEC SQL INCLUDE K END-EXEC.", "EXEC SQL INCLUDE K")] {
        f.write("t.cbl", &fixed(&source(on, &format!("      D    {statement}\n{VALU}"))));
        let not_read = format!("t.cbl: preprocessing: {start}…");
        checked(&f, &mf, &[not_read, uncertain("t.cbl:9:27", "\"A\""), no_length("9:8", "N")], &format!("STR-364 {statement}"));
    }

    let bytes = |parts: &[&[u8]], options: &[&str], lines: &[String], row: &str| {
        let f = Folder::new("not-read", &[]);
        std::fs::write(f.0.join("t.cbl"), parts.concat()).unwrap();
        checked(&f, options, lines, row);
        let done = f.command(&[&["run"], options, &["t.cbl"]].concat());
        assert!(done.status == Some(1) && done.out.is_empty(), "{row}: {done:?}");
    };
    let other = VALU.replace('N', "M");
    let warned = |text: &str| format!("t.cbl: warning: {text}…");
    let lines = [warned("5:5: bytes X'FF' are no character of UTF-8"), uncertain("t.cbl:5:5", "\u{FFFD} PIC X(4) VALUE \"A\""), problem("t.cbl:6:20", "\"A\""), no_length("5:1", "N"), no_length("6:1", "M")];
    bytes(&[HEAD.as_bytes(), b"01 N\xFF PIC X(4) VALUE \"A\".\n", other.as_bytes(), END.as_bytes()], &FREE, &lines, "STR-365");
    let is_1a = [warned("t.cbl: line 6: not supported: a character x\"1A\""), problem("t.cbl:5:20", "\"A\""), uncertain("t.cbl:6:15", "\u{1A} VALUE \"A\""), no_length("5:1", "M"), no_length("6:1", "N")];
    bytes(&[HEAD.as_bytes(), other.as_bytes(), b"01 N PIC X(4) \x1A VALUE \"A\".\n", END.as_bytes()], &FREE, &is_1a, "STR-366");
    let nul = [warned("t.cbl: line 6: not supported: a NUL character before a character which can be printed"), uncertain("t.cbl:6:28", "\"A\""), uncertain("t.cbl:7:27", "\"A\""), no_length("6:8", "N"), no_length("7:8", "M")];
    let with_nul = VALU.replace("VALU", "\0VALU");
    bytes(&[b"      $SET NULL-ESCAPE\n", fixed(HEAD).as_bytes(), fixed(&format!("{with_nul}{other}{END}")).as_bytes()], &["--format", "fixed", "--dialect", "MF"], &nul, "STR-365 NUL");
    // A character of three bytes in columns 72 to 74.
    let across = format!("{}       01 N PIC X(4) {}VALU\u{3042}\"A\".\n{}", fixed(HEAD), " ".repeat(46), fixed(&format!("{other}{}{END}", VALU.replace('N', "O"))));
    let area = [warned("t.cbl: line 5: not supported: U+3042 in columns 72 to 74"), uncertain("t.cbl:6:8", "01 M PIC X(4) VALU \"A\""), uncertain("t.cbl:7:27", "\"A\""), no_length("5:8", "N"), no_length("7:8", "O")];
    bytes(&[across.as_bytes()], &["--format", "fixed", "--dialect", "MF"], &area, "STR-367");
    let wide: Vec<u8> = std::iter::once(0xFEFF).chain(fixed(&entries(VALU)).encode_utf16()).flat_map(u16::to_le_bytes).collect();
    let utf16 = [warned("t.cbl: line 1: not supported: the format FIXED in a source in UTF-16"), uncertain("t.cbl:5:27", "\"A\""), no_length("5:8", "N")];
    bytes(&[&wide], &["--format", "fixed", "--dialect", "MF", "--encoding", "UTF-16"], &utf16, "STR-367 UTF-16");

    // Pro*COBOL reads columns 73 to 80 otherwise than these formats (GUID-B054DAC4), which only run tells.
    let numbered = format!("{}{:<72}00000100\n{}", fixed(HEAD), "       01 N PIC X(4)", fixed(&format!("    VALUE \"A\".\n{END}")));
    let f = Folder::new("pro-cobol-columns", &[("t.cbl", &numbered)]);
    for (format, is_uncertain) in [("variable", true), ("free", true), ("fixed", false)] {
        let options = ["--format", format, "--dialect", "MF", "--sql", "oracle"];
        for command in ["check", "lint"] {
            let done = f.command(&[&[command], &options[..], &["t.cbl"]].concat());
            assert!(done.status == Some(0) && done.out.contains("t.cbl:5:73: uncertain: not understood: 00000100") == is_uncertain && !done.out.contains("problem"), "STR-367 {format} {command}: {done:?}");
        }
        let done = f.command(&[&["run"], &options[..], &["t.cbl"]].concat());
        assert_eq!(done.status, Some(i32::from(is_uncertain)), "STR-367 {format}: {done:?}");
    }

    let old = fixed(&format!("      $SET OLDCOPY\n{HEAD}{VALU}01 Z PIC X(4).\n01 M REDEFINES Z\nCOPY K.\n{}{END}", VALU.replace('N', "O")));
    let f = Folder::new("oldcopy", &[("t.cbl", &old), ("K.cpy", "       PIC X(4).\n")]);
    let refused = [warned("not supported: COPY K with OLDCOPY, at t.cbl:9:8"), problem("t.cbl:6:27", "\"A\""), uncertain("t.cbl:10:27", "\"A\""), no_length("6:8", "N"), no_length("10:8", "O")];
    checked(&f, &["--format", "fixed", "--dialect", "MF", "--preprocess"], &refused, "STR-368");
}
