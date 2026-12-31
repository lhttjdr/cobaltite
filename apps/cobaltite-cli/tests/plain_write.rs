//! FIL003, `lint.file.plain-write`: a WRITE without ADVANCING in a record sequential file of Micro Focus which other WRITEs write with it
//! (HRLHLHPDFC0E; system-reference-2-54 of COBOL for UNIX 5.0; docs/using/files.md, design/files.md). `check` and `lint` tell it, and no other
//! command. Who is told: `plain_write_cases.txt`, whose programs are those of the rows FILES-1360 to FILES-1377 and FILES-1381 to FILES-1387; a letter after the number tells
//! several of one row apart.
//!
//! A case starts with `=== <id> <what it is>`. The line after it has the dialect and, after `told`, the lines of the WRITEs which are told, or
//! `none`; `n/a` for the ways which its row does not run. `--- level <code>`: the program is looked at in a project, once with this point of behaviour
//! at `refuse` and once at `unguaranteed`, and the same is told. `--- rule <line>`: a line more under `[run.files]` of the rules.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use serde_json::{json, Value};

mod native;
mod parallel;
mod selection;

const RULES: &str = "format = 1\nname = 'unix-mf'\nextends = ['MF']\nplatform = 'unix'\n";

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let f = Folder(PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("plain-write-{name}-{}", std::process::id())));
        let _ = fs::remove_dir_all(&f.0);
        fs::create_dir_all(&f.0).unwrap();
        f
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn cobaltite(folder: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(args).current_dir(folder).stdin(Stdio::null()).output().unwrap()
}

/// All that a command says.
fn said(o: &Output) -> String {
    (String::from_utf8_lossy(&o.stdout) + String::from_utf8_lossy(&o.stderr)).replace("\r\n", "\n")
}

/// The messages with FIL003 in what a command says, as `(line, column, the rest)`.
fn told(said: &str) -> Vec<(usize, usize, String)> {
    let of = |l: &str| {
        let mut parts = l.splitn(4, ':').skip(1);
        let mut number = || parts.next().unwrap().parse().unwrap();
        (number(), number(), parts.next().unwrap().trim().to_string())
    };
    said.lines().filter(|l| l.contains("[FIL003]")).map(of).collect()
}

struct Case {
    id: String,
    title: String,
    dialect: String,
    /// What `run` does with it: `yes`, `refused`, or `n/a` where only the commands which tell it are asked.
    run: String,
    told: Vec<usize>,
    level: Option<String>,
    rule: Option<String>,
    source: String,
}

fn cases() -> Vec<Case> {
    // Read when the test runs: `three_ways` takes the text of include_str! as programs of this test, and those of a table as what they are.
    let text = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/plain_write_cases.txt")).unwrap().replace("\r\n", "\n");
    let of = |case: &str| {
        let (title, rest) = case.split_once('\n').unwrap();
        let (facts, rest) = rest.split_once('\n').unwrap();
        let (before, source) = rest.split_once("--- source\n").unwrap();
        let (dialect, facts) = facts.strip_prefix("--- dialect ").unwrap().split_once(" run ").unwrap();
        let (run, lines) = facts.split_once(" compiled n/a java n/a told ").unwrap();
        assert!(["yes", "refused", "n/a"].contains(&run), "{title}");
        let line = |what: &str| before.lines().find_map(|l| l.strip_prefix(what)).map(str::to_string);
        assert!(before.lines().all(|l| l.starts_with("--- level ") || l.starts_with("--- rule ")), "{title}");
        Case {
            id: title.split(' ').next().unwrap().to_string(),
            title: title.to_string(),
            dialect: dialect.to_string(),
            run: run.to_string(),
            told: if lines == "none" { Vec::new() } else { lines.split(' ').map(|n| n.parse().unwrap()).collect() },
            level: line("--- level "),
            rule: line("--- rule "),
            source: format!("{source}\n"),
        }
    };
    format!("\n{text}").split("\n=== ").skip(1).map(of).collect()
}

/// FILES-1360 to FILES-1377, FILES-1381 to FILES-1387. The exit codes too: a program which was not looked at, 2, tells nothing.
#[test]
fn who_is_told_hrlhlhpdfc0e() {
    let folder = Folder::new("who");
    let cases = selection::selected(cases(), |c| &c.id);
    let wrong: Vec<String> = parallel::each(&cases, || (), |_, case| {
        let here = folder.0.join(&case.id);
        fs::create_dir_all(&here).unwrap();
        fs::write(here.join("p.cbl"), &case.source).unwrap();
        fs::write(here.join("rules.toml"), RULES.to_string() + &case.rule.as_ref().map_or(String::new(), |r| format!("[run.files]\n{r}\n"))).unwrap();
        let mut wrong = Vec::new();
        let mut look = |command: &str, args: &[&str], at: &str| {
            let o = cobaltite(&here, &[&[command], args, &["p.cbl"]].concat());
            let (said, code) = (said(&o), o.status.code());
            let (word, codes): (&str, &[i32]) = match (command, case.told.is_empty()) {
                ("check", _) => ("remark: WRITE of ", &[0]),
                (_, true) => ("", &[0, 1]),
                (_, false) => ("warning: WRITE of ", &[1]),
            };
            let told = told(&said);
            let is_at_write = |(line, column, _): &(usize, usize, String)| case.source.lines().nth(line - 1).is_some_and(|l| l[column - 1..].starts_with("write "));
            let is_right = told.iter().map(|t| t.0).eq(case.told.iter().copied()) && told.iter().all(|t| is_at_write(t) && t.2.starts_with(word));
            if !is_right || !code.is_some_and(|c| codes.contains(&c)) {
                wrong.push(format!("{}\n{command}{at}, exit code {code:?}, not {:?}:\n{said}", case.title, case.told));
            }
        };
        match &case.level {
            Some(point) => {
                for level in ["refuse", "unguaranteed"] {
                    let dialect = case.dialect.replace("MF", "mf").replacen("mf:", "MF:", 1);
                    let project = format!("[project]\nsources = [\".\"]\n\n[source]\ndialect = \"{dialect}\"\nformat = \"free\"\nrules = [\"rules.toml\"]\n\n[unspecified]\nrules = {{ {point} = \"{level}\" }}\n");
                    fs::write(here.join("cobaltite.toml"), project).unwrap();
                    ["check", "lint"].iter().for_each(|command| look(command, &["--project", "."], &format!(" with {point} at {level}")));
                }
            }
            None => {
                let mut args = vec!["--dialect", &case.dialect, "--format", "free"];
                if case.dialect.starts_with("MF") {
                    args.extend(["--rules", "rules.toml"]);
                }
                ["check", "lint"].iter().for_each(|command| look(command, &args, ""));
            }
        }
        wrong
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(wrong.is_empty(), "{} are wrong:\n{}", wrong.len(), wrong.join("\n\n"));
}

/// Each row which names the test above has a program, and each program a row.
#[test]
fn rows_and_programs_are_the_same() {
    let table = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../design/cases/files.tsv")).unwrap();
    let rows: BTreeSet<&str> = table.lines().filter(|l| l.contains("plain_write.rs::who_is_told_hrlhlhpdfc0e")).map(|l| l.split('\t').next().unwrap()).collect();
    let cases = cases();
    let programs: BTreeSet<&str> = cases.iter().map(|c| c.id.trim_end_matches(|c: char| c.is_ascii_lowercase())).collect();
    assert_eq!(rows, programs);
    assert_eq!(rows.len(), 25);
    assert_eq!(cases.iter().map(|c| &c.id).collect::<BTreeSet<_>>().len(), cases.len());
}

/// The program with this ASSIGN and FD, which writes AA, BB and, with a third, CC, each with the phrase of `phrases`.
fn program(assign: &str, description: &str, phrases: &[&str]) -> String {
    let writes: String = phrases.iter().zip(["AA", "BB", "CC"]).map(|(p, text)| format!("move \"{text}\" to r\nwrite r {p}\n")).collect();
    format!(
        "identification division.\nprogram-id. P.\nenvironment division.\ninput-output section.\nfile-control.\nselect f assign to {assign}.\n\
         data division.\nfile section.\nfd f {description}.\n01 r pic x(4).\nworking-storage section.\n01 w pic x(20) value \"o.dat\".\n\
         01 g.\n02 q pic x(20) value \"o.dat\".\nprocedure division.\nopen output f\n{writes}close f\nstop run.\n"
    )
}

/// What each of the commands and programs says, which has to end well, and the files which the program left: with `run`, compiled and in Java.
fn in_the_ways(work: &Path, source: &str) -> Vec<(&'static str, Vec<String>, BTreeMap<String, Vec<u8>>)> {
    let _ = fs::remove_dir_all(work);
    let args = ["--dialect", "MF", "--rules", "../rules.toml", "--format", "free"];
    let folder = |way: &str| {
        let folder = work.join(way);
        fs::create_dir_all(&folder).unwrap();
        fs::write(work.join("p.cbl"), source).unwrap();
        fs::write(work.join("rules.toml"), RULES).unwrap();
        folder
    };
    let well = |o: Output| {
        assert!(o.status.success(), "{:?}\n{}\n{source}", o.status, said(&o));
        said(&o)
    };
    let left = |folder: &Path| {
        let is_made = |n: &str| n.ends_with(".java") || n.ends_with(".class") || n.starts_with("program");
        let files = fs::read_dir(folder).unwrap().flatten().map(|e| (e.file_name().into_string().unwrap(), e.path())).filter(|(n, p)| p.is_file() && !is_made(n));
        files.map(|(n, p)| (n, fs::read(p).unwrap())).collect::<BTreeMap<_, _>>()
    };
    let run = folder("r");
    let mut all = vec![("run", vec![well(cobaltite(&run, &[&["run"], &args[..], &["../p.cbl"]].concat()))], left(&run))];
    match native::options() {
        Err(why) => eprintln!("Skipped: compiled programs: {why}."),
        Ok(options) => {
            let here = folder("c");
            let options: Vec<&str> = options.iter().map(String::as_str).collect();
            let made = well(cobaltite(&here, &[&["compile"], &args[..], &options, &["-o", "program", "../p.cbl"]].concat()));
            let done = well(Command::new(here.join("program")).current_dir(&here).stdin(Stdio::null()).output().unwrap());
            all.push(("compiled", vec![made, done], left(&here)));
        }
    }
    let here = folder("j");
    let made = well(cobaltite(&here, &[&["java"], &args[..], &["-o", ".", "../p.cbl"]].concat()));
    let sources = fs::read_dir(&here).unwrap().flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|n| n.ends_with(".java"));
    well(Command::new("javac").args(["-J-XX:TieredStopAtLevel=1", "-J-XX:+UseSerialGC", "-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", "-d", "."]).args(sources).current_dir(&here).output().expect("javac has to be on the PATH"));
    let done = well(Command::new("java").args(["-XX:-UsePerfData", "-cp", ".", "P"]).current_dir(&here).stdin(Stdio::null()).output().unwrap());
    all.push(("java", vec![made, done], left(&here)));
    all
}

/// What `check` and `lint` tell of FIL003 for the source, the same but for the kind.
fn told_by_both(folder: &Path, source: &str) -> Vec<(usize, String)> {
    fs::write(folder.join("t.cbl"), source).unwrap();
    let of = |command: &str, kind: &str| {
        let o = cobaltite(folder, &[command, "--dialect", "MF", "--format", "free", "t.cbl"]);
        let told: Vec<(usize, String)> = told(&said(&o)).into_iter().map(|(line, _, text)| (line, text.strip_prefix(kind).unwrap_or_else(|| panic!("{text}")).to_string())).collect();
        let is_right = o.status.code() == Some(0) || command == "lint" && o.status.code() == Some(1);
        assert!(is_right, "{command}: {:?}\n{}", o.status, said(&o));
        told
    };
    let told = of("check", "remark: ");
    assert_eq!(told, of("lint", "warning: "));
    told
}

/// FILES-1378: the words, which name LINE ADVANCING FILE only where the source takes it, and each remedy as it stands there, with the bytes it gives in
/// the three ways. HRLHLHPDF209 for LINE ADVANCING FILE.
#[test]
fn the_remedies_of_the_message_hrlhlhpdfc0e_hrlhlhpdf209() {
    let folder = Folder::new("remedies");
    let text = |more: &str| {
        format!(
            "WRITE of r without ADVANCING, while other WRITEs of the file F have it: if the file is on disk, the record area is written alone, without a new \
             line (HRLHLHPDFC0E, system-reference-2-54); to keep the lines apart, write the phrase in every WRITE of the file, all with AFTER or all with \
             BEFORE, as AFTER ADVANCING 1 LINE{more} (docs/using/files.md) [FIL003]"
        )
    };
    let printed = "; for a file which is printed, LINE ADVANCING FILE before the name in ASSIGN gives other bytes";
    // ASSIGN, the FD, whether the text has its last part, and ASSIGN with LINE ADVANCING FILE where it has.
    let all = [
        ("\"o.dat\"", "", Some("line advancing file \"o.dat\"")),
        ("w", "", Some("line advancing file w")),
        ("q of g", "", Some("line advancing file q of g")),
        ("dynamic w", "", Some("dynamic line advancing file w")),
        ("external o-dat", "", Some("external line advancing file o-dat")),
        ("disk \"o.dat\"", "", None),
        ("disk", "", None),
        ("disk from w", "", None),
        ("file \"o.dat\"", "", None),
        ("\"o.dat\"", "external", None),
    ];
    let mut runs: Vec<(String, &[u8])> = Vec::new();
    for (assign, description, printer) in all {
        let source = program(assign, description, &["", "after advancing 1 line", ""]);
        let expected = text(if printer.is_some() { printed } else { "" });
        let lines: Vec<usize> = source.lines().enumerate().filter(|(_, l)| *l == "write r ").map(|(i, _)| i + 1).collect();
        assert_eq!(told_by_both(&folder.0, &source), lines.iter().map(|l| (*l, expected.clone())).collect::<Vec<_>>(), "{assign} {description}");
        runs.push((program(assign, description, &["after advancing 1 line", "after advancing page"]), b"\nAA  \x0cBB  \n"));
        runs.push((program(assign, description, &["before advancing 1 line", "before advancing 1 line"]), b"AA  \nBB  \n"));
        if let Some(printer) = printer {
            runs.push((program(printer, description, &["", "after advancing 1 line", ""]), b"\r\nAA\r\nBB\r\nCC\r"));
        }
    }
    // `run` refuses REEL, before which LINE ADVANCING FILE is not understood.
    let source = program("reel \"o.dat\"", "", &["", "after advancing 1 line"]);
    assert_eq!(told_by_both(&folder.0, &source).into_iter().map(|t| t.1).collect::<Vec<_>>(), [text("")]);
    // Why all have to be the same: BEFORE beside AFTER puts two records on one line.
    runs.push((program("\"o.dat\"", "", &["after advancing 1 line", "before advancing 1 line", "after advancing 1 line"]), b"\nAA  BB  \n\nCC  \n"));
    for (source, _) in &runs {
        assert_eq!(told_by_both(&folder.0, source), [], "{source}");
    }
    let numbered: Vec<(usize, &(String, &[u8]))> = runs.iter().enumerate().collect();
    parallel::each(&numbered, || (), |_, (i, (source, bytes))| {
        for (way, _, files) in in_the_ways(&folder.0.join(i.to_string()), source) {
            let files: Vec<_> = files.values().map(|f| f.escape_ascii().to_string()).collect();
            assert_eq!(files, [bytes.escape_ascii().to_string()], "{way}\n{source}");
        }
    });
}

/// FILES-1379: a program which is told runs in each way as before, and none of the commands and programs says anything of it.
/// FILES-1377, 1381 to 1387: the forms which `check` takes are refused by `run`, but CODE-SET with characters of ASCII.
#[test]
fn only_check_and_lint_tell_it_hrlhlhpdfc0e() {
    let folder = Folder::new("ways");
    let source = program("\"o.dat\"", "", &["", "after advancing 1 line", ""]);
    assert_eq!(told_by_both(&folder.0, &source).len(), 2);
    let all = in_the_ways(&folder.0.join("w"), &source);
    for (way, texts, files) in &all {
        assert!(texts.iter().all(|t| !t.contains("FIL003") && !t.contains("without ADVANCING")), "{way}: {texts:?}");
        let files: Vec<_> = files.iter().map(|(n, f)| (n.as_str(), f.escape_ascii().to_string())).collect();
        assert_eq!(files, [("o.dat", r"AA  \nBB  CC  \n".to_string())], "{way}");
    }
    fs::write(folder.0.join("rules.toml"), RULES).unwrap();
    for case in cases().iter().filter(|c| c.run != "n/a") {
        fs::write(folder.0.join("p.cbl"), &case.source).unwrap();
        let o = cobaltite(&folder.0, &["run", "--dialect", &case.dialect, "--rules", "rules.toml", "--format", "free", "p.cbl"]);
        let said = said(&o);
        let written = fs::remove_file(folder.0.join("o.dat")).is_ok();
        let runs = case.run == "yes";
        assert_eq!((o.status.code(), written), if runs { (Some(0), true) } else { (Some(1), false) }, "{}: {said}", case.title);
        assert!(runs || said.contains("p.cbl:"), "{}: {said}", case.title);
    }
}

/// FML-148: as text and as JSON, turned off in each way, and in a copybook (docs/using/lint.md, docs/using/json.md).
#[test]
fn check_and_lint_tell_it_in_text_and_json_hrlhlhpdfc0e() {
    let folder = Folder::new("json");
    let phrases = ["", "after advancing 1 line"];
    let source = program("\"o.dat\"", "", &phrases);
    let line = source.lines().position(|l| l == "write r ").unwrap() + 1;
    let look = |command: &str, source: &str, args: &[&str]| {
        fs::write(folder.0.join("p.cbl"), source).unwrap();
        let o = cobaltite(&folder.0, &[&[command, "--dialect", "MF", "--format", "free"], args, &["p.cbl"]].concat());
        (o.status.code(), o)
    };
    let found = |o: &Output| {
        let document: Value = serde_json::from_slice(&o.stdout).unwrap_or_else(|e| panic!("{e}: {}", said(o)));
        document["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == json!("FIL003")).cloned().collect::<Vec<_>>()
    };
    for (command, kind, severity, code) in [("check", "remark", "info", 0), ("lint", "lint", "warning", 1)] {
        let (status, o) = look(command, &source, &[]);
        let word = if command == "check" { "remark" } else { "warning" };
        let start = format!("/p.cbl:{line}:1: {word}: WRITE of r without ADVANCING, while other WRITEs of the file F have it: ");
        let ours: Vec<String> = said(&o).lines().filter(|l| l.contains("FIL003")).map(str::to_string).collect();
        assert!(status == Some(code) && ours.len() == 1 && ours[0].contains(&start) && ours[0].ends_with(" [FIL003]"), "{command} {status:?} {ours:?}");
        let (status, o) = look(command, &source, &["--json"]);
        let ours = found(&o);
        assert_eq!((status, ours.len()), (Some(code), 1), "{command}");
        let d = &ours[0];
        assert_eq!((&d["kind"], &d["severity"], &d["name"], &d["group"], &d["source"]), (&json!(kind), &json!(severity), &json!("lint.file.plain-write"), &json!("file"), &json!("MF")), "{d}");
        assert_eq!((&d["position"]["file"], &d["position"]["line"], &d["position"]["column"]), (&json!("p.cbl"), &json!(line), &json!(1)), "{d}");
        // In a copybook: its place there, and that of the COPY.
        fs::write(folder.0.join("plain.cpy"), "\nwrite r\n").unwrap();
        let copied = source.replace("write r \n", "copy \"plain.cpy\".\n");
        assert_ne!(copied, source);
        let (status, o) = look(command, &copied, &["--json", "--preprocess", "-I", "."]);
        let ours = found(&o);
        assert_eq!((status, ours.len()), (Some(code), 1), "{command}: {}", said(&o));
        let at = &ours[0]["position"];
        assert!(at["file"].as_str().unwrap().ends_with("plain.cpy") && at["line"] == json!(2) && at["copy"][0]["line"] == json!(line), "{at}");
    }
    // Turned off for `lint`, which then ends with 0.
    let next = source.replace("write r \n", "*> cobaltite-lint: allow-next FIL003\nwrite r \n");
    let file = format!("*> cobaltite-lint: allow-file FIL003\n{source}");
    for (source, args) in [(&next, &[][..]), (&file, &[]), (&source, &["--rule", "FIL003=off"]), (&source, &["--rule", "lint.file.plain-write=off"])] {
        let (status, o) = look("lint", source, args);
        assert!(status == Some(0) && !said(&o).contains("FIL003"), "{args:?} {status:?} {}", said(&o));
    }
}
