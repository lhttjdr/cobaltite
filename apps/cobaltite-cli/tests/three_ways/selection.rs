//! `COBALTITE_THREE_WAYS=<name>,…`: which programs run, for work on a few of them. A name is one of these, with the folders before it or
//! without them:
//!
//! - `compile.rs`, `giving-part-type-mf.cbl`, `call_cases.txt`: the programs of a file;
//! - `compile.rs::locks_in_compiled_programs`: those of a test. With `*` at its end, those of all tests which begin so;
//! - `compile.rs::locks_in_compiled_programs#38e79c9d`: one program, as the messages of the test name it;
//! - `generated::MF accept*`: generated ones;
//! - `NUM-024`: a case of the tables in `design/cases`: its program in `*_cases.txt`, and those of the tests which its row names;
//! - any other text: the programs whose name or source has it.
//!
//! A name for which there is nothing is an error, and so is a selection in a run of all programs (`COBALTITE_GOLDEN=full`).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use super::ways::Outcome;

/// The variable with the names.
pub const VARIABLE: &str = "COBALTITE_THREE_WAYS";

#[derive(Debug, PartialEq)]
enum Pattern {
    File(String),
    /// `<file>::<test>`.
    Test(String),
    /// The beginning of it.
    Tests(String),
    /// With its hash.
    Program(String),
    /// A program of a row, `IXF-011`, or of a part of it, `IXF-011b`; that of the row takes all parts.
    Case(String),
    Text(String),
}

/// Whether `whole` is `name`, or ends with it after a folder.
fn is_named(whole: &str, name: &str) -> bool {
    whole.strip_suffix(name).is_some_and(|before| before.is_empty() || before.ends_with('/'))
}

/// The row of a program: a row can have more than one, `IXF-011` and `IXF-011b`, `mlt-009` and `mlt-009-lower`.
fn row_of(id: &str) -> &str {
    let number = id.find('-').map_or(id.len(), |i| i + 1);
    let end = id[number..].find(|c: char| !c.is_ascii_digit()).map_or(id.len(), |i| number + i);
    &id[..end]
}

/// A program's name without its hash.
fn place_of(id: &str) -> &str {
    id.split_once('#').map_or(id, |(place, _)| place)
}

impl Pattern {
    fn of(name: &str) -> Pattern {
        let text = name.to_string();
        match name.strip_suffix('*') {
            Some(start) if name.contains("::") => Pattern::Tests(start.to_string()),
            _ if name.contains('#') && [".rs::", ".txt::", ".cbl#"].iter().any(|p| name.contains(p)) => Pattern::Program(text),
            _ if name.contains("::") => Pattern::Test(text),
            _ if [".rs", ".cbl", ".txt"].iter().any(|e| name.ends_with(e)) => Pattern::File(text),
            _ => Pattern::Text(text),
        }
    }

    fn takes(&self, id: &str, sources: &[String]) -> bool {
        let place = place_of(id);
        match self {
            Pattern::File(name) => is_named(place.split_once("::").map_or(place, |(file, _)| file), name),
            Pattern::Test(name) => is_named(place, name),
            Pattern::Tests(start) => place.starts_with(start) || place.contains(&format!("/{start}")),
            Pattern::Program(name) => is_named(id, name),
            Pattern::Case(case) => place.split_once(".txt::").is_some_and(|(_, id)| id.eq_ignore_ascii_case(case) || row_of(id).eq_ignore_ascii_case(case)),
            Pattern::Text(text) => id.contains(text) || sources.iter().any(|s| s.contains(text)),
        }
    }
}

/// The case tables: the tests of each row by its id in capital letters.
pub fn rows(root: &Path) -> BTreeMap<String, Vec<String>> {
    let mut all = BTreeMap::new();
    let files = fs::read_dir(root.join("design/cases")).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "tsv"));
    for file in files {
        let text = fs::read_to_string(file).unwrap();
        let mut lines = text.lines().map(|l| l.split('\t').collect::<Vec<_>>());
        let Some(at) = lines.next().and_then(|head| head.iter().position(|c| *c == "test")) else { continue };
        all.extend(lines.filter(|l| l.len() > at).map(|l| (l[0].to_uppercase(), l[at].split("; ").map(String::from).collect())));
    }
    all
}

/// The programs of a row's tests. `<file>::<test>[<name>.cbl]` is about that program alone.
fn of_row(tests: &[String]) -> impl Iterator<Item = Pattern> + '_ {
    // The test of a table itself has the case in its text.
    let is_of_a_table = |test: &str| test.contains("_cases") || test == "cases_of_the_table" || test == "cases_in_every_way";
    tests.iter().filter(move |t| t.split_once(".rs::").is_some_and(|(_, test)| !is_of_a_table(test))).map(|t| {
        let (test, part) = t.split_once('[').map_or((t.as_str(), ""), |(test, part)| (test, part.trim_end_matches(']')));
        match part.ends_with(".cbl") {
            true => Pattern::File(part.to_string()),
            false => Pattern::Test(test.split(" (").next().unwrap().to_string()),
        }
    })
}

/// A name of the variable, and what it stands for.
struct Name {
    text: String,
    patterns: Vec<Pattern>,
}

pub struct Selection {
    names: Vec<Name>,
}

impl Selection {
    /// `value` is that of the variable. None if it is not set.
    pub fn new(value: Option<&str>, is_full: bool, rows: impl FnOnce() -> BTreeMap<String, Vec<String>>) -> Result<Option<Selection>, String> {
        let Some(value) = value else { return Ok(None) };
        if is_full {
            return Err(format!("{VARIABLE} is set, but COBALTITE_GOLDEN=full runs all programs: unset one of them"));
        }
        let texts: Vec<&str> = value.split(',').map(str::trim).collect();
        if texts.contains(&"") {
            return Err(format!("{VARIABLE}={value} has an empty name"));
        }
        let rows = rows();
        let name = |text: &str| {
            let id = text.to_uppercase();
            let patterns = match rows.get(&id) {
                // The graph has its cases in files, `DFL-001` in `dfl001.cbl`.
                Some(tests) => of_row(tests).chain([Pattern::File(format!("{}.cbl", id.replace('-', "").to_lowercase())), Pattern::Case(id)]).collect(),
                None if row_of(text) != text && rows.contains_key(&row_of(text).to_uppercase()) => vec![Pattern::Case(text.to_string())],
                None => vec![Pattern::of(text)],
            };
            Name { text: text.to_string(), patterns }
        };
        Ok(Some(Selection { names: texts.into_iter().map(name).collect() }))
    }

    /// Whether a program is taken which has these names: the same one can be in more than one test.
    pub fn takes(&self, ids: &[&str], sources: &[String]) -> bool {
        self.names.iter().any(|n| n.takes(ids, sources))
    }

    /// The names for which nothing was taken, each with why. `known`: the tests in which no program is found, and the cases which need
    /// more than their program.
    pub fn missing(&self, taken: &[(Vec<&str>, &[String])], known: &[&str]) -> Missing {
        let mut missing = Missing::default();
        for n in self.names.iter().filter(|n| !taken.iter().any(|(ids, sources)| n.takes(ids, sources))) {
            match known.iter().find(|k| n.takes(&[k], &[])) {
                Some(k) => missing.without.push(format!("{}: nothing to compare in {k}", n.text)),
                None => missing.unknown.push(format!("{VARIABLE}: there is no program for {}", n.text)),
            }
        }
        if taken.is_empty() && missing.unknown.is_empty() {
            missing.unknown.push(format!("{VARIABLE}: no program is selected: {}", missing.without.join("; ")));
        }
        missing
    }
}

impl Name {
    fn takes(&self, ids: &[&str], sources: &[String]) -> bool {
        self.patterns.iter().any(|p| ids.iter().any(|id| p.takes(id, sources)))
    }
}

/// What a selection names and does not get.
#[derive(Default, Debug)]
pub struct Missing {
    /// These are errors.
    pub unknown: Vec<String>,
    /// Those which are there, but have no program: only told.
    pub without: Vec<String>,
}

/// A case of a table with a program in a file of cases. Its own test compares it with what the page tells; here the ways are compared.
#[derive(Debug)]
pub struct TableCase {
    /// `<file>::<id>`.
    pub place: String,
    pub source: String,
    pub dialect: String,
    /// It needs options, files or a description of the input, so only its own test can run it.
    pub needs_more: bool,
    /// What the test of the case knows, which is no finding here: a way which the case marks as wrong or not yet, and the words of messages,
    /// which that test compares with those of the case.
    pub known: Vec<&'static str>,
}

/// The cases of all files of cases in `folder`: each `.txt` which has a case, whatever its name is, so that a new one is not left out.
pub fn table_cases(root: &Path, folder: &Path) -> Vec<TableCase> {
    let mut files: Vec<_> = fs::read_dir(folder).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "txt")).collect();
    files.sort();
    let of = |f: &std::path::PathBuf| {
        let (name, text) = (f.strip_prefix(root).unwrap().display().to_string(), fs::read_to_string(f).unwrap().replace("\r\n", "\n"));
        // Something can stand before the first case.
        match (format!("\n{text}").contains("\n=== "), name.ends_with("_programs.txt")) {
            (true, true) => of_programs(&name, &text),
            (true, false) => of_table(&name, &text),
            (false, _) => Vec::new(),
        }
    };
    files.iter().flat_map(of).collect()
}

/// A program of a table with its divisions, as the tests of the tables write it.
fn whole(source: String) -> String {
    if source.to_lowercase().contains("program-id") {
        return source;
    }
    let (set, rest) = if source.starts_with("$set") { source.split_at(source.find('\n').unwrap() + 1) } else { ("", source.as_str()) };
    format!("{set}identification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n{rest}goback.\n")
}

/// The cases of a file as `evaluate_when_programs.txt` is, whose test tells its form: a title has the id and the dialects, and each of them is
/// a case here.
fn of_programs(file: &str, text: &str) -> Vec<TableCase> {
    let one = |case: &str| {
        let mut lines = case.lines();
        let mut title = lines.next().unwrap().split(' ');
        let id = title.next().unwrap();
        let (mut source, mut known, mut needs_more, mut is_source) = (String::new(), Vec::new(), false, true);
        for line in lines {
            match line.strip_prefix("--- ").map(|part| part.split(' ').next().unwrap()) {
                // `run` with what it does wrong, where Java is right.
                Some("java" | "run") => known.push("java"),
                Some("compiled") => known.push("compiled"),
                Some("waits") => {}
                Some(part) => {
                    is_source = false;
                    needs_more |= part == "input";
                }
                None if is_source => {
                    source += line;
                    source.push('\n');
                }
                None => {}
            }
        }
        known.extend(["compiled errors", "java errors"]);
        let source = whole(source);
        let of = |dialect: &str| TableCase { place: format!("{file}::{id}"), source: source.clone(), dialect: dialect.to_string(), needs_more, known: known.clone() };
        let all: Vec<TableCase> = title.map(of).collect();
        assert!(!all.is_empty(), "{file}: {id} has no dialect");
        all
    };
    format!("\n{text}").split("\n=== ").skip(1).flat_map(one).collect()
}

fn of_table(file: &str, text: &str) -> Vec<TableCase> {
    let one = |case: &str| {
        let mut lines = case.lines();
        let id = lines.next().unwrap().split(' ').next().unwrap();
        let facts: Vec<&str> = lines.next().unwrap().strip_prefix("--- ").unwrap_or_else(|| panic!("{id}: no facts")).split(' ').collect();
        let fact = |name: &str| facts.iter().position(|f| *f == name).map(|i| facts[i + 1]);
        let (mut source, mut dialect, mut is_source) = (String::new(), fact("dialect").unwrap_or("MF"), true);
        let mut needs_more = ["encoding", "format", "sql", "preprocess", "accept", "level"].iter().any(|n| facts.contains(n));
        for line in lines {
            let Some(part) = line.strip_prefix("--- ") else {
                if is_source {
                    source += line;
                    source.push('\n');
                }
                continue;
            };
            is_source = part == "source";
            if let Some(name) = part.strip_prefix("dialect ") {
                (dialect, is_source) = (name, true);
            } else if part.starts_with("edition ") {
                is_source = true;
            }
            needs_more |= ["args", "arguments", "directives", "encoding", "env", "environment", "given", "in", "input", "protected"].contains(&part.split(' ').next().unwrap());
        }
        // The other files of a case.
        needs_more |= source.contains("\n*>file ");
        let source = whole(source);
        let is_right = |way: &str| fact(way).is_none_or(|f| ["yes", "right", "stops"].contains(&f));
        let mut known: Vec<&'static str> = ["compiled", "java"].into_iter().filter(|way| !is_right("run") || !is_right(way)).collect();
        known.extend(["compiled errors", "java errors"]);
        TableCase { place: format!("{file}::{id}"), source, dialect: dialect.to_string(), needs_more: needs_more || dialect.contains('+'), known }
    };
    format!("\n{text}").split("\n=== ").skip(1).map(one).collect()
}

/// An outcome without what the case tells already.
pub fn without_known(mut o: Outcome, known: &[&'static str]) -> Outcome {
    o.differs.retain(|d| !known.iter().any(|k| d.starts_with(k)));
    o.refused.retain(|(way, _)| !known.contains(&way.as_str()));
    o
}

/// The ways of the cases which are taken, by the names of the programs.
pub type Known = BTreeMap<String, Vec<&'static str>>;

#[test]
fn names_of_a_selection() {
    let rows = || BTreeMap::from([
        ("NUM-024".to_string(), vec!["apps/a/tests/arithmetic_cases.rs::arithmetic_cases".to_string()]),
        ("GIV-001".to_string(), vec!["apps/a/tests/compile.rs::all[giving-mf.cbl]".to_string(), "crates/b/tests/calls.rs::given (ignored)".to_string()]),
        ("DFL-001".to_string(), vec!["apps/a/tests/graph_cases.rs::cases_of_the_table".to_string()]),
        ("CALLS-001".to_string(), vec!["apps/a/tests/more_cases.rs::passes".to_string()]),
    ]);
    let programs = [
        "apps/a/tests/calls.rs::given#00000001",
        "crates/b/tests/calls.rs::given#00000002",
        "crates/b/tests/calls.rs::given_twice#00000003",
        "crates/b/tests/more_calls.rs::given#00000004",
        "apps/a/tests/compile/giving-mf.cbl#00000005",
        "apps/a/tests/graph/dfl001.cbl#00000006",
        "apps/a/tests/arithmetic_cases.txt::NUM-024#00000007",
        "generated::MF accept Alone",
        "apps/a/tests/arithmetic_cases.txt::NUM-024b#00000009",
        "apps/a/tests/arithmetic_cases.rs::arithmetic_cases#0000000a",
        "apps/a/tests/more_cases.rs::passes#0000000b",
    ];
    let source = |id: &str| vec![if id.ends_with('5') { "MOVE COMP-5." } else { "MOVE A." }.to_string()];
    let taken = |value: &str| {
        let s = Selection::new(Some(value), false, rows).unwrap().unwrap();
        programs.iter().enumerate().filter(|(_, id)| s.takes(&[id], &source(id))).map(|(i, _)| i + 1).collect::<Vec<_>>()
    };
    for (value, expected) in [
        ("calls.rs", &[1, 2, 3][..]),
        ("crates/b/tests/calls.rs", &[2, 3]),
        ("calls.rs::given", &[1, 2]),
        ("b/tests/calls.rs::given", &[2]),
        ("calls.rs::given*", &[1, 2, 3]),
        ("calls.rs::given#00000002", &[2]),
        ("calls.rs::given#00000001, more_calls.rs", &[1, 4]),
        ("giving-mf.cbl", &[5]),
        ("giving-mf.cbl#00000005", &[5]),
        ("NUM-024", &[7, 9]),
        ("num-024", &[7, 9]),
        ("NUM-024b", &[9]),
        ("arithmetic_cases.rs", &[10]),
        ("CALLS-001", &[11]),
        ("arithmetic_cases.txt", &[7, 9]),
        ("GIV-001", &[2, 5]),
        ("DFL-001", &[6]),
        ("generated::MF accept*", &[8]),
        ("generated::MF accept Alone", &[8]),
        ("COMP-5", &[5]),
        ("NUM-025", &[]),
        ("calls.rs::nothing", &[]),
    ] {
        assert_eq!(taken(value), expected, "{value}");
    }
    // The same program is in two tests, and has the name of the first.
    let s = Selection::new(Some("second.rs::b"), false, rows).unwrap().unwrap();
    assert!(s.takes(&["first.rs::a#1", "second.rs::b#1"], &[]) && !s.takes(&["first.rs::a#1"], &[]));
    assert!(Selection::new(None, true, rows).unwrap().is_none());
    let refused = |value: &str, is_full: bool| Selection::new(Some(value), is_full, rows).err().unwrap();
    assert_eq!(refused("calls.rs", true), "COBALTITE_THREE_WAYS is set, but COBALTITE_GOLDEN=full runs all programs: unset one of them");
    for value in ["", "calls.rs,", " "] {
        assert_eq!(refused(value, false), format!("COBALTITE_THREE_WAYS={value} has an empty name"));
    }
}

#[test]
fn a_name_without_a_program_is_an_error() {
    let missing = |value: &str, taken: &[&str]| {
        let s = Selection::new(Some(value), false, BTreeMap::new).unwrap().unwrap();
        let taken: Vec<(Vec<&str>, &[String])> = taken.iter().map(|id| (vec![*id], &[][..])).collect();
        let m = s.missing(&taken, &["a/empty.rs::none"]);
        (m.unknown, m.without)
    };
    assert_eq!(missing("a.rs", &["x/a.rs::t#1"]), (vec![], vec![]));
    assert_eq!(missing("a.rs,b.rs", &["x/a.rs::t#1"]), (vec!["COBALTITE_THREE_WAYS: there is no program for b.rs".to_string()], vec![]));
    // It is a test without a program: told, and an error only if nothing else is selected.
    let told = "empty.rs: nothing to compare in a/empty.rs::none".to_string();
    assert_eq!(missing("a.rs,empty.rs", &["x/a.rs::t#1"]), (vec![], vec![told.clone()]));
    assert_eq!(missing("empty.rs", &[]), (vec![format!("COBALTITE_THREE_WAYS: no program is selected: {told}")], vec![told]));
}

#[test]
fn programs_of_the_case_tables() {
    let text = "=== NUM-001 MOVE (P)\n--- run right compiled right java refused\n$set trunc\n01 a pic 9.\nprocedure division.\nmove 1 to a\n--- out\n1\n\
                === calls-002 rc: x (P)\n--- status 0 dialect IBM compiled yes java yes\nPROGRAM-ID. M.\n--- out\nA\n--- told-java other\n\
                === calls-252 fi: z (P)\n--- status 0 dialect MF run open compiled yes java yes\nPROGRAM-ID. M.\n*>file s.cbl\nPROGRAM-ID. S.\n--- out\n\
                === FILES-003 f: y (P)\n--- status 0 dialect GC run wrong compiled yes java yes\n--- in f.dat a\n--- source\nprogram-id. M.\n--- out\n";
    let all = of_table("t_cases.txt", text);
    let shown: Vec<_> = all.iter().map(|c| (c.place.as_str(), c.dialect.as_str(), c.needs_more, c.known.clone())).collect();
    assert_eq!(shown, [
        ("t_cases.txt::NUM-001", "MF", false, vec!["java", "compiled errors", "java errors"]),
        ("t_cases.txt::calls-002", "IBM", false, vec!["compiled errors", "java errors"]),
        ("t_cases.txt::calls-252", "MF", true, vec!["compiled", "java", "compiled errors", "java errors"]),
        ("t_cases.txt::FILES-003", "GC", true, vec!["compiled", "java", "compiled errors", "java errors"]),
    ]);
    assert_eq!(all[0].source, "$set trunc\nidentification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n01 a pic 9.\nprocedure division.\nmove 1 to a\ngoback.\n");
    assert_eq!((all[1].source.as_str(), all[3].source.as_str()), ("PROGRAM-ID. M.\n", "program-id. M.\n"));
    let text = "=== WHN-001 MF IBM\n--- java TRUNC\n--- compiled BIT\n$set trunc\n01 a pic 9.\nprocedure division.\nmove 1 to a\n--- told\nx\n--- out\n1\n\
                === WHN-002a GC\n--- waits for y\nprogram-id. M.\n--- input\nformat = 1\n--- out\n";
    let all = of_programs("t_programs.txt", text);
    let shown: Vec<_> = all.iter().map(|c| (c.place.as_str(), c.dialect.as_str(), c.needs_more, c.known.clone())).collect();
    assert_eq!(shown, [
        ("t_programs.txt::WHN-001", "MF", false, vec!["java", "compiled", "compiled errors", "java errors"]),
        ("t_programs.txt::WHN-001", "IBM", false, vec!["java", "compiled", "compiled errors", "java errors"]),
        ("t_programs.txt::WHN-002a", "GC", true, vec!["compiled errors", "java errors"]),
    ]);
    assert_eq!(all[1].source, "$set trunc\nidentification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n01 a pic 9.\nprocedure division.\nmove 1 to a\ngoback.\n");
    assert_eq!(all[2].source, "program-id. M.\n");
    // Each case of the real tables has a row, and so a name which can be selected.
    let root = super::root();
    let rows = rows(&root);
    let real = table_cases(&root, &root.join("apps/cobaltite-cli/tests"));
    let without: BTreeSet<&str> = real.iter().map(|c| c.place.split_once("::").unwrap().1).filter(|id| !rows.contains_key(&id.to_uppercase()) && !rows.contains_key(&row_of(id).to_uppercase())).collect();
    assert!(!real.is_empty() && without.is_empty(), "{without:?}");
    // No file with cases is left out: neither one with another name nor one of another form.
    let files: BTreeSet<&str> = real.iter().map(|c| c.place.split_once("::").unwrap().0.rsplit_once('/').unwrap().1).collect();
    for file in fs::read_dir(root.join("apps/cobaltite-cli/tests")).unwrap().flatten().map(|e| e.file_name().into_string().unwrap()).filter(|f| f.ends_with(".txt")) {
        assert!(files.contains(&*file), "{file} brings no program");
    }
    for file in ["evaluate_when_programs.txt", "file_cases.txt", "floating_moves.txt"] {
        assert!(files.contains(file), "{file}");
    }
    let o = Outcome { differs: vec!["java out".into(), "compiled out".into()], refused: vec![("java".into(), "no".into())], ..Default::default() };
    let left = without_known(o, &["java"]);
    assert_eq!((left.differs, left.refused), (vec!["compiled out".to_string()], vec![]));
}
