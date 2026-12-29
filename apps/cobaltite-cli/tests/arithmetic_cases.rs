//! MOVE, arithmetic, numeric formats, ROUNDED, SIZE ERROR, editing and comparison, of Micro Focus unless said: every row of
//! `design/cases/move-arithmetic.tsv`, each a program in `arithmetic_cases.txt` with the page it rests on. `run`, the
//! compiled program and Java have to show the same, end with the same status, and tell the same where the run stops.
//!
//! A case starts with `=== <id> <what it is> (<pages>)`. The line after it tells for each way:
//! - `right`: it does what the case has;
//! - `wrong`: a known defect (`defect` in the table). The case fails when it does what the case has: who corrects it
//!   writes `right`;
//! - `refused`: the translation is refused, not yet done, with nothing written and the words of `--- not yet` (`not_yet/mod.rs`).
//!
//! After them the line can have `dialect IBM` or `dialect GC`, instead of MF. The pages of such a case are told with their book in full,
//! and those of GC can be a measurement with cobc 3.2.
//!
//! What the case has is `--- out`, what is shown, and `--- told`, words of the message where the program stops (with
//! `--- out` before it) or is refused (without). A case with `--- unsettled` is one which no page
//! settles: with words, it is refused with them; with `--- out` alone, it is accepted without a word, and the three ways only
//! have to agree on what they show, which is no evidence.
//!
//! `--- warned` has words of a warning of a program which ends well.
//!
//! A case with `--- unguaranteed <code>` stops at this point of `docs/unspecified-behaviour.md` by default. It is run a second time
//! with `--unspecified <code>=unguaranteed`: this part has what is shown then, and the warning has to name the point.
//!
//! The pages are those of Enterprise Developer 2.1 where `edition` names no other.

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex, OnceLock};

mod native;
mod not_yet;
mod parallel;

use not_yet::NotYet;

const WAYS: [&str; 3] = ["run", "compiled", "java"];

struct Case {
    id: String,
    title: String,
    ways: [String; 3],
    source: String,
    out: Option<String>,
    told: Option<String>,
    warned: Option<String>,
    dialect: String,
    is_settled: bool,
    /// The code of a point, and what is shown where it is accepted.
    unguaranteed: Option<(String, String)>,
}

/// A program is written whole, or as its data and its procedure division alone.
fn whole(source: &str) -> String {
    if source.contains("program-id") {
        return source.to_string();
    }
    let (set, rest) = if ["$set", "cbl "].iter().any(|s| source.starts_with(s)) { source.split_once('\n').unwrap() } else { ("", source) };
    let set = if set.is_empty() { String::new() } else { format!("{set}\n") };
    format!("{set}identification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n{rest}goback.\n")
}

fn cases() -> Vec<Case> {
    let text = not_yet::cases_of("arithmetic_cases.txt");
    let mut all = Vec::new();
    for case in text.split("\n=== ").map(|c| c.strip_prefix("=== ").unwrap_or(c)) {
        let (title, rest) = case.split_once('\n').unwrap();
        let (id, title) = title.split_once(' ').unwrap();
        let (ways, rest) = rest.split_once('\n').unwrap();
        let ways: Vec<&str> = ways.strip_prefix("--- ").unwrap_or_else(|| panic!("{id}: no ways")).split(' ').collect();
        let dialect = ways.iter().position(|w| *w == "dialect").map_or("MF", |at| ways[at + 1]).to_string();
        let ways = WAYS.map(|way| {
            let state = ways[ways.iter().position(|w| *w == way).unwrap_or_else(|| panic!("{id}: no {way}")) + 1];
            assert!(["right", "wrong", "refused"].contains(&state), "{id}: {way} {state}");
            state.to_string()
        });
        let (mut source, mut parts) = (String::new(), HashMap::new());
        let mut part = None;
        for line in rest.lines() {
            if let Some(code) = line.strip_prefix("--- unguaranteed ") {
                part = Some(code);
                parts.insert(code, Vec::new());
            } else if let Some(name) = line.strip_prefix("--- ") {
                assert!(["out", "told", "warned", "unsettled"].contains(&name), "{id}: {name}");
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
        let (out, told, warned, unsettled) = (take("out"), take("told"), take("warned"), take("unsettled"));
        assert!(told.as_ref().is_none_or(|w| !w.is_empty()), "{id}: which message is expected?");
        let unguaranteed = part.filter(|p| !["out", "told", "warned", "unsettled"].contains(p)).map(|code| (code.to_string(), take(code).unwrap()));
        let is_settled = unsettled.is_none();
        let words = told.or(unsettled.filter(|w| !w.is_empty()));
        assert!(out.is_some() || words.is_some(), "{id}: nothing is expected");
        all.push(Case { id: id.into(), title: title.into(), ways, source: whole(&source), is_settled, told: words, warned, dialect, out, unguaranteed });
    }
    all
}

/// The edition of a page: the Language Reference of Enterprise Developer 2.1 in English, and for the pages which only
/// Japanese folders of `reference/` have, those of the directives and of the switches of the run-time system, another.
fn edition(page: &str) -> &'static str {
    match page {
        p if p.starts_with("HRCDRH") => "ED 2.1 ja",
        p if p.starts_with("HRRTRH") => "VC 11.0 ja",
        "xm0i7mmT6SRu4sTHKImiUQ" => "VC 11.0 en",
        "GUID-FC6FFD2F" => "VC 11.0 ja",
        _ => "ED 2.1 en",
    }
}

/// The pages as `design/README.md` has them: `HRLHLHPDFA02, HRLHLHPDF40Q (ED 2.1 en), HRCDRHCDIR73 (ED 2.1 ja)`.
fn source(pages: &str) -> String {
    let (files, pages): (Vec<&str>, Vec<&str>) = pages.split(' ').partition(|p| p.contains('/'));
    let mut groups: Vec<(&str, Vec<&str>)> = Vec::new();
    for page in pages {
        match groups.iter_mut().find(|(of, _)| *of == edition(page)) {
            Some((_, of)) => of.push(page),
            None => groups.push((edition(page), vec![page])),
        }
    }
    let groups = groups.iter().map(|(of, pages)| format!("{} ({of})", pages.join(", ")));
    groups.chain(files.iter().map(|f| f.to_string())).collect::<Vec<_>>().join(", ")
}

/// The row of the case in `design/cases/move-arithmetic.tsv`.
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
    if let Some(warned) = &case.warned {
        expected += &format!("; warned: \"{warned}\"");
    }
    if let Some((code, out)) = &case.unguaranteed {
        expected += &format!("; {code}=unguaranteed: a warning, shown: {}", out.replace('\n', " / "));
    }
    let wrong: Vec<&str> = WAYS.iter().zip(&case.ways).filter(|(_, state)| *state == "wrong").map(|(way, _)| *way).collect();
    if !wrong.is_empty() {
        expected += &format!(" (wrong in: {})", wrong.join(", "));
    }
    let state = match () {
        _ if !wrong.is_empty() => "defect",
        _ if !case.is_settled => "unsettled",
        _ if case.ways[0] == "refused" || case.unguaranteed.is_some() => "refused",
        _ => "ok",
    };
    // Where none can do it yet, the test runs the refusal of `run`.
    let [run, compiled, java] = [0, 1, 2].map(|way| if case.ways[way] == "refused" && (way > 0 || state != "refused") { "no" } else { "yes" });
    let (id, source) = (&case.id, if case.dialect == "MF" { source(pages) } else { pages.to_string() });
    format!("{id}\t{title}\t{}\t{source}\t{run}\t{compiled}\t{java}\tapps/cobaltite-cli/tests/arithmetic_cases.rs::arithmetic_cases\t{state}", expected.trim_end())
}

/// Every row of the table has its program, and every program its row, with the same title, pages, result and state.
/// `COBALTITE_WRITE_CASES=1` writes the table from the programs.
#[test]
fn the_table_has_the_cases() {
    let table = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../design/cases/move-arithmetic.tsv")).unwrap().replace("\r\n", "\n");
    let rows: Vec<&str> = table.lines().skip(1).collect();
    let cases = cases();
    if std::env::var_os("COBALTITE_WRITE_CASES").is_some() {
        let all: Vec<String> = table.lines().take(1).map(String::from).chain(cases.iter().map(row)).collect();
        fs::write(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../design/cases/move-arithmetic.tsv"), all.join("\n") + "\n").unwrap();
        return;
    }
    for (at, case) in cases.iter().enumerate() {
        assert_eq!(rows.get(at).copied(), Some(row(case).as_str()));
    }
    assert_eq!(rows.len(), cases.len());
}

fn shown(o: &Output) -> String {
    format!("{:?}\n{}{}", o.status.code(), String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

/// Whether the program did what the case has.
fn fits(case: &Case, o: &Output) -> bool {
    let out = String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n");
    let is_out = out.trim_end_matches('\n') == case.out.as_deref().unwrap_or("");
    let is_told = match &case.told {
        // A crash is no refusal: it has no status of its own.
        Some(told) => o.status.code().is_some_and(|c| c != 0) && String::from_utf8_lossy(&o.stderr).contains(told.as_str()),
        None => o.status.success(),
    };
    let is_told = is_told && case.warned.as_ref().is_none_or(|w| String::from_utf8_lossy(&o.stderr).matches(w.as_str()).count() == 1);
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

/// `level`: a point which is accepted, `UAR013=unguaranteed`.
fn cobaltite(command: &str, dialect: &str, folder: &Path, level: Option<&str>) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
    c.arg(command).args(["--format", "FREE", "--dialect", dialect, "../m.cbl"]).current_dir(folder).stdin(Stdio::null());
    if let Some(level) = level {
        level.split(' ').for_each(|l| {
            c.args(["--unspecified", l]);
        });
    }
    c
}

/// What a way did: the output of the program, or that of the translation where it was refused.
struct Done {
    output: Output,
    is_translated: bool,
}

fn in_java(dialect: &str, folder: &Path, work: &Path, runtimes: &Runtimes, level: Option<&str>) -> Done {
    let made = cobaltite("java", dialect, folder, level).args(["-o", "."]).output().unwrap();
    if !made.status.success() {
        return Done { output: made, is_translated: false };
    }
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
    Done { output, is_translated: true }
}

#[test]
fn arithmetic_cases() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("arithmetic-cases-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    let mut cases = cases();
    // For work on a few of them: COBALTITE_CASES=NUM-024,NUM-199.
    if let Ok(ids) = std::env::var("COBALTITE_CASES") {
        let ids: Vec<&str> = ids.split(',').collect();
        cases.retain(|c| ids.contains(&c.id.as_str()));
        assert_eq!(cases.len(), ids.len(), "there is no case of one of these names");
    }
    let not_yet = NotYet::of(&["arithmetic_cases.txt"]);
    let options = native::options();
    if let Err(why) = options {
        eprintln!("Skipped: compiled programs: {why}.");
    }
    let runtimes = Runtimes::default();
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
                        let output = cobaltite("run", &case.dialect, folder, level).output().unwrap();
                        // 1 is a program which is refused before it starts, 3 one which stops.
                        Done { is_translated: output.status.code() != Some(1), output }
                    }
                    ("java", _) => in_java(&case.dialect, folder, &work, &runtimes, level),
                    (_, Err(_)) => return None,
                    (_, Ok(options)) => {
                        let made = cobaltite("compile", &case.dialect, folder, level).args(options).args(["-o", "program"]).output().unwrap();
                        match made.status.success() {
                            true => Done { output: Command::new(folder.join("program")).current_dir(folder).stdin(Stdio::null()).output().unwrap(), is_translated: true },
                            false => Done { output: made, is_translated: false },
                        }
                    }
                })
            };
            let Some(first) = done(None) else { continue };
            let is_as_told = match state.as_str() {
                "right" => fits(case, &first.output),
                "wrong" => !fits(case, &first.output),
                _ => {
                    let differs = not_yet.differs(&case.id, way, &first.output);
                    let is_refused = differs.is_none() && !first.is_translated && !fits(case, &first.output);
                    wrong.extend(differs);
                    is_refused
                }
            };
            if !is_as_told {
                wrong.push(format!("{way}, {state} in the case: {}", shown(&first.output)));
            }
            if let Some((code, out)) = case.unguaranteed.as_ref().filter(|_| state != "refused") {
                let o = done(Some(&format!("{code}=unguaranteed"))).unwrap().output;
                let warnings = String::from_utf8_lossy(&o.stderr).lines().filter(|l| l.contains("warning: ") && l.contains(&format!("{code} "))).count();
                let is_out = String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n").trim_end_matches('\n') == out;
                if !(o.status.success() && is_out && warnings == 1) {
                    wrong.push(format!("{way}, {code}=unguaranteed: {}", shown(&o)));
                }
            }
        }
        (!wrong.is_empty()).then(|| format!("{} {}\n{}", case.id, case.title, wrong.join("\n")))
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(wrong.is_empty(), "{} of {} cases differ:\n{}", wrong.len(), cases.len(), wrong.join("\n\n"));
    fs::remove_dir_all(&work).unwrap();
}

const GUIDE: [&str; 3] = [
    include_str!("../../../docs/using/numbers.md"),
    include_str!("../../../docs/zh/using/numbers.md"),
    include_str!("../../../docs/ja/using/numbers.md"),
];

/// The examples of the user guide on numbers which stop a program (docs/using/numbers.md, the same in the three languages): the
/// program stops with its message in run, compiled and Java, for each kind of item named there (HRLHLHPDFA02, HRLHLHPDF60C,
/// HRLHLHCLANU940); a DISPLAY item keeps all digits; UAR013=unguaranteed takes the last, as an option and in cobaltite.toml.
#[test]
fn the_guide_on_numbers_hrlhlhpdfa02() {
    let [english, chinese, japanese] =
        GUIDE.map(|page| page.replace('\r', "").split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1.to_string()).collect::<Vec<_>>());
    assert_eq!(english, chinese);
    assert_eq!(english, japanese);
    let [program, message, remedy, command, settings, index, index_message, set, literal, warning, signed, signed_message, all, all_message, edited, condition] = &english[..] else { panic!("{english:?}") };
    let message = message.trim();

    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("guide-numbers-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    let folders = WAYS.map(|w| work.join(w));
    folders.iter().for_each(|f| fs::create_dir_all(f).unwrap());
    let runtimes = Runtimes::default();
    // What each way which can be used here does with this program.
    let every = |source: &str, level: Option<&str>, is_java: bool| -> Vec<Output> {
        fs::write(work.join("m.cbl"), source.replace("PROGRAM-ID. CODES.", "PROGRAM-ID. M.")).unwrap();
        let mut all = vec![cobaltite("run", "MF", &folders[0], level).output().unwrap()];
        if let Ok(options) = native::options() {
            let made = cobaltite("compile", "MF", &folders[1], level).args(options).args(["-o", "program"]).output().unwrap();
            assert!(made.status.success(), "{}", shown(&made));
            all.push(Command::new(folders[1].join("program")).current_dir(&folders[1]).stdin(Stdio::null()).output().unwrap());
        }
        if is_java {
            all.push(in_java("MF", &folders[2], &work, &runtimes, level).output);
        }
        all
    };
    let changed = |text: &str, old: &str, new: &str| {
        assert!(text.contains(old), "{old}: {text}");
        text.replace(old, new)
    };
    #[track_caller]
    fn shows(o: &Output, expected: &str) {
        assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).trim_end() == expected, "{}", shown(o));
    }

    let item = "01 CODE-N PIC 9(4) COMP-5.";
    let store = "MOVE 65535 TO CODE-N";
    let through_group = |text: &str| changed(&changed(text, item, "01 CODE-G.\n          05 CODE-N PIC 9(4) COMP."), store, "MOVE X\"FFFF\" TO CODE-G");
    let redefined = |text: &str| changed(&changed(text, item, "01 CODE-N PIC 9(4) COMP.\n       01 CODE-G REDEFINES CODE-N PIC X(2)."), store, "MOVE X\"FFFF\" TO CODE-G");
    // The record of a file which was read: X"FFFF" in it.
    folders.iter().for_each(|f| fs::write(f.join("CODES.DAT"), [0xff, 0xff]).unwrap());
    let read = |text: &str| {
        let file = "ENVIRONMENT DIVISION.\n       INPUT-OUTPUT SECTION.\n       FILE-CONTROL.\n           SELECT F ASSIGN TO \"CODES.DAT\" ORGANIZATION SEQUENTIAL.\n       DATA DIVISION.\n       FILE SECTION.\n       FD F.\n       01 CODE-N PIC 9(4) COMP.\n";
        let text = changed(&changed(text, "DATA DIVISION.\n", file), "       01 CODE-N PIC 9(4) COMP-5.\n", "");
        changed(&text, store, "OPEN INPUT F READ F END-READ")
    };
    let kinds: [(&dyn Fn(&str) -> String, bool); 6] = [
        (&|text| text.to_string(), true),
        (&|text| changed(text, item, "01 CODE-N PIC 9(4) COMP-X."), true),
        // Java refuses NOTRUNC before it translates.
        (&|text| format!("$SET NOTRUNC\n{}", changed(text, item, "01 CODE-N PIC 9(4) COMP.")), false),
        (&through_group, true),
        (&redefined, true),
        (&read, true),
    ];
    for (kind, is_java) in kinds {
        for source in [kind(program), kind(&changed(program, "DISPLAY CODE-X", "DISPLAY \"A\"")).replace("MOVE CODE-N TO CODE-X", "DISPLAY \"S\" IF CODE-N = \"5535\" DISPLAY \"E\" END-IF")] {
            let before = if source.contains("DISPLAY \"S\"") { "S" } else { "" };
            for o in every(&source, None, is_java) {
                let (out, errors) = (String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
                assert!(o.status.code().is_some_and(|c| c != 0) && out.trim_end() == before && errors.contains(message) && errors.contains("UAR013"), "{source}{}", shown(&o));
            }
        }
        every(&kind(remedy), None, is_java).iter().for_each(|o| shows(o, "65535"));
        for o in every(&kind(program), Some("UAR013=unguaranteed"), is_java) {
            shows(&o, "5535");
            assert!(String::from_utf8_lossy(&o.stderr).contains("UAR013"), "{}", shown(&o));
        }
        let not_affected = changed(program, "MOVE CODE-N TO CODE-X", "IF CODE-N = 65535 DISPLAY \"E\" END-IF\n           ADD CODE-N 1 GIVING CODE-D\n           DISPLAY CODE-D");
        let not_affected = changed(&changed(&not_affected, "           DISPLAY CODE-X\n", ""), "01 CODE-X PIC X(5).", "01 CODE-D PIC 9(5).");
        every(&kind(&not_affected), None, is_java).iter().for_each(|o| shows(o, "E\n65536"));
    }
    every(&changed(remedy, "MOVE CODE-D TO CODE-X", "IF CODE-D = \"65535\" MOVE \"SAME\" TO CODE-X END-IF"), None, true).iter().for_each(|o| shows(o, "SAME"));

    // MOVE with an index: refused before the run, by each of the three; SET takes it, also back from an item with USAGE INDEX.
    let index_message = index_message.trim();
    for (from, to) in [("MOVE I TO N", ""), ("MOVE KEPT TO N", "KEPT"), ("MOVE 3 TO I", ""), ("MOVE 3 TO KEPT", "KEPT")] {
        let expected = if to.is_empty() { index_message.to_string() } else { changed(index_message, "I is", "KEPT is") };
        fs::write(work.join("m.cbl"), changed(index, "MOVE I TO N", &format!("DISPLAY \"S\" {from}"))).unwrap();
        for (command, folder) in ["run", "compile", "java"].into_iter().zip(&folders) {
            let mut c = cobaltite(command, "MF", folder, None);
            let o = match command {
                "compile" | "java" => c.args(["-o", "refused"]),
                _ => &mut c,
            }
            .output()
            .unwrap();
            assert!(o.status.code() == Some(1) && o.stdout.is_empty() && String::from_utf8_lossy(&o.stderr).contains(&expected), "{from}: {}", shown(&o));
        }
    }
    let names = |text: &str| changed(text, "PROGRAM-ID. PLACES.", "PROGRAM-ID. M.");
    every(&names(set), None, true).iter().for_each(|o| shows(o, "002"));
    every(&names(&changed(set, "SET N TO I", "SET KEPT TO I SET I TO 1 SET I TO KEPT SET N TO I")), None, true).iter().for_each(|o| shows(o, "002"));

    // A literal which is no integer: zero, and the warning of the guide; without quotes the number.
    let literal = changed(literal, "PROGRAM-ID. RATE.", "PROGRAM-ID. M.");
    every(&literal, None, true).iter().for_each(|o| shows(o, "00"));
    for (command, folder) in ["run", "compile", "java"].into_iter().zip(&folders) {
        let mut c = cobaltite(command, "MF", folder, None);
        let o = match command {
            "run" => c.output().unwrap(),
            "compile" => match native::options() {
                Ok(options) => c.args(options).args(["-o", "program"]).output().unwrap(),
                Err(_) => continue,
            },
            _ => c.args(["-o", "."]).output().unwrap(),
        };
        let errors = String::from_utf8_lossy(&o.stderr);
        assert!(o.status.success() && errors.matches(warning.trim()).count() == 1 && errors.contains(&format!(":7:12: {}", warning.trim())), "{command}: {}", shown(&o));
    }
    every(&changed(&literal, "\"1.5\"", "1.5"), None, true).iter().for_each(|o| {
        shows(o, "15");
        assert!(!String::from_utf8_lossy(&o.stderr).contains("represent an integer"), "{}", shown(o));
    });
    // `check` has it as an error with its id, for a number and an edited item, and nothing of digits.
    let check = |source: &str, options: &[&str]| {
        fs::write(work.join("m.cbl"), source).unwrap();
        cobaltite("check", "MF", &folders[0], None).args(options).output().unwrap()
    };
    let told = warning.trim().strip_prefix("warning: ").unwrap();
    for source in [literal.clone(), changed(&literal, "PIC 9V9.", "PIC Z9.")] {
        let o = check(&source, &[]);
        assert!(o.status.code() == Some(1) && String::from_utf8_lossy(&o.stdout).contains(&format!("problem: {told}")), "{}", shown(&o));
        let o = check(&source, &["--json"]);
        assert!(o.status.code() == Some(1) && String::from_utf8_lossy(&o.stdout).contains("\"check.moves.not-integer\""), "{}", shown(&o));
    }
    let o = check(&changed(&literal, "\"1.5\"", "\"15\""), &[]);
    assert!(o.status.success() && !String::from_utf8_lossy(&o.stdout).contains("represent an integer"), "{}", shown(&o));

    // Digits with a sign, and ALL to COMP-3: refused by each before anything runs, and by `check`; the numbers of the guide are taken.
    for (source, message, code, old, new, expected) in [
        (signed, signed_message, "UAR014", "\"-5\"", "-5", "MINUS FIVE"),
        (all, all_message, "UAR015", "ALL \"12\"", "121", "121"),
    ] {
        fs::write(work.join("m.cbl"), changed(source, "           MOVE ", "           DISPLAY \"S\"\n           MOVE ")).unwrap();
        for (command, folder) in ["run", "compile", "java", "check"].into_iter().zip(folders.iter().chain([&folders[0]])) {
            let mut c = cobaltite(command, "MF", folder, None);
            let o = if matches!(command, "compile" | "java") { c.args(["-o", "refused"]) } else { &mut c }.output().unwrap();
            let told = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
            assert!(o.status.code() == Some(1) && !told.starts_with("S\n") && told.matches(message.trim()).count() == 1 && told.contains(code), "{command}: {}", shown(&o));
        }
        let program = source.lines().find_map(|l| l.trim().strip_prefix("PROGRAM-ID. ")).unwrap();
        let named = changed(source, &format!("PROGRAM-ID. {program}"), "PROGRAM-ID. M.");
        every(&changed(&named, old, new), None, true).iter().for_each(|o| shows(o, expected));
    }
    every(&changed(edited, "PROGRAM-ID. AMOUNT.", "PROGRAM-ID. M."), None, true).iter().for_each(|o| shows(o, "000"));
    let condition = changed(condition, "PROGRAM-ID. STATES.", "PROGRAM-ID. M.");
    every(&condition, None, true).iter().for_each(|o| shows(o, "[  7]"));
    every(&changed(&condition, "VALUE 7.", "VALUE \"7\"."), None, true).iter().for_each(|o| shows(o, "[7  ]"));

    // The command and the settings as they are in the guide.
    fs::write(work.join("CODES.cbl"), program).unwrap();
    // A command within the text, the same in the three languages.
    let in_the_text = |start: &str| {
        let [english, chinese, japanese] = GUIDE.map(|page| page.split_once(start).unwrap().1.split('`').next().unwrap());
        assert!(english == chinese && english == japanese);
        format!("{}{english}", start.trim_start_matches('`'))
    };
    let run = |words: &str| Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(words.split_whitespace().skip(1)).current_dir(&work).stdin(Stdio::null()).output().unwrap();
    shows(&run(command), "5535");
    let plain = changed(command, " --unspecified UAR013=unguaranteed", "");
    assert_eq!(run(&plain).status.code(), Some(3));
    fs::write(work.join("cobaltite.toml"), settings).unwrap();
    let in_project = in_the_text("`cobaltite run --project ");
    shows(&run(&in_project), "5535");
    fs::remove_dir_all(&work).unwrap();
}

/// `check` and `run` tell the same of a literal which is moved to a number, and of a VALUE with a sign, once each: they share
/// `texts_as_numbers` of cobaltite-semantics. With each form of a literal which only one of them could read, and with the
/// directives which change the rule (HRLHLHPDFA02, HRLHLHCLANU014F004, HRLHLHPDF40R; RM: HRLHLHDRMF01U917).
#[test]
fn check_tells_what_run_does_hrlhlhpdfa02_hrlhlhpdf40r() {
    const ZERO: &str = "does not represent an integer, so zero is moved to N (HRLHLHPDFA02)";
    const SIGNED: &str = "cannot have a numeric VALUE with a sign";
    // The directive, the data, the statement; what both tell, and whether the program runs.
    let cases = [
        ("", "78 c value \"1.5\".\n01 n pic 9(4).", "move c to n", ZERO, true),
        ("", "78 c value \"1\" & \"x\".\n01 n pic 9(4).", "move c to n", ZERO, true),
        ("", "01 n pic 9(4).", "move \"1\" & \"x\" to n", ZERO, true),
        ("", "01 n pic 9(4).", "move x\"41\" to n", ZERO, true),
        ("", "01 n pic 9(4).", "move z\"12\" to n", ZERO, true),
        ("", "01 n pic zz9.", "move \" \" to n", ZERO, true),
        ("", "01 n pic 9(4) comp-3.", "move all \"AB\" to n", ZERO, true),
        ("$set trunc\"ACU\"\n", "01 n pic 9(4) comp-5.", "move \"1.5\" to n", ZERO, true),
        ("$set charset\"EBCDIC\"\n", "01 n pic 9(4).", "move x\"3132\" to n", ZERO, true),
        ("$set charset\"EBCDIC\"\n", "01 n pic 9(4).", "move x\"F1F2\" to n", "", true),
        ("", "01 n pic 9(4) comp-3.", "move all \"0\" to n", "", true),
        ("$set trunc\"ACU\"\n", "01 n pic 9 comp-5.", "move all \"1\" to n", "", true),
        ("$set rm\n", "01 n pic 9(4).", "move \"AB\" to n", "", true),
        ("$set rm\"ANSI\"\n", "01 n pic 9(4).", "move \"-5\" to n", "", true),
        ("", "78 c value \"-5\".\n01 n pic 9(4).", "move c to n", "(UAR014 ", false),
        ("", "01 n pic zz9.", "move \" 12\" to n", "(UAR014 ", false),
        ("", "01 n pic 9(4) comp-3.", "move all \"1\" to n", "(UAR015 ", false),
        ("$set trunc\"ACU\"\n", "01 n pic 9(4) comp-5.", "move all \"1\" to n", "(UAR015 ", false),
        ("", "01 n pic zz9- value -12.", "continue", SIGNED, false),
        ("", "78 c value +12.\n01 n pic zz9- value c.", "continue", SIGNED, false),
        ("", "01 n pic zz9-.\n   88 c value -12.", "continue", SIGNED, false),
    ];
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("check-and-run-{}", std::process::id()));
    let folder = work.join("here");
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&folder).unwrap();
    let both = |source: &str| {
        fs::write(work.join("m.cbl"), source).unwrap();
        ["check", "run"].map(|command| cobaltite(command, "MF", &folder, None).output().unwrap())
    };
    let told = |o: &Output| format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
    for (set, data, statement, words, runs) in cases {
        let source = whole(&format!("{set}{data}\nprocedure division.\n{statement}\ndisplay \"S\" upon sysout\n"));
        let [check, run] = both(&source);
        let of_these = |text: &str| [ZERO, SIGNED, "(UAR014 ", "(UAR015 ", "is not a number, but its"].iter().map(|w| text.matches(w).count()).sum::<usize>();
        for o in [&check, &run] {
            let count = usize::from(!words.is_empty());
            assert!(told(o).contains(words) && of_these(&told(o)) == count, "{source}{}", shown(o));
        }
        assert_eq!(check.status.code(), Some(i32::from(!words.is_empty())), "{source}{}", shown(&check));
        assert!(run.status.code() == Some(i32::from(!runs)) && String::from_utf8_lossy(&run.stdout).trim_end() == if runs { "S" } else { "" }, "{source}{}", shown(&run));
    }
    // To floating point the page moves no literal: `check` does not say that zero is moved, and `run` refuses it.
    let [check, run] = both(&whole("01 f comp-1.\nprocedure division.\nmove \"1.5\" to f\n"));
    assert!(!told(&check).contains("zero is moved") && told(&check).contains("floating point"), "{}", shown(&check));
    assert!(run.status.code() == Some(1) && !told(&run).contains("zero is moved"), "{}", shown(&run));
    // The VALUE of an item in a report, whose sign only its source has.
    let report = "identification division.\nprogram-id. M.\nenvironment division.\ninput-output section.\nfile-control.\n    select f assign to \"r.txt\" organization line sequential.\n\
        data division.\nfile section.\nfd f report is r.\nreport section.\nrd r.\n01 d type detail line plus 1.\n   02 column 1 pic zz9- value +12.\n\
        procedure division.\nopen output f initiate r generate d terminate r close f\ngoback.\n";
    for o in both(report) {
        assert!(o.status.code() == Some(1) && told(&o).matches(SIGNED).count() == 1, "{}", shown(&o));
    }
    fs::remove_dir_all(&work).unwrap();
}

/// The examples of the user guide on the bitwise operators (docs/using/bitwise.md, the same in the three languages): the program
/// is refused with its message in run, compiled and Java, and each remedy shows what the guide says (HRLHLPDF603S002).
#[test]
fn the_guide_on_bitwise_operators_hrlhlpdf603s002() {
    const PAGES: [&str; 3] = [
        include_str!("../../../docs/using/bitwise.md"),
        include_str!("../../../docs/zh/using/bitwise.md"),
        include_str!("../../../docs/ja/using/bitwise.md"),
    ];
    let [english, chinese, japanese] =
        PAGES.map(|page| page.replace('\r', "").split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1.to_string()).collect::<Vec<_>>());
    assert_eq!(english, chinese);
    assert_eq!(english, japanese);
    let [program, message, remedy, lines] = &english[..] else { panic!("{english:?}") };

    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("guide-bitwise-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    let folders = WAYS.map(|w| work.join(w));
    folders.iter().for_each(|f| fs::create_dir_all(f).unwrap());
    let runtimes = Runtimes::default();
    let every_at = |source: &str, level: Option<&str>| -> Vec<Output> {
        fs::write(work.join("m.cbl"), source.replace("PROGRAM-ID. FLAGS.", "PROGRAM-ID. M.")).unwrap();
        let mut all = vec![cobaltite("run", "MF", &folders[0], level).output().unwrap(), in_java("MF", &folders[2], &work, &runtimes, level).output];
        if let Ok(options) = native::options() {
            let made = cobaltite("compile", "MF", &folders[1], level).args(options).args(["-o", "program"]).output().unwrap();
            all.push(match made.status.success() {
                true => Command::new(folders[1].join("program")).current_dir(&folders[1]).stdin(Stdio::null()).output().unwrap(),
                false => made,
            });
        }
        all
    };
    let every = |source: &str| every_at(source, None);
    let refused = |source: &str, message: &str| {
        for o in every(source) {
            assert!(!o.status.success() && o.stdout.is_empty() && String::from_utf8_lossy(&o.stderr).contains(message), "{message}: {}", shown(&o));
        }
    };
    let shows = |source: &str, expected: &str| {
        for o in every(source) {
            assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).trim_end() == expected, "{expected}: {}", shown(&o));
        }
    };
    refused(program, message.trim());
    shows(remedy, "0002");
    let compute = "           COMPUTE FLAG-D = FLAG-B B-AND 3\n";
    assert_eq!(remedy.matches(compute).count(), 1);
    shows(&remedy.replace(compute, lines), "0008");
    refused(&remedy.replace(compute, "           COMPUTE FLAG-D = B-NOT (FLAG-B + 1) B-AND 15\n"), "(UAR017 ");

    // Each row of the table: an item, what is refused with which message, and what to write instead. FLAG-B is 6.
    let with = |item: &str, statements: &str| {
        let data = "       01 FLAG-D PIC 9(4).\n";
        assert_eq!((remedy.matches(data).count(), remedy.matches("           DISPLAY FLAG-D\n").count()), (1, 1));
        let statements: String = statements.split(" ; ").map(|s| format!("           {s}\n")).collect();
        let items = format!("       01 FLAG-R PIC 9(9).\n{}", if item.is_empty() { String::new() } else { format!("       01 FLAG-X {item}.\n") });
        remedy.replace(data, &items).replace(compute, &statements).replace("DISPLAY FLAG-D", "DISPLAY FLAG-R")
    };
    let usage = "is an operand of a bitwise operator, which takes only COMP-5 and COMP-X items and numeric literals";
    let of_item = "MOVE 6 TO FLAG-X ; COMPUTE FLAG-R = FLAG-X B-AND 3";
    let moved = "MOVE 6 TO FLAG-X ; MOVE FLAG-X TO FLAG-B ; COMPUTE FLAG-R = FLAG-B B-AND 3";
    let computed = "MOVE 6 TO FLAG-X ; COMPUTE FLAG-B = FLAG-X ; COMPUTE FLAG-R = FLAG-B B-AND 3";
    let unary = "a unary operator cannot follow another one (HRLHLPDF603S003)";
    let table: [(&str, &str, &str, &str, &str); 17] = [
        ("PIC 9(4)", of_item, usage, moved, "000000002"),
        ("PIC 9(4) COMP", of_item, usage, moved, "000000002"),
        ("PIC 9(4) COMP-3", of_item, usage, moved, "000000002"),
        ("COMP-1", of_item, "(UAR001 ", moved, "000000002"),
        ("COMP-2", of_item, "(UAR001 ", moved, "000000002"),
        ("", "COMPUTE FLAG-R = FUNCTION MOD(FLAG-B 4) B-OR 1", usage, "MOVE FUNCTION MOD(FLAG-B 4) TO FLAG-B ; COMPUTE FLAG-R = FLAG-B B-OR 1", "000000003"),
        ("PIC S9(4) COMP-5", of_item, "(UAR016 ", moved, "000000002"),
        ("", "COMPUTE FLAG-R = FLAG-B B-AND FLAG-B - 7", "(UAR016 ", "COMPUTE FLAG-R = FLAG-B B-AND FLAG-B - 1", "000000004"),
        ("", "COMPUTE FLAG-R = B-NOT 6 B-AND 15", "(UAR017 ", "COMPUTE FLAG-R = B-NOT FLAG-B B-AND 15", "000000009"),
        ("", "COMPUTE FLAG-R = B-NOT (FLAG-B * 2)", "(UAR017 ", "COMPUTE FLAG-R = B-NOT (FLAG-B B-OR FLAG-B)", "000065529"),
        ("PIC 9(9) COMP-5", "COMPUTE FLAG-R = FLAG-B B-OR 70000", "(UAR017 ", "MOVE 70000 TO FLAG-X ; COMPUTE FLAG-R = FLAG-B B-OR FLAG-X", "000070006"),
        ("PIC 9(9) COMP-5", "COMPUTE FLAG-R = FLAG-B B-OR FLAG-B + 70000", "(UAR017 ", "COMPUTE FLAG-X = FLAG-B + 70000 ; COMPUTE FLAG-R = FLAG-B B-OR FLAG-X", "000070006"),
        ("PIC 9(3)V9 COMP-5", of_item, "(UAR018 ", computed, "000000002"),
        ("PIC 9P COMP-5", "MOVE 10 TO FLAG-X ; COMPUTE FLAG-R = FLAG-X B-AND 3", "(UAR018 ", "MOVE 10 TO FLAG-X ; COMPUTE FLAG-B = FLAG-X ; COMPUTE FLAG-R = FLAG-B B-AND 3", "000000002"),
        ("", "COMPUTE FLAG-R = FLAG-B / 2 B-AND 3", "(UAR018 ", "COMPUTE FLAG-B = FLAG-B / 2 ; COMPUTE FLAG-R = FLAG-B B-AND 3", "000000003"),
        ("", "COMPUTE FLAG-R = - B-NOT FLAG-B", unary, "COMPUTE FLAG-R = - (B-NOT FLAG-B)", "000065529"),
        ("", "COMPUTE FLAG-R = B-NOT - FLAG-B", unary, "COMPUTE FLAG-R = B-NOT FLAG-B", "000065529"),
    ];
    for (item, statements, message, instead, shown) in table {
        refused(&with(item, statements), message);
        shows(&with(item, instead), shown);
    }
    refused(&with("", "COMPUTE FLAG-R = B-NOT (- FLAG-B)"), "(UAR016 ");
    refused(&with("PIC X(16) COMP-X", of_item), "an item of 16 bytes, as an operand of a bitwise operator");

    // "No level of `--unspecified` accepts them", also where the value is computed and the program has started.
    for (code, operand) in [("UAR016", "B-AND FLAG-B - 7"), ("UAR017", "B-OR FLAG-B + 70000")] {
        let started = with("", &format!("DISPLAY \"S\" ; COMPUTE FLAG-R = FLAG-B {operand}"));
        for level in ["unguaranteed", "measured"] {
            for o in every_at(&started, Some(&format!("{code}={level}"))) {
                let errors = String::from_utf8_lossy(&o.stderr);
                assert!(!o.status.success() && String::from_utf8_lossy(&o.stdout).trim_end() == "S", "{level}: {}", shown(&o));
                assert!(errors.contains(&format!("({code} ")) && errors.contains(&format!("{level} was asked")), "{level}: {}", shown(&o));
            }
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// The programs of docs/using/other-results.md, the same in the three languages, show in each way what the page has (the last one: `java_names.rs`): an intermediate
/// result with more than 30 digits (Enterprise COBOL 6.5 Programming Guide, pp. 837-840), a record which is too short for a file
/// which is not open (cobc 3.2), and what Java had otherwise (HRLHLHPDF80D, GUID-FC6FFD2F, Language Reference of 6.4, pp. 75, 338, 429).
#[test]
fn the_guide_on_other_results() {
    let pages = [
        include_str!("../../../docs/using/other-results.md"),
        include_str!("../../../docs/zh/using/other-results.md"),
        include_str!("../../../docs/ja/using/other-results.md"),
    ];
    let [english, chinese, japanese] = pages.map(|p| p.replace('\r', "").split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1.to_string()).collect::<Vec<_>>());
    assert_eq!(english, chinese);
    assert_eq!(english, japanese);
    let [digits, products, warning, short, statuses, long, long_statuses, setting, set, wide, positions, hundreds, rest, first, one, slack, free, area, part, stop, ..] = &english[..] else {
        panic!("{english:?}")
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("guide-results-{}", std::process::id()));
    let runtimes = Runtimes::default();
    // The dialect, the program and what it shows; the last text is in its messages once, and only the last program stops.
    let all: [(&str, &str, &str, &str, Option<&str>); 12] = [
        ("IBM", "RATE", digits, products, Some(warning)),
        ("GC", "TOOSHORT", short, statuses, None),
        ("GC", "SETTING", setting, set, None),
        ("MF", "SETTING", setting, set, None),
        ("IBM", "WIDE", wide, positions, None),
        ("GC", "HUNDREDS", hundreds, rest, None),
        ("MF", "FIRSTONE", first, one, None),
        ("GC", "SLACK", slack, free, None),
        ("IBM", "SLACK", slack, free, None),
        ("IBM", "HUNDREDS", hundreds, "001 002\n", None),
        ("MF", "HUNDREDS", hundreds, "001 534\n", None),
        ("IBM", "REST", area, part, Some(stop)),
    ];
    for (dialect, name, source, expected, warned) in all {
        let _ = fs::remove_dir_all(work.join("ways"));
        let folders = WAYS.map(|w| work.join("ways").join(w));
        folders.iter().for_each(|f| fs::create_dir_all(f).unwrap());
        // In free format $SET is at the start of its line.
        let source: String = source.lines().map(|l| format!("{}\n", l.trim_start())).collect();
        fs::write(work.join("ways/m.cbl"), source.replace(&format!("PROGRAM-ID. {name}."), "PROGRAM-ID. M.")).unwrap();
        let mut all = vec![cobaltite("run", dialect, &folders[0], None).output().unwrap(), in_java(dialect, &folders[2], &work, &runtimes, None).output];
        if let Ok(options) = native::options() {
            let made = cobaltite("compile", dialect, &folders[1], None).args(options).args(["-o", "program"]).output().unwrap();
            assert!(made.status.success(), "{}", shown(&made));
            all.push(Command::new(folders[1].join("program")).current_dir(&folders[1]).stdin(Stdio::null()).output().unwrap());
        }
        for o in all {
            let is_warned = warned.is_none_or(|w| String::from_utf8_lossy(&o.stderr).matches(w.trim()).count() == 1);
            assert!(o.status.success() != (name == "REST") && String::from_utf8_lossy(&o.stdout) == *expected && is_warned, "{name} {dialect}: {}", shown(&o));
        }
    }
    // The statuses of the short record in the other dialects: refused, or accepted (Language Reference of Enterprise COBOL 6.4, p. 471).
    let source: String = short.lines().map(|l| format!("{}\n", l.trim_start())).collect();
    fs::write(work.join("ways/m.cbl"), source.replace("PROGRAM-ID. TOOSHORT.", "PROGRAM-ID. M.")).unwrap();
    // Its number of occurrences is below the first one of OCCURS, which is a point of its own (HRLHLHPDF40F; p. 205 there).
    let (state, count) = ("UFI056 unspecified.files.state-or-length", "URR060 unspecified.run.occurs-count-below-first");
    for (dialect, level, told, expected) in [
        ("IBM", None, count, None),
        ("IBM", Some("UFI056=unguaranteed"), count, None),
        ("IBM", Some("URR060=unguaranteed"), state, None),
        ("IBM", Some("URR060=unguaranteed UFI056=unguaranteed"), state, Some(statuses.as_str())),
        ("MF", None, count, None),
        ("MF", Some("URR060=unguaranteed"), count, Some("48\n00\n")),
    ] {
        let java = in_java(dialect, &work.join("ways/java"), &work, &runtimes, level);
        for o in [cobaltite("run", dialect, &work.join("ways/run"), level).output().unwrap(), java.output] {
            let is_told = String::from_utf8_lossy(&o.stderr).contains(told);
            assert!(is_told && o.status.success() == expected.is_some() && String::from_utf8_lossy(&o.stdout) == expected.unwrap_or_default(), "{dialect} {level:?}: {}", shown(&o));
        }
    }
    // A record which is too long: refused, or accepted with the status of the file (HRLHLHPDFC0E, HRLHLHPDFB05; p. 471 there).
    let source: String = long.lines().map(|l| format!("{}\n", l.trim_start())).collect();
    fs::write(work.join("ways/m.cbl"), source.replace("PROGRAM-ID. TOOLONG.", "PROGRAM-ID. M.")).unwrap();
    for (dialect, level) in ["MF", "IBM"].into_iter().flat_map(|d| [(d, None), (d, Some("UFI056=unguaranteed"))]) {
        let java = in_java(dialect, &work.join("ways/java"), &work, &runtimes, level);
        for o in [cobaltite("run", dialect, &work.join("ways/run"), level).output().unwrap(), java.output] {
            let is_told = String::from_utf8_lossy(&o.stderr).contains("UFI056 unspecified.files.state-or-length");
            let expected = if level.is_some() { long_statuses.as_str() } else { "" };
            assert!(is_told && o.status.success() == level.is_some() && String::from_utf8_lossy(&o.stdout) == expected, "{dialect} {level:?}: {}", shown(&o));
        }
    }
    // $SET ARITHMETIC"VSC2" keeps the remainder of the mainframe.
    let source: String = hundreds.lines().map(|l| format!("{}\n", l.trim_start())).collect();
    fs::write(work.join("ways/m.cbl"), format!("$SET ARITHMETIC\"VSC2\"\n{}", source.replace("PROGRAM-ID. HUNDREDS.", "PROGRAM-ID. M."))).unwrap();
    for o in [cobaltite("run", "MF", &work.join("ways/run"), None).output().unwrap(), in_java("MF", &work.join("ways/java"), &work, &runtimes, None).output] {
        assert!(o.status.success() && String::from_utf8_lossy(&o.stdout) == "001 002\n", "{}", shown(&o));
    }
    // The remedy for the first program: 31 digits, which Java refuses.
    let source: String = digits.lines().map(|l| format!("{}\n", l.trim_start())).collect();
    fs::write(work.join("ways/m.cbl"), format!("CBL ARITH(EXTEND)\n{}", source.replace("PROGRAM-ID. RATE.", "PROGRAM-ID. M."))).unwrap();
    let run = cobaltite("run", "IBM", &work.join("ways/run"), None).output().unwrap();
    let last = products.lines().last().unwrap();
    assert!(run.status.success() && String::from_utf8_lossy(&run.stdout) == format!("{last}\n{last}\n"), "{}", shown(&run));
    let java = in_java("IBM", &work.join("ways/java"), &work, &runtimes, None);
    assert!(!java.is_translated && String::from_utf8_lossy(&java.output.stderr).contains("limited-31"), "{}", shown(&java.output));
    fs::remove_dir_all(&work).unwrap();
}
