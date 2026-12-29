//! Files of one run of Micro Focus: status of each statement, declaratives, record lengths, line sequential files, keys, LINAGE and
//! names. Every row of `design/cases/files.tsv` which names this test has its program in `file_cases.txt`, with the page it rests on, and runs here with
//! `run`, compiled and translated to Java. Compared are the output, the status of the process, what the run tells and the files,
//! which have to have the same bytes in the three ways. The programs of `indexed_cases.txt` are the same for the rows of
//! `design/cases/indexed-file-format.tsv` which name this test; a letter after the number tells several of one row apart.
//!
//! A case starts with `=== <id> <name>: <what it is> (<page>)`. The line after it has the status (`stops`: any but that of a program
//! which ended well; `any`: no page settles what happens, only the three ways are compared with each other), the dialect, and for
//! `run`, `compiled` and `java`: `yes`, `no` (refused there, not yet), `read` (not run that way: another row tells what it does) or
//! `wrong` (a known defect, `defect` in the table). A case which
//! is `wrong` is run too: one which holds fails the test, so who corrects the defect writes `yes` and `ok`.
//! `--- in <name> <text>` is a file which is there before, `--- protected <name> <text>` one which may only be read, `--- env <name>
//! <text>` a variable of the environment, `--- file <name> <text>` a file which has to be there afterwards, `--- told <text>` what the
//! run says on its error output, `--- args <arguments>` more arguments for `cobaltite`. \\, \n, \r, \t, \0 and \x with two hexadecimal
//! digits, up to \x7f, are written so in the texts of files.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

mod native;
mod parallel;

const RULES: &str = "format = 1\nname = 'unix-mf'\nextends = ['MF']\nplatform = 'unix'\n";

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
    before: Vec<(String, String)>,
    protected: Vec<(String, String)>,
    variables: Vec<(String, String)>,
    after: Vec<(String, String)>,
}

/// The name and the contents of a file, from `<name> <text>`.
fn file(line: &str) -> (String, String) {
    let (name, text) = line.split_once(' ').unwrap_or((line, ""));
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
    (name.to_string(), out)
}

/// Those of `tests/<name>`.
fn cases(name: &str) -> Vec<Case> {
    let text = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join(name)).unwrap().replace("\r\n", "\n");
    let mut all = Vec::new();
    for case in text.split("=== ").skip(1) {
        let (title, rest) = case.split_once('\n').unwrap();
        let (facts, rest) = rest.split_once('\n').unwrap();
        let facts: Vec<&str> = facts.strip_prefix("--- ").unwrap().split(' ').collect();
        let fact = |name: &str| facts[facts.iter().position(|f| *f == name).unwrap_or_else(|| panic!("{title}: no {name}")) + 1].to_string();
        let (before, rest) = rest.split_once("--- source\n").unwrap();
        let (source, rest) = rest.split_once("--- out\n").unwrap();
        let facts = |what: &str| before.lines().filter_map(|l| l.strip_prefix(what)).map(file).collect::<Vec<_>>();
        assert!(before.lines().all(|l| ["--- in ", "--- protected ", "--- env ", "--- args "].iter().any(|p| l.starts_with(p))), "{title}");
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
            before: facts("--- in "),
            protected: facts("--- protected "),
            variables: facts("--- env "),
            after: Vec::new(),
        };
        for line in rest.lines() {
            if let Some(told) = line.strip_prefix("--- told ") {
                case.told = Some(told.to_string());
            } else if let Some(after) = line.strip_prefix("--- file ") {
                case.after.push(file(after));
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
    if !is_status || out.trim_end_matches('\n') != case.out.trim_end_matches('\n') || case.told.as_ref().is_some_and(|t| !String::from_utf8_lossy(&o.stderr).contains(t.as_str())) {
        return Some(shown(o));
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
    let mut cases = cases("file_cases.txt");
    cases.extend(self::cases("indexed_cases.txt"));
    assert!(cases.len() > 300, "{} cases", cases.len());
    let cobaltite = |command: &str, case: &Case, folder: &Path| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        c.arg(command).args(["--format", "FREE", "--dialect"]).arg(&case.dialect);
        if case.dialect.split(':').next() == Some("MF") {
            c.arg("--rules").arg(&rules);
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
    let options = native::options();
    if let Err(why) = options {
        eprintln!("Skipped: compiled programs: {why}.");
    }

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
        let mut judge = |way: &str, mark: &str, differs: Option<String>| match (mark, differs) {
            ("read", _) => {}
            ("wrong", None) => wrong.push(format!("{way} is marked wrong and holds")),
            // Refused: it says so, and nothing was executed.
            ("no", Some(is)) if refused(&is) => {}
            ("no", is) => wrong.push(format!("{way} is marked no and runs: {is:?}")),
            ("wrong", Some(is)) if refused(&is) => wrong.push(format!("{way} is marked wrong and is refused: {is}")),
            ("wrong", _) | (_, None) => {}
            (_, Some(is)) => wrong.push(format!("{way}: {is}")),
        };
        let ran = cobaltite("run", case, &run).output().unwrap();
        judge("run", &case.run, differs(case, &ran, &run));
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
            let done = if made.status.success() { Command::new(compiled.join("program")).current_dir(&compiled).envs(case.variables.iter().cloned()).stdin(Stdio::null()).output().unwrap() } else { made };
            judge("compiled", &case.compiled, differs(case, &done, &compiled).or_else(|| as_run(&done, &compiled)));
        }
        if case.java == "read" {
            return (!wrong.is_empty()).then(|| format!("{}\n{}", case.title, wrong.join("\n")));
        }
        let made = cobaltite("java", case, &java).args(["-o", "."]).output().unwrap();
        if !made.status.success() {
            // What run refuses before anything is executed, the translation refuses too; `no` is one which it refuses alone.
            let differs = if case.java == "no" { Some(shown(&made)) } else { differs(case, &made, &java).or_else(|| as_run(&made, &java)) };
            judge("java", &case.java, differs);
        } else {
            let files: Vec<String> = fs::read_dir(&java).unwrap().flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|n| n.ends_with(".java") && !(is_runtime(n) && folder.join(n).exists())).collect();
            let made = javac(&java, Some(&folder), &files);
            let done = if made.status.success() {
                let classes = std::env::join_paths([java.as_path(), folder.as_path()]).unwrap();
                Command::new("java").args(["-XX:TieredStopAtLevel=1", "-XX:+UseSerialGC", "-XX:-UsePerfData", "-cp"]).arg(classes).arg("M").current_dir(&java).envs(case.variables.iter().cloned()).stdin(Stdio::null()).output().unwrap()
            } else {
                made
            };
            let differs = differs(case, &done, &java).or_else(|| as_run(&done, &java));
            judge("java", &case.java, differs);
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
    let table = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../design/cases/files.tsv")).unwrap().replace("\r\n", "\n");
    let rows: Vec<Vec<&str>> = table.lines().skip(1).map(|l| l.split('\t').collect()).collect();
    let marked: Vec<Vec<String>> = cases("file_cases.txt")
        .iter()
        .map(|case| {
            let ways = [&case.run, &case.compiled, &case.java];
            let state = match () {
                _ if case.status == "any" => "unsettled",
                _ if ways.iter().any(|w| *w != "yes") => "defect",
                _ => "ok",
            };
            let id = case.title.split(' ').next().unwrap();
            [id].into_iter().chain(ways.map(|w| if w == "no" { "no" } else { "yes" })).chain([state]).map(str::to_string).collect()
        })
        .collect();
    let told: Vec<Vec<String>> = rows.iter().filter(|r| r[7].contains("file_cases.rs::file_cases")).map(|r| [r[0], r[4], r[5], r[6], r[8]].map(str::to_string).to_vec()).collect();
    assert_eq!(told, marked);
    assert!(rows.iter().all(|r| r.len() == 9 && !r[2].is_empty() && !r[3].is_empty()), "a row without an expectation or a page");
}

/// The rows of the indexed files which name `file_cases` are those which have a program in `indexed_cases.txt`, and the table tells what the
/// programs are marked with. The other rows are tested elsewhere, or tell why not.
#[test]
fn rows_of_indexed_files_have_their_programs() {
    let table = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../design/cases/indexed-file-format.tsv")).unwrap().replace("\r\n", "\n");
    let rows = table.lines().skip(1).map(|l| l.split('\t').collect::<Vec<_>>()).filter(|r| r[7].contains("file_cases.rs::file_cases"));
    let told: BTreeMap<&str, Vec<&str>> = rows.map(|r| (r[0], r[4..7].to_vec())).collect();
    let mut marked: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for case in cases("indexed_cases.txt") {
        let id = case.title.split(' ').next().unwrap();
        let ways: Vec<String> = [&case.run, &case.compiled, &case.java].map(|w| if w == "wrong" { "yes" } else { w.as_str() }.to_string()).to_vec();
        let ways_of_row = marked.entry(id.trim_end_matches(|c: char| c.is_ascii_lowercase()).to_string()).or_insert(ways.clone());
        assert_eq!(*ways_of_row, ways, "{id}");
    }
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
    let _ = fs::remove_dir_all(work);
    let folder = |way: &str| {
        let folder = work.join(way);
        fs::create_dir_all(&folder).unwrap();
        fs::write(work.join(name), source).unwrap();
        files.iter().for_each(|(n, content)| fs::write(folder.join(n), content).unwrap());
        folder
    };
    let cobaltite = |command: &str, folder: &Path| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        c.arg(command).args(args).arg(Path::new("..").join(name)).current_dir(folder).stdin(Stdio::null());
        c
    };
    let run = folder("r");
    let mut all = vec![(cobaltite("run", &run).output().unwrap(), left(&run))];
    match native::options() {
        Err(why) => eprintln!("Skipped: compiled programs: {why}."),
        Ok(options) => {
            let compiled = folder("c");
            let made = cobaltite("compile", &compiled).args(options).args(["-o", "program"]).output().unwrap();
            assert!(made.status.success(), "{}", shown(&made));
            all.push((Command::new(compiled.join("program")).current_dir(&compiled).stdin(Stdio::null()).output().unwrap(), left(&compiled)));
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
    all.push((Command::new("java").args(["-XX:-UsePerfData", "-cp", ".", &class]).current_dir(&java).stdin(Stdio::null()).output().unwrap(), left(&java)));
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
