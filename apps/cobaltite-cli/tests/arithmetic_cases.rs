//! MOVE, arithmetic, numeric formats, ROUNDED, SIZE ERROR, editing and comparison of Micro Focus: every row of
//! `design/cases/move-arithmetic.tsv`, each a program in `arithmetic_cases.txt` with the page it rests on. `run`, the
//! compiled program and Java have to show the same, end with the same status, and tell the same where the run stops.
//!
//! A case starts with `=== <id> <what it is> (<pages>)`. The line after it tells for each way:
//! - `right`: it does what the case has;
//! - `wrong`: a known defect (`defect` in the table). The case fails when it does what the case has: who corrects it
//!   writes `right`;
//! - `refused`: the translation is refused, not yet done, with nothing written.
//!
//! What the case has is `--- out`, what is shown, and `--- told`, words of the message where the program stops (with
//! `--- out` before it) or is refused (without). A case with `--- unsettled` is one which no page
//! settles: with words, it is refused with them; with `--- out` alone, it is accepted without a word, and the three ways only
//! have to agree on what they show, which is no evidence.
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
mod parallel;

const WAYS: [&str; 3] = ["run", "compiled", "java"];

struct Case {
    id: String,
    title: String,
    ways: [String; 3],
    source: String,
    out: Option<String>,
    told: Option<String>,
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
    let text = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/arithmetic_cases.txt")).unwrap().replace("\r\n", "\n");
    let mut all = Vec::new();
    for case in text.split("\n=== ").map(|c| c.strip_prefix("=== ").unwrap_or(c)) {
        let (title, rest) = case.split_once('\n').unwrap();
        let (id, title) = title.split_once(' ').unwrap();
        let (ways, rest) = rest.split_once('\n').unwrap();
        let ways: Vec<&str> = ways.strip_prefix("--- ").unwrap_or_else(|| panic!("{id}: no ways")).split(' ').collect();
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
                assert!(["out", "told", "unsettled"].contains(&name), "{id}: {name}");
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
        let (out, told, unsettled) = (take("out"), take("told"), take("unsettled"));
        assert!(told.as_ref().is_none_or(|w| !w.is_empty()), "{id}: which message is expected?");
        let unguaranteed = part.filter(|p| !["out", "told", "unsettled"].contains(p)).map(|code| (code.to_string(), take(code).unwrap()));
        let is_settled = unsettled.is_none();
        let words = told.or(unsettled.filter(|w| !w.is_empty()));
        assert!(out.is_some() || words.is_some(), "{id}: nothing is expected");
        all.push(Case { id: id.into(), title: title.into(), ways, source: whole(&source), is_settled, told: words, out, unguaranteed });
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
    let (id, source) = (&case.id, source(pages));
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
fn cobaltite(command: &str, folder: &Path, level: Option<&str>) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
    c.arg(command).args(["--format", "FREE", "--dialect", "MF", "../m.cbl"]).current_dir(folder).stdin(Stdio::null());
    if let Some(level) = level {
        c.args(["--unspecified", level]);
    }
    c
}

/// What a way did: the output of the program, or that of the translation where it was refused.
struct Done {
    output: Output,
    is_translated: bool,
}

fn in_java(folder: &Path, work: &Path, runtimes: &Runtimes, level: Option<&str>) -> Done {
    let made = cobaltite("java", folder, level).args(["-o", "."]).output().unwrap();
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
                        let output = cobaltite("run", folder, level).output().unwrap();
                        // 1 is a program which is refused before it starts, 3 one which stops.
                        Done { is_translated: output.status.code() != Some(1), output }
                    }
                    ("java", _) => in_java(folder, &work, &runtimes, level),
                    (_, Err(_)) => return None,
                    (_, Ok(options)) => {
                        let made = cobaltite("compile", folder, level).args(options).args(["-o", "program"]).output().unwrap();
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
                _ => !first.is_translated && first.output.status.code() == Some(1) && first.output.stdout.is_empty() && !fits(case, &first.output),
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
    let [program, message, remedy, command, settings] = &english[..] else { panic!("{english:?}") };
    let message = message.trim();

    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("guide-numbers-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    let folders = WAYS.map(|w| work.join(w));
    folders.iter().for_each(|f| fs::create_dir_all(f).unwrap());
    let runtimes = Runtimes::default();
    // What each way which can be used here does with this program.
    let every = |source: &str, level: Option<&str>, is_java: bool| -> Vec<Output> {
        fs::write(work.join("m.cbl"), source.replace("PROGRAM-ID. CODES.", "PROGRAM-ID. M.")).unwrap();
        let mut all = vec![cobaltite("run", &folders[0], level).output().unwrap()];
        if let Ok(options) = native::options() {
            let made = cobaltite("compile", &folders[1], level).args(options).args(["-o", "program"]).output().unwrap();
            assert!(made.status.success(), "{}", shown(&made));
            all.push(Command::new(folders[1].join("program")).current_dir(&folders[1]).stdin(Stdio::null()).output().unwrap());
        }
        if is_java {
            all.push(in_java(&folders[2], &work, &runtimes, level).output);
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
    let kinds: [(&dyn Fn(&str) -> String, bool); 5] = [
        (&|text| text.to_string(), true),
        (&|text| changed(text, item, "01 CODE-N PIC 9(4) COMP-X."), true),
        // Java refuses NOTRUNC before it translates.
        (&|text| format!("$SET NOTRUNC\n{}", changed(text, item, "01 CODE-N PIC 9(4) COMP.")), false),
        (&through_group, true),
        (&redefined, true),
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
        let mut all = vec![cobaltite("run", &folders[0], level).output().unwrap(), in_java(&folders[2], &work, &runtimes, level).output];
        if let Ok(options) = native::options() {
            let made = cobaltite("compile", &folders[1], level).args(options).args(["-o", "program"]).output().unwrap();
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
