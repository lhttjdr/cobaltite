//! Files of one run of Micro Focus: status of each statement, declaratives, record lengths, line sequential files, keys, LINAGE and
//! names. Every row of `design/cases/files.tsv` which names this test has its program in `file_cases.txt`, with the page it rests on, and runs here with
//! `run`, compiled and translated to Java. Compared are the output, the status of the process, what the run tells and the files,
//! which have to have the same bytes in the three ways. The programs of `indexed_cases.txt` are the same for the rows of
//! `design/cases/indexed-file-format.tsv` which name this test; a letter after the number tells several of one row apart. Those of
//! `checks_cases.txt` are for `design/cases/checks-of-operations.tsv`, those of `one_path_cases.txt` for `design/cases/files-between-runs.tsv`.
//!
//! A case starts with `=== <id> <name>: <what it is> (<page>)`. The line after it has the status (`stops`: any but that of a program
//! which ended well; `any`: no page settles what happens, only the three ways are compared with each other), the dialect, and for
//! `run`, `compiled` and `java`: `yes`, `no` (refused there, not yet, with the words of `--- not yet`: `not_yet/mod.rs`), `read` (not run that way: another row tells what it does) or
//! `stops` (the same, but it is refused when the program runs) or
//! `wrong` (a known defect, `defect` in the table). A case which
//! is `wrong` is run too: one which holds fails the test, so who corrects the defect writes `yes` and `ok`.
//! `--- in <name> <text>` is a file which is there before, `--- protected <name> <text>` one which may only be read, `--- env <name>
//! <text>` a variable of the environment, `--- platform windows` the rules of Windows instead of UNIX, `--- file <name> <text>` a file which has to be there afterwards, `--- told <text>` what the
//! run says on its error output, `--- told nothing` that it gives no warning, `--- missing <name>` a file which must not be there, `--- input <name>` the file with the description of the input, `--- args <arguments>` more arguments for `cobaltite`, `--- unguaranteed <code>` a point of
//! behaviour no manual settles which is accepted so. \\, \n, \r, \t, \0 and \x with two hexadecimal
//! digits, up to \x7f, are written so in the texts and the names of files, a space in a name as \x20.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

mod native;
mod not_yet;
mod only;
mod parallel;
mod selection;

use not_yet::NotYet;

/// With `--- platform windows` before the source, a case has these.
const RULES_OF_WINDOWS: &str = "format = 1\nname = 'windows-mf'\nextends = ['MF']\nplatform = 'windows'\n";

const RULES: &str = "format = 1\nname = 'unix-mf'\nextends = ['MF']\nplatform = 'unix'\n";
/// The rules of RM/COBOL have none for these questions of files, which a user has to answer.
const FILES_OF_RM: &str = "format = 1\nname = 'files-rm'\nextends = ['RM']\nplatform = 'unix'\n[run.files]\nassigned-name = 'item-or-name'\n\
    length-of-record = 'micro-focus'\nrest-of-area = 'spaces'\nstatus = 'ibm'\nrecord-contains = 'fixed'\n";

struct Case {
    title: String,
    status: String,
    dialect: String,
    run: String,
    compiled: String,
    java: String,
    args: Vec<String>,
    source: String,
    out: String,
    told: Option<String>,
    /// No warning is given.
    tells_nothing: bool,
    before: Vec<(String, String)>,
    protected: Vec<(String, String)>,
    variables: Vec<(String, String)>,
    /// The points of behaviour no manual settles which are accepted with `unguaranteed`.
    accepted: Vec<String>,
    is_on_windows: bool,
    /// The file with the description of the input.
    input: Option<String>,
    after: Vec<(String, String)>,
    missing: Vec<String>,
}

/// The name and the contents of a file, from `<name> <text>`.
fn file(line: &str) -> (String, String) {
    let (name, text) = line.split_once(' ').unwrap_or((line, ""));
    (unescaped(name), unescaped(text))
}

fn unescaped(text: &str) -> String {
    let mut out = String::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        out.push(match c {
            '\\' => match chars.next().unwrap() {
                'n' => '\n',
                'r' => '\r',
                't' => '\t',
                '0' => '\0',
                'x' => {
                    let digits: String = chars.by_ref().take(2).collect();
                    char::from(u8::from_str_radix(&digits, 16).ok().filter(u8::is_ascii).unwrap())
                }
                other => other,
            },
            other => other,
        });
    }
    out
}

/// Those of `tests/<name>`.
fn cases(name: &str) -> Vec<Case> {
    let text = not_yet::cases_of(name);
    let mut all = Vec::new();
    for case in text.split("=== ").skip(1) {
        let (title, rest) = case.split_once('\n').unwrap();
        let (facts, rest) = rest.split_once('\n').unwrap();
        let facts: Vec<&str> = facts.strip_prefix("--- ").unwrap().split(' ').collect();
        let fact = |name: &str| facts[facts.iter().position(|f| *f == name).unwrap_or_else(|| panic!("{title}: no {name}")) + 1].to_string();
        let (before, rest) = rest.split_once("--- source\n").unwrap();
        let (source, rest) = rest.split_once("--- out\n").unwrap();
        let facts = |what: &str| before.lines().filter_map(|l| l.strip_prefix(what)).map(file).collect::<Vec<_>>();
        assert!(before.lines().all(|l| ["--- in ", "--- protected ", "--- env ", "--- args ", "--- unguaranteed ", "--- input ", "--- platform windows"].iter().any(|p| l.starts_with(p))), "{title}");
        let mut case = Case {
            title: title.to_string(),
            status: fact("status"),
            dialect: fact("dialect"),
            run: fact("run"),
            compiled: fact("compiled"),
            java: fact("java"),
            args: before.lines().filter_map(|l| l.strip_prefix("--- args ")).flat_map(|l| l.split(' ')).map(str::to_string).collect(),
            source: source.to_string(),
            out: String::new(),
            told: None,
            tells_nothing: false,
            before: facts("--- in "),
            protected: facts("--- protected "),
            variables: facts("--- env "),
            accepted: before.lines().filter_map(|l| l.strip_prefix("--- unguaranteed ")).map(|c| format!("{c}=unguaranteed")).collect(),
            is_on_windows: before.lines().any(|l| l == "--- platform windows"),
            input: before.lines().find_map(|l| l.strip_prefix("--- input ")).map(str::to_string),
            after: Vec::new(),
            missing: Vec::new(),
        };
        for line in rest.lines() {
            if line == "--- told nothing" {
                case.tells_nothing = true;
            } else if let Some(told) = line.strip_prefix("--- told ") {
                case.told = Some(told.to_string());
            } else if let Some(after) = line.strip_prefix("--- file ") {
                case.after.push(file(after));
            } else if let Some(name) = line.strip_prefix("--- missing ") {
                case.missing.push(unescaped(name));
            } else {
                case.out.push_str(line);
                case.out.push('\n');
            }
        }
        all.push(case);
    }
    all
}

fn shown(o: &Output) -> String {
    format!("{:?}\n{}{}", o.status.code(), String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

/// Whether a way refused the program: `shown` has a status which is not 0, and a message with a place in the program.
fn refused(shown: &str) -> bool {
    let mut lines = shown.lines();
    lines.next() == Some("Some(1)") && lines.next().is_some_and(|l| l.contains("m.cbl:"))
}

/// What is not as the case has it.
fn differs(case: &Case, o: &Output, folder: &Path) -> Option<String> {
    let is_status = match case.status.as_str() {
        "any" if refused(&shown(o)) => return Some(shown(o)),
        "any" => return None,
        "stops" => !o.status.success(),
        status => o.status.code() == status.parse().ok(),
    };
    let out = String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n");
    let errors = String::from_utf8_lossy(&o.stderr);
    let is_told = case.told.as_ref().is_none_or(|t| errors.contains(t.as_str())) && !(case.tells_nothing && errors.lines().any(|l| l.starts_with("warning: ")));
    if !is_status || out.trim_end_matches('\n') != case.out.trim_end_matches('\n') || !is_told {
        return Some(shown(o));
    }
    // By the names in the folder: Windows takes `o.dat ` for `o.dat`.
    let files = left(folder);
    if let Some(name) = case.missing.iter().find(|n| files.contains_key(*n)) {
        return Some(format!("file {name:?} is there"));
    }
    case.after.iter().find_map(|(name, expected)| {
        let is = fs::read(folder.join(name)).map_or("not there".to_string(), |b| b.escape_ascii().to_string());
        (is != expected.as_bytes().escape_ascii().to_string()).then(|| format!("file {name}: {is}"))
    })
}

/// The files which the program can have made or changed.
fn left(folder: &Path) -> BTreeMap<String, Vec<u8>> {
    let is_made = |n: &str| n.ends_with(".java") || n.ends_with(".class") || n.starts_with("program");
    let files = fs::read_dir(folder).unwrap().flatten().filter(|e| e.path().is_file());
    files.map(|e| (e.file_name().into_string().unwrap(), fs::read(e.path()).unwrap())).filter(|(n, _)| !is_made(n)).collect()
}

fn javac(folder: &Path, classes: Option<&Path>, files: &[String]) -> Output {
    let mut c = Command::new("javac");
    c.args(["-J-XX:TieredStopAtLevel=1", "-J-XX:+UseSerialGC", "-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", "-d", "."]);
    if let Some(classes) = classes {
        c.arg("-cp").arg(classes);
    }
    c.args(files).current_dir(folder).output().expect("javac has to be on the PATH")
}

#[test]
fn file_cases() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("file-cases-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    let runtime = work.join("runtime");
    fs::create_dir_all(&runtime).unwrap();
    let rules = work.join("unix-mf.toml");
    fs::write(&rules, RULES).unwrap();
    let files_of_rm = work.join("files-rm.toml");
    fs::write(&files_of_rm, FILES_OF_RM).unwrap();
    // The answers to what the manual of Hitachi leaves open, which the tests of that dialect have too.
    let files_of_hitachi = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/hitachi-rules.toml");
    let windows = work.join("windows-mf.toml");
    fs::write(&windows, RULES_OF_WINDOWS).unwrap();
    let mut cases = cases("file_cases.txt");
    cases.extend(self::cases("indexed_cases.txt"));
    cases.extend(self::cases("checks_cases.txt"));
    cases.extend(self::cases("one_path_cases.txt"));
    assert!(cases.len() > 300, "{} cases", cases.len());
    let cobaltite = |command: &str, case: &Case, folder: &Path| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        c.arg(command).args(["--format", "FREE", "--dialect"]).arg(&case.dialect);
        if case.dialect.split(':').next() == Some("MF") {
            c.arg("--rules").arg(if case.is_on_windows { &windows } else { &rules });
        }
        if case.dialect == "RM" {
            c.arg("--rules").arg(&files_of_rm);
        }
        if case.dialect == "HITACHI64" {
            c.arg("--rules").arg(&files_of_hitachi);
        }
        case.accepted.iter().for_each(|a| {
            c.args(["--unspecified", a]);
        });
        if let Some(input) = case.input.as_ref().filter(|_| command == "run") {
            c.arg("--input").arg(input);
        }
        c.args(&case.args).arg("../m.cbl").current_dir(folder).stdin(Stdio::null()).envs(case.variables.iter().cloned());
        c
    };
    // The runtime of Java is the same for all: it is compiled once, from the first case which writes files.
    let is_runtime = |name: &str| ["Cobol", "Functions.java", "HexFloat.java", "Unspecified.java"].iter().any(|r| name.starts_with(r));
    let with_files = cases.iter().find(|c| c.java == "yes").unwrap();
    let folder = runtime.join("j");
    fs::create_dir_all(&folder).unwrap();
    fs::write(runtime.join("m.cbl"), &with_files.source).unwrap();
    let made = cobaltite("java", with_files, &folder).args(["-o", "."]).output().unwrap();
    assert!(made.status.success(), "{}", shown(&made));
    let files: Vec<String> = fs::read_dir(&folder).unwrap().flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|n| n.ends_with(".java") && is_runtime(n)).collect();
    let made = javac(&folder, None, &files);
    assert!(made.status.success(), "{}", shown(&made));
    // Compiled programs and Java take the description of the input from here.
    let input = |case: &Case| case.input.clone().map(|i| ("COBALTITE_INPUT", i));
    let not_yet = NotYet::of(&["file_cases.txt", "indexed_cases.txt", "checks_cases.txt", "one_path_cases.txt"]);
    let options = native::options();
    if let Err(why) = options {
        eprintln!("Skipped: compiled programs: {why}.");
    }

    let cases = selection::selected(cases, |c| c.title.split(' ').next().unwrap());
    let wrong: Vec<String> = parallel::each(&cases, || (), |_, case| {
        let mut wrong = Vec::new();
        let here = work.join(case.title.split(' ').next().unwrap());
        let [run, compiled, java] = ["r", "c", "j"].map(|f| here.join(f));
        [&run, &compiled, &java].iter().for_each(|f| fs::create_dir_all(f).unwrap());
        for (folder, (name, text)) in [&run, &compiled, &java].iter().flat_map(|f| case.before.iter().map(move |b| (f, b))) {
            fs::write(folder.join(name), text).unwrap();
        }
        for (folder, (name, text)) in [&run, &compiled, &java].iter().flat_map(|f| case.protected.iter().map(move |b| (f, b))) {
            fs::write(folder.join(name), text).unwrap();
            let mut may = fs::metadata(folder.join(name)).unwrap().permissions();
            may.set_readonly(true);
            fs::set_permissions(folder.join(name), may).unwrap();
        }
        fs::write(here.join("m.cbl"), &case.source).unwrap();
        // What a way which is marked wrong does may not be right.
        let mut judge = |way: &str, mark: &str, o: &Output, differs: Option<String>| match (mark, differs) {
            ("read", _) => {}
            ("wrong", None) => wrong.push(format!("{way} is marked wrong and holds")),
            // Where no page settles what happens, a program which is not refused does not differ, but has to be refused.
            ("no", None) if case.status != "any" => wrong.push(format!("{way} is marked no and holds")),
            ("no", _) => wrong.extend(not_yet.differs(case.title.split(' ').next().unwrap(), way, o)),
            ("stops", None) => wrong.push(format!("{way} is marked stops and holds")),
            ("stops", _) => wrong.extend(not_yet.stops_otherwise(case.title.split(' ').next().unwrap(), way, o)),
            ("wrong", Some(is)) if refused(&is) => wrong.push(format!("{way} is marked wrong and is refused: {is}")),
            ("wrong", _) | (_, None) => {}
            (_, Some(is)) => wrong.push(format!("{way}: {is}")),
        };
        let ran = cobaltite("run", case, &run).output().unwrap();
        judge("run", &case.run, &ran, differs(case, &ran, &run));
        if case.status == "any" {
            eprintln!("{}: {}", case.title, shown(&ran));
        }
        let as_run = |o: &Output, folder: &Path| {
            let is_other = case.status == "any" && (o.status.success() != ran.status.success() || o.stdout != ran.stdout);
            (is_other || left(folder) != left(&run)).then(|| format!("not as run:\n{}{:?}\nrun: {}{:?}", shown(o), left(folder), shown(&ran), left(&run)))
        };
        if let Ok(options) = options {
            let made = cobaltite("compile", case, &compiled).args(options).args(["-o", "program"]).output().unwrap();
            // What run refuses before anything is executed, compile refuses too.
            let done = if made.status.success() { Command::new(compiled.join("program")).current_dir(&compiled).envs(case.variables.iter().cloned()).envs(input(case)).stdin(Stdio::null()).output().unwrap() } else { made };
            judge("compiled", &case.compiled, &done, differs(case, &done, &compiled).or_else(|| as_run(&done, &compiled)));
        }
        if case.java == "read" {
            return (!wrong.is_empty()).then(|| format!("{}\n{}", case.title, wrong.join("\n")));
        }
        let made = cobaltite("java", case, &java).args(["-o", "."]).output().unwrap();
        if !made.status.success() {
            // What run refuses before anything is executed, the translation refuses too; `no` is one which it refuses alone.
            let differs = if case.java == "no" { Some(shown(&made)) } else { differs(case, &made, &java).or_else(|| as_run(&made, &java)) };
            judge("java", &case.java, &made, differs);
        } else {
            let files: Vec<String> = fs::read_dir(&java).unwrap().flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|n| n.ends_with(".java") && !(is_runtime(n) && folder.join(n).exists())).collect();
            let made = javac(&java, Some(&folder), &files);
            let done = if made.status.success() {
                let classes = std::env::join_paths([java.as_path(), folder.as_path()]).unwrap();
                Command::new("java").args(["-XX:TieredStopAtLevel=1", "-XX:+UseSerialGC", "-XX:-UsePerfData", "-cp"]).arg(classes).arg("M").current_dir(&java).envs(case.variables.iter().cloned()).envs(input(case)).stdin(Stdio::null()).output().unwrap()
            } else {
                made
            };
            let differs = differs(case, &done, &java).or_else(|| as_run(&done, &java));
            judge("java", &case.java, &done, differs);
        }
        (!wrong.is_empty()).then(|| format!("{}\n{}", case.title, wrong.join("\n")))
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(wrong.is_empty(), "{} of {} cases differ:\n{}", wrong.len(), cases.len(), wrong.join("\n\n"));
    fs::remove_dir_all(&work).unwrap();
}

/// The rows which name `file_cases` and the programs are the same, and the table tells what the programs are marked with. The other rows
/// name the test they have elsewhere.
#[test]
fn every_row_has_its_program() {
    table_and_programs("files.tsv", "file_cases.txt");
}

/// The same for the checks of an operation.
#[test]
fn rows_of_checks_have_their_programs() {
    table_and_programs("checks-of-operations.tsv", "checks_cases.txt");
}

/// A letter after the number tells several programs of one row apart: a way which one of them marks `no` or `wrong` is that of the row.
fn table_and_programs(table: &str, programs: &str) {
    let table = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../design/cases").join(table)).unwrap().replace("\r\n", "\n");
    let selection = selection::Selection::given();
    let rows: Vec<Vec<&str>> = table.lines().skip(1).map(|l| l.split('\t').collect()).filter(|r: &Vec<&str>| selection.has(r[0])).collect();
    let mut of_rows: Vec<(String, Vec<Case>)> = Vec::new();
    for case in cases(programs) {
        let id = case.title.split(' ').next().unwrap().trim_end_matches(|c: char| c.is_ascii_lowercase()).to_string();
        match of_rows.last_mut().filter(|(last, _)| *last == id) {
            Some((_, all)) => all.push(case),
            None => of_rows.push((id, vec![case])),
        }
    }
    let marked: Vec<Vec<String>> = of_rows
        .iter()
        .map(|(id, all)| {
            let ways = all.iter().map(|c| [&c.run, &c.compiled, &c.java]);
            let state = match () {
                _ if all.iter().any(|c| c.status == "any") => "unsettled",
                _ if ways.clone().flatten().any(|w| *w != "yes") => "defect",
                _ => "ok",
            };
            let way = |n: usize| if ways.clone().any(|w| ["no", "stops"].contains(&w[n].as_str())) { "no" } else { "yes" };
            [id.as_str(), way(0), way(1), way(2), state].map(str::to_string).to_vec()
        })
        .filter(|m: &Vec<String>| selection.has(&m[0]))
        .collect();
    let told: Vec<Vec<String>> = rows.iter().filter(|r| r[7].contains("file_cases.rs::file_cases")).map(|r| [r[0], r[4], r[5], r[6], r[8]].map(str::to_string).to_vec()).collect();
    assert_eq!(told, marked);
    assert!(rows.iter().all(|r| r.len() == 9 && !r[2].is_empty() && !r[3].is_empty()), "a row without an expectation or a page");
}

/// The rows of the indexed files which name `file_cases` are those which have a program in `indexed_cases.txt`, and the table tells what the
/// programs are marked with. The other rows are tested elsewhere, or tell why not.
#[test]
fn rows_of_indexed_files_have_their_programs() {
    rows_with_several_programs("indexed-file-format.tsv", "indexed_cases.txt");
}

/// The same for two files of one run on one path.
#[test]
fn rows_of_one_path_have_their_programs() {
    rows_with_several_programs("files-between-runs.tsv", "one_path_cases.txt");
}

fn rows_with_several_programs(table: &str, programs: &str) {
    let table = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../design/cases").join(table)).unwrap().replace("\r\n", "\n");
    let rows = table.lines().skip(1).map(|l| l.split('\t').collect::<Vec<_>>()).filter(|r| r[7].contains("file_cases.rs::file_cases"));
    let mut told: BTreeMap<&str, Vec<&str>> = rows.map(|r| (r[0], r[4..7].to_vec())).collect();
    let mut marked: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let selection = selection::Selection::given();
    for case in cases(programs) {
        let id = case.title.split(' ').next().unwrap();
        if !selection.has(id) {
            continue;
        }
        let ways: Vec<String> = [&case.run, &case.compiled, &case.java].map(|w| if w == "wrong" { "yes" } else { w.as_str() }.to_string()).to_vec();
        let ways_of_row = marked.entry(id.trim_end_matches(|c: char| c.is_ascii_lowercase()).to_string()).or_insert(ways.clone());
        assert_eq!(*ways_of_row, ways, "{id}");
    }
    told.retain(|id, _| selection.has(id) || marked.contains_key(*id));
    assert_eq!(told.keys().map(|k| k.to_string()).collect::<Vec<_>>(), marked.keys().cloned().collect::<Vec<_>>());
    told.iter().for_each(|(id, ways)| assert_eq!(*ways, marked[*id], "{id}"));
}

/// An indexed file as a version made it which did not record the keys (design/indexed-file-format.md).
fn without_keys(content: &[u8]) -> Vec<u8> {
    assert!(content.starts_with(b"cobaltite indexed file 2\n"), "{}", content.escape_ascii());
    let length = u32::from_be_bytes(content[32..36].try_into().unwrap()) as usize;
    let orders = if content[36] == 1 { &b"cobaltite indexed file 1\n\0\0\0\0\0\0\0"[..] } else { b"" };
    [orders, &content[length..]].concat()
}

/// The program `name` with `source` in the ways which run it, each in a folder of its own below `work` with `files`: what it
/// said, and what is left of files. `args` are those of `cobaltite`.
fn in_the_ways(work: &Path, name: &str, source: &str, args: &[&str], files: &[(&str, &[u8])]) -> Vec<(Output, BTreeMap<String, Vec<u8>>)> {
    in_the_ways_within(work, name, source, args, files, |c| c)
}

/// The same; `within` gives the command which runs the one that executes the program.
fn in_the_ways_within<F: Fn(Command) -> Command>(work: &Path, name: &str, source: &str, args: &[&str], files: &[(&str, &[u8])], within: F) -> Vec<(Output, BTreeMap<String, Vec<u8>>)> {
    let _ = fs::remove_dir_all(work);
    let folder = |way: &str| {
        let folder = work.join(way);
        fs::create_dir_all(&folder).unwrap();
        fs::write(work.join(name), source).unwrap();
        for (n, content) in files {
            fs::create_dir_all(folder.join(n).parent().unwrap()).unwrap();
            fs::write(folder.join(n), content).unwrap();
        }
        folder
    };
    let cobaltite = |command: &str, folder: &Path| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        c.arg(command).args(args).arg(Path::new("..").join(name)).current_dir(folder).stdin(Stdio::null());
        c
    };
    let run = folder("r");
    let mut all = vec![(within(cobaltite("run", &run)).stdin(Stdio::null()).output().unwrap(), left(&run))];
    match native::options() {
        Err(why) => eprintln!("Skipped: compiled programs: {why}."),
        Ok(options) => {
            let compiled = folder("c");
            let made = cobaltite("compile", &compiled).args(options).args(["-o", "program"]).output().unwrap();
            assert!(made.status.success(), "{}", shown(&made));
            let mut program = Command::new(compiled.join("program"));
            program.current_dir(&compiled);
            all.push((within(program).stdin(Stdio::null()).output().unwrap(), left(&compiled)));
        }
    }
    let java = folder("j");
    let made = cobaltite("java", &java).args(["-o", "."]).output().unwrap();
    assert!(made.status.success(), "{}", shown(&made));
    let sources: Vec<String> = fs::read_dir(&java).unwrap().flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|n| n.ends_with(".java")).collect();
    let made = javac(&java, None, &sources);
    assert!(made.status.success(), "{}", shown(&made));
    let stem = name.strip_suffix(".cbl").unwrap();
    let class = stem[..1].to_uppercase() + &stem[1..];
    assert!(java.join(&class).with_extension("class").is_file(), "{name}: no class {class}, the name of the program");
    let mut program = Command::new("java");
    program.args(["-XX:-UsePerfData", "-cp", ".", &class]).current_dir(&java);
    all.push((within(program).stdin(Stdio::null()).output().unwrap(), left(&java)));
    all
}

/// The page `name` of `docs/using` in the three languages, and the block of `kind` in it, which is the same in all.
fn guide(name: &str, kind: &str) -> ([String; 3], String) {
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
    let pages = ["", "zh/", "ja/"].map(|l| fs::read_to_string(docs.join(l).join("using").join(name)).unwrap().replace("\r\n", "\n"));
    let blocks = pages.each_ref().map(|p| p.split_once(&format!("```{kind}\n")).unwrap().1.split_once("```").unwrap().0.to_string());
    assert!(blocks.iter().all(|b| *b == blocks[0]), "{name}: {kind}");
    let [block, ..] = blocks;
    (pages, block)
}

/// `docs/using/indexed-files.md`: the program there makes a file anew, which then has the record of its keys, the same records, and the records
/// with the same value of the alternate key in the order in which they were written (HRLHLHPDFC0E). Other keys give 39 for the new file and
/// 00 for the old one (HRLHLPDF613U907), and KEYCHECK tells of the old one what the page has (HRCDRHCDIR3Z).
#[test]
fn the_new_file_of_the_guide_on_indexed_files_hrlhlhpdfc0e() {
    let (pages, renew) = guide("indexed-files.md", "cobol");
    let (_, warning) = guide("indexed-files.md", "text");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("indexed-files-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    let rules = work.join("unix-mf.toml");
    fs::write(&rules, RULES).unwrap();
    let args = ["--dialect", "MF", "--rules", rules.to_str().unwrap()];
    // `cc` was written before `aa`, both with `xx`.
    let old = b"ccxx  aaxx1 bbww22";
    let made = in_the_ways(&work.join("renew"), "renew.cbl", &renew, &args, &[("old.dat", old)]);
    for (out, files) in &made {
        assert!(out.status.success(), "{}", shown(out));
        assert_eq!(files["old.dat"], old, "the old file is left");
        assert_eq!(files["new.dat"], made[0].1["new.dat"]);
    }
    let new = &made[0].1["new.dat"];
    assert_eq!(without_keys(new).len(), old.len(), "all records and no orders");

    let program = |set: &str, keys: &str, procedure: &str| {
        format!(
            "{set}       identification division.\n       program-id. uses.\n       environment division.\n       input-output section.\n       file-control.\n\
             \x20          select f assign to \"f.dat\" organization indexed\n               access dynamic record key k{keys}.\n       data division.\n\
             \x20      file section.\n       fd f.\n       01 r.\n          03 k pic x(2).\n          03 a pic x(2).\n          03 filler pic x(2).\n\
             \x20      procedure division.\n           open input f\n{procedure}           close f\n           goback.\n"
        )
    };
    let by_name = "\n               alternate record key a with duplicates";
    let reads = "           move low-values to a\n           start f key >= a\n           perform 3 times\n               read f next display k\n           end-perform\n";
    for (out, _) in in_the_ways(&work.join("reads"), "uses.cbl", &program("", by_name, reads), &args, &[("f.dat", new)]) {
        assert!(out.status.success(), "{}", shown(&out));
        assert_eq!(String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n"), "bb\ncc\naa\n");
    }

    let message = "opening F (f.dat) failed with the status 39";
    assert!(pages.iter().all(|p| p.contains(message)));
    let fewer = program("", "", "           display \"open\"\n");
    for (out, files) in in_the_ways(&work.join("new"), "uses.cbl", &fewer, &args, &[("f.dat", new)]) {
        assert!(!out.status.success() && out.stdout.is_empty(), "{}", shown(&out));
        assert!(String::from_utf8_lossy(&out.stderr).contains(message), "{}", shown(&out));
        assert_eq!(files["f.dat"], *new);
    }
    let checks = program("      $set keycheck\n", "", "           display \"open\"\n           close f open input f\n");
    for (source, told) in [(&fewer, 0), (&checks, 1)] {
        for (out, _) in in_the_ways(&work.join("old"), "uses.cbl", source, &args, &[("f.dat", old)]) {
            assert!(out.status.success(), "{}", shown(&out));
            assert_eq!(String::from_utf8_lossy(&out.stdout).trim_end(), "open");
            assert_eq!(String::from_utf8_lossy(&out.stderr).matches(warning.trim_end()).count(), told, "{}", shown(&out));
        }
    }
}

/// `docs/using/java-files.md`: an indexed file in the older format of the Java runtime, records of the longest length without a
/// header, gives the status 39 with the message there (HRLHLPDF613U907), and the program there makes one of it which is read:
/// with an alternate key, also where the file starts with the order of the records with the same value, and without one.
#[test]
fn older_indexed_files_of_java() {
    let (pages, convert) = guide("java-files.md", "cobol");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("java-files-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    let rules = work.join("unix-mf.toml");
    fs::write(&rules, RULES).unwrap();
    let args = ["--dialect", "MF", "--rules", rules.to_str().unwrap()];
    let alternate = "\n               alternate record key old-name with duplicates";
    let program = |alternate: &str, clause: &str, procedure: &str| {
        format!(
            "       identification division.\n       program-id. uses.\n       environment division.\n       input-output section.\n       file-control.\n\
             \x20          select f assign to \"f.dat\" organization indexed\n               access dynamic record key k{alternate}.\n       data division.\n\
             \x20      file section.\n       fd f{clause}.\n       01 r.\n          03 k pic x(2).\n          03 a.\n             05 filler pic x.\n             05 b pic x.\n          03 filler pic x(2).\n\
             \x20      working-storage section.\n       01 n pic 9(4).\n       procedure division.\n{procedure}           close f\n           goback.\n"
        )
    };
    let by_name = "\n               alternate record key a with duplicates";
    let varying = " record varying from 4 to 6 depending on n";
    let read = "               read f next display n \" \" r(1:n)\n           end-perform\n";
    let reads_by_name = program(by_name, varying, &format!("           open input f move low-values to a\n           start f key >= a\n           perform 3 times\n{read}"));
    let reads = program("", varying, &format!("           open input f\n           perform 3 times\n{read}"));
    let two_keys = "\n               alternate record key a with duplicates\n               alternate record key b with duplicates";
    let reads_with_two = program(two_keys, varying, &format!("           open input f move low-values to a\n           start f key >= a\n           perform 3 times\n{read}"));
    // Records of one length have the bytes which the older Java runtime wrote for others too.
    let written = |name: &str, keys: &str, change: &str| {
        let writes = "           open output f\n           move \"ccxx\" to r write r\n           move \"aaxx1\" to r write r\n           move \"bbww22\" to r write r\n";
        let all = in_the_ways(&work.join(name), "uses.cbl", &program(keys, "", &format!("{writes}{change}")), &args, &[]);
        assert!(all.iter().all(|w| w.0.status.success() && w.1 == all[0].1), "{}", all.iter().map(|w| shown(&w.0)).collect::<String>());
        without_keys(&all[0].1["f.dat"])
    };
    let plain = written("w1", by_name, "");
    assert_eq!(plain.len(), 18, "only the records");
    let no_other_key = written("w0", "", "");
    assert_eq!(no_other_key, b"aaxx1 bbww22ccxx  ");
    // A name which is changed and changed back comes last for that key, not for the other: the file then has both orders in front.
    let change = "           close f open i-o f\n           move \"ccvx\" to r rewrite r\n           move \"ccxx\" to r rewrite r\n";
    let with_orders = written("w2", two_keys, change);
    assert!(with_orders.starts_with(b"cobaltite indexed file 1\n"), "{}", with_orders.escape_ascii());

    let message = "opening F (f.dat) failed with the status 39";
    // Without the alternate key, as the page has it.
    let start = "           move low-values to old-name\n           start old-file key >= old-name\n               invalid key move \"y\" to at-end\n           end-start\n";
    let test = "           if at-end = \"n\"\n               read old-file next at end move \"y\" to at-end end-read\n           end-if\n";
    let mut without = convert.clone();
    for (old, new) in [(alternate, ""), ("\n               alternate record key new-name with duplicates", ""), (start, ""), (test, "           read old-file next at end move \"y\" to at-end end-read\n")] {
        assert_eq!(without.matches(old).count(), 1, "{old}");
        without = without.replace(old, new);
    }
    // With a second one, the last letter of the name.
    let mut with_two = convert.clone();
    for name in ["old", "new"] {
        let (key, item) = (format!("alternate record key {name}-name with duplicates"), format!("          03 {name}-name     pic x(2).\n"));
        assert!(with_two.contains(&key) && with_two.contains(&item));
        with_two = with_two.replace(&key, &format!("{key}\n               alternate record key {name}-last with duplicates"));
        with_two = with_two.replace(&item, &format!("          03 {name}-name.\n             05 filler    pic x.\n             05 {name}-last  pic x.\n"));
    }
    let cases = [
        (0, &plain, &convert, &reads_by_name, "0006 bbww22\n0004 ccxx\n0005 aaxx1\n"),
        (1, &with_orders, &with_two, &reads_with_two, "0006 bbww22\n0005 aaxx1\n0004 ccxx\n"),
        (2, &no_other_key, &without, &reads, "0005 aaxx1\n0006 bbww22\n0004 ccxx\n"),
    ];
    parallel::each(&cases, || (), |_, (i, old, convert, reads, expected)| {
        let here = work.join(i.to_string());
        for (refused, _) in in_the_ways(&here, "uses.cbl", reads, &args, &[("f.dat", old.as_slice())]) {
            let told = String::from_utf8_lossy(&refused.stderr).into_owned();
            let warning = told.lines().find(|l| l.contains("docs/using/java-files.md")).expect("a warning");
            assert!(!refused.status.success() && refused.stdout.is_empty() && told.contains(message), "{}", shown(&refused));
            assert!(pages.iter().all(|p| p.contains(&format!("`{message}`")) && p.contains(&format!("```text\n{warning}\n```"))), "{warning}");
        }
        let converted = in_the_ways(&here, "convert.cbl", convert, &args, &[("old.dat", old.as_slice())]);
        assert!(converted.iter().all(|c| c.0.status.success() && c.1 == converted[0].1), "{}", converted.iter().map(|c| shown(&c.0)).collect::<String>());
        for (o, _) in in_the_ways(&here, "uses.cbl", reads, &args, &[("f.dat", &converted[0].1["new.dat"])]) {
            assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n") == **expected, "{}", shown(&o));
        }
    });
    // A key which is left out: 39 for the old file, and nothing is converted.
    for (o, _) in in_the_ways(&work.join("lacks"), "convert.cbl", &without, &args, &[("old.dat", &with_orders)]) {
        assert!(!o.status.success() && String::from_utf8_lossy(&o.stderr).contains("opening OLD-FILE (old.dat) failed with the status 39"), "{}", shown(&o));
    }
    fs::remove_dir_all(&work).unwrap();
}

/// Names which COPY PREFIXING, SUFFIXING and JOINING make, changed by REPLACE LEADING and TRAILING in the same program, cut
/// before and behind the length of the name in the copybook (HRLHLHCOMP02): the program runs in the three ways.
#[test]
fn changed_names_of_copy_hrlhlhcomp02() {
    let source = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. NAMES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       REPLACE LEADING ==LONGPREFA== BY ==XA==
               LEADING ==S== BY ==T==
               TRAILING ==-JJ== BY ==-KK==.
       COPY \"BOOK1.CPY\" PREFIXING LONGPREF.
       COPY \"BOOK2.CPY\" JOINING JJ AS SUFFIX.
       COPY \"BOOK3.CPY\" SUFFIXING SUF.
       REPLACE OFF.
       PROCEDURE DIVISION.
           MOVE \"p\" TO XAB. MOVE \"j\" TO GH-KK. MOVE \"s\" TO TFSUF.
           DISPLAY XAB GH-KK TFSUF.
           STOP RUN.
";
    let book = |name: &str| format!("       01 {name} PIC X.\n");
    let books = [book("AB"), book("GH"), book("SF")];
    let files = [("BOOK1.CPY", books[0].as_bytes()), ("BOOK2.CPY", books[1].as_bytes()), ("BOOK3.CPY", books[2].as_bytes())];
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("changed-names-{}", std::process::id()));
    for (o, _) in in_the_ways(&work, "names.cbl", source, &["--dialect", "MF", "--preprocess", "-I", "."], &files) {
        assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).trim_end() == "pjs", "{}", shown(&o));
    }
    fs::remove_dir_all(&work).unwrap();
}

/// `docs/using/record-delimiter.md`: its program is refused with the message there, runs with the option there, and gives the files of its table with
/// ORGANIZATION; up to 3.0 the clause does nothing (HRLHLHPDF209; GUID-DE0AF376).
#[test]
fn record_delimiter_as_the_guide_tells_ufi053_hrlhlhpdf209_guid_de0af376() {
    let (pages, source) = guide("record-delimiter.md", "cobol");
    let (_, message) = guide("record-delimiter.md", "text");
    let (_, command) = guide("record-delimiter.md", "sh");
    assert_eq!(command, "cobaltite run --dialect MF --unspecified UFI053=unguaranteed delim.cbl\n");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("record-delimiter-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    let rules = work.join("unix-mf.toml");
    fs::write(&rules, RULES).unwrap();
    let rules = rules.to_str().unwrap();
    let clause = "record delimiter is line-sequential";
    let (lines, records) = ("organization is line sequential", "organization is record sequential");
    assert!([clause, lines, records, "ab  c   "].iter().all(|t| pages.iter().all(|p| p.contains(&format!("`{t}`")))));

    fs::write(work.join("delim.cbl"), &source).unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["run", "--dialect", "MF", "delim.cbl"]).current_dir(&work).stdin(Stdio::null()).output().unwrap();
    assert!(!o.status.success() && shown(&o).contains(message.trim_end()) && shown(&o).contains("UFI053"), "{}", shown(&o));
    assert!(!work.join("f.dat").exists());
    // The warning is given where the program is translated: a compiled program and one in Java do not repeat it. UFI054 is told in the same way.
    let binary = source.replace(clause, "organization is binary sequential").replacen("       identification", "      $set sequential\"advancing\"\n       identification", 1);
    for (code, source) in [("UFI053", &source), ("UFI054", &binary)] {
        fs::write(work.join("warns.cbl"), source).unwrap();
        for command in [&["run"][..], &["java", "-o", "."]] {
            let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(command).args(["--dialect", "MF", "--rules", rules, "--unspecified", &format!("{code}=unguaranteed"), "warns.cbl"]).current_dir(&work).stdin(Stdio::null()).output().unwrap();
            let told = String::from_utf8_lossy(&o.stderr).into_owned();
            assert!(o.status.success() && told.lines().any(|l| l.contains("warning") && l.contains(code)), "{command:?} {code}: {}", shown(&o));
        }
    }
    let runs: [(&str, &[&str], &[u8]); 5] = [
        (clause, &["--dialect", "MF", "--unspecified", "UFI053=unguaranteed"], b"ab  c   "),
        (clause, &["--dialect", "MF:VC-3.0"], b"ab  c   "),
        (records, &["--dialect", "MF"], b"ab  c   "),
        (lines, &["--dialect", "MF"], b"ab\nc\n"),
        (lines, &["--dialect", "MF:VC-3.0"], b"ab\nc\n"),
    ];
    for (n, (words, args, content)) in runs.into_iter().enumerate() {
        let args = [args, &["--rules", rules]].concat();
        for (o, files) in in_the_ways(&work.join(n.to_string()), "delim.cbl", &source.replace(clause, words), &args, &[]) {
            assert!(o.status.success(), "{words}: {}", shown(&o));
            assert_eq!(files.get("f.dat").map(Vec::as_slice), Some(content), "{words} {args:?}");
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// `docs/using/read-into.md`: the results of its program with RECORD VARYING, now and with the rule file there, for each dialect
/// it names (Enterprise COBOL 6.5 READ; X3.23-1985 VII-45; HRLHLHPDFB04).
#[test]
fn read_into_as_the_guide_tells() {
    let (pages, source) = guide("read-into.md", "cobol");
    let (_, toml) = guide("read-into.md", "toml");
    let (_, command) = guide("read-into.md", "sh");
    assert_eq!(command, "cobaltite run --rules into.toml --dialect IBM shows.cbl\n");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("read-into-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    parallel::each(&[("IBM", "IBM"), ("ISO:1985", "ISO1985"), ("MF", "MF")], || (), |_, &(dialect, set)| {
        let work = work.join(set);
        fs::create_dir_all(&work).unwrap();
        let rules = work.join("into.toml");
        assert!(toml.contains("extends = [\"IBM\"]") && pages.iter().all(|p| p.contains(&format!("`{dialect}`")) && p.contains(&format!("`{set}`"))), "{dialect}");
        fs::write(&rules, toml.replace("\"IBM\"", &format!("\"{set}\""))).unwrap();
        let [now, before] = [vec!["--dialect", dialect], vec!["--rules", rules.to_str().unwrap(), "--dialect", dialect]].map(|args| in_the_ways(&work.join("p"), "shows.cbl", &source, &args, &[]));
        for (all, line) in [(now, "1234    ."), (before, "00001234.")] {
            assert!(pages.iter().all(|p| p.contains(&format!("| `{line}` |"))), "{line}");
            for (o, _) in all {
                assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).trim_end() == line, "{dialect}: {line}: {}", shown(&o));
            }
        }
    });
    fs::remove_dir_all(&work).unwrap();
}

/// The same page on a file with one record description and without RECORD VARYING: what its programs show, how the message of a short record begins,
/// and the two refusals with their remedies (Enterprise COBOL 6.5 READ and MOVE, pp. 417, 418 and 438 to 442; HRLHLHPDFB02, HRLHLHPDFA02).
#[test]
fn read_into_of_one_description_as_the_guide_tells() {
    let pages = ["", "zh/", "ja/"].map(|l| fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../docs/{l}using/read-into.md"))).unwrap().replace('\r', ""));
    let blocks = |page: &str, kind: &str| page.split(&format!("```{kind}\n")).skip(1).map(|b| b.split("```").next().unwrap().to_string()).collect::<Vec<_>>();
    for kind in ["cobol", "text"] {
        assert!(pages.iter().all(|p| blocks(p, kind) == blocks(&pages[0], kind)), "{kind}");
    }
    let programs = blocks(&pages[0], "cobol");
    let program = |id: &str| only::only(programs.iter().filter(|p| p.contains(&format!("program-id. {id}."))), id).clone();
    let (amounts, longer, lengths) = (program("amounts"), program("longer"), program("lengths"));
    let texts = blocks(&pages[0], "text");
    let [short, decimals, alphabetic] = &texts[..] else { panic!("{texts:?}") };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("read-into-one-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    let replaced = |source: &str, all: &[(&str, &str)]| {
        all.iter().fold(source.to_string(), |s, (from, to)| {
            assert!(s.contains(from), "{from}");
            s.replace(from, to)
        })
    };
    // A short record is read without a look at its length.
    let unchecked = replaced(&lengths, &[
        ("varying from 2 to 4 depending on len", "contains 2 to 4"),
        ("           read g.\n", "           close g.\n           open input h.\n           read h into amount.\n           close h.\n           stop run.\n"),
        ("select g assign to \"f.dat\".", "select g assign to \"f.dat\".\n           select h assign to \"f.dat\"."),
        ("       working-storage", "       fd h recording mode v.\n       01 r             pic 9(3)v9.\n       working-storage"),
    ]);
    let to_x = replaced(&amounts, &[("01 amount        pic zz9.99", "01 code-x        pic x(6)"), ("into amount", "into code-x"), ("display amount", "display code-x")]);
    let to_x_as_group = replaced(&to_x, &[("01 r             pic 9(3)v9.", "01 r.\n       05 r-number      pic 9(3)v9."), ("move 12.3 to r.", "move 12.3 to r-number.")]);
    let of_letters = replaced(&amounts, &[("pic 9(3)v9", "pic a(4)"), ("move 12.3 to r", "move spaces to r")]);
    let of_x = replaced(&amounts, &[("pic 9(3)v9", "pic x(4)"), ("move 12.3 to r", "move \"0123\" to r")]);
    let hostfd: &[&str] = &["--dialect", "MF", "--directives", "HOSTFD"];
    let (ibm, mf, iso): (&[&str], &[&str], &[&str]) = (&["--dialect", "IBM"], &["--dialect", "MF"], &["--dialect", "ISO:1985"]);
    let short = short.trim_end();
    let runs: Vec<(&str, &str, &[&str], &str, Option<&str>)> = vec![
        ("amounts", &amounts, ibm, " 12.30.\n", None),
        ("amounts-hostfd", &amounts, hostfd, " 12.30.\n", None),
        ("longer", &longer, ibm, "0123      .\n", None),
        ("longer-mf", &longer, mf, "0123      .\n", None),
        ("longer-iso", &longer, iso, "0123      .\n", None),
        ("lengths", &lengths, ibm, " 56.00.\n", None),
        ("lengths-hostfd", &lengths, hostfd, " 56.00.\n", None),
        ("unchecked", &unchecked, ibm, "", Some(short)),
        ("group", &to_x_as_group, ibm, "0123  .\n", None),
        ("group-mf", &to_x_as_group, mf, "0123  .\n", None),
        ("characters", &of_x, ibm, "123.00.\n", None),
        ("characters-mf", &of_x, mf, "123.00.\n", None),
    ];
    let short_told = short.replace("Q is", "R is").replace("of G", "of H");
    parallel::each(&runs, || (), |_, &(name, source, args, shows, stops)| {
        let id = source.split("program-id. ").nth(1).unwrap().split('.').next().unwrap();
        for (o, _) in in_the_ways(&work.join(name), &format!("{id}.cbl"), source, args, &[]) {
            assert!(o.status.success() == stops.is_none() && String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n") == shows, "{name}: {}", shown(&o));
            assert!(stops.is_none() || String::from_utf8_lossy(&o.stderr).contains(&short_told), "{name}: {}", shown(&o));
        }
    });
    for shows in [" 12.30.", "0123      .", " 56.00."] {
        assert!(pages.iter().all(|p| p.contains(&format!("`{shows}`"))), "{shows}");
    }
    let refused = |source: &str, args: &[&str], way: &[&str], told: &str| {
        let here = work.join("refused");
        fs::create_dir_all(&here).unwrap();
        fs::write(here.join("shows.cbl"), source).unwrap();
        let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(way).args(args).arg("shows.cbl").current_dir(&here).stdin(Stdio::null()).output().unwrap();
        assert!(!o.status.success() && format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr)).contains(told.trim_end()), "{way:?} {args:?}: {}", shown(&o));
    };
    for way in [&["check"][..], &["run"], &["compile", "-o", "program"], &["java", "-o", "."]] {
        refused(&to_x, ibm, way, decimals);
        refused(&of_letters, ibm, way, alphabetic);
        refused(&of_letters, mf, way, alphabetic);
        if way != ["check"] {
            for args in [mf, iso] {
                refused(&to_x, args, way, "code-x cannot receive a number with decimals: READ INTO moves R as MOVE does; a record which is a group is moved as its characters".replace("code-x", "CODE-X").as_str());
            }
        }
    }
    // No error for `check` where the table of the dialect leaves it open, or is only assumed.
    fs::write(work.join("shows.cbl"), &to_x).unwrap();
    for (args, remark) in [(mf, "which not all compilers can move"), (iso, "uncertain")] {
        assert!(pages.iter().all(|p| p.contains(&format!("`{remark}`"))));
        let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg("check").args(args).arg("shows.cbl").current_dir(&work).stdin(Stdio::null()).output().unwrap();
        assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).contains(remark), "{args:?}: {}", shown(&o));
    }
    fs::remove_dir_all(&work).unwrap();
}

/// `docs/using/sort-files.md`: a SORT of a file in the OUTPUT PROCEDURE of another is refused in every way and by `check`, by the dialect, and
/// runs where the page says to write it (HRLHLHPDFC04; Enterprise COBOL 6.4 Language Reference, p. 453; RM/COBOL 12 Language Reference, p. 410).
#[test]
fn sort_in_a_procedure_of_sort_as_the_guide_tells_hrlhlhpdfc04() {
    let (pages, source) = guide("sort-files.md", "cobol");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("sort-files-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    let message = "SORT and MERGE of a file cannot be in a procedure of a SORT or MERGE";
    assert!(pages.iter().all(|p| p.contains(&format!("`{message}`"))));
    let (second, first) = ("           sort s2 descending key r2 using a giving b.\n", "           sort s1 ascending");
    assert!(source.contains(second) && source.contains(first));
    let right = source.replace(second, "").replace(first, &format!("{second}{first}"));
    for (name, dialect) in [("mf", "MF"), ("ibm", "IBM"), ("rm", "RM"), ("iso", "ISO:1985"), ("gc", "GC")] {
        assert!(pages.iter().all(|p| p.contains(&format!("`{dialect}`"))), "{dialect}");
        let here = work.join(name);
        fs::create_dir_all(&here).unwrap();
        fs::write(here.join("shows.cbl"), &source).unwrap();
        let is_refused = dialect != "GC";
        for way in [&["check"][..], &["run"], &["compile", "-o", "program"], &["java", "-o", "."]].into_iter().filter(|_| is_refused) {
            let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(way).args(["--dialect", dialect, "shows.cbl"]).current_dir(&here).stdin(Stdio::null()).output().unwrap();
            let told = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
            assert!(!o.status.success() && told.contains(message), "{dialect}: {way:?}: {}", shown(&o));
        }
        // The run of RM has no rules yet for a file which is not LINE SEQUENTIAL.
        let runs = std::iter::once(&right).filter(|_| dialect != "RM").chain((!is_refused).then_some(&source));
        for text in runs {
            for (o, _) in in_the_ways(&here.join("p"), "shows.cbl", text, &["--dialect", dialect], &[]) {
                assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n") == "01\n03\n", "{dialect}: {}", shown(&o));
            }
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// The block of `kind` after the heading which starts with `## ` and one of `headings`, the `n`th one there.
fn block_after_kind(pages: &[String; 3], headings: [&str; 3], kind: &str, n: usize) -> String {
    let found: Vec<&str> = pages
        .iter()
        .zip(headings)
        .map(|(p, h)| p.split_once(&format!("\n## {h}")).unwrap().1.split(&format!("```{kind}\n")).nth(n + 1).unwrap().split_once("```").unwrap().0)
        .collect();
    assert!(found.iter().all(|b| *b == found[0]), "{kind}");
    found[0].to_string()
}

/// The program block of a page of [`guide`] after the heading which starts with `## ` and one of `headings`, the `n`th one there.
fn block_after(pages: &[String; 3], headings: [&str; 3], n: usize) -> String {
    block_after_kind(pages, headings, "cobol", n)
}

/// `docs/using/sort-files.md`: a procedure of SORT which a GO TO left is not at its end, so that the SORT of another file ends the run,
/// and what the page says to write (HRLHLHPDFC04; Enterprise COBOL 6.4 Language Reference, p. 453).
#[test]
fn sort_after_a_procedure_left_by_go_to_as_the_guide_tells_hrlhlhpdfc04() {
    let (pages, source) = guide("sort-files.md", "cobol");
    let headings = ["A procedure left by `GO TO`", "用 `GO TO` 或 `GOBACK` 离开的过程", "`GO TO` や `GOBACK` で抜けた手続き"];
    let [left, right] = [0, 1].map(|n| block_after(&pages, headings, n));
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("sort-left-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    let message = "the SORT or MERGE of S2 is executed in a procedure of that of S1, where there can be none";
    assert!(pages.iter().all(|p| p.contains(&format!("`{message}`"))));
    let (before, _) = source.split_once("       show-all section.\n").unwrap();
    let first = "           sort s1 ascending key r1 using a output procedure show-all.\n";
    let second = "           sort s2 descending key r2 using a giving b.\n";
    assert!(before.contains(first) && left.contains(second));
    let after = before.replace(first, &format!("{first}{second}           display \"sorted\".\n"));
    for dialect in ["MF", "IBM"] {
        for (o, _) in in_the_ways(&work.join("left"), "shows.cbl", &format!("{before}{left}"), &["--dialect", dialect], &[]) {
            let shown_lines = String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n");
            assert!(!o.status.success() && shown_lines == "01\n03\n" && String::from_utf8_lossy(&o.stderr).contains(message), "{dialect}: {}", shown(&o));
        }
        for (o, _) in in_the_ways(&work.join("right"), "shows.cbl", &format!("{after}{right}"), &["--dialect", dialect], &[]) {
            assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n") == "01\n03\nsorted\n", "{dialect}: {}", shown(&o));
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// `docs/using/occurs-count.md`: a group which ends with the table has all occurrences where an item follows it in the record, for Micro
/// Focus with NOODOSLIDE (HRLHLHPDF40F, HRCDRHCDIR4N).
#[test]
fn groups_with_something_behind_as_the_guide_tells_hrlhlhpdf40f() {
    let (pages, _) = guide("occurs-count.md", "cobol");
    let source = block_after(&pages, ["A group with something behind it", "Micro Focus：其后还有内容的组项", "Micro Focus：後に何かが続く集団項目"], 0);
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("groups-behind-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    let part = "display amounts(1:used)";
    assert!(pages.iter().all(|p| ["`amounts 12`", "`amounts 12345`", &format!("`{part}`")].iter().all(|t| p.contains(t))));
    let slides = format!("      $SET ODOSLIDE\n{source}");
    let in_part = source.replace("display \"amounts \" amounts", part);
    let alone = source.replace("          03 last-one   pic x value \"Z\".\n", "");
    assert!(in_part != source && alone != source);
    for (name, dialect, source, line) in [
        ("mf", "MF", &source, "amounts 12345"),
        ("part", "MF", &in_part, "12"),
        ("alone", "MF", &alone, "amounts 12"),
        ("slides", "MF", &slides, "amounts 12"),
        ("ibm", "IBM", &source, "amounts 12"),
    ] {
        for (o, _) in in_the_ways(&work.join(name), "shows.cbl", source, &["--dialect", dialect], &[]) {
            assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).trim_end() == line, "{name}: {}", shown(&o));
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// `docs/using/occurs-count.md`: MOVE CORRESPONDING and SET of a condition-name fill all of a group with its number in it, and with ODOSLIDE
/// every statement does so also where an item follows the group (HRLHLHPDF40F, HRCDRHCDIR18; Enterprise COBOL 6.4 Language Reference,
/// pp. 205 and 206; cobc 3.2, measured).
#[test]
fn groups_which_a_statement_fills_as_the_guide_tells_hrlhlhpdf40f() {
    let (pages, _) = guide("occurs-count.md", "cobol");
    let headings = ["A group with the number in it, which a statement fills", "次数在组项之内、被语句填写的组项", "回数を中に持ち、文が値を入れる集団項目"];
    let [corresponding, slides] = [0, 1].map(|n| block_after(&pages, headings, n));
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("groups-filled-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    let changed = |source: &str, a: &str, b: &str| {
        assert!(source.contains(a), "{a}");
        source.replace(a, b)
    };
    let shows = |name: &str, args: &[&str], source: &str, line: &str| {
        for (o, _) in in_the_ways(&work.join(name), "shows.cbl", source, args, &[]) {
            assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).trim_end_matches(['\r', '\n']) == line, "{name}: {}", shown(&o));
        }
    };
    let told = |text: &str| assert!(pages.iter().all(|p| p.contains(&format!("`{text}`"))), "{text}");
    let written = "move corresponding incoming to all-items";
    let (set, part) = ("set four-of-them to true", "move amounts of incoming(1:3) to amounts of all-items(1:3)");
    ["amounts 4AB..", "amounts 4ABCD", set, part].iter().for_each(|t| told(t));
    let gnucobol_slides = format!("      $SET ODOSLIDE\n{corresponding}");
    let followed = changed(&corresponding, "depending on used.\n", "depending on used.\n          03 last-one  pic x.\n");
    for (name, args, source, line) in [
        ("mf", &["--dialect", "MF"][..], &corresponding, "amounts 4ABCD"),
        ("ibm", &["--dialect", "IBM"], &corresponding, "amounts 4ABCD"),
        ("iso", &["--dialect", "ISO:1985"], &corresponding, "amounts 4ABCD"),
        ("gc", &["--dialect", "GC"], &corresponding, "amounts 4ABCD"),
        ("gc-ibm", &["--dialect", "GC", "--rules", "GC,GC+IBM"], &corresponding, "amounts 4AB.."),
        ("gc-mvs", &["--dialect", "GC", "--rules", "GC,GC+MVS"], &corresponding, "amounts 4AB.."),
        ("gc-slides", &["--dialect", "GC"], &gnucobol_slides, "amounts 4AB.."),
        ("ibm-followed", &["--dialect", "IBM"], &followed, "amounts 4AB.."),
    ] {
        shows(name, args, source, line);
        shows(&format!("{name}-set"), args, &changed(source, written, set), line);
    }
    shows("part", &["--dialect", "MF"], &changed(&corresponding, written, part), "amounts 4AB..");
    let (moved, in_part) = ("move \"3ABC\" to amounts", "move \"3ABC\" to amounts(1:4)");
    told(in_part);
    for (value, bytes) in [("1A", "1A    Z"), ("2AB", "2AB   Z"), ("3ABC", "3ABC  Z"), ("5ABCDE", "5ABCDEZ")] {
        told(&format!("\"{value}\""));
        told(&format!("bytes {bytes}"));
        shows(&format!("slides-{value}"), &["--dialect", "MF"], &changed(&slides, "\"3ABC\"", &format!("\"{value}\"")), &format!("bytes {bytes}"));
    }
    shows("slides-part", &["--dialect", "MF"], &changed(&slides, moved, in_part), "bytes 3ABCdeZ");
    fs::remove_dir_all(&work).unwrap();
}

/// `docs/using/occurs-count.md`: a number of occurrences which is an element of a table (HRLHLHPDF40F; Enterprise COBOL 6.4 Language Reference, PDF p. 233;
/// RM/COBOL 12 Language Reference, message 0438; cobc 3.2: a syntax error), and what the page says to write.
#[test]
fn numbers_in_a_table_as_the_guide_tells_hrlhlhpdf40f() {
    let (pages, _) = guide("occurs-count.md", "cobol");
    let source = block_after(&pages, ["A number which is an element of a table", "次数是表的元素", "表の要素である回数"], 0);
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("numbers-in-tables-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    let element = "HOW-MANY(2) cannot have a number of occurrences, as it is an element of a table";
    let moves = "HOW-MANY(2) cannot have a number of occurrences, as it is in a table whose occurrences differ in length by an OCCURS DEPENDING ON";
    assert!(pages.iter().all(|p| ["`amounts 123`", "`depending on used`", &format!("`{element}`"), &format!("`{moves}`")].iter().all(|t| p.contains(t))));
    let own = source.replace("depending on how-many(2)", "depending on used");
    let slides = format!("      $SET ODOSLIDE\n{source}");
    let varying = slides.replace(
        "          03 how-many   pic 9 occurs 2.\n",
        "          03 entries occurs 2.\n             05 how-many pic 9.\n             05 letter pic x occurs 1 to 3 depending on used.\n",
    ).replace("01 used          pic 9.", "01 used          pic 9 value 2.");
    assert!(own != source && varying.contains("letter") && varying.contains("value 2"));
    for (name, dialect, source, refusal) in [
        ("ibm", "IBM", &source, Some(element)),
        ("rm", "RM", &source, Some(element)),
        ("gc", "GC", &source, Some(element)),
        ("mf", "MF", &source, None),
        ("slides", "MF", &slides, None),
        ("varying", "MF", &varying, Some(moves)),
        ("own-ibm", "IBM", &own, None),
        ("own-gc", "GC", &own, None),
        ("own-mf", "MF", &own, None),
    ] {
        let Some(text) = refusal else {
            for (o, _) in in_the_ways(&work.join(name), "shows.cbl", source, &["--dialect", dialect], &[]) {
                assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).trim_end() == "amounts 123", "{name}: {}", shown(&o));
            }
            continue;
        };
        fs::write(work.join("shows.cbl"), source).unwrap();
        for command in [&["run"][..], &["compile", "-o", "made"], &["java", "-o", "made"]] {
            let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(command).args(["--dialect", dialect, "shows.cbl"]).current_dir(&work).stdin(Stdio::null()).output().unwrap();
            assert!(o.status.code() == Some(1) && o.stdout.is_empty() && String::from_utf8_lossy(&o.stderr).contains(text), "{name}, {command:?}: {}", shown(&o));
            assert!(!work.join("made").exists(), "{name}, {command:?}");
        }
    }
    // Java does not have the signs of RM.
    fs::write(work.join("shows.cbl"), &own).unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["run", "--dialect", "RM", "shows.cbl"]).current_dir(&work).stdin(Stdio::null()).output().unwrap();
    assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).trim_end() == "amounts 123", "RM: {}", shown(&o));
    fs::remove_dir_all(&work).unwrap();
}

/// `docs/using/occurs-unbounded.md`: a table with OCCURS UNBOUNDED in storage from ALLOCATE and as a parameter, and what the page says of a
/// number for which there is no room, and of each refusal (HRLHLHPDF40F; Enterprise COBOL 6.5 Language Reference, pp. 208 to 210).
#[test]
fn unbounded_tables_as_the_guide_tells_hrlhlhpdf40f() {
    let (pages, source) = guide("occurs-unbounded.md", "cobol");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("occurs-unbounded-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    let told = |text: &str| assert!(pages.iter().all(|p| p.contains(&format!("`{text}`"))), "{text}");
    let with = |a: &str, b: &str| {
        assert!(source.contains(a), "{a}");
        source.replacen(a, b, 1)
    };
    ["amounts 123", "total 06"].iter().for_each(|t| told(t));
    let beyond = "AMOUNTS goes up to byte 9, but there are only 3 bytes from the address of its record on";
    ["move 9 to used", beyond].iter().for_each(|t| told(t));
    let many = with("           display \"amounts", "           move 9 to used.\n           display \"amounts");
    for dialect in ["MF", "IBM", "GC"] {
        for (o, _) in in_the_ways(&work.join(dialect), "shows.cbl", &source, &["--dialect", dialect], &[]) {
            assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n") == "amounts 123\ntotal 06\n", "{dialect}: {}", shown(&o));
        }
        for (o, _) in in_the_ways(&work.join(format!("{dialect}-many")), "shows.cbl", &many, &["--dialect", dialect], &[]) {
            assert!(!o.status.success() && o.stdout.is_empty() && String::from_utf8_lossy(&o.stderr).contains(beyond), "{dialect}: {}", shown(&o));
        }
    }
    // STRING need not get to all its operands: Java finds it where the item is used, with another text.
    let (found, in_java) = ("AMOUNT goes up to byte 9, but there are only 3 bytes from the address of its record on", "a record is used up to byte 9 of its storage, which has only 3 bytes");
    let (shown_item, string) = ("01 shown pic x", "string amount(9) delimited by size into shown");
    [shown_item, string, in_java].iter().for_each(|t| told(t));
    let strings = with("           display \"amounts", &format!("           move 9 to used.\n           {string}.\n           display \"amounts"))
        .replacen("       linkage section.\n", &format!("       {shown_item}.\n       linkage section.\n"), 1);
    for dialect in ["MF", "IBM", "GC"] {
        for (o, _) in in_the_ways(&work.join(format!("{dialect}-string")), "shows.cbl", &strings, &["--dialect", dialect], &[]) {
            let errors = String::from_utf8_lossy(&o.stderr);
            assert!(!o.status.success() && o.stdout.is_empty() && (errors.contains(found) || errors.contains(in_java)), "{dialect}: {}", shown(&o));
        }
    }
    let working = with("       linkage section.\n", "");
    let inside = with("       01 amounts.\n", "       01 amounts.\n          03 how-many   pic 9.\n").replacen("depending on used", "\n              depending on how-many", 1).replacen("           display \"amounts", "           move \"212\" to amounts.\n           display \"amounts", 1);
    let content = with("using used amounts", "using used by content amounts");
    let allocate = with("allocate needed characters returning at-table", "allocate amounts");
    let index = format!("      $SET OLDINDEX\n{}", with("depending on used", "\n              depending on used indexed by at-one"));
    let unbounded = "which this dialect or release does not have";
    for (name, dialect, source, message) in [
        ("old", "MF:VC-2.3-U2", &source, unbounded),
        ("iso", "ISO:1985", &source, unbounded),
        ("working", "MF", &working, "has OCCURS UNBOUNDED, which only an item of the LINKAGE SECTION can have"),
        ("content", "MF", &content, "cannot be passed BY CONTENT, as it has OCCURS UNBOUNDED"),
        ("allocate", "MF", &allocate, "cannot be in ALLOCATE, as it has OCCURS UNBOUNDED"),
        ("inside", "MF", &inside, "has OCCURS UNBOUNDED and the number of its occurrences in it"),
        ("inside-point", "MF", &inside, "URR069"),
        ("inside-gc", "GC", &inside, "has OCCURS UNBOUNDED and the number of its occurrences in it"),
        ("index", "MF", &index, "the index … of a table of more than 65535, with OLDINDEX"),
    ] {
        told(message);
        let here = work.join(name);
        fs::create_dir_all(&here).unwrap();
        fs::write(here.join("shows.cbl"), source).unwrap();
        for way in [&["run"][..], &["compile", "-o", "program"], &["java", "-o", "."]] {
            let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(way).args(["--dialect", dialect, "shows.cbl"]).current_dir(&here).stdin(Stdio::null()).output().unwrap();
            let errors = String::from_utf8_lossy(&o.stderr).into_owned();
            assert!(!o.status.success() && o.stdout.is_empty() && message.split(" … ").all(|m| errors.contains(m)), "{name}: {way:?}: {}", shown(&o));
        }
    }
    // The length by the number before the statement: for IBM (p. 210), and for Micro Focus only if the point is accepted.
    let accepted = "--unspecified URR069=unguaranteed";
    told(accepted);
    let mut whole = inside.replacen("           move \"212\" to amounts.\n", "", 1);
    for (a, b) in [("move 1 to amount(1).", "move 2 to how-many."), ("           move 2 to amount(2).\n", ""), ("move 3 to amount(3).", "move \"212\" to amounts.")] {
        assert!(whole.contains(a), "{a}");
        whole = whole.replacen(a, b, 1);
    }
    for (name, args) in [("whole-ibm", vec!["--dialect", "IBM"]), ("whole-mf", [&["--dialect", "MF"][..], &accepted.split(' ').collect::<Vec<_>>()].concat())] {
        for (o, _) in in_the_ways(&work.join(name), "shows.cbl", &whole, &args, &[]) {
            assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n") == "amounts 212\ntotal 05\n", "{name}: {}", shown(&o));
        }
        let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg("run").args(&args).arg("shows.cbl").current_dir(work.join(name)).stdin(Stdio::null()).output().unwrap();
        assert_eq!(String::from_utf8_lossy(&o.stderr).contains("warning: URR069 "), name == "whole-mf", "{name}: {}", shown(&o));
    }
    fs::remove_dir_all(&work).unwrap();
}

/// `docs/using/table-bounds.md`: a subscript beyond its table with and without NOBOUND and NOBOUNDOPT (HRCDRHCDIR1H, HRCDRHCDIR1I).
/// A subscript which is no `int` ends it in the three ways. SSRANGE after NOBOUND sets BOUND at once (HRCDRHCDIR6Q),
/// which a later NOBOUND resets (HRCDRHCDIR0X).
#[test]
fn subscripts_outside_as_the_guide_tells_hrcdrhcdir1i_hrcdrhcdir6q() {
    let (pages, source) = guide("table-bounds.md", "cobol");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("table-bounds-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    let text = "a subscript of E is 5, and has to be from 1 to 3";
    let alone = format!("{text}: with NOBOUND, what is behind a table is read only with NOBOUNDOPT too (HRCDRHCDIR1I)");
    assert!(pages.iter().all(|p| ["`Y`", &format!("`{text}`"), &format!("`{alone}`")].iter().all(|t| p.contains(t))));
    let (_, plain) = source.split_once('\n').unwrap();
    let nested = block_after(&pages, ["Example", "示例", "例"], 1);
    let within = "a subscript of B is 4, and has to be from 1 to 3";
    assert!(nested.contains("b(1 i)") && pages.iter().all(|p| p.contains("`b(2 i)`") && p.contains(&format!("`{within}`"))));
    let storage = block_after(&pages, ["Example", "示例", "例"], 2);
    let passed = "E goes up to byte 5, but the program was called with something of 4 bytes";
    assert!(pages.iter().all(|p| [passed, "subtract 2 from i."].iter().all(|t| p.contains(&format!("`{t}`")))));
    let wide = block_after(&pages, ["In translated Java", "翻译成的 Java", "変換した Java"], 0);
    let beyond = "a subscript of E is 4294967297, and has to be from 1 to 3";
    assert!(wide.contains("e(i)") && pages.iter().all(|p| p.contains(&format!("`{beyond}`"))));
    let cases = [
        ("wide", wide, "", beyond),
        ("both", source.clone(), "Y", text),
        ("plain", plain.to_string(), "", text),
        ("alone", source.replace(" NOBOUNDOPT", ""), "", &alone),
        ("nested", nested.clone(), "4", within),
        ("storage", storage.clone(), "E\nY", ""),
        ("storage-out", storage.replace("           subtract 2 from i.\n", ""), "E", passed),
        ("nested-out", nested.replace("b(1 i)", "b(2 i)"), "", within),
    ];
    let ends = ["wide", "plain", "alone", "nested-out", "storage-out"];
    for (name, source, shows, told) in cases {
        // The class of Java has the name of the program.
        let program = source.split("program-id. ").nth(1).unwrap().split('.').next().unwrap();
        let all = in_the_ways(&work.join(name), &format!("{program}.cbl"), &source, &["--dialect", "MF"], &[]);
        let java = all.len() - 1;
        for (i, (o, _)) in all.iter().enumerate() {
            // Java does not say which directive lets the subscript go further.
            let told = if i == java { told.split(": with NOBOUND").next().unwrap() } else { told };
            let is_right = String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n").trim_end() == shows && o.status.success() == !ends.contains(&name);
            assert!(is_right && (o.status.success() || String::from_utf8_lossy(&o.stderr).contains(told)), "{name}, way {i}: {}", shown(o));
        }
    }
    let ordered = block_after(&pages, ["NOBOUND before SSRANGE", "NOBOUND 写在 SSRANGE 之前", "SSRANGE より前の NOBOUND"], 0);
    let (written, turned) = ("$SET NOBOUND NOBOUNDOPT SSRANGE\"1\"", "$SET SSRANGE\"1\" NOBOUND NOBOUNDOPT");
    assert!(ordered.contains(written) && pages.iter().all(|p| p.contains(&format!("`{turned}`"))));
    for dialect in ["MF:VC-2.3-U2", "MF:VC-6.0", "MF:VC-7.0", "MF"] {
        for (name, source, shows) in [("checked", ordered.clone(), ""), ("unchecked", ordered.replace(written, turned), "Y")] {
            for (i, (o, _)) in in_the_ways(&work.join(name), "ordered.cbl", &source, &["--dialect", dialect, "--rules", "MF"], &[]).iter().enumerate() {
                let is_right = String::from_utf8_lossy(&o.stdout).trim_end() == shows && o.status.success() == (name == "unchecked");
                assert!(is_right && (o.status.success() || String::from_utf8_lossy(&o.stderr).contains(text)), "{name}, {dialect}, way {i}: {}", shown(o));
            }
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// `docs/using/initialize-depending.md`: INITIALIZE of a group with OCCURS DEPENDING ON by the dialect and its version, what is refused,
/// and what it says to write (HRLHLHPDF90B; lrpdf9 of Net Express 3.1; Enterprise COBOL 6.4 Language Reference, p. 351; X3.23-1985 VI-91).
#[test]
fn initialize_of_a_variable_group_as_the_guide_tells_hrlhlhpdf90b_lrpdf9() {
    let (pages, source) = guide("initialize-depending.md", "cobol");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("initialize-depending-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    let shows = |name: &str, args: &[&str], source: &str, line: &str, told: &str| {
        for (o, _) in in_the_ways(&work.join(name), "shows.cbl", source, args, &[]) {
            assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).trim_end() == line, "{name}: {}", shown(&o));
        }
        // The program tells what it was accepted with where it is made; `run` makes it.
        let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg("run").args(args).arg("shows.cbl").current_dir(work.join(name)).stdin(Stdio::null()).output().unwrap();
        assert!(String::from_utf8_lossy(&o.stderr).contains(told), "{name}: {}", shown(&o));
    };
    for (name, dialect, line) in [("mf", "MF", "00000"), ("11", "MF:VC-11.0", "00000"), ("2.3", "MF:VC-2.3-U2", "00345")] {
        let named = |p: &String| p.lines().any(|l| l.starts_with('|') && l.contains(&format!("`{dialect}`")) && l.ends_with(&format!("| `{line}` |")));
        assert!(pages.iter().all(named), "{dialect}");
        shows(name, &["--dialect", dialect], &source, line, "");
    }
    let slides = format!("      $SET ODOSLIDE\n{source}");
    // What it is refused with needs no linker: before the options of one are asked for.
    let refused = |name: &str, args: &[&str], source: &str, message: &str| {
        let here = work.join(name);
        fs::create_dir_all(&here).unwrap();
        fs::write(here.join("shows.cbl"), source).unwrap();
        for way in [&["run"][..], &["compile", "-o", "program"], &["java", "-o", "."]] {
            let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(way).args(args).arg("shows.cbl").current_dir(&here).stdin(Stdio::null()).output().unwrap();
            assert!(!o.status.success() && o.stdout.is_empty() && String::from_utf8_lossy(&o.stderr).contains(message), "{name}: {way:?}: {}", shown(&o));
        }
    };
    for (name, args, source, row) in [
        ("slides", &["--dialect", "MF"][..], &slides, "`MF`"),
        ("ne", &["--dialect", "MF:NE-3.1", "--rules", "MF"], &source, "`MF:NE-3.1`"),
        ("ibm", &["--dialect", "IBM"], &source, "`IBM`"),
        ("iso", &["--dialect", "ISO:1985"], &source, "`ISO:1985`"),
    ] {
        let message = |p: &String| {
            let line = p.lines().find(|l| l.starts_with('|') && l.contains(row) && l.contains("INITIALIZE cannot be used")).unwrap_or_else(|| panic!("{row}"));
            line.rsplit_once("| `").unwrap().1.trim_end_matches("` |").to_string()
        };
        let messages = pages.each_ref().map(message);
        assert!(messages.iter().all(|m| *m == messages[0]), "{messages:?}");
        refused(name, args, source, &messages[0]);
    }
    // With ODOSLIDE before 7.0 no page settles it.
    let accepted = ["--unspecified", "URR059=unguaranteed"];
    assert!(pages.iter().all(|p| p.contains(&format!("`{}`", accepted.join(" ")))));
    refused("slides-2.3", &["--dialect", "MF:VC-2.3-U2"], &slides, "URR059");
    shows("slides-2.3-accepted", &[&["--dialect", "MF:VC-2.3-U2"][..], &accepted[..]].concat(), &slides, "00345", "URR059");
    // With its rule file as before, with ODOSLIDE if the point is accepted.
    let (_, toml) = guide("initialize-depending.md", "toml");
    for (set, dialect) in [("MF", "MF"), ("IBM", "IBM"), ("ISO1985", "ISO:1985")] {
        let rules = work.join(format!("{set}.toml"));
        assert!(toml.contains("extends = [\"MF\"]") && pages.iter().all(|p| p.contains(&format!("`{set}`"))), "{set}");
        fs::write(&rules, toml.replace("\"MF\"", &format!("\"{set}\""))).unwrap();
        shows(&format!("rules-{set}"), &["--rules", rules.to_str().unwrap(), "--dialect", dialect], &source, "00345", "");
        if set == "MF" {
            let args = ["--rules", rules.to_str().unwrap(), "--dialect", dialect];
            refused("rules-slides", &args, &slides, "URR059");
            shows("rules-slides-accepted", &[&args[..], &accepted[..]].concat(), &slides, "00345", "URR059");
        }
    }
    // One by one, as the guide says.
    let (item, each) = ("       01 used          pic 9 value 5.\n", "           initialize amounts.\n");
    assert!(slides.contains(item) && slides.contains(each));
    let by_one = "           perform varying i from 1 by 1 until i > used\n             move 0 to amount(i)\n           end-perform.\n";
    let by_one = |s: &str, first: &str| s.replace(item, &format!("{item}       01 i             pic 9.\n")).replace(each, &format!("{first}{by_one}"));
    assert!(pages.iter().all(|p| p.contains("`perform varying i from 1 by 1 until i > used`") && p.contains("`move 0 to amount(i)`")));
    for (name, args, source) in [
        ("each", &["--dialect", "MF"][..], &source),
        ("each-2.3", &["--dialect", "MF:VC-2.3-U2"], &source),
        ("each-ne", &["--dialect", "MF:NE-3.1", "--rules", "MF"], &source),
        ("each-slides", &["--dialect", "MF"], &slides),
        ("each-ibm", &["--dialect", "IBM"], &source),
        ("each-iso", &["--dialect", "ISO:1985"], &source),
    ] {
        shows(name, args, &by_one(source, ""), "00345", "");
        shows(&format!("{name}-all"), args, &by_one(source, "           move 5 to used.\n"), "00000", "");
    }
    fs::remove_dir_all(&work).unwrap();
}

/// `docs/using/report-totals.md`: GENERATE of a report adds what UPON its only DETAIL has, and prints the total only (HRLHLHRWRI11); with two
/// DETAILs it is refused, and the page tells what to write.
#[test]
fn totals_of_a_report_as_the_guide_tells_hrlhlhrwri11() {
    let (pages, source) = guide("report-totals.md", "cobol");
    let hidden = pages.each_ref().map(|p| p.split("```cobol\n").nth(2).unwrap().split_once("```").unwrap().0);
    assert!(hidden.iter().all(|h| *h == hidden[0]));
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("report-totals-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    let rules = work.join("unix-mf.toml");
    fs::write(&rules, RULES).unwrap();
    let all: [&[&str]; 3] = [&["--dialect", "MF", "--rules", rules.to_str().unwrap()], &["--dialect", "IBM"], &["--dialect", "ISO:1985"]];
    let changed = |source: &str, a: &str, b: &str| {
        assert!(source.contains(a), "{a}");
        source.replace(a, b)
    };
    let total = "total   350";
    assert!(pages.iter().all(|p| p.contains(&format!("| `total     0` | `{total}` |"))));
    let start = "       procedure division.\n           open output list-file.\n";
    let suppressed = changed(&changed(&source, start, hidden[0]), "generate sales-list", "generate sale");
    // A second DETAIL, which no statement names.
    let two = |source: &str| changed(source, "       01 type control", "       01 other type detail line plus 1.\n          03 column 1  pic x value \"o\".\n       01 type control");
    let message = "the report SALES-LIST has more than one DETAIL, and then GENERATE has to name one of them and not the report";
    assert!(pages.iter().all(|p| p.contains(&format!("`{message}`"))));
    for (n, args) in all.into_iter().enumerate() {
        for (name, source) in [("report", &source), ("suppressed", &suppressed), ("suppressed-of-two", &two(&suppressed))] {
            for (o, files) in in_the_ways(&work.join(format!("{name}-{n}")), "sales.cbl", source, args, &[]) {
                assert!(o.status.success(), "{name}: {}", shown(&o));
                assert_eq!(String::from_utf8_lossy(&files["sales.txt"]).replace("\r\n", "\n"), format!("{total}\n"), "{name} {args:?}");
            }
        }
        // IBM has several DETAILs there (SC26-4301-03, p. 214).
        if args.contains(&"IBM") {
            for (o, files) in in_the_ways(&work.join("two-ibm"), "sales.cbl", &two(&source), args, &[]) {
                assert!(o.status.success(), "{}", shown(&o));
                assert_eq!(String::from_utf8_lossy(&files["sales.txt"]).replace("\r\n", "\n"), format!("{total}\n"));
            }
            // Without UPON only the DETAILs count which have the item as SOURCE (SC26-4301-03, p. 183).
            let each = two(&source).replacen("generate sales-list", "generate sale", 1).replacen("generate sales-list", "generate other", 1);
            for (name, upon, total) in [("source-ibm", "", "total   100"), ("upon-ibm", " upon sale other", "total   350")] {
                assert!(pages.iter().all(|p| p.contains(&format!("`{total}`")) && p.contains("`upon sale other`")));
                for (o, files) in in_the_ways(&work.join(name), "sales.cbl", &changed(&each, " upon sale", upon), args, &[]) {
                    assert!(o.status.success(), "{name}: {}", shown(&o));
                    assert_eq!(String::from_utf8_lossy(&files["sales.txt"]).replace("\r\n", "\n"), format!("sale    100\no\n{total}\n"), "{name}");
                }
            }
            continue;
        }
        let refused = work.join(format!("refused-{n}"));
        fs::create_dir_all(&refused).unwrap();
        fs::write(refused.join("sales.cbl"), two(&source)).unwrap();
        let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg("run").args(args).arg("sales.cbl").current_dir(&refused).stdin(Stdio::null()).output().unwrap();
        assert!(!o.status.success() && String::from_utf8_lossy(&o.stderr).contains(message), "{}", shown(&o));
        assert!(!refused.join("sales.txt").exists(), "nothing runs before it is refused");
    }
    fs::remove_dir_all(&work).unwrap();
}

/// `docs/using/report-totals.md`, two reports with the same names: `sale of north-list` in GENERATE, UPON and USE BEFORE REPORTING, and
/// `sold of south-list` (HRLHLHRWRI17, HRLHLHRWRI10, HRLHLHRWRI1C, HRLHLHRWRI0Q; X3.23-1985, XIII-22, 52 and 66; SC26-4301-03, pp. 51, 168,
/// 213 and 312), what is refused, and who is affected.
#[test]
fn names_of_two_reports_as_the_guide_tells_hrlhlhrwri17() {
    let (pages, _) = guide("report-totals.md", "cobol");
    let blocks = pages.each_ref().map(|p| p.split("```cobol\n").nth(3).unwrap().split_once("```").unwrap().0);
    assert!(blocks.iter().all(|b| *b == blocks[0]));
    let source = blocks[0];
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("report-names-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    let rules = work.join("unix-mf.toml");
    fs::write(&rules, RULES).unwrap();
    let rules = rules.to_str().unwrap();
    let changed = |source: &str, a: &str, b: &str| {
        assert!(source.contains(a), "{a}");
        source.replace(a, b)
    };
    let runs_with = |name: &str, args: &[&str], source: &str, copybooks: &[(&str, &[u8])], (first, shown_there): (&str, &str)| {
        for (o, files) in in_the_ways(&work.join(name), "regions.cbl", source, args, copybooks) {
            assert!(o.status.success(), "{name}: {}", shown(&o));
            assert_eq!(String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n"), shown_there, "{name}");
            let text = |file: &str| String::from_utf8_lossy(&files[file]).replace("\r\n", "\n");
            assert_eq!([text("north.txt"), text("south.txt")], [format!("{first}    100\ntotal   100\n"), "sale    250\nsale    250\ntotal   500\n".to_string()], "{name}");
        }
        let folder = work.join(name);
        copybooks.iter().for_each(|(n, content)| fs::write(folder.join(n), content).unwrap());
        let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg("check").args(args).args(["--json", "--for", "run"]).arg("regions.cbl").current_dir(&folder).stdin(Stdio::null()).output().unwrap();
        assert!(o.status.success(), "{name}, check: {}", shown(&o));
    };
    let runs = |name: &str, args: &[&str], source: &str, shown_there: &str| runs_with(name, args, source, &[], ("sale", shown_there));
    let refused = |name: &str, args: &[&str], source: &str, message: &str| {
        let folder = work.join(name);
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("regions.cbl"), source).unwrap();
        for command in ["run", "check", "java"] {
            let of_check: &[&str] = if command == "check" { &["--json", "--for", "run"] } else { &[] };
            let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg(command).args(args).args(of_check).arg("regions.cbl").current_dir(&folder).stdin(Stdio::null()).output().unwrap();
            let told = [o.stdout.clone(), o.stderr.clone()].map(|t| String::from_utf8_lossy(&t).to_string()).concat();
            assert!(!o.status.success() && told.contains(message), "{name}, {command}: {}", shown(&o));
        }
        assert!(!folder.join("north.txt").exists(), "{name}: nothing runs before it is refused");
    };
    assert!(pages.iter().all(|p| p.contains("`south: 500`") && p.contains("`sold of total of south-list`")));
    let ways: [(&str, &[&str]); 3] = [("mf", &["--dialect", "MF", "--rules", rules]), ("ibm", &["--dialect", "IBM"]), ("iso", &["--dialect", "ISO:1985"])];
    let by_group = changed(source, "move sold of south-list", "move sold of total of south-list");
    // Without a report-name each form is refused.
    let ambiguous = "SALE is ambiguous: it has 2 definitions";
    assert!(pages.iter().all(|p| p.contains(&format!("`{ambiguous}`"))));
    // An item of WORKING-STORAGE with the names of the total.
    let item = "       01 shown        pic zzz9.\n";
    let alike = changed(source, item, &format!("{item}       01 total.\n          03 sold      pic 9(4) value 7.\n"));
    let alike = changed(&alike, "move sold of south-list", "move sold of total");
    let message = "SOLD OF TOTAL is ambiguous: it has 2 definitions";
    assert!(pages.iter().all(|p| p.contains(&format!("`{message}`"))));
    let renamed = changed(&alike, "          03 sold column", "          03 sold-of-list column");
    for (name, args) in ways {
        runs(name, args, source, "south: 500\n");
        refused(&format!("generate-{name}"), args, &changed(source, "generate sale of north-list", "generate sale"), ambiguous);
        // In a clause it is that of the own report.
        let own = changed(&changed(source, "upon sale of north-list", "upon sale"), "upon sale of south-list", "upon sale");
        runs(&format!("upon-{name}"), args, &own, "south: 500\n");
        // A total of the other report in SOURCE and CONTROL, and what to write.
        let kept = changed(&changed(source, item, &format!("{item}       01 carried     pic 9(4) value 0.\n")), "          03 sold column 8 pic zzz9\n             sum amount upon sale of south-list.\n", "          03 column 8  pic zzz9 source sold.\n");
        let kept = changed(&changed(&kept, "move sold of south-list to shown", "move sold to shown"), "terminate north-list south-list", "terminate south-list north-list");
        let (of_source, of_control) = ("SOLD is an item with SUM of another report, which SOURCE cannot name", "SOLD is an item with SUM, which cannot be a control");
        assert!(pages.iter().all(|p| p.contains(&format!("`{of_source}`")) && p.contains(&format!("`{of_control}`")) && p.contains("`move sold to carried`")));
        let south = |total: u32, source: &str| {
            for (o, files) in in_the_ways(&work.join(format!("other-{name}")), "regions.cbl", source, args, &[]) {
                assert!(o.status.success(), "{name}: {}", shown(&o));
                let text = |file: &str| String::from_utf8_lossy(&files[file]).replace("\r\n", "\n");
                assert_eq!([text("north.txt"), text("south.txt")], ["sale    100\ntotal   100\n".to_string(), format!("sale    250\nsale    250\ntotal   {total}\n")], "{name}");
            }
        };
        let by_item = changed(&changed(&kept, "source sold", "source carried"), "           terminate", "           move sold to carried\n           terminate");
        south(100, &by_item);
        let control = changed(&changed(&by_item, "rd south-list control is final", "rd south-list control is sold"), "01 total type control footing final line plus 1.\n          03 column 1  pic x(6) value \"total\".\n          03 column 8  pic zzz9 source carried", "01 total type control footing sold line plus 1.\n          03 column 1  pic x(6) value \"total\".\n          03 column 8  pic zzz9 source carried");
        let by_control = changed(&changed(&control, "control is sold", "control is carried"), "footing sold", "footing carried");
        // As the page writes it: before each GENERATE of the report.
        let by_control = by_control.replace("           move sold to carried\n", "").replace("           generate sale of south-list\n", "           move sold to carried\n           generate sale of south-list\n");
        assert_eq!(by_control.matches("move sold to carried\n           generate").count(), 2);
        south(100, &by_control);
        if name == "ibm" {
            south(100, &kept);
        } else {
            refused(&format!("source-{name}"), args, &kept, of_source);
            refused(&format!("control-{name}"), args, &control, of_control);
        }
        if name == "ibm" {
            refused("group-ibm", args, &by_group, "SOLD OF TOTAL OF SOUTH-LIST is not defined");
            runs("alike-ibm", args, &alike, "south:   7\n");
        } else {
            runs(&format!("group-{name}"), args, &by_group, "south: 500\n");
            // The total has two definitions in the reports and one in WORKING-STORAGE.
            refused(&format!("alike-{name}"), args, &alike, &message.replace('2', "3"));
            runs(&format!("renamed-{name}"), args, &renamed, "south:   7\n");
        }
    }
    // A total of what the other report prints: the block of the page, with two groups of south-list, each with its own amounts.
    let blocks = pages.each_ref().map(|p| p.split("```cobol\n").nth(4).unwrap().split_once("```").unwrap().0);
    assert!(blocks.iter().all(|b| *b == blocks[0]));
    let body = |add: &str| format!("       main section.\n       start-it.\n           open output north-file south-file\n           initiate north-list south-list\n           generate sale of north-list{add}\n           generate sale of south-list\n           move 2 to area-code\n           move 250 to amount\n           generate sale of north-list{add}\n           generate sale of south-list\n           terminate north-list south-list\n           close north-file south-file\n           goback.\n");
    let data = source.split_once("       procedure division.\n").unwrap().0;
    let data = changed(data, item, "       01 area-code    pic 9 value 1.\n       01 carried      pic 9(4) value 0.\n       01 all-sold     pic 9(4) value 0.\n");
    let data = changed(&changed(&data, "control is final", "control is area-code"), "control footing final", "control footing area-code");
    let data = changed(&data, "          03 sold column 8 pic zzz9\n             sum amount upon sale of south-list.\n", "          03 column 8  pic zzz9 source all-sold.\n");
    let first = blocks[0].find("       add-north section.").unwrap()..blocks[0].find("       south-total section.").unwrap();
    let without_first = blocks[0].replace(&blocks[0][first], "");
    for (name, args) in ways {
        // With UPON the second amount is added before the total of the first group is printed only if its GENERATE comes first.
        for (form, block, add, totals) in [("rolled", blocks[0], "", [100, 250]), ("upon", without_first.as_str(), "\n           add amount to carried", [350, 0])] {
            for (o, files) in in_the_ways(&work.join(format!("{form}-{name}")), "regions.cbl", &format!("{data}{block}{}", body(add)), args, &[]) {
                assert!(o.status.success(), "{form} {name}: {}", shown(&o));
                assert_eq!(String::from_utf8_lossy(&files["south.txt"]).replace("\r\n", "\n"), format!("sale    100\ntotal  {:>4}\nsale    250\ntotal  {:>4}\n", totals[0], totals[1]), "{form} {name}");
            }
        }
    }
    // REPORT-063: one copybook has the DETAIL of both reports.
    let detail = source.split_once("rd north-list control is final.\n").unwrap().1.split_once("       01 total").unwrap().0;
    assert_eq!(source.matches(detail).count(), 2);
    let copybook = detail.replace("\"sale\"", ":WORD:");
    let copy = |word: &str| format!("       copy \"sale.cpy\" replacing ==:WORD:== by ==\"{word}\"==.\n");
    let copied = source.replacen(detail, &copy("sold"), 1).replacen(detail, &copy("sale"), 1);
    let args = ["--dialect", "MF", "--rules", rules, "--preprocess", "-I", "."];
    runs_with("copied", &args, &copied, &[("sale.cpy", copybook.as_bytes())], ("sold", "south: 500\n"));
    // A copybook has the RD with the item with SUM (as REPORT-068).
    let north = &source[source.find("       rd north-list").unwrap()..source.find("       rd south-list").unwrap()];
    let copied = changed(source, north, "       copy \"north.cpy\".\n");
    runs_with("copied-rd", &args, &copied, &[("north.cpy", north.as_bytes())], ("sale", "south: 500\n"));
    // The rules for reports decide, and not the dialect.
    refused("mf-as-ibm", &["--dialect", "MF", "--rules", "IBM"], &by_group, "SOLD OF TOTAL OF SOUTH-LIST is not defined");
    refused("gc", &["--dialect", "GC"], source, "SALE OF NORTH-LIST is not defined");
    fs::remove_dir_all(&work).unwrap();
}

/// `docs/using/occurs-count.md`: a number of occurrences below the first number of OCCURS ends the run, by the dialect, and what the page says
/// to write (HRLHLHPDF40F; abk1742952287635; Enterprise COBOL 6.4 Language Reference, p. 205; X3.23-1985 VI-27; cobc 3.2).
#[test]
fn numbers_of_occurrences_as_the_guide_tells_hrlhlhpdf40f() {
    let (pages, source) = guide("occurs-count.md", "cobol");
    // The first block is the setting of a project, the second the rule file; the second program has its number set by a CALL.
    let (_, setting) = guide("occurs-count.md", "toml");
    let second = |kind: &str| {
        let blocks = pages.each_ref().map(|p| p.split(&format!("```{kind}\n")).nth(2).unwrap().split_once("```").unwrap().0);
        assert!(blocks.iter().all(|b| *b == blocks[0]), "{kind}");
        blocks[0].to_string()
    };
    let (toml, calls) = (second("toml"), second("cobol"));
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("occurs-count-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    let shows = |name: &str, args: &[&str], source: &str, line: &str| {
        for (o, _) in in_the_ways(&work.join(name), "shows.cbl", source, args, &[]) {
            assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).trim_end_matches(['\r', '\n']) == line, "{name}: {}", shown(&o));
        }
    };
    let ends = |name: &str, args: &[&str], source: &str, message: &str| {
        assert!(pages.iter().all(|p| p.contains(&format!("`{message}`"))), "{message}");
        for (o, _) in in_the_ways(&work.join(name), "shows.cbl", source, args, &[]) {
            assert!(!o.status.success() && o.stdout.is_empty() && String::from_utf8_lossy(&o.stderr).contains(message), "{name}: {}", shown(&o));
            assert!(String::from_utf8_lossy(&o.stderr).contains("(URR060 "), "{name}: {}", shown(&o));
        }
    };
    // The setting which the page names first.
    let accepted = "--unspecified URR060=unguaranteed";
    assert!(pages.iter().all(|p| p.contains(&format!("`{accepted}`")) && p.contains(&format!("cobaltite run --dialect IBM {accepted} shows.cbl"))));
    let warns = |name: &str, args: &[&str], source: &str, line: &str| {
        for (o, _) in in_the_ways(&work.join(name), "shows.cbl", source, &[args, &["--unspecified", "URR060=unguaranteed"]].concat(), &[]) {
            assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).trim_end_matches(['\r', '\n']) == line, "{name}: {}", shown(&o));
            assert!(String::from_utf8_lossy(&o.stderr).contains("warning: URR060 "), "{name}: {}", shown(&o));
        }
    };
    let (below, none) = ("the number of occurrences in AMOUNTS is 1, and has to be from 2 to 5", "the number of occurrences in AMOUNTS is 0, and has to be from 1 to 5");
    let changed = |a: &str, b: &str| {
        assert!(source.contains(a), "{a}");
        source.replace(a, b)
    };
    let zero = |least: &str| changed("occurs 2 to 5", least).replace("move 1 to used", "move 0 to used");
    for (name, dialect, set) in [("mf", "MF", "MF"), ("mf-ne", "MF:NE-5.1", "MF"), ("ibm", "IBM", "IBM"), ("iso", "ISO:1985", "ISO1985")] {
        // Of this version the storage rules are not known: the program names those which it takes.
        let args: &[&str] = if name == "mf-ne" { &["--dialect", dialect, "--rules", "MF"] } else { &["--dialect", dialect] };
        ends(name, args, &source, below);
        match set {
            "MF" => shows(&format!("{name}-zero"), &args, &zero("occurs 1 to 5"), "amounts "),
            _ => {
                ends(&format!("{name}-zero"), &args, &zero("occurs 1 to 5"), none);
                warns(&format!("{name}-zero-accepted"), &args, &zero("occurs 1 to 5"), "amounts ");
            }
        }
        warns(&format!("{name}-accepted"), &args, &source, "amounts 1");
        // Nothing has to be accepted where the program which is called sets the number, or FROM.
        assert!(pages.iter().all(|p| p.contains("`amounts 123`") && p.contains("`write line-out from \"3123\"`")));
        shows(&format!("{name}-call"), &args, &calls, "amounts 123");
        let line_out = ["01 line-out.", "03 used pic 9.", "03 amount pic 9 occurs 2 to 5 depending on used."];
        assert!(line_out.iter().all(|l| pages.iter().all(|p| p.contains(&format!("`{l}`")))));
        let writes = format!(
            "       identification division.\n       program-id. shows.\n       environment division.\n       input-output section.\n       file-control.\n           select o assign to \"o.dat\".\n       data division.\n       file section.\n       fd o.\n       {}\n          {}\n          {}\n       procedure division.\n           open output o.\n           move 0 to used.\n           write line-out from \"3123\".\n           close o.\n           open input o.\n           read o.\n           display \"line \" line-out.\n           close o.\n           stop run.\n",
            line_out[0], line_out[1], line_out[2]
        );
        shows(&format!("{name}-from"), &args, &writes, "line 3123");
        // What the page says to write: the least number, a condition, or a rule file.
        assert!(pages.iter().all(|p| p.contains("`occurs 0 to 5 depending on used`") && p.contains("`if used >= 2`")));
        shows(&format!("{name}-least"), &args, &zero("occurs 0 to 5"), "amounts ");
        let condition = "           if used >= 2\n             display \"amounts \" amounts\n           else\n             display \"few\"\n           end-if.";
        shows(&format!("{name}-if"), &args, &changed("           display \"amounts \" amounts.", condition), "few");
        let rules = work.join(format!("{name}.toml"));
        fs::write(&rules, toml.replace("\"RM\"", &format!("\"{set}\""))).unwrap();
        shows(&format!("{name}-rules"), &["--rules", rules.to_str().unwrap(), "--dialect", dialect], &source, "amounts 1");
    }
    shows("gc", &["--dialect", "GC"], &source, "amounts 1");
    shows("gc-call", &["--dialect", "GC"], &calls, "amounts 123");
    // The setting in a project, and RM/COBOL, for which only the rule file serves (Java has not yet its signs).
    let cobaltite = |folder: &str, project: &str, args: &[&str]| {
        let folder = work.join(folder);
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("shows.cbl"), &source).unwrap();
        if !project.is_empty() {
            fs::write(folder.join("cobaltite.toml"), project).unwrap();
        }
        Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg("run").args(args).arg("shows.cbl").current_dir(&folder).stdin(Stdio::null()).output().unwrap()
    };
    let project = "[project]\nsources = [\".\"]\n\n[source]\ndialect = \"ibm\"\n\n".to_string() + &setting;
    let o = cobaltite("project", &project, &["--project", "."]);
    assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).trim_end() == "amounts 1" && String::from_utf8_lossy(&o.stderr).contains("warning: URR060 "), "{}", shown(&o));
    let o = cobaltite("rm", "", &["--dialect", "RM", "--unspecified", "URR060=unguaranteed"]);
    let errors = String::from_utf8_lossy(&o.stderr).into_owned();
    assert!(!o.status.success() && o.stdout.is_empty() && errors.contains(below) && !errors.contains("URR060"), "{}", shown(&o));
    let rules = work.join("rm.toml");
    fs::write(&rules, &toml).unwrap();
    let o = cobaltite("rm-rules", "", &["--dialect", "RM", "--rules", rules.to_str().unwrap()]);
    assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).trim_end() == "amounts 1", "{}", shown(&o));
    fs::remove_dir_all(&work).unwrap();
}

/// `docs/using/java-go-to.md`: GO TO out of WHEN of SEARCH and out of ON EXCEPTION of a CALL of a program which is not there goes to its
/// paragraph in Java too (HRLHLHPDFC01, HRLHLHPDF804).
#[test]
fn go_to_out_of_phrases_as_the_guide_tells_hrlhlhpdfc01_hrlhlhpdf804() {
    let (_, source) = guide("java-go-to.md", "cobol");
    let (_, expected) = guide("java-go-to.md", "text");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("java-go-to-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    for (o, _) in in_the_ways(&work.join("p"), "prices.cbl", &source, &["--dialect", "MF"], &[]) {
        assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n") == expected, "{}", shown(&o));
    }
    fs::remove_dir_all(&work).unwrap();
}

/// `docs/using/file-id.md`: which file a program with a name in ASSIGN and one in VALUE OF FILE-ID writes (HRLHLHPDF40S), and what
/// the page says to write.
#[test]
fn value_of_file_id_as_the_guide_tells_hrlhlhpdf40s() {
    let (pages, source) = guide("file-id.md", "cobol");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("file-id-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    for (dialect, file) in [("MF", "described.dat"), ("GC", "assigned.dat")] {
        let named = |p: &String| p.lines().any(|l| l.starts_with(&format!("| `{dialect}`")) && l.ends_with(&format!("| `{file}` |")));
        assert!(pages.iter().all(named), "{dialect}");
    }
    let clause = " value of file-id is \"described.dat\"";
    assert!(source.contains(clause));
    let (without, both) = (source.replace(clause, ""), source.replace("assigned.dat", "described.dat"));
    let programs = [("mf", "MF", &source, "described.dat"), ("2.3", "MF:VC-2.3-U2", &source, "described.dat"), ("gc", "GC", &source, "assigned.dat"), ("without", "MF", &without, "assigned.dat"), ("both", "GC", &both, "described.dat")];
    for (name, dialect, source, file) in programs {
        for (o, files) in in_the_ways(&work.join(name), "writes.cbl", source, &["--dialect", dialect], &[]) {
            assert!(o.status.success(), "{name}: {}", shown(&o));
            assert_eq!(files, BTreeMap::from([(file.to_string(), b"DONE".to_vec())]), "{name}");
        }
    }
    // The warning of the page, in the commands which it names (COBCH1658), and none where both names are the same or ASSIGN counts.
    let warning = "the file REPORT-FILE has the name in its VALUE OF FILE-ID, \"described.dat\", and not the one in ASSIGN, \"assigned.dat\"";
    assert!(pages.iter().all(|p| p.contains(&format!("`{warning}`")) && p.contains("`check.files.file-id`")));
    let told = work.join("told");
    fs::create_dir_all(&told).unwrap();
    for (dialect, source, warns) in [("MF", &source, true), ("MF", &both, false), ("GC", &source, false)] {
        fs::write(told.join("writes.cbl"), source).unwrap();
        // `compile` tells it before it asks for the options of a linker.
        for way in [&["check"][..], &["run"], &["compile", "-o", "program"], &["java", "-o", "."]] {
            let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(way).args(["--dialect", dialect, "writes.cbl"]).current_dir(&told).stdin(Stdio::null()).output().unwrap();
            let text = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
            assert_eq!(text.contains(warning), warns, "{dialect} {way:?}: {}", shown(&o));
            assert!(o.status.success() || way[0] == "compile", "{dialect} {way:?}: {}", shown(&o));
        }
    }
    // The same name in other quotes, or a word in the other case, is no other name; a literal in the other case is one.
    let item = source.replace("procedure division.", "working-storage section.\n       01 w pic x(13) value \"described.dat\".\n       procedure division.");
    let quotes = both.replace("assign to \"described.dat\"", "assign to 'described.dat'");
    let words = item.replace("assign to \"assigned.dat\"", "assign to W").replace("is \"described.dat\"", "is w");
    assert!(quotes.contains("to 'described.dat'") && words.contains("to W.") && words.contains("is w."));
    let case = both.replace("assign to \"described.dat\"", "assign to \"Described.dat\"");
    assert!(case.contains("to \"Described.dat\""));
    for (source, warns) in [(quotes, false), (words, false), (case, true)] {
        fs::write(told.join("writes.cbl"), &source).unwrap();
        let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["run", "--dialect", "MF", "writes.cbl"]).current_dir(&told).stdin(Stdio::null()).output().unwrap();
        assert!(o.status.success() && String::from_utf8_lossy(&o.stderr).contains("VALUE OF FILE-ID") == warns, "{}", shown(&o));
    }
    // The variable of the page.
    assert!(pages.iter().all(|p| p.contains("`dd_described.dat`")));
    let here = work.join("mapped");
    fs::create_dir_all(&here).unwrap();
    fs::write(here.join("writes.cbl"), &source).unwrap();
    let mut run = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
    let o = run.args(["run", "--dialect", "MF", "writes.cbl"]).current_dir(&here).env("dd_described.dat", "other.dat").stdin(Stdio::null()).output().unwrap();
    assert!(o.status.success() && here.join("other.dat").exists() && !here.join("described.dat").exists(), "{}", shown(&o));
    fs::remove_dir_all(&work).unwrap();
}

/// `docs/using/files.md`: the status of `OPEN OUTPUT` with a folder (run-time errors 009 and 021, emrunt), what to write for
/// `WRITE AFTER ADVANCING` of a line sequential file (HRLHLHPDFC0E), and the settings `URR014` and `URR015`, which are no points
/// any more (X3.23-1985 VII-51, X-34).
#[test]
fn files_as_the_guide_tells() {
    let (pages, opens) = guide("files.md", "cobol");
    let lines = pages[0].split("```cobol\n").nth(2).unwrap().split_once("```").unwrap().0.to_string();
    assert!(pages.iter().all(|p| p.contains(&lines)));
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("files-guide-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    let rules = work.join("unix-mf.toml");
    fs::write(&rules, RULES).unwrap();
    let args = ["--dialect", "MF", "--rules", rules.to_str().unwrap()];
    let all = |source: &str, args: &[&str]| in_the_ways(&work.join("p"), "opens.cbl", source, args, &[]);
    // The statuses of its table, and a folder: the current one.
    for (source, line) in [(opens.clone(), "the folder is not there"), (opens.replace("reports/list.txt", "."), "the name is that of a folder"), (opens.replace("reports/", ""), "open")] {
        for (o, _) in all(&source, &args) {
            assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).trim_end() == line, "{line}: {}", shown(&o));
        }
    }
    let program = lines.replace("lines2", "opens");
    for (o, files) in all(&program, &args) {
        assert!(o.status.success() && files.get("list.txt").is_some_and(|f| f == b"Title\n\nfirst line\n"), "{} {files:?}", shown(&o));
    }
    // On Windows, where the empty line is refused by default, and as a record of spaces is not.
    let on_windows = work.join("windows-mf.toml");
    fs::write(&on_windows, RULES_OF_WINDOWS).unwrap();
    let windows = ["--dialect", "MF", "--rules", on_windows.to_str().unwrap()];
    let spaces = pages[0].split("```cobol\n").nth(3).unwrap().split_once("```").unwrap().0.to_string();
    assert!(pages.iter().all(|p| p.contains(&spaces)));
    let title = "           move \"Title\" to r\n           write r before advancing 2 lines\n";
    assert!(program.contains(title));
    for (args, end) in [(&args, "\n"), (&windows, "\r\n")] {
        for (o, files) in all(&program.replace(title, &spaces), args) {
            assert!(o.status.success() && files.get("list.txt").is_some_and(|f| *f == format!("Title{end}{end}first line{end}").into_bytes()), "{} {files:?}", shown(&o));
        }
    }
    // What is refused, with the message there, and accepted.
    let after = program.replace("before advancing", "after advancing");
    let run = |source: &str, more: &[&str]| {
        fs::write(work.join("a.cbl"), source).unwrap();
        Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg("run").args(args).args(more).arg("a.cbl").current_dir(&work).output().unwrap()
    };
    let refused = run(&after, &[]);
    let quoted = |start: &str| pages.each_ref().map(|p| p.lines().find(|l| l.starts_with(start)).unwrap().to_string());
    for message in quoted("not supported: WRITE AFTER") {
        assert!(!refused.status.success() && String::from_utf8_lossy(&refused.stderr).contains(&format!("{message} (UFI042 ")), "{}", shown(&refused));
    }
    fs::write(work.join("b.cbl"), &program).unwrap();
    let refused = Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg("run").args(windows).arg("b.cbl").current_dir(&work).output().unwrap();
    for message in quoted("not supported: WRITE BEFORE ADVANCING 2") {
        assert!(!refused.status.success() && String::from_utf8_lossy(&refused.stderr).contains(&format!("{message} (UFI042 ")), "{}", shown(&refused));
    }
    assert!(!work.join("list.txt").exists());
    for (o, files) in all(&program, &[&windows[..], &["--unspecified", "UFI042=unguaranteed"]].concat()) {
        assert!(o.status.success() && files.get("list.txt").is_some_and(|f| f == b"Title\r\n\r\nfirst line\r\n"), "{} {files:?}", shown(&o));
    }
    for (o, files) in all(&after, &[&args[..], &["--unspecified", "UFI042=unguaranteed"]].concat()) {
        assert!(o.status.success() && files.get("list.txt").is_some_and(|f| f == b"\n\nTitle\nfirst line\n"), "{} {files:?}", shown(&o));
    }
    // COBOL 3.2 (file.1) has no ADVANCING for such a file.
    let old = run(&program, &["--dialect", "MF:COBOL-3.2"]);
    for message in quoted("WRITE with ADVANCING") {
        assert!(!old.status.success() && String::from_utf8_lossy(&old.stderr).contains(&message), "{}", shown(&old));
    }
    for (code, message) in ["URR014", "URR015"].into_iter().flat_map(|code| quoted("URR014 is").map(|m| (code, m.replace("URR014", code)))) {
        let o = run(&program, &["--unspecified", &format!("{code}=unguaranteed")]);
        assert!(!o.status.success() && String::from_utf8_lossy(&o.stderr).contains(&message), "{}", shown(&o));
    }
    // The long name which the page has, for the same setting.
    let long = "unspecified.run.declaratives-after-close-mf";
    assert!(pages.iter().all(|p| p.contains(long)));
    let o = run(&program, &["--unspecified", &format!("{long}=unguaranteed")]);
    assert!(!o.status.success() && String::from_utf8_lossy(&o.stderr).contains(&format!("{long} is no longer a point, so remove this setting")), "{}", shown(&o));
    // USE for a file of SORT (HRLHLHPDFC04): executed, and what is told when it comes back.
    let sorts = pages[0].split("```cobol\n").nth(4).unwrap().split_once("```").unwrap().0.to_string();
    assert!(pages.iter().all(|p| p.contains(&sorts)));
    let sorts = sorts.replace("sorts.", "opens.");
    for (o, _) in all(&sorts, &args) {
        assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).trim_end() == "in.txt: status 35", "{}", shown(&o));
    }
    let returns = sorts.replacen("file-state\n           stop run.\n", "file-state.\n", 1);
    assert_ne!(returns, sorts);
    let goes_on = |all: Vec<(Output, BTreeMap<String, Vec<u8>>)>| {
        for (o, files) in all {
            let out = String::from_utf8_lossy(&o.stdout).lines().map(str::trim_end).collect::<Vec<_>>().join("/");
            assert!(o.status.success() && out == "in.txt: status 35/sorted" && files.get("out.txt").is_some_and(Vec::is_empty), "{} {files:?}", shown(&o));
        }
    };
    goes_on(all(&returns, &args));
    let merges = returns
        .replace("sort sort-file on", "merge sort-file on")
        .replace("using in-file giving", "using in-file in-2 giving")
        .replace("           select sort-file", "           select optional in-2 assign to \"in2.txt\"\n               organization line sequential.\n           select sort-file")
        .replace("       fd out-file.", "       fd in-2.\n       01 in-2-rec      pic x(20).\n       fd out-file.");
    for message in quoted("not supported: going on") {
        for (o, _) in all(&merges, &args) {
            assert!(!o.status.success() && String::from_utf8_lossy(&o.stderr).contains(&format!("{message} (UFI043 ")), "{}", shown(&o));
        }
    }
    goes_on(all(&merges, &[&args[..], &["--unspecified", "UFI043=unguaranteed"]].concat()));
    // OPEN in another mode of a file which is open, with a USE for each mode (X3.23-1985, VII-51).
    let twice = program
        .replace("       main-paragraph.\n", "       declaratives.\n       a section. use after error procedure on input.\n       a-1. display \"input\".\n       b section. use after error procedure on output.\n       b-1. display \"output\".\n       end declaratives.\n       main-section section.\n       main-paragraph.\n")
        .replace("           move \"Title\"", "           close f\n           open input f\n           open output f\n           stop run.\n       rest.\n           move \"Title\"");
    for message in quoted("not supported: OPEN OUTPUT") {
        for (o, _) in all(&twice, &args) {
            assert!(!o.status.success() && o.stdout.is_empty() && String::from_utf8_lossy(&o.stderr).contains(&format!("{message} (UFI044 ")), "{}", shown(&o));
        }
    }
    for (o, _) in all(&twice, &[&args[..], &["--unspecified", "UFI044=unguaranteed"]].concat()) {
        assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).trim_end() == "input", "{}", shown(&o));
    }
    // RELATIVE KEY without a value in sequential access: WRITE sets it (HRLHLHPDFC0E).
    let relative = program
        .replace("organization line sequential.", "\n               organization relative relative key is k.")
        .replace("       procedure division.\n", "       working-storage section.\n       01 k pic 9(3).\n       procedure division.\n")
        .replace(" before advancing 2 lines", "")
        .replace("           stop run.", "           display k\n           stop run.");
    for (o, _) in all(&relative, &args) {
        assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).trim_end() == "002", "{}", shown(&o));
    }
    // Names of files in Micro Focus (2.3.1, 2.3.2 and 2.3.5 of fhname of Object COBOL 4.1, and row MFN-006 to MFN-013).
    // Each example sets the variables of the environment, as the page's shell command does.
    let headings = ["Names of files in Micro Focus", "Micro Focus 的文件名", "Micro Focus のファイル名"];
    let names = block_after(&pages, headings, 0);
    let guide_toml = block_after_kind(&pages, headings, "toml", 0);
    let commands = block_after_kind(&pages, headings, "sh", 0);
    assert!(pages.iter().all(|p| p.contains(&commands)));
    // The command and the variables of the environment are those the page prints, not a copy in this test.
    let shell_words = |line: &str| -> Vec<String> {
        let mut out = Vec::new();
        let mut cur = String::new();
        let mut quote = None;
        let mut has = false;
        for c in line.chars() {
            match (quote, c) {
                (Some(q), ch) if ch == q => quote = None,
                (Some(_), ch) => {
                    cur.push(ch);
                    has = true;
                }
                (None, '\'' | '"') => {
                    quote = Some(c);
                    has = true;
                }
                (None, ch) if ch.is_whitespace() => {
                    if has {
                        out.push(std::mem::take(&mut cur));
                        has = false;
                    }
                }
                (None, ch) => {
                    cur.push(ch);
                    has = true;
                }
            }
        }
        if has {
            out.push(cur);
        }
        out
    };
    let printed = commands.replace("\\\n", " ");
    let line = printed.lines().find(|l| l.starts_with("env ")).expect("the env command of the guide");
    let tokens = shell_words(line);
    assert_eq!(tokens.first().map(String::as_str), Some("env"));
    let cobaltite_at = tokens.iter().position(|t| t == "cobaltite").expect("cobaltite in the guide command");
    let env_pairs: Vec<(&str, &str)> = tokens[1..cobaltite_at].iter().map(|t| t.split_once('=').expect("NAME=VALUE of the guide command")).collect();
    assert_eq!(tokens.get(cobaltite_at + 1).map(String::as_str), Some("run"));
    let args: Vec<&str> = tokens[cobaltite_at + 2..tokens.len() - 1].iter().map(String::as_str).collect();
    assert_eq!(tokens.last().map(String::as_str), Some("mfnames.cbl"));
    assert!(args.windows(2).any(|w| w == ["--rules", "unix-mf.toml"]) && args.windows(2).any(|w| w == ["--dialect", "MF:OC-4.1"]), "{args:?}");
    let files: Vec<(&str, &[u8])> = vec![
        ("unix-mf.toml", guide_toml.as_bytes()),
        ("f1.txt", b"ONE\n"),
        ("b/f.txt", b"TWO\n"),
        ("dol.txt", b"DOL\n"),
        ("lit.txt", b"LIT\n"),
        ("a/keep", b""),
    ];
    for (o, _) in in_the_ways_within(&work.join("mfnames-guide"), "mfnames.cbl", &names, &args, &files, |mut c: Command| {
        for (k, v) in &env_pairs {
            c.env(*k, *v);
        }
        c
    }) {
        assert!(o.status.success(), "{}", shown(&o));
        assert_eq!(String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n"), "dd: 00\nONE\nlist: 00\nTWO\nmade\nnone: 35\next: 00\nDOL\n", "{}", shown(&o));
    }
    for way in ["r", "c", "j"] {
        if work.join("mfnames-guide").join(way).is_dir() {
            assert_eq!(fs::read(work.join("mfnames-guide").join(way).join("a").join("g.txt")).unwrap_or_default(), b"NEW\n", "{way}");
            assert!(!work.join("mfnames-guide").join(way).join("$NONE").exists(), "{way}");
        }
    }
    // Each refusal message which the page quotes, in run, compiled and Java.
    let quoted_messages: Vec<String> = pages[0].lines().filter(|l| l.starts_with("not supported: the file ")).map(str::to_string).collect();
    assert_eq!(quoted_messages.len(), 5, "{quoted_messages:?}");
    assert!(pages.iter().all(|p| quoted_messages.iter().all(|m| p.contains(m.as_str()))));
    let message = |part: &str| quoted_messages.iter().find(|m| m.contains(part)).unwrap_or_else(|| panic!("no message with {part:?}"));
    let set = |pairs: &[(&str, &str)]| {
        pairs.iter().map(|(n, v)| format!("           display \"{n}\" upon environment-name\n           display \"{v}\" upon environment-value\n")).collect::<String>()
    };
    let refusing = |to: &str, pairs: &[(&str, &str)]| {
        format!(
            "       identification division.\n       program-id. names.\n       environment division.\n       input-output section.\n\
             \x20      file-control.\n           select f assign to {to}\n\
             \x20              organization line sequential file status s.\n\
             \x20      data division.\n       file section.\n       fd f.\n       01 r pic x(3).\n\n\
             \x20      working-storage section.\n       01 s pic xx.\n       procedure division.\n{}\n\
             \x20          open input f\n           stop run.\n",
            set(pairs)
        )
    };
    for (to, pairs, files, part) in [
        ("\"$F\"", &[("F", "x")][..], &[][..], "with $, as F is set"),
        ("\"$\"", &[][..], &[][..], "with $ before what is no one file name"),
        ("\"$F\"", &[("dd_F", "a;b")][..], &[][..], "forcing the mapping with $"),
        ("\"F\"", &[("dd_F", "a;b"), ("COBDATA", "/c")][..], &[][..], "of which a has no separator"),
        ("\"DIR/f.txt\"", &[("dd_DIR", "a;b;")][..], &[("f.txt", &b"abc\n"[..])][..], "the list ends with an empty entry"),
    ] {
        let expected = message(part);
        let source = refusing(to, pairs);
        for (o, _) in in_the_ways(&work.join("mfnames-refused"), "names.cbl", &source, &["--rules", rules.to_str().unwrap(), "--dialect", "MF:OC-4.1"], files) {
            assert!(!o.status.success() && String::from_utf8_lossy(&o.stderr).contains(expected.as_str()), "{part}: {}", shown(&o));
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// `docs/using/sparse-keys.md`: its program shows what the page says: the second customer without a telephone number is written with 00, as the value is
/// not stored (fhmisc, HRLHLPDF613U903), and neither of the two is found by the key (HRLHLHPDF209, HRLHLHPDFB02).
#[test]
fn suppressed_keys_as_the_guide_tells_fhmisc_hrlhlhpdf209_hrlhlpdf613u903() {
    let (pages, source) = guide("sparse-keys.md", "cobol");
    let (_, told) = guide("sparse-keys.md", "text");
    let (_, command) = guide("sparse-keys.md", "sh");
    assert_eq!(command, "cobaltite run --dialect MF sparse.cbl\n");
    assert!(pages.iter().all(|p| ["`UFI057`", "`UFI058`", "00", "02"].iter().all(|t| p.contains(t))));
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("sparse-keys-{}", std::process::id()));
    for (o, _) in in_the_ways(&work, "sparse.cbl", &source, &["--dialect", "MF"], &[]) {
        assert!(o.status.success(), "{}", shown(&o));
        assert_eq!(String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n"), told);
    }
    fs::remove_dir_all(&work).unwrap();
}

/// `docs/using/rm-files.md`: its program shows what its table has without and with FILETYPE"21" (BKCGCGRMSCS003), and INTEROP=RM of extfh.cfg refuses the run at its
/// start for each kind of file but the record sequential one with records of one length, whatever IDXFORMAT the program has; a value which is
/// none is ignored (GUID-D5474B13; RM/COBOL User's Guide 12, pp. 248, 254).
#[test]
fn rm_files_as_the_guide_tells_bkcgcgrmscs003_guid_d5474b13() {
    let (pages, source) = guide("rm-files.md", "cobol");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("rm-files-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    let rules = work.join("unix-mf.toml");
    fs::write(&rules, RULES).unwrap();
    let plain = ["--dialect", "MF", "--rules", rules.to_str().unwrap()];
    let with = [&plain[..], &["--directives", "FILETYPE\"21\""]].concat();
    for page in &pages {
        assert!(["`--directives 'FILETYPE\"21\"'` | `00/93` |", " | `00/9A` |"].iter().all(|t| page.contains(t)));
        // The messages of the tables of programs which ran before: the EXTERNAL file is FILES-847, the others are below.
        let told = [
            "`not supported: the option FILETYPE\"21\", by which the statuses are those of RM/COBOL is not the same for the EXTERNAL file …`",
            "`not supported in Java: the EXTERNAL file …, as its description is not the same in all programs`",
            "`what INTEROP=ACU does is not done here (GUID-D5474B13)`",
            "`not supported: opening F, a relative file, as the file handler configuration file …`",
        ];
        assert!(told.iter().all(|t| page.contains(t)));
    }
    for (n, args, shown_there) in [("without", &plain[..], "00/9A\n"), ("with", &with[..], "00/93\n")] {
        for (o, _) in in_the_ways(&work.join(n), "rmstat.cbl", &source, args, &[]) {
            assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n") == shown_there, "{n}: {}", shown(&o));
        }
    }

    let program = |select: &str, description: &str, write: &str| {
        let lines = format!(
            "identification division.\nprogram-id. interop.\nenvironment division.\ninput-output section.\nfile-control.\n    select f assign to \"f.dat\"{select}.\n\
             data division.\nfile section.\nfd f{description}.\n01 r.\n    03 k pic x(2).\n    03 filler pic x(2).\nworking-storage section.\n01 l pic 9 value 4.\n\
             procedure division.\nmain-1.\n    display \"start\"\n    open output f\n    move \"ab\" to r\n    write r{write}\n    close f\n    stop run.\n"
        );
        lines.lines().map(|l| format!("       {l}\n")).collect::<String>()
    };
    let keyed = program(" organization indexed\n        access dynamic record key k", "", "");
    let kinds = [
        (program("", "", ""), None),
        (program("", "\n    record varying from 1 to 4 depending on l", ""), Some("a record sequential file with records of varying length")),
        (program(" organization line sequential", "", ""), Some("a line sequential file")),
        (program("", "", " after advancing 1 line"), Some("a file for a printer")),
        (program(" organization relative", "", ""), Some("a relative file")),
        (keyed.clone(), Some("an indexed file")),
        (format!("      $set idxformat\"0\"\n{keyed}"), Some("an indexed file")),
    ];
    for (n, (source, refused)) in kinds.iter().enumerate() {
        for (value, refused) in [("RM", *refused), ("rm", None), ("MF", None)] {
            let handler = format!("[other.dat]\nINTEROP={value}\n");
            for (o, files) in in_the_ways(&work.join(format!("{n}-{value}-interop")), "interop.cbl", source, &plain, &[("extfh.cfg", handler.as_bytes())]) {
                let Some(kind) = refused else {
                    assert!(o.status.success() && files.contains_key("f.dat"), "{n} {value}: {}", shown(&o));
                    continue;
                };
                let told = String::from_utf8_lossy(&o.stderr);
                assert!(!o.status.success() && o.stdout.is_empty() && !files.contains_key("f.dat"), "{n}: {}", shown(&o));
                assert!(told.contains(&format!("not supported: opening F, {kind}, as the file handler configuration file ")) && told.contains("INTEROP=RM under [other.dat]"), "{n}: {told}");
                assert_eq!(told.contains("UFI062"), kind.contains("line sequential") || kind.contains("printer"), "{n}: {told}");
            }
        }
    }
    let external = |id: &str, set: &str, select: &str, first: &str| {
        let lines = format!(
            "{set}identification division.\nprogram-id. {id}.\nenvironment division.\ninput-output section.\nfile-control.\n    select f assign to \"f.dat\"{select}.\n\
             data division.\nfile section.\nfd f external.\n01 r pic x(4).\nworking-storage section.\n01 s pic xx.\nprocedure division.\nmain-1.\n    {first}\n    \
             goback.\nend program {id}.\n"
        );
        lines.lines().map(|l| format!("       {l}\n")).collect::<String>()
    };
    let both = external("m", "", " file status s", "display \"start\" call \"s1\"") + &external("s1", "$set filetype\"21\"\n", "", "open output f close f").replace("       $set", "      $set");
    fs::write(work.join("both.cbl"), &both).unwrap();
    for (command, told) in [
        ("run", "not supported: the option FILETYPE\"21\", by which the statuses are those of RM/COBOL is not the same for the EXTERNAL file F in m and in s1"),
        ("java", "not supported in Java: the EXTERNAL file F, as its description is not the same in all programs"),
    ] {
        let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg(command).args(plain).arg("both.cbl").current_dir(&work).stdin(Stdio::null()).output().unwrap();
        assert!(!o.status.success() && String::from_utf8_lossy(&o.stderr).contains(told) && !work.join("f.dat").exists(), "{command}: {}", shown(&o));
    }
    for (o, files) in in_the_ways(&work.join("acu"), "interop.cbl", &kinds[0].0, &plain, &[("extfh.cfg", b"[other.dat]\nINTEROP=ACU\n")]) {
        let told = String::from_utf8_lossy(&o.stderr);
        assert!(!o.status.success() && o.stdout.is_empty() && !files.contains_key("f.dat"), "{}", shown(&o));
        assert!(told.contains("what INTEROP=ACU does is not done here (GUID-D5474B13)"), "{told}");
    }
    fs::remove_dir_all(&work).unwrap();
}

/// `docs/using/read-into.md`, JUSTIFIED: a group move by INTO, and by FROM with NOIOCONV, fills the item from the right (Enterprise COBOL 6.5 Language
/// Reference, pp. 203 and 418; HRLHLHPDFA02 and HRLHLHPDFB04 of Enterprise Developer 2.1, HRCDRHCDIR3U; X3.23-1985 IV-17, VI-105). Each line of its
/// table, and what to do for the left side.
#[test]
fn justified_items_as_the_guide_tells_hrlhlhpdfa02_hrlhlhpdfb04_hrcdrhcdir3u() {
    let (pages, _) = guide("read-into.md", "cobol");
    let program = |id: &str| {
        let of = |p: &String| only::only(p.split("```cobol\n").filter(|b| b.contains(&format!("program-id. {id}."))), id).split("```").next().unwrap().to_string();
        let source = of(&pages[0]);
        assert!(pages.iter().all(|p| of(p) == source), "{id}");
        source
    };
    let replaced = |source: &str, all: &[(&str, &str)]| {
        all.iter().fold(source.to_string(), |s, (from, to)| {
            assert!(s.contains(from), "{from}");
            s.replace(from, to)
        })
    };
    let (sides, sent) = (program("sides"), program("sent"));
    let narrow = replaced(&sides, &[("pic x(8) justified right", "pic x(2) justified right")]);
    let left = replaced(&sides, &[("pic x(8) justified right", "pic x(8)")]);
    let sent_left = replaced(&sent, &[("pic x(6) justified right", "pic x(6)")]);
    // The records have two lengths by their descriptions, without the clause.
    let no_clause = replaced(&sides, &[
        ("record varying from 2 to 4 depending on len", "recording mode v"),
        ("01 r             pic x(4).", "01 r             pic x(4).\n       01 r-short       pic x(2)."),
        ("           move 2 to len.\n           write r.\n", "           write r-short.\n"),
    ]);
    // Not yet INTO: the short record from its own description.
    let after_sort = replaced(&program("asked"), &[("01 amount        pic 9(10)v99", "01 amount        pic x(8) justified")]);
    for shown in ["`    1234`", "`34`", "`      12`", "`    12  `", "`  0123`", "`1234    `", "`0123  `", "`    1234.`", "`      12.`", "`  0123.`"] {
        assert!(pages.iter().all(|p| p.contains(shown)), "{shown}");
    }
    let (ibm, iso, mf, hostfd, noioconv): (&[&str], &[&str], &[&str], &[&str], &[&str]) =
        (&["--dialect", "IBM"], &["--dialect", "ISO:1985"], &["--dialect", "MF"], &["--dialect", "MF", "--directives", "HOSTFD"], &["--dialect", "MF", "--directives", "NOIOCONV"]);
    let right = "    1234.\n      12.\n";
    let runs: Vec<(&str, &str, &[&str], &str)> = vec![
        ("sides-ibm", &sides, ibm, right),
        ("sides-iso", &sides, iso, right),
        ("sides-mf", &sides, mf, right),
        ("sides-hostfd", &sides, hostfd, right),
        ("sides-gc", &sides, &["--dialect", "GC"], right),
        ("sides-noioconv", &sides, noioconv, right),
        ("narrow-ibm", &narrow, ibm, "34.\n12.\n"),
        ("narrow-mf", &narrow, mf, "34.\n12.\n"),
        ("left-ibm", &left, ibm, "1234    .\n12      .\n"),
        ("left-mf", &left, mf, "1234    .\n12      .\n"),
        ("left-iso", &left, iso, "1234    .\n12      .\n"),
        ("no-clause-noioconv", &no_clause, noioconv, "    1234.\n    12  .\n"),
        ("sent", &sent, noioconv, "  0123.\n"),
        ("sent-left", &sent_left, noioconv, "0123  .\n"),
        ("after-sort-ibm", &after_sort, ibm, "      56\n"),
        ("after-sort-mf", &after_sort, mf, "      56\n"),
        ("after-sort-iso", &after_sort, iso, "      56\n"),
    ];
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("justified-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    parallel::each(&runs, || (), |_, &(name, source, args, shows)| {
        let id = source.split("program-id. ").nth(1).unwrap().split('.').next().unwrap();
        for (o, _) in in_the_ways(&work.join(name), &format!("{id}.cbl"), source, args, &[]) {
            assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n") == shows, "{name}: {}", shown(&o));
        }
    });
    fs::remove_dir_all(&work).unwrap();
}

/// `docs/using/read-into.md`, a short record after SORT: the records of an SD with one length are filled with spaces (HRLHLHPDFC04 of Enterprise
/// Developer 2.1, HRLHLHPDFA01 for MERGE; X3.23-1985 XI-17, which counts for IBM too), and the two ways to have the number.
#[test]
fn return_into_of_a_short_record_as_the_guide_tells_hrlhlhpdfc04_hrlhlhpdfa01() {
    let (pages, _) = guide("read-into.md", "cobol");
    let program = |id: &str| {
        let of = |p: &String| only::only(p.split("```cobol\n").filter(|b| b.contains(&format!("program-id. {id}."))), id).split("```").next().unwrap().to_string();
        let source = of(&pages[0]);
        assert!(pages.iter().all(|p| of(p) == source), "{id}");
        source
    };
    let replaced = |source: &str, all: &[(&str, &str)]| {
        all.iter().fold(source.to_string(), |s, (from, to)| {
            assert!(s.contains(from), "{from}");
            s.replace(from, to)
        })
    };
    let (sorted, asked) = (program("sorted"), program("asked"));
    // The remedy, as the page writes it.
    for part in ["`01 w-long pic 9(9) comp.`", "`move 4 to len`", "`move 56 to w-long`", "`write w-long`", "`move r to amount`"] {
        assert!(pages.iter().all(|p| p.contains(part)), "{part}");
    }
    let of_one_length = replaced(&sorted, &[
        ("01 w-long        pic x(4).", "01 w-long        pic 9(9) comp."),
        ("move 2 to len", "move 4 to len"),
        ("move \"56\" to w-short", "move 56 to w-long"),
        ("write w-short", "write w-long"),
    ]);
    let packed = replaced(&sorted, &[("01 r             pic 9(9) comp.", "01 r             pic 9(7) comp-3.")]);
    let not_key = replaced(&sorted, &[
        ("01 r             pic 9(9) comp.", "01 r.\n       05 k             pic x(2).\n       05 n             pic 9(3) comp-3."),
        ("key r using", "key k using"),
        ("return s into amount at end", "return s at end"),
        ("           display amount", "           move n to amount.\n           display amount"),
    ]);
    let key_in_one = replaced(&asked, &[("key r-short", "key r")]);
    // Not yet told as undefined after RETURN: who does that changes the page and this line.
    let not_asked = replaced(&asked, &[
        ("           if len = 4\n             move r to amount\n           else\n             move r-short to amount\n           end-if.\n", "           move r to amount.\n"),
    ]);
    let (ibm, mf, hostfd, iso): (&[&str], &[&str], &[&str], &[&str]) = (&["--dialect", "IBM"], &["--dialect", "MF"], &["--dialect", "MF", "--directives", "HOSTFD"], &["--dialect", "ISO:1985"]);
    let gc: &[&str] = &["--dialect", "GC"];
    let (filled, number, with_point, invalid, invalid_used) = ("089273961600", "000000005600", "0000000056.00", "R does not have a valid number in it", "N does not have a valid number in it");
    let refused = "R is not in all records of S";
    for shown in [filled, number, "0892739616.00", with_point, "0000000000.00", invalid, invalid_used, refused] {
        assert!(pages.iter().all(|p| p.contains(&format!("`{shown}`"))), "{shown}");
    }
    let runs: Vec<(&str, &str, &[&str], &str)> = vec![
        ("sorted-ibm", &sorted, ibm, filled),
        ("sorted-mf", &sorted, mf, filled),
        ("sorted-iso", &sorted, iso, "0892739616.00"),
        ("sorted-gc", &sorted, gc, with_point),
        ("one-length-ibm", &of_one_length, ibm, number),
        ("one-length-mf", &of_one_length, mf, number),
        ("one-length-iso", &of_one_length, iso, with_point),
        ("one-length-gc", &of_one_length, gc, "0000000000.00"),
        ("asked-ibm", &asked, ibm, number),
        ("asked-mf", &asked, mf, number),
        ("asked-hostfd", &asked, hostfd, number),
        ("asked-iso", &asked, iso, with_point),
        // The run stops.
        ("packed-ibm", &packed, ibm, invalid),
        ("packed-mf", &packed, mf, invalid),
        ("packed-iso", &packed, iso, invalid),
        ("not-key-ibm", &not_key, ibm, invalid_used),
        ("not-key-mf", &not_key, mf, invalid_used),
        ("not-key-iso", &not_key, iso, invalid_used),
        ("not-asked-ibm", &not_asked, ibm, filled),
        ("not-asked-hostfd", &not_asked, hostfd, filled),
    ];
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("return-into-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    parallel::each(&runs, || (), |_, &(name, source, args, shows)| {
        let id = source.split("program-id. ").nth(1).unwrap().split('.').next().unwrap();
        for (o, _) in in_the_ways(&work.join(name), &format!("{id}.cbl"), source, args, &[]) {
            let stops = shows.contains("valid number");
            assert!(o.status.success() != stops && String::from_utf8_lossy(&o.stdout).trim_end() == if stops { "" } else { shows }, "{name}: {}", shown(&o));
            assert!(!stops || String::from_utf8_lossy(&o.stderr).contains(shows), "{name}: {}", shown(&o));
        }
    });
    // A key which is not in all records is refused before the run, in each way.
    let here = work.join("refused");
    fs::create_dir_all(&here).unwrap();
    fs::write(here.join("asked.cbl"), &key_in_one).unwrap();
    for (args, way) in [ibm, mf, iso].iter().flat_map(|a| [&["run"][..], &["compile", "-o", "program"], &["java", "-o", "."]].map(|w| (a, w))) {
        let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(way).args(*args).arg("asked.cbl").current_dir(&here).stdin(Stdio::null()).output().unwrap();
        assert!(!o.status.success() && format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr)).contains(refused), "{way:?} {args:?}: {}", shown(&o));
    }
    fs::remove_dir_all(&work).unwrap();
}

/// `docs/using/write-from.md`: each program with its message or its result, and each remedy (HRLHLHPDFC0E of Enterprise Developer 2.1; HRCDRHCDIR8U;
/// GUID-04C1CFF2; Enterprise COBOL 6.5 Language Reference, pp. 417, 418 and 487; cobc 3.2).
#[test]
fn from_as_the_guide_tells_hrlhlhpdfc0e_hrcdrhcdir8u_guid_04c1cff2() {
    let (pages, _) = guide("write-from.md", "cobol");
    let blocks = |page: &String, kind: &str| page.split(&format!("```{kind}\n")).skip(1).map(|b| b.split("```").next().unwrap().to_string()).collect::<Vec<_>>();
    for kind in ["cobol", "text"] {
        assert!(pages.iter().all(|p| blocks(p, kind) == blocks(&pages[0], kind)), "{kind}");
    }
    let (programs, texts) = (blocks(&pages[0], "cobol"), blocks(&pages[0], "text"));
    let ([checked, letters, to_letters, digits], [no_number, letters_told, to_letters_told]) = (&programs[..], &texts[..]) else { panic!("{} {}", programs.len(), texts.len()) };
    let replaced = |source: &str, from: &str, to: &str| {
        assert!(source.contains(from), "{from}");
        source.replace(from, to)
    };
    for part in ["`write r from code-x`", "`if code-n is numeric`", "`pic x(4)`", "`pic x(6)`", "`pic s9(9) comp-5`", "`1a2b  .`", "`0123`", "`0012  .`", "`     34567`", "`   1234567`"] {
        assert!(pages.iter().all(|p| p.contains(part)), "{part}");
    }
    let from_group = replaced(checked, "write r from code-n", "write r from code-x");
    let tested = replaced(checked, "write r from code-n.", "if code-n is numeric\n             write r from code-n\n           else\n             move \"none\" to r\n             write r\n           end-if.");
    let of_x = replaced(letters, "pic a(4)", "pic x(4)");
    let to_x = replaced(to_letters, "pic a(6)", "pic x(6)");
    let nine = replaced(digits, "pic s9(5) comp-5", "pic s9(9) comp-5");
    let (ibm, mf, gc): (&[&str], &[&str], &[&str]) = (&["--dialect", "IBM"], &["--dialect", "MF"], &["--dialect", "GC"]);
    let (nummove, acu): (&[&str], &[&str]) = (&["--dialect", "MF", "--directives", "HOST-NUMMOVE"], &["--dialect", "MF", "--directives", "TRUNC\"ACU\""]);
    // The name of the program, how it is run, what it shows, and what it tells if it stops.
    let runs: Vec<(&str, &str, &str, &[&str], &str, Option<&str>)> = vec![
        ("checked", "checked", checked, nummove, "", Some(no_number.trim_end())),
        ("from-group", "checked", &from_group, nummove, "1a2b  .", None),
        ("tested", "checked", &tested, nummove, "none  .", None),
        ("of-x-ibm", "letters", &of_x, ibm, "0123", None),
        ("of-x-mf", "letters", &of_x, mf, "0123", None),
        ("of-x-gc", "letters", &of_x, gc, "0123", None),
        ("to-x-ibm", "toletters", &to_x, ibm, "0012  .", None),
        ("to-x-mf", "toletters", &to_x, mf, "0012  .", None),
        ("to-x-gc", "toletters", &to_x, gc, "0012  .", None),
        ("digits", "digits", digits, acu, "     34567", None),
        ("nine", "digits", &nine, acu, "   1234567", None),
    ];
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("write-from-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    parallel::each(&runs, || (), |_, &(name, id, source, args, shows, stops)| {
        for (o, files) in in_the_ways(&work.join(name), &format!("{id}.cbl"), source, args, &[]) {
            assert!(o.status.success() == stops.is_none() && String::from_utf8_lossy(&o.stdout).trim_end_matches(['\r', '\n']) == shows, "{name}: {}", shown(&o));
            assert!(stops.is_none_or(|words| String::from_utf8_lossy(&o.stderr).contains(words)), "{name}: {}", shown(&o));
            // Nothing was written before it stopped.
            assert!(stops.is_none() || files.get("f.dat").is_none_or(Vec::is_empty), "{name}: {files:?}");
        }
    });
    let here = work.join("refused");
    fs::create_dir_all(&here).unwrap();
    for (source, words) in [(letters, letters_told), (to_letters, to_letters_told)] {
        fs::write(here.join("m.cbl"), source).unwrap();
        for (args, way) in [ibm, mf, gc].iter().flat_map(|a| [&["check"][..], &["run"], &["compile", "-o", "program"], &["java", "-o", "."]].map(|w| (a, w))) {
            let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(way).args(*args).arg("m.cbl").current_dir(&here).stdin(Stdio::null()).output().unwrap();
            assert!(!o.status.success() && format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr)).contains(words.trim_end()), "{way:?} {args:?}: {}", shown(&o));
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// `docs/using/read-into.md`, GnuCOBOL: INTO takes the characters of the record, MOVE the number (cobc 3.2).
#[test]
fn read_into_of_gnucobol_as_the_guide_tells() {
    let (pages, _) = guide("read-into.md", "cobol");
    let source = only::only(pages[0].split("```cobol\n").filter(|b| b.contains("program-id. price.")), "program-id. price.").split("```").next().unwrap();
    assert!(pages.iter().all(|p| p.contains(source) && p.contains("`into: 123.00`") && p.contains("`move:  12.30`")));
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("read-into-gc-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    for (o, _) in in_the_ways(&work, "price.cbl", source, &["--dialect", "GC"], &[]) {
        assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n") == "into: 123.00\nmove:  12.30\n", "{}", shown(&o));
    }
    fs::remove_dir_all(&work).unwrap();
}

/// `docs/using/characters-to-numbers.md` (cobc 3.2): what its two programs show, the message for `12-`, and the refused literal, for
/// which the page gives `MOVE -5 TO N`.
#[test]
fn characters_to_numbers_of_gnucobol_as_the_guide_tells() {
    let (pages, amounts) = guide("characters-to-numbers.md", "cobol");
    let (_, message) = guide("characters-to-numbers.md", "text");
    let credit = pages[0].split("```cobol\n").nth(2).unwrap().split("```").next().unwrap();
    assert!(pages.iter().all(|p| p.contains(credit) && ["`pieces: 000012`", "`amount: -0001.50`", "`pieces: -000012`", "`MOVE \"-5\" TO N`"].iter().all(|w| p.contains(w))));
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("characters-to-numbers-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    for (name, source, out) in [("amounts.cbl", amounts.as_str(), "pieces: 000012\namount: -0001.50\n"), ("credit.cbl", credit, "pieces: -000012\n")] {
        for (o, _) in in_the_ways(&work.join("p"), name, source, &["--dialect", "GC"], &[]) {
            assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n") == out, "{}", shown(&o));
        }
    }
    // RETURN-CODE takes the characters of a short item as digits, and by a numeric item the number.
    let codes = pages[0].split("```cobol\n").nth(3).unwrap().split("```").next().unwrap();
    assert!(pages.iter().all(|p| p.contains(codes) && p.contains("`at once: +000012000`") && p.contains("`by a number: +000000012`")));
    for (o, _) in in_the_ways(&work.join("p"), "codes.cbl", codes, &["--dialect", "GC"], &[]) {
        let out = String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n");
        assert!(o.status.success() && out == "at once: +000012000\nby a number: +000000012\n", "{}", shown(&o));
    }
    // Without NUMVAL the statement ends the run.
    let moved = credit.replace("compute pieces = function numval(typed)", "move typed to pieces");
    for (o, _) in in_the_ways(&work.join("p"), "credit.cbl", &moved, &["--dialect", "GC"], &[]) {
        assert!(!o.status.success() && o.stdout.is_empty() && String::from_utf8_lossy(&o.stderr).contains(message.trim_end()), "{}", shown(&o));
    }
    let number = credit.replace("compute pieces = function numval(typed)", "move -5 to pieces");
    for (o, _) in in_the_ways(&work.join("p"), "credit.cbl", &number, &["--dialect", "GC"], &[]) {
        assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).trim_end() == "pieces: -000005", "{}", shown(&o));
    }
    fs::remove_dir_all(&work).unwrap();
}

/// `docs/using/file-statuses.md`: its two programs show what it tells, 9/009 (HRERRHRERR0B) and the point UFI009 (HRLHLHPDFB05), refused by
/// default and accepted with the command there. Its table is FILES-039, 065, 281 to 283, 287, 296 to 302 and 490 to 507 of `file_cases`.
#[test]
fn file_statuses_as_the_guide_tells() {
    let (pages, opens) = guide("file-statuses.md", "cobol");
    let (_, message) = guide("file-statuses.md", "text");
    let (_, command) = guide("file-statuses.md", "sh");
    let marks = pages[0].split("```cobol\n").nth(2).unwrap().split("```").next().unwrap();
    assert!(pages.iter().all(|p| p.contains(marks) && p.contains("`status 9/009`") && p.contains("`changed`")));
    assert_eq!(command, "cobaltite run --dialect MF --unspecified UFI009=unguaranteed marks.cbl\n");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("file-statuses-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    let rules = work.join("unix-mf.toml");
    fs::write(&rules, RULES).unwrap();
    let args = ["--dialect", "MF", "--rules", rules.to_str().unwrap()];
    for (o, _) in in_the_ways(&work.join("opens"), "opens.cbl", &opens, &args, &[]) {
        assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).trim_end() == "status 9/009", "{}", shown(&o));
    }
    let list = [("list.txt", b"open item\n".as_slice())];
    for (o, files) in in_the_ways(&work.join("refused"), "marks.cbl", marks, &args, &list) {
        assert!(!o.status.success() && o.stdout.is_empty() && String::from_utf8_lossy(&o.stderr).contains(message.trim_end()), "{}", shown(&o));
        assert_eq!(files["list.txt"], b"open item\n");
    }
    let accepted: Vec<&str> = args.into_iter().chain(["--unspecified", "UFI009=unguaranteed"]).collect();
    for (o, files) in in_the_ways(&work.join("accepted"), "marks.cbl", marks, &accepted, &list) {
        assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).trim_end() == "changed" && String::from_utf8_lossy(&o.stderr).contains("UFI009 "), "{}", shown(&o));
        assert_eq!(files["list.txt"], b"done     \n");
    }
    fs::remove_dir_all(&work).unwrap();
}

/// `docs/using/file-statuses.md`: a file on a file system which is mounted read-only counts as one which may only be read, 37 (HRLHLPDF613U907;
/// cobc 3.2 gives it too), and is opened for `INPUT` (HRLHLHPDFA07). The folder `data` is mounted so for the process alone, which needs the
/// namespaces of Linux.
#[cfg(target_os = "linux")]
#[test]
fn a_read_only_file_system_hrlhlpdf613u907_hrlhlhpdfa07() {
    use std::os::unix::fs::MetadataExt;
    fn within(c: Command) -> Command {
        const READ_ONLY: &str = "mount --bind data data && mount -o remount,bind,ro data";
        // Where only root may mount (Ubuntu keeps the namespaces of users from it), COBALTITE_TEST_SUDO=1 lets sudo mount; the
        // program itself runs as the user of the tests all the same.
        let mut all = if std::env::var_os("COBALTITE_TEST_SUDO").is_some() {
            let mut all = Command::new("sudo");
            let as_user = "uid=$1 gid=$2 path=$3; shift 3; PATH=$path exec setpriv --reuid \"$uid\" --regid \"$gid\" --clear-groups \"$@\"";
            all.args(["-n", "-E", "unshare", "-m", "sh", "-c", &format!("{READ_ONLY} && {as_user}"), "sh"]);
            let of = fs::metadata(c.get_current_dir().unwrap()).unwrap();
            all.arg(of.uid().to_string()).arg(of.gid().to_string()).arg(std::env::var_os("PATH").unwrap());
            all
        } else {
            let mut all = Command::new("unshare");
            all.args(["-rm", "sh", "-c", &format!("{READ_ONLY} && exec \"$@\""), "sh"]);
            all
        };
        all.arg(c.get_program()).args(c.get_args()).current_dir(c.get_current_dir().unwrap());
        all
    }
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("file-system-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(work.join("data")).unwrap();
    let mut can = Command::new("true");
    can.current_dir(&work);
    if !within(can).output().is_ok_and(|o| o.status.success()) {
        eprintln!("Skipped: a read-only file system: this process may not mount one with unshare (COBALTITE_TEST_SUDO=1 lets sudo do it).");
        return;
    }
    let source = "\
identification division.
program-id. mounts.
environment division.
input-output section.
file-control.
select f assign to \"data/f.dat\" file status is s.
select n assign to \"data/n.dat\" file status is s.
select i assign to \"data/i.dat\" organization indexed access dynamic record key k file status is s.
select o assign to \"data/o.dat\" organization indexed access dynamic record key l file status is s.
data division.
file section.
fd f.
01 r pic x(4).
fd n.
01 p pic x(4).
fd i.
01 q.
03 k pic x(2).
03 d pic x(2).
fd o.
01 t.
03 l pic x(2).
03 filler pic x(2).
working-storage section.
01 s pic xx.
procedure division.
open input f display \"f \" s close f
open i-o f display \"f \" s
open extend f display \"f \" s
open output f display \"f \" s
open output n display \"n \" s
open input i display \"i \" s close i
open i-o i display \"i \" s
open output o display \"o \" s
goback.
";
    let rules = work.join("unix-mf.toml");
    fs::write(&rules, RULES).unwrap();
    let args = ["--format", "FREE", "--dialect", "MF", "--rules", rules.to_str().unwrap()];
    let files = [("data/f.dat", b"aaaa".as_slice()), ("data/i.dat", b"aa11".as_slice())];
    for (o, _) in in_the_ways_within(&work.join("p"), "mounts.cbl", source, &args, &files, within) {
        assert!(o.status.success() && String::from_utf8_lossy(&o.stdout) == "f 00\nf 37\nf 37\nf 37\nn 37\ni 00\ni 37\no 37\n", "{}", shown(&o));
    }
    fs::remove_dir_all(&work).unwrap();
}

/// `docs/using/files.md`: `WRITE` of the relative record 0, 9/129 (RT129, emrunt), `OPEN EXTEND` with NOT OPTIONAL (HRLHLHPDF209), and the messages and
/// settings of the statements which end the run (HRLHLHPDF807, HRLHLPDF613U908), which the rows FILES-028 and 127 have.
#[test]
fn record_zero_not_optional_and_refused_statements_as_the_guide_tells_emrunt_hrlhlhpdf209() {
    let pages = ["", "zh/", "ja/"].map(|l| fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../docs/{l}using/files.md"))).unwrap().replace("\r\n", "\n"));
    let block = |kind: &str, what: &str| {
        let fence = format!("```{kind}\n");
        let block = pages[0].split(&fence).skip(1).map(|p| p.split("```").next().unwrap()).filter(|p| p.contains(what));
        let block = only::only(block, what).to_string();
        assert!(pages.iter().all(|p| p.contains(&block)), "{what}");
        block
    };
    let (program, extends, project) = (block("cobol", "program-id. record0."), block("cobol", "program-id. extends."), block("toml", "UFI067"));
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("record-zero-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    let rules = work.join("unix-mf.toml");
    fs::write(&rules, RULES).unwrap();
    let args = ["--dialect", "MF", "--rules", rules.to_str().unwrap()];
    for (o, _) in in_the_ways(&work.join("p"), "record0.cbl", &program, &args, &[]) {
        assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n") == "there is no record 0\n", "{}", shown(&o));
    }
    for (o, left) in in_the_ways(&work.join("e"), "extends.cbl", &extends, &args, &[]) {
        assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n") == "the file was not there\n", "{}", shown(&o));
        assert_eq!(left.get("log.dat").map(Vec::as_slice), Some(b"aaaa".as_slice()));
    }
    let table = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/file_cases.txt")).unwrap().replace("\r\n", "\n");
    // The messages which no level accepts (HRLHLHPDFC05, HRLHLHPDFA07, HRLHLHPDF80C): the rows have UFI065, UFI066 and UFI069.
    for (row, what) in [("FILES-930", "START of the file"), ("FILES-908", "READ of the file"), ("FILES-919", "DELETE FILE of the file")] {
        let case = table.split("\n=== ").find(|c| c.starts_with(row)).unwrap();
        let source = case.split_once("--- source\n").unwrap().1.split_once("--- out\n").unwrap().0;
        fs::write(work.join("a.cbl"), format!("      $set sourceformat\"free\"\n{source}")).unwrap();
        if row == "FILES-908" {
            fs::write(work.join("f.dat"), "aaaabb").unwrap();
        }
        let refused = Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg("run").args(args).arg("a.cbl").current_dir(&work).output().unwrap();
        for page in &pages {
            let line = page.lines().find(|l| l.starts_with(&format!("| `not supported: {what}"))).unwrap();
            let message = line.split('`').nth(1).unwrap();
            assert!(!refused.status.success() && String::from_utf8_lossy(&refused.stderr).contains(message), "{row}: {message}: {}", shown(&refused));
        }
        let _ = fs::remove_file(work.join("f.dat"));
    }
    for (row, code) in [("FILES-028", "UFI064"), ("FILES-127", "UFI067")] {
        let case = table.split("\n=== ").find(|c| c.starts_with(row)).unwrap();
        let source = case.split_once("--- source\n").unwrap().1.split_once("--- out\n").unwrap().0;
        fs::write(work.join("a.cbl"), format!("      $set sourceformat\"free\"\n{source}")).unwrap();
        let run = |more: &[&str]| Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg("run").args(args).args(more).arg("a.cbl").current_dir(&work).output().unwrap();
        let refused = run(&[]);
        for page in &pages {
            let line = page.lines().find(|l| l.contains(&format!("{code}=unguaranteed"))).unwrap();
            let message = line.split('`').nth(1).unwrap();
            assert!(!refused.status.success() && String::from_utf8_lossy(&refused.stderr).contains(message), "{row}: {message}: {}", shown(&refused));
        }
        let _ = fs::remove_file(work.join("f.dat"));
        let accepted = run(&["--unspecified", &format!("{code}=unguaranteed")]);
        assert!(accepted.status.success(), "{row}: {}", shown(&accepted));
        let _ = fs::remove_file(work.join("f.dat"));
        // The setting of a project, which the page has for one of the points.
        fs::write(work.join("cobaltite.toml"), project.replace("UFI067", code)).unwrap();
        let of_project = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["run", "--project", ".", "a.cbl"]).current_dir(&work).output().unwrap();
        fs::remove_file(work.join("cobaltite.toml")).unwrap();
        assert!(of_project.status.success() && of_project.stdout == accepted.stdout, "{row}: {}", shown(&of_project));
        assert!(String::from_utf8_lossy(&of_project.stderr).contains(&format!("warning: {code} ")), "{row}: {}", shown(&of_project));
        let _ = fs::remove_file(work.join("f.dat"));
    }
    fs::remove_dir_all(&work).unwrap();
}

/// FILES-1231: a file assigned to /dev/stdout is a device, whether the output goes to a file or to a pipe: each record without ADVANCING is on a
/// new line, though the file behind the name is a regular one in the first case. The other cases take the output by a pipe. No page tells
/// whether a device is a list device (HRLHLHPDFC0E).
#[test]
#[cfg(target_os = "linux")]
fn dev_stdout_is_a_device_however_it_is_redirected() {
    let source = "       identification division.\n       program-id. redir.\n       environment division.\n       input-output section.\n       file-control.\n\
                  \x20          select f assign to \"/dev/stdout\" file status is s.\n       data division.\n       file section.\n       fd f.\n       01 r pic x(4).\n\
                  \x20      working-storage section.\n       01 s pic xx.\n       procedure division.\n           open output f\n           move \"AA\" to r write r\n\
                  \x20          move \"BB\" to r write r before 1\n           move \"CC\" to r write r\n           close f\n           goback.\n";
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("dev-stdout-{}", std::process::id()));
    let rules = std::env::temp_dir().join(format!("dev-stdout-{}.toml", std::process::id()));
    fs::write(&rules, RULES).unwrap();
    let args = ["--dialect", "MF", "--rules", rules.to_str().unwrap()];
    // The shell gives the command a file as its standard output.
    let to_a_file = |c: Command| {
        let mut shell = Command::new("sh");
        shell.args(["-c", "exec \"$0\" \"$@\" > out.txt"]).arg(c.get_program()).args(c.get_args());
        shell.envs(c.get_envs().filter_map(|(n, v)| Some((n, v?))));
        shell.current_dir(c.get_current_dir().unwrap());
        shell
    };
    let expected = b"\nAA  BB  \n\nCC  \n";
    for (o, _) in in_the_ways(&work, "redir.cbl", source, &args, &[]) {
        assert!(o.status.success() && o.stdout == expected, "{}", shown(&o));
    }
    for (o, files) in in_the_ways_within(&work, "redir.cbl", source, &args, &[], to_a_file) {
        assert!(o.status.success() && files.get("out.txt").is_some_and(|f| f == expected), "{} {files:?}", shown(&o));
    }
    fs::remove_file(&rules).unwrap();
    fs::remove_dir_all(&work).unwrap();
}

/// `docs/using/files.md`: a report of Micro Focus with a heading AFTER ADVANCING PAGE and lines without the phrase has the bytes which the page
/// shows (HRLHLHPDFC0E; system-reference-2-54 of COBOL for UNIX 5.0), and each of its two remedies those which it shows for it. `check` tells the
/// two lines of FIL003 which the page shows for the program, and `lint` the same as warnings, and nothing for the remedies.
#[test]
fn a_report_with_both_kinds_of_write_as_the_guide_tells_hrlhlhpdfc0e() {
    let pages = ["", "zh/", "ja/"].map(|l| fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../docs/{l}using/files.md"))).unwrap().replace("\r\n", "\n"));
    let program = pages[0].split("```cobol\n").skip(1).map(|p| p.split("```").next().unwrap()).find(|p| p.contains("program-id. mixed.")).unwrap();
    let with_phrase = program.replace("           write r\n", "           write r after advancing 1 line\n");
    let on_printer = program.replace("assign to \"report.txt\"", "assign to line advancing file \"report.txt\"");
    assert_eq!(with_phrase.matches("after advancing 1 line").count(), 2);
    assert_ne!(on_printer, program);
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("mixed-guide-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    let rules = work.join("unix-mf.toml");
    fs::write(&rules, RULES).unwrap();
    let args = ["--dialect", "MF", "--rules", rules.to_str().unwrap()];
    let bytes: [(&str, &str, &[u8]); 3] = [
        (program, "`<FF>Heading line 1  line 2  <LF>`", b"\x0cHeading line 1  line 2  \n"),
        (&with_phrase, "`<FF>Heading <LF>line 1  <LF>line 2  <LF>`", b"\x0cHeading \nline 1  \nline 2  \n"),
        (&on_printer, "`<CR><FF>Heading<CR><LF>line 1<CR><LF>line 2<CR>`", b"\r\x0cHeading\r\nline 1\r\nline 2\r"),
    ];
    let shown_by_check = pages[0].split("```text\n").skip(1).map(|t| t.split("```").next().unwrap()).find(|t| t.contains("[FIL003]")).unwrap();
    assert!(shown_by_check.lines().count() == 2 && pages.iter().all(|p| p.contains(shown_by_check)));
    for (source, told, expected) in bytes {
        assert!(pages.iter().all(|p| p.contains(program) && p.contains(told)), "{told}");
        fs::write(work.join("mixed.cbl"), source).unwrap();
        let lines = if source == program { shown_by_check } else { "" };
        for (command, lines, status) in [("check", lines.to_string(), 0), ("lint", lines.replace(": remark: ", ": warning: "), i32::from(source == program))] {
            let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args([command, "--dialect", "MF", "mixed.cbl"]).current_dir(&work).output().unwrap();
            let ours: String = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr)).lines().filter(|l| l.contains("[FIL003]")).map(|l| format!("mixed.cbl:{}\n", l.split_once("mixed.cbl:").unwrap().1)).collect();
            assert!(ours == lines && o.status.code() == Some(status), "{command} {}\n{lines}", shown(&o));
        }
        for (o, files) in in_the_ways(&work.join("p"), "mixed.cbl", source, &args, &[]) {
            assert!(o.status.success() && o.stdout.is_empty() && files.get("report.txt").is_some_and(|f| f == expected), "{} {files:?}", shown(&o));
        }
    }
    assert!(pages.iter().all(|p| p.contains("write r after advancing 1 line") && p.contains("assign to line advancing file \"report.txt\"")));
    fs::remove_dir_all(&work).unwrap();
}

/// The message of a failed READ which docs/using/other-results.md quotes for Java, in each language, is what FILES-1030 tells in each way.
#[test]
fn the_page_of_other_results_has_the_message_of_files_1030() {
    let cases = include_str!("file_cases.txt");
    let case = cases.split("=== FILES-1030 ").nth(1).unwrap().split("\n=== ").next().unwrap();
    // The last line of a case keeps a `\r` where the file has CRLF.
    let told = case.lines().find_map(|l| l.strip_prefix("--- told ")).unwrap().trim_end();
    for page in [
        include_str!("../../../docs/using/other-results.md"),
        include_str!("../../../docs/zh/using/other-results.md"),
        include_str!("../../../docs/ja/using/other-results.md"),
    ] {
        assert!(page.contains(&format!("`{told}`")), "{told}");
    }
}

/// The programs of docs/using/other-results.md on the end of a short record in Java, the same in the three languages, leave the bytes which
/// the page shows, in each way (HRLHLHPDFC0E): spaces before each record, FILES-1319 b and c, and before a REWRITE, FILES-1319 d and e. Without
/// the spaces there are the bytes of the earlier record, as the page tells.
#[test]
fn the_guide_on_the_end_of_a_short_record_hrlhlhpdfc0e() {
    let pages = ["", "zh/", "ja/"].map(|l| fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../docs/{l}using/other-results.md"))).unwrap().replace("\r\n", "\n"));
    let of = |page: &str, name: &str| {
        let block = |b: &str| b.split_once("```").unwrap().0.to_string();
        let blocks = page.split("```cobol\n").skip(1);
        let found = only::only(blocks.filter(|b| b.contains(&format!("PROGRAM-ID. {name}."))), name);
        (block(found), block(found.split_once("```text\n").unwrap().1))
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("short-record-guide-{}", std::process::id()));
    let spaces = "MOVE SPACES TO R\n";
    for (name, before, without) in [("Spaced", None, "SECRET12AACRET12AACRET12"), ("Shorten", Some("12345678"), "12345678")] {
        let (source, text) = of(&pages[0], &name.to_uppercase());
        assert!(pages.iter().all(|p| of(p, &name.to_uppercase()) == (source.clone(), text.clone())), "{name}");
        assert!(source.contains(spaces) && pages.iter().all(|p| p.contains(&format!("`{}`", &without[without.len() - 8..]))), "{name}");
        let files: Vec<(&str, &[u8])> = before.iter().map(|b: &&str| ("list.dat", b.as_bytes())).collect();
        for (program, expected) in [(source.clone(), text.trim_end_matches('\n')), (source.replace(spaces, "CONTINUE\n"), without)] {
            for dialect in ["MF", "IBM", "ISO:1985"] {
                for (o, left) in in_the_ways(&work, &format!("{name}.cbl"), &program, &["--dialect", dialect], &files) {
                    assert!(o.status.success() && left.get("list.dat").is_some_and(|f| f == expected.as_bytes()), "{name} {dialect}: {} {left:?}", shown(&o));
                }
            }
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// `docs/using/any-length.md`: a parameter `PIC X ANY LENGTH` of Micro Focus takes the length of the argument of each
/// CALL (HRLHLHPDF403); run and compiled programs execute the example, and Java refuses it with the message there.
#[test]
fn any_length_as_the_guide_tells_hrlhlhpdf403() {
    let (pages, source) = guide("any-length.md", "cobol");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("any-length-guide-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    let told = |text: &str| assert!(pages.iter().all(|p| p.contains(&format!("`{text}`"))), "{text}");
    for text in [
        "not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it",
        "S has the parameter P with ANY LENGTH, so it has to be called by another program (HRLHLHPDF403)",
        "P, ANY LENGTH, cannot be passed on by CALL (HRLHLHPDF804): MOVE it to an item of your own and pass that",
        "not supported: P, ANY LENGTH, passed to a section, which Cobaltite does not take yet: MOVE it to an item with a length and pass that",
        "not supported: T as the argument for P of S, which has ANY LENGTH: its length depends on an OCCURS DEPENDING ON, and it is not settled which of its lengths counts; pass a part with a length, as T (1:n)",
        "not supported: P, whose length is that of the argument (ANY LENGTH), which Cobaltite does not take yet",
    ] {
        told(text);
    }
    let out = "length 0007: [1234567]\nlength 0003: [abc]\n";
    fs::write(work.join("shows.cbl"), &source).unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["run", "--dialect", "MF", "--format", "FREE", "shows.cbl"]).current_dir(&work).stdin(Stdio::null()).output().unwrap();
    assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n") == out, "run: {}", shown(&o));
    if let Ok(options) = native::options() {
        let made = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["compile", "--dialect", "MF", "--format", "FREE"]).args(options).args(["-o", "program", "shows.cbl"]).current_dir(&work).stdin(Stdio::null()).output().unwrap();
        assert!(made.status.success(), "compile: {}", shown(&made));
        let o = Command::new(work.join("program")).current_dir(&work).stdin(Stdio::null()).output().unwrap();
        assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n") == out, "compiled: {}", shown(&o));
    }
    let refused = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["java", "--dialect", "MF", "--format", "FREE", "-o", "made", "shows.cbl"]).current_dir(&work).stdin(Stdio::null()).output().unwrap();
    assert!(refused.status.code() == Some(1) && refused.stdout.is_empty(), "java: {}", shown(&refused));
    assert!(String::from_utf8_lossy(&refused.stderr).contains("not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it"), "java: {}", shown(&refused));
    let _ = fs::remove_dir_all(&work);
}

/// `USE FOR DEBUGGING ON F` with the switch on, which only `run` takes (FILES-1440): DEBUG-CONTENTS has the length of the RECORD clause, a constant
/// or a number (HRLHLHPDF40I; X3.23-1985 XV-7; the spaces measured with cobc 3.2, design/probes/record-clause), at the READ, not at the two OPEN and CLOSE; and what was read stands in front of its spaces.
#[test]
fn record_clause_and_debugging_hrlhlhpdf40i() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("record-clause-debugging-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    for clause in ["contains 10", "contains kk", "varying to 10", "varying to kk"] {
        let source = format!(
            "identification division.\nprogram-id. m.\nenvironment division.\nconfiguration section.\nsource-computer. x with debugging mode.\ninput-output section.\nfile-control.\nselect k0 assign to \"k0.dat\".\n\
             select f assign to \"o.dat\" organization sequential.\ndata division.\nfile section.\nfd k0.\n01 w pic x(4).\n78 kk value 10.\nfd f record {clause}.\n01 r pic x(4).\nprocedure division.\ndeclaratives.\n\
             a section. use for debugging on f.\na1. display debug-name (1:3) \"[\" debug-contents (1:12) \"]\".\nend declaratives.\nb section.\nb1.\nopen output f\nmove \"ABCD\" to r\nwrite r\nclose f\nopen input f\n\
             move all \"z\" to r\nread f at end display \"end\" end-read\nclose f\nstop run.\n"
        );
        fs::write(work.join("m.cbl"), &source).unwrap();
        for dialect in ["MF", "GC"] {
            let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["run", "--format", "FREE", "--dialect", dialect, "--debugging", "m.cbl"]).current_dir(&work).stdin(Stdio::null()).output().unwrap();
            let out = String::from_utf8_lossy(&o.stdout).into_owned();
            let (read, others): (Vec<&str>, Vec<&str>) = out.lines().partition(|l| l.ends_with("[ABCD        ]"));
            assert!(o.status.success() && read.len() == 1 && others.len() == 4 && others.iter().all(|l| l.ends_with("[            ]")), "FILES-1440, {dialect}, {clause}: {}", shown(&o));
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// `check --json --for run,compile,java` tells what the RECORD clause needs as `run` does, once for each program (HRLHLHNOTN, FILES-1441).
#[test]
fn check_tells_what_the_record_clause_needs_hrlhlhnotn() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("record-clause-check-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    let rows = ["1405", "1417", "1418", "1419", "1420", "1421", "1422", "1423", "1424", "1425", "1426", "1436"];
    let mut programs = 0;
    for case in cases("file_cases.txt").iter().filter(|c| c.status == "1" && rows.iter().any(|r| c.title.starts_with(&format!("FILES-{r}")))) {
        fs::write(work.join("m.cbl"), &case.source).unwrap();
        let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["check", "--json", "--for", "run,compile,java", "--format", "FREE", "--dialect", &case.dialect, "m.cbl"]).current_dir(&work).output().unwrap();
        let document: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap_or_else(|e| panic!("{}: {e}: {}", case.title, shown(&o)));
        let refused: Vec<&serde_json::Value> = document["diagnostics"].as_array().unwrap().iter().filter(|d| !d["refused_by"].is_null()).collect();
        let told = case.told.as_ref().unwrap();
        // With its place in front of it.
        let (place, text) = match told.strip_prefix("m.cbl:") {
            Some(rest) => { let (place, text) = rest.split_once(": ").unwrap(); (Some(place.to_string()), text) }
            None => (None, told.as_str()),
        };
        assert!(o.status.code() == Some(1) && refused.len() == 1, "{}: {}", case.title, shown(&o));
        let at = format!("{}:{}", refused[0]["position"]["line"], refused[0]["position"]["column"]);
        assert!(refused[0]["text"].as_str().unwrap().contains(text) && refused[0]["refused_by"] == serde_json::json!(["run", "compile", "java"]) && place.is_none_or(|p| p == at), "{}: {}", case.title, refused[0]);
        programs += 1;
    }
    assert_eq!(programs, 37);
    fs::remove_dir_all(&work).unwrap();
}

/// FILES-1570: names as written (3021-3-602-50, pp. 124 and 129) are for indexed files too, with the rules of a user: the name ends at the first
/// space, in the three ways. The shown bytes are those of the record of `k.dat`, and no other file is made.
#[test]
fn an_indexed_file_with_its_name_as_written_3021_3_602_50_p124() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("name-as-written-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    let rules = work.join("own.toml");
    fs::write(&rules, "format = 1\nname = 'own'\nextends = ['GC']\n[run.files]\nvariable-contents = 'not-used'\n").unwrap();
    let source = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO \"k.dat rest\" ORGANIZATION INDEXED
               ACCESS DYNAMIC RECORD KEY FK FILE STATUS ST.
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 FR.
          05 FK PIC X(2).
          05 FV PIC X(4).
       WORKING-STORAGE SECTION.
       01 ST PIC XX VALUE \"zz\".
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           DISPLAY ST
           MOVE \"AAbcde\" TO FR
           WRITE FR
           CLOSE F
           MOVE \"zz\" TO ST
           OPEN INPUT F
           DISPLAY ST
           MOVE \"zzzzzz\" TO FR
           READ F NEXT
           DISPLAY ST FR
           CLOSE F
           STOP RUN.
";
    let ways = in_the_ways(&work.join("ways"), "m.cbl", source, &["--dialect", "GC", "--rules", rules.to_str().unwrap()], &[]);
    for (o, left) in &ways {
        assert!(o.status.success() && String::from_utf8_lossy(&o.stdout) == "00\n00\n00AAbcde\n", "{}", shown(o));
        assert_eq!(left.keys().filter(|n| n.starts_with("k.dat")).collect::<Vec<_>>(), ["k.dat"]);
    }
    fs::remove_dir_all(&work).unwrap();
}

/// `docs/using/other-results.md`, "A constant in the RECORD clause": RENEW makes a file of an earlier version anew, as a program with the constant
/// writes it now (HRLHLHCLANU014F005, HRLHLHPDF40I), and leaves every other file alone, in the ways which run it: FILES-1451 to 1455, 1458, 1459,
/// 1490 and 1491. It is run on the only data of a user: whatever it meets, it says it, `old.dat` stays as it was, and only a complete `new.dat`
/// ends with 0. The message which the page shows is that of FILES-1417. The old files are given as bytes, as this version does not write them.
#[test]
#[cfg(unix)]
fn a_constant_in_the_record_clause_as_the_guide_tells_hrlhlhclanu014f005() {
    let pages = ["", "zh/", "ja/"].map(|l| fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../docs/{l}using/other-results.md"))).unwrap().replace("\r\n", "\n"));
    let of = |page: &str| {
        let blocks = page.split("```cobol\n").skip(1).filter(|b| b.contains("PROGRAM-ID. RENEW."));
        let (source, behind) = only::only(blocks, "RENEW").split_once("```").unwrap();
        (source.to_string(), behind.split_once("```text\n").unwrap().1.split_once("\n```").unwrap().0.to_string())
    };
    let (renew, needs) = of(&pages[0]);
    assert!(pages.iter().all(|p| of(p) == (renew.clone(), needs.clone())));
    assert!(cases("file_cases.txt").iter().any(|c| c.title.starts_with("FILES-1417a ") && c.told.as_ref().is_some_and(|t| t.ends_with(&needs))));
    let (unset, there, missing) = ("set DIALECT to MF, IBM, ISO or GC, nothing is done", "new.dat is there already, nothing is done", "old.dat: status 35, nothing is done");
    let (not_such, no_record, at_end) = ("old.dat is not such a file, nothing is done", "old.dat has no record, nothing is done", "old.dat: status 30 behind record 0000000");
    for text in [unset, there, missing, not_such, no_record, at_end, "new.dat is complete, records: ", ", not complete, delete it", "`01 NEW-SHORT PIC X(2).`", "`mv -n new.dat data.dat`", "`39 behind record 00000000`", "`9)`"] {
        assert!(pages.iter().all(|p| p.contains(text)), "{text}");
    }
    // The formats, by their rules: the header of a file of Micro Focus and 2 bytes before each record, which ends at a multiple of 4 and takes 8 at least; for IBM 4
    // bytes with the length and these 4; for the others 4 bytes with the length.
    let header = |most: u8, least: u8| {
        let mut h = [0u8; 128];
        (h[0], h[1], h[39], h[48], h[57], h[61]) = (0x30, 0x7e, 1, 1, most, least);
        h.to_vec()
    };
    let headed = |r: &str| {
        let mut b = [&[0x40, r.len() as u8], r.as_bytes()].concat();
        b.resize(b.len().next_multiple_of(4).max(8), b' ');
        b
    };
    let with_lengths = |dialect: &str, most: u8, least: u8, records: &[&str]| match dialect {
        "MF" => [header(most, least), records.iter().flat_map(|r| headed(r)).collect()].concat(),
        "IBM" => records.iter().flat_map(|r| [&[0, r.len() as u8 + 4, 0, 0], r.as_bytes()].concat()).collect::<Vec<u8>>(),
        _ => records.iter().flat_map(|r| [&[0, r.len() as u8, 0, 0], r.as_bytes()].concat()).collect(),
    };
    // The description of the key, characters 1 to 4, in front of an indexed file of Micro Focus. `kind`: 1 for records of one length, 4 for others.
    let keys = |most: u8, kind: u8| {
        let mut k = [0u8; 75];
        k[..25].copy_from_slice(b"cobaltite indexed file 2\n");
        (k[35], k[44], k[45], k[53], k[57], k[73]) = (75, 4, kind, most, 1, 4);
        k.to_vec()
    };
    let indexed = |source: &str| {
        let mut source = source.to_string();
        for (file, name) in [("OLD", "old"), ("NEW", "new")] {
            let select = format!("{file}-FILE ASSIGN TO \"{name}.dat\" FILE STATUS");
            assert_eq!(source.matches(&select).count(), 1);
            source = source.replace(&select, &format!("{file}-FILE ASSIGN TO \"{name}.dat\"\n               ORGANIZATION INDEXED ACCESS DYNAMIC\n               RECORD KEY {file}-RECORD FILE STATUS"));
        }
        source
    };
    let replaced = |source: &str, from: &str, to: &str| {
        assert_eq!(source.matches(from).count(), 1, "{from}");
        source.replace(from, to)
    };
    let set = |dialect: &str, length: usize| {
        // As the page has it, it is not set.
        let value = if dialect.is_empty() { "SPACES".to_string() } else { format!("\"{dialect}\"") };
        let source = replaced(&renew, "DIALECT PIC X(3) VALUE SPACES", &format!("DIALECT PIC X(3) VALUE {value}"));
        replaced(&source, "78 REC-LEN VALUE 4.", &format!("78 REC-LEN VALUE {length}."))
    };
    let varying = |source: &str, clause: &str| replaced(source, "RECORD CONTAINS REC-LEN", &format!("RECORD VARYING {clause} REC-LEN\n              DEPENDING ON OLD-LENGTH"));
    /// What stands in the way: a command around the one which executes the program.
    #[derive(Clone, Copy, PartialEq)]
    enum Hindered {
        No,
        NoReading,
        NoWriting,
        DiskFull,
    }
    struct Renewed {
        row: &'static str,
        dialect: &'static str,
        source: String,
        old: Option<Vec<u8>>,
        there: Option<Vec<u8>>,
        hindered: Hindered,
        /// How what it shows begins; it ends with 0 only where that is a complete file.
        shows: String,
        /// `None`: whatever it is, it was told as not complete.
        new: Option<Option<Vec<u8>>>,
    }
    let mut all: Vec<Renewed> = Vec::new();
    let mut add = |row, dialect, source: String, old: &[u8], shows: &str, new: Option<Vec<u8>>| all.push(Renewed { row, dialect, source, old: Some(old.to_vec()), there: None, hindered: Hindered::No, shows: shows.to_string(), new: Some(new) });
    let complete = |records: usize| format!("new.dat is complete, records: {records:08}");
    let two = ["ABCD", "EFGH"];
    let shorter = ["ABCD", "XY"];
    let bytes = |parts: &[&str]| parts.concat().into_bytes();
    let old_mf = with_lengths("MF", 4, 4, &two);
    for (dialect, rest) in [("MF", "      "), ("IBM", "\0\0\0\0\0\0"), ("ISO", "\0\0\0\0\0\0")] {
        let old = with_lengths(dialect, 4, 4, &two);
        add("1455", dialect, set(dialect, 4), &old, &complete(2), Some(bytes(&two)));
        add("1455", dialect, set(dialect, 10), &old, &complete(2), Some(bytes(&["ABCD", rest, "EFGH", rest])));
        let old = with_lengths(dialect, 4, 2, &shorter);
        add("1452", dialect, set(dialect, 4), &old, &complete(2), Some(bytes(&["ABCD", "XY  "])));
        add("1452", dialect, set(dialect, 10), &old, &complete(2), Some(bytes(&["ABCD", rest, "XY  ", rest])));
        let one = with_lengths(dialect, 4, 4, &two);
        let (old, new) = if dialect == "MF" { ([keys(4, 4), one].concat(), [keys(4, 1), bytes(&two)].concat()) } else { (one, bytes(&two)) };
        add("1458", dialect, indexed(&set(dialect, 4)), &old, &complete(2), Some(new));
        // Files which are right for RECORD CONTAINS 4, and none.
        let row = match dialect { "MF" => "1454", "IBM" => "1459", _ => "1490" };
        for right in ["ABCDEFGH", "ABCDXYCD", "", "ABCDEFGHI"] {
            add(row, dialect, set(dialect, 4), right.as_bytes(), not_such, None);
        }
        let right = if dialect == "MF" { [keys(4, 1), bytes(&["ABCD"])].concat() } else { bytes(&["ABCD"]) };
        add(row, dialect, indexed(&set(dialect, 4)), &right, if dialect == "MF" { "old.dat: status 39 behind record 00000000, nothing is done" } else { not_such }, None);
        // Old files which break behind a record: cut off, more bytes in the middle, bare records behind them as OPEN EXTEND leaves them.
        let first = with_lengths(dialect, 4, 4, &two[..1]).len();
        for is_indexed in [false, true] {
            let old = if is_indexed { old.clone() } else { with_lengths(dialect, 4, 4, &two) };
            let first = if is_indexed && dialect == "MF" { first + 75 } else { first };
            let source = if is_indexed { indexed(&set(dialect, 4)) } else { set(dialect, 4) };
            let middle = |more: &[u8]| [&old[..first], more, &old[first..]].concat();
            for broken in [old[..old.len() - 3].to_vec(), middle(b"zz"), middle(b"zzzz"), [&old[..], b"NEW1"].concat(), [&old[..], b" \x02AB"].concat()] {
                // OPEN tells a damaged indexed file by 9/041, whose second character is X"29".
                let shows = match dialect { "MF" if is_indexed => "old.dat: status 9) behind record 00000000, nothing is done", "MF" => at_end, _ => not_such };
                add(row, dialect, source.clone(), &broken, shows, None);
            }
        }
        // One of another dialect.
        let other = if dialect == "ISO" { with_lengths("IBM", 4, 4, &two) } else { with_lengths("ISO", 4, 4, &two) };
        add(row, dialect, set(dialect, 4), &other, not_such, None);
    }
    add("1454", "MF", set("MF", 4), &header(4, 4), no_record, None);
    add("1491", "GC", set("GC", 10), b"", no_record, None);
    add("1455", "GC", set("GC", 10), b"ABCDEFGH", &complete(2), Some(with_lengths("GC", 0, 0, &two)));
    add("1458", "GC", indexed(&set("GC", 10)), b"ABCD", &complete(1), Some(with_lengths("GC", 0, 0, &["ABCD"])));
    for right in [with_lengths("GC", 0, 0, &two), with_lengths("GC", 0, 0, &shorter), b"ABCDEFGHI".to_vec(), old_mf.clone(), with_lengths("IBM", 0, 0, &two)[..15].to_vec()] {
        add("1491", "GC", set("GC", 10), &right, not_such, None);
    }
    add("1491", "GC", indexed(&set("GC", 10)), &with_lengths("GC", 0, 0, &["ABCD"]), not_such, None);
    // DIALECT is not set, is none of the four, or is not that of the compiler: also for a file which is right.
    for dialect in ["MF", "IBM", "ISO", "GC"] {
        for value in ["", "ibm", "XX"] {
            add("1451", dialect, set(value, 4), if dialect == "GC" { b"ABCDEFGH" } else { &old_mf }, unset, None);
        }
        for value in ["MF", "IBM", "ISO", "GC"].into_iter().filter(|v| *v != dialect) {
            for old in [old_mf.clone(), with_lengths("IBM", 4, 4, &two), with_lengths("ISO", 4, 4, &two), b"ABCDEFGH".to_vec()] {
                add("1451", dialect, set(value, 4), &old, "old.dat", None);
            }
        }
    }
    // The clauses with VARYING. TO alone has no least length: the shortest record which is described is the shortest which is written.
    let to = varying(&set("MF", 10), "TO");
    let with_short = replaced(&to, "       01 NEW-RECORD PIC X(LONGEST).\n", "       01 NEW-RECORD PIC X(LONGEST).\n       01 NEW-SHORT PIC X(2).\n");
    for source in [varying(&set("MF", 10), "FROM 2 TO"), with_short] {
        add("1453", "MF", source, &with_lengths("MF", 4, 2, &shorter), &complete(2), Some(with_lengths("MF", 10, 2, &shorter)));
    }
    add("1453", "MF", to, &with_lengths("MF", 4, 2, &shorter), "new.dat: status 44, not complete, delete it", Some(with_lengths("MF", 10, 4, &shorter[..1])));
    let one = with_lengths("MF", 4, 4, &["ABCD"]);
    add("1453", "MF", indexed(&varying(&set("MF", 10), "FROM 4 TO")), &[keys(4, 4), one].concat(), &complete(1), Some([keys(10, 4), with_lengths("MF", 10, 4, &["ABCD"])].concat()));
    add("1453", "GC", varying(&set("GC", 10), "TO"), b"ABCDEFGH", &complete(2), Some(with_lengths("GC", 0, 0, &two)));
    add("1453", "GC", indexed(&varying(&set("GC", 10), "TO")), b"ABCD", &complete(1), Some(with_lengths("GC", 0, 0, &["ABCD"])));
    // A second run, one without an old file, and what the machine does not let it do.
    let many: Vec<String> = (0..600).map(|n| format!("{n:04}")).collect();
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    for dialect in ["MF", "IBM", "ISO", "GC"] {
        let length = if dialect == "GC" { 10 } else { 4 };
        for source in [set(dialect, length), indexed(&set(dialect, length))] {
            let is_indexed = source.contains("ORGANIZATION INDEXED");
            let old = |records: &[&str]| match dialect {
                "GC" => bytes(records),
                "MF" if is_indexed => [keys(4, 4), with_lengths("MF", 4, 4, records)].concat(),
                _ => with_lengths(dialect, 4, 4, records),
            };
            let mut hindered = |old: Option<Vec<u8>>, there: Option<&[u8]>, hindered, shows: &str, new| all.push(Renewed { row: "1451", dialect, source: source.clone(), old, there: there.map(<[u8]>::to_vec), hindered, shows: shows.to_string(), new });
            for other in [&b"ABCD"[..], b""] {
                hindered(Some(old(&two)), Some(other), Hindered::No, there, Some(Some(other.to_vec())));
            }
            hindered(None, None, Hindered::No, missing, Some(None));
            hindered(Some(old(&two)), None, Hindered::NoReading, "old.dat: status 37, nothing is done", Some(None));
            hindered(Some(old(&two)), None, Hindered::NoWriting, "new.dat: status 37, not complete, delete it", Some(None));
            hindered(Some(old(&many)), None, Hindered::DiskFull, "new.dat: status 3", None);
        }
    }
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("record-clause-guide-{}", std::process::id()));
    let numbered: Vec<(usize, Renewed)> = all.into_iter().enumerate().collect();
    let wrong: Vec<String> = parallel::each(&numbered, || (), |_, (n, r)| {
        let files: Vec<(&str, &[u8])> = [("old.dat", &r.old), ("new.dat", &r.there)].into_iter().filter_map(|(name, b)| Some((name, b.as_deref()?))).collect();
        let dialect = if r.dialect == "ISO" { "ISO:1985" } else { r.dialect };
        let script = match r.hindered {
            Hindered::No => "\"$@\"",
            Hindered::NoReading => "chmod 000 old.dat; \"$@\"; s=$?; chmod 644 old.dat; exit $s",
            Hindered::NoWriting => "chmod 555 .; \"$@\"; s=$?; chmod 755 .; exit $s",
            Hindered::DiskFull => "trap '' XFSZ; ulimit -f 1; \"$@\"",
        };
        let within = |c: Command| {
            let mut around = Command::new("sh");
            around.args(["-c", script, "sh"]).arg(c.get_program()).args(c.get_args());
            around.current_dir(c.get_current_dir().unwrap());
            around
        };
        let mut wrong = Vec::new();
        for (way, (o, left)) in in_the_ways_within(&work.join(n.to_string()), "renew.cbl", &r.source, &["--dialect", dialect], &files, within).iter().enumerate() {
            let shows = String::from_utf8_lossy(&o.stdout).trim_end().to_string();
            let is_complete = r.shows.starts_with("new.dat is complete");
            let is_told = shows.lines().count() == 1 && shows.starts_with(&r.shows) && (is_complete || shows.ends_with(", nothing is done") || shows.ends_with(", not complete, delete it"));
            let is_left = left.get("old.dat") == r.old.as_ref() && r.new.as_ref().is_none_or(|new| left.get("new.dat") == new.as_ref());
            if o.status.code() != Some(i32::from(!is_complete)) || !is_told || !is_left {
                wrong.push(format!("FILES-{}, {}, way {way}, to show {:?}, old {:?}: {}{left:?}", r.row, r.dialect, r.shows, r.old.as_ref().map(|b| b.escape_ascii().to_string()), shown(o)));
            }
        }
        wrong
    })
    .concat();
    assert!(numbered.len() == 187 && wrong.is_empty(), "{} programs, {} wrong:\n{}", numbered.len(), wrong.len(), wrong.join("\n\n"));
    fs::remove_dir_all(&work).unwrap();
}

/// `docs/using/other-results.md`, FILES-1487: a file with a space at the end of its name, which an earlier translation wrote, is not found by
/// `ASSIGN TO "o.dat "` in any way. After the command of the page it is, and the command leaves both files as they are where an `o.dat`
/// is there already. Not on Windows, which has no such names.
#[test]
#[cfg(unix)]
fn spaces_at_the_end_of_a_file_name_as_the_guide_tells() {
    let pages = ["", "zh/", "ja/"].map(|l| fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../docs/{l}using/other-results.md"))).unwrap().replace("\r\n", "\n"));
    let block = "```sh\nmv -n 'o.dat ' o.dat\n```";
    let message = "its name is only spaces";
    assert!(pages.iter().all(|p| p.matches(block).count() == 1 && p.contains(&format!("`{message}`"))));
    assert!(cases("file_cases.txt").iter().any(|c| c.title.starts_with("FILES-1465a ") && c.told.as_ref().is_some_and(|t| t.contains(message))));
    let source = "       identification division.\n       program-id. reads.\n       environment division.\n       input-output section.\n       file-control.\n\
                  \x20          select f assign to \"o.dat \" organization sequential\n               file status s.\n       data division.\n       file section.\n       fd f.\n\
                  \x20      01 r pic x(4).\n       working-storage section.\n       01 s pic xx.\n       procedure division.\n           open input f\n           display s\n\
                  \x20          if s = \"00\"\n               read f end-read\n               display r\n               close f\n           end-if\n           goback.\n";
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("name-ends-{}", std::process::id()));
    let old: (&str, &[u8]) = ("o.dat ", b"OLD.");
    let other: (&str, &[u8]) = ("o.dat", b"NEW.");
    let renamed: (&str, &[u8]) = ("o.dat", b"OLD.");
    for (before, after, shows) in [(vec![old], vec![renamed], "00\nOLD.\n"), (vec![old, other], vec![old, other], "00\nNEW.\n")] {
        for dialect in ["MF", "IBM", "ISO:1985", "GC"] {
            let reads = |files: &[(&str, &[u8])], shows: &str| {
                for (o, left) in in_the_ways(&work.join("p"), "reads.cbl", source, &["--dialect", dialect], files) {
                    assert!(o.status.success() && String::from_utf8_lossy(&o.stdout) == shows, "{dialect}: {}", shown(&o));
                    assert!(left.len() == files.len() && files.iter().all(|(n, content)| left[*n] == *content), "{dialect}: {left:?}");
                }
            };
            if before.len() == 1 {
                reads(&before, "35\n");
            }
            reads(&after, shows);
        }
        let folder = work.join("mv");
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        before.iter().for_each(|(n, content)| fs::write(folder.join(n), content).unwrap());
        // Its status is not looked at: newer versions of `mv` end with 1 where `-n` left a file.
        Command::new("sh").args(["-c", block.split('\n').nth(1).unwrap()]).current_dir(&folder).output().unwrap();
        let is = left(&folder);
        assert!(is.len() == after.len() && after.iter().all(|(n, content)| is[*n] == *content), "{is:?}");
    }
    fs::remove_dir_all(&work).unwrap();
}

/// `docs/using/other-results.md`: a statement takes the marks of undefined bytes of what it stores and no others, so CANCEL
/// leaves those of a shorter record; what INITIALIZE leaves of them can be used, and that is told; and the ways out of the page (Enterprise COBOL 6.4 Language Reference, pp. 351 and 429; HRLHLHPDF801).
#[test]
fn undefined_bytes_after_other_statements_as_the_guide_tells_hrlhlhpdf801_hrlhlhpdf90b() {
    let (pages, _) = guide("other-results.md", "cobol");
    let headings = ["Undefined bytes after SORT, CANCEL, INITIALIZE and other statements", "SORT、CANCEL、INITIALIZE 等语句之后的未定义字节", "SORT、CANCEL、INITIALIZE などの文の後の未定義のバイト"];
    let [short, after, variable, exception] = [0, 1, 2, 3].map(|n| block_after(&pages, headings, n));
    let warning = block_after_kind(&pages, headings, "text", 0);
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("undefined-after-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    let new = format!("ALL  {}|", " ".repeat(12));
    let old = format!("ALL  AB{}|", " ".repeat(10));
    let [of_read, of_accept] = ["R is used, but READ left it undefined", "G is used, but ACCEPT ... FROM ENVIRONMENT left it undefined"];
    for text in ["READ AB|", &new, &old, of_read, of_accept, "INITIALIZE R", "MOVE SPACES TO R", "none"] {
        assert!(pages.iter().all(|p| p.contains(&format!("`{text}`"))), "{text}");
    }
    let changed = |source: &str, a: &str, b: &str| {
        assert!(source.contains(a), "{a}");
        source.replace(a, b)
    };
    let (read, last) = ("           READ F\n", "           DISPLAY 'ALL  ' R '|'\n");
    let empties = "           INITIALIZE R\n";
    let passed = warning.trim();
    assert!(passed.starts_with("warning: R is used, with bytes which INITIALIZE of R left as they were"), "{passed}");
    for (name, source, lines, told) in [
        ("page", short.clone(), "READ AB|\n".to_string(), Some(of_read)),
        ("whole", changed(&short, "           DISPLAY 'READ ' R(1:LEN) '|'\n", "           DISPLAY R\n"), String::new(), Some(of_read)),
        ("before", changed(&short, read, &format!("           MOVE SPACES TO R\n{read}")), "READ AB|\n".to_string(), Some(of_read)),
        ("after", changed(&short, read, &format!("{read}{after}")), format!("READ AB|\n{old}\n"), None),
        // What INITIALIZE leaves out can be used, and that is told (CHK-190).
        ("initialized", changed(&short, last, &format!("{empties}{last}")), format!("READ AB|\n{new}\n"), Some(passed)),
        ("spaces", changed(&short, last, &format!("           MOVE SPACES TO R\n{empties}{last}")), format!("READ AB|\n{new}\n"), None),
    ] {
        for (o, _) in in_the_ways(&work.join(name), "afterwd.cbl", &source, &["--dialect", "IBM"], &[]) {
            let errors = String::from_utf8_lossy(&o.stderr).into_owned();
            let is_warned = errors.contains("which INITIALIZE of R left");
            let is_told = told.is_none_or(|t| errors.contains(t)) && is_warned == (name == "initialized") && o.status.success() == (told.is_none() || is_warned);
            assert!(is_told && String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n") == lines, "{name}: {}", shown(&o));
        }
    }
    // Java does not have ACCEPT ... FROM ENVIRONMENT.
    let with_value = changed(&variable, "accept g from environment vn\n", &exception);
    for (name, source, lines, told) in [("novar", &variable, "", Some(of_accept)), ("exception", &with_value, "none\n", None)] {
        let folder = work.join(name);
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("novar.cbl"), source).unwrap();
        let cobaltite = |command: &str| {
            let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
            c.args([command, "--dialect", "MF", "--format", "FREE", "novar.cbl"]).current_dir(&folder).env_remove("NOPE_X").stdin(Stdio::null());
            c
        };
        let mut all = vec![cobaltite("run").output().unwrap()];
        match native::options() {
            Err(why) => eprintln!("Skipped: compiled programs: {why}."),
            Ok(options) => {
                let made = cobaltite("compile").args(options).args(["-o", "program"]).output().unwrap();
                assert!(made.status.success(), "{}", shown(&made));
                all.push(Command::new(folder.join("program")).current_dir(&folder).env_remove("NOPE_X").stdin(Stdio::null()).output().unwrap());
            }
        }
        for o in all {
            let is_told = told.map_or(o.status.success(), |t| !o.status.success() && String::from_utf8_lossy(&o.stderr).contains(t));
            assert!(is_told && String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n") == lines, "{name}: {}", shown(&o));
        }
    }
    fs::remove_dir_all(&work).unwrap();
}
