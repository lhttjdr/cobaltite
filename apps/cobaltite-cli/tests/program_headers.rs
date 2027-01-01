//! A header behind the program name or in a comment of the Identification Division: design/program-structure.md, "A header behind the
//! program name", the rows STR-371 to STR-426 of design/cases/program-structure.tsv.
//!
//! `program_headers_cases.txt` has the programs, each with the page it rests on: a case starts with `=== <row> <what it is>`. `--- dialects`
//! are those of `--dialect`, `--- options` go to each command. Lines between `{` and `}` are programs of their own, with that line in place
//! of the braces. `--- ways` are those of `run`, `compile` and `java` which take the program, if not all do. `--- file` is a copybook. `--- out` is what the program shows, with status 0; without it the program is refused with
//! status 1 and shows nothing. `--- told <dialects or *> <line>:<column> <text>` are all lines which are told, and nothing else is;
//! `told-begins` has the beginning of the only line, `told-has` a line among others, and `told-not` words which no line has. `--- warned` is
//! as `told`, for a program which runs. `{page}` is the page of the dialect about area A, `{free}` that about free format.
//! `run`, the compiled program and Java have to do the same: all of it for the first dialect of a case, and for the others `compile` and
//! `java` have to refuse the same, as the parser and the analysis are the same for them.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;

mod native;
mod parallel;

struct Case {
    title: String,
    dialects: Vec<String>,
    options: Vec<String>,
    ways: Vec<String>,
    source: String,
    files: Vec<(String, String)>,
    out: Option<String>,
    /// The kind (`told`, `told-begins`, ...), the dialects and the text.
    told: Vec<(String, String, String)>,
}

fn cases() -> Vec<Case> {
    let mut all = Vec::new();
    for case in include_str!("program_headers_cases.txt").replace('\r', "").split("=== ").skip(1) {
        let (title, rest) = case.split_once('\n').unwrap();
        let mut c = Case { title: title.into(), dialects: Vec::new(), options: Vec::new(), ways: ["run", "compile", "java"].map(String::from).to_vec(), source: String::new(), files: Vec::new(), out: None, told: Vec::new() };
        for line in rest.lines() {
            let Some(fact) = line.strip_prefix("--- ") else {
                let text = c.out.as_mut().or(c.files.last_mut().map(|f| &mut f.1)).unwrap_or(&mut c.source);
                text.push_str(line);
                text.push('\n');
                continue;
            };
            let (what, of) = fact.split_once(' ').unwrap_or((fact, ""));
            let words = || of.split(' ').map(String::from).collect::<Vec<_>>();
            match what {
                "dialects" => c.dialects = words(),
                "options" => c.options = words(),
                "ways" => c.ways = words(),
                "file" => c.files.push((of.into(), String::new())),
                "out" => c.out = Some(String::new()),
                "told" | "told-begins" | "told-has" | "told-not" | "warned" => {
                    let (dialects, text) = of.split_once(' ').unwrap();
                    c.told.push((what.into(), dialects.into(), text.into()));
                }
                _ => panic!("{title}: {what}"),
            }
        }
        assert!(!c.dialects.is_empty() && !c.source.is_empty() && (c.out.is_some() || !c.told.is_empty()), "{title}");
        // Each line between the braces is a program of its own.
        match c.source.clone().split_once('{').map(|(before, rest)| (before.to_string(), rest.split_once('}').unwrap())) {
            None => all.push(c),
            Some((before, (lines, behind))) => {
                for line in lines.trim_matches('\n').lines() {
                    let source = format!("{before}{line}{behind}");
                    all.push(Case { title: format!("{title}: {line}"), source, dialects: c.dialects.clone(), options: c.options.clone(), ways: c.ways.clone(), files: c.files.clone(), out: c.out.clone(), told: c.told.clone() });
                }
            }
        }
    }
    all
}

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("program-headers-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Folder(dir)
    }

    fn write(&self, name: &str, text: &str) {
        std::fs::write(self.0.join(name), text).unwrap();
    }

    fn cobaltite(&self, args: &[&str]) -> Done {
        let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        for name in ["COBDIR", "COBOPT", "COBCPY", "ORACLE_HOME"] {
            c.env_remove(name);
        }
        let done = Done::of(&c.args(args).current_dir(&self.0).output().unwrap());
        // Some messages name a file by its whole path.
        let here = format!("{}/", self.0.canonicalize().unwrap().display());
        Done { out: done.out.replace(&here, ""), err: done.err.replace(&here, ""), ..done }
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
}

#[derive(Debug)]
struct Done {
    status: Option<i32>,
    out: String,
    err: String,
}

impl Done {
    fn of(o: &Output) -> Done {
        let err = String::from_utf8_lossy(&o.stderr).replace('\r', "");
        // Which rules are only assumed is told for the dialect, not for the source; the notes are about the translation to Java.
        let err = err.lines().filter(|l| !l.starts_with("What the program does may depend on rules which are only assumed") && !l.contains(": note: ")).map(|l| format!("{l}\n")).collect();
        Done { status: o.status.code(), out: String::from_utf8_lossy(&o.stdout).replace('\r', ""), err }
    }
}

/// The classes of the Java runtime, compiled once for all from the first translation.
fn runtime(made: &Path) -> &'static Path {
    static RUNTIME: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    RUNTIME.get_or_init(|| {
        let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("program-headers-runtime-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let is_runtime = |p: &PathBuf| ["Cobol", "Functions.", "HexFloat.", "Unspecified."].iter().any(|n| p.file_name().unwrap().to_string_lossy().starts_with(n));
        let files: Vec<PathBuf> = sources(made).into_iter().filter(is_runtime).collect();
        javac(&files, &folder, None);
        for f in &files {
            std::fs::copy(f, folder.join(f.file_name().unwrap())).unwrap();
        }
        folder
    })
}

fn sources(made: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(made).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "java")).collect()
}

fn javac(files: &[PathBuf], into: &Path, with: Option<&Path>) {
    let mut c = Command::new("javac");
    c.args(["-J-XX:-UsePerfData", "-J-XX:TieredStopAtLevel=1", "-encoding", "UTF-8", "-nowarn", "-d"]).arg(into);
    if let Some(with) = with {
        c.arg("-cp").arg(with);
    }
    let o = c.args(files).output().unwrap();
    assert!(o.status.success(), "{o:?}");
}

/// What `way` does with `a.cbl`: what was told by the command and by the program, and what it showed.
fn done(folder: &Folder, way: &str, dialect: &str, options: &[String]) -> Done {
    let mut args = vec![way, "--dialect", dialect];
    args.extend(options.iter().map(String::as_str));
    match way {
        "compile" => {
            args.extend(native::options().unwrap().iter().map(String::as_str));
            args.extend(["-o", "made.exe"]);
        }
        "java" => args.extend(["-o", "made"]),
        _ => {}
    }
    args.push("a.cbl");
    let done = folder.cobaltite(&args);
    if way == "run" || done.status != Some(0) {
        return done;
    }
    let mut start = match way {
        "java" => {
            let made = folder.0.join("made");
            let runtime = runtime(&made);
            // Those which the runtime does not have already: a program with files has more of it.
            let own: Vec<PathBuf> = sources(&made).into_iter().filter(|p| std::fs::read(runtime.join(p.file_name().unwrap())).ok() != std::fs::read(p).ok()).collect();
            javac(&own, &made, Some(runtime));
            let mut c = Command::new("java");
            c.args(["-XX:-UsePerfData", "-XX:TieredStopAtLevel=1", "-cp"]).arg(std::env::join_paths([made.as_path(), runtime]).unwrap());
            // The class of the first program.
            let source = std::fs::read_to_string(folder.0.join("a.cbl")).unwrap().to_uppercase();
            let name = source.split_once("PROGRAM-ID.").unwrap().1.split_whitespace().next().unwrap();
            c.arg(name.trim_matches(['.', '"']));
            c
        }
        _ => Command::new(folder.0.join("made.exe")),
    };
    let ran = Done::of(&start.current_dir(&folder.0).output().unwrap());
    Done { err: done.err + &ran.err, ..ran }
}

/// The page of a dialect about area A, as a message has it.
fn page(dialect: &str) -> &'static str {
    match dialect {
        "mf" => " (HRLHLHPDFX01)",
        "ibm" => " (Enterprise COBOL 6.4 Language Reference, p. 117)",
        "iso:1985" => " (X3.23-1985, IV-43)",
        "rm" => " (RM/COBOL Language Reference 12, PDF p. 69)",
        _ => "",
    }
}

/// What is not as the case says.
fn difference(c: &Case, dialect: &str, done: &Done) -> Option<String> {
    let of_dialect = |of: &str| of == "*" || of.split(',').any(|d| d == dialect);
    let free = if dialect == "mf" { page("mf") } else { "" };
    let own: Vec<(&str, String)> = c.told.iter().filter(|t| of_dialect(&t.1)).map(|t| (t.0.as_str(), t.2.replace("{page}", page(dialect)).replace("{free}", free))).collect();
    let expected = c.out.as_deref().map_or((Some(1), ""), |out| (Some(0), out));
    if (done.status, done.out.as_str()) != expected {
        return Some(format!("status and output {:?}, not {expected:?}", (done.status, &done.out)));
    }
    let lines: Vec<&str> = done.err.lines().collect();
    let line = |text: &str, warning: bool| {
        let (place, text) = text.split_once(' ').unwrap();
        format!("a.cbl:{place}: {}{text}", if warning { "warning: " } else { "" })
    };
    let exact: Vec<String> = own.iter().filter(|(kind, _)| matches!(*kind, "told" | "warned")).map(|(kind, text)| line(text, *kind == "warned")).collect();
    let is_exact = !own.iter().any(|(kind, _)| kind.starts_with("told-"));
    if is_exact && lines != exact {
        return Some(format!("not told as {exact:#?}"));
    }
    for (kind, text) in &own {
        let holds = match *kind {
            // The parser has the word before the place.
            "told-begins" => {
                let (place, words) = text.split_once(' ').unwrap();
                match words.strip_prefix("error: ") {
                    Some(words) => lines.first().is_some_and(|l| l.contains(&format!("error: {place}: {words}"))),
                    None => lines.len() == 1 && lines[0].starts_with(&line(text, false)),
                }
            }
            "told-has" => {
                let (place, words) = text.split_once(' ').unwrap();
                lines.iter().any(|l| l.contains(&format!("{place}:")) && l.contains(words))
            }
            "told-not" => !lines.is_empty() && !done.err.contains(text.as_str()),
            _ => true,
        };
        if !holds {
            return Some(format!("{kind} {text}"));
        }
    }
    None
}

/// STR-371 to STR-395, 398, 400, 403 to 408 and 410 to 416.
#[test]
fn headers_and_comments_of_the_identification_division_hrlhlhpdfx01() {
    let cases = cases();
    let only = std::env::var("COBALTITE_CASES").ok();
    let mut all: Vec<(usize, &str, &str)> = Vec::new();
    for (i, c) in cases.iter().enumerate().filter(|(_, c)| only.as_deref().is_none_or(|o| o.split(',').any(|id| c.title.starts_with(id)))) {
        for (k, dialect) in c.dialects.iter().enumerate() {
            let ways = if k == 0 || c.out.is_none() { &c.ways[..] } else { &c.ways[..1] };
            all.extend(ways.iter().map(|way| (i, dialect.as_str(), way.as_str())));
        }
    }
    let wrong: Vec<String> = parallel::each(&all, || (), |_, &(i, dialect, way)| {
        let c = &cases[i];
        let folder = Folder::new(&format!("{i}-{}-{way}", dialect.replace(':', "")));
        folder.write("a.cbl", &c.source);
        c.files.iter().for_each(|(name, text)| folder.write(name, text));
        let done = done(&folder, way, dialect, &c.options);
        difference(c, dialect, &done).map(|why| format!("{} | {dialect} | {way}: {why}\n{}{}", c.title, done.out, done.err))
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(wrong.is_empty(), "{} of {} are not as expected\n{}", wrong.len(), all.len(), wrong.join("\n"));
}

const LOST: &str = "       PROGRAM-ID. A.\n       AUTHOR. ME. PROCEDURE DIVISION.\n           DISPLAY \"RAN\".\n";
const TEXT: &str = "       PROGRAM-ID. A.\n       AUTHOR. ME.\n       THIS IS A COMMENT.\n       PROCEDURE DIVISION.\n           DISPLAY \"RAN\".\n           STOP RUN.\n";
const HEADER: &str = "       PROGRAM-ID. A. PROCEDURE DIVISION.\n           DISPLAY \"RAN\".\n           STOP RUN.\n";

fn json(folder: &Folder, args: &[&str]) -> (Vec<Value>, Option<i32>) {
    let done = folder.cobaltite(args);
    let document: Value = serde_json::from_str(&done.out).unwrap_or_else(|e| panic!("{e}: {done:?}"));
    (document["diagnostics"].as_array().unwrap().clone(), done.status)
}

const DIALECTS: [&str; 4] = ["mf", "ibm", "gc", "iso:1985"];

/// Each kind of line which can stand behind the program name or a comment-entry, in each place (`program_headers_sweep.tsv`): what runs,
/// what is told and what stops, with `run`; and `compile`, by `check --for`, and `java`, with Micro Focus, refuse the same.
#[test]
fn every_kind_of_line_behind_the_name_and_a_comment_entry_hrlhlhcpro01u984_hrlhlhpdfx01() {
    struct Cell {
        name: String,
        source: String,
        /// For each of [`DIALECTS`].
        results: Vec<String>,
        shows: &'static str,
    }
    let table = include_str!("program_headers_sweep.tsv").replace('\r', "");
    let rows: Vec<Vec<&str>> = table.lines().filter(|l| !l.starts_with('#')).map(|l| l.split('\t').collect()).collect();
    let kinds: std::collections::BTreeMap<&str, String> = rows.iter().filter(|r| r[0] == "kind").map(|r| (r[1], r[2].replace('|', "\n       "))).collect();
    let mut cells = Vec::new();
    for r in rows.iter().filter(|r| r[0] != "kind") {
        let (behind, place, line) = (r[0], r[1], &kinds[r[2]]);
        let head = match behind {
            "name" => "       PROGRAM-ID. A.",
            "name AUTHOR" => "       PROGRAM-ID. A. AUTHOR. ME.",
            _ => "       PROGRAM-ID. A.\n       AUTHOR. ME.",
        };
        let between = match place {
            "same" => " ",
            "B" => "\n           ",
            "col11" => "\n          ",
            _ => "\n       ",
        };
        // Whether its item is one shows whether the line was read.
        let has_item = line.contains(" X PIC");
        let statement = if has_item { "DISPLAY \"RAN\" X" } else { "DISPLAY \"RAN\"" };
        let source = format!("{head}{between}{line}\n       PROCEDURE DIVISION.\n           {statement}.\n           STOP RUN.\n");
        // An item without a value shows one character, which is not told by the dialects.
        let is_given = line.contains("VALUE");
        let results: Vec<String> = if r.len() == 4 { vec![r[3].into(); 4] } else { r[3..].iter().map(|s| s.to_string()).collect() };
        assert_eq!(results.len(), 4, "{r:?}");
        cells.push(Cell { name: format!("{behind} | {place} | {}", r[2]), source, results, shows: if !has_item { "RAN\n" } else if is_given { "RANX\n" } else { "RAN \n" } });
    }
    assert_eq!((kinds.len(), cells.len()), (72, 72 * 3 * 4));

    let folder = Folder::new("sweep");
    cells.iter().enumerate().for_each(|(i, c)| folder.write(&format!("S{i:04}.cbl"), &c.source));
    let all: Vec<(usize, usize)> = (0..cells.len()).flat_map(|i| (0..4).map(move |d| (i, d))).collect();
    let mut wrong: Vec<String> = parallel::each(&all, || (), |_, &(i, d)| {
        let (c, dialect) = (&cells[i], DIALECTS[d]);
        let done = folder.cobaltite(&["run", "--dialect", dialect, &format!("S{i:04}.cbl")]);
        let done = Done { out: done.out.replace('\0', " "), ..done };
        let (kind, words) = c.results[d].split_once(' ').unwrap_or((&c.results[d], ""));
        let holds = match kind {
            "runs" => (done.status, done.out.as_str(), done.err.as_str()) == (Some(0), c.shows, ""),
            "told" => (done.status, done.out.as_str()) == (Some(0), c.shows) && done.err.lines().count() == 1 && done.err.contains(&format!(": warning: {words} ")) && done.err.contains(" is in the comment behind "),
            "needs-screen" => done.status == Some(3) && done.out.is_empty() && done.err.contains("this needs a screen"),
            "stops" => {
                let words = if words == "TEXT" { "so it ends the comment-entry of AUTHOR, and it is no header" } else { words };
                (done.status, done.out.as_str()) == (Some(1), "") && done.err.contains(words)
            }
            _ => panic!("{kind}"),
        };
        (!holds).then(|| format!("{} | {dialect}: not {}: {:?} {:?} {}", c.name, c.results[d], done.status, done.out, done.err.lines().next().unwrap_or_default()))
    })
    .into_iter()
    .flatten()
    .collect();
    wrong.extend(parallel::each(&(0..cells.len()).collect::<Vec<_>>(), || (), |_, &i| {
        let made = format!("made-{i}");
        // Java has no screen.
        let done = folder.cobaltite(&["java", "--dialect", "mf", "-o", &made, &format!("S{i:04}.cbl")]);
        let expected = Some(i32::from(cells[i].results[0].starts_with("stops") || cells[i].results[0] == "needs-screen"));
        (done.status != expected).then(|| format!("{}: java: {done:?}", cells[i].name))
    }).into_iter().flatten());
    for (d, dialect) in DIALECTS.iter().enumerate() {
        let (found, _) = json(&folder, &["check", "--json", "--for", "run,compile", "--dialect", dialect, "."]);
        for (i, c) in cells.iter().enumerate() {
            let file = format!("S{i:04}.cbl");
            let by: Vec<&Value> = found.iter().filter(|g| g["position"]["file"].as_str().is_some_and(|f| f.ends_with(&file)) && !g["refused_by"].is_null()).map(|g| &g["refused_by"]).collect();
            let is_right = match c.results[d].starts_with("stops") {
                true => !by.is_empty() && by.iter().all(|b| **b == serde_json::json!(["run", "compile"])),
                false => by.is_empty(),
            };
            if !is_right {
                wrong.push(format!("{} | {dialect}: check --for: {by:?}", c.name));
            }
        }
    }
    assert!(wrong.is_empty(), "{} are not as expected\n{}", wrong.len(), wrong.join("\n"));
}

/// STR-396: what is told of a lost header has one ID in every command, is uncertain, and leaves the status 0; the graph has the statements
/// of a program whose header is behind its name.
#[test]
fn a_lost_header_in_every_command_hrlhlhpdfx01() {
    let behind_name = "       PROGRAM-ID. A. THIS IS A COMMENT.\n";
    let commented = format!("      $SET PROGID-COMMENT\n{HEADER}");
    for (k, (source, line, column)) in [(LOST, 2, 20), (behind_name, 1, 23), (&commented, 2, 23)].into_iter().enumerate() {
        let f = Folder::new(&format!("commands-{k}"));
        f.write("a.cbl", source);
        for args in [&["check", "--json"][..], &["check", "--json", "--for", "run,compile,java"], &["lint", "--json"]] {
            let (found, status) = json(&f, &[args, &["--dialect", "mf", "a.cbl"]].concat());
            let own: Vec<&Value> = found.iter().filter(|d| d["id"] == "check.program.lost-header").collect();
            let [one] = own[..] else { panic!("{args:?}: {found:?}") };
            assert_eq!((&one["kind"], &one["severity"], &one["position"]["line"], &one["position"]["column"], status), (&"uncertain".into(), &"warning".into(), &line.into(), &column.into(), Some(0)), "{args:?}");
            assert!(one["refused_by"].is_null(), "{one}");
        }
        let done = f.cobaltite(&["check", "--dialect", "mf", "a.cbl"]);
        assert!(done.status == Some(0) && done.out.contains(&format!("a.cbl:{line}:{column}: uncertain: A has no PROCEDURE DIVISION, so it does nothing: ")), "{done:?}");
        let (told, _) = analyzed(&f);
        let warnings: Vec<&Value> = told.iter().filter(|w| w["id"] == "check.program.lost-header").collect();
        assert!(warnings.len() == 1 && warnings[0]["kind"] == "uncertain", "{told:?}");
    }
    let f = Folder::new("commands-graph");
    f.write("a.cbl", HEADER);
    let (_, graph) = analyzed(&f);
    assert!(graph.lines().filter_map(|l| serde_json::from_str::<Value>(l).ok()).any(|n| n["properties"]["verb"] == "DISPLAY"), "{graph}");
}

/// STR-391: `check` tells it as uncertain for the dialects which need the division, with the words of the refusal.
#[test]
fn check_tells_what_the_other_dialects_refuse_ibm_p117() {
    let f = Folder::new("check-others");
    f.write("a.cbl", LOST);
    for dialect in ["ibm", "gc", "iso:1985"] {
        let done = f.cobaltite(&["check", "--dialect", dialect, "a.cbl"]);
        let told = "a.cbl:2:20: uncertain: A has no PROCEDURE DIVISION: this one is in the comment behind AUTHOR; begin it in area A, columns 8 to 11, on a line of its own";
        assert!(done.status == Some(0) && done.out.lines().filter(|l| *l == told).count() == 1, "{dialect}: {done:?}");
    }
}

/// STR-395: a copybook which was not read can have what the program lacks.
#[test]
fn nothing_is_told_of_a_lost_header_where_a_copybook_was_not_read() {
    let f = Folder::new("not-read");
    f.write("a.cbl", &format!("{LOST}       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       COPY NIX.\n"));
    // The others tell that the division is missing, and not what the comment has to do with it.
    for args in [&["check", "--dialect", "mf"][..], &["run", "--dialect", "mf"], &["lint", "--dialect", "mf"], &["check", "--dialect", "ibm"], &["run", "--dialect", "ibm"]] {
        let done = f.cobaltite(&[args, &["a.cbl"]].concat());
        assert!(!format!("{done:?}").contains("in the comment behind") && format!("{done:?}").contains("NIX"), "{args:?}: {done:?}");
    }
}

/// STR-393 (HRLHLHPDFX01): a program in a source of its own, which is called twice, is told of once.
#[test]
fn a_called_program_in_another_source_is_told_of_once() {
    let f = Folder::new("called");
    f.write("a.cbl", "       PROGRAM-ID. A.\n       PROCEDURE DIVISION.\n           CALL \"B\".\n           CALL \"B\".\n           DISPLAY \"RAN\".\n           STOP RUN.\n");
    f.write("B.cbl", &LOST.replace("PROGRAM-ID. A", "PROGRAM-ID. B"));
    let told = "B.cbl:2:20: warning: B has no PROCEDURE DIVISION, so it does nothing: this one is in the comment behind AUTHOR (HRLHLHPDFX01); begin it in area A, columns 8 to 11, on a line of its own\n";
    let done = f.cobaltite(&["run", "--dialect", "mf", "a.cbl", "B.cbl"]);
    assert_eq!((done.status, &*done.out, &*done.err), (Some(0), "RAN\n", told));
    for (way, out) in [("compile", "made.exe"), ("java", "made")] {
        let mut args = vec![way, "--dialect", "mf", "-o", out];
        if way == "compile" {
            args.extend(native::options().unwrap().iter().map(String::as_str));
        }
        args.extend(["a.cbl", "B.cbl"]);
        let done = f.cobaltite(&args);
        assert_eq!((done.status, &*done.err), (Some(0), told), "{way}");
    }
}

/// STR-397: strict mode tells a header behind the program name which stands outside area A, for the dialects whose pages want it there;
/// FLAG of Micro Focus by the icons of "It may start in area B".
#[test]
fn strict_mode_tells_a_header_outside_area_a_ibm_p55_iso1985_iv43_hrlhlhcpro01u984() {
    let f = Folder::new("strict");
    let comment = "       PROGRAM-ID. A. THIS IS A COMMENT.\n       PROCEDURE DIVISION.\n           STOP RUN.\n";
    let flagged = |flag: &str, source: &str| format!("      $SET FLAG\"{flag}\" FLAGAS\"S\"\n{source}");
    for (source, dialect, place, words) in [
        (HEADER.to_string(), "ibm", "1:23", Some("PROCEDURE: IBM")),
        (HEADER.to_string(), "iso:1985", "1:23", Some("PROCEDURE: ISO standard COBOL")),
        (HEADER.to_string(), "mf", "", None),
        (HEADER.to_string(), "gc", "", None),
        (comment.to_string(), "mf", "1:23", Some("THIS: ")),
        (HEADER.replace(" PROCEDURE", "\n       PROCEDURE"), "ibm", "", None),
        (flagged("OSVS", comment), "mf", "2:23", Some("THIS: ")),
        (flagged("OSVS", HEADER), "mf", "2:23", Some("PROCEDURE: ")),
        (flagged("DOSVS", HEADER), "mf", "2:23", Some("PROCEDURE: ")),
        (flagged("VSC2", HEADER), "mf", "2:23", Some("PROCEDURE: ")),
    ] {
        f.write("a.cbl", &source);
        let done = f.cobaltite(&["check", "--strict", "--dialect", dialect, "a.cbl"]);
        let all = done.out.clone() + &done.err;
        let lines: Vec<&str> = all.lines().filter(|l| l.contains(" does not have ")).collect();
        match words {
            None => assert!(lines.is_empty(), "{dialect}: {all}"),
            Some(words) => {
                let of_header = lines.iter().filter(|l| l.contains(place) && l.contains(words)).count();
                assert!(of_header == 1 && (words == "THIS: " || lines.iter().any(|l| l.contains(" this header outside area A"))), "{source}{dialect}: {all}");
            }
        }
    }
}

/// STR-397: free format has no area A.
#[test]
fn strict_mode_tells_no_header_in_free_format() {
    let f = Folder::new("strict-free");
    f.write("a.cbl", "PROGRAM-ID. A. PROCEDURE DIVISION.\nSTOP RUN.\n");
    for dialect in ["ibm", "iso:1985"] {
        let done = f.cobaltite(&["check", "--strict", "--format", "free", "--dialect", dialect, "a.cbl"]);
        let all = done.out + &done.err;
        assert!(!all.contains("outside area A") && !all.contains("Could not parse"), "{dialect}: {all}");
    }
}

/// STR-410: whether text in area A ends the comment-entry, for each dialect of `--dialect` and without one, with its page.
#[test]
fn where_a_comment_entry_ends_for_each_dialect_acu_p23_ile_p98_tandem_p97() {
    let f = Folder::new("each-dialect");
    f.write("a.cbl", TEXT);
    for (dialect, page) in [
        ("mf", Some(" (HRLHLHPDFX01)")), ("ibm", Some(" (Enterprise COBOL 6.4 Language Reference, p. 117)")), ("ile", Some(" (ILE COBOL Language Reference 7.5, PDF p. 98)")),
        ("gc", Some("")), ("acu", Some(" (ACUCOBOL-GT Reference Manual 8.1.3, PDF p. 23)")), ("rm", Some(" (RM/COBOL Language Reference 12, PDF p. 69)")),
        ("tandem", Some(" (COBOL Manual for TNS/E and TNS/X, PDF p. 97)")), ("iso:1985", Some(" (X3.23-1985, IV-43)")),
        ("iso:2002", None), ("fujitsu", None), ("hitachi", None),
        // The commands follow IBM without a dialect.
        ("", Some(" (Enterprise COBOL 6.4 Language Reference, p. 117)")),
    ] {
        let of: &[&str] = if dialect.is_empty() { &[] } else { &["--dialect", dialect] };
        let done = f.cobaltite(&[&["check", "--format", "fixed"], of, &["a.cbl"]].concat());
        let told = page.map(|p| format!("and it is no header{p}; begin it in column 12"));
        let lines = done.out.lines().filter(|l| l.contains("comment-entry")).count();
        assert!(lines == usize::from(told.is_some()) && told.is_none_or(|t| done.out.contains(&t)) && !done.err.contains("Incomplete parse"), "{dialect}: {done:?}");
    }
}

/// STR-399 (HRLHLHCPRO01U984): `format` puts the header in area A, and the program does the same.
#[test]
fn format_puts_a_header_behind_the_name_in_area_a() {
    let f = Folder::new("format");
    f.write("a.cbl", "       PROGRAM-ID. A.\n           PROCEDURE DIVISION.\n           DISPLAY \"RAN\".\n           STOP RUN.\n");
    let done = f.cobaltite(&["format", "--dialect", "mf", "a.cbl"]);
    let text = std::fs::read_to_string(f.0.join("a.cbl")).unwrap();
    assert!(done.status == Some(0) && text.contains("\n       PROCEDURE DIVISION.\n"), "{done:?}: {text}");
    let done = f.cobaltite(&["run", "--dialect", "mf", "a.cbl"]);
    assert_eq!((done.status, &*done.out, &*done.err), (Some(0), "RAN\n", ""));
}

/// STR-409 (HRLHLHPDFX01): text behind a comment-entry is told with the same words by every command, once.
#[test]
fn text_behind_a_comment_entry_in_every_command_hrlhlhpdfx01() {
    let told = "this line begins in area A, so it ends the comment-entry of AUTHOR, and it is no header (HRLHLHPDFX01); begin it in column 12, or make it a comment line with * in column 7";
    let f = Folder::new("text-commands");
    f.write("a.cbl", TEXT);
    for args in [&["check"][..], &["lint"], &["run"]] {
        let done = f.cobaltite(&[args, &["--dialect", "mf", "a.cbl"]].concat());
        let all = done.out.clone() + &done.err;
        assert_eq!((done.status, all.matches(told).count(), all.contains("Incomplete parse")), (Some(1), 1, false), "{args:?}: {all}");
        assert!(all.lines().any(|l| l.contains("a.cbl:3:8: ") && l.contains(told)), "{args:?}: {all}");
    }
    // What these show lacks the text, so they tell it.
    for command in ["flow", "layout", "uses"] {
        let done = f.cobaltite(&[command, "--dialect", "mf", "a.cbl"]);
        assert_eq!((done.status, &*done.err), (Some(0), &*format!("a.cbl:3:8: problem: {told}\n")), "{command}");
    }
    for args in [&["check", "--json"][..], &["check", "--json", "--for", "run,compile,java"], &["lint", "--json"]] {
        let (found, status) = json(&f, &[args, &["--dialect", "mf", "a.cbl"]].concat());
        let own: Vec<&Value> = found.iter().filter(|d| d["text"].as_str().is_some_and(|t| t.contains("comment-entry"))).collect();
        let [one] = own[..] else { panic!("{args:?}: {found:?}") };
        assert_eq!((&one["id"], &one["kind"], &one["text"], &one["position"]["line"], &one["position"]["column"], status), (&"check.syntax.text-behind-comment".into(), &"problem".into(), &told.into(), &3.into(), &8.into(), Some(1)), "{args:?}");
        assert!(!args.contains(&"--for") || one["refused_by"] == serde_json::json!(["run", "compile", "java"]), "{one}");
    }
    let (all, graph) = analyzed(&f);
    let warnings: Vec<&Value> = all.iter().filter(|w| w["id"] == "check.syntax.text-behind-comment").collect();
    assert!(warnings.len() == 1 && warnings[0]["kind"] == "problem" && warnings[0]["text"] == told, "{all:?}");
    assert!(graph.contains("program:A"), "{graph}");
    // One thing is told of a program: not the header in the comment too.
    f.write("a.cbl", "       PROGRAM-ID. A.\n       AUTHOR. ME. PROCEDURE DIVISION.\n       MAIN-PART.\n           STOP RUN.\n");
    let done = f.cobaltite(&["check", "--dialect", "mf", "a.cbl"]);
    assert!(done.out.lines().count() == 1 && done.out.starts_with("a.cbl:3:8: problem: ") && done.err.is_empty(), "{done:?}");
    f.write("a.cbl", TEXT);
    // It is text which was not read, so the formatter leaves the program alone, and `unknown` lists it.
    let done = f.cobaltite(&["format", "--dialect", "mf", "a.cbl"]);
    assert!(done.status != Some(0) && std::fs::read_to_string(f.0.join("a.cbl")).unwrap() == TEXT, "{done:?}");
    let done = f.cobaltite(&["unknown", "--dialect", "mf", "a.cbl"]);
    assert!(done.out.contains("THIS IS A COMMENT"), "{done:?}");
}

/// STR-425 (HRLHLHPDFX01, HRLHLHARES04, RM p. 69, ACU p. 23, ILE p. 98, NonStop p. 97): `--strict` tells the OPTIONS paragraph on a line
/// of its own in Micro Focus, IBM, ISO 1985, RM/COBOL, ACUCOBOL-GT, NonStop and ILE, and nothing for GnuCOBOL, ISO 2002, Fujitsu and
/// Hitachi; the same in TANDEM format in columns 2 to 5 and 6 to 11 of the next line, and in free format behind the program name on its
/// line and on the next line; with ISO 2002 the AUTHOR is told as metadata outside the dialect; behind AUTHOR in fixed format Fujitsu
/// and Hitachi say nothing.
#[test]
fn strict_mode_tells_the_options_paragraph_in_mf_ibm_and_iso_1985_hrlhlhpdfx01() {
    let f = Folder::new("strict-options");
    let dialects = [
        ("mf", true), ("ibm", true), ("iso:1985", true), ("rm", true), ("acu", true), ("tandem", true), ("ile", true),
        ("gc", false), ("iso:2002", false), ("fujitsu", false), ("hitachi", false),
    ];
    let check = |source: &str, extra: &[&str], place: &str| {
        f.write("a.cbl", source);
        for &(dialect, warn) in &dialects {
            let mut args = vec!["check", "--strict", "--dialect", dialect];
            args.extend_from_slice(extra);
            args.push("a.cbl");
            let done = f.cobaltite(&args);
            let all = done.out.clone() + &done.err;
            let lines: Vec<&str> = all.lines().filter(|l| l.contains("does not have this options paragraph")).collect();
            if warn {
                assert!(lines.len() == 1 && lines[0].contains(&format!(" warning: {place}: OPTIONS:")), "{dialect}: {all}");
            } else {
                assert!(lines.is_empty(), "{dialect}: {all}");
            }
        }
    };
    check("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. A.\n       OPTIONS. ARITHMETIC IS NATIVE.\n       PROCEDURE DIVISION.\n           DISPLAY \"RAN\".\n           STOP RUN.\n", &[], "3:8");
    check(" IDENTIFICATION DIVISION.\n PROGRAM-ID. A.\n OPTIONS. ARITHMETIC IS NATIVE.\n PROCEDURE DIVISION.\n     DISPLAY \"RAN\".\n     STOP RUN.\n", &["--format", "tandem"], "3:2");
    check(" IDENTIFICATION DIVISION.\n PROGRAM-ID. A.\n     OPTIONS. ARITHMETIC IS NATIVE.\n PROCEDURE DIVISION.\n     DISPLAY \"RAN\".\n     STOP RUN.\n", &["--format", "tandem"], "3:6");
    check("PROGRAM-ID. A. OPTIONS. ARITHMETIC IS NATIVE.\nPROCEDURE DIVISION.\nDISPLAY \"RAN\".\nSTOP RUN.\n", &["--format", "free"], "1:16");
    check("PROGRAM-ID. A.\nOPTIONS. ARITHMETIC IS NATIVE.\nPROCEDURE DIVISION.\nDISPLAY \"RAN\".\nSTOP RUN.\n", &["--format", "free"], "2:1");
    let author = "       IDENTIFICATION DIVISION.\n       AUTHOR. ME.\n       OPTIONS. ARITHMETIC IS NATIVE.\n       PROCEDURE DIVISION.\n           DISPLAY \"RAN\".\n           STOP RUN.\n";
    f.write("a.cbl", author);
    let done = f.cobaltite(&["check", "--strict", "--dialect", "iso:2002", "a.cbl"]);
    let all = done.out.clone() + &done.err;
    assert!(all.lines().any(|l| l.contains("does not have this metadata, which 2002 removed")) && !all.contains("does not have this options paragraph") && !all.contains("Incomplete parse"), "{all}");
    // Behind AUTHOR in fixed format Fujitsu and Hitachi keep OPTIONS in the comment-entry: nothing is told.
    for dialect in ["fujitsu", "hitachi"] {
        let done = f.cobaltite(&["check", "--strict", "--dialect", dialect, "a.cbl"]);
        let all = done.out.clone() + &done.err;
        assert!(done.status == Some(0) && !all.contains("options paragraph") && !all.contains("Incomplete parse"), "{dialect}: {all}");
    }
}

/// STR-420 (ACU p. 23, ILE p. 98, NonStop p. 97) and STR-426 (HRLHLHPDFX01): ACUCOBOL-GT, NonStop and ILE have no OPTIONS paragraph, and
/// the line behind AUTHOR is no header there either; in free format the next line behind AUTHOR is refused for Fujitsu and Hitachi too, and
/// the line with `*>` before it runs.
#[test]
fn options_behind_author_is_text_for_acu_nonstop_and_ile_acu_p23_ile_p98_tandem_p97() {
    let f = Folder::new("options-check");
    let source = "       PROGRAM-ID. A.\n       AUTHOR. ME.\n       OPTIONS. ARITHMETIC IS NATIVE.\n       PROCEDURE DIVISION.\n           DISPLAY \"RAN\".\n           STOP RUN.\n";
    f.write("a.cbl", source);
    for (dialect, page) in [
        ("acu", "ACUCOBOL-GT Reference Manual 8.1.3, PDF p. 23"),
        ("tandem", "COBOL Manual for TNS/E and TNS/X, PDF p. 97"),
        ("ile", "ILE COBOL Language Reference 7.5, PDF p. 98"),
    ] {
        let done = f.cobaltite(&["check", "--dialect", dialect, "a.cbl"]);
        assert!(
            done.status == Some(1)
                && done.out.lines().any(|l| {
                    l.contains("a.cbl:3:8: problem: ")
                        && l.contains("this line begins in area A, so it ends the comment-entry of AUTHOR, and it is no header")
                        && l.contains(page)
                }),
            "{dialect}: {done:?}"
        );
    }
    let free = "PROGRAM-ID. A.\nAUTHOR. ME.\nOPTIONS. ARITHMETIC IS NATIVE.\nPROCEDURE DIVISION.\nDISPLAY \"RAN\".\nSTOP RUN.\n";
    f.write("a.cbl", free);
    for dialect in ["acu", "tandem", "ile", "fujitsu", "hitachi"] {
        let done = f.cobaltite(&["check", "--format", "free", "--dialect", dialect, "a.cbl"]);
        assert!(
            done.status == Some(1)
                && done.out.lines().any(|l| {
                    l.contains("a.cbl:3:1: problem: ")
                        && l.contains("in free format the comment-entry of AUTHOR ends with its line, and this line is no header; write *> before it")
                }),
            "{dialect}: {done:?}"
        );
    }
    let comment = free.replace("OPTIONS. ARITHMETIC IS NATIVE.", "*> OPTIONS. ARITHMETIC IS NATIVE.");
    f.write("a.cbl", &comment);
    for dialect in ["acu", "tandem", "ile", "fujitsu", "hitachi"] {
        let done = f.cobaltite(&["check", "--format", "free", "--dialect", dialect, "a.cbl"]);
        assert!(done.status == Some(0) && !done.out.contains("problem") && !done.err.contains("problem"), "{dialect}: {done:?}");
    }
}

/// STR-419 (design/program-structure.md, "Text behind a comment-entry ..."): an OPTIONS paragraph after a text line in area A behind
/// AUTHOR ends the text behind the comment and is read as the OPTIONS paragraph (GnuCOBOL grammar manual, p. 55); `unknown` lists the text
/// of the refused line alone, not the OPTIONS line it would swallow without `optionsParagraphHere` in `anyPart`.
#[test]
fn an_options_paragraph_after_a_text_line_behind_author_is_read_gnucobol_p55() {
    let f = Folder::new("options-limiter");
    f.write("a.cbl", "       PROGRAM-ID. A.\n       AUTHOR. ME.\n       THIS IS A COMMENT.\n       OPTIONS. ARITHMETIC IS NATIVE.\n       PROCEDURE DIVISION.\n           DISPLAY \"RAN\".\n           STOP RUN.\n");
    let done = f.cobaltite(&["check", "--dialect", "gc", "a.cbl"]);
    let told = "this line begins in area A, so it ends the comment-entry of AUTHOR, and it is no header; begin it in column 12, or make it a comment line with * in column 7";
    assert!(done.status == Some(1) && done.out.lines().count() == 1 && done.out.starts_with("a.cbl:3:8: problem: ") && done.out.contains(told) && done.err.is_empty(), "{done:?}");
    let done = f.cobaltite(&["unknown", "--dialect", "gc", "a.cbl"]);
    assert!(done.out.contains("THIS IS A COMMENT"), "{done:?}");
    assert!(!done.out.contains("OPTIONS"), "the OPTIONS paragraph was read as text behind the comment: {}", done.out);
}

/// The warnings of `analyze` for the source, and the text of the graph.
fn analyzed(f: &Folder) -> (Vec<Value>, String) {
    let _ = std::fs::remove_dir_all(f.0.join("graph"));
    f.write("cobaltite.toml", "[project]\nname = \"t\"\nsources = [\".\"]\n\n[source]\nformat = \"fixed\"\ndialect = \"mf\"\n");
    let done = f.cobaltite(&["analyze", "--compress", "none", "-o", "graph"]);
    assert_eq!(done.status, Some(0), "{done:?}");
    let read = |name: &str| std::fs::read_to_string(f.0.join("graph").join(name)).unwrap();
    let manifest: Value = serde_json::from_str(&read("manifest.json")).unwrap();
    (manifest["units"]["a.cbl"]["warnings"].as_array().unwrap_or_else(|| panic!("{manifest}")).clone(), read("graph.ndjson"))
}
