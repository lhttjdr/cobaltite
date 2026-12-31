//! MOVE, arithmetic, numeric formats, ROUNDED, SIZE ERROR, editing and comparison, of Micro Focus unless said: every row of
//! `design/cases/move-arithmetic.tsv`, each a program in `arithmetic_cases.txt` with the page it rests on. `run`, the
//! compiled program and Java have to show the same, end with the same status, and tell the same where the run stops.
//!
//! A case starts with `=== <id> <what it is> (<pages>)`. The line after it tells for each way:
//! - `right`: it does what the case has;
//! - `wrong`: a known defect (`defect` in the table). The case fails when it does what the case has, `--- unguaranteed` too: who
//!   corrects it writes `right`;
//! - `refused`: the translation is refused, not yet done, with nothing written and the words of `--- not yet` (`not_yet/mod.rs`).
//!
//! After them the line can have `dialect IBM` or `dialect GC`, instead of MF. The pages of such a case are told with their book in full,
//! and those of GC can be a measurement, `cobc 3.2, measured`, with more after a colon or a word. `dialect RM+rm_ascii_signs.toml`
//! is the dialect with a rule file of this folder.
//!
//! What the case has is `--- out`, what is shown, and `--- told`, words of the message where the program stops (with
//! `--- out` before it) or is refused (without). A case with `--- unsettled` is one which no page
//! settles: with words, it is refused with them; with `--- out` alone, it is accepted without a word, and the three ways only
//! have to agree on what they show, which is no evidence.
//!
//! `--- warned` has words of a warning of a program which ends well.
//!
//! A case with `--- unguaranteed <code>` stops at this point of `docs/unspecified-behaviour.md` by default. It is run a second time
//! with `--unspecified <code>=unguaranteed`: this part has what is shown then, and the warning has to name the point. With
//! `--- unguaranteed <code> refused` it has words of the message with which the program is refused there, for another reason.
//!
//! The pages are those of Enterprise Developer 2.1 where `edition` names no other.
//!
//! `floating_moves.txt` has the programs of `design/cases/mf-move-floating.tsv`, in the same form.

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex, OnceLock};

mod native;
mod not_yet;
mod only;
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
    warned: Option<String>,
    dialect: String,
    is_settled: bool,
    /// The code of a point, and what is shown where it is accepted; after `<code> refused` the words of the refusal there.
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

fn cases(file: &str) -> Vec<Case> {
    let text = not_yet::cases_of(file);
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
        // The pages of 12.0 are named by three letters and a number.
        p if p.as_bytes().get(3).is_some_and(u8::is_ascii_digit) => "VC 12.0 en",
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
        expected += &match code.strip_suffix(" refused") {
            Some(code) => format!("; {code}=unguaranteed: refused with \"{out}\", nothing shown"),
            None => format!("; {code}=unguaranteed: a warning, shown: {}", out.replace('\n', " / ")),
        };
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
    let source = match pages.strip_prefix("cobc 3.2, measured") {
        Some(more) => format!("measured: apps/cobaltite-cli/tests/arithmetic_cases.txt (cobc 3.2{more})"),
        None if case.dialect == "MF" => source(pages),
        None => pages.to_string(),
    };
    let id = &case.id;
    format!("{id}\t{title}\t{}\t{source}\t{run}\t{compiled}\t{java}\tapps/cobaltite-cli/tests/arithmetic_cases.rs::arithmetic_cases\t{state}", expected.trim_end())
}

/// Every row of the table has its program, and every program its row, with the same title, pages, result and state.
/// `COBALTITE_WRITE_CASES=1` writes the table from the programs.
#[test]
fn the_table_has_the_cases() {
    let made: Vec<(String, String)> = cases("arithmetic_cases.txt").iter().map(|c| (c.id.clone(), row(c))).collect();
    selection::table_is_of_test("move-arithmetic.tsv", &made, Some("arithmetic_cases.rs"));
}

fn shown(o: &Output) -> String {
    format!("{:?}\n{}{}", o.status.code(), String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

/// Whether the program did what the case has.
fn fits(case: &Case, o: &Output) -> bool {
    let out = String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n");
    let is_out = out.trim_end_matches('\n') == case.out.as_deref().unwrap_or("");
    // Without the folder of the program, whose name has a number which the words of a case can be a part of, as "048".
    let errors: String = String::from_utf8_lossy(&o.stderr).lines().map(|l| format!("{}\n", l.find("m.cbl:").map_or(l, |at| &l[at..]))).collect();
    let is_told = match &case.told {
        // A crash is no refusal: it has no status of its own.
        Some(told) => o.status.code().is_some_and(|c| c != 0) && errors.contains(told.as_str()),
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
    // With a rule file: Java has only the signs of SIGN"ASCII" in digits.
    let (dialect, rules) = dialect.split_once('+').map_or((dialect, None), |(dialect, rules)| (dialect, Some(rules)));
    c.arg(command).args(["--format", "FREE", "--dialect", dialect, "../m.cbl"]).current_dir(folder).stdin(Stdio::null());
    if let Some(rules) = rules {
        if rules.ends_with(".toml") {
            c.arg("--rules").arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join(rules));
        } else {
            c.arg("--rules").arg(format!("{dialect},{dialect}+{rules}"));
        }
    }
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
    /// What the translation told before the program ran.
    told: Vec<u8>,
}

fn in_java(dialect: &str, folder: &Path, work: &Path, runtimes: &Runtimes, level: Option<&str>) -> Done {
    in_java_with(dialect, folder, work, runtimes, level, &[])
}

/// With these variables of the environment for the program.
fn in_java_with(dialect: &str, folder: &Path, work: &Path, runtimes: &Runtimes, level: Option<&str>, variables: &[(&str, &Path)]) -> Done {
    let made = cobaltite("java", dialect, folder, level).args(["-o", "."]).output().unwrap();
    if !made.status.success() {
        return Done { output: made, is_translated: false, told: Vec::new() };
    }
    let told = made.stderr;
    let is_runtime = |name: &String| ["Cobol", "Functions.java", "HexFloat.java", "Unspecified.java"].iter().any(|r| name.starts_with(r));
    let mut files: Vec<String> = fs::read_dir(folder).unwrap().flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|n| n.ends_with(".java")).collect();
    files.sort();
    let (runtime, own): (Vec<String>, Vec<String>) = files.into_iter().partition(is_runtime);
    let classes = runtimes.classes(work, folder, &runtime);
    let made = javac(folder, Some(&classes), &own);
    let output = if made.status.success() {
        let path = std::env::join_paths([folder, &classes]).unwrap();
        Command::new("java").args(["-XX:TieredStopAtLevel=1", "-XX:+UseSerialGC", "-XX:-UsePerfData", "-cp"]).arg(path).arg("M").current_dir(folder).envs(variables.iter().copied()).stdin(Stdio::null()).output().unwrap()
    } else {
        made
    };
    Done { output, is_translated: true, told }
}

#[test]
fn arithmetic_cases() {
    each_in_every_way("arithmetic_cases.txt");
}

/// MOVE from COMP-1 and COMP-2 to fixed-point items cuts the exact binary value (HRLHLHPDFA02, HRLHLHCLANU036; "COBOL does not
/// round numbers by default", prwrit of Server Express 4.0 SP2), and a MOVE to them stores the nearest number (HRLHLHCLANU941).
/// Each row of `design/cases/mf-move-floating.tsv` which names this test has its program.
#[test]
fn floating_moves() {
    let table = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../design/cases/mf-move-floating.tsv")).unwrap();
    let programs: Vec<String> = cases("floating_moves.txt").into_iter().map(|c| c.id).collect();
    let rows: Vec<Vec<&str>> = table.lines().map(|l| l.split('\t').collect::<Vec<_>>()).filter(|r| r[7].contains("arithmetic_cases.rs::floating_moves")).collect();
    // A row without a program of its own says whose program has it.
    let (own, others): (Vec<_>, Vec<_>) = rows.into_iter().partition(|r| programs.iter().any(|p| p == r[0]));
    assert_eq!(own.iter().map(|r| r[0]).collect::<Vec<_>>(), programs);
    for row in others {
        assert!(programs.iter().any(|p| row[1].contains(&format!("(in the program of {p})"))), "{}: no program", row[0]);
    }
    each_in_every_way("floating_moves.txt");
}

/// The example of "Avoiding Data Inaccuracies" (prwrit of Object COBOL 4.1, Server Express 2.0 and 4.0 SP2): 2.3 in a COMP-2 item
/// is 2.29 by COMPUTE without ROUNDED, "as COBOL does not round numbers by default", and 2.30 with it; MOVE cuts as the first.
/// The arithmetic is the point UAR001. IBM rounds the MOVE (Enterprise COBOL 6.4 Programming Guide, pp. 51 to 52: it stores 8.7),
/// and GnuCOBOL cuts it (measured with cobc 3.2.0). In run, compiled and Java.
#[test]
fn data_inaccuracies_prwrit() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("data-inaccuracies-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    let compute = "01 a comp-1.\n01 b comp-2.\n01 n pic 9v99.\nprocedure division.\nmove 2.3 to a b\n\
        compute n = b display n\ncompute n rounded = b display n\nmove b to n display n\n\
        compute n = a display n\ncompute n rounded = a display n\nmove a to n display n\n";
    let moved = "01 a comp-1.\n01 b comp-2.\n01 n pic 9v9.\nprocedure division.\nmove 8.7 to a b\n\
        move a to n\nif n = 8.7 display \"rounded\" else display \"cut\" end-if\n\
        move b to n\nif n = 8.7 display \"rounded\" else display \"cut\" end-if\n";
    // Also in parentheses, with a sign, several receivers, floating-point ones, and with ON SIZE ERROR.
    let forms = "01 a comp-1.\n01 b comp-2.\n01 c comp-2 value 1.5E+60.\n01 n pic s9v99 sign leading separate.\n01 m pic 9v9.\n01 e pic zz9.99.\nprocedure division.\nmove 2.3 to b\n\
        compute n m rounded e = (b)\ndisplay n \" \" m \" \" e\ncompute n rounded = - b display n\n\
        compute a = b display a\nmove 1.1 to a\ncompute b = a display b\n\
        move 12.5 to b\ncompute n = b on size error display \"size\" end-compute\n\
        compute a = c on size error display \"large\" end-compute\ndisplay a\n";
    let refused = "01 b comp-2.\n01 n pic 9v99.\nprocedure division.\ndisplay \"S\"\nmove 2.3 to b\ncompute n = b + 0 display n\n";

    let mf = ["--dialect", "MF"];
    let cases = [
        (compute, &mf[..], "229\n230\n229\n229\n230\n229"),
        // The nearest float to 2.3 is 2.29999995231628...; the one of 1.1 is 1.10000002384185791015625, exact as a double.
        (forms, &mf[..], "+229 23   2.29\n-230\n .23000000E 01\n .110000002384185791E 01\nsize\nlarge\n .11000000E 01"),
        (moved, &mf[..], "cut\ncut"),
        (moved, &["--dialect", "IBM"], "rounded\nrounded"),
        (moved, &["--dialect", "GC"], "cut\ncut"),
    ];
    for (at, (source, options, expected)) in cases.into_iter().enumerate() {
        let folder = work.join(at.to_string());
        fs::create_dir_all(&folder).unwrap();
        // Fixed form, as IBM has no other.
        let fixed: String = whole(source).lines().map(|l| format!("       {}{l}\n", if l.starts_with("01 ") || l.contains("division") || l.starts_with("program-id") || l.contains("section") { "" } else { "    " })).collect();
        fs::write(folder.join("m.cbl"), fixed).unwrap();
        let cobaltite = |command: &str, more: &[&str]| {
            let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg(command).args(options).arg("m.cbl").args(more).current_dir(&folder).stdin(Stdio::null()).output().unwrap();
            assert!(o.status.success(), "{command} {options:?}: {}", shown(&o));
            // Nothing is assumed: no point and no warning.
            assert!(!String::from_utf8_lossy(&o.stderr).contains("UAR"), "{command} {options:?}: {}", shown(&o));
            o
        };
        let mut all = vec![cobaltite("run", &[])];
        if let Ok(native) = native::options() {
            let native: Vec<&str> = native.iter().map(String::as_str).chain(["-o", "program"]).collect();
            cobaltite("compile", &native);
            all.push(Command::new(folder.join("program")).current_dir(&folder).stdin(Stdio::null()).output().unwrap());
        }
        cobaltite("java", &["-o", "."]);
        let files: Vec<String> = fs::read_dir(&folder).unwrap().flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|n| n.ends_with(".java")).collect();
        let made = javac(&folder, None, &files);
        assert!(made.status.success(), "{}", shown(&made));
        all.push(Command::new("java").args(["-XX:-UsePerfData", "-cp", ".", "M"]).current_dir(&folder).stdin(Stdio::null()).output().unwrap());
        for o in all {
            assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n").trim_end() == expected, "{options:?}: {}", shown(&o));
        }
    }
    // With another operand it is the point UAR001, refused before anything runs.
    fs::write(work.join("m.cbl"), whole(refused)).unwrap();
    let native = native::options().map(|native| native.iter().map(String::as_str).chain(["-o", "program"]).collect::<Vec<_>>());
    for (command, more) in [("run", Some(vec![])), ("compile", native.ok()), ("java", Some(vec!["-o", "."]))] {
        let Some(more) = more else { continue };
        let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args([command, "--dialect", "MF", "--format", "free", "m.cbl"]).args(more).current_dir(&work).stdin(Stdio::null()).output().unwrap();
        assert!(o.status.code() == Some(1) && o.stdout.is_empty() && String::from_utf8_lossy(&o.stderr).contains("(UAR001 "), "{command}: {}", shown(&o));
    }
    fs::remove_dir_all(&work).unwrap();
}

fn each_in_every_way(file: &str) {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("{}-{}", file.trim_end_matches(".txt"), std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    // For work on a few of them: COBALTITE_CASES=NUM-024,NUM-199.
    let cases = selection::selected(cases(file), |c| &c.id);
    let not_yet = NotYet::of(&[file]);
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
                        Done { is_translated: output.status.code() != Some(1), output, told: Vec::new() }
                    }
                    ("java", _) => in_java(&case.dialect, folder, &work, &runtimes, level),
                    (_, Err(_)) => return None,
                    (_, Ok(options)) => {
                        let made = cobaltite("compile", &case.dialect, folder, level).args(options).args(["-o", "program"]).output().unwrap();
                        match made.status.success() {
                            true => Done { output: Command::new(folder.join("program")).current_dir(folder).stdin(Stdio::null()).output().unwrap(), is_translated: true, told: made.stderr },
                            false => Done { output: made, is_translated: false, told: Vec::new() },
                        }
                    }
                })
            };
            let Some(first) = done(None) else { continue };
            let accepted = case.unguaranteed.as_ref().filter(|_| state != "refused").map(|(code, out)| {
                // `<code> refused`: it stays refused where the point is accepted, with these words.
                if let Some(code) = code.strip_suffix(" refused") {
                    let o = done(Some(&format!("{code}=unguaranteed"))).unwrap().output;
                    let is_refused = o.status.code() == Some(1) && o.stdout.is_empty() && String::from_utf8_lossy(&o.stderr).contains(out.as_str());
                    return (code, is_refused, o);
                }
                let Done { output: o, told, .. } = done(Some(&format!("{code}=unguaranteed"))).unwrap();
                let count = |text: &[u8]| String::from_utf8_lossy(text).lines().filter(|l| l.contains("warning: ") && l.contains(&format!("{code} "))).count();
                // A point which is decided before the run is told by the translation, another one by the program.
                let warnings = count(&told) + count(&o.stderr);
                let is_out = String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n").trim_end_matches('\n') == out;
                (code.as_str(), o.status.success() && is_out && warnings == 1, o)
            });
            let is_as_told = match state.as_str() {
                "right" => fits(case, &first.output),
                "wrong" => !fits(case, &first.output) || accepted.as_ref().is_some_and(|(_, is_right, _)| !is_right),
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
            if let Some((code, _, o)) = accepted.filter(|(_, is_right, _)| state == "right" && !is_right) {
                wrong.push(format!("{way}, {code}=unguaranteed: {}", shown(&o)));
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

/// A numeric-edited quotient with P where the point is accepted (NUM-539 and NUM-540 have it refused): the remainder of what the item has.
/// Java does not translate such an item yet.
#[test]
fn edited_quotients_with_p_accepted_uar025_uar026() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("edited-quotients-{}", std::process::id()));
    let folders = WAYS.map(|w| work.join(w));
    folders.iter().for_each(|f| fs::create_dir_all(f).unwrap());
    let source = whole("01 E PIC ZZ9PP.\n01 R PIC 9(3).\nprocedure division.\ndivide 1234 by 7 giving e remainder r display r\n");
    for (dialect, set, level) in [("MF", "$set remainder\"2\"\n", "UAR025=unguaranteed"), ("IBM", "", "UAR026=unguaranteed")] {
        fs::write(work.join("m.cbl"), format!("{set}{source}")).unwrap();
        let mut all = vec![cobaltite("run", dialect, &folders[0], Some(level)).output().unwrap()];
        if let Ok(options) = native::options() {
            let made = cobaltite("compile", dialect, &folders[1], Some(level)).args(options).args(["-o", "program"]).output().unwrap();
            assert!(made.status.success(), "{dialect}: {}", shown(&made));
            all.push(Command::new(folders[1].join("program")).current_dir(&folders[1]).stdin(Stdio::null()).output().unwrap());
        }
        for o in all {
            assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).trim_end() == "534", "{dialect}: {}", shown(&o));
        }
        let java = cobaltite("java", dialect, &folders[2], Some(level)).args(["-o", "."]).output().unwrap();
        assert!(!java.status.success() && shown(&java).contains("not supported in Java: REMAINDER with the quotient E"), "{dialect}: {}", shown(&java));
    }
    fs::remove_dir_all(&work).unwrap();
}

/// BINARY-CHAR, BINARY-SHORT, BINARY-LONG and BINARY-DOUBLE, with and without a sign, can only be moved to a numeric or
/// numeric-edited item (HRLHLHPDFA02): to characters, to an alphanumeric-edited item and to a group they are refused before
/// anything is shown. `PIC S9(9) COMP-5` has no such rule. The lowering refuses, which the compiled program and Java share
/// (NUM-374).
#[test]
fn binary_types_are_only_moved_to_numbers_hrlhlhpdfa02() {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("binary-types-{}", std::process::id()));
    fs::create_dir_all(folder.join("run")).unwrap();
    let ran = |usage: &str, to: &str| {
        let source = format!("01 a {usage} value 12.\n01 x {to}.\n01 g.\n   02 filler pic x(10).\nprocedure division.\ndisplay \"S\"\nmove a to {}\ndisplay \"T\"\n", if to.is_empty() { "g" } else { "x" });
        fs::write(folder.join("m.cbl"), whole(&source.replace("01 x .\n", ""))).unwrap();
        cobaltite("run", "MF", &folder.join("run"), None).output().unwrap()
    };
    for usage in ["binary-char", "binary-short", "binary-long", "binary-double"] {
        for sign in ["", " signed", " unsigned"] {
            let usage = format!("{usage}{sign}");
            for to in ["pic x(10)", "pic xxbxx", ""] {
                let o = ran(&usage, to);
                let errors = String::from_utf8_lossy(&o.stderr);
                assert!(o.status.code() == Some(1) && o.stdout.is_empty() && errors.contains("can only be moved to a numeric or numeric-edited item (HRLHLHPDFA02)"), "{usage} {to}: {}", shown(&o));
            }
            for to in ["pic 9(4)", "pic zzz9", "comp-3 pic 9(4)", "binary-double"] {
                let o = ran(&usage, to);
                assert!(o.status.success() && o.stdout == b"S\nT\n", "{usage} {to}: {}", shown(&o));
            }
        }
    }
    let o = ran("pic s9(9) comp-5", "pic x(10)");
    assert!(o.status.success(), "{}", shown(&o));
    fs::remove_dir_all(&folder).unwrap();
}

/// PIC X(8) COMP-X and COMP-5 have 18 digits up to 3.0, whose page has 8 numbers of digits for 8 sizes; from 4.0 on it has 18
/// and 19 (HRLHLHPDF40Q), and what characters get is the point UAR021. A MOVE to a number needs no digits.
#[test]
fn eight_bytes_by_version_hrlhlhpdf40q() {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("eight-bytes-{}", std::process::id()));
    fs::create_dir_all(&folder).unwrap();
    for usage in ["comp-x", "comp-5"] {
        let source = |statement: &str| whole(&format!("01 a pic x(8) {usage} value 1.\n01 n pic 9(4).\n01 x pic x(20).\nprocedure division.\n{statement}\n"));
        let run = |dialect: &str, statement: &str| {
            fs::write(folder.join("m.cbl"), source(statement)).unwrap();
            let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
            c.args(["run", "--format", "FREE", "--dialect", dialect, "--rules", "MF", "m.cbl"]).current_dir(&folder).stdin(Stdio::null()).output().unwrap()
        };
        let to_characters = "move a to x display \"[\" x \"]\"";
        for dialect in ["MF:VC-2.3", "MF:VC-3.0"] {
            let o = run(dialect, to_characters);
            assert!(o.status.success() && o.stdout == b"[000000000000000001  ]\n", "{usage} {dialect}: {}", shown(&o));
        }
        for dialect in ["MF:VC-4.0", "MF:VC-11.0", "MF"] {
            let o = run(dialect, to_characters);
            assert!(o.status.code() == Some(1) && o.stdout.is_empty() && String::from_utf8_lossy(&o.stderr).contains("(UAR021 "), "{usage} {dialect}: {}", shown(&o));
            let o = run(dialect, "move a to n display n");
            assert!(o.status.success() && o.stdout == b"0001\n", "{usage} {dialect}: {}", shown(&o));
        }
    }
    fs::remove_dir_all(&folder).unwrap();
}

const GUIDE: [&str; 3] = [
    include_str!("../../../docs/using/numbers.md"),
    include_str!("../../../docs/zh/using/numbers.md"),
    include_str!("../../../docs/ja/using/numbers.md"),
];

/// The examples of the user guide on numbers which stop a program (docs/using/numbers.md, the same in the three languages; its section on
/// DISPLAY: display_numbers.rs): the
/// program stops with its message in run, compiled and Java, for each kind of item named there (HRLHLHPDFA02, HRLHLHPDF60C,
/// HRLHLHCLANU940); a DISPLAY item keeps all digits; UAR013=unguaranteed takes the last, as an option and in cobaltite.toml.
#[test]
fn the_guide_on_numbers_hrlhlhpdfa02() {
    let [english, chinese, japanese] =
        GUIDE.map(|page| page.replace('\r', "").split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1.to_string()).collect::<Vec<_>>());
    assert_eq!(english, chinese);
    assert_eq!(english, japanese);
    let [program, message, remedy, command, settings, index, index_message, set, literal, warning, signed, signed_message, all, all_message, edited, condition, signs, no_sign, unsigned, digits, half, half_message, whole_number, half_of_gc, compared, with_p, blank, blank_message, blank_remedy, corresponding, corresponding_shown, corresponding_stops, ..] = &english[..] else { panic!("{english:?}") };
    let message = message.trim();

    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("guide-numbers-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    let folders = WAYS.map(|w| work.join(w));
    folders.iter().for_each(|f| fs::create_dir_all(f).unwrap());
    let runtimes = Runtimes::default();
    // What each way which can be used here does with this program.
    let every_of = |dialect: &str, source: &str, level: Option<&str>, is_java: bool| -> Vec<Output> {
        fs::write(work.join("m.cbl"), source.replace("PROGRAM-ID. CODES.", "PROGRAM-ID. M.").replace("PROGRAM-ID. HALVES.", "PROGRAM-ID. M.")).unwrap();
        let mut all = vec![cobaltite("run", dialect, &folders[0], level).output().unwrap()];
        if let Ok(options) = native::options() {
            let made = cobaltite("compile", dialect, &folders[1], level).args(options).args(["-o", "program"]).output().unwrap();
            assert!(made.status.success(), "{}", shown(&made));
            all.push(Command::new(folders[1].join("program")).current_dir(&folders[1]).stdin(Stdio::null()).output().unwrap());
        }
        if is_java {
            all.push(in_java(dialect, &folders[2], &work, &runtimes, level).output);
        }
        all
    };
    let every = |source: &str, level: Option<&str>, is_java: bool| every_of("MF", source, level, is_java);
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

    // CORRESPONDING with BINARY-LONG (HRLHLHPDF60U), and with another name as before.
    let corresponding = changed(corresponding, "PROGRAM-ID. TOTALS.", "PROGRAM-ID. M.");
    every(&corresponding, None, true).iter().for_each(|o| shows(o, corresponding_shown.trim_end()));
    let renamed = corresponding.replacen("05 AMOUNT BINARY-LONG", "05 AMOUNT-1 BINARY-LONG", 1);
    every(&renamed, None, true).iter().for_each(|o| shows(o, "0005 0006"));
    // A sum which does not fit, and the two ways out.
    let small = corresponding.replace("AMOUNT BINARY-LONG VALUE 1.", "AMOUNT BINARY-CHAR VALUE 100.").replace("AMOUNT BINARY-LONG VALUE 5.", "AMOUNT BINARY-CHAR VALUE 100.");
    for o in every(&small, None, true) {
        assert!(!o.status.success() && o.stdout.is_empty() && String::from_utf8_lossy(&o.stderr).contains(corresponding_stops.trim()), "{}", shown(&o));
    }
    let handled = changed(&small, "TO ALL-OF-THEM\n", "TO ALL-OF-THEM\n               ON SIZE ERROR DISPLAY \"SIZE\" END-ADD\n");
    // Java does not translate ON SIZE ERROR of a binary item (NUM-727): run and compiled programs run it.
    every(&handled, None, false).iter().for_each(|o| shows(o, "SIZE\n0100 0006"));
    let java = in_java("MF", &folders[2], &work, &runtimes, None);
    assert!(!java.is_translated && String::from_utf8_lossy(&java.output.stderr).contains("not supported in Java: ADD CORRESPONDING NEW-ONES TO ALL-OF-THEM ON SIZE ERROR"), "java: {}", shown(&java.output));
    every(&small.replace("BINARY-CHAR", "BINARY-SHORT"), None, true).iter().for_each(|o| shows(o, "0200 0006"));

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

    // Zero with the sign of a negative number (HRLHLHDPF60RS005), and numbers which go to characters by way of DISPLAY.
    for (source, level, expected) in [(signs, Some("UAR022=unguaranteed"), "  -0\n   0"), (unsigned, None, "  -0\n   0"), (digits, None, "-2147483647         \n00000000000000000012")] {
        let source = source.replace("PROGRAM-ID. AMOUNTS.", "PROGRAM-ID. M.").replace("PROGRAM-ID. DIGITS.", "PROGRAM-ID. M.");
        for o in every(&source, level, true) {
            assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).replace('\r', "").trim_end() == expected, "{}", shown(&o));
        }
        if level.is_some() {
            for o in every(&source, None, true) {
                let errors = String::from_utf8_lossy(&o.stderr);
                assert!(!o.status.success() && String::from_utf8_lossy(&o.stdout).trim_end() == "  -0" && errors.contains(no_sign.trim()) && errors.contains("UAR022"), "{}", shown(&o));
            }
        }
    }

    // BLANK WHEN ZERO of a number with S or a USAGE (HRLHLHPDF404, HRLHLHPDF40Q): refused by each before anything runs, and by `check`;
    // an item with an edited picture shows the number.
    fs::write(work.join("m.cbl"), changed(blank, "           MOVE ", "           DISPLAY \"S\"\n           MOVE ")).unwrap();
    for (command, folder) in ["run", "compile", "java", "check"].into_iter().zip(folders.iter().chain([&folders[0]])) {
        let mut c = cobaltite(command, "MF", folder, None);
        let o = if matches!(command, "compile" | "java") { c.args(["-o", "refused"]) } else { &mut c }.output().unwrap();
        let told = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
        assert!(o.status.code() == Some(1) && !told.starts_with("S\n") && told.matches(blank_message.trim()).count() == 1, "{command}: {}", shown(&o));
    }
    every(&changed(blank_remedy, "PROGRAM-ID. BLANKS.", "PROGRAM-ID. M."), None, true).iter().for_each(|o| shows(o, "[  -12]\n[     ]"));

    // A command within the text, the same in the three languages.
    let in_the_text = |start: &str| {
        let [english, chinese, japanese] = GUIDE.map(|page| page.split_once(start).unwrap().1.split('`').next().unwrap());
        assert!(english == chinese && english == japanese);
        format!("{}{english}", start.trim_start_matches('`'))
    };

    // An unused half byte which is not zero: the point of IBM (Enterprise COBOL 6.5 Programming Guide, PDF pp. 451 and 464) and of Micro
    // Focus (HRLHLHCLANU942, HRCDRHCDIR21), and GnuCOBOL (cobc 3.2, measured).
    let stops = |dialect: &str, source: &str, message: &str, before: &str| {
        for o in every_of(dialect, source, None, true) {
            let errors = String::from_utf8_lossy(&o.stderr);
            let shown_before = String::from_utf8_lossy(&o.stdout);
            assert!(o.status.code().is_some_and(|c| c != 0) && shown_before.trim_end() == before && errors.contains(message.trim()), "{dialect}: {}", shown(&o));
        }
    };
    let comp_6 = format!("$SET COMP-6\"2\"\n{}", changed(&changed(half, "PIC 9(4) COMP-3", "PIC 9(3) COMP-6"), "X\"12345F\"", "X\"1234\""));
    let tested = changed(&comp_6, "MOVE AMOUNT TO SHOWN", "IF AMOUNT IS NUMERIC MOVE 1 TO SHOWN END-IF");
    stops("IBM", half, half_message, "");
    for (dialect, source, code, accepted) in [("IBM", half, "UAR027", "02345"), ("MF", half, "UAR020", "02345"), ("MF", &comp_6, "UAR020", "00234"), ("MF", &tested, "UAR020", "00001")] {
        stops(dialect, source, &format!("({code} "), "");
        for o in every_of(dialect, source, Some(&format!("{code}=unguaranteed")), true) {
            shows(&o, accepted);
            assert!(String::from_utf8_lossy(&o.stderr).contains(code), "{}", shown(&o));
        }
    }
    let of_group = changed(&changed(half, "MOVE AMOUNT TO SHOWN", "MOVE REC TO SHOWN(1:3)"), "DISPLAY SHOWN", "DISPLAY \"MOVED\"");
    let of_group = changed(&of_group, "SHOWN PIC 9(5)", "SHOWN PIC X(5)");
    for dialect in ["IBM", "MF"] {
        every_of(dialect, whole_number, None, true).iter().for_each(|o| shows(o, "12345"));
        every_of(dialect, &of_group, None, true).iter().for_each(|o| shows(o, "MOVED"));
    }
    every_of("GC", half_of_gc, None, true).iter().for_each(|o| shows(o, "0000/10000"));
    let with = |statement: &str| changed(half_of_gc, "MOVE N TO P", &format!("MOVE 0 TO P DISPLAY \"IN\" {statement}"));
    every_of("GC", &with("IF N = P DISPLAY \"SAME\" END-IF"), None, true).iter().for_each(|o| shows(o, "IN\nSAME\n0000/00000"));
    let with_decimals = |condition: &str| {
        let source = with(&format!("MOVE P TO D IF {condition} DISPLAY \"SAME\" END-IF"));
        changed(&source, "PIC 9(5) COMP-3.", "PIC 9(5)V99 COMP-3.\n       01 D PIC 9(5)V99.").replace(" \"/\" P", "")
    };
    stops("GC", &with_decimals("N = P"), compared, "IN");
    every_of("GC", &with_decimals("N = D"), None, true).iter().for_each(|o| shows(o, "IN\nSAME\n0000"));
    // With P: the statements which stop, and each remedy.
    let p_with = |statement: &str| changed(&changed(&changed(half, "9(4) COMP-3", "9(4)P COMP-3"), "MOVE AMOUNT TO SHOWN", statement), "DISPLAY SHOWN", "DISPLAY \"DONE\"");
    stops("GC", &p_with("ADD 10 TO AMOUNT"), with_p, "");
    every_of("GC", &p_with("COMPUTE AMOUNT = AMOUNT + 10"), None, true).iter().for_each(|o| shows(o, "DONE"));
    let step = p_with("PERFORM VARYING AMOUNT FROM 100 BY 10 UNTIL AMOUNT > 200\n           MOVE X\"12345F\" TO REC\n           END-PERFORM");
    stops("GC", &step, with_p, "");
    for remedy in [changed(&step, "X\"12345F\"", "X\"02345F\""), changed(&step, "9(4)P", "9(5)")] {
        every_of("GC", &remedy, None, true).iter().for_each(|o| shows(o, "DONE"));
    }
    assert_eq!(in_the_text("`--unspecified UAR027="), "--unspecified UAR027=unguaranteed");

    // The command and the settings as they are in the guide.
    fs::write(work.join("CODES.cbl"), program).unwrap();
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
/// directives which change the rule (HRLHLHPDFA02, HRLHLHPDF90B, HRLHLHCLANU014F004, HRLHLHPDF40R; RM: HRLHLHDRMF01U917).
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
        // NUM-412: INITIALIZE REPLACING, which is a MOVE to each item of the category (HRLHLHPDF90B).
        ("", "01 n pic 9(4).", "initialize n replacing numeric data by \"x1\"", ZERO, true),
        ("", "01 n pic zz9.", "initialize n replacing numeric-edited data by \"1.5\"", ZERO, true),
        ("", "78 c value '1.5'.\n01 n pic 9(4).", "initialize n replacing numeric data by c", ZERO, true),
        ("", "01 g.\n   02 x pic x.\n   02 n pic 9(4) occurs 3.\n   02 r redefines n pic 9(4).\n   02 pic 9.", "initialize g replacing numeric data by \"x1\"", ZERO, true),
        ("", "01 n pic 9(4) value 7.", "initialize n numeric to value replacing numeric data by \"x1\"", "", true),
        ("", "01 n pic zz9.", "initialize n replacing numeric data by \"x1\"", "", true),
        ("", "01 n pic 9(4).", "initialize n replacing numeric data by \"12\"", "", true),
        ("", "01 n pic 9(4).", "initialize n replacing numeric data by \"-5\"", "(UAR014 ", false),
        ("", "01 n pic 9(4) comp-3.", "initialize n replacing numeric data by all \"1\"", "(UAR015 ", false),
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

/// The examples of the user guide on operands which share storage (docs/using/overlapping-operands.md, the same in the three
/// languages): the program stops with its message in run, compiled and Java and has shown nothing; an item of its own gives the name;
/// URR061=unguaranteed does the steps in order, as an option and in cobaltite.toml (HRLHLHDPF60RU031).
#[test]
fn the_guide_on_overlapping_operands_hrlhlhdpf60ru031() {
    const PAGES: [&str; 3] = [
        include_str!("../../../docs/using/overlapping-operands.md"),
        include_str!("../../../docs/zh/using/overlapping-operands.md"),
        include_str!("../../../docs/ja/using/overlapping-operands.md"),
    ];
    let [english, chinese, japanese] =
        PAGES.map(|page| page.replace('\r', "").split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1.to_string()).collect::<Vec<_>>());
    assert_eq!(english, chinese);
    assert_eq!(english, japanese);
    let [program, message, remedy, command, settings, same_start, told, by_itself, not_there, comes_back, its_message, copied_first, counters, counters_message, counters_remedy, ibm_before, ibm_message, pointers, pointers_message, pointers_remedy, pointers_command] = &english[..] else {
        panic!("{english:?}")
    };

    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("guide-overlapping-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    let folders = WAYS.map(|w| work.join(w));
    folders.iter().for_each(|f| fs::create_dir_all(f).unwrap());
    let runtimes = Runtimes::default();
    let every_with = |dialect: &str, source: &str, level: Option<&str>| -> Vec<Output> {
        let source = source
            .replace("PROGRAM-ID. NAMES.", "PROGRAM-ID. M.")
            .replace("PROGRAM-ID. COUNTERS.", "PROGRAM-ID. M.")
            .replace("PROGRAM-ID. IBM-BEFORE.", "PROGRAM-ID. M.")
            .replace("PROGRAM-ID. TWO-NAMES.", "PROGRAM-ID. M.")
            .replace("PROGRAM-ID. SVK.", "PROGRAM-ID. M.");
        fs::write(work.join("m.cbl"), source).unwrap();
        let mut all = vec![cobaltite("run", dialect, &folders[0], level).output().unwrap(), in_java(dialect, &folders[2], &work, &runtimes, level).output];
        if let Ok(options) = native::options() {
            let made = cobaltite("compile", dialect, &folders[1], level).args(options).args(["-o", "program"]).output().unwrap();
            assert!(made.status.success(), "{}", shown(&made));
            all.push(Command::new(folders[1].join("program")).current_dir(&folders[1]).stdin(Stdio::null()).output().unwrap());
        }
        all
    };
    let every = |source: &str, level: Option<&str>| every_with("MF", source, level);
    #[track_caller]
    fn shows(o: &Output, expected: &str) {
        assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).trim_end() == expected, "{}", shown(o));
    }
    for o in every(program, None) {
        let errors = String::from_utf8_lossy(&o.stderr);
        assert!(o.status.code().is_some_and(|c| c != 0) && o.stdout.is_empty() && errors.contains(message.trim()) && errors.contains("URR061"), "{}", shown(&o));
    }
    every(remedy, None).iter().for_each(|o| shows(o, "YUMI KATO"));
    for o in every(program, Some("URR061=unguaranteed")) {
        shows(&o, "YUMI YUMI");
        assert!(String::from_utf8_lossy(&o.stderr).contains("URR061"), "{}", shown(&o));
    }

    // Two names of the same first byte: told by check, and only there where the program stops.
    for (source, is_told) in [(same_start, true), (by_itself, false)] {
        for o in every(&source.replace("PROGRAM-ID. CODES.", "PROGRAM-ID. M."), None) {
            match is_told {
                true => assert!(!o.status.success() && o.stdout.is_empty() && String::from_utf8_lossy(&o.stderr).contains("URR061"), "{}", shown(&o)),
                false => shows(&o, "[ABC     ]"),
            }
        }
        let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["check", "--dialect", "MF", "m.cbl"]).current_dir(&work).output().unwrap();
        let all = String::from_utf8_lossy(&o.stdout) + String::from_utf8_lossy(&o.stderr);
        assert!(all.contains(told.trim()) == is_told, "{}", shown(&o));
    }

    // The REMAINDER has no address, and the statement does not come to it; with a divisor it does.
    let parts = not_there.replace("PROGRAM-ID. PARTS.", "PROGRAM-ID. M.");
    every(&parts, None).iter().for_each(|o| shows(o, "NO PIECES\n0007"));
    for o in every(&parts.replace("PIECES PIC 9 VALUE 0", "PIECES PIC 9 VALUE 2"), None) {
        assert!(!o.status.success() && o.stdout.is_empty() && String::from_utf8_lossy(&o.stderr).contains("is used, but it has no address"), "{}", shown(&o));
    }

    // The own item of a program, which it gets back as its parameter.
    for o in every(&comes_back.replace("START-IT", "M"), None) {
        let errors = String::from_utf8_lossy(&o.stderr);
        assert!(!o.status.success() && o.stdout.is_empty() && errors.contains(its_message.trim()) && errors.contains("URR061"), "{}", shown(&o));
    }
    every(&copied_first.replace("START-IT", "M"), None).iter().for_each(|o| shows(o, "CDEFGHGH"));

    // INSPECT TALLYING: a pattern of another phrase with a counter, and on IBM only a BEFORE text with the item.
    for dialect in ["MF", "IBM"] {
        for o in every_with(dialect, counters, None) {
            let errors = String::from_utf8_lossy(&o.stderr);
            assert!(o.status.code().is_some_and(|c| c != 0) && o.stdout.is_empty() && errors.contains(counters_message.trim()) && errors.contains("URR061"), "{}", shown(&o));
        }
        every_with(dialect, counters_remedy, None).iter().for_each(|o| shows(o, "42"));
        for o in every_with(dialect, counters, Some("URR061=unguaranteed")) {
            shows(&o, "40");
            assert!(String::from_utf8_lossy(&o.stderr).contains("URR061"), "{}", shown(&o));
        }
    }
    for o in every_with("IBM", ibm_before, None) {
        let errors = String::from_utf8_lossy(&o.stderr);
        assert!(o.status.code().is_some_and(|c| c != 0) && o.stdout.is_empty() && errors.contains(ibm_message.trim()) && errors.contains("URR061"), "{}", shown(&o));
    }
    for o in every_with("IBM", ibm_before, Some("URR061=unguaranteed")) {
        shows(&o, "40");
        assert!(String::from_utf8_lossy(&o.stderr).contains("URR061"), "{}", shown(&o));
    }
    for o in every_with("MF", ibm_before, None) {
        shows(&o, "40");
    }

    // SET between a pointer and its redefinition (SHS-080; Enterprise COBOL 6.4 Language Reference, PDF p. 468).
    for dialect in ["MF", "IBM"] {
        for o in every_with(dialect, pointers, None) {
            let errors = String::from_utf8_lossy(&o.stderr);
            assert!(o.status.code().is_some_and(|c| c != 0) && o.stdout.is_empty() && errors.contains(pointers_message.trim()) && errors.contains("URR061"), "{}", shown(&o));
        }
        every_with(dialect, pointers_remedy, None).iter().for_each(|o| shows(o, "ABCDEFGH"));
        for o in every_with(dialect, pointers, Some("URR061=unguaranteed")) {
            shows(&o, "ABCDEFGH");
            assert!(String::from_utf8_lossy(&o.stderr).contains("URR061"), "{}", shown(&o));
        }
    }
    // [IBM] Not yet: a subscript in the record which the same SET moves (SHS-223). The SET of its own which the guide names gives each K.
    let moved = include_str!("../../../design/probes/shared-storage/svk.cbl").replace('\r', "");
    let together = "           SET ADDRESS OF NODE QE(K OF NODE) TO Q\n";
    assert_eq!(moved.matches(together).count(), 1);
    assert!(PAGES.iter().all(|page| page.contains("`SET ADDRESS OF NODE QE(K OF NODE) TO Q`")));
    let (own, other) = ("           SET ADDRESS OF NODE TO Q\n", "           SET QE(K OF NODE) TO Q\n");
    for (statements, k) in [([other, own], "first"), ([own, other], "second")] {
        every_with("IBM", &moved.replace(together, &statements.concat()), None).iter().for_each(|o| shows(o, k));
    }

    // The commands and the settings as they are in the guide.
    fs::write(work.join("NAMES.cbl"), program).unwrap();
    let run = |words: &str| Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(words.split_whitespace().skip(1)).current_dir(&work).stdin(Stdio::null()).output().unwrap();
    shows(&run(command), "YUMI YUMI");
    assert!(!run("cobaltite run --dialect MF NAMES.cbl").status.success());
    fs::write(work.join("TWO-NAMES.cbl"), pointers).unwrap();
    shows(&run(pointers_command), "ABCDEFGH");
    fs::write(work.join("cobaltite.toml"), settings).unwrap();
    let in_project = "cobaltite run --project . NAMES.cbl";
    assert!(PAGES.iter().all(|page| page.contains(&format!("`{in_project}`"))));
    shows(&run(in_project), "YUMI YUMI");
    fs::remove_dir_all(&work).unwrap();
}

/// The program M with this description of the input, if there is one, with `run`, in Java and compiled.
fn described_in_every_way(work: &Path, runtimes: &Runtimes, dialect: &str, source: &str, text: Option<&str>) -> Vec<Output> {
    let input = work.join("in.toml");
    let _ = fs::remove_dir_all(work.join("ways"));
    let folders = ["run", "java", "compiled"].map(|w| work.join("ways").join(w));
    folders.iter().for_each(|f| fs::create_dir_all(f).unwrap());
    fs::write(work.join("ways/m.cbl"), source).unwrap();
    let described: Vec<(&str, &Path)> = text.iter().map(|t| fs::write(&input, t).map(|()| ("COBALTITE_INPUT", input.as_path())).unwrap()).collect();
    let mut run = cobaltite("run", dialect, &folders[0], None);
    if text.is_some() {
        run.arg("--input").arg(&input);
    }
    let mut all = vec![run.output().unwrap(), in_java_with(dialect, &folders[1], work, runtimes, None, &described).output];
    if let Ok(options) = native::options() {
        let made = cobaltite("compile", dialect, &folders[2], None).args(options).args(["-o", "program"]).output().unwrap();
        assert!(made.status.success(), "{}", shown(&made));
        all.push(Command::new(folders[2].join("program")).current_dir(&folders[2]).envs(described.iter().copied()).stdin(Stdio::null()).output().unwrap());
    }
    all
}

/// CALLS-2057: the first program of a run gets its parameter from the description of the input, and a longer record redefines that: the parameter
/// has the value, and a use of the record beyond it stops the run (HRLHLHDPF602; Enterprise COBOL 6.4 Language Reference, PDF p. 291), in each way.
#[test]
fn a_described_parameter_under_a_longer_record_hrlhlhdpf602() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nLINKAGE SECTION.\n01 P PIC 9(3).\n01 Q REDEFINES P PIC X(10).\nPROCEDURE DIVISION USING P.\nDISPLAY P.\nDISPLAY Q.\nSTOP RUN.\n";
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("longer-record-{}", std::process::id()));
    for dialect in ["MF", "IBM"] {
        for (way, o) in described_in_every_way(&work, &Runtimes::default(), dialect, source, Some("format = 1\n[[parameters]]\nname = 'P'\nvalue = 123\n")).iter().enumerate() {
            let is_told = String::from_utf8_lossy(&o.stderr).contains("Q goes up to byte 10, but the program was called with something of 3 bytes");
            assert!(is_told && !o.status.success() && String::from_utf8_lossy(&o.stdout) == "123\n", "{dialect} {way}: {}", shown(o));
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// CALLS-1909: the program which is started has USING R Z or Z R, R at level 05 of a group in its LINKAGE SECTION: Z keeps its number, is
/// missing without a description of the input and gets the value which that gives it; a value for R is refused, and one for Z before that
/// of R, in each way.
#[test]
fn a_parameter_which_is_no_record_in_the_program_which_is_started() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nLINKAGE SECTION.\n01 Z PIC 9(3).\n01 G.\n05 R PIC 9(3).\n\
                  PROCEDURE DIVISION USING {names}.\nDISPLAY 'START'.\nDISPLAY Z.\nSTOP RUN.\n";
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("no-record-{}", std::process::id()));
    let runtimes = Runtimes::default();
    let given = |name: &str| format!("format = 1\n[[parameters]]\nname = '{name}'\nvalue = 7\n");
    for dialect in ["MF", "IBM"] {
        for (names, text, out, told) in [
            ("R Z", None, "START\n", Some("Z is used, but the program was called without it")),
            ("Z R", Some(given("Z")), "START\n007\n", None),
            ("R Z", Some(given("Z")), "", Some("the parameters in the description of the input are not those of M in their order: R, Z")),
            ("R Z", Some(given("R")), "", Some("not supported: a value for the parameter R")),
        ] {
            let all = described_in_every_way(&work, &runtimes, dialect, &source.replace("{names}", names), text.as_deref());
            for (way, o) in all.iter().enumerate() {
                let is_told = told.is_none_or(|t| String::from_utf8_lossy(&o.stderr).contains(t));
                assert!(is_told && o.status.success() == told.is_none() && String::from_utf8_lossy(&o.stdout) == out, "{dialect} {way} {names} {text:?}: {}", shown(o));
            }
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// The program CHOICE of docs/using/other-results.md with its description of the input (docs/using/input/README.md, "Parameters"), with `run` and in
/// Java: GO TO ... DEPENDING ON a number which is not known stops the run, and so does CALL of such a name with ON EXCEPTION. With the
/// values which the page adds it goes on.
#[test]
fn the_guide_on_unknown_parameters() {
    let page = include_str!("../../../docs/using/other-results.md").replace('\r', "");
    let blocks: Vec<&str> = page.split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1).collect();
    let at = only::only(blocks.iter().enumerate().filter(|(_, b)| b.contains("PROGRAM-ID. CHOICE.")), "PROGRAM-ID. CHOICE.").0;
    let [program, description, shows, message, values] = blocks[at..at + 5] else { panic!("{blocks:?}") };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("guide-unknown-{}", std::process::id()));
    let runtimes = Runtimes::default();
    let input = work.join("in.toml");
    let program: String = program.lines().map(|l| format!("{}\n", l.trim_start())).collect::<String>().replace("PROGRAM-ID. CHOICE.", "PROGRAM-ID. M.");
    let go_to = "GO TO FIRST-WAY OTHER-WAY DEPENDING ON N.\n";
    assert!(program.contains(go_to));
    let calls = program.replace(go_to, "CALL P-NAME ON EXCEPTION DISPLAY 'EXCEPTION' END-CALL\n");
    let with_values = format!("{description}{values}");
    for (source, input_text, out, told) in [
        (&program, description, shows, Some(message.trim().to_string())),
        (&calls, description, shows, Some(message.trim().replacen('N', "P-NAME", 1))),
        (&program, with_values.as_str(), "A\nOTHER\n", None),
    ] {
        let _ = fs::remove_dir_all(work.join("ways"));
        let folders = ["run", "java"].map(|w| work.join("ways").join(w));
        folders.iter().for_each(|f| fs::create_dir_all(f).unwrap());
        fs::write(work.join("ways/m.cbl"), source).unwrap();
        fs::write(&input, input_text).unwrap();
        let ran = cobaltite("run", "IBM", &folders[0], None).arg("--input").arg(&input).output().unwrap();
        for o in [ran, in_java_with("IBM", &folders[1], &work, &runtimes, None, &[("COBALTITE_INPUT", &input)]).output] {
            let is_told = told.as_ref().is_none_or(|t| String::from_utf8_lossy(&o.stderr).contains(t.as_str()));
            assert!(is_told && o.status.success() == told.is_none() && String::from_utf8_lossy(&o.stdout) == out, "{source}{input_text}{}", shown(&o));
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// The program EMPTIED of docs/using/other-results.md, in each way which takes the description (compiled programs do not take `rest = "unknown"`): INITIALIZE leaves FILLER as it was (HRLHLHPDF90B), so what the description
/// of the input does not tell of it stays not known, and a use of the group stops the run. SET of a pointer and ACCEPT put a value into an item
/// which was not known, so its use goes on (docs/using/input/README.md, "Parameters").
#[test]
fn the_guide_on_filler_which_initialize_leaves_hrlhlhpdf90b() {
    let page = include_str!("../../../docs/using/other-results.md").replace('\r', "");
    let blocks: Vec<&str> = page.split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1).collect();
    let at = only::only(blocks.iter().enumerate().filter(|(_, b)| b.contains("PROGRAM-ID. EMPTIED.")), "PROGRAM-ID. EMPTIED.").0;
    let [program, shows, message] = blocks[at..at + 3] else { panic!("{blocks:?}") };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("guide-filler-{}", std::process::id()));
    let runtimes = Runtimes::default();
    let program: String = program.lines().map(|l| format!("{}\n", l.trim_start())).collect::<String>().replace("PROGRAM-ID. EMPTIED.", "PROGRAM-ID. M.");
    let filled = program.replace("INITIALIZE P\n", "MOVE SPACES TO P\nINITIALIZE P\n");
    assert_ne!(filled, program);
    let puts = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nLINKAGE SECTION.\n01 P.\n05 K PIC X(3).\n05 Q POINTER.\nPROCEDURE DIVISION USING P.\n\
                SET Q TO NULL\nIF Q = NULL DISPLAY 'NULL' END-IF\nGOBACK.\n";
    // Java takes no answers for ACCEPT from the description.
    let accepts = &puts.replace("GOBACK.", "ACCEPT K\nDISPLAY K\nGOBACK.");
    let unknown = "format = 1\n[[parameters]]\nname = \"P\"\nrest = \"unknown\"\n";
    let spaces = unknown.replace("unknown", "spaces");
    let answer = unknown.replace("format = 1\n", "format = 1\naccept = [\"abc\"]\n");
    for (source, input_text, out, told) in [
        (program.as_str(), unknown, shows, Some(message.trim())),
        (&filled, unknown, shows, None),
        (&program, &spaces, shows, None),
        (puts, unknown, "NULL\n", None),
        (accepts, &answer, "NULL\nabc\n", None),
    ] {
        let _ = fs::remove_dir_all(work.join("ways"));
        let folders = WAYS.map(|w| work.join("ways").join(w));
        folders.iter().for_each(|f| fs::create_dir_all(f).unwrap());
        fs::write(work.join("ways/m.cbl"), source).unwrap();
        let input = work.join("in.toml");
        fs::write(&input, input_text).unwrap();
        let mut all = vec![cobaltite("run", "IBM", &folders[0], None).arg("--input").arg(&input).output().unwrap()];
        if input_text != answer {
            all.push(in_java_with("IBM", &folders[2], &work, &runtimes, None, &[("COBALTITE_INPUT", &input)]).output);
        }
        if let (Ok(options), true) = (native::options(), input_text == spaces) {
            let made = cobaltite("compile", "IBM", &folders[1], None).args(options).args(["-o", "program"]).output().unwrap();
            assert!(made.status.success(), "{}", shown(&made));
            all.push(Command::new(folders[1].join("program")).current_dir(&folders[1]).env("COBALTITE_INPUT", &input).stdin(Stdio::null()).output().unwrap());
        }
        for o in all {
            let is_told = told.is_none_or(|t| String::from_utf8_lossy(&o.stderr).contains(t));
            assert!(is_told && o.status.success() == told.is_none() && String::from_utf8_lossy(&o.stdout) == out, "{source}{input_text}{}", shown(&o));
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// The program PASSPART of docs/using/other-results.md: with `run` and compiled a CALL passes a part of a shorter record to a parameter of its
/// length, the item of RETURNING of a program which is not there stays undefined, and a longer parameter stops the run (Enterprise COBOL 6.4
/// Language Reference, pp. 320, 323). The remedies of the page help, and Java does what the page tells of it.
#[test]
fn the_guide_on_a_call_with_a_part_of_a_shorter_record() {
    let pages = [
        include_str!("../../../docs/using/other-results.md"),
        include_str!("../../../docs/zh/using/other-results.md"),
        include_str!("../../../docs/ja/using/other-results.md"),
    ]
    .map(|p| p.replace('\r', ""));
    let blocks: Vec<&str> = pages[0].split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1).collect();
    let at = only::only(blocks.iter().enumerate().filter(|(_, b)| b.contains("PROGRAM-ID. PASSPART.")), "PROGRAM-ID. PASSPART.").0;
    let [source, shows, told] = blocks[at..at + 3] else { unreachable!() };
    let java_refuses = "CALL with K, which is shorter than B";
    let java_cannot = "cannot be called here";
    for (page, texts) in pages.iter().zip([(); 3].map(|()| [source, shows, told, "`ALL ABC   |`", "`MOVE SPACES TO N`", "`which is no program of the run`", "`R(1:L)`", "`R(1:3)`", java_refuses, java_cannot])) {
        texts.iter().for_each(|t| assert!(page.contains(t), "{t}"));
    }
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("guide-call-{}", std::process::id()));
    let runtimes = Runtimes::default();
    let source: String = source.lines().map(|l| format!("{}\n", l.trim_start())).collect::<String>().replace("PASSPART.", "M.");
    let last = "CALL 'SHOWALL' USING K\n";
    let phrase = "ON EXCEPTION DISPLAY 'NOT THERE'\n";
    let with = |from: &str, to: &str| {
        assert_eq!(source.matches(from).count(), 1, "{from}");
        source.replace(from, to)
    };
    let used = "N is used, but READ left it undefined";
    let all = [
        (source.clone(), shows.to_string(), Some(told.trim())),
        (with(last, &format!("MOVE SPACES TO N\n{last}")), format!("{shows}ALL ABC   |\n"), None),
        (with(phrase, &format!("{phrase}DISPLAY N\n")), shows.to_string(), Some(used)),
        (with(phrase, &format!("{phrase}MOVE SPACES TO N\nDISPLAY N '|'\n")), format!("{shows}   |\nALL ABC   |\n"), None),
    ];
    let folders = WAYS.map(|w| work.join("ways").join(w));
    folders.iter().for_each(|f| fs::create_dir_all(f).unwrap());
    for (text, expected, stops) in all {
        fs::write(work.join("ways/m.cbl"), &text).unwrap();
        let mut outputs = vec![cobaltite("run", "IBM", &folders[0], None).output().unwrap()];
        if let Ok(options) = native::options() {
            let made = cobaltite("compile", "IBM", &folders[1], None).args(options).args(["-o", "program"]).output().unwrap();
            assert!(made.status.success(), "{}", shown(&made));
            outputs.push(Command::new(folders[1].join("program")).current_dir(&folders[1]).stdin(Stdio::null()).output().unwrap());
        }
        for o in outputs {
            let is_told = stops.is_none_or(|t| String::from_utf8_lossy(&o.stderr).contains(t));
            assert!(o.status.success() == stops.is_none() && String::from_utf8_lossy(&o.stdout) == expected && is_told, "{text}\n{}", shown(&o));
        }
    }
    // Java: the longer parameter, the CALL with a part of the record, and the item of RETURNING. A part whose length is in an item: of the
    // record, and of WORKING-STORAGE, where Java passes spaces behind it; the part with the length of the parameter, and what to do for spaces.
    let without = with(last, "");
    // The rest filled after the READ, as the page has it; and the longer parameter: not used, and by a name in an item.
    let filled = |text: &str| text.replace("READ F\n", "READ F\nMOVE SPACES TO N\n");
    let unused = with("DISPLAY 'ALL ' B '|'\n", "DISPLAY 'ALL'\n");
    let by_item = with(last, "MOVE 'SHOWALL' TO S\nCALL S USING K\n").replace("01 L PIC 9.\n", "01 L PIC 9.\n01 S PIC X(8).\n");
    let same = with("01 B PIC X(6).\n", "01 B PIC X(3).\n");
    let returning = with(&format!("{phrase}END-CALL\n{last}"), &format!("{phrase}DISPLAY 'SHOWN' N\nEND-CALL\n")).replace("CALL 'SHOWKEY' USING K\n", "");
    let key = "CALL 'SHOWKEY' USING K\n";
    let part = |statements: &str| without.replace(key, statements).replace("01 L PIC 9.\n", "01 L PIC 9.\n01 W PIC X(6) VALUE 'UVWXYZ'.\n01 P PIC X(3) VALUE '---'.\n");
    let shorter = part("MOVE 2 TO L\nCALL 'SHOWKEY' USING R(1:L)\n");
    let other = part("MOVE 2 TO L\nCALL 'SHOWKEY' USING W(1:L)\nCALL 'SHOWKEY' USING W(1:3)\n");
    let spaces = part("MOVE 2 TO L\nMOVE R(1:L) TO P\nCALL 'SHOWKEY' USING P\n");
    for (text, is_translated, expected, told) in [(source.clone(), false, "", java_refuses), (without.clone(), true, "KEY ABC\nNOT THERE\n", ""),
        (shorter, true, "KEY ABC\nNOT THERE\n", ""), (other, true, "KEY UV \nKEY UVW\nNOT THERE\n", ""), (spaces, true, "KEY AB \nNOT THERE\n", ""), (returning, true, "NOT THERE\n", used),
        (filled(&without), true, "KEY ABC\nNOT THERE\n", ""), (unused.clone(), true, "KEY ABC\nNOT THERE\n", told.trim()), (filled(&unused), true, "KEY ABC\nNOT THERE\nALL\n", ""),
        (filled(&by_item), true, "KEY ABC\nNOT THERE\n", java_cannot), (filled(&same), true, "KEY ABC\nNOT THERE\nALL ABC|\n", "")] {
        fs::write(work.join("ways/m.cbl"), &text).unwrap();
        let _ = fs::remove_dir_all(&folders[2]);
        fs::create_dir_all(&folders[2]).unwrap();
        let done = in_java("IBM", &folders[2], &work, &runtimes, None);
        let out = String::from_utf8_lossy(&done.output.stdout).to_string();
        assert!(done.is_translated == is_translated && out == expected, "{text}\n{}", shown(&done.output));
        assert!(done.output.status.success() == told.is_empty() && String::from_utf8_lossy(&done.output.stderr).contains(told), "{text}\n{}", shown(&done.output));
    }
    fs::remove_dir_all(&work).unwrap();
}

/// The program BELOWZERO of docs/using/other-results.md (the same in the three languages): one integer added to a binary item
/// of GnuCOBOL, in GnuCOBOL -std=default, mf and ibm, with `run`, compiled and Java.
#[test]
fn the_guide_on_below_zero_of_gnucobol() {
    let pages = [
        include_str!("../../../docs/using/other-results.md"),
        include_str!("../../../docs/zh/using/other-results.md"),
        include_str!("../../../docs/ja/using/other-results.md"),
    ];
    let pages: Vec<Vec<String>> = pages.map(|p| p.replace('\r', "").split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1.to_string()).collect()).to_vec();
    assert_eq!(pages[0], pages[1]);
    assert_eq!(pages[0], pages[2]);
    let at = pages[0].iter().position(|b| b.contains("PROGRAM-ID. BELOWZERO.")).unwrap();
    let (source, expected) = (&pages[0][at], pages[0][at + 1].as_str());
    assert_eq!(expected, "65535\n65534\n06 00006\n294967301\n");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("guide-below-zero-{}", std::process::id()));
    let runtimes = Runtimes::default();
    for dialect in ["GC", "GC+MF", "GC+IBM"] {
        let _ = fs::remove_dir_all(work.join("ways"));
        let folders = WAYS.map(|w| work.join("ways").join(w));
        folders.iter().for_each(|f| fs::create_dir_all(f).unwrap());
        let source = source.replace("PROGRAM-ID. BELOWZERO.", "PROGRAM-ID. M.");
        fs::write(work.join("ways/m.cbl"), &source).unwrap();
        let options = native::options();
        let done = |way: &str, folder: &Path| -> Option<Done> {
            Some(match (way, options) {
                ("run", _) => {
                    let output = cobaltite("run", &dialect, folder, None).output().unwrap();
                    Done { is_translated: output.status.code() != Some(1), output, told: Vec::new() }
                }
                ("java", _) => in_java(&dialect, folder, &work, &runtimes, None),
                (_, Err(_)) => return None,
                (_, Ok(options)) => {
                    let made = cobaltite("compile", &dialect, folder, None).args(options).args(["-o", "program"]).output().unwrap();
                    match made.status.success() {
                        true => Done { output: Command::new(folder.join("program")).current_dir(folder).stdin(Stdio::null()).output().unwrap(), is_translated: true, told: made.stderr },
                        false => Done { output: made, is_translated: false, told: Vec::new() },
                    }
                }
            })
        };
        for (way, folder) in WAYS.iter().zip(folders.iter()) {
            let Some(done) = done(way, folder) else { continue };
            if dialect == "GC+IBM" && *way == "java" {
                // Java has no DISPLAY of a COMP-5 item by the rule run.display-numbers = "digits-and-sign".
                assert!(!done.output.status.success() && String::from_utf8_lossy(&done.output.stderr).contains("not supported in Java: DISPLAY"), "{dialect} {way}: {}", shown(&done.output));
                continue;
            }
            assert!(done.output.status.success() && String::from_utf8_lossy(&done.output.stdout).replace("\r\n", "\n") == expected, "{dialect} {way}: {}", shown(&done.output));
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
    let [digits, products, warning, quotient, too_large, tiny, remainder, short, statuses, long, long_statuses, _, _, _, _, setting, set, wide, positions, hundreds, rest, _, _, _, _, _, _, behind_first, _, first, one, slack, free, letters, kept, area, part, stop, behind, suppressed, used, _, _, _, comma, parts, ..] = &english[..] else {
        panic!("{english:?}")
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("guide-results-{}", std::process::id()));
    let runtimes = Runtimes::default();
    // The dialect, the program and what it shows; the last text is in its messages once, and only REST and SHORTREC stop.
    let at = only::only(english.iter().enumerate().filter(|(_, b)| b.contains("PROGRAM-ID. CLEARS.")), "PROGRAM-ID. CLEARS.").0;
    let (clears, cleared) = (&english[at], &english[at + 1]);
    // The sentences of the pages on BEHIND: with DEFAULTBYTE"0" (HRCDRHCDIR2L), and with the remedy.
    let low = format!("$SET DEFAULTBYTE\"0\"\n{behind_first}");
    let remedy = "MOVE LOW-VALUES TO LONGER(5:2)";
    assert!(pages.iter().all(|p| p.contains(&format!("`{remedy}`"))));
    let set_low = behind_first.replace("PROCEDURE DIVISION.\n", &format!("PROCEDURE DIVISION.\n{remedy}\n"));
    assert_ne!(set_low, *behind_first);
    let all: [(&str, &str, &str, &str, Option<&str>); 29] = [
        ("IBM", "RATE", digits, products, Some(warning)),
        ("IBM", "QUOT", quotient, too_large, Some(warning)),
        ("IBM", "TINY", tiny, remainder, Some(warning)),
        ("GC", "TOOSHORT", short, statuses, None),
        ("GC", "SETTING", setting, set, None),
        ("MF", "SETTING", setting, set, None),
        ("IBM", "WIDE", wide, positions, None),
        ("GC", "HUNDREDS", hundreds, rest, None),
        ("MF", "BEHIND", behind_first, "SPACES\n", None),
        ("IBM", "BEHIND", behind_first, "LOW-VALUES\n", None),
        ("GC", "BEHIND", behind_first, "LOW-VALUES\n", None),
        ("MF", "BEHIND", &low, "LOW-VALUES\n", None),
        ("MF", "BEHIND", &set_low, "LOW-VALUES\n", None),
        ("MF", "FIRSTONE", first, one, None),
        ("GC", "SLACK", slack, free, None),
        ("IBM", "SLACK", slack, free, None),
        ("GC", "LETTERS", letters, kept, None),
        ("IBM", "LETTERS", letters, kept, None),
        ("MF", "LETTERS", letters, kept, None),
        ("IBM", "HUNDREDS", hundreds, "001 534\n", None),
        ("MF", "HUNDREDS", hundreds, "001 534\n", None),
        ("IBM", "REST", area, part, Some(stop)),
        ("IBM", "SHORTREC", behind, suppressed, Some(used)),
        ("MF", "CLEARS", clears, cleared, None),
        ("GC", "CLEARS", clears, cleared, None),
        ("IBM", "CLEARS", clears, cleared, None),
        ("MF", "PARTS", comma, parts, None),
        ("IBM", "PARTS", comma, parts, None),
        ("GC", "PARTS", comma, parts, None),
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
            assert!(o.status.success() != ["REST", "SHORTREC"].contains(&name) && String::from_utf8_lossy(&o.stdout) == *expected && is_warned, "{name} {dialect}: {}", shown(&o));
        }
    }
    // INITIALIZE of a part of a numeric item: not yet in Java, with the message of the pages.
    let refused = "not supported in Java: setting some of the digits of CODE-1";
    assert!(pages.iter().all(|p| p.contains(&format!("`{refused}`"))));
    let numeric = clears.replace("PIC X(6) VALUE \"ABCDEF\"", "PIC 9(6) VALUE 123456");
    assert_ne!(numeric, *clears);
    fs::write(work.join("clears.cbl"), numeric).unwrap();
    let java = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["java", "--dialect", "MF", "-o", "refused", "clears.cbl"]).current_dir(&work).output().unwrap();
    assert!(!java.status.success() && String::from_utf8_lossy(&java.stderr).contains(refused), "{}", shown(&java));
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
    // $SET ARITHMETIC"VSC2" does not change the remainder (HRLHLHPDF80E, HRCDRHCDIR96).
    let source: String = hundreds.lines().map(|l| format!("{}\n", l.trim_start())).collect();
    fs::write(work.join("ways/m.cbl"), format!("$SET ARITHMETIC\"VSC2\"\n{}", source.replace("PROGRAM-ID. HUNDREDS.", "PROGRAM-ID. M."))).unwrap();
    let mut all = vec![cobaltite("run", "MF", &work.join("ways/run"), None).output().unwrap(), in_java("MF", &work.join("ways/java"), &work, &runtimes, None).output];
    if let Ok(options) = native::options() {
        let made = cobaltite("compile", "MF", &work.join("ways/compiled"), None).args(options).args(["-o", "program"]).output().unwrap();
        assert!(made.status.success(), "{}", shown(&made));
        all.push(Command::new(work.join("ways/compiled/program")).current_dir(work.join("ways/compiled")).stdin(Stdio::null()).output().unwrap());
    }
    for o in all {
        assert!(o.status.success() && String::from_utf8_lossy(&o.stdout) == "001 534\n", "{}", shown(&o));
    }
    // REMAINDER"2" (HRCDRHCDIR96) and ROUNDED of IBM (Enterprise COBOL 6.4, p. 338) are refused before the run, and accepted with the point.
    let main = source.replace("PROGRAM-ID. HUNDREDS.", "PROGRAM-ID. M.");
    for (dialect, text, code, shows) in [("MF", format!("$SET REMAINDER\"2\"\n{main}"), "UAR025", "001 534\n"), ("IBM", main.replace("GIVING T ", "GIVING T ROUNDED "), "UAR026", "002 534\n")] {
        fs::write(work.join("ways/m.cbl"), text).unwrap();
        for level in [None, Some(format!("{code}=unguaranteed"))] {
            let level = level.as_deref();
            // Java and the compiled program are warned of when they are made.
            let mut java = in_java(dialect, &work.join("ways/java"), &work, &runtimes, level);
            java.output.stderr.extend(java.told);
            let mut all = vec![cobaltite("run", dialect, &work.join("ways/run"), level).output().unwrap(), java.output];
            if let Ok(options) = native::options() {
                let made = cobaltite("compile", dialect, &work.join("ways/compiled"), level).args(options).args(["-o", "program"]).output().unwrap();
                all.push(match made.status.success() {
                    true => {
                        let mut o = Command::new(work.join("ways/compiled/program")).current_dir(work.join("ways/compiled")).stdin(Stdio::null()).output().unwrap();
                        o.stderr.extend(made.stderr);
                        o
                    }
                    false => made,
                });
            }
            let expected = if level.is_some() { shows } else { "" };
            for o in all {
                let is_told = String::from_utf8_lossy(&o.stderr).contains(&format!("{code} "));
                assert!(o.status.success() == level.is_some() && String::from_utf8_lossy(&o.stdout) == expected && is_told, "{dialect} {level:?}: {}", shown(&o));
            }
        }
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

/// The guide on COMP-1 and COMP-2 (docs/using/floating-moves.md, the same programs in the three languages): the MOVE cuts
/// (HRLHLHPDFA02), a decimal item keeps the number, and COMPUTE with ROUNDED rounds it (prwrit of Server Express 4.0 SP2), with
/// the setting in the command and in cobaltite.toml.
#[test]
fn the_guide_on_floating_moves_hrlhlhpdfa02() {
    let pages = [
        include_str!("../../../docs/using/floating-moves.md"),
        include_str!("../../../docs/zh/using/floating-moves.md"),
        include_str!("../../../docs/ja/using/floating-moves.md"),
    ];
    let [english, chinese, japanese] =
        pages.map(|page| page.replace('\r', "").split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1.to_string()).collect::<Vec<_>>());
    assert!(english == chinese && english == japanese);
    let [cut, decimal, rounded, calculated, command, settings, ..] = &english[..] else { panic!("{english:?}") };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("guide-floating-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    let folders = WAYS.map(|w| work.join(w));
    folders.iter().for_each(|f| fs::create_dir_all(f).unwrap());
    let runtimes = Runtimes::default();
    let shows = |o: &Output, expected: &str| assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).trim_end() == expected, "{}", shown(o));
    for (source, level, expected) in [(cut, None, "8.6"), (decimal, None, "8.7"), (rounded, None, "8.7"), (calculated, Some("UAR001=unguaranteed"), "17.4")] {
        assert!(source.contains("PROGRAM-ID. PRICE."));
        fs::write(work.join("m.cbl"), source.replace("PROGRAM-ID. PRICE.", "PROGRAM-ID. M.")).unwrap();
        shows(&cobaltite("run", "MF", &folders[0], level).output().unwrap(), expected);
        if let Ok(options) = native::options() {
            let made = cobaltite("compile", "MF", &folders[1], level).args(options).args(["-o", "program"]).output().unwrap();
            assert!(made.status.success(), "{}", shown(&made));
            shows(&Command::new(folders[1].join("program")).current_dir(&folders[1]).stdin(Stdio::null()).output().unwrap(), expected);
        }
        shows(&in_java("MF", &folders[2], &work, &runtimes, level).output, expected);
    }
    fs::write(work.join("PRICE.cbl"), calculated).unwrap();
    let run = |words: &str| Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(words.split_whitespace().skip(1)).current_dir(&work).stdin(Stdio::null()).output().unwrap();
    shows(&run(command), "17.4");
    // The table of earlier and present results. The double nearest to 1.1 is 1.100000000000000088..., the float
    // 1.10000002384..., and the double nearest to 0.1 is 0.10000000000000000555...; the ones below are 1.09999999999999986677...
    // and 1.09999990463..., with 18 and 8 digits in DISPLAY (HRLHLHPDF402).
    let now = ["1.1", " .110000000000000009E 01", " .11000000E 01"];
    assert!(pages.iter().all(|page| now.iter().all(|n| page.contains(&format!(" | `{n}` |\n")))));
    let changed = "01 d comp-2.\n01 f comp-1.\n01 n pic 9.9.\nprocedure division.\nmove 1.1 to d f\nmove d to n display n display d display f\nmove 0.1 to d\nif d > 0.1 display \"true\" end-if\n";
    fs::write(work.join("m.cbl"), whole(changed)).unwrap();
    let o = cobaltite("run", "MF", &folders[0], Some("UAR001=unguaranteed")).output().unwrap();
    shows(&o, &format!("{}\ntrue", now.join("\n")));
    let refused = run(&command.replace(" --unspecified UAR001=unguaranteed", ""));
    assert!(refused.status.code() == Some(1) && refused.stdout.is_empty() && String::from_utf8_lossy(&refused.stderr).contains("(UAR001 "), "{}", shown(&refused));
    fs::write(work.join("cobaltite.toml"), settings).unwrap();
    let in_project = "cobaltite run --project . PRICE.cbl";
    assert!(pages.iter().all(|page| page.contains(&format!("`{in_project}`"))));
    shows(&run(in_project), "17.4");
    fs::remove_dir_all(&work).unwrap();
}


/// The additional programs of the refusals and checks of rows MFL-040 to MFL-053 (T1146 slice 1a): each row of
/// `external_float_refusals.txt`, in run, compiled programs and Java.
#[test]
fn external_float_refusals() {
    each_in_every_way("external_float_refusals.txt");
}

/// check, lint, graph and IBM and GnuCOBOL in slice 1a (MFL-055): plain check and lint keep the floating-point mapping and DAT010;
/// `check --for run,compile,java` reports the new "not yet" refusals; IBM and GnuCOBOL keep `has the picture`; layout is 10 and 9.
#[test]
fn check_and_graph_external_float_slice1a() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("check-extfloat-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    let run = |args: &[&str]| Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(args).current_dir(&work).stdin(Stdio::null()).output().unwrap();
    let text = |o: &Output| format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
    let header = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n";
    let unused = format!("{header}01 A PIC +9.9(3)E+99.\nPROCEDURE DIVISION.\nDISPLAY \"HELLO\".\nSTOP RUN.\nEND PROGRAM M.\n");
    let used = format!("{header}01 A PIC +9.9(3)E+99.\n01 X PIC X(10).\nPROCEDURE DIVISION.\nMOVE A TO X.\nDISPLAY X.\nSTOP RUN.\nEND PROGRAM M.\n");
    // Plain check: no diagnostic for the unused item or the used one (it keeps the floating-point mapping).
    for source in [&unused, &used] {
        fs::write(work.join("m.cbl"), source).unwrap();
        let o = run(&["check", "--format", "FREE", "--dialect", "MF", "m.cbl"]);
        assert!(o.status.code() == Some(0) && !text(&o).contains("has the picture"), "check {}", shown(&o));
        // lint tells DAT010 for the unused item as today.
        let lint = run(&["lint", "--format", "FREE", "--dialect", "MF", "m.cbl"]);
        if *source == unused {
            assert!(text(&lint).contains("DAT010"), "lint {}", shown(&lint));
        } else {
            assert!(text(&lint).contains("PRT001"), "lint {}", shown(&lint));
        }
        assert!(!text(&lint).contains("has the picture"), "lint {}", shown(&lint));
    }
    // check --for reports the new refusals for all three ways, with their words.
    fs::write(work.join("m.cbl"), &used).unwrap();
    let o = run(&["check", "--json", "--for", "run,compile,java", "--format", "FREE", "--dialect", "MF", "m.cbl"]);
    let json: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap_or_else(|_| panic!("{}", shown(&o)));
    for way in ["run", "compile", "java"] {
        assert!(json["for"][way]["refused"].as_u64().unwrap() > 0, "{way}: {}", shown(&o));
    }
    let all = json["diagnostics"].as_array().unwrap().iter().filter_map(|d| d["text"].as_str()).collect::<Vec<_>>().join("\n");
    assert!(all.contains("not yet: this MOVE from A, as moving an external floating-point item to alphanumeric or alphanumeric-edited data is not yet done (HRLHLHPDFA02)"), "{all}");
    assert!(!all.contains("has the picture"), "{all}");
    // IBM and GnuCOBOL keep their message, also with DECIMAL-POINT IS COMMA and an actual point.
    for dialect in ["IBM", "GC"] {
        fs::write(work.join("m.cbl"), &used).unwrap();
        let o = run(&["check", "--json", "--for", "run,compile,java", "--format", "FREE", "--dialect", dialect, "m.cbl"]);
        let all = text(&o);
        assert!(all.contains("has the picture +9.9(3)E+99"), "{dialect}: {all}");
        fs::write(work.join("m.cbl"), format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES.\n    DECIMAL-POINT IS COMMA.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC +9,9(3)E+99.\nPROCEDURE DIVISION.\nMOVE 125 TO A.\nSTOP RUN.\nEND PROGRAM M.\n")).unwrap();
        let o = run(&["check", "--json", "--for", "run,compile,java", "--format", "FREE", "--dialect", dialect, "m.cbl"]);
        let all = text(&o);
        assert!(all.contains("has the picture +9,9(3)E+99"), "{dialect} comma: {all}");
        assert!(!all.contains("DECIMAL-POINT IS COMMA: no page tells"), "{dialect} comma: {all}");
    }
    // Plain check keeps the semantics text for an integer context (check/lint messages are slice 1b);
    // run, compiled and Java refuse the statement at compile with the picture.
    let integer_use = format!("{header}01 A PIC +9.9(3)E+99.\nPROCEDURE DIVISION.\nperform a times\n    display \"x\"\nend-perform\ngoback.\nEND PROGRAM M.\n");
    fs::write(work.join("m.cbl"), integer_use).unwrap();
    let check = run(&["check", "--format", "FREE", "--dialect", "MF", "m.cbl"]);
    let told = text(&check);
    assert!(check.status.code() == Some(1) && told.contains("is floating point, but has to be an integer") && !told.contains("has the picture"), "check {}", shown(&check));
    let lint = run(&["lint", "--format", "FREE", "--dialect", "MF", "m.cbl"]);
    assert!(!text(&lint).contains("has the picture"), "lint {}", shown(&lint));
    // A refused program is not translated in Java for another reason.
    fs::write(work.join("m.cbl"), format!("{header}01 A PIC +9.9(3)E+99 VALUE 12.5.\nPROCEDURE DIVISION.\nDISPLAY A.\nSTOP RUN.\nEND PROGRAM M.\n")).unwrap();
    let o = run(&["run", "--format", "FREE", "--dialect", "MF", "m.cbl"]);
    assert!(o.status.code() == Some(1) && o.stdout.is_empty() && text(&o).contains("not yet: the VALUE of A"), "{}", shown(&o));
    // EXEC SQL: the same refusal for every precompiler, and with none.
    let group = format!("{header}01 G.\n   05 A PIC +9.9(3)E+99.\nPROCEDURE DIVISION.\nEXEC SQL SELECT C1 INTO :G FROM T1 END-EXEC.\nSTOP RUN.\nEND PROGRAM M.\n");
    for sql in ["none", "oracle", "openesql", "db2", "hirdb"] {
        // Pro*COBOL reads FREE source as fixed format unless FORMAT=VARIABLE is given: write fixed columns for it.
        let (format, source) = match sql {
            "oracle" => ("FIXED", group.lines().map(|l| format!("       {l}")).collect::<Vec<_>>().join("\n") + "\n"),
            _ => ("FREE", group.clone()),
        };
        fs::write(work.join("m.cbl"), &source).unwrap();
        let o = run(&["run", "--format", format, "--dialect", "MF", "--sql", sql, "m.cbl"]);
        assert!(o.status.code() == Some(1) && o.stdout.is_empty(), "--sql {sql}: {}", shown(&o));
        assert!(text(&o).contains("not yet: EXEC SQL with the external floating-point host variable A"), "--sql {sql}: {}", shown(&o));
    }
    fs::remove_dir_all(&work).unwrap();
}

/// The examples of docs/using/floating-moves.md (Micro Focus external floating-point items, HRLHLHPDF40G, HRLHLHPDF40R,
/// HRLHLHPDFA02, HRLHLHPDF60H), in en, zh and ja: the same code blocks, and each message in all three pages.
#[test]
fn the_guide_on_external_floating() {
    let pages = [
        include_str!("../../../docs/using/floating-moves.md"),
        include_str!("../../../docs/zh/using/floating-moves.md"),
        include_str!("../../../docs/ja/using/floating-moves.md"),
    ];
    let english: Vec<String> = pages[0].replace('\r', "").split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1.to_string()).collect();
    for page in &pages[1..] {
        let blocks: Vec<String> = page.replace('\r', "").split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1.to_string()).collect();
        assert_eq!(blocks, english);
    }
    let blocks = &english[6..];
    assert_eq!(blocks.len(), 12, "the guide on external floating-point items has 12 programs");
    let messages = [
        "RATE cannot have JUSTIFIED, as its picture +9.9(3)E+99 is an external floating-point item: leave the clause out",
        "not yet: the VALUE of RATE is not yet a text literal of its external form (HRLHLHPDF40R)",
        "not yet: this MOVE to RATE, as moving alphanumeric or alphanumeric-edited data to an external floating-point item is not yet done (HRLHLHPDFA02)",
        "not yet: this MOVE from RATE, as moving an external floating-point item to alphanumeric or alphanumeric-edited data is not yet done (HRLHLHPDFA02)",
        "not yet: MOVE of zero to the external floating-point item RATE: no page tells the digits or the sign of zero",
        "not yet: MOVE of 1.2345 to RATE, which has 4 digit positions: the last digit would be cut or rounded, and no page tells which",
        "not yet: MOVE of a value to RATE, whose picture +9(15)V9E-99 has 16 digits: COMP-1 and COMP-2 do not give the same digits, and no page tells which is the equivalent internal floating-point value (HRLHLHPDFA02)",
        "not yet: MOVE of a value to RATE: the exponent must be a PIC 99 (HRLHLHPDF40G)",
        "not yet: MOVE from the external floating-point item RATE, whose bytes +1.2A0E+02 are not those of its picture +9.9(3)E+99: RATE has 'A' in a digit position",
        "not yet: ADD with the external floating-point item RATE: the page allows floating-point items as numeric operands, and no page tells the precision of arithmetic with an external float",
        "RATE cannot be used in a class condition, as class conditions cannot be used for external floating-point items",
    ];
    for msg in messages {
        for (n, page) in pages.iter().enumerate() {
            assert!(page.contains(msg), "page {n} does not tell {msg:?}");
        }
    }
    // The program, its shown output, or the words and exit status of its refusal (1: compile, 3: run).
    let expected: [(&str, Option<&str>, u8); 12] = [
        ("+1.250E+01\n00012500", None, 0),
        ("", Some(messages[0]), 1),
        ("", Some(messages[1]), 1),
        ("", Some(messages[2]), 1),
        ("", Some(messages[3]), 1),
        ("", Some(messages[4]), 3),
        ("", Some(messages[5]), 3),
        ("", Some(messages[6]), 3),
        ("", Some(messages[7]), 3),
        ("", Some(messages[8]), 3),
        ("", Some(messages[9]), 1),
        ("", Some(messages[10]), 1),
    ];
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("guide-extfloat-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    let folders = WAYS.map(|w| work.join(w));
    folders.iter().for_each(|f| fs::create_dir_all(f).unwrap());
    let runtimes = Runtimes::default();
    for (n, (block, (out, msg, status))) in blocks.iter().zip(expected).enumerate() {
        fs::write(work.join("m.cbl"), block.replace("PROGRAM-ID. RATE.", "PROGRAM-ID. M.")).unwrap();
        let checks: Vec<(&str, Output, Vec<u8>)> = {
            let mut all = vec![("run", cobaltite("run", "MF", &folders[0], None).output().unwrap(), Vec::new())];
            if let Ok(options) = native::options() {
                let made = cobaltite("compile", "MF", &folders[1], None).args(options).args(["-o", "program"]).output().unwrap();
                if made.status.success() {
                    let o = Command::new(folders[1].join("program")).current_dir(&folders[1]).stdin(Stdio::null()).output().unwrap();
                    all.push(("compiled", o, made.stderr));
                } else {
                    all.push(("compiled", made, Vec::new()));
                }
            }
            let j = in_java("MF", &folders[2], &work, &runtimes, None);
            all.push(("java", j.output, j.told));
            all
        };
        for (way, o, told) in checks {
            let all = format!("{}{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr), String::from_utf8_lossy(&told));
            assert!(!all.contains("slice"), "{n} {way}: a word of our own planning in a message: {all}");
            if let Some(msg) = msg {
                assert!(o.status.code() == Some(i32::from(status)) && o.stdout.is_empty() && all.contains(msg), "{n} {way}: expected status {status} and {msg:?}: {}", shown(&o));
            } else {
                assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n").trim_end() == out, "{n} {way}: {}", shown(&o));
            }
        }
    }
    fs::remove_dir_all(&work).unwrap();
}
