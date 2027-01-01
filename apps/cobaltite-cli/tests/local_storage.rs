//! [MF] An item of the `LOCAL-STORAGE SECTION` without a `VALUE` is undefined in each activation (HRLHLHCPRO01U052,
//! HRLHLHPDF306): a use goes on, with the output and exit status of before, and `run` and a compiled program tell it with
//! `run.data.undefined-bytes`. The cases are `local_storage_cases.txt`, one line per row of `design/cases/mf-local-storage.tsv`
//! in its id (`LCS-001-u-display` is one of LCS-001): its program, the warnings it tells (name and `(reached N times)`), its
//! status, and the files and options it needs. Both `run` and the compiled program are compared, with each other and with the
//! case; Java does not tell it yet (LCS-034), so it is not run here.
//!
//! The guide's example is `local_storage_guide_examples`; `run --json` and `cobaltite test` are `local_storage_json_and_unit_test`.

mod native;
mod parallel;
mod selection;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const FILE: &str = "local_storage_cases.txt";

/// What is told where `name` is used with bytes of LOCAL-STORAGE which no VALUE gave a value (`cobaltite_runtime::undefined::unset_text`).
fn warning(name: &str, count: u32) -> String {
    format!("warning: {name} is used, with bytes of the LOCAL-STORAGE SECTION which have no value: no VALUE clause gives them one, and no statement has stored one since the program was called, so they are undefined (HRLHLHCPRO01U052, HRLHLHPDF306; docs/using/other-results.md) (reached {count} times)")
}

struct Case {
    id: String,
    status: i32,
    windows: Option<i32>,
    dialect: String,
    options: Vec<String>,
    source: String,
    told: Vec<(String, u32)>,
    error: Option<String>,
    input: Option<String>,
    stdin: Option<String>,
}

fn parse(text: &str) -> Vec<Case> {
    let text = text.replace("\r\n", "\n");
    let mut all = Vec::new();
    for block in format!("\n{text}").split("\n=== ").skip(1) {
        let mut lines = block.lines().peekable();
        let title = lines.next().unwrap();
        let id = title.split_whitespace().next().unwrap().to_string();
        let options: Vec<String> = match lines.peek().and_then(|l| l.strip_prefix("--- options ")) {
            Some(o) => {
                lines.next();
                o.split_whitespace().map(String::from).collect()
            }
            None => Vec::new(),
        };
        let facts: Vec<&str> = lines.next().unwrap_or_else(|| panic!("{id}: no facts")).strip_prefix("--- ").unwrap_or_else(|| panic!("{id}: no facts")).split_whitespace().collect();
        let fact = |name: &str| facts.iter().position(|f| *f == name).map(|i| facts[i + 1]);
        let status: i32 = fact("status").unwrap_or_else(|| panic!("{id}: no status")).parse().unwrap_or_else(|_| panic!("{id}: status"));
        let mut source = String::new();
        let mut told = Vec::new();
        let mut error = None;
        let mut input: Option<String> = None;
        let mut stdin: Option<String> = None;
        let mut part = "source".to_string();
        for line in lines {
            if let Some(rest) = line.strip_prefix("--- ") {
                part = rest.split_whitespace().next().unwrap_or("").to_string();
                if let Some(e) = rest.strip_prefix("error ") {
                    error = Some(e.to_string());
                }
                continue;
            }
            match part.as_str() {
                "source" => {
                    source.push_str(line);
                    source.push('\n');
                }
                "told" => {
                    let mut words = line.split_whitespace();
                    let (name, count) = (words.next().unwrap().to_string(), words.next().expect("count").parse().unwrap());
                    told.push((name, count));
                }
                "input" => {
                    input.get_or_insert_with(String::new).push_str(&format!("{line}\n"));
                }
                "stdin" => {
                    stdin.get_or_insert_with(String::new).push_str(&format!("{line}\n"));
                }
                _ => {}
            }
        }
        all.push(Case {
            id,
            status,
            windows: fact("windows").map(|w| w.parse().unwrap()),
            dialect: fact("dialect").unwrap_or("MF").to_string(),
            options,
            source,
            told,
            error,
            input,
            stdin,
        });
    }
    all
}

fn cases() -> Vec<Case> {
    parse(&fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join(FILE)).unwrap())
}

fn shown(o: &Output) -> String {
    format!("{:?}\n{}{}", o.status.code(), String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

/// The warning lines of a program which uses bytes of LOCAL-STORAGE without a value, and the other messages, without what the
/// rules which are only assumed tell.
fn messages(o: &Output) -> (Vec<String>, Vec<String>) {
    let errors = String::from_utf8_lossy(&o.stderr).replace("\r\n", "\n");
    let mut warnings = Vec::new();
    let mut rest = Vec::new();
    for line in errors.lines() {
        if line.contains("with bytes of the LOCAL-STORAGE SECTION") {
            warnings.push(line.to_string());
        } else if !line.contains("only assumed") && !line.starts_with("in.toml: not used") && !line.is_empty() {
            rest.push(line.to_string());
        }
    }
    (warnings, rest)
}

fn files_in(folder: &Path) -> Vec<(String, Vec<u8>)> {
    let mut all: Vec<_> = fs::read_dir(folder).unwrap().flatten().filter_map(|e| Some((e.file_name().into_string().ok()?, fs::read(e.path()).ok()?))).collect();
    all.sort();
    all
}

fn expected_status(case: &Case) -> i32 {
    if cfg!(windows) {
        case.windows.unwrap_or(case.status)
    } else {
        case.status
    }
}

/// The program of a case in `run` and compiled, against what the case has. `None` if both are right.
fn one(case: &Case, work: &Path, options: Result<&[String], &str>) -> Option<String> {
    let folder = work.join(&case.id);
    let _ = fs::remove_dir_all(&folder);
    let (r, c) = (folder.join("r"), folder.join("c"));
    for f in [&r, &c] {
        fs::create_dir_all(f).unwrap();
        fs::write(f.join("M.cbl"), &case.source).unwrap();
        if let Some(input) = &case.input {
            fs::write(f.join("in.toml"), input).unwrap();
        }
        if let Some(stdin) = &case.stdin {
            fs::write(f.join("stdin.txt"), stdin).unwrap();
        }
    }
    let stdin_of = |f: &Path| fs::File::open(f.join("stdin.txt")).map_or_else(|_| Stdio::null(), Stdio::from);
    let mut run = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
    run.args(["run", "--format", "FREE", "--dialect"]).arg(&case.dialect).args(&case.options);
    if case.input.is_some() {
        run.args(["--input", "in.toml"]);
    }
    let ran = run.arg("M.cbl").current_dir(&r).stdin(stdin_of(&r)).output().unwrap();
    let mut wrong = Vec::new();
    if ran.status.code() != Some(expected_status(case)) {
        wrong.push(format!("{}: run ended with {:?}, not {:?}\n{}", case.id, ran.status.code(), expected_status(case), shown(&ran)));
    }
    let (warned, others) = messages(&ran);
    let expected: Vec<String> = case.told.iter().map(|(name, count)| warning(name, *count)).collect();
    if warned != expected {
        wrong.push(format!("{}: run told\n  {}\nnot\n  {}", case.id, warned.join("\n  "), expected.join("\n  ")));
    }
    if let Some(e) = &case.error {
        if !String::from_utf8_lossy(&ran.stderr).contains(e.as_str()) {
            wrong.push(format!("{}: run did not say {e:?}\n{}", case.id, shown(&ran)));
        }
    }
    if !others.is_empty() && case.error.is_none() {
        wrong.push(format!("{}: run told more than its warnings\n{}", case.id, shown(&ran)));
    }
    let snapshot = |f: &Path| -> Vec<(String, Vec<u8>)> {
        files_in(f).into_iter().filter(|(n, _)| !["M.cbl", "in.toml", "stdin.txt", "program", "program.exe"].contains(&n.as_str())).collect()
    };
    let software = snapshot(&r);
    match options {
        Err(why) => eprintln!("Skipped: compiled programs: {why}."),
        Ok(options) => {
            let mut compile = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
            compile.args(["compile", "--format", "FREE", "--dialect"]).arg(&case.dialect).args(&case.options).args(options);
            let made = compile.arg("M.cbl").args(["-o", "program"]).current_dir(&c).output().unwrap();
            if !made.status.success() {
                wrong.push(format!("{}: not compiled\n{}", case.id, shown(&made)));
            } else {
                let (compile_warned, extra) = messages(&made);
                if !compile_warned.is_empty() || !extra.is_empty() {
                    wrong.push(format!("{}: compile told more than the rules which are only assumed\n{}", case.id, shown(&made)));
                }
                let mut program = Command::new(c.join("program"));
                if case.input.is_some() {
                    program.env("COBALTITE_INPUT", "in.toml");
                }
                let did = program.current_dir(&c).stdin(stdin_of(&c)).output().unwrap();
                if did.status.code() != Some(expected_status(case)) {
                    wrong.push(format!("{}: compiled program ended with {:?}, not {:?}\n{}", case.id, did.status.code(), expected_status(case), shown(&did)));
                }
                if did.stdout != ran.stdout {
                    wrong.push(format!("{}: compiled wrote {:?}, run {:?}", case.id, String::from_utf8_lossy(&did.stdout), String::from_utf8_lossy(&ran.stdout)));
                }
                let (warned_c, others_c) = messages(&did);
                if warned_c != warned {
                    wrong.push(format!("{}: compiled told\n  {}\nrun\n  {}", case.id, warned_c.join("\n  "), warned.join("\n  ")));
                }
                if others != others_c {
                    wrong.push(format!("{}: compiled told\n  {}\nrun\n  {}", case.id, others_c.join("\n  "), others.join("\n  ")));
                }
                if snapshot(&c) != software {
                    wrong.push(format!("{}: the files written differ: run {:?}, compiled {:?}", case.id, software.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(), snapshot(&c).iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>()));
                }
            }
        }
    }
    (!wrong.is_empty()).then(|| wrong.join("\n"))
}

/// [MF] Each case of `local_storage_cases.txt` in `run` and compiled: the same output and exit status, and the warnings of
/// `run.data.undefined-bytes` with the item and how often (HRLHLHCPRO01U052, HRLHLHPDF306). The rows of
/// `design/cases/mf-local-storage.tsv` name this test.
#[test]
fn local_storage_cases() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("local-storage-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    let cases = selection::selected(cases(), |c| c.id.as_str());
    let options = native::options();
    let wrong: Vec<String> = parallel::each(&cases, || (), |_, case| one(case, &work, options)).into_iter().flatten().collect();
    let _ = fs::remove_dir_all(&work);
    assert!(wrong.is_empty(), "{} of {} cases differ:\n{}", wrong.len(), cases.len(), wrong.join("\n\n"));
}

/// Each row of `design/cases/mf-local-storage.tsv` which names this test has its cases, and each case its row.
#[test]
fn local_storage_table_and_cases() {
    let table = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../design/cases/mf-local-storage.tsv")).unwrap();
    let all = cases();
    let mut wrong = Vec::new();
    for line in table.lines().skip(1) {
        let row: Vec<&str> = line.split('\t').collect();
        assert_eq!(row.len(), 9, "{line}");
        let has = all.iter().any(|c| c.id.to_lowercase().starts_with(&row[0].to_lowercase()));
        let names = row[7].contains("local_storage.rs::local_storage_cases");
        if has != names {
            wrong.push(format!("{}: cases {has}, named {names}", row[0]));
        }
    }
    for c in &all {
        let row = c.id.split('-').take(2).collect::<Vec<_>>().join("-");
        if !table.lines().any(|l| l.starts_with(&format!("{row}\t")) && l.contains("local_storage.rs::local_storage_cases")) {
            wrong.push(format!("{} has no row which names this test", c.id));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The example of `docs/using/other-results.md`, "LOCAL-STORAGE without a value": TOTALS, and the remedies TOTVAL (`VALUE`),
/// TOTINI (`INITIALIZE ... WITH FILLER` and `INITIALIZE`), TOTMOVE (`MOVE SPACES`). Each is run and compiled.
#[test]
fn local_storage_guide_examples() {
    let page = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/using/other-results.md")).unwrap().replace("\r\n", "\n");
    let section = page.split_once("## LOCAL-STORAGE without a value").unwrap().1;
    let block = section.split_once("```cobol\n").unwrap().1.split_once("```").unwrap().0;
    let totals = block.to_string();
    assert!(totals.contains("LOCAL-STORAGE SECTION.") && totals.contains("05 FILLER PIC X(5).") && totals.contains("01 COUNTER PIC S9(4) COMP-5."), "{totals}");
    let common = [
        "`+00001`",
        "`INITIALIZE LINE-OUT WITH FILLER`",
        "`MOVE SPACES TO LINE-OUT`",
        "`DEFAULTBYTE`",
        "`(reached N times)`",
        "163",
        "Java",
        "`LOCAL-STORAGE SECTION`",
        "`VALUE`",
        "HRLHLHCPRO01U052",
        "HRLHLHPDF306",
    ];
    for language in ["", "zh/", "ja/"] {
        let text = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../docs/{language}using/other-results.md"))).unwrap().replace("\r\n", "\n");
        for q in common {
            assert!(text.contains(q), "docs/{language}using/other-results.md does not have {q}");
        }
        assert!(text.contains(r#"<a id="local-storage-without-a-value"></a>"#), "docs/{language}using/other-results.md has no anchor");
        if language.is_empty() {
            for q in [
                "`warning: COUNTER is used, with bytes of the LOCAL-STORAGE SECTION which have no value: no VALUE clause gives them one, and no statement has stored one since the program was called, so they are undefined (HRLHLHCPRO01U052, HRLHLHPDF306; docs/using/other-results.md) (reached 1 times)`",
                "`[     TOTAL]`",
                "`+08225`",
            ] {
                assert!(text.contains(q), "docs/using/other-results.md does not have {q}");
            }
        }
    }
    let valued = totals.replace("05 FILLER PIC X(5).", "05 FILLER PIC X(5) VALUE SPACES.").replace("01 COUNTER PIC S9(4) COMP-5.", "01 COUNTER PIC S9(4) COMP-5 VALUE 0.");
    let with_filler = totals.replace("           MOVE \"TOTAL\" TO TEXT-OUT", "           INITIALIZE LINE-OUT WITH FILLER\n           INITIALIZE COUNTER\n           MOVE \"TOTAL\" TO TEXT-OUT");
    let moved = totals.replace("           MOVE \"TOTAL\" TO TEXT-OUT", "           MOVE SPACES TO LINE-OUT\n           MOVE 0 TO COUNTER\n           MOVE \"TOTAL\" TO TEXT-OUT");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("local-storage-guide-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    let line_out = "LINE-OUT is used, with bytes of the LOCAL-STORAGE SECTION which have no value: no VALUE clause gives them one, and no statement has stored one since the program was called, so they are undefined (HRLHLHCPRO01U052, HRLHLHPDF306; docs/using/other-results.md) (reached 1 times)";
    let counter = "COUNTER is used, with bytes of the LOCAL-STORAGE SECTION which have no value: no VALUE clause gives them one, and no statement has stored one since the program was called, so they are undefined (HRLHLHCPRO01U052, HRLHLHPDF306; docs/using/other-results.md) (reached 1 times)";
    for (name, source, out, told) in [
        ("totals", totals.as_str(), "[     TOTAL]\n+08225\n", vec![format!("warning: {line_out}"), format!("warning: {counter}")]),
        ("totval", valued.as_str(), "[     TOTAL]\n+00001\n", vec![]),
        ("totini", with_filler.as_str(), "[     TOTAL]\n+00001\n", vec![]),
        ("totmove", moved.as_str(), "[     TOTAL]\n+00001\n", vec![]),
    ] {
        let folder = work.join(name);
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("TOTALS.cbl"), source).unwrap();
        let ran = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["run", "--dialect", "MF", "TOTALS.cbl"]).current_dir(&folder).output().unwrap();
        let (warned, _) = messages(&ran);
        assert_eq!((ran.status.code(), String::from_utf8_lossy(&ran.stdout).replace("\r\n", "\n").as_ref()), (Some(0), out), "{name}: {}", shown(&ran));
        assert_eq!(warned, told, "{name}: {}", shown(&ran));
        if let Ok(options) = native::options() {
            let made = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["compile", "--dialect", "MF", "TOTALS.cbl", "-o", "program"]).args(options).current_dir(&folder).output().unwrap();
            assert!(made.status.success(), "{name}: {}", shown(&made));
            let did = Command::new(folder.join("program")).current_dir(&folder).output().unwrap();
            let (warned, _) = messages(&did);
            assert_eq!((did.status.code(), String::from_utf8_lossy(&did.stdout).replace("\r\n", "\n").as_ref()), (Some(0), out), "{name} compiled: {}", shown(&did));
            assert_eq!(warned, told, "{name} compiled: {}", shown(&did));
        }
    }
    let _ = fs::remove_dir_all(&work);
}

/// `run --json` of a program which uses an item without a value: one diagnostic `run.data.undefined-bytes`, a warning of kind
/// `uncertain`, with the words of the message, and the program runs (docs/using/json.md). And `cobaltite test` with two cases of
/// a suite which uses it: each case tells it, as each runs the program (LCS-033).
#[test]
fn local_storage_json_and_unit_test() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("local-storage-json-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    let source = "identification division.\nprogram-id. M.\ndata division.\nlocal-storage section.\n01 U pic x(3).\nprocedure division.\ndisplay \"begin\".\ndisplay \"[\" U \"]\".\nstop run.\n";
    fs::write(work.join("M.cbl"), source).unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["run", "--json", "--format", "FREE", "--dialect", "MF", "M.cbl"]).current_dir(&work).output().unwrap();
    assert_eq!(o.status.code(), Some(0), "{}", shown(&o));
    let document: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    let found: Vec<&serde_json::Value> = document["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == "run.data.undefined-bytes").collect();
    assert_eq!(found.len(), 1, "{document}");
    let d = found[0];
    assert_eq!((&d["severity"], &d["kind"]), (&serde_json::json!("warning"), &serde_json::json!("uncertain")), "{d}");
    assert_eq!(d["text"].as_str(), Some("U is used, with bytes of the LOCAL-STORAGE SECTION which have no value: no VALUE clause gives them one, and no statement has stored one since the program was called, so they are undefined (HRLHLHCPRO01U052, HRLHLHPDF306; docs/using/other-results.md)"), "{d}");
    // The suite: two test cases, each in a machine of its own which uses the item of the section.
    let body = "$set case\nprogram-id. TestCases.\ndata division.\nworking-storage section.\ncopy \"mfunit.cpy\".\nlocal-storage section.\n01 U pic x(3).\nprocedure division.\ngoback.\nentry MFU-TC-PREFIX & \"One\".\ndisplay \"[\" U \"]\"\ngoback returning MFU-PASS-RETURN-CODE.\nentry MFU-TC-PREFIX & \"Two\".\ndisplay \"[\" U \"]\"\ngoback returning MFU-PASS-RETURN-CODE.\nend program TestCases.\n";
    let suite: String = body.lines().map(|l| if l.starts_with('$') { format!("      {l}\n") } else { format!("       {l}\n") }).collect();
    fs::write(work.join("suite.cbl"), suite).unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["test", "--dialect", "MF", "-report:noprintfile", "suite.cbl"]).current_dir(&work).stdin(Stdio::null()).output().unwrap();
    assert_eq!(o.status.code(), Some(0), "{}", shown(&o));
    let errors = String::from_utf8_lossy(&o.stderr);
    assert_eq!(errors.matches("warning: U is used, with bytes of the LOCAL-STORAGE SECTION").count(), 2, "{}", shown(&o));
    assert_eq!(errors.matches("(reached 1 times)").count(), 2, "{}", shown(&o));
    let _ = fs::remove_dir_all(&work);
}
