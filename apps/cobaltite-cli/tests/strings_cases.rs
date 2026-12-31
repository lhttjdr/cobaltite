//! STRING, UNSTRING, INSPECT, reference modification and the intrinsic functions of Micro Focus: every row of
//! `design/cases/strings-functions.tsv`, each a program in `strings_cases.txt` with the page it rests on. `run`, the
//! compiled program and Java have to show the same, end with the same status, and tell the same where the run stops.
//!
//! A case starts with `=== <id> <what it is> (<pages>)`. The line after it tells for each way:
//! - `right`: it does what the case has;
//! - `wrong`: a known defect (`defect` in the table). The case fails when it does what the case has: who corrects it
//!   writes `right`. `--- seen` is a part of what it shows or tells today, so that it does not fail for another reason;
//! - `refused`: the translation is refused, not yet done, with nothing written and the words of `--- not yet` (`not_yet/mod.rs`);
//! - `?`: nobody has looked. The case fails and tells what it does; `COBALTITE_WRITE_CASES=1` writes `right` or `refused`
//!   in its place where it does that.
//!
//! What the case has is `--- out`, what is shown, and `--- told`, words of the message where the program stops (with
//! `--- out` before it) or is refused (without). A case with `--- unsettled` is one which no page
//! settles: with words, it is refused with them; with `--- out` alone, it is accepted without a word, and the three ways only
//! have to agree on what they show, which is no evidence.
//!
//! A case with `--- unguaranteed <code>` stops at this point of `docs/unspecified-behaviour.md` by default. It is run a second time
//! with `--unspecified <code>=unguaranteed`: this part has what is shown then, and the warning has to name the point.
//!
//! `--- dialect MF:VC-5.0`, before the program, is the release it is run with, and `--- edition VC 6.0 ja` the edition of its
//! pages, which are else those of Visual COBOL 11.0 in Japanese. A program with `$set dbcs` is read as Shift_JIS.
//! `--- told java` has the words of Java where its message is another one.

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex, OnceLock};

mod native;
mod not_yet;
mod parallel;
mod selection;

use not_yet::NotYet;

const WAYS: [&str; 3] = ["run", "compiled", "java"];

struct Case {
    id: String,
    title: String,
    ways: [String; 3],
    source: String,
    out: Option<String>,
    told: Option<String>,
    /// The words of Java, where its message is another.
    told_java: Option<String>,
    seen: Option<String>,
    dialect: Option<String>,
    edition: String,
    is_settled: bool,
    /// The code of a point, and what is shown where it is accepted.
    unguaranteed: Option<(String, String)>,
}

/// A program is written whole, or as its data and its procedure division alone.
fn whole(source: &str) -> String {
    if source.contains("program-id") {
        return source.to_string();
    }
    let (set, rest) = if source.starts_with("$set") { source.split_once('\n').unwrap() } else { ("", source) };
    let set = if set.is_empty() { String::new() } else { format!("{set}\n") };
    format!("{set}identification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n{rest}goback.\n")
}

fn cases() -> Vec<Case> {
    let text = not_yet::cases_of("strings_cases.txt");
    let mut all = Vec::new();
    for case in text.split("\n=== ").map(|c| c.strip_prefix("=== ").unwrap_or(c)) {
        let (title, rest) = case.split_once('\n').unwrap();
        let (id, title) = title.split_once(' ').unwrap();
        let (ways, rest) = rest.split_once('\n').unwrap();
        let ways: Vec<&str> = ways.strip_prefix("--- ").unwrap_or_else(|| panic!("{id}: no ways")).split(' ').collect();
        let ways = WAYS.map(|way| {
            let state = ways[ways.iter().position(|w| *w == way).unwrap_or_else(|| panic!("{id}: no {way}")) + 1];
            assert!(["right", "wrong", "refused", "?"].contains(&state), "{id}: {way} {state}");
            state.to_string()
        });
        let (mut source, mut parts) = (String::new(), HashMap::new());
        let mut part = None;
        let (mut dialect, mut edition) = (None, "VC 11.0 ja".to_string());
        for line in rest.lines() {
            if let Some(name) = line.strip_prefix("--- dialect ") {
                dialect = Some(name.to_string());
            } else if let Some(name) = line.strip_prefix("--- edition ") {
                edition = name.to_string();
            } else if let Some(code) = line.strip_prefix("--- unguaranteed ") {
                part = Some(code);
                parts.insert(code, Vec::new());
            } else if let Some(name) = line.strip_prefix("--- ") {
                assert!(["out", "told", "told java", "unsettled", "seen"].contains(&name), "{id}: {name}");
                part = Some(name);
                parts.insert(name, Vec::new());
            } else if let Some(part) = part {
                parts.get_mut(part).unwrap().push(line);
            } else {
                source += line;
                source.push('\n');
            }
        }
        let mut take = |name: &str| parts.remove(name).map(|lines: Vec<&str>| lines.join("\n").trim_end_matches('\n').to_string());
        let told_java = take("told java");
        assert!(told_java.is_none() || told_java.as_ref().is_some_and(|w| !w.is_empty()), "{id}: which message is expected of Java?");
        let (out, told, unsettled, seen) = (take("out"), take("told"), take("unsettled"), take("seen"));
        assert_eq!(seen.as_ref().is_some_and(|s| !s.is_empty()), ways.iter().any(|w| w == "wrong"), "{id}: what is seen where it is wrong?");
        assert!(told.as_ref().is_none_or(|w| !w.is_empty()), "{id}: which message is expected?");
        let unguaranteed = part.filter(|p| !["out", "told", "told java", "unsettled", "seen"].contains(p)).map(|code| (code.to_string(), take(code).unwrap()));
        let is_settled = unsettled.is_none();
        let words = told.or(unsettled.filter(|w| !w.is_empty()));
        assert!(out.is_some() || words.is_some(), "{id}: nothing is expected");
        all.push(Case { id: id.into(), title: title.into(), ways, source: whole(&source), is_settled, told: words, told_java, seen, dialect, edition, out, unguaranteed });
    }
    all
}

/// The pages as `design/README.md` has them: `HRLHLHPDFC07, GUID-9DE0BF67 (VC 11.0 ja)`.
fn source(pages: &str, edition: &str) -> String {
    format!("{} ({edition})", pages.replace(' ', ", "))
}

/// The row of the case in `design/cases/strings-functions.tsv`.
fn row(case: &Case) -> String {
    let (title, pages) = case.title.strip_suffix(')').and_then(|t| t.rsplit_once(" (")).unwrap_or_else(|| panic!("{}: no page", case.id));
    let shown = case.out.as_ref().map(|o| if o.is_empty() { "nothing shown".to_string() } else { format!("shown: {}", o.replace('\n', " / ")) });
    let mut expected = match (&case.told, shown) {
        (Some(told), Some(shown)) => format!("the run stops with \"{told}\", {shown}"),
        (Some(told), None) => format!("refused with \"{told}\", nothing shown"),
        (None, Some(shown)) if !case.is_settled => format!("no page tells; accepted without a word, {shown}"),
        (None, shown) => shown.unwrap(),
    };
    if case.ways[0] == "refused" {
        expected = format!("not yet: refused before the run; the page has {expected}");
    }
    if let Some((code, out)) = &case.unguaranteed {
        expected += &format!("; {code}=unguaranteed: a warning, shown: {}", out.replace('\n', " / "));
    }
    let wrong: Vec<&str> = WAYS.iter().zip(&case.ways).filter(|(_, state)| *state == "wrong").map(|(way, _)| *way).collect();
    if !wrong.is_empty() {
        expected += &format!(" (wrong in: {}; there: {})", wrong.join(", "), case.seen.as_deref().unwrap_or_default().replace('\n', " / "));
    }
    let state = match () {
        _ if !wrong.is_empty() => "defect",
        _ if !case.is_settled => "unsettled",
        _ if case.ways[0] == "refused" || case.unguaranteed.is_some() => "refused",
        _ => "ok",
    };
    // Where none can do it yet, the test runs the refusal of `run`.
    let [run, compiled, java] = [0, 1, 2].map(|way| match case.ways[way].as_str() {
        "?" => "not looked at",
        "refused" if way > 0 || state != "refused" => "no",
        _ => "yes",
    });
    let (id, source) = (&case.id, source(pages, &case.edition));
    format!("{id}\t{title}\t{}\t{source}\t{run}\t{compiled}\t{java}\tapps/cobaltite-cli/tests/strings_cases.rs::strings_cases\t{state}", expected.trim_end())
}

/// Every row of the table has its program, and every program its row, with the same title, pages, result and state.
/// `COBALTITE_WRITE_CASES=1` writes the table from the programs.
#[test]
fn the_table_has_the_cases() {
    let made: Vec<(String, String)> = cases().iter().map(|c| (c.id.clone(), row(c))).collect();
    selection::table_is_of("strings-functions.tsv", &made);
}

fn shown(o: &Output) -> String {
    format!("{:?}\n{}{}", o.status.code(), String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

/// Whether the program did what the case has.
fn fits(case: &Case, way: &str, o: &Output) -> bool {
    let out = String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n");
    let is_out = out.trim_end_matches('\n') == case.out.as_deref().unwrap_or("");
    let is_told = match case.told_java.as_ref().filter(|_| way == "java").or(case.told.as_ref()) {
        // A crash is no refusal: it has no status of its own.
        Some(told) => o.status.code().is_some_and(|c| c != 0) && String::from_utf8_lossy(&o.stderr).contains(told.as_str()),
        None => o.status.success(),
    };
    is_out && is_told
}

fn javac(folder: &Path, classes: Option<&Path>, files: &[String]) -> Output {
    let mut c = Command::new("javac");
    c.args(["-J-XX:TieredStopAtLevel=1", "-J-XX:+UseSerialGC", "-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", "-d", "."]);
    if let Some(classes) = classes {
        c.arg("-cp").arg(classes);
    }
    c.args(files).current_dir(folder).output().expect("javac has to be on the PATH")
}

/// The Java runtime, compiled once for each form in which the translation writes it.
#[derive(Default)]
struct Runtimes(Mutex<HashMap<BTreeMap<String, Vec<u8>>, Arc<OnceLock<PathBuf>>>>);

impl Runtimes {
    fn classes(&self, work: &Path, from: &Path, names: &[String]) -> PathBuf {
        let files: BTreeMap<String, Vec<u8>> = names.iter().map(|n| (n.clone(), fs::read(from.join(n)).unwrap())).collect();
        let mut known = self.0.lock().unwrap();
        let number = known.len();
        let one = known.entry(files.clone()).or_default().clone();
        drop(known);
        one.get_or_init(|| {
            let folder = work.join(format!("runtime-{number}"));
            fs::create_dir_all(&folder).unwrap();
            for (name, bytes) in &files {
                fs::write(folder.join(name), bytes).unwrap();
            }
            let made = javac(&folder, None, names);
            assert!(made.status.success(), "{}", shown(&made));
            folder
        })
        .clone()
    }
}

/// `level`: a point which is accepted, `UAR013=unguaranteed`. The rules are those of the newest release also for another one,
/// as those of its storage are not known.
fn cobaltite(command: &str, folder: &Path, case: &Case, level: Option<&str>) -> Command {
    let is_dbcs = fs::read_to_string(folder.join("../m.cbl")).unwrap().starts_with("$set dbcs");
    let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
    c.arg(command).args(["--format", "FREE", "--dialect", case.dialect.as_deref().unwrap_or("MF")]);
    if case.dialect.is_some() {
        c.args(["--rules", "MF"]);
    }
    c.args(is_dbcs.then_some(["--encoding", "Shift_JIS"]).into_iter().flatten()).arg("../m.cbl").current_dir(folder).stdin(Stdio::null());
    if let Some(level) = level {
        c.args(["--unspecified", level]);
    }
    c
}

/// What a way did: the output of the program, or that of the translation where it was refused.
struct Done {
    output: Output,
    is_translated: bool,
    /// What the translation told of a program which it did translate, such as a point which is accepted.
    told_before: String,
}

fn in_java(folder: &Path, work: &Path, runtimes: &Runtimes, case: &Case, level: Option<&str>) -> Done {
    let made = cobaltite("java", folder, case, level).args(["-o", "."]).output().unwrap();
    if !made.status.success() {
        return Done { output: made, is_translated: false, told_before: String::new() };
    }
    let told_before = String::from_utf8_lossy(&made.stderr).into_owned();
    let is_runtime = |name: &String| ["Cobol", "Functions.java", "HexFloat.java", "Unspecified.java"].iter().any(|r| name.starts_with(r));
    let mut files: Vec<String> = fs::read_dir(folder).unwrap().flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|n| n.ends_with(".java")).collect();
    files.sort();
    let (runtime, own): (Vec<String>, Vec<String>) = files.into_iter().partition(is_runtime);
    let classes = runtimes.classes(work, folder, &runtime);
    let made = javac(folder, Some(&classes), &own);
    let output = if made.status.success() {
        let path = std::env::join_paths([folder, &classes]).unwrap();
        Command::new("java").args(["-XX:TieredStopAtLevel=1", "-XX:+UseSerialGC", "-XX:-UsePerfData", "-cp"]).arg(path).arg("M").current_dir(folder).stdin(Stdio::null()).output().unwrap()
    } else {
        made
    };
    Done { output, is_translated: true, told_before }
}

/// Writes what was found in place of `?` into the cases.
fn write_ways(found: &[(String, &str, &str)]) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/strings_cases.txt");
    let mut lines: Vec<String> = fs::read_to_string(&path).unwrap().replace("\r\n", "\n").lines().map(String::from).collect();
    for (id, way, state) in found {
        let at = lines.iter().position(|l| l.starts_with(&format!("=== {id} "))).unwrap() + 1;
        lines[at] = lines[at].replace(&format!("{way} ?"), &format!("{way} {state}"));
    }
    fs::write(&path, lines.join("\n") + "\n").unwrap();
}

#[test]
fn strings_cases() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("strings-cases-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    let cases = selection::selected(cases(), |c| &c.id);
    let not_yet = NotYet::of(&["strings_cases.txt"]);
    let options = native::options();
    if let Err(why) = options {
        eprintln!("Skipped: compiled programs: {why}.");
    }
    let runtimes = Runtimes::default();
    let found_ways = Mutex::new(Vec::new());
    let wrong: Vec<String> = parallel::each(&cases, || (), |_, case| {
        let here = work.join(&case.id);
        let folders = WAYS.map(|w| here.join(w));
        folders.iter().for_each(|f| fs::create_dir_all(f).unwrap());
        fs::write(here.join("m.cbl"), &case.source).unwrap();
        let mut wrong = Vec::new();
        for (way, (folder, state)) in WAYS.iter().zip(folders.iter().zip(&case.ways)) {
            let done = |level: Option<&str>| {
                Some(match (*way, options) {
                    ("run", _) => {
                        let output = cobaltite("run", folder, case, level).output().unwrap();
                        // 1 is a program which is refused before it starts, 3 one which stops.
                        Done { is_translated: output.status.code() != Some(1), output, told_before: String::new() }
                    }
                    ("java", _) => in_java(folder, &work, &runtimes, case, level),
                    (_, Err(_)) => return None,
                    (_, Ok(options)) => {
                        let made = cobaltite("compile", folder, case, level).args(options).args(["-o", "program"]).output().unwrap();
                        match made.status.success() {
                            true => Done { output: Command::new(folder.join("program")).current_dir(folder).stdin(Stdio::null()).output().unwrap(), is_translated: true, told_before: String::from_utf8_lossy(&made.stderr).into_owned() },
                            false => Done { output: made, is_translated: false, told_before: String::new() },
                        }
                    }
                })
            };
            let Some(first) = done(None) else { continue };
            let is_refused = !first.is_translated && first.output.status.code() == Some(1) && first.output.stdout.is_empty() && !fits(case, way, &first.output);
            let is_as_told = match state.as_str() {
                "right" => fits(case, way, &first.output),
                "wrong" => !fits(case, way, &first.output) && shown(&first.output).replace("\r\n", "\n").contains(case.seen.as_deref().unwrap()),
                "refused" => {
                    let differs = not_yet.differs(&case.id, way, &first.output);
                    let is_as_told = differs.is_none() && is_refused;
                    wrong.extend(differs);
                    is_as_told
                }
                _ => {
                    let found = if fits(case, way, &first.output) { "right" } else if is_refused { "refused" } else { "?" };
                    found_ways.lock().unwrap().push((case.id.clone(), *way, found));
                    false
                }
            };
            if !is_as_told {
                wrong.push(format!("{way}, {state} in the case: {}", shown(&first.output)));
            }
            if let Some((code, out)) = case.unguaranteed.as_ref().filter(|_| state != "refused") {
                let done = done(Some(&format!("{code}=unguaranteed"))).unwrap();
                let told = done.told_before + &String::from_utf8_lossy(&done.output.stderr);
                let o = done.output;
                let warnings = told.lines().filter(|l| l.contains("warning: ") && l.contains(&format!("{code} "))).count();
                let is_out = String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n").trim_end_matches('\n') == out;
                if !(o.status.success() && is_out && warnings == 1) {
                    wrong.push(format!("{way}, {code}=unguaranteed, {warnings} warnings: {}", shown(&o)));
                }
            }
        }
        (!wrong.is_empty()).then(|| format!("{} {}\n{}", case.id, case.title, wrong.join("\n")))
    })
    .into_iter()
    .flatten()
    .collect();
    if std::env::var_os("COBALTITE_WRITE_CASES").is_some() {
        write_ways(&found_ways.into_inner().unwrap());
    }
    assert!(wrong.is_empty(), "{} of {} cases differ:\n{}", wrong.len(), cases.len(), wrong.join("\n\n"));
    fs::remove_dir_all(&work).unwrap();
}

const GUIDE: [&str; 3] = [
    include_str!("../../../docs/using/strings-functions.md"),
    include_str!("../../../docs/zh/using/strings-functions.md"),
    include_str!("../../../docs/ja/using/strings-functions.md"),
];

/// What `cobaltite run`, a compiled program and Java do with a program of the guide, with the way; without LLVM not compiled.
fn every_way(work: &Path, runtimes: &Runtimes, source: &str) -> Vec<(&'static str, Output)> {
    let folders = WAYS.map(|w| work.join(w));
    folders.iter().for_each(|f| fs::create_dir_all(f).unwrap());
    let id = source.split("PROGRAM-ID. ").nth(1).unwrap().split('.').next().unwrap();
    fs::write(work.join("m.cbl"), source.replace(&format!("PROGRAM-ID. {id}."), "PROGRAM-ID. M.")).unwrap();
    let case = Case {
        id: "guide".into(),
        title: String::new(),
        ways: WAYS.map(|_| "right".to_string()),
        source: String::new(),
        out: None,
        told: None,
        told_java: None,
        seen: None,
        dialect: None,
        edition: String::new(),
        is_settled: true,
        unguaranteed: None,
    };
    let mut all = vec![("run", cobaltite("run", &folders[0], &case, None).output().unwrap())];
    if let Ok(options) = native::options() {
        let made = cobaltite("compile", &folders[1], &case, None).args(options).args(["-o", "program"]).output().unwrap();
        all.push(("compiled", match made.status.success() {
            true => Command::new(folders[1].join("program")).current_dir(&folders[1]).stdin(Stdio::null()).output().unwrap(),
            false => made,
        }));
    }
    all.push(("java", in_java(&folders[2], work, runtimes, &case, None).output));
    all
}

/// The examples of docs/using/strings-functions.md, the same in the three languages: NUMVAL-F stops at an exponent without a
/// sign (GUID-5166B535, HRLHLHPDF790), and with one gives the number; the program with items which the pages of STRING, UNSTRING
/// and REVERSE do not allow is refused with a message for each, and the corrected one runs.
#[test]
fn the_guide_on_strings_and_functions_guid_5166b535_hrlhlhpdfc07_hrlhlhpdfc0b_hrlhlhpdf71a() {
    let [english, chinese, japanese] =
        GUIDE.map(|page| page.replace('\r', "").split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1.to_string()).collect::<Vec<_>>());
    assert_eq!(english, chinese);
    assert_eq!(english, japanese);
    // Those after the sixth: on names of functions, run by crates/cobaltite-interp/tests/micro_focus.rs, and of other dialects,
    // run by `strings_dialects.rs`.
    let [amount, message, orders, messages, corrected, shows, ..] = &english[..] else { panic!("{english:?}") };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("guide-strings-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    let runtimes = Runtimes::default();
    for (way, o) in every_way(&work, &runtimes, amount) {
        assert!(!o.status.success() && o.stdout.is_empty(), "{way}: {}", shown(&o));
        let told = if way == "java" { "1.5E3" } else { message.trim() };
        assert!(String::from_utf8_lossy(&o.stderr).contains(told), "{way}: {}", shown(&o));
    }
    assert!(amount.contains("\"1.5E3\""));
    for (way, o) in every_way(&work, &runtimes, &amount.replace("\"1.5E3\"", "\"1.5E+3\"")) {
        assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).trim_end() == "0150000", "{way}: {}", shown(&o));
    }
    let long = amount.replace("PIC X(8) VALUE \"1.5E3\"", "PIC X(20) VALUE \"12345678901234567E+0\"");
    for (way, o) in every_way(&work, &runtimes, &long) {
        assert!(!o.status.success() && o.stdout.is_empty() && String::from_utf8_lossy(&o.stderr).contains("12345678901234567E+0"), "{way}: {}", shown(&o));
    }
    for (way, o) in every_way(&work, &runtimes, orders) {
        assert!(!o.status.success() && o.stdout.is_empty(), "{way}: {}", shown(&o));
        let told = String::from_utf8_lossy(&o.stderr);
        assert_eq!(messages.lines().count(), 4);
        messages.lines().for_each(|m| assert!(told.contains(m), "{way}: {m}\n{told}"));
    }
    for (way, o) in every_way(&work, &runtimes, corrected) {
        assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).trim_end() == shows.trim_end(), "{way}: {}", shown(&o));
    }
    fs::remove_dir_all(&work).unwrap();
}

/// What `cobaltite run`, a compiled program and Java do with a program of the guide, under a policy level: the status,
/// what is shown, what is told, and whether it was translated.
fn ways_under(work: &Path, runtimes: &Runtimes, source: &str, level: Option<&str>) -> Vec<(&'static str, Option<i32>, String, String, bool)> {
    let folders = WAYS.map(|w| work.join(w));
    folders.iter().for_each(|f| fs::create_dir_all(f).unwrap());
    let id = source.split("PROGRAM-ID. ").nth(1).unwrap().split('.').next().unwrap();
    fs::write(work.join("m.cbl"), source.replace(&format!("PROGRAM-ID. {id}."), "PROGRAM-ID. M.")).unwrap();
    let case = Case {
        id: "guide".into(),
        title: String::new(),
        ways: WAYS.map(|_| "right".to_string()),
        source: String::new(),
        out: None,
        told: None,
        told_java: None,
        seen: None,
        dialect: None,
        edition: String::new(),
        is_settled: true,
        unguaranteed: None,
    };
    let mut all = Vec::new();
    let o = cobaltite("run", &folders[0], &case, level).stdin(Stdio::null()).output().unwrap();
    all.push(("run", o.status.code(), String::from_utf8_lossy(&o.stdout).into_owned(), String::from_utf8_lossy(&o.stderr).into_owned(), true));
    if let Ok(options) = native::options() {
        let _ = fs::remove_file(folders[1].join("program"));
        let made = cobaltite("compile", &folders[1], &case, level).args(options).args(["-o", "program"]).output().unwrap();
        if made.status.success() {
            let o = Command::new(folders[1].join("program")).current_dir(&folders[1]).stdin(Stdio::null()).output().unwrap();
            let told = format!("{}{}", String::from_utf8_lossy(&made.stderr), String::from_utf8_lossy(&o.stderr));
            all.push(("compiled", o.status.code(), String::from_utf8_lossy(&o.stdout).into_owned(), told, true));
        } else {
            all.push(("compiled", made.status.code(), String::from_utf8_lossy(&made.stdout).into_owned(), String::from_utf8_lossy(&made.stderr).into_owned(), false));
        }
    }
    let done = in_java(&folders[2], work, runtimes, &case, level);
    let told = format!("{}{}", done.told_before, String::from_utf8_lossy(&done.output.stderr));
    all.push(("java", done.output.status.code(), String::from_utf8_lossy(&done.output.stdout).into_owned(), told, done.is_translated));
    all
}

/// The section "Functions with an approximate result (UAR012)" of docs/using/strings-functions.md, the same in the three
/// languages (HRLHLHCLANU038, pzm1742953020927, HRLHLPDF603S005, zqh1742953045959): AVERAGE runs in the three ways; ROOT
/// is refused at the default with the message of UAR012 and runs with `UAR012=unguaranteed` by the command and by
/// `cobaltite.toml`; SINE is refused at every level with the message of COMP-2; the table lines are in the three pages.
#[test]
fn the_guide_on_approximate_functions_uar012_pzm1742953020927_hrlhlhclanu038() {
    let pages = GUIDE.map(|page| page.replace('\r', ""));
    let section = |page: &str| -> Vec<String> {
        let text = page.split("<a id=\"approximate-functions\"></a>").nth(1).unwrap().split("<a id=\"names-of-functions\"></a>").next().unwrap();
        text.split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1.to_string()).collect()
    };
    let blocks = section(&pages[0]);
    assert_eq!(blocks, section(&pages[1]));
    assert_eq!(blocks, section(&pages[2]));
    let pick = |needle: &str| blocks.iter().find(|b| b.contains(needle)).unwrap_or_else(|| panic!("no block with {needle}")).clone();
    let (average, root, toml, sine) = (pick("PROGRAM-ID. AVERAGE."), pick("PROGRAM-ID. ROOT."), pick("[unspecified]"), pick("PROGRAM-ID. SINE."));
    for row in [
        "| `FUNCTION MEAN(1 2 4)` with ARITHMETIC\"MF\", default | refused (UAR012) | `     2.3333`, no setting |",
        "| `(1 - FUNCTION MEAN(0 0 1) * 3) * 10 ** 38` in `PIC 9V9(4)`, `UAR012=unguaranteed` | `10000` (1.0000, 38 threes) | `01000` (0.1000, 39 threes), also at default |",
        "| `(FUNCTION SQRT(2) - 1) * 10 ** 38 ROUNDED` in `PIC 9(38)`, `UAR012=unguaranteed` | `41421356237309504880168872420969807857` (40 digits) | `41421356237309504880168872420969807856` (39 digits) |",
        "| `FUNCTION SIN(1)` without `ROUNDED` in `PIC 9V9(17)`, `UAR012=unguaranteed` | runs, shows `084147098480789650` | refused at every level |",
    ] {
        assert!(pages[0].contains(row), "the table line is missing: {row}");
    }
    for needed in [
        "`FUNCTION MEAN(1 2 4)`",
        "`     2.3333`",
        "`(1 - FUNCTION MEAN(0 0 1) * 3) * 10 ** 38`",
        "`10000`",
        "`01000`",
        "`(FUNCTION SQRT(2) - 1) * 10 ** 38 ROUNDED`",
        "`41421356237309504880168872420969807857`",
        "`41421356237309504880168872420969807856`",
        "`FUNCTION SIN(1)`",
        "`084147098480789650`",
    ] {
        for page in &pages {
            assert!(page.contains(needed), "the table has not {needed}");
        }
    }
    for needed in [
        "cobaltite run --dialect MF --unspecified UAR012=unguaranteed ROOT.cbl",
        "cobaltite run --project . ROOT.cbl",
        "COMPUTE N = (1 - FUNCTION MEAN(0 0 1) * 3) * 10 ** 38",
        "`01000`",
    ] {
        for page in &pages {
            assert!(page.contains(needed), "missing {needed}");
        }
    }
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("guide-uar012-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    let runtimes = Runtimes::default();
    let under = |name: &str, source: &str, level: Option<&str>| {
        let folder = work.join(name);
        fs::create_dir_all(&folder).unwrap();
        ways_under(&folder, &runtimes, source, level)
    };
    for (way, code, stdout, told, _) in under("average", &average, None) {
        assert_eq!((code, stdout.trim_end()), (Some(0), "     2.6667"), "{way}: {told}");
    }
    for (way, code, stdout, told, _) in under("root-default", &root, None) {
        assert_eq!((code, stdout.is_empty()), (Some(1), true), "{way}: {told}");
        assert!(told.contains("not supported: SQRT, as no page tells how many of its 39 digits are right for Micro Focus (UAR012"), "{way}: {told}");
    }
    for (way, code, stdout, told, _) in under("root-unguaranteed", &root, Some("UAR012=unguaranteed")) {
        assert_eq!((code, stdout.trim_end()), (Some(0), "     1.4142"), "{way}: {told}");
        assert!(told.contains("warning: ") && told.contains("UAR012") && told.contains("39-digits"), "{way}: {told}");
    }
    let project = work.join("project");
    fs::create_dir_all(&project).unwrap();
    fs::write(project.join("ROOT.cbl"), &root).unwrap();
    fs::write(project.join("cobaltite.toml"), &toml).unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["run", "--project", ".", "ROOT.cbl"]).current_dir(&project).stdin(Stdio::null()).output().unwrap();
    let told = String::from_utf8_lossy(&o.stderr);
    assert_eq!((o.status.code(), String::from_utf8_lossy(&o.stdout).trim_end().to_string()), (Some(0), "     1.4142".into()), "{told}");
    assert!(told.contains("UAR012") && told.contains("39-digits"), "{told}");
    for (name, level) in [("sine-default", None), ("sine-unguaranteed", Some("UAR012=unguaranteed")), ("sine-measured", Some("UAR012=measured"))] {
        for (way, code, stdout, told, _) in under(name, &sine, level) {
            assert_eq!((code, stdout.is_empty()), (Some(1), true), "{name} {way}: {told}");
            assert!(told.contains("not supported: SIN, whose result for Micro Focus is COMP-2 (pzm1742953020927, HRLHLHCLANU038), which is not implemented yet"), "{name} {way}: {told}");
        }
    }
    fs::remove_dir_all(&work).unwrap();
}
