//! Programs of Hitachi COBOL2002. Every row of `design/cases/hitachi.tsv` which names `hitachi_cases` has its programs in
//! `hitachi_cases.txt`, with the page it rests on; a letter after the number tells several of one row apart. Each runs here with `run`,
//! compiled and translated to Java, with HITACHI and with HITACHI64. Compared are the output, the status of the process, what the run
//! tells and the files, which have to be the same in the three ways and with both.
//!
//! A case starts with `=== <id> <what it is> (<page>)`. The line after it has the status (`stops`: any but that of a program which ended
//! well), and for `run`, `compiled` and `java`: `yes`, `no` (refused there, not yet, with the words of `--- not yet`: `not_yet/mod.rs`) or `wrong` (a known
//! defect: it runs, and one which holds fails the test, so who corrects it writes `yes`).
//! Before the source: `--- dialects <names>` for others than the two (`GC+IBM` are the rules of cobc with `-std=ibm`), `--- rule <key> =
//! <value>` a line of `[run]` in a rule file of the case, `--- without <keys>` a rule file of a user without `extends`, with all rules of the
//! dialect but these, `--- unguaranteed <code>` or `--- measured <code>` a point of behaviour no manual settles with this level, `--- in <name> <text>` a file which is
//! there before, `--- folder <name>`, `--- env <name> <text>`. After the output: `--- told <text>` what the error output has, `--- silent
//! <text>` what it does not have, `--- file <name> <text>` a file which has to be there, `--- missing <name>` one which must not be.
//! In the texts of files `\n`, `\0` and `\x` with two hexadecimal digits are written so.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

mod native;
mod not_yet;
mod parallel;
mod selection;

use not_yet::NotYet;

const CASES: &str = "hitachi_cases.txt";

struct Case {
    id: String,
    title: String,
    status: String,
    /// `run`, `compiled` and `java`.
    ways: [String; 3],
    dialects: Vec<String>,
    /// The lines before the source, and those after the output, each as its first word and the rest.
    before: Vec<(String, String)>,
    after: Vec<(String, String)>,
    source: String,
    out: String,
}

fn facts<'a>(list: &'a [(String, String)], what: &'a str) -> impl Iterator<Item = &'a str> {
    list.iter().filter(move |(w, _)| w == what).map(|(_, text)| text.as_str())
}

/// The name and the bytes of a file, from `<name> <text>`.
fn file(line: &str) -> (&str, Vec<u8>) {
    let (name, text) = line.split_once(' ').unwrap_or((line, ""));
    let (mut out, mut rest) = (Vec::new(), text.as_bytes());
    while let [first, after @ ..] = rest {
        let (byte, length) = match (first, after) {
            (b'\\', [b'n', ..]) => (b'\n', 2),
            (b'\\', [b'0', ..]) => (0, 2),
            (b'\\', [b'x', a, b, ..]) => (u8::from_str_radix(std::str::from_utf8(&[*a, *b]).unwrap(), 16).unwrap(), 4),
            _ => (*first, 1),
        };
        out.push(byte);
        rest = &rest[length..];
    }
    (name, out)
}

fn cases() -> Vec<Case> {
    let text = not_yet::cases_of(CASES);
    let word = |line: &str| {
        let (what, rest) = line.strip_prefix("--- ").unwrap_or_else(|| panic!("{line}")).split_once(' ').unwrap();
        (what.to_string(), rest.to_string())
    };
    let known = |list: &[(String, String)], words: &[&str], title: &str| assert!(list.iter().all(|(w, _)| words.contains(&w.as_str())), "{title}: {list:?}");
    let mut all = Vec::new();
    for case in text.split("=== ").skip(1) {
        let (title, rest) = case.split_once('\n').unwrap();
        let (marks, rest) = rest.split_once('\n').unwrap();
        let marks: Vec<&str> = marks.strip_prefix("--- ").unwrap().split(' ').collect();
        let mark = |name: &str| marks.windows(2).find(|m| m[0] == name).unwrap_or_else(|| panic!("{title}: no {name}"))[1].to_string();
        let (before, rest) = rest.split_once("--- source\n").unwrap();
        let (source, rest) = rest.split_once("--- out\n").unwrap();
        let before: Vec<_> = before.lines().map(word).collect();
        let (after, out): (Vec<&str>, Vec<&str>) = rest.lines().partition(|l| l.starts_with("--- "));
        let after: Vec<_> = after.into_iter().map(word).collect();
        known(&before, &["dialects", "rule", "without", "unguaranteed", "measured", "in", "folder", "env"], title);
        known(&after, &["told", "silent", "file", "missing"], title);
        let dialects = facts(&before, "dialects").next().unwrap_or("HITACHI HITACHI64").split(' ').map(str::to_string).collect();
        all.push(Case {
            id: title.split(' ').next().unwrap().to_string(),
            title: title.to_string(),
            status: mark("status"),
            ways: ["run", "compiled", "java"].map(mark),
            dialects,
            before,
            after,
            source: source.to_string(),
            out: out.join("\n"),
        });
    }
    all
}

fn shown(o: &Output) -> String {
    format!("{:?}\n{}{}", o.status.code(), String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

/// What is not as the case has it.
fn differs(case: &Case, o: &Output, folder: &Path) -> Option<String> {
    let is_status = if case.status == "stops" { !o.status.success() } else { o.status.code() == case.status.parse().ok() };
    let (out, told) = (String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
    if !is_status || out.trim_end_matches('\n') != case.out.trim_end_matches('\n') {
        return Some(shown(o));
    }
    if let Some(text) = facts(&case.after, "told").find(|t| !told.contains(*t)) {
        return Some(format!("it does not tell \"{text}\": {}", shown(o)));
    }
    if let Some(text) = facts(&case.after, "silent").find(|t| told.contains(*t)) {
        return Some(format!("it tells \"{text}\": {}", shown(o)));
    }
    let is = |name: &str| fs::read(folder.join(name)).map_or("not there".to_string(), |b| b.escape_ascii().to_string());
    let wrong = facts(&case.after, "file").map(file).find(|(name, expected)| is(name) != expected.escape_ascii().to_string()).map(|(name, _)| name);
    let wrong = wrong.or_else(|| facts(&case.after, "missing").find(|name| folder.join(name).exists()));
    wrong.map(|name| format!("file {name}: {}\n{}", is(name), shown(o)))
}

/// The files which the program can have made or changed.
fn left(folder: &Path) -> BTreeMap<String, Vec<u8>> {
    let is_made = |n: &str| n.ends_with(".java") || n.ends_with(".class") || n.starts_with("program");
    let files = fs::read_dir(folder).unwrap().flatten().filter(|e| e.path().is_file());
    files.map(|e| (e.file_name().into_string().unwrap(), fs::read(e.path()).unwrap())).filter(|(n, _)| !is_made(n)).collect()
}

fn java_files(folder: &Path) -> Vec<String> {
    fs::read_dir(folder).unwrap().flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|n| n.ends_with(".java")).collect()
}

fn javac(folder: &Path, classes: Option<&Path>, files: &[String]) -> Output {
    let mut c = Command::new("javac");
    c.args(["-J-XX:TieredStopAtLevel=1", "-J-XX:+UseSerialGC", "-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", "-d", "."]);
    if let Some(classes) = classes {
        c.arg("-cp").arg(classes);
    }
    c.args(files).current_dir(folder).stdin(Stdio::null()).output().expect("javac has to be on the PATH")
}

/// The rule file of the test for a dialect of Hitachi.
fn rules_of_test(dialect: &str) -> Option<String> {
    let rules = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/hitachi-rules.toml");
    let text = fs::read_to_string(rules).ok()?;
    dialect.starts_with("HITACHI").then(|| text.replace("[\"HITACHI64\"]", &format!("[\"{dialect}\"]")))
}

/// A rule file which extends no other and has every rule of the dialect but those with these keys.
fn rules_of_a_user(dialect: &str, without: &[&str]) -> String {
    let told = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["rules", "--json", "--dialect", dialect]).output().unwrap();
    let told: serde_json::Value = serde_json::from_slice(&told.stdout).unwrap();
    let rules: Vec<(&str, &str)> = told["rules"].as_array().unwrap().iter().map(|r| (r["key"].as_str().unwrap(), r["value"].as_str().unwrap())).collect();
    assert!(without.iter().all(|key| rules.iter().any(|(k, _)| k == key)), "{dialect} has no value for one of {without:?}");
    let lines = rules.iter().filter(|(key, _)| !without.contains(key)).map(|(key, value)| format!("{key} = {value}\n"));
    format!("format = 1\nname = 'user'\nsyntax = '{dialect}'\n{}", lines.collect::<String>())
}

/// The options of `cobaltite` for the case, whose rule files go into `here`.
fn options(case: &Case, dialect: &str, here: &Path) -> Vec<String> {
    let of_dialect = if dialect.contains('+') { vec!["--rules", "GC", "--rules", dialect] } else { vec!["--dialect", dialect] };
    let mut args: Vec<String> = ["--format", "FREE"].iter().chain(&of_dialect).map(|a| a.to_string()).collect();
    let without = facts(&case.before, "without").next().map(|keys| rules_of_a_user(dialect, &keys.split(' ').collect::<Vec<_>>()));
    let mut last = without.or_else(|| rules_of_test(dialect)).map(|text| {
        fs::write(here.join("test.toml"), text).unwrap();
        "test.toml".to_string()
    });
    let lines: Vec<&str> = facts(&case.before, "rule").collect();
    if !lines.is_empty() {
        let extends = last.as_deref().unwrap_or(dialect);
        fs::write(here.join("case.toml"), format!("format = 1\nname = 'case'\nextends = ['{extends}']\n[run]\n{}\n", lines.join("\n"))).unwrap();
        last = Some("case.toml".into());
    }
    if let Some(rules) = last {
        args.extend(["--rules".into(), here.join(rules).to_str().unwrap().into()]);
    }
    for level in ["unguaranteed", "measured"] {
        args.extend(facts(&case.before, level).flat_map(|code| ["--unspecified".to_string(), format!("{code}={level}")]));
    }
    args
}

fn cobaltite(command: &str, args: &[String], folder: &Path) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
    c.arg(command).args(args).arg("../m.cbl").current_dir(folder).stdin(Stdio::null());
    c
}

/// The runtime of Java and its classes, which are the same for all: from the first program which has every part of it that the cases use.
fn java_runtime(work: &Path) -> PathBuf {
    let folder = work.join("runtime/j");
    fs::create_dir_all(&folder).unwrap();
    let source = "identification division. program-id. M. environment division. input-output section. file-control.\n\
        select f assign to \"f.dat\". data division. file section. fd f. 01 r pic x(4). procedure division. open output f close f stop run.\n";
    fs::write(folder.join("../m.cbl"), source).unwrap();
    let made = cobaltite("java", &["--format", "FREE", "--dialect", "MF"].map(String::from), &folder).args(["-o", "."]).output().unwrap();
    assert!(made.status.success(), "{}", shown(&made));
    // The program is not of the runtime: each case has its own `M`.
    fs::remove_file(folder.join("M.java")).unwrap();
    let made = javac(&folder, None, &java_files(&folder));
    assert!(made.status.success(), "{}", shown(&made));
    folder
}

#[test]
fn hitachi_cases() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("hitachi-cases-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    let runtime = java_runtime(&work);
    let not_yet = NotYet::of(&[CASES]);
    let native = native::options();
    if let Err(why) = native {
        eprintln!("Skipped: compiled programs: {why}.");
    }
    let cases = selection::selected(cases(), |c| c.id.as_str());
    let wrong: Vec<String> = parallel::each(&cases, || (), |_, case| {
        let mut wrong = Vec::new();
        for dialect in &case.dialects {
            wrong.extend(of_dialect(case, dialect, &work.join(format!("{}-{}", case.id, dialect.replace(':', "-"))), &runtime, &not_yet).into_iter().map(|w| format!("{dialect}: {w}")));
        }
        (!wrong.is_empty()).then(|| format!("{}\n{}", case.title, wrong.join("\n")))
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(wrong.is_empty(), "{} of {} cases differ:\n{}", wrong.len(), cases.len(), wrong.join("\n\n"));
    fs::remove_dir_all(&work).unwrap();
}

/// The run of a program, with what was told when it was made: a point which is accepted before the program runs has its warning there.
fn after(made: Output, mut run: Output) -> Output {
    run.stderr.splice(0..0, made.stderr);
    run
}

/// What is wrong with a case in the three ways, with one dialect.
fn of_dialect(case: &Case, dialect: &str, here: &Path, runtime: &Path, not_yet: &NotYet) -> Vec<String> {
    let folders = ["r", "c", "j"].map(|f| here.join(f));
    for folder in &folders {
        fs::create_dir_all(folder).unwrap();
        facts(&case.before, "in").map(file).for_each(|(name, content)| fs::write(folder.join(name), content).unwrap());
        facts(&case.before, "folder").for_each(|name| fs::create_dir(folder.join(name)).unwrap());
    }
    fs::write(here.join("m.cbl"), &case.source).unwrap();
    let args = options(case, dialect, here);
    let variables: Vec<(&str, &str)> = facts(&case.before, "env").map(|v| v.split_once(' ').unwrap()).collect();
    let [run, compiled, java] = &folders;
    let mut wrong = Vec::new();
    let mut judge = |way: usize, o: &Output, ran: Option<&Output>| {
        let name = ["run", "compiled", "java"][way];
        if case.ways[way] == "wrong" {
            if differs(case, o, &folders[way]).is_none() {
                wrong.push(format!("{name} is marked wrong and holds"));
            } else if !o.status.success() {
                wrong.push(format!("{name} is marked wrong and does not run: {}", shown(o)));
            }
            return;
        }
        if case.ways[way] == "no" {
            wrong.extend(not_yet.differs(&case.id, name, o));
            return;
        }
        let as_run = |ran: &Output| (left(&folders[way]) != left(run)).then(|| format!("other files than with run:\n{}{:?}\nrun: {}{:?}", shown(o), left(&folders[way]), shown(ran), left(run)));
        wrong.extend(differs(case, o, &folders[way]).or_else(|| ran.and_then(as_run)).map(|is| format!("{name}: {is}")));
    };
    let ran = cobaltite("run", &args, run).envs(variables.iter().copied()).output().unwrap();
    judge(0, &ran, None);
    if let Ok(native) = native::options() {
        let made = cobaltite("compile", &args, compiled).args(native).args(["-o", "program"]).output().unwrap();
        // What run refuses before anything is executed, compile refuses too.
        let done = match made.status.success() {
            true => after(made, Command::new(compiled.join("program")).current_dir(compiled).envs(variables.iter().copied()).stdin(Stdio::null()).output().unwrap()),
            false => made,
        };
        judge(1, &done, Some(&ran));
    }
    let mut done = cobaltite("java", &args, java).args(["-o", "."]).output().unwrap();
    if done.status.success() {
        let made = done;
        let files: Vec<String> = java_files(java).into_iter().filter(|n| !runtime.join(n).exists()).collect();
        let classes = std::env::join_paths([java.as_path(), runtime]).unwrap();
        done = javac(java, Some(runtime), &files);
        if done.status.success() {
            let mut c = Command::new("java");
            c.args(["-XX:TieredStopAtLevel=1", "-XX:+UseSerialGC", "-XX:-UsePerfData", "-cp"]).arg(classes).arg("M");
            done = after(made, c.current_dir(java).envs(variables.iter().copied()).stdin(Stdio::null()).output().unwrap());
        }
    }
    judge(2, &done, Some(&ran));
    wrong
}

/// The rows which name `hitachi_cases` are those which have a program, and the table tells what the programs are marked with: all programs
/// of a row go the same ways, so that a `yes` is one of each of them. A row with a way that is `wrong` is a `defect`.
#[test]
fn every_row_has_its_programs() {
    let table = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../design/cases/hitachi.tsv")).unwrap().replace("\r\n", "\n");
    let selection = selection::Selection::given();
    let rows = table.lines().skip(1).map(|l| l.split('\t').collect::<Vec<_>>()).filter(|r| r[7].contains("hitachi_cases.rs::hitachi_cases"));
    let told: BTreeMap<String, (Vec<String>, bool)> =
        rows.filter(|r| selection.has(r[0])).map(|r| (r[0].to_string(), (r[4..7].iter().map(|w| w.to_string()).collect(), r[8] == "defect"))).collect();
    let mut marked: BTreeMap<String, (Vec<String>, bool)> = BTreeMap::new();
    for case in cases().into_iter().filter(|c| selection.has(&c.id)) {
        let row = case.id.trim_end_matches(|c: char| c.is_ascii_lowercase()).to_string();
        let ways = case.ways.iter().map(|w| if w == "wrong" { "yes" } else { w }.to_string()).collect();
        let is = (ways, case.ways.iter().any(|w| w == "wrong"));
        assert_eq!(*marked.entry(row).or_insert(is.clone()), is, "{}", case.id);
    }
    assert_eq!(told, marked);
}

/// The blocks of a page of the guide, which are the same in the three languages, and the pages.
fn blocks_of_guide(pages: [&str; 3]) -> Vec<String> {
    let [english, others @ ..] = pages.map(|p| p.replace('\r', "").split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1.to_string()).collect::<Vec<_>>());
    assert!(others.iter().all(|o| *o == english));
    english
}

/// A run with programs of IBM and of Micro Focus: whether zero keeps the minus sign, and what a MOVE of such a zero to an edited item
/// does, go by the program with the statement (HRLHLHDPF60RS005, HRLHLHPDF40G: UAR022), also when the other one has come back. A program
/// of Micro Focus cannot call one of another dialect, as the size of its system area is not known. The programs are those of
/// docs/using/other-results.md.
#[test]
fn the_sign_of_zero_in_a_run_of_two_dialects() {
    let pages = [
        include_str!("../../../docs/using/other-results.md"),
        include_str!("../../../docs/zh/using/other-results.md"),
        include_str!("../../../docs/ja/using/other-results.md"),
    ];
    const NOT_TOGETHER: &str = "not supported when compiling: programs which are compiled with different rules for CALL";
    assert!(pages.iter().all(|p| p.contains(NOT_TOGETHER) && p.contains("UAR022=unguaranteed") && p.contains("ADD 0 TO A")));
    let blocks: Vec<String> = blocks_of_guide(pages).into_iter().filter(|b| ["CUTMF", "MF.cbl", "SHOWMF", "[   -0]", "a numeric-edited item"].iter().any(|w| b.contains(w))).collect();
    let [settings, cut_ibm, cut_mf, signs, show_ibm, show_mf, first_shown, stops] = &blocks[..] else { panic!("{blocks:#?}") };
    // The same MOVE of the program of IBM once more, after the CALL.
    let statements = &cut_ibm[cut_ibm.find("           MOVE B TO A").unwrap()..cut_ibm.find("           CALL").unwrap()];
    let twice = cut_ibm.replace("           CALL 'CUTMF'\n", &format!("           CALL 'CUTMF'\n{statements}"));
    assert_ne!(twice, *cut_ibm);
    let computed = show_mf.replace("           MOVE A TO E", "           ADD 0 TO A\n           MOVE A TO E");
    assert_ne!(computed, *show_mf);
    let both = format!("{first_shown}[    0]\n");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("two-dialects-{}", std::process::id()));
    let of = |command: &str, folder: &Path, sources: [&str; 2]| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        c.args([command, "--project", "."]).args(sources).current_dir(folder).stdin(Stdio::null());
        c
    };
    let (cut, show) = (["CUTIBM.cbl", "CUTMF.cbl"], ["SHOWIBM.cbl", "SHOWMF.cbl"]);
    let accepted = "\n[unspecified]\nrules = { UAR022 = \"unguaranteed\" }\n";
    // The sources, their settings beside those of the page, what they show, and the message with which the run stops.
    let all: [(&str, [&str; 2], [&str; 2], &str, String, Option<&str>); 5] = [
        ("signs", cut, [cut_ibm, cut_mf], "", signs.clone(), None),
        ("again", cut, [&twice, cut_mf], "", format!("{signs}CUTIBM: PLUS\n"), None),
        ("edited", show, [show_ibm, show_mf], "", first_shown.clone(), Some(stops.trim())),
        ("computed", show, [show_ibm, &computed], "", both.clone(), None),
        ("accepted", show, [show_ibm, show_mf], accepted, both, None),
    ];
    for (name, sources, texts, more, expected, stops) in all {
        let folder = work.join(name);
        fs::create_dir_all(folder.join("j")).unwrap();
        fs::write(folder.join("cobaltite.toml"), format!("{settings}{more}")).unwrap();
        sources.iter().zip(texts).for_each(|(file, text)| fs::write(folder.join(file), text).unwrap());
        let mut all = vec![of("run", &folder, sources).output().unwrap()];
        match native::options() {
            Err(why) => eprintln!("Skipped: compiled programs: {why}."),
            Ok(options) => {
                // Such programs are not compiled together, as they find each other by different rules.
                let made = of("compile", &folder, sources).args(options).args(["-o", "program"]).output().unwrap();
                assert!(!made.status.success() && String::from_utf8_lossy(&made.stderr).contains(NOT_TOGETHER), "{}", shown(&made));
            }
        }
        let made = of("java", &folder, sources).args(["-o", "j"]).output().unwrap();
        assert!(made.status.success(), "{}", shown(&made));
        let compiled = javac(&folder.join("j"), None, &java_files(&folder.join("j")));
        assert!(compiled.status.success(), "{}", shown(&compiled));
        let class = sources[0].strip_suffix(".cbl").unwrap().to_lowercase();
        let class = class[..1].to_uppercase() + &class[1..];
        all.push(Command::new("java").args(["-XX:-UsePerfData", "-cp", ".", &class]).current_dir(folder.join("j")).stdin(Stdio::null()).output().unwrap());
        for o in all {
            let is_end = match stops {
                Some(text) => !o.status.success() && String::from_utf8_lossy(&o.stderr).contains(text),
                None => o.status.success(),
            };
            assert!(is_end && String::from_utf8_lossy(&o.stdout) == expected, "{name}: {}", shown(&o));
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// docs/using/hitachi.md: the message with which programs of Hitachi are refused, in each way and for both dialects, before anything
/// runs, and the commands which read them. The pages of the rules say that they are not executed yet.
/// docs/using/hitachi.md: the fenced programs of the three pages run and show what the page says, the refused ones with
/// their words, the rule file example is read by `rules`, the quoted messages are in the pages, and the commands which
/// read programs work on them.
#[test]
fn the_guide_on_hitachi() {
    let pages = [include_str!("../../../docs/using/hitachi.md"), include_str!("../../../docs/zh/using/hitachi.md"), include_str!("../../../docs/ja/using/hitachi.md")];
    let quoted = [
        "it is not known how FUJITSU executes programs",
        "it is not known how HITACHI executes the file F: there are no rules for run.files.assigned-name, run.files.length-of-record, run.files.rest-of-area, run.files.status and run.files.record-contains",
        "not supported: opening F, as its name is empty: it ends at the first space or X'00' (3021-3-602-50, p. 124)",
        "not supported: the file F is assigned to stdin, which is a standard file of the process (3021-3-602-50, p. 125) and not done yet",
        "not supported: the file F is assigned to the device SYS-01, whose path is in the environment variable CBL_SYS_01 (3021-3-602-50, p. 126), which is not done yet: write the path as a literal, or move it to a data item and assign the file to that",
        "by the rule run.display-numbers = \"sign-in-front\"",
        "cobaltite rules --rules our-run.toml --dialect HITACHI64 --why run.binary-byte-order",
    ];
    for page in pages {
        for text in quoted {
            assert!(page.contains(text), "the guide does not have {text:?}");
        }
        for command in ["check", "lint", "format", "layout", "analyze"] {
            assert!(page.contains(&format!("`{command}`")), "the guide does not name {command}");
        }
    }
    // The Java refusal of the signed example is a line of not_yet.tsv, as three_ways reads it.
    let not_yet = include_str!("three_ways/not_yet.tsv");
    assert!(
        not_yet.lines().any(|l| l.starts_with("java\t") && l.contains("by the rule run.display-numbers = \"sign-in-front\"")),
        "not_yet.tsv has no line for the signed DISPLAY of Java"
    );
    let blocks = blocks_of_guide(pages);
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("guide-hitachi-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    let runtime = java_runtime(&work);
    let args = ["--format", "FREE", "--dialect", "HITACHI"].map(String::from);
    let mut settings: Option<String> = None;
    let mut programs = 0;
    for (number, block) in blocks.iter().enumerate() {
        if block.starts_with("[unspecified]") {
            settings = Some(block.trim_end().to_string());
            continue;
        }
        if block.starts_with("format = 1") {
            let folder = work.join("rules");
            fs::create_dir_all(&folder).unwrap();
            fs::write(folder.join("our-run.toml"), block).unwrap();
            for (key, value) in [("run.binary-byte-order", "big-endian"), ("run.sign-of-zero", "dropped")] {
                let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["rules", "--rules", "our-run.toml", "--dialect", "HITACHI64", "--why", key]).current_dir(&folder).output().unwrap();
                assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).contains(value), "{key}: {}", shown(&o));
            }
            continue;
        }
        assert!(block.contains("identification division."), "a block of the guide which is no program: {block}");
        programs += 1;
        let program_settings = settings.take();
        let is_project = program_settings.is_some();
        let base = work.join(format!("p{number}"));
        for way in ["r", "c", "j"] {
            let folder = base.join(way);
            fs::create_dir_all(&folder).unwrap();
            fs::write(folder.join("m.cbl"), block).unwrap();
            if let Some(settings) = &program_settings {
                fs::write(folder.join("cobaltite.toml"), format!("[source]\nformat = \"free\"\ndialect = \"hitachi\"\n{settings}\n")).unwrap();
            }
        }
        let of_args: Vec<String> = if is_project { vec!["--project".into(), ".".into()] } else { args.to_vec() };
        let refused_file = block.contains("select f assign");
        let signed = block.contains("sign trailing separate");
        let expected = if block.contains("0.01") {
            "  123.45"
        } else if block.contains("compute c = a * b") {
            "35"
        } else if block.contains("value 33") {
            "033"
        } else if signed {
            "-012 +012 012-"
        } else if block.contains("not >= is the operator") {
            "not >= is the operator\nnot <> is logical"
        } else if refused_file {
            ""
        } else {
            panic!("unexpected program of the guide: {block}")
        };
        let of = |way: &str, args: &[String], more: &[&str]| -> Output {
            let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
            c.arg(match way {
                "r" => "run",
                "c" => "compile",
                _ => "java",
            })
            .args(args)
            .arg("m.cbl")
            .args(more)
            .current_dir(base.join(way))
            .stdin(Stdio::null());
            c.output().unwrap()
        };
        let ran = of("r", &of_args, &[]);
        if refused_file {
            let message = quoted[1];
            assert!(ran.status.code() == Some(1) && ran.stdout.is_empty() && String::from_utf8_lossy(&ran.stderr).contains(message), "file example: {}", shown(&ran));
            continue;
        }
        assert!(ran.status.success() && String::from_utf8_lossy(&ran.stdout).trim_end_matches('\n') == expected, "run: {}", shown(&ran));
        if signed || block.contains("value 33") {
            assert!(String::from_utf8_lossy(&ran.stderr).contains("URR070"), "no warning of URR070 for run: {}", shown(&ran));
        }
        match native::options() {
            Err(why) => eprintln!("Skipped: compiled programs: {why}."),
            Ok(native) => {
                let made = of("c", &of_args, native.iter().map(String::as_str).chain(["-o", "program"]).collect::<Vec<_>>().as_slice());
                let done = if made.status.success() {
                    let program = base.join("c/program");
                    after(made, Command::new(program).current_dir(base.join("c")).stdin(Stdio::null()).output().unwrap())
                } else {
                    made
                };
                assert!(done.status.success() && String::from_utf8_lossy(&done.stdout).trim_end_matches('\n') == expected, "compiled: {}", shown(&done));
            }
        }
        let java = if signed {
            let o = of("j", &of_args, &["-o", "."]);
            assert!(o.status.code() == Some(1) && o.stdout.is_empty() && String::from_utf8_lossy(&o.stderr).contains(quoted[5]), "java: {}", shown(&o));
            continue;
        } else {
            let made = of("j", &of_args, &["-o", "."]);
            assert!(made.status.success(), "java: {}", shown(&made));
            let files: Vec<String> = java_files(&base.join("j")).into_iter().filter(|n| !runtime.join(n).exists()).collect();
            let classes = std::env::join_paths([base.join("j").as_path(), runtime.as_path()]).unwrap();
            let compiled = javac(&base.join("j"), Some(&runtime), &files);
            assert!(compiled.status.success(), "javac: {}", shown(&compiled));
            let o = Command::new("java").args(["-XX:TieredStopAtLevel=1", "-XX:+UseSerialGC", "-XX:-UsePerfData", "-cp"]).arg(classes).arg("M").current_dir(base.join("j")).stdin(Stdio::null()).output().unwrap();
            after(made, o)
        };
        assert!(java.status.success() && String::from_utf8_lossy(&java.stdout).trim_end_matches('\n') == expected, "java: {}", shown(&java));
    }
    assert_eq!(programs, 6, "the programs of the guide");
    // check, lint, format, layout and analyze read the programs.
    let folder = work.join("read");
    fs::create_dir_all(folder.join("w")).unwrap();
    fs::write(folder.join("w/m.cbl"), blocks.iter().find(|b| b.contains("compute c = a * b")).unwrap()).unwrap();
    for command in ["check", "lint", "format", "layout"] {
        let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args([command, "--format", "FREE", "--dialect", "HITACHI", "m.cbl"]).current_dir(folder.join("w")).output().unwrap();
        assert!(o.status.success(), "{command}: {}", shown(&o));
    }
    fs::write(folder.join("cobaltite.toml"), "[source]\nformat = \"free\"\ndialect = \"hitachi\"\n").unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["analyze", "--project", ".", "-o", "g"]).current_dir(&folder).output().unwrap();
    assert!(o.status.success() && fs::read_dir(folder.join("g")).unwrap().count() > 0, "analyze: {}", shown(&o));
    fs::remove_dir_all(&work).unwrap();
}

/// The table of docs/using/rule-files.md for a rule file which extends no other: each rule which it can leave out, with the value which
/// holds then and the program of HIT-039, 185 and 187 which runs without the key; and the line for one which extends IBM (HIT-197).
#[test]
fn the_guide_on_rule_files_which_leave_rules_out() {
    let text = not_yet::cases_of(CASES);
    let case = |id: &str| text.split("=== ").find(|c| c.starts_with(id)).unwrap_or_else(|| panic!("{id}"));
    for page in [include_str!("../../../docs/using/rule-files.md"), include_str!("../../../docs/zh/using/rule-files.md"), include_str!("../../../docs/ja/using/rule-files.md")] {
        for (key, values, ids) in [
            ("binary-byte-order", &["\"big-endian\""][..], &["HIT-187a"][..]),
            ("stop-with-text", &["\"shown\""], &["HIT-187b"]),
            ("sign-of-zero", &["\"kept\"", "\"dropped\"", "environment = \"micro-focus\""], &["HIT-185a", "HIT-039a", "HIT-186a", "HIT-186b"]),
        ] {
            let line = page.lines().find(|l| l.trim_start().starts_with(&format!("| `{key}` |"))).unwrap_or_else(|| panic!("{key}"));
            assert!(values.iter().all(|v| line.contains(&format!("`{v}`"))), "{line}");
            for id in ids {
                let case = case(id);
                assert!(case.lines().any(|l| l.starts_with(&format!("--- without run.{key}"))) && !case.contains(&format!("--- rule {key}")), "{id}");
            }
        }
        assert!(["syntax = \"HITACHI\"", "environment = \"micro-focus\"", "sign-of-zero = \"kept\""].iter().all(|w| page.contains(&format!("`{w}`"))));
    }
    assert!(case("HIT-197a").contains("--- dialects IBM\n--- rule environment = 'micro-focus'\n"));
}

/// `check` and `lint` tell what `run` refuses of the operands of STRING and UNSTRING, in the same words, and nothing of a part which
/// UNSTRING takes apart (ISO/IEC FCD 1989:2001, pp. 542 and 551; 619, 641 and 654 for the functions): the programs of HIT-042 to 044 and HIT-182.
#[test]
fn check_and_lint_tell_the_operands_of_string() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("hitachi-check-{}", std::process::id()));
    let cases = cases();
    for id in ["HIT-042", "HIT-043", "HIT-044a", "HIT-044b", "HIT-044c", "HIT-182a", "HIT-182b", "HIT-182c"] {
        let case = cases.iter().find(|c| c.id == id).unwrap();
        for dialect in &case.dialects {
            let here = work.join(format!("{id}-{dialect}"));
            fs::create_dir_all(here.join("w")).unwrap();
            fs::write(here.join("m.cbl"), &case.source).unwrap();
            for command in ["check", "lint"] {
                let o = cobaltite(command, &options(case, dialect, &here), &here.join("w")).output().unwrap();
                let told = shown(&o);
                match facts(&case.after, "told").next() {
                    Some(words) => assert!(!o.status.success() && told.contains(words), "{id} {dialect} {command}: {told}"),
                    None => assert!(!told.contains("reference modification"), "{id} {dialect} {command}: {told}"),
                }
            }
        }
    }
    fs::remove_dir_all(&work).unwrap();
}
