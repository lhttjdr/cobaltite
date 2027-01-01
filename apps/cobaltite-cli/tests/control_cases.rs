//! Conditions, IF, EVALUATE, PERFORM, GO TO, ALTER and EXIT of Micro Focus, and PERFORMs left by GO TO of GnuCOBOL: the rows of `design/cases/control-flow.tsv`, each a program
//! in `control_cases.txt` with the pages, or the measurement with cobc 3.2, it rests on. `run`, the compiled program and Java have to show the same, end with
//! the same status, and tell the same where the program is refused.
//!
//! A case starts with `=== <id> <what it is> (<pages>)`. The line after it has the status (`stops`: refused, nothing is shown), the
//! dialect (rule files with commas between them: those of `--rules`), and for each of the three ways `yes`, `no` (refused there as not yet, with the words of
//! `--- not yet`: `not_yet/mod.rs`) or `wrong`, a known defect: the test fails if the case holds, and who corrects it writes `yes`.
//! `--- told` is a part of the message, words which only the refusal of the row has.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

mod native;
mod not_yet;
mod parallel;
mod selection;

use not_yet::NotYet;

const WAYS: [&str; 3] = ["run", "compiled", "java"];

struct Case {
    id: String,
    title: String,
    status: Option<i32>,
    /// The status on Windows, where the rules of Micro Focus give 32 for a run-time error (design/exit-status.md).
    windows: Option<i32>,
    dialect: String,
    marks: [String; 3],
    source: String,
    out: String,
    told: Option<String>,
}

fn cases() -> Vec<Case> {
    let text = not_yet::cases_of("control_cases.txt");
    let mut all = Vec::new();
    for case in text.split("=== ").skip(1) {
        let (title, rest) = case.split_once('\n').unwrap();
        let (facts, rest) = rest.split_once('\n').unwrap();
        let facts: Vec<&str> = facts.strip_prefix("--- ").unwrap().split(' ').collect();
        let fact = |name: &str| facts[facts.iter().position(|f| *f == name).unwrap_or_else(|| panic!("{title}: no {name}")) + 1].to_string();
        let (source, rest) = rest.split_once("--- out\n").unwrap();
        let (out, told) = rest.split_once("--- told\n").map_or((rest, None), |(out, told)| (out, Some(told.trim_end().to_string())));
        let windows = facts.windows(2).find(|w| w[0] == "windows").and_then(|w| w[1].parse().ok());
        all.push(Case {
            id: title.split(' ').next().unwrap().to_string(),
            title: title.to_string(),
            status: fact("status").parse().ok(),
            windows,
            dialect: fact("dialect"),
            marks: WAYS.map(fact),
            source: source.to_string(),
            out: out.trim_end_matches('\n').to_string(),
            told,
        });
    }
    all
}

fn shown(o: &Output) -> String {
    // Java can end with a trace of thousands of lines.
    let text = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
    format!("{:?}\n{}", o.status.code(), text.lines().take(30).collect::<Vec<_>>().join("\n"))
}

/// Whether the program did what the case has.
fn fits(case: &Case, o: &Output) -> bool {
    let wanted = if cfg!(windows) { case.windows.or(case.status) } else { case.status };
    let is_status = match wanted {
        Some(status) => o.status.code() == Some(status),
        None => o.status.code().is_some_and(|c| c != 0),
    };
    let out = String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n");
    is_status && out.trim_end_matches('\n') == case.out && case.told.as_ref().is_none_or(|t| String::from_utf8_lossy(&o.stderr).contains(t.as_str()))
}

/// What a way did: made nothing from the program, or this.
enum Did {
    Refused(Output),
    Ran(Output),
}

/// The files of a folder which the runtime does not have already.
fn javac(folder: &Path, runtime: Option<&Path>) -> Output {
    let is_new = |n: &String| runtime.is_none_or(|r| fs::read(r.join(n)).ok() != fs::read(folder.join(n)).ok());
    let is_runtime = |n: &str| ["Cobol", "Functions.java", "HexFloat.java", "Unspecified.java"].iter().any(|r| n.starts_with(r));
    let files: Vec<String> = fs::read_dir(folder)
        .unwrap()
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| n.ends_with(".java") && is_new(n) && (runtime.is_some() || is_runtime(n)))
        .collect();
    let mut c = Command::new("javac");
    c.args(["-J-XX:TieredStopAtLevel=1", "-J-XX:+UseSerialGC", "-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", "-d", "."]);
    if let Some(runtime) = runtime {
        c.arg("-cp").arg(runtime);
    }
    c.args(files).current_dir(folder).output().expect("javac has to be on the PATH")
}

#[test]
fn control_cases() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("control-cases-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    let cases = cases();
    let cobaltite = |command: &str, case: &Case, folder: &Path| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        let by = if case.dialect.contains(',') { "--rules" } else { "--dialect" };
        c.arg(command).args(["--format", "FREE", by]).arg(&case.dialect).arg("../m.cbl").current_dir(folder).stdin(Stdio::null());
        c
    };
    // The runtime of Java is compiled once, from the first case.
    let runtime = work.join("runtime/j");
    fs::create_dir_all(&runtime).unwrap();
    let first = cases.iter().find(|c| c.marks[2] == "yes" && c.status == Some(0)).unwrap();
    fs::write(work.join("runtime/m.cbl"), &first.source).unwrap();
    for made in [cobaltite("java", first, &runtime).args(["-o", "."]).output().unwrap(), javac(&runtime, None)] {
        assert!(made.status.success(), "{}", shown(&made));
    }
    let not_yet = NotYet::of(&["control_cases.txt"]);
    let options = native::options();
    if let Err(why) = options {
        eprintln!("Skipped: compiled programs: {why}.");
    }

    let cases = selection::selected(cases, |c| &c.id);
    let wrong: Vec<String> = parallel::each(&cases, || (), |_, case| {
        let here = work.join(&case.id);
        let [run, compiled, java] = ["r", "c", "j"].map(|f| here.join(f));
        [&run, &compiled, &java].iter().for_each(|f| fs::create_dir_all(f).unwrap());
        fs::write(here.join("m.cbl"), &case.source).unwrap();
        let mut did = vec![Some(Did::Ran(cobaltite("run", case, &run).output().unwrap()))];
        did.push(options.ok().map(|options| {
            let made = cobaltite("compile", case, &compiled).args(options).args(["-o", "program"]).output().unwrap();
            if !made.status.success() {
                return Did::Refused(made);
            }
            Did::Ran(Command::new(compiled.join("program")).current_dir(&compiled).stdin(Stdio::null()).output().unwrap())
        }));
        let made = cobaltite("java", case, &java).args(["-o", "."]).output().unwrap();
        did.push(Some(if !made.status.success() {
            Did::Refused(made)
        } else {
            let made = javac(&java, Some(&runtime));
            let classes = std::env::join_paths([java.as_path(), runtime.as_path()]).unwrap();
            let start = || Command::new("java").args(["-XX:TieredStopAtLevel=1", "-XX:+UseSerialGC", "-XX:-UsePerfData", "-cp"]).arg(classes).arg("M").current_dir(&java).stdin(Stdio::null()).output().unwrap();
            Did::Ran(if made.status.success() { start() } else { made })
        }));
        let mut wrong = Vec::new();
        for ((way, mark), did) in WAYS.iter().zip(&case.marks).zip(did) {
            let (found, o) = match did {
                None => continue,
                Some(Did::Ran(o)) => (if fits(case, &o) { "yes" } else { "wrong" }, o),
                // `run` can stop only where it comes to the place, after what it showed; here nothing is executed at all.
                Some(Did::Refused(o)) if case.status.is_none() => (if case.told.as_ref().is_none_or(|t| shown(&o).contains(t.as_str())) { "yes" } else { "no" }, o),
                Some(Did::Refused(o)) => ("no", o),
            };
            if (found, mark.as_str()) == ("no", "no") {
                wrong.extend(not_yet.differs(&case.id, way, &o));
            } else if found != mark {
                wrong.push(format!("{way} is {found}, and {mark} in the case: {}", shown(&o)));
            }
        }
        (!wrong.is_empty()).then(|| format!("{}\nexpected: {}\n{}", case.title, case.out, wrong.join("\n")))
    })
    .into_iter()
    .flatten()
    .collect();
    // Also after a failure: a compiled program for each case fills the disk.
    fs::remove_dir_all(&work).unwrap();
    assert!(wrong.is_empty(), "{} of {} cases differ:\n{}", wrong.len(), cases.len(), wrong.join("\n\n"));
}

/// The examples of docs/using/value.md, the same in the three languages, with their messages and remedies (HRLHLPDF603S001,
/// HRLHLHPDF40R; SC27-8713-03, p. 245; X3.23-1985, VI-48).
#[test]
fn guide_on_value() {
    let pages = [
        include_str!("../../../docs/using/value.md"),
        include_str!("../../../docs/zh/using/value.md"),
        include_str!("../../../docs/ja/using/value.md"),
    ];
    let of = |page: &str| -> Vec<String> { page.replace('\r', "").split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1.to_string()).collect() };
    let [english, chinese, japanese] = pages.map(of);
    assert!(english == chinese && english == japanese && english.len() == 2);
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("guide-value-{}", std::process::id()));
    fs::create_dir_all(&folder).unwrap();
    let run = |dialect: &str, source: &str| {
        fs::write(folder.join("m.cbl"), source).unwrap();
        Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["run", "--dialect", dialect, "m.cbl"]).current_dir(&folder).stdin(Stdio::null()).output().unwrap()
    };
    let tells = |dialect: &str, source: &str, message: &str| {
        assert!(pages.iter().all(|p| p.contains(&format!("`{message}`"))), "{message}");
        let o = run(dialect, source);
        assert!(!o.status.success() && o.stdout.is_empty() && String::from_utf8_lossy(&o.stderr).contains(message), "{dialect}: {}", shown(&o));
    };
    let shows = |dialect: &str, source: &str, line: &str| {
        let o = run(dialect, source);
        assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).trim_end() == line, "{dialect}: {}", shown(&o));
    };
    let (constant, item) = (&english[0], &english[1]);
    tells("MF", constant, "10 -1 in the VALUE of K is two numbers: an operator has a space after it (HRLHLPDF603S001), as in 10 - 1");
    shows("GC", constant, "9");
    shows("MF", &constant.replace("10 -1", "10 - 1"), "9");
    for dialect in ["MF", "IBM", "ISO:1985", "RM"] {
        tells(dialect, item, "the VALUE of N has more than the one literal which that of a data item can have");
        shows(dialect, &item.replace("1 1", "1"), "1");
    }
    tells("GC", item, "not supported: the VALUE of N with several literals, FROM or REPEATED");
    fs::remove_dir_all(&folder).unwrap();
}

/// The example of docs/using/other-results.md on AFTER with an expression in FROM, the same in the three languages, is the first loop of
/// CTL-366, which `control_cases` runs in each way, and shows what that shows (HRLHLHPDFB01).
#[test]
fn guide_on_after() {
    let case = cases().into_iter().find(|c| c.id == "CTL-366").unwrap();
    for (page, title) in [
        (include_str!("../../../docs/using/other-results.md"), "## AFTER with an expression in FROM in Java"),
        (include_str!("../../../docs/zh/using/other-results.md"), "## Java 中 FROM 为表达式的 AFTER"),
        (include_str!("../../../docs/ja/using/other-results.md"), "## Java での FROM が式の AFTER"),
    ] {
        let page = page.replace('\r', "");
        let section = page.split_once(&format!("\n{title}\n")).unwrap_or_else(|| panic!("no {title}")).1.split("\n## ").next().unwrap();
        let blocks: Vec<&str> = section.split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1).collect();
        let [program, shown] = blocks[..] else { panic!("{title}: {} blocks", blocks.len()) };
        assert!(case.source.contains(&format!("PROCEDURE DIVISION.\n{program}")), "{title}");
        // Behind the rounds the case shows the items as the loop leaves them.
        assert!(case.out.starts_with(&format!("{} 623/", shown.trim_end())), "{title}");
    }
}

/// Each row of the table has its program and each program its row, with the same marks; the state says what the marks say; and one
/// program has one result.
#[test]
fn rows_and_programs() {
    let table = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../design/cases/control-flow.tsv")).unwrap().replace("\r\n", "\n");
    let mut rows: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let selection = selection::Selection::given();
    for line in table.lines().skip(1).filter(|l| selection.has(l.split('\t').next().unwrap())) {
        let cells: Vec<String> = line.split('\t').map(String::from).collect();
        assert_eq!(cells.len(), 9, "{line}");
        assert!(cells.iter().all(|c| !c.is_empty()), "{line}");
        assert!(rows.insert(cells[0].clone(), cells).is_none(), "twice: {line}");
    }
    let mut programs = BTreeMap::new();
    for case in cases().into_iter().filter(|c| selection.has(&c.id)) {
        let row = rows.remove(&case.id).unwrap_or_else(|| panic!("{} has no row", case.id));
        // In the table `yes` tells that a test runs it that way, also where the result is a known defect.
        let ways = case.marks.clone().map(|m| if m == "wrong" { "yes".to_string() } else { m });
        assert_eq!(row[4..7], ways, "{}", case.id);
        assert!(case.marks.iter().all(|m| ["yes", "no", "wrong"].contains(&m.as_str())), "{}", case.id);
        assert_eq!(row[7], "apps/cobaltite-cli/tests/control_cases.rs::control_cases", "{}", case.id);
        assert!(case.title.ends_with(&format!("({})", row[3])), "{}: other pages", case.id);
        // A way which refuses as not yet has `no`, also where the row is ok (design/README.md): Java for RM.
        let is_state = match row[8].as_str() {
            "defect" => case.marks.iter().any(|m| m != "yes"),
            state => ["ok", "refused", "unsettled"].contains(&state) && !case.marks.contains(&"wrong".to_string()),
        };
        assert!(is_state, "{}: {}", case.id, row[8]);
        assert!(case.status.is_some() || case.told.as_ref().is_some_and(|t| t.split_whitespace().count() > 1), "{}: a refusal needs words of its own message", case.id);
        if let Some(other) = programs.insert((case.dialect, case.source), case.id.clone()) {
            panic!("{other} and {} are one program", case.id);
        }
    }
    // A program which needs more than its source has a test of its own.
    rows.retain(|_, row| row[7].contains("control_cases.rs"));
    assert!(rows.is_empty(), "rows without a program: {:?}", rows.keys());
}

/// CTL-424: `run --json` of the program of CTL-415 gives one diagnostic `run.data.undefined-bytes`, severity `warning`, kind
/// `uncertain`, at the first use of the index; the same words in two lines are one diagnostic with the total count (T1350).
#[test]
fn index_json_is_run_data_undefined_bytes() {
    let cases = cases();
    let case = cases.iter().find(|c| c.id == "CTL-424").expect("CTL-424");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("control-json-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    fs::write(work.join("m.cbl"), &case.source).unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_cobaltite"))
        .args(["run", "--json", "--format", "FREE", "--dialect", "MF", "m.cbl"])
        .current_dir(&work)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", shown(&o));
    let document: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap_or_else(|e| panic!("{e}: {}", shown(&o)));
    let all = document["diagnostics"].as_array().unwrap();
    let ours: Vec<&serde_json::Value> = all.iter().filter(|d| d["id"] == "run.data.undefined-bytes").collect();
    assert_eq!(ours.len(), 1, "{}", document);
    let d = ours[0];
    let text = "the index X is used, but was not SET since this call began: each call has its own for a table of LOCAL-STORAGE or LINKAGE. SET X before it is used, such as SET X TO 1 at the start";
    assert_eq!((&d["severity"], &d["kind"], &d["text"]), (&serde_json::json!("warning"), &serde_json::json!("uncertain"), &serde_json::json!(text)), "{d}");
    let line = case.source.lines().position(|l| l.trim().starts_with("SET N TO X")).map(|i| i + 1).unwrap();
    assert_eq!(d["position"]["line"], line, "{d}");
    assert!(d["text"].as_str().unwrap().contains("this call began") && !d["text"].as_str().unwrap().contains("reached"), "{d}");
    let _ = fs::remove_dir_all(&work);
}
