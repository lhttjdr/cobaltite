//! The keys of ACCEPT on the screen of Micro Focus: rows of `design/cases/screens.tsv`, with their programs in `screen_cases.txt`. `run` and the
//! compiled program have to put the same into the items and CURSOR, show the same and tell the same warnings; Java refuses the statement.
//!
//! A program starts with `=== <id of its first row> <name>` and the dialect; `accept` tells `three_ways` that it needs keys. It is followed by its
//! rows, `--- <id> | <keys> | <expected>`: the value for `keys` of the description of the
//! input, and what the last screen has between `X=[` and `]` for each `X=…`, without the spaces at the end. `S=1,4` is the cursor before any key.
//! `W=USC053,USC054` are the warnings, one for each and no other one, `USC053*2` for a point reached twice; without it there is none. `STOPS=USC053` is a run which ends at that point, before anything is put into an item. A fourth part is
//! for `--unspecified`.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

mod native;
mod parallel;
mod selection;

const CASES: &str = include_str!("screen_cases.txt");
const GUIDES: [&str; 3] = ["docs/using/screens.md", "docs/zh/using/screens.md", "docs/ja/using/screens.md"];

struct Case {
    id: String,
    source: &'static str,
    keys: &'static str,
    expected: Vec<(&'static str, &'static str)>,
    level: Option<&'static str>,
}

impl Case {
    fn of(&self, name: &str) -> Option<&'static str> {
        self.expected.iter().find(|(n, _)| *n == name).map(|(_, v)| *v)
    }

    /// The items with what they have, without the warning, the point and CURSOR.
    fn items(&self) -> Vec<(&'static str, &'static str)> {
        self.expected.iter().filter(|(n, _)| !["W", "STOPS", "C", "S"].contains(n)).copied().collect()
    }
}

fn cases() -> Vec<Case> {
    let mut all = Vec::new();
    for program in CASES.split("=== ").skip(1) {
        let program = program.split_once("\n--- dialect MF accept\n").unwrap().1;
        let source = &program[..program.find("--- SCR-").unwrap()];
        for row in program[source.len()..].lines() {
            let parts: Vec<&str> = row.strip_prefix("--- ").unwrap_or_else(|| panic!("{row}")).split(" | ").collect();
            let expected = parts[2].split(';').map(|e| e.split_once('=').unwrap()).collect();
            all.push(Case { id: parts[0].to_string(), source, keys: parts[1], expected, level: parts.get(3).copied() });
        }
    }
    all
}

fn folder(name: &str) -> PathBuf {
    let here = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("screen-cases-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&here);
    fs::create_dir_all(&here).unwrap();
    here
}

fn cobaltite(here: &Path, arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(arguments).current_dir(here).stdin(Stdio::null()).output().unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).replace("\r\n", "\n")
}

fn told(o: &Output) -> String {
    format!("{:?}\n{}\n{}", o.status.code(), text(&o.stdout), text(&o.stderr))
}

/// The lines of the warnings of points of the screen. At `unguaranteed` for every point others are told too.
fn warnings(o: &Output) -> Vec<String> {
    text(&o.stderr).lines().filter(|l| l.contains("warning: USC")).map(str::to_string).collect()
}

/// What is wrong with a run of the case.
fn fault(case: &Case, o: &Output) -> Option<String> {
    let out = text(&o.stdout);
    let (_, last) = out.split_once("--- screen at the end").unwrap_or_default();
    if let Some(point) = case.of("STOPS") {
        let errors = text(&o.stderr);
        let is_right = !o.status.success() && last.is_empty() && errors.contains("not supported: ") && errors.contains(&format!("({point} unspecified.screens."));
        return (!is_right).then(|| "does not stop at the point".into());
    }
    if !o.status.success() {
        return Some("did not end well".into());
    }
    let has: BTreeMap<&str, &str> = last.lines().filter_map(|l| l.trim_start().split_once("=[")).map(|(n, v)| (n, v.trim_end_matches(']').trim_end())).collect();
    if let Some(start) = case.of("S").filter(|s| !out.starts_with(&format!("--- screen for ACCEPT 1, cursor at {s} ---\n"))) {
        return Some(format!("does not start with the cursor at {start}"));
    }
    for (name, value) in case.expected.iter().filter(|(n, _)| !["W", "S"].contains(n)) {
        if has.get(name) != Some(&value.trim_end()) {
            return Some(format!("{name} has {:?}, and has to have {value:?}", has.get(name)));
        }
    }
    let (warnings, points) = (warnings(o), case.of("W").map_or(Vec::new(), |w| w.split(',').collect()));
    let is_of = |line: &str, point: &str| {
        let (code, times) = point.split_once('*').map_or((point, None), |(c, n)| (c, Some(n)));
        line.starts_with(&format!("warning: {code} unspecified.screens.")) && times.is_none_or(|n| line.ends_with(&format!(" (reached {n} times)")))
    };
    let is_right = warnings.len() == points.len() && warnings.iter().zip(&points).all(|(line, point)| is_of(line, point));
    (!is_right).then(|| format!("warns {warnings:?}, and has to warn {points:?}"))
}

/// All rows with a program, by their ids (BKCICIADISS043, HRLHLHPDF50N, HRLHLHPDF50D, HRLHLHPDF50O of Enterprise Developer 7.0; uiadis of Server
/// Express 4.0 SP2).
#[test]
fn screen_cases() {
    let cases = selection::selected(cases(), |c| c.id.as_str());
    let options = native::options();
    if let Err(why) = options {
        eprintln!("Skipped: compiled programs: {why}.");
    }
    // The rows of one program with one level: it is compiled once.
    let mut programs: BTreeMap<(&str, Option<&str>), Vec<&Case>> = BTreeMap::new();
    cases.iter().for_each(|c| programs.entry((c.source, c.level)).or_default().push(c));
    let programs: Vec<_> = programs.into_iter().enumerate().collect();
    let work = folder("all");
    let wrong: Vec<String> = parallel::each(&programs, || (), |_, (n, ((source, level), rows))| {
        let here = work.join(n.to_string());
        fs::create_dir_all(&here).unwrap();
        fs::write(here.join("p.cbl"), source).unwrap();
        let mut language = vec!["--dialect", "MF", "--format", "free"];
        language.extend(level.iter().flat_map(|l| ["--unspecified", *l]));
        let mut wrong = Vec::new();
        let first = &rows[0].id;
        // Java has no screen, and the keys are known only when the program runs, so neither check, lint nor the graph tells anything of them.
        let java = cobaltite(&here, &[&["java"][..], &language, &["-o", "j", "p.cbl"]].concat());
        if java.status.success() || !text(&java.stderr).contains("not supported in Java: ACCEPT on the screen") {
            wrong.push(format!("{first}, java: {}", told(&java)));
        }
        let graph = here.join("graph");
        fs::create_dir_all(&graph).unwrap();
        fs::write(graph.join("p.cbl"), source).unwrap();
        fs::write(graph.join("cobaltite.toml"), "[project]\nsources = [\".\"]\n[source]\nformat = \"free\"\ndialect = \"mf\"\n").unwrap();
        for (folder, command) in [(&here, [&["check"][..], &language, &["p.cbl"]].concat()), (&graph, vec!["lint", "--project", ".", "p.cbl"]), (&graph, vec!["analyze", "--project", ".", "-o", "out"])] {
            let o = cobaltite(folder, &command);
            if !o.status.success() || told(&o).contains("unspecified.screens.") {
                wrong.push(format!("{first}, {command:?}: {}", told(&o)));
            }
        }
        let program = options.ok().map(|native| {
            let native: Vec<&str> = native.iter().map(String::as_str).collect();
            let made = cobaltite(&here, &[&["compile"][..], &language, &native, &["-o", "program", "p.cbl"]].concat());
            assert!(made.status.success(), "{first}, compile: {}", told(&made));
            here.join("program")
        });
        for case in rows {
            let input = here.join(format!("{}.toml", case.id));
            fs::write(&input, format!("format = 1\nkeys = ['{}']\n", case.keys)).unwrap();
            let ran = cobaltite(&here, &[&["run"][..], &language, &["--input", input.to_str().unwrap(), "p.cbl"]].concat());
            wrong.extend(fault(case, &ran).map(|w| format!("{}, {}, run: {w}\n{}", case.id, case.keys, told(&ran))));
            let Some(program) = &program else { continue };
            let compiled = Command::new(program).env("COBALTITE_INPUT", &input).current_dir(&here).stdin(Stdio::null()).output().unwrap();
            wrong.extend(fault(case, &compiled).map(|w| format!("{}, {}, compiled: {w}\n{}", case.id, case.keys, told(&compiled))));
            if (text(&ran.stdout), warnings(&ran), ran.status.success()) != (text(&compiled.stdout), warnings(&compiled), compiled.status.success()) {
                wrong.push(format!("{}, {}: run and the compiled program differ:\n{}\n{}", case.id, case.keys, told(&ran), told(&compiled)));
            }
        }
        wrong
    })
    .concat();
    fs::remove_dir_all(&work).unwrap();
    assert!(wrong.is_empty(), "{} faults in {} cases:\n{}", wrong.len(), cases.len(), wrong.join("\n\n"));
}

/// Each row with a program is in the table with the same keys and items, and the table names this test for no other row.
#[test]
fn the_table_has_the_cases() {
    const TEST: &str = "apps/cobaltite-cli/tests/screen_cases.rs::screen_cases";
    let table = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../design/cases/screens.tsv")).unwrap();
    let rows: BTreeMap<&str, Vec<&str>> = table.lines().skip(1).map(|l| (l.split('\t').next().unwrap(), l.split('\t').collect())).collect();
    let cases = cases();
    for case in &cases {
        let row = rows.get(case.id.as_str()).unwrap_or_else(|| panic!("{} is not in the table", case.id));
        assert!(row[7].split("; ").any(|t| t == TEST), "{}: the table does not name {TEST}", case.id);
        // A few rows are told by those of another one.
        let keys = case.keys.strip_suffix("{Enter}").unwrap_or(case.keys);
        if let Some(rest) = row[1].split_once("; keys `") {
            assert!(rest.1.starts_with(&format!("{keys}`")) || keys.is_empty(), "{}: {keys} are not the keys of {}", case.id, row[1]);
        }
        for (_, value) in case.items().iter().filter(|(_, v)| !v.trim().is_empty() && case.of("STOPS").is_none()) {
            assert!(row[2].contains(&format!("`{value}`")) || row[1].starts_with("the Screen Section of SCR") || row[2].starts_with("runs"), "{}: {value:?} is not in {}", case.id, row[2]);
        }
        assert_eq!(row[2].contains("one warning with USC05"), case.of("W").is_some() && !row[1].starts_with("SCR-"), "{}: {}", case.id, row[2]);
    }
    // Those of all programs together: check, lint and the graph, Java, and the name of Insert in a description.
    let of_all = ["SCR-156", "SCR-157", "SCR-184"];
    let named: Vec<&str> = rows.values().filter(|r| r[7].split("; ").any(|t| t == TEST)).map(|r| r[0]).collect();
    let without: Vec<&str> = named.into_iter().filter(|id| !cases.iter().any(|c| c.id == *id)).collect();
    assert_eq!(without, of_all, "rows which name {TEST} without a program");
}

/// The texts of both warnings and refusals, and where the level comes from: what the project says counts before the default of the point (SCR-141 to
/// SCR-145; HRLHLHPDF50N and BKCICIADISS043 of Enterprise Developer 7.0, uikeyc of Server Express 4.0 SP2).
#[test]
fn what_the_points_tell_hrlhlhpdf50n_bkciciadiss043_uikeyc() {
    let here = folder("told");
    let cases = cases();
    let why = [
        ("SCR-036", "USC053", "end-with-prompt", "behind-last", "the first prompt character marks the end of the field, and typing puts the cursor there", "a key from the end of a partly filled field with PROMPT, as the pages (HRLHLHPDF50N and BKCICIADISS043 of Enterprise Developer 7.0) do not tell whether the cursor is on its last character or behind it"),
        ("SCR-086", "USC054", "cursor-after-undo", "where-it-came-in", "the page has the state when the cursor last moved into the field", "a key after Undo, as the pages (BKCICIADISS043 of Enterprise Developer 7.0, uikeyc of Server Express 4.0 SP2) do not tell where the cursor is then"),
    ];
    for (id, code, name, value, reason, place) in why {
        let case = cases.iter().find(|c| c.id == id).unwrap();
        fs::write(here.join("p.cbl"), case.source).unwrap();
        fs::write(here.join("keys.toml"), format!("format = 1\nkeys = ['{}']\n", case.keys)).unwrap();
        let ways = |levels: &[&str], project: &str| {
            fs::write(here.join("cobaltite.toml"), format!("[project]\nsources = [\".\"]\n[source]\nformat = \"free\"\ndialect = \"mf\"\n{project}")).unwrap();
            let mut all = vec![cobaltite(&here, &[&["run", "--project", "."][..], levels, &["--input", "keys.toml", "p.cbl"]].concat())];
            if let Ok(native) = native::options() {
                let native: Vec<&str> = native.iter().map(String::as_str).collect();
                let made = cobaltite(&here, &[&["compile", "--project", "."][..], levels, &native, &["-o", "program", "p.cbl"]].concat());
                assert!(made.status.success(), "{}", told(&made));
                all.push(Command::new(here.join("program")).env("COBALTITE_INPUT", "keys.toml").current_dir(&here).stdin(Stdio::null()).output().unwrap());
            }
            all
        };
        for (levels, project) in [(&[][..], ""), (&["--unspecified", "unguaranteed"], "[unspecified]\ndefault = \"refuse\"\n")] {
            for o in ways(levels, project) {
                let told_once = warnings(&o);
                assert!(o.status.code() == Some(0) && told_once.len() == 1, "{code}: {}", told(&o));
                assert!(told_once[0].starts_with(&format!("warning: {code} unspecified.screens.{name}, unknown: ")) && told_once[0].ends_with(&format!(": {value} is used, which no manual guarantees ({reason}) (reached 1 times)")), "{}", told_once[0]);
            }
        }
        let of_code = format!("{code}=refuse");
        let in_rules = format!("[unspecified]\nrules = {{ {code} = \"refuse\" }}\n");
        for (levels, project) in [(&["--unspecified", of_code.as_str()][..], ""), (&["--unspecified", "refuse"], ""), (&[], "[unspecified]\ndefault = \"refuse\"\n"), (&[], in_rules.as_str())] {
            for o in ways(levels, project) {
                let errors = text(&o.stderr);
                let has = [format!("not supported: {place} ({code} unspecified.screens.{name}, unknown: "), "(searched: ".into(), format!("--unspecified {code}=<level> accepts it with unguaranteed)")];
                assert!(!o.status.success() && has.iter().all(|h| errors.contains(h)) && !text(&o.stdout).contains("at the end"), "{code} {levels:?} {project}: {}", told(&o));
                assert!(warnings(&o).is_empty(), "{}", told(&o));
            }
        }
    }
    fs::remove_dir_all(&here).unwrap();
}

/// `run --json` lists both points of one run with their level and how often each was reached; with `refuse` the run ends with the code of the first
/// one as `failure.id` (docs/using/json.md; HRLHLHPDF50N of Enterprise Developer 7.0).
#[test]
fn points_in_the_document_of_run_hrlhlhpdf50n() {
    let (here, cases) = (folder("json"), cases());
    let document = |id: &str, level: &[&str]| {
        let case = cases.iter().find(|c| c.id == id).unwrap();
        fs::write(here.join("p.cbl"), case.source).unwrap();
        fs::write(here.join("keys.toml"), format!("format = 1\nkeys = ['{}']\n", case.keys)).unwrap();
        let o = cobaltite(&here, &[&["run", "--json", "--dialect", "MF", "--format", "free", "--input", "keys.toml"][..], level, &["p.cbl"]].concat());
        serde_json::from_slice::<serde_json::Value>(&o.stdout).unwrap_or_else(|e| panic!("{e}: {}", told(&o)))
    };
    let listed = |d: &serde_json::Value| {
        let of = |p: &serde_json::Value| format!("{} {} {} {}", p["id"].as_str().unwrap(), p["name"].as_str().unwrap(), p["level"].as_str().unwrap(), p["count"]);
        d["unspecified"].as_array().unwrap().iter().map(of).collect::<Vec<_>>()
    };
    let (end, undo) = ("USC053 unspecified.screens.end-with-prompt unguaranteed", "USC054 unspecified.screens.cursor-after-undo unguaranteed");
    let both = document("SCR-204", &[]);
    assert_eq!((listed(&both), &both["failure"]), (vec![format!("{end} 1"), format!("{undo} 1")], &serde_json::Value::Null), "{both}");
    assert_eq!(listed(&document("SCR-205", &[])), [format!("{end} 2")]);
    for (level, code, before) in [("refuse", "USC053", vec![]), ("USC053=refuse", "USC053", vec![]), ("USC054=refuse", "USC054", vec![format!("{end} 1")])] {
        let d = document("SCR-204", &["--unspecified", level]);
        assert_eq!((d["failure"]["id"].as_str(), listed(&d)), (Some(code), before), "{d}");
    }
    fs::remove_dir_all(&here).unwrap();
}

/// The guide in each language: its program does what the text says, its message is that of the run, its setting stops it with the text quoted, and
/// each row of its table is one which `screen_cases` runs.
#[test]
fn the_guide_of_the_keys_hrlhlhpdf50n() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let cases = cases();
    for guide in GUIDES {
        let page = fs::read_to_string(root.join(guide)).unwrap().replace("\r\n", "\n");
        let part = &page[page.find("| `G` | `abc{Down}xy{Enter}`").unwrap_or_else(|| panic!("{guide}: no table"))..];
        let rows: Vec<Vec<&str>> = part.lines().take_while(|l| l.starts_with('|')).map(|l| l.trim_matches('|').split(" | ").map(str::trim).collect()).collect();
        assert_eq!(rows.len(), 17, "{guide}");
        for row in rows {
            let keys = row[1].trim_matches('`');
            let now = |c: &Case| {
                let items = c.items();
                let values = items.iter().all(|(name, value)| match (value.trim(), items.len()) {
                    ("", _) => row[3].contains(&format!("{name} ")) && !row[3].contains(&format!("{name} `")),
                    (_, 1) => row[3].starts_with(&format!("`{value}`")),
                    _ => row[3].contains(&format!("{name} `{value}`")),
                });
                values && c.level.is_none() && c.of("W").map_or(!row[3].contains("USC"), |w| row[3].contains(&format!("`{w}`")))
            };
            assert!(cases.iter().any(|c| c.keys == keys && now(c)), "{guide}: no case has {row:?}");
        }
        let block = |start: &str| {
            let from = part.find(start).unwrap_or_else(|| panic!("{guide}: no {start}")) + start.find('\n').unwrap() + 1;
            part[from..from + part[from..].find("```").unwrap()].to_string()
        };
        let here = folder("guide");
        fs::write(here.join("edits.cbl"), block("```cobol\n")).unwrap();
        fs::write(here.join("keys.toml"), block("```toml\nformat")).unwrap();
        let (warning, setting, refusal) = (block("```text\nwarning"), block("```toml\n[unspecified]"), block("```text\nnot supported"));
        let mut commands = vec![vec!["--dialect", "MF"], vec!["--dialect", "MF", "--unspecified", "USC053=refuse"]];
        fs::write(here.join("cobaltite.toml"), format!("[source]\ndialect = \"mf\"\n{setting}")).unwrap();
        commands.push(vec!["--project", "."]);
        for (n, options) in commands.iter().enumerate() {
            let mut all = vec![cobaltite(&here, &[&["run"][..], options, &["--input", "keys.toml", "edits.cbl"]].concat())];
            if let Ok(native) = native::options() {
                let native: Vec<&str> = native.iter().map(String::as_str).collect();
                let made = cobaltite(&here, &[&["compile"][..], options, &native, &["-o", "program", "edits.cbl"]].concat());
                assert!(made.status.success(), "{guide}: {}", told(&made));
                all.push(Command::new(here.join("program")).env("COBALTITE_INPUT", "keys.toml").current_dir(&here).stdin(Stdio::null()).output().unwrap());
            }
            for o in all {
                match n {
                    0 => {
                        assert!(o.status.success() && text(&o.stdout).contains("\nabc\nx\n"), "{guide}: {}", told(&o));
                        assert_eq!(warnings(&o), [warning.trim_end()], "{guide}");
                    }
                    _ => assert!(!o.status.success() && text(&o.stderr).contains(refusal.trim_end()), "{guide}, {options:?}: {}", told(&o)),
                }
            }
        }
        fs::remove_dir_all(&here).unwrap();
    }
}
