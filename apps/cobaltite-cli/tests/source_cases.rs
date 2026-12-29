//! COPY, REPLACE, conditional compilation and source formats: the programs of `design/cases/copy-replace.tsv`, each with the page it
//! rests on, run with `run`. All of it is done before run, compiled programs and Java part. Those of `design/cases/mf-oldcopy.tsv`, `OLC-`,
//! also compiled and in Java; a row with several programs has a letter behind its number for each.
//!
//! `source_cases.json` has for each row its files (`a.cbl` is the program), what it shows, or for a program which has to be refused
//! what is told; both for a message which does not stop it. A row whose state is `wrong` is a known defect, `defect` in the table. It is run too: one which holds fails the
//! test, so who corrects the defect writes `holds` here and `ok` or `refused` there.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use serde_json::Value;

mod native;
mod parallel;
mod selection;

fn cases() -> Vec<Value> {
    let text = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/source_cases.json")).unwrap();
    serde_json::from_str(&text).unwrap()
}

fn text<'a>(case: &'a Value, name: &str) -> &'a str {
    case[name].as_str().unwrap_or_else(|| panic!("{case}: no {name}"))
}

/// The lines of a list, with `\n` between them.
fn lines(list: &Value) -> String {
    list.as_array().unwrap().iter().map(|l| l.as_str().unwrap()).collect::<Vec<_>>().join("\n")
}

/// The output without the spaces at the end of its lines and without empty lines at its end.
fn trimmed(output: &str) -> String {
    output.trim_end().lines().map(|l| l.trim_end_matches(' ')).collect::<Vec<_>>().join("\n")
}

fn options(case: &Value) -> Vec<&str> {
    case["options"].as_array().unwrap().iter().map(|o| o.as_str().unwrap()).collect()
}

/// Its files in this folder.
fn write(case: &Value, folder: &Path) {
    let options = options(case);
    let encoding = options.iter().position(|o| *o == "--encoding").map(|at| options[at + 1]);
    fs::create_dir_all(folder).unwrap();
    for (name, contents) in case["files"].as_object().unwrap() {
        fs::create_dir_all(folder.join(name).parent().unwrap()).unwrap();
        fs::write(folder.join(name), cobaltite_core::util::encode_with(&lines(contents), encoding).unwrap()).unwrap();
    }
}

#[test]
fn source_cases() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("source-cases-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    let faults: Vec<Option<String>> = parallel::each(&selection::selected(cases(), |c| text(c, "id")), || (), |_, case| {
        let id = text(case, "id");
        let options = options(case);
        let encoding = options.iter().position(|o| *o == "--encoding").map(|at| options[at + 1]);
        let folder = work.join(id);
        write(case, &folder);
        let mut run = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        run.args(["run", "a.cbl", "--dialect", "MF", "--preprocess", "-I", "."]).args(&options).current_dir(&folder).stdin(Stdio::null());
        if options.contains(&"--sql") {
            if !folder.join("in.toml").exists() {
                fs::write(folder.join("in.toml"), "format = 1\nname = \"x\"\n").unwrap();
            }
            run.args(["--input", "in.toml"]);
        }
        let o = run.output().unwrap();
        let out = cobaltite_core::util::decode_bytes_with(&o.stdout, encoding);
        let told = String::from_utf8_lossy(&o.stderr);
        let holds = if case["shows"].is_array() {
            // What is told, too, where the row is about a message.
            o.status.code() == Some(0) && trimmed(&out) == trimmed(&lines(&case["shows"])) && case["told"].as_str().is_none_or(|t| told.contains(t))
        } else {
            o.status.code().is_some_and(|c| c != 0) && out.is_empty() && told.contains(text(case, "told"))
        };
        match text(case, "state") {
            "holds" if !holds => Some(format!("{id} ({}): {:?}\n{out}{told}", text(case, "page"), o.status.code())),
            "wrong" if holds => Some(format!("{id}: the defect is gone: write `holds` here, and `ok` or `refused` in the table")),
            "holds" | "wrong" => None,
            other => Some(format!("{id}: no state {other}")),
        }
    });
    let faults: Vec<String> = faults.into_iter().flatten().collect();
    assert!(faults.is_empty(), "{} rows:\n{}", faults.len(), faults.join("\n\n"));
    let _ = fs::remove_dir_all(&work);
}

/// The programs of OLDCOPY compiled and in Java do what the row says, as with `run` in [`source_cases`]. Those with SQL statements which
/// run are not among them, as they need a database or its description at run time: what comes before that is refused in each way.
#[test]
fn old_copy_compiled_and_in_java_hrcdrhcdir90() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("old-copy-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    let native = native::options();
    if let Err(why) = native {
        eprintln!("Skipped: compiled programs which run: {why}.");
    }
    let of_directive: Vec<Value> = cases().into_iter().filter(|c| text(c, "id").starts_with("OLC-") && !(c["shows"].is_array() && options(c).contains(&"--sql"))).collect();
    assert!(of_directive.len() > 100, "{}", of_directive.len());
    let faults: Vec<Vec<String>> = parallel::each(&of_directive, || (), |_, case| {
        let folder = work.join(text(case, "id"));
        write(case, &folder);
        let shows = case["shows"].is_array();
        let command = |name: &str| {
            let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
            c.args([name, "a.cbl", "--dialect", "MF", "--preprocess", "-I", "."]).args(options(case)).current_dir(&folder).stdin(Stdio::null());
            c
        };
        let differs = |way: &str, o: &Output| {
            let (out, told) = (String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
            let holds = match shows {
                true => o.status.code() == Some(0) && trimmed(&out) == trimmed(&lines(&case["shows"])),
                false => o.status.code() == Some(1) && out.is_empty() && told.contains(text(case, "told")),
            };
            (!holds).then(|| format!("{} {way}: {:?}\n{out}{told}", text(case, "id"), o.status.code()))
        };
        let mut faults = Vec::new();
        if !shows || native.is_ok() {
            let made = command("compile").args(native.unwrap_or_default()).args(["-o", "made"]).output().unwrap();
            let is_made = made.status.success() && shows;
            let o = if is_made { Command::new(folder.join("made")).current_dir(&folder).stdin(Stdio::null()).output().unwrap() } else { made };
            faults.extend(differs("compiled", &o));
            assert!(shows || !folder.join("made").exists(), "{}: a program was made", text(case, "id"));
        }
        let java = folder.join("java");
        fs::create_dir_all(&java).unwrap();
        let mut o = command("java").args(["-o", "java"]).output().unwrap();
        let files: Vec<PathBuf> = fs::read_dir(&java).unwrap().map(|e| e.unwrap().path()).collect();
        assert!(shows || files.is_empty(), "{}: classes were made", text(case, "id"));
        if o.status.success() && shows {
            o = Command::new("javac").args(["-J-XX:TieredStopAtLevel=1", "-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", "-d", "java"]).args(&files).current_dir(&folder).output().unwrap();
            if o.status.success() {
                o = Command::new("java").args(["-XX:TieredStopAtLevel=1", "-XX:-UsePerfData", "-cp", "java", "A"]).current_dir(&folder).stdin(Stdio::null()).output().unwrap();
            }
        }
        faults.extend(differs("java", &o));
        faults
    });
    let faults: Vec<String> = faults.into_iter().flatten().collect();
    assert!(faults.is_empty(), "{} differ:\n{}", faults.len(), faults.join("\n\n"));
    let _ = fs::remove_dir_all(&work);
}

/// `check` and `lint` of the programs of OLDCOPY find nothing wrong where the program runs, and tell what refuses the others: a point
/// as a warning. The graph has the refusals of a point among the warnings of the unit, and nothing of OLDCOPY for the others.
#[test]
fn old_copy_in_check_lint_and_the_graph_hrcdrhcdir90() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("old-copy-checked-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    let of_directive: Vec<Value> = cases().into_iter().filter(|c| text(c, "id").starts_with("OLC-")).collect();
    let faults: Vec<Vec<String>> = parallel::each(&of_directive, || (), |_, case| {
        let id = text(case, "id");
        let folder = work.join(id);
        write(case, &folder);
        let cobaltite = |arguments: &[&str]| Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(arguments).current_dir(&folder).stdin(Stdio::null()).output().unwrap();
        let options = options(case);
        let shows = case["shows"].is_array();
        // Before the program is analysed, and so also by the graph.
        let is_of_stage = case["told"].as_str().is_some_and(|t| t.starts_with(": ") || t.starts_with("not supported: COPY"));
        let mut faults = Vec::new();
        // What `check` says of these programs without OLDCOPY too, not yet right: of DEPENDING ON with a qualified name it takes the group
        // for the number, and it reads debugging lines as comments, also WITH DEBUGGING MODE.
        let known = [("OLC-022", "PAYROLL, the number of occurrences of D, must not be"), ("OLC-082b", "OLD is not defined")];
        let known = known.into_iter().find(|k| k.0 == id).map(|k| k.1);
        // lint has no --unspecified.
        for command in ["check", "lint"].into_iter().filter(|c| *c == "check" || !options.contains(&"--unspecified")) {
            let o = cobaltite(&[&[command, "a.cbl", "--dialect", "MF", "--preprocess", "-I", "."], &options[..]].concat());
            let told = String::from_utf8_lossy(&o.stdout) + String::from_utf8_lossy(&o.stderr);
            // What `run` alone says of a COPY left in the text has other words here.
            let holds = match case["told"].as_str() {
                Some(t) if t.starts_with("something is missing here") => told.contains("Missing copybook MISSING"),
                Some(t) if id.starts_with("OLC-057") => told.contains(t) && told.contains(": warning: not supported: COPY RED with OLDCOPY"),
                Some(t) => told.contains(t) && (!is_of_stage || told.contains(": warning: not supported: COPY ")),
                None if known.is_some() => told.contains(known.expect("it is some")) && !told.contains("with OLDCOPY"),
                None => !told.contains(": problem: ") && !told.contains(": uncertain: ") && !told.contains("with OLDCOPY"),
            };
            faults.extend((!holds).then(|| format!("{id} {command}: {:?}\n{told}", o.status.code())));
        }
        if options.is_empty() || options == ["--sql", "oracle"] {
            let sql = if options.is_empty() { "" } else { "sql = \"oracle\"\n" };
            fs::write(folder.join("cobaltite.toml"), format!("[project]\nname = \"p\"\nsources = [\".\"]\n\n[source]\nformat = \"fixed\"\ndialect = \"mf\"\n{sql}")).unwrap();
            let o = cobaltite(&["analyze", "--project", ".", "--compress", "none", "-o", &format!("../graph-{id}")]);
            let manifest: Value = fs::read_to_string(work.join(format!("graph-{id}/manifest.json"))).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
            let warnings: Vec<&str> = manifest["units"]["a.cbl"]["warnings"].as_array().into_iter().flatten().filter_map(|w| w["text"].as_str()).filter(|t| t.contains("with OLDCOPY")).collect();
            let holds = o.status.success() && match is_of_stage {
                true => matches!(warnings[..], [one] if one.contains(text(case, "told"))),
                false => warnings.is_empty(),
            };
            faults.extend((!holds).then(|| format!("{id} analyze, {shows}: {:?} {warnings:?}\n{}", o.status.code(), String::from_utf8_lossy(&o.stderr))));
        }
        faults
    });
    let faults: Vec<String> = faults.into_iter().flatten().collect();
    assert!(faults.is_empty(), "{} differ:\n{}", faults.len(), faults.join("\n\n"));
    let _ = fs::remove_dir_all(&work);
}

/// The programs and the tables are of the same rows: each program has its row, and each row which a page settles its program. The
/// rows about `check` alone, with `n/a` for run, have none, and those of OLDCOPY which another test runs.
#[test]
fn every_row_has_its_program() {
    let table = |name: &str| fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../design/cases").join(name)).unwrap();
    let mut rows = BTreeSet::new();
    for l in table("copy-replace.tsv").lines().skip(1).chain(table("mf-oldcopy.tsv").lines().skip(1)) {
        let r: Vec<&str> = l.split('\t').collect();
        let is_here = r[8] != "unsettled" && r[4] != "n/a" && (!r[0].starts_with("OLC-") || r[7].contains("source_cases.rs::source_cases"));
        if is_here {
            assert!(rows.insert((r[0].to_string(), r[8] == "defect")), "{} twice", r[0]);
        }
    }
    let row_of = |id: &str| if id.starts_with("OLC-") { id.trim_end_matches(|c: char| c.is_ascii_lowercase()).to_string() } else { id.to_string() };
    let ids: Vec<String> = cases().iter().map(|c| text(c, "id").to_string()).collect();
    assert_eq!(ids.iter().collect::<BTreeSet<_>>().len(), ids.len());
    let programs: BTreeSet<(String, bool)> = cases().iter().map(|c| (row_of(text(c, "id")), text(c, "state") == "wrong")).collect();
    assert_eq!(programs, rows);
}
