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

use super::ways::{self, Outcome};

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
    /// The rules which its own test gives it, where they are not those of `ways.rs` for its dialect.
    pub rules: Option<&'static str>,
    /// What the test of the case knows, which is no finding here: a way which the case marks as wrong or not yet, and the words of messages,
    /// which that test compares with those of the case.
    pub known: Known,
}

/// What the test of a case knows.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Known {
    /// The beginnings of what differs. One which is a way alone is for its refusals too.
    pub differs: Vec<&'static str>,
    /// Its row says that nothing is executed, with the words of the message, which that test looks for in each way.
    pub is_refused: bool,
    /// It says that `run` executes the program.
    pub runs: bool,
    /// And that it shows something, or ends well.
    pub is_seen: bool,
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

/// The rules with which the own test of a case runs it: `call_cases.rs` has addresses of 4 bytes, `file_cases.rs` and `table_cases.rs` say what
/// RM/COBOL leaves to a user, `file_cases.rs` what Hitachi does, and `arithmetic_cases.rs` and `data_cases.rs` give none.
fn rules_of(file: &str, dialect: &str) -> Option<&'static str> {
    match (file.rsplit('/').next().unwrap(), dialect) {
        ("call_cases.txt" | "linkage_part_cases.txt" | "address_cases.txt" | "contained_cases.txt" | "name_letters_cases.txt" | "prototype_cases.txt" | "own_part_cases.txt" | "shared_storage_cases.txt", "MF") => Some(ways::ADDRESS_4),
        ("file_cases.txt" | "table_cases.txt", "RM") => Some(ways::FILES_OF_RM),
        ("file_cases.txt", "HITACHI64") => Some(ways::FILES_OF_HITACHI),
        ("arithmetic_cases.txt" | "data_cases.txt", "MF") => Some(ways::NO_RULES),
        _ => None,
    }
}

/// A program of a table with its divisions, as the tests of the tables write it.
fn whole(source: String) -> String {
    if source.to_lowercase().contains("program-id") {
        return source;
    }
    let (set, rest) = if ["$set", "cbl "].iter().any(|s| source.starts_with(s)) { source.split_at(source.find('\n').unwrap() + 1) } else { ("", source.as_str()) };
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
        let of = |dialect: &str| TableCase { place: format!("{file}::{id}"), source: source.clone(), dialect: dialect.to_string(), needs_more, rules: None, known: Known { differs: known.clone(), ..Default::default() } };
        let all: Vec<TableCase> = title.map(of).collect();
        assert!(!all.is_empty(), "{file}: {id} has no dialect");
        all
    };
    format!("\n{text}").split("\n=== ").skip(1).flat_map(one).collect()
}

fn of_table(file: &str, text: &str) -> Vec<TableCase> {
    let one = |case: &str| {
        let mut lines = case.lines().peekable();
        let id = lines.next().unwrap().split(' ').next().unwrap();
        // `data_cases.txt` and those like it have the options of the commands before the marks.
        let first = lines.next().unwrap();
        let has_options = first.starts_with("--- options ");
        let facts = if has_options { lines.next().unwrap() } else { first };
        let mut facts: Vec<&str> = facts.strip_prefix("--- ").unwrap_or_else(|| panic!("{id}: no facts")).split(' ').collect();
        // `gc_comp5_characters.txt` and those like it have the marks of the ways in a line of their own.
        if let Some(ways) = lines.next_if(|l| l.starts_with("--- ways ")) {
            facts.extend(ways["--- ways ".len()..].split(' '));
        }
        // `debugging_lines_cases.txt`: a program in fixed format for several dialects, and lines of marks before it. Its own test compares the ways.
        let has_dialects = facts[0] == "dialects";
        while has_dialects && lines.next_if(|l| l.starts_with("--- ")).is_some() {}
        let fact = |name: &str| facts.iter().position(|f| *f == name).map(|i| facts[i + 1]);
        let (mut source, mut dialect, mut is_source) = (String::new(), fact("dialect").unwrap_or("MF"), true);
        // The part where a line stands: `is_refused` needs one of `told`, and none of `out`.
        let (mut part_of, mut has_words, mut has_output) = ("", false, false);
        // Where no page settles it, the words are in this part.
        let (mut is_unsettled, mut is_behind_source, mut is_told) = (false, false, false);
        let mut needs_more = has_options || has_dialects || ["encoding", "format", "sql", "preprocess", "precompiler", "accept", "level", "unspecified"].iter().any(|n| facts.contains(n));
        // The words of what is not yet done (`not_yet/mod.rs`) and of a warning stand before the source, and end no part.
        for line in lines.filter(|l| !["--- not yet ", "--- warned "].iter().any(|w| l.starts_with(w))) {
            let Some(part) = line.strip_prefix("--- ") else {
                if is_source {
                    source += line;
                    source.push('\n');
                }
                has_words |= part_of == "told" && !line.trim().is_empty();
                has_output |= part_of == "out" && !line.is_empty();
                is_unsettled |= part_of == "unsettled" && !line.trim().is_empty();
                continue;
            };
            part_of = part;
            is_told |= part.starts_with("told ");
            is_source = part == "source";
            if let Some(name) = part.strip_prefix("dialect ") {
                (dialect, is_source) = (name, true);
            } else if part.starts_with("edition ") {
                is_source = true;
            }
            let word = part.split(' ').next().unwrap();
            needs_more |= ["args", "arguments", "directives", "encoding", "env", "environment", "given", "in", "input", "platform", "preprocess", "protected", "release", "unspecified"].contains(&word);
            // Where the line of the marks has a status, the case is what the program does with this level; else it is run without it first.
            needs_more |= word == "unguaranteed" && fact("status").is_some();
            // Beside the source; behind the output it is a file which has to be there afterwards.
            needs_more |= word == "file" && !is_behind_source;
            is_behind_source |= part == "out";
        }
        // The other files of a case.
        needs_more |= source.contains("\n*>file ");
        // Read as Shift_JIS by its own test.
        needs_more |= file.ends_with("strings_cases.txt") && source.starts_with("$set dbcs");
        // Only the tables without a status write a program without its divisions; in the others it is one which has none.
        let source = if fact("status").is_none() { whole(source) } else { source };
        let is_right = |way: &str| fact(way).is_none_or(|f| ["yes", "right", "stops"].contains(&f));
        let mut known: Vec<&'static str> = ["compiled", "java"].into_iter().filter(|way| !is_right("run") || !is_right(way)).collect();
        known.extend(["compiled errors", "java errors"]);
        // The program is made, and its run stops where the others go on: it is not that this way refuses it, or has no end. What it shows
        // before that is compared by the own test of the case. `run` is what the others are compared with.
        let stops = |way: &str| fact(way) == Some("stops");
        let ways = [("compiled", "compiled status", "compiled out"), ("java", "java status", "java out")];
        for (_, status, out) in ways.into_iter().filter(|(way, ..)| stops(way) || stops("run")) {
            known.push(status);
            // Where the case stops too, a way which stops before that ends with the same status.
            known.extend((fact("status") == Some("stops")).then_some(out));
        }
        // A refusal can have its status in the case, 1.
        let is_stopped = fact("status").map_or(has_words || is_unsettled, |s| s == "stops" || s != "0" && (has_words || is_told));
        let runs = is_right("run") && (has_output || !is_stopped);
        // One which stops, not yet, can do so at once.
        let is_seen = runs && fact("run") != Some("stops") && (has_output || fact("status").is_none_or(|s| s == "0"));
        let known = Known { differs: known, is_refused: fact("status") == Some("stops") && has_words && !has_output, runs, is_seen };
        TableCase { place: format!("{file}::{id}"), source, dialect: dialect.to_string(), needs_more: needs_more || dialect.contains('+'), rules: rules_of(file, dialect), known }
    };
    format!("\n{text}").split("\n=== ").skip(1).map(one).collect()
}

/// An outcome without what the case tells already.
pub fn without_known(mut o: Outcome, known: &Known) -> Outcome {
    o.differs.retain(|d| !known.differs.iter().any(|k| d.starts_with(k)));
    o.refused.retain(|(way, _)| !known.differs.contains(&way.as_str()));
    // `run` can find when it starts what `compile` and `java` find before; then the messages and the status are those of other commands.
    if known.is_refused && o.silent.iter().any(|way| way == "run") {
        o.refused.clear();
        let silent = std::mem::take(&mut o.silent);
        o.differs.retain(|d| !silent.iter().any(|way| [" status", " status+errors"].iter().any(|what| d.strip_prefix(way.as_str()) == Some(what))));
        o.silent = silent;
    }
    // Nothing would be compared: the case needs something which it did not get here, or `run` does not do what the case has.
    if known.runs && o.not_run || known.is_seen && o.silent.iter().any(|way| way == "run") {
        o.differs.push(REFUSED.to_string());
    }
    o
}

/// What is wrong with a case which says that `run` executes its program, where `run` does not.
const REFUSED: &str = "run refuses what its case runs";

/// What is known of the cases which are taken, by the names of the programs.
pub type KnownOf = BTreeMap<String, Known>;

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
    let shown: Vec<_> = all.iter().map(|c| (c.place.as_str(), c.dialect.as_str(), c.needs_more, c.known.differs.clone())).collect();
    assert_eq!(shown, [
        ("t_cases.txt::NUM-001", "MF", false, vec!["java", "compiled errors", "java errors"]),
        ("t_cases.txt::calls-002", "IBM", false, vec!["compiled errors", "java errors"]),
        ("t_cases.txt::calls-252", "MF", true, vec!["compiled", "java", "compiled errors", "java errors"]),
        ("t_cases.txt::FILES-003", "GC", true, vec!["compiled", "java", "compiled errors", "java errors"]),
    ]);
    assert_eq!(all[0].source, "$set trunc\nidentification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n01 a pic 9.\nprocedure division.\nmove 1 to a\ngoback.\n");
    assert_eq!((all[1].source.as_str(), all[3].source.as_str()), ("PROGRAM-ID. M.\n", "program-id. M.\n"));
    let text = "=== A-1 x (P)\n--- status 0 dialect MF compiled stops java no\n--- not yet (compiled) no address\n--- not yet (java) not there\nPROGRAM-ID. M.\n--- out\n1\n";
    assert_eq!(of_table("t_cases.txt", text)[0].source, "PROGRAM-ID. M.\n");
    let text = "=== A-1 x (P)\n--- options --dialect ibm\n--- status stops run yes compiled yes java stops check yes graph n/a\n--- warned ADDRESS\nPROGRAM-ID. M.\n--- out\n--- told\nx y\n";
    let case = &of_table("t_cases.txt", text)[0];
    assert_eq!((case.source.as_str(), case.needs_more, case.known.is_refused), ("PROGRAM-ID. M.\n", true, true));
    let text = "=== GCX-1 \n--- dialect GC\n--- ways run right compiled right java refused\n01 a pic 9.\nprocedure division.\nmove 1 to a\n--- out\n1\n";
    let case = &of_table("t_cases.txt", text)[0];
    assert_eq!((case.dialect.as_str(), case.needs_more, case.known.runs, case.known.differs.clone()), ("GC", false, true, vec!["java", "compiled errors", "java errors"]));
    assert!(case.source.contains("move 1 to a\n"));
    let text = "=== DBL-1 x (P)\n--- dialects MF IBM\n--- options --preprocess\n--- status 0\n       PROGRAM-ID. M.\n--- out\n--- check\n";
    let case = &of_table("t_cases.txt", text)[0];
    assert_eq!((case.source.as_str(), case.needs_more), ("       PROGRAM-ID. M.\n", true));
    // What a case needs besides its source and its dialect.
    let needs = |facts: &str, rest: &str| of_table("t_cases.txt", &format!("=== A-1 x (P)\n--- {facts}\n{rest}")).remove(0).needs_more;
    for (facts, rest) in [
        ("status 0 dialect MF java yes unspecified UCA078", "program-id. M.\n--- out\n"),
        ("status 0 java yes precompiler x", "program-id. M.\n--- out\n"),
        ("status 0 java yes", "--- unguaranteed UFI042\n--- source\nprogram-id. M.\n--- out\n"),
        ("status 0 java yes", "--- platform windows\n--- source\nprogram-id. M.\n--- out\n"),
        ("status 0 java yes", "program-id. M.\n--- release VC-3.0\n--- out\n"),
        ("status 0 java yes", "program-id. M.\n--- unspecified UDI007=unguaranteed\n--- out\n"),
        ("status 0 java yes", "program-id. M.\n--- preprocess\n--- out\n"),
        ("status 0 java yes", "program-id. M.\n--- file c.cpy\n01 a pic x.\n--- out\n"),
    ] {
        assert!(needs(facts, rest), "{facts} {rest}");
    }
    assert!(!needs("status 0 java yes", "--- source\nprogram-id. M.\n--- out\n--- file f.dat a\n"), "a file which is there afterwards");
    assert!(!needs("run right java right", "program-id. M.\n--- told\nURR061\n--- unguaranteed URR061\n1\n"), "it is run without the level first");
    let text = "=== WHN-001 MF IBM\n--- java TRUNC\n--- compiled BIT\n$set trunc\n01 a pic 9.\nprocedure division.\nmove 1 to a\n--- told\nx\n--- out\n1\n\
                === WHN-002a GC\n--- waits for y\nprogram-id. M.\n--- input\nformat = 1\n--- out\n";
    let all = of_programs("t_programs.txt", text);
    let shown: Vec<_> = all.iter().map(|c| (c.place.as_str(), c.dialect.as_str(), c.needs_more, c.known.differs.clone())).collect();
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
    let empty: Vec<&str> = real.iter().filter(|c| c.source.trim().is_empty() || c.source == whole(String::new())).map(|c| c.place.as_str()).collect();
    assert!(empty.is_empty(), "nothing is compared for a case without its program: {empty:?}");
    // No file with cases is left out: neither one with another name nor one of another form.
    let files: BTreeSet<&str> = real.iter().map(|c| c.place.split_once("::").unwrap().0.rsplit_once('/').unwrap().1).collect();
    for file in fs::read_dir(root.join("apps/cobaltite-cli/tests")).unwrap().flatten().map(|e| e.file_name().into_string().unwrap()).filter(|f| f.ends_with(".txt")) {
        assert!(files.contains(&*file), "{file} brings no program");
    }
    for file in ["evaluate_when_programs.txt", "file_cases.txt", "floating_moves.txt"] {
        assert!(files.contains(file), "{file}");
    }
}

/// A case which its row says is refused, or stops in one way, needs no line in the tables; one which says `yes` and differs stays wrong.
#[test]
fn what_a_case_tells_is_no_finding() {
    let case = |facts: &str, rest: &str| of_table("t_cases.txt", &format!("=== A-1 x (P)\n--- {facts}\nprogram-id. M.\n{rest}")).remove(0).known;
    let outcome = |differs: &[&str], refused: &[&str], silent: &[&str]| Outcome {
        differs: differs.iter().map(|d| d.to_string()).collect(),
        refused: refused.iter().map(|way| (way.to_string(), "no".to_string())).collect(),
        silent: silent.iter().map(|way| way.to_string()).collect(),
        ..Default::default()
    };
    let left = |known: &Known, o: Outcome| {
        let o = without_known(o, known);
        o.differs.into_iter().chain(o.refused.into_iter().map(|(way, _)| format!("{way} refuses"))).collect::<Vec<_>>()
    };
    let none: [&str; 0] = [];
    let all = ["run", "compiled", "java"];

    // PGA-029: `run` stops at once, and the other two are not made.
    let stops = case("status stops run yes compiled yes java yes", "--- out\n--- told\nthere are several\n");
    assert_eq!(left(&stops, outcome(&[], &["compiled", "java"], &all)), none);
    assert_eq!(left(&stops, outcome(&["java status+errors", "compiled status"], &[], &all)), none);
    assert_eq!(left(&stops, outcome(&[], &["compiled", "java"], &all[1..])), ["compiled refuses", "java refuses"], "run does not refuse it");
    assert_eq!(left(&stops, outcome(&["java status+errors"], &["compiled"], &all[..2])), ["java status+errors"], "Java executes it");
    for d in ["java files", "java status+files", "java panics", "java no end", "java not made", "java takes what run refuses", "run panics"] {
        assert_eq!(left(&stops, outcome(&[d], &[], &all)), [d]);
    }
    // The words are not in the case, or something is shown first, or it runs: then `run` is wrong too.
    assert_eq!(left(&case("status stops java yes", "--- out\n"), outcome(&["java status"], &["compiled"], &all)), ["java status", "compiled refuses"]);
    for (facts, rest) in [("status stops java yes", "--- out\nA\n--- told\nx y\n"), ("status 0 java yes", "--- out\n--- told\nx y\n")] {
        assert_eq!(left(&case(facts, rest), outcome(&["java status"], &["compiled"], &all)), ["java status", REFUSED, "compiled refuses"], "{facts} {rest}");
    }

    // mlf-087-item: Java stops in the middle.
    let java = case("status 0 dialect MF compiled yes java stops", "--- out\nA\nB\n--- java out\nA\n--- java\nnot yet\n");
    assert_eq!(left(&java, outcome(&["java status+out+errors"], &[], &["java"])), none);
    assert_eq!(left(&java, outcome(&["java status+out+errors+files"], &[], &["java"])), none);
    for d in ["java out", "java panics", "java no end", "java not made", "compiled status+out+errors"] {
        assert_eq!(left(&java, outcome(&[d], &[], &[])), [d]);
    }
    assert_eq!(left(&java, outcome(&[], &["java", "compiled"], &[])), ["java refuses", "compiled refuses"]);

    // shs-061-mf: the compiled program stops in the middle; and where `run` does, both others go on.
    let compiled = case("status 0 dialect MF compiled stops java yes", "--- out\nA\nB\n");
    assert_eq!(left(&compiled, outcome(&["compiled status+out+errors", "compiled status+out+errors+files"], &[], &["compiled"])), none);
    for d in ["compiled out", "compiled panics", "compiled no end", "compiled not made", "java status+out+errors"] {
        assert_eq!(left(&compiled, outcome(&[d], &[], &[])), [d]);
    }
    assert_eq!(left(&compiled, outcome(&[], &["java", "compiled"], &[])), ["java refuses", "compiled refuses"]);
    // table-449: `run` stops too, later.
    let both = case("status stops dialect MF compiled yes java stops", "--- out\nA\n--- told\nx y\n");
    assert_eq!(left(&both, outcome(&["java out+errors", "compiled out+errors", "java files"], &[], &["java"])), ["compiled out+errors", "java files"]);
    let run = case("status 0 dialect MF run stops compiled yes java yes", "--- out\nA\nB\n");
    assert_eq!(left(&run, outcome(&["compiled status+out+errors", "java status+out+errors"], &[], &["run"])), none);
    assert_eq!(left(&run, outcome(&["compiled out", "java panics"], &["java"], &["run"])), ["compiled out", "java panics", "java refuses"]);

    // `run` refuses a program which its case runs, so nothing would be compared; also where `compile` and `java` are marked.
    let not_run = |silent: &[&str]| Outcome { not_run: true, ..outcome(&[], &[], silent) };
    for (facts, rest) in [("status 0 run yes java yes", "--- out\n"), ("status 8 java yes", "--- out\n"), ("status stops java yes", "--- out\nA\n--- told\nx y\n"), ("run right java right", "--- out\nA\n"), ("status 0 compiled no java no", "--- out\nA\n")] {
        assert_eq!(left(&case(facts, rest), not_run(&[])), [REFUSED], "{facts}");
    }
    for facts in ["status 0 compiled no java no", "status stops compiled no java no"] {
        assert_eq!(left(&case(facts, "--- out\nA\n"), outcome(&[], &["compiled", "java"], &all)), [REFUSED], "{facts}: with other messages than those of compile");
    }
    for (facts, rest) in [("status stops java yes", "--- out\n--- told\nx y\n"), ("status 0 run no java yes", "--- out\nA\n"), ("run right java right", "--- told\nx y\n"), ("run right java right", "--- unsettled\nx y\n"), ("status 1 java yes", "--- out\n--- told UAR001\n")] {
        assert_eq!(left(&case(facts, rest), not_run(&["run"])), none, "{facts} {rest}");
    }
    assert_eq!(left(&case("status 8 java yes", "--- out\n"), outcome(&[], &[], &all)), none, "it ends with an error and shows nothing, as the case has it");

    let yes = case("status 0 dialect MF compiled yes java yes", "--- out\nA\n");
    assert_eq!(left(&yes, outcome(&["java status+out+errors", "compiled out"], &["java"], &[])), ["java status+out+errors", "compiled out", "java refuses"]);
    let no = case("status 0 dialect MF compiled yes java no", "--- out\nA\n");
    assert_eq!(left(&no, outcome(&["java out", "compiled out"], &["java"], &[])), ["compiled out"]);
}
