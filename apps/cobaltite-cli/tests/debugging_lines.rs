//! Debugging lines, the rows of `design/cases/debugging-lines.tsv` (design/debugging-lines.md): the same lines are text of the program for
//! `run`, compiled programs, Java, `check`, lint and the graph (HRLHLHPDF203, HRLHLHDEBU01S002, HRLHLHDEBU01S004 and HRLHLHPDF102 of
//! Enterprise Developer 2.1; HRLHLHCOMP02 and HRLHLHCOMP03; umx1742953017636 of Visual COBOL 12.0; X3.23-1985, VI-10 and VI-141).
//!
//! The programs are in `debugging_lines_cases.txt`, whose first lines tell its format. What has no program there is a function of its own.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use serde_json::Value;

mod native;
mod parallel;
mod selection;

#[derive(Clone, Copy, PartialEq)]
enum Does {
    Runs,
    Stops,
    /// A copybook, or a dialect which is not executed.
    Nothing,
}

struct Case {
    id: String,
    dialects: Vec<String>,
    options: Vec<String>,
    does: Does,
    /// The first is the program.
    files: Vec<(String, String)>,
    out: String,
    /// What refuses it. A program which should run and has this is not done yet.
    told: Vec<String>,
    /// For a way which refuses it, not yet done, with the words of `--- not yet`.
    not_yet: Vec<(Option<String>, String)>,
    check: Vec<String>,
    /// The lines of the statements in the graph, those of a copybook with its name in front.
    statements: Option<BTreeSet<String>>,
}

fn cases() -> Vec<Case> {
    let text = include_str!("debugging_lines_cases.txt").replace("\r\n", "\n");
    text.split("\n=== ").skip(1).map(|c| case(c)).collect()
}

fn case(text: &str) -> Case {
    let mut parts = text.split("\n--- ");
    let id = parts.next().unwrap().split_whitespace().next().unwrap().to_string();
    let mut c = Case { id, dialects: Vec::new(), options: Vec::new(), does: Does::Nothing, files: Vec::new(), out: String::new(), told: Vec::new(), not_yet: Vec::new(), check: Vec::new(), statements: None };
    for part in parts {
        let (head, body) = part.split_once('\n').unwrap_or((part, ""));
        let body = body.trim_end_matches('\n');
        let lines = || body.lines().map(String::from).collect::<Vec<_>>();
        let (kind, rest) = head.split_once(' ').unwrap_or((head, ""));
        match kind {
            "dialects" => c.dialects = rest.split(' ').map(String::from).collect(),
            "options" => c.options = rest.split(' ').map(String::from).collect(),
            "status" | "stops" => {
                c.does = if kind == "stops" { Does::Stops } else { Does::Runs };
                c.files.insert(0, ("a.cbl".into(), format!("{body}\n")));
            }
            // Not yet done in a way (or in all), with the words of its refusal.
            "not" if rest.starts_with("yet ") => {
                let line = &rest[4..];
                let (way, words) = match line.strip_prefix('(').and_then(|l| l.split_once(") ")) {
                    Some((way, words)) => (Some(way.to_string()), words.to_string()),
                    None => (None, line.to_string()),
                };
                assert!(!words.is_empty(), "{}: not yet says nothing", c.id);
                c.not_yet.push((way, words));
            }
            // The program for a dialect which is not executed is behind this.
            "not" if !body.is_empty() => c.files.insert(0, ("a.cbl".into(), format!("{body}\n"))),
            "not" => {}
            "file" => c.files.push((rest.into(), format!("{body}\n"))),
            "out" => c.out = body.into(),
            "told" => c.told = lines(),
            "check" => c.check = lines(),
            "statements" => c.statements = Some(rest.replace(" of the copybook", "c").split(' ').map(String::from).collect()),
            other => panic!("{}: {other}", c.id),
        }
    }
    c
}

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("debugging-lines-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        Folder(folder)
    }

    fn with(name: &str, files: &[(&str, &str)]) -> Folder {
        let folder = Folder::new(name);
        files.iter().for_each(|(name, text)| fs::write(folder.0.join(name), text).unwrap());
        folder
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
}

type Ended = (Option<i32>, String, String);

fn ended(o: Output) -> Ended {
    let text = |b: Vec<u8>| String::from_utf8(b).unwrap().replace("\r\n", "\n");
    (o.status.code(), text(o.stdout), text(o.stderr))
}

/// `cobaltite` in this folder, whose name is left out in what it tells.
fn cobaltite(folder: &Path, arguments: &[&str]) -> Ended {
    let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
    c.env_remove("ORACLE_HOME").env_remove("COBCPY").current_dir(folder).stdin(Stdio::null());
    let (code, out, told) = ended(c.args(arguments).output().unwrap());
    let here = format!("{}{}", fs::canonicalize(folder).unwrap().display(), std::path::MAIN_SEPARATOR);
    (code, out.replace(&here, ""), told.replace(&here, ""))
}

/// What a program does compiled; `None` where programs cannot be compiled here. Whether one was made is checked where it is refused.
fn compiled(folder: &Path, options: &[&str]) -> Option<Ended> {
    compiled_with(folder, options, None)
}

/// `input`: a description of the input, for a program which has EXEC SQL.
fn compiled_with(folder: &Path, options: &[&str], input: Option<&str>) -> Option<Ended> {
    let native = native::options().map_err(|why| eprintln!("Skipped: compiled programs which run: {why}.")).ok()?;
    let clang: Vec<&str> = native.iter().map(String::as_str).collect();
    let _ = fs::remove_file(folder.join("made"));
    let made = cobaltite(folder, &[&["compile"], &clang[..], options, &["-o", "made"]].concat());
    if made.0 != Some(0) {
        assert!(!folder.join("made").exists(), "a program was made: {made:?}");
        return Some(made);
    }
    Some(ended(Command::new(folder.join("made")).envs(input.map(|i| ("COBALTITE_INPUT", folder.join(i)))).current_dir(folder).stdin(Stdio::null()).output().unwrap()))
}

fn in_java(folder: &Path, options: &[&str]) -> Ended {
    in_java_with(folder, options, None)
}

fn in_java_with(folder: &Path, options: &[&str], input: Option<&str>) -> Ended {
    let java = folder.join("java");
    // Without the classes of another program.
    let _ = fs::remove_dir_all(&java);
    fs::create_dir_all(&java).unwrap();
    let translated = cobaltite(folder, &[&["java"], options, &["-o", "java"]].concat());
    let files: Vec<PathBuf> = fs::read_dir(&java).unwrap().map(|e| e.unwrap().path()).collect();
    if translated.0 != Some(0) {
        assert!(files.is_empty(), "classes were made: {files:?}");
        return translated;
    }
    // The program is M, but where a class comes before it: that is followed by S.
    let main = if java.join("M.java").exists() { "M" } else { "S" };
    let javac = ended(Command::new("javac").args(["-J-XX:TieredStopAtLevel=1", "-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", "-d", "."]).args(&files).current_dir(&java).output().unwrap());
    if javac.0 != Some(0) {
        return javac;
    }
    ended(Command::new("java").args(["-XX:TieredStopAtLevel=1", "-XX:-UsePerfData", "-cp", ".", main]).envs(input.map(|i| ("COBALTITE_INPUT", folder.join(i)))).current_dir(&java).stdin(Stdio::null()).output().unwrap())
}

/// The messages of `check` and lint which are about something wrong, without what is told of a COPY which was not read.
fn findings(told: &str) -> Vec<&str> {
    let is_finding = |l: &&str| [": problem: ", ": uncertain: ", ": error: ", ": preprocessing: ", "is never executed"].iter().any(|k| l.contains(k));
    let is_of_copy = |l: &&str| l.contains("so what it brings in is not known here") || l.contains(": Missing copybook ");
    told.lines().filter(is_finding).filter(|l| !is_of_copy(l)).collect()
}

/// Whether a message is what a line of `check` says.
fn is_expected(message: &str, line: &str) -> bool {
    if line.starts_with('!') {
        return false;
    }
    let at = line.find([':', '~']).unwrap();
    let (place, text) = (&line[..at], &line[at + 1..]);
    let is_unsure = message.contains(": uncertain: ");
    match (place.parse::<u32>(), line[at..].starts_with('~')) {
        (Ok(n), unsure) => message.starts_with(&format!("a.cbl:{n}:")) && message.contains(text) && is_unsure == unsure,
        (Err(_), _) => message.starts_with(&format!("{place}: preprocessing: {text}")),
    }
}

/// What differs from the case in `check`, lint or the graph.
fn differs(case: &Case, way: &str, found: &[&str], all: &str) -> Option<String> {
    let wanted: Vec<&String> = case.check.iter().filter(|l| !l.starts_with('!')).collect();
    let is_told = wanted.iter().all(|w| found.iter().filter(|m| is_expected(m, w)).count() == 1);
    let is_known = found.iter().all(|m| wanted.iter().any(|w| is_expected(m, w)));
    let is_silent = case.check.iter().filter_map(|l| l.strip_prefix('!')).all(|not| !all.contains(not));
    (!(is_told && is_known && is_silent)).then(|| format!("{way}, not {:?}:\n{all}", case.check))
}

/// The lines of the statements in the graph of a project, and the messages of its manifest about preprocessing.
fn graph_of(project: &Path, graph: &str) -> Result<(BTreeSet<String>, Vec<String>), String> {
    let (_, out, told) = cobaltite(project, &["analyze", "--project", ".", "--compress", "none", "-o", graph]);
    let read = |name: &str| fs::read_to_string(project.join(graph).join(name)).map_err(|e| format!("{name}: {e}\n{out}{told}"));
    let manifest: Value = serde_json::from_str(&read("manifest.json")?).unwrap();
    let nodes: Vec<Value> = read("graph.ndjson")?.lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    let is_statement = |v: &&Value| v["type"] == "node" && v["id"].as_str().unwrap().starts_with("statement:");
    let line = |v: &Value| {
        let p = &v["properties"];
        format!("{}{}", p["line"], if p["file"].as_str().unwrap().ends_with(".cpy") { "c" } else { "" })
    };
    let units = manifest["units"].as_object().unwrap().iter();
    let warnings = units.flat_map(|(file, u)| u["warnings"].as_array().into_iter().flatten().map(move |w| (file, w)));
    let of_preprocessing = warnings.filter(|(_, w)| w["id"] == "check.preprocessing.problem").map(|(file, w)| format!("{file}: preprocessing: {}", w["text"].as_str().unwrap()));
    Ok((nodes.iter().filter(is_statement).map(line).collect(), of_preprocessing.collect()))
}

fn project_file(dialect: &str, options: &[&str], more: &str) -> String {
    let format = if options.contains(&"FREE") { "free" } else { "fixed" };
    let expand = options.contains(&"--preprocess");
    // A dialect which is not executed has no storage rules of its own: it is the syntax, read with those of Micro Focus.
    let named = match dialect {
        "ILE" | "ACU" | "TANDEM" | "ISO:2002" => format!("dialect = \"mf\"\nsyntax = \"{dialect}\""),
        _ => format!("dialect = \"{}\"", dialect.to_lowercase()),
    };
    format!("[project]\nname = \"p\"\nsources = [\".\"]\n\n[source]\nformat = \"{format}\"\n{named}\n{more}\n[copybooks]\nexpand = {expand}\n")
}

/// What is wrong with a case in a dialect, in each way.
fn faults(case: &Case, dialect: &str, work: &Path) -> Vec<String> {
    let mut wrong = Vec::new();
    fs::create_dir_all(work).unwrap();
    case.files.iter().for_each(|(name, text)| fs::write(work.join(name), text).unwrap());
    let given: Vec<&str> = case.options.iter().map(String::as_str).collect();
    let options = [&[case.files[0].0.as_str(), "--dialect", dialect], &given[..]].concat();

    if case.does != Does::Nothing {
        let runs = case.does == Does::Runs && case.told.is_empty();
        let mut differs = |way: &str, (code, out, told): Ended| {
            if let Some((_, words)) = case.not_yet.iter().find(|(w, _)| w.as_deref() == Some(way)).or_else(|| case.not_yet.iter().find(|(w, _)| w.is_none())) {
                // Not yet done in this way: a run stops (3), compiled programs and Java refuse (1), nothing is shown.
                let ends = if way == "run" { code == Some(3) } else { code == Some(1) };
                let fits = ends && out.is_empty() && told.contains(words.as_str());
                wrong.extend((!fits).then(|| format!("{way}: {code:?}, not yet with {words:?}\n{out}{told}")));
                return;
            }
            let fits = match runs {
                // No program of RM/COBOL is translated: Java does not have its signs. What refuses a program comes before that, so a
                // case which is refused has to be refused in Java with its own words.
                true if way == "java" && dialect == "RM" => code == Some(1) && out.is_empty() && told.contains("not supported in Java: signs in digits"),
                true => code == Some(0) && out.trim_end() == case.out,
                false => code.is_some_and(|c| c != 0) && out.is_empty() && case.told.iter().all(|t| told.contains(t)),
            };
            wrong.extend((!fits).then(|| format!("{way}: {code:?}\n{out}{told}")));
        };
        differs("run", cobaltite(work, &[&["run"], &options[..]].concat()));
        if let Some(ended) = compiled(work, &options) {
            differs("compiled", ended);
        }
        differs("java", in_java(work, &options));
    }

    for command in ["check", "lint"] {
        let (code, out, told) = cobaltite(work, &[&[command], &options[..]].concat());
        let all = out + &told;
        wrong.extend(differs(case, command, &findings(&all), &all));
        let is_wrong = case.check.iter().any(|l| l.contains(":X is not defined"));
        wrong.extend((command == "check" && code != Some(i32::from(is_wrong))).then(|| format!("check: {code:?}\n{all}")));
    }

    let project = work.join("project");
    fs::create_dir_all(&project).unwrap();
    case.files.iter().for_each(|(name, text)| fs::write(project.join(name), text).unwrap());
    fs::write(project.join("cobaltite.toml"), project_file(dialect, &given, "")).unwrap();
    // A copybook alone is no unit of the graph.
    if case.files[0].0 == "a.cbl" {
        match graph_of(&project, "../graph") {
            Err(why) => wrong.push(format!("analyze: {why}")),
            Ok((statements, told)) => {
                let is_other = case.statements.as_ref().is_some_and(|s| *s != statements);
                wrong.extend(is_other.then(|| format!("statements of the graph: {statements:?}, not {:?}", case.statements)));
                let told: String = told.join("\n");
                let of_program = Case { check: case.check.iter().filter(|l| l.starts_with(['a', '!'])).cloned().collect(), ..empty(&case.id) };
                wrong.extend(differs(&of_program, "analyze", &findings(&told), &told));
            }
        }
    }
    wrong.into_iter().map(|w| format!("{} {dialect} {w}", case.id)).collect()
}

fn empty(id: &str) -> Case {
    Case { id: id.into(), dialects: Vec::new(), options: Vec::new(), does: Does::Nothing, files: Vec::new(), out: String::new(), told: Vec::new(), not_yet: Vec::new(), check: Vec::new(), statements: None }
}

/// Each program of the table, in each of its dialects, with `run`, compiled, in Java, `check`, lint and `analyze`.
#[test]
fn debugging_lines_cases() {
    let folder = Folder::new("cases");
    let cases = selection::selected(cases(), |c| &c.id);
    let each: Vec<(&Case, &String)> = cases.iter().flat_map(|c| c.dialects.iter().map(move |d| (c, d))).collect();
    let wrong = parallel::each(&each, || (), |_, (case, dialect)| faults(case, dialect, &folder.0.join(format!("{}-{}", case.id, dialect.replace(':', "-")))));
    let wrong: Vec<String> = wrong.into_iter().flatten().collect();
    assert!(wrong.is_empty(), "{} faults in {} programs:\n{}", wrong.len(), each.len(), wrong.join("\n\n"));
}

/// Each row has its program here, or a function of its own which it names.
#[test]
fn rows_and_programs() {
    let table = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../design/cases/debugging-lines.tsv")).unwrap();
    let rows: Vec<Vec<&str>> = table.lines().skip(1).map(|l| l.split('\t').collect()).collect();
    let of_programs: BTreeSet<&str> = rows.iter().filter(|r| r[7].contains("::debugging_lines_cases")).map(|r| r[0]).collect();
    let cases = cases();
    assert_eq!(cases.iter().map(|c| c.id.as_str()).collect::<BTreeSet<_>>(), of_programs);
    for c in &cases {
        let row = rows.iter().find(|r| r[0] == c.id).unwrap();
        for d in &c.dialects {
            let name = match d.as_str() {
                "ISO:1985" => "ISO 1985",
                "ISO:2002" => "ISO 2002",
                other => other,
            };
            assert!(row[1].split(':').next().unwrap().contains(name), "{}: {name} is not in {:?}", c.id, row[1]);
        }
    }
}

/// WITH DEBUGGING MODE: an item, a statement and PERFORM on debugging lines, as in DBL-001.
const PROGRAM: &str = "       PROGRAM-ID. M.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       SOURCE-COMPUTER. PC WITH DEBUGGING MODE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9 VALUE 1.
      D01 X PIC 9 VALUE 2.
       PROCEDURE DIVISION.
           MOVE X TO N
      D    ADD 1 TO N
      D    PERFORM P1
           DISPLAY N
           STOP RUN.
       P1.
           DISPLAY \"P1\".
";

/// The first program has the clause, the second one not (HRLHLHPDF203), as in DBL-016.
const TWO_PROGRAMS: &str = "       PROGRAM-ID. M.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       SOURCE-COMPUTER. PC WITH DEBUGGING MODE.
       PROCEDURE DIVISION.
      D    DISPLAY \"D1\"
           CALL \"S\"
           GOBACK.
       END PROGRAM M.
       PROGRAM-ID. S.
       PROCEDURE DIVISION.
      D    DISPLAY \"D2\"
           DISPLAY \"2\"
           GOBACK.
       END PROGRAM S.
";

/// DBL-070: `flow`, `uses` and `layout` have the items and statements of debugging lines (HRLHLHPDF203).
#[test]
fn flow_uses_and_layout_hrlhlhpdf203() {
    let f = Folder::with("flow", &[("a.cbl", PROGRAM)]);
    let words = |command: &str| {
        let (code, out, told) = cobaltite(&f.0, &[command, "a.cbl", "--dialect", "MF"]);
        assert_eq!(code, Some(0), "{command}: {out}{told}");
        out.lines().map(|l| l.split_whitespace().collect::<Vec<_>>().join(" ")).collect::<Vec<_>>()
    };
    let flow = words("flow");
    assert!(flow.contains(&"performs P1".to_string()), "{flow:?}");
    let uses = words("uses");
    // ADD changes N in line 11: that is told as set there.
    assert!(uses.contains(&"01 N set: 10 11 used: 13".to_string()), "{uses:?}");
    assert!(uses.contains(&"01 X used: 10".to_string()), "{uses:?}");
    let layout = words("layout");
    assert!(layout.contains(&"0 1 01 X PIC 9".to_string()), "{layout:?}");
}

/// DBL-071: `unknown` has the words of a debugging line which the grammar does not know, with the clause and not without it.
#[test]
fn unknown_words() {
    let source = PROGRAM.replace("ADD 1 TO N", "MOVE MOVE ( TO");
    let f = Folder::with("unknown", &[("a.cbl", &source), ("b.cbl", &source.replace(" WITH DEBUGGING MODE", ""))]);
    let (_, out, told) = cobaltite(&f.0, &["unknown", "a.cbl", "--dialect", "MF"]);
    assert!((out.clone() + &told).contains("a.cbl:11:22: statement: ( TO"), "{out}{told}");
    let (_, out, told) = cobaltite(&f.0, &["unknown", "b.cbl", "--dialect", "MF"]);
    assert!((out.clone() + &told).contains("; 0 of "), "{out}{told}");
}

/// DBL-072: `parse`, `query`, `batch` and `dialects` show the source as it is written: debugging lines are comments, with the clause too.
#[test]
fn the_source_as_it_is_written() {
    let f = Folder::with("written", &[("a.cbl", PROGRAM), ("star.cbl", &PROGRAM.replace("\n      D", "\n      *"))]);
    let (code, out, _) = cobaltite(&f.0, &["parse", "a.cbl", "--dialect", "MF"]);
    assert_eq!(code, Some(0));
    for comment in ["<!-- 01 X PIC 9 VALUE 2. -->", "<!--     ADD 1 TO N -->", "<!--     PERFORM P1 -->"] {
        assert_eq!(out.matches(comment).count(), 1, "{comment}: {out}");
    }
    assert!(!out.contains("addStatement") && !out.contains("performStatement"), "{out}");
    for (path, found) in [("//addStatement", 0), ("//performStatement", 0), ("//displayStatement", 2)] {
        let (_, out, told) = cobaltite(&f.0, &["query", path, "a.cbl", "--dialect", "MF"]);
        assert_eq!(out.lines().filter(|l| l.starts_with("a.cbl:")).count(), found, "{path}: {out}{told}");
    }
    // The counts are those of comment lines. The hash is of the text too, so it is another one.
    let counts = |file: &str| {
        let (_, out, _) = cobaltite(&f.0, &["batch", file, "--dialect", "MF"]);
        let row = out.lines().find(|l| l.starts_with(file)).unwrap_or_else(|| panic!("{out}")).to_string();
        row.split('\t').skip(1).take(12).filter(|c| c.len() < 64).map(String::from).collect::<Vec<_>>()
    };
    assert_eq!(counts("a.cbl"), counts("star.cbl"));
    // Where the syntax is which a dialect does not have: in no debugging line.
    let (_, out, told) = cobaltite(&f.0, &["dialects", "a.cbl"]);
    let all = out + &told;
    assert!(all.contains("a.cbl:10:12: ") && !["a.cbl:8:", "a.cbl:11:", "a.cbl:12:"].iter().any(|l| all.contains(l)), "{all}");
}

/// DBL-073: `format` lays out the lines around a debugging line, which stays as it is and is not joined with them, in a project too.
#[test]
fn format_leaves_debugging_lines() {
    let head = &PROGRAM[..PROGRAM.find("       DATA DIVISION.").unwrap()];
    let source = format!("{head}       PROCEDURE DIVISION.\n             DISPLAY    \"1\"\n      D    DISPLAY    \"D\"\n         DISPLAY    \"2\"\n           STOP RUN.\n");
    let wanted = format!("{head}       PROCEDURE DIVISION.\n           DISPLAY \"1\"\n      D    DISPLAY    \"D\"\n           DISPLAY \"2\"\n           STOP RUN.\n");
    let f = Folder::with("format", &[("a.cbl", &source), ("b.cbl", &source), ("cobaltite.toml", &project_file("MF", &[], ""))]);
    for arguments in [&["format", "a.cbl", "--dialect", "MF"][..], &["format", "--project", ".", "b.cbl"]] {
        let (code, out, told) = cobaltite(&f.0, arguments);
        assert_eq!(code, Some(0), "{out}{told}");
    }
    assert_eq!(fs::read_to_string(f.0.join("a.cbl")).unwrap(), wanted);
    assert_eq!(fs::read_to_string(f.0.join("b.cbl")).unwrap(), wanted);
}

/// DBL-074: the statements of debugging lines are counted as those of any other line (HRLHLHPDF203).
#[test]
fn coverage_of_debugging_lines_hrlhlhpdf203() {
    let f = Folder::with("coverage", &[("a.cbl", PROGRAM)]);
    let lines = |file: &str| -> Vec<(u64, u64)> {
        let v: Value = serde_json::from_str(&fs::read_to_string(f.0.join(file)).unwrap()).unwrap();
        v["programs"][0]["statements"].as_array().unwrap().iter().map(|s| (s["position"]["line"].as_u64().unwrap(), s["count"].as_u64().unwrap())).collect()
    };
    let wanted = [(10, 1), (11, 1), (12, 1), (13, 1), (14, 1), (16, 1)];
    let (code, out, told) = cobaltite(&f.0, &["run", "a.cbl", "--dialect", "MF", "--coverage=run.json"]);
    assert_eq!((code, out.as_str()), (Some(0), "P1\n3\n"), "{told}");
    assert_eq!(lines("run.json"), wanted);
    match native::options() {
        Err(why) => eprintln!("Skipped: compiled programs which run: {why}."),
        Ok(native) => {
            let clang: Vec<&str> = native.iter().map(String::as_str).collect();
            let made = cobaltite(&f.0, &[&["compile", "a.cbl", "--dialect", "MF", "--coverage", "-o", "made"], &clang[..]].concat());
            assert_eq!(made.0, Some(0), "{made:?}");
            Command::new(f.0.join("made")).current_dir(&f.0).env("COBALTITE_COVERAGE", "destfile=compiled.json").output().unwrap();
            assert_eq!(lines("compiled.json"), wanted);
        }
    }
}

/// DBL-076: a comment behind a statement on a debugging line turns off its finding, and is not told as one which turns off nothing.
#[test]
fn lint_comment_on_a_debugging_line() {
    let source = PROGRAM.replace("           MOVE X TO N\n      D    ADD 1 TO N\n", "      D    MOVE 3 TO X\n");
    let allowed = source.replace("MOVE 3 TO X", "MOVE 3 TO X *> cobaltite-lint: allow DAT001");
    let f = Folder::with("allow", &[("a.cbl", &source), ("b.cbl", &allowed)]);
    let lint = |file: &str| {
        let (_, out, told) = cobaltite(&f.0, &["lint", file, "--dialect", "MF"]);
        out + &told
    };
    let found = lint("a.cbl");
    assert!(found.contains("a.cbl:10:22: warning: X is given a value, but it is never used [DAT001]"), "{found}");
    let found = lint("b.cbl");
    assert!(!found.contains("DAT001") && !found.contains("MET001"), "{found}");
}

/// DBL-077: a unit of a graph which another version wrote is written anew by `analyze --base`, so the statements of debugging lines come in.
#[test]
fn a_base_of_another_version() {
    let f = Folder::with("base", &[("a.cbl", PROGRAM), ("cobaltite.toml", &project_file("MF", &[], ""))]);
    let analyze = |more: &[&str]| {
        let (code, out, told) = cobaltite(&f.0, &[&["analyze", "--project", ".", "--compress", "none"], more].concat());
        assert_eq!(code, Some(0), "{out}{told}");
    };
    let manifest = |folder: &str| -> Value { serde_json::from_str(&fs::read_to_string(f.0.join(folder).join("manifest.json")).unwrap()).unwrap() };
    analyze(&["-o", "graph"]);
    analyze(&["--base", "graph/manifest.json", "-o", "same"]);
    assert_eq!(manifest("same")["analyzed"], serde_json::json!([]));
    let mut old = manifest("graph");
    // An earlier version had another executable, so every unit key it wrote is another.
    old["cobaltite"] = "0.1.0+earlier".into();
    old["units"]["a.cbl"]["key"] = "0".repeat(64).into();
    fs::write(f.0.join("graph/manifest.json"), old.to_string()).unwrap();
    analyze(&["--base", "graph/manifest.json", "-o", "upper"]);
    assert_eq!(manifest("upper")["analyzed"], serde_json::json!(["a.cbl"]));
}

/// DBL-078: COPY and REPLACE with debugging lines (HRLHLHCOMP02, HRLHLHCOMP03): `check`, lint and the graph have the statements which `run`
/// executes in the programs of `source_cases.json`.
#[test]
fn copy_and_replace_in_check_and_the_graph_hrlhlhcomp02() {
    let all: Vec<Value> = serde_json::from_str(include_str!("source_cases.json")).unwrap();
    // CPR-016: the DISPLAY of the first line of the copybook, whose word on the debugging line is replaced. CPR-018: both of the copybook.
    // CPR-019 and RPL-018: what stands in the pseudo-text has the lines of it.
    let wanted: [(&str, &[&str]); 5] =
        [("CPR-016", &["1c", "4"]), ("CPR-017", &["3", "5"]), ("CPR-018", &["1c", "2c", "6", "8"]), ("CPR-019", &["3", "5", "6"]), ("RPL-018", &["3", "5", "7"])];
    for (id, statements) in wanted {
        let case = all.iter().find(|c| c["id"] == id).unwrap();
        let f = Folder::new(id);
        for (name, lines) in case["files"].as_object().unwrap() {
            let lines: Vec<&str> = lines.as_array().unwrap().iter().map(|l| l.as_str().unwrap()).collect();
            fs::write(f.0.join(name), lines.join("\n")).unwrap();
        }
        for command in ["check", "lint"] {
            let (_, out, told) = cobaltite(&f.0, &[command, "a.cbl", "--dialect", "MF", "--preprocess"]);
            let all = out + &told;
            assert!(findings(&all).is_empty(), "{id} {command}: {all}");
        }
        fs::write(f.0.join("cobaltite.toml"), project_file("MF", &["--preprocess"], "")).unwrap();
        let (found, told) = graph_of(&f.0, "graph").unwrap();
        assert_eq!(found, statements.iter().map(|s| s.to_string()).collect(), "{id}");
        assert!(told.is_empty(), "{id}: {told:?}");
    }
}

/// DBL-080, DBL-032: `check --for` tells what each way refuses: nothing of two programs of which only the first has the clause
/// (HRLHLHPDF203), and the wrong statement on a debugging line with it.
#[test]
fn check_for_each_way_hrlhlhpdf203() {
    let wrong = PROGRAM.replace("ADD 1 TO N", "MOVE MOVE ( TO");
    let f = Folder::with("for", &[("two.cbl", TWO_PROGRAMS), ("wrong.cbl", &wrong)]);
    let check = |file: &str| -> (Option<i32>, Value) {
        let (code, out, _) = cobaltite(&f.0, &["check", "--json", "--for", "run,compile,java", file, "--dialect", "MF"]);
        (code, serde_json::from_str(&out).unwrap())
    };
    let (code, v) = check("two.cbl");
    assert_eq!((code, &v["diagnostics"]), (Some(0), &serde_json::json!([])), "{v}");
    for way in ["run", "compile", "java"] {
        assert_eq!(v["for"][way]["refused"], 0, "{v}");
    }
    let (code, v) = check("wrong.cbl");
    let is_told = |d: &Value| d["text"].as_str().unwrap().contains("not understood: (") && d["position"]["line"] == 11 && d["refused_by"].as_array().unwrap().len() == 3;
    assert!(code == Some(1) && v["diagnostics"].as_array().unwrap().iter().any(is_told), "{v}");
}

/// DBL-081: REPLACE and EXEC SQL INCLUDE in column 8 of a debugging line are done with the clause, "as if there were a blank in the indicator
/// area" (RM/COBOL 12 Language Reference, p. 61; HRLHLHCOMP03), and not without it.
#[test]
fn replace_and_include_in_column_8_hrlhlhcomp03() {
    let source = |mode: &str| {
        format!(
            "       PROGRAM-ID. M.\n       ENVIRONMENT DIVISION.\n       CONFIGURATION SECTION.\n       SOURCE-COMPUTER. PC{mode}.\n       DATA DIVISION.\n\
             \x20      WORKING-STORAGE SECTION.\n      DREPLACE ==NAME1== BY ==X==.\n      DEXEC SQL INCLUDE ITEMS END-EXEC.\n       PROCEDURE DIVISION.\n\
             \x20          DISPLAY NAME1\n           STOP RUN.\n"
        )
    };
    let f = Folder::with("include", &[("a.cbl", &source(" WITH DEBUGGING MODE")), ("ITEMS.cpy", "       01 X PIC 9 VALUE 2.\n"), ("b.cbl", &source("").replace("DISPLAY NAME1", "DISPLAY \"1\""))]);
    // The same for each dialect which has the statements there.
    for dialect in ["IBM", "ISO:1985", "GC"] {
        let (code, out, told) = cobaltite(&f.0, &["run", "a.cbl", "--dialect", dialect, "--preprocess"]);
        assert_eq!((code, out.as_str()), (Some(0), "2\n"), "{dialect}: {told}");
    }
    // DBL-133, not yet for RM/COBOL: neither of the two is done in column 8.
    for (file, statement, said) in [("replace.cbl", "      DEXEC SQL INCLUDE ITEMS END-EXEC.\n", "REPLACE ==NAME1== BY ==X==., at replace.cbl:7:8, is not done"), ("include.cbl", "      DREPLACE ==NAME1== BY ==X==.\n", "INCLUDE ITEMS")] {
        fs::write(f.0.join(file), source(" WITH DEBUGGING MODE").replace(statement, "")).unwrap();
        let (code, out, told) = cobaltite(&f.0, &["run", file, "--dialect", "RM", "--preprocess"]);
        assert!(code.is_some_and(|c| c != 0) && out.is_empty() && told.contains(said), "{file}: {code:?}\n{out}{told}");
        // It is no part of the project of the graph below.
        fs::remove_file(f.0.join(file)).unwrap();
    }
    for (file, shown) in [("a.cbl", "2\n"), ("b.cbl", "1\n")] {
        let options = [file, "--dialect", "MF", "--preprocess"];
        let (code, out, told) = cobaltite(&f.0, &[&["run"], &options[..]].concat());
        assert_eq!((code, out.as_str()), (Some(0), shown), "{file}: {told}");
        if let Some((code, out, told)) = compiled(&f.0, &options) {
            assert_eq!((code, out.as_str()), (Some(0), shown), "{file}, compiled: {told}");
        }
        let (code, out, told) = in_java(&f.0, &options);
        assert_eq!((code, out.as_str()), (Some(0), shown), "{file}, Java: {told}");
        for command in ["check", "lint"] {
            let (_, out, told) = cobaltite(&f.0, &[&[command], &options[..]].concat());
            let all = out + &told;
            assert!(findings(&all).is_empty(), "{file} {command}: {all}");
        }
    }
    fs::remove_file(f.0.join("b.cbl")).unwrap();
    fs::write(f.0.join("cobaltite.toml"), project_file("MF", &["--preprocess"], "")).unwrap();
    let (statements, told) = graph_of(&f.0, "graph").unwrap();
    assert_eq!((statements, told), (["10", "11"].map(String::from).into(), Vec::new()));

    // DBL-133, not yet for RM/COBOL: the program of DBL-006, whose COPY in column 8 is not done.
    let case = cases().into_iter().find(|c| c.id == "DBL-006").unwrap();
    let f = Folder::new("column-8-rm");
    case.files.iter().for_each(|(name, text)| fs::write(f.0.join(name), text).unwrap());
    let options = ["a.cbl", "--dialect", "RM", "--preprocess"];
    let mut ways = vec![("run", cobaltite(&f.0, &[&["run"], &options[..]].concat()))];
    ways.extend(compiled(&f.0, &options).map(|ended| ("compiled", ended)));
    ways.push(("Java", in_java(&f.0, &options)));
    for (way, (code, out, told)) in ways {
        assert!(code.is_some_and(|c| c != 0) && out.is_empty() && told.contains("COPY ITEM1., at a.cbl:8:8, is not done"), "{way}: {code:?}\n{out}{told}");
    }
}

/// The answer of a description of the input to a SELECT of one number.
fn sql_answer(statement: &str, value: u32) -> String {
    format!("[[sql]]\nstatement = \"{statement}\"\nsqlcode = 0\nrows = [[{value}]]\n")
}

/// DBL-082: EXEC SQL is as all other text: a line of a statement, and a whole statement, on debugging lines are in what `run` executes, in the graph
/// and in lint with the clause, and in none of them without it.
#[test]
fn exec_sql_on_debugging_lines() {
    let source = |mode: &str| {
        format!(
            "       PROGRAM-ID. M.\n       ENVIRONMENT DIVISION.\n       CONFIGURATION SECTION.\n       SOURCE-COMPUTER. PC{mode}.\n       DATA DIVISION.\n\
             \x20      WORKING-STORAGE SECTION.\n       EXEC SQL INCLUDE SQLCA END-EXEC.\n       01 N PIC 9(4) VALUE 1.\n       01 K PIC 9(4) VALUE 1.\n\
             \x20      PROCEDURE DIVISION.\n           EXEC SQL SELECT A INTO :N FROM T\n      D         WHERE B = :K\n           END-EXEC\n\
             \x20     D    EXEC SQL COMMIT\n      D    END-EXEC\n           DISPLAY N\n           STOP RUN.\n"
        )
    };
    for (mode, is_on) in [(" WITH DEBUGGING MODE", true), ("", false)] {
        let f = Folder::with(if is_on { "sql-on" } else { "sql-off" }, &[("a.cbl", &source(mode)), ("cobaltite.toml", &project_file("MF", &["--preprocess"], "sql = \"oracle\"\n"))]);
        let options = ["a.cbl", "--dialect", "MF", "--sql", "oracle", "--preprocess"];
        let (_, ir, told) = cobaltite(&f.0, &[&["ir"], &options[..]].concat());
        assert!(ir.contains("SELECT A INTO :N FROM T"), "{ir}{told}");
        let (_, out, told) = cobaltite(&f.0, &[&["lint"], &options[..]].concat());
        let lint = out + &told;
        assert_eq!(lint.contains("data item K is never referenced"), !is_on, "{lint}");
        assert!(findings(&lint).is_empty(), "{lint}");
        graph_of(&f.0, "graph").unwrap();
        let graph = fs::read_to_string(f.0.join("graph/graph.ndjson")).unwrap();
        for (what, text) in [("ir", &ir), ("graph", &graph)] {
            assert_eq!((text.contains("WHERE B = :K"), text.contains("COMMIT")), (is_on, is_on), "{what}: {text}");
        }
        // The description answers only the text of this reading, so another one ends the run.
        let (input, shown) = if is_on {
            (sql_answer("SELECT A INTO :N FROM T WHERE B = :K", 7) + "[[sql]]\nstatement = \"COMMIT\"\nsqlcode = 0\n", "0007\n")
        } else {
            (sql_answer("SELECT A INTO :N FROM T", 5), "0005\n")
        };
        fs::write(f.0.join("input.toml"), format!("format = 1\n{input}")).unwrap();
        let mut ways = vec![("run", cobaltite(&f.0, &[&["run", "--input", "input.toml"], &options[..]].concat()))];
        ways.extend(compiled_with(&f.0, &options, Some("input.toml")).map(|ended| ("compiled", ended)));
        ways.push(("Java", in_java_with(&f.0, &options, Some("input.toml"))));
        for (way, (code, out, told)) in ways {
            assert_eq!((code, out.as_str()), (Some(0), shown), "{way}{mode}: {told}");
        }
    }
}

/// DBL-097: a comment of SQL which begins in column 8 of a debugging line (Pro*COBOL Programmer's Guide 10.2, 2.2.6) is no line which was lost.
#[test]
fn sql_comments_in_column_8() {
    for (i, line) in ["-- a note", "/* a note */", "--+ INDEX(T I)"].iter().enumerate() {
        let source = format!(
            "       PROGRAM-ID. M.\n       ENVIRONMENT DIVISION.\n       CONFIGURATION SECTION.\n       SOURCE-COMPUTER. PC WITH DEBUGGING MODE.\n       DATA DIVISION.\n\
             \x20      WORKING-STORAGE SECTION.\n       EXEC SQL INCLUDE SQLCA END-EXEC.\n       01 N PIC 9(4) VALUE 1.\n       PROCEDURE DIVISION.\n           EXEC SQL SELECT A\n\
             \x20     D{line}\n                INTO :N FROM T END-EXEC\n           DISPLAY N\n           STOP RUN.\n"
        );
        let f = Folder::with(&format!("sql-comment-{i}"), &[("a.cbl", &source)]);
        for dialect in ["MF", "IBM", "GC"] {
            let options = ["a.cbl", "--dialect", dialect, "--sql", "oracle", "--preprocess"];
            let (code, out, told) = cobaltite(&f.0, &[&["ir"], &options[..]].concat());
            assert!(code == Some(0) && out.contains("SELECT A"), "{line} {dialect}: {out}{told}");
            let (_, out, told) = cobaltite(&f.0, &[&["check"], &options[..]].concat());
            let all = out + &told;
            assert!(!all.contains("debugging line"), "{line} {dialect}: {all}");
        }
        fs::write(f.0.join("input.toml"), format!("format = 1\n{}", sql_answer("SELECT A INTO :N FROM T", 5))).unwrap();
        let (code, out, told) = cobaltite(&f.0, &["run", "a.cbl", "--input", "input.toml", "--dialect", "MF", "--sql", "oracle", "--preprocess"]);
        assert_eq!((code, out.as_str()), (Some(0), "0005\n"), "{line}: {told}");
    }
}

/// DBL-083, DBL-084, not yet as cobc 3.2 has them: `D` and a space in column 1 of free format is a debugging line here, and `>>D` in columns 7 to 9
/// of fixed format is not parsed.
#[test]
fn not_yet_as_gnucobol() {
    let head = "PROGRAM-ID. M.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSOURCE-COMPUTER. PC WITH DEBUGGING MODE.\nPROCEDURE DIVISION.\n";
    let fixed: String = head.lines().map(|l| format!("       {l}\n")).collect();
    let f = Folder::with(
        "not-yet",
        &[("free.cbl", &format!("{head}D DISPLAY \"D\"\n    DISPLAY \"1\"\n    STOP RUN.\n")), ("fixed.cbl", &format!("{fixed}      >>D DISPLAY \"D\"\n           DISPLAY \"1\"\n           STOP RUN.\n"))],
    );
    let (code, out, told) = cobaltite(&f.0, &["run", "free.cbl", "--dialect", "GC", "--format", "FREE"]);
    assert_eq!((code, out.as_str()), (Some(0), "D\n1\n"), "{told}");
    let (code, out, told) = cobaltite(&f.0, &["run", "fixed.cbl", "--dialect", "GC"]);
    assert!(code != Some(0) && out.is_empty() && told.contains("Incomplete parse"), "{code:?} {out}{told}");
}

/// The section "Debugging lines" of the guide, in each language (HRLHLHPDF203): its program shows what it says, with GnuCOBOL another line too, and the
/// messages it quotes are those which are told.
#[test]
fn guide_on_debugging_lines_hrlhlhpdf203() {
    let cases = cases();
    for (language, heading) in [("", "## Debugging lines"), ("zh/", "## 调试行"), ("ja/", "## デバッグ行")] {
        let page = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../docs/{language}using/other-results.md"))).unwrap().replace("\r\n", "\n");
        let section = page.split_once(&format!("\n{heading}\n")).unwrap_or_else(|| panic!("{language}: no {heading}")).1.split("\n## ").next().unwrap();
        let block = |kind: &str| section.split_once(&format!("```{kind}\n")).unwrap().1.split("```").next().unwrap();
        let f = Folder::with(&format!("guide-{}", language.trim_end_matches('/')), &[("a.cbl", block("cobol"))]);
        let shown = block("text");
        let (code, out, told) = cobaltite(&f.0, &["run", "a.cbl", "--dialect", "MF"]);
        assert_eq!((code, out.as_str()), (Some(0), shown), "{language}: {told}");
        let (code, out, told) = cobaltite(&f.0, &["run", "a.cbl", "--dialect", "GC"]);
        assert_eq!((code, out.as_str()), (Some(0), "debug 1\ndebug 2\nsub\n"), "{language}: {told}");
        // With the clause in SUBPROG as well.
        let both = block("cobol").replace("PROGRAM-ID. SUBPROG.\n", "PROGRAM-ID. SUBPROG.\n       ENVIRONMENT DIVISION.\n       CONFIGURATION SECTION.\n       SOURCE-COMPUTER. PC WITH DEBUGGING MODE.\n");
        fs::write(f.0.join("b.cbl"), both).unwrap();
        let (code, out, told) = cobaltite(&f.0, &["run", "b.cbl", "--dialect", "MF"]);
        assert_eq!((code, out.as_str()), (Some(0), "debug 1\ndebug 2\nsub\n"), "{language}: {told}");
        // With GnuCOBOL, the words which are no clause, and then the clause.
        let programs: Vec<&str> = section.split("```cobol\n").skip(2).map(|b| b.split("```").next().unwrap()).collect();
        assert_eq!(programs.len(), 2, "{language}");
        let column_8 = ["ENVIRONMENT", "CONFIGURATION", "SOURCE-COMPUTER"].iter().fold(programs[0].to_string(), |p, word| p.replace(&format!("           {word}"), &format!("       {word}")));
        let corrected = [column_8, programs[1].replace("SOURCE-COMPUTER. PC.", "SOURCE-COMPUTER. PC WITH DEBUGGING MODE.")];
        for (program, corrected) in programs.iter().zip(&corrected) {
            for (source, wanted) in [(*program, "end\n"), (corrected.as_str(), "debug\nend\n")] {
                fs::write(f.0.join("c.cbl"), source).unwrap();
                let (code, out, told) = cobaltite(&f.0, &["run", "c.cbl", "--dialect", "GC", "--preprocess"]);
                assert_eq!((code, out.as_str()), (Some(0), wanted), "{language}: {source}{told}");
            }
        }
        // The cases of the table have what is told, each with the number of its line. Behind W1 the reason differs by the dialect.
        let until_comment = |t: &str| t.find("is read as a comment: ").map_or(t.to_string(), |at| t[..at + "is read as a comment".len()].to_string());
        let quoted: BTreeSet<&str> = section.split('`').filter(|q| q.starts_with("the debugging line")).map(|q| q.split_once("line 12 ").unwrap().1).collect();
        let of_cases = cases.iter().flat_map(|c| &c.check).filter(|l| l.contains(":the debugging line"));
        let told: BTreeSet<&str> = of_cases.map(|l| l.split_once(" in line ").or_else(|| l.split_once(" from line ")).unwrap().1.split_once(' ').unwrap().1).map(|t| t.trim_start_matches("on ")).collect();
        let quoted: BTreeSet<&str> = quoted.iter().map(|q| q.trim_start_matches("on ")).collect();
        let quoted: BTreeSet<String> = quoted.into_iter().map(until_comment).collect();
        let told: BTreeSet<String> = told.into_iter().map(until_comment).collect();
        assert_eq!(quoted, told, "{language}");
    }
}
