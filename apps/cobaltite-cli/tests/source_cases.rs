//! COPY, REPLACE, conditional compilation and source formats: the programs of `design/cases/copy-replace.tsv`, each with the page it
//! rests on, run with `run`. All of it is done before run, compiled programs and Java part. Those of `design/cases/mf-oldcopy.tsv`, `OLC-`,
//! of `design/cases/procobol-copybooks.tsv`, `PHC-`, and those about the platform, `MIF-049` to `MIF-084`, also compiled and in Java, as
//! [`ALSO_IN_EACH_WAY`]; a row with several programs has a letter behind its number for each.
//!
//! `source_cases.json` has for each row its files (`a.cbl` is the program), what it shows, or for a program which has to be refused
//! what is told, `told` and further texts in `also`; both for a message which does not stop it. `java`: the words with which the translation
//! refuses what it does not do yet; `shows_in_java`: what it shows there, if that differs; `graph`: the operands of its DISPLAY statements in the graph. A row whose state is `wrong` is a known defect, `defect` in the table. It is run too: one which holds fails the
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

/// Whether all that a case says is told, `told` and the texts of `also`, and nothing of `not`.
fn is_told(case: &Value, told: &str) -> bool {
    let also = case["also"].as_array().into_iter().flatten().map(|a| a.as_str().unwrap());
    let mut not = case["not"].as_array().into_iter().flatten().map(|a| a.as_str().unwrap());
    case["told"].as_str().into_iter().chain(also).all(|t| told.contains(t)) && !not.any(|t| told.contains(t))
}

/// Whether the row is of a table whose programs also run compiled and in Java, and are checked.
fn is_of_old_copy(id: &str) -> bool {
    id.starts_with("OLC-") || id.starts_with("PHC-")
}

/// The rows about statements behind each other on a line which also run compiled and in Java.
const ALSO_IN_EACH_WAY: [&str; 4] = ["RPL-059", "RPL-060", "RPL-069", "RPL-070"];

/// Whether the row is about a condition on the platform, which Micro Focus defines `__unix` or `__windows` by.
fn is_of_platform(id: &str) -> bool {
    ("MIF-049".."MIF-086").contains(&id)
}

/// Whether the programs of the row can have a letter behind the number: those of the rows of OLDCOPY, Pro*COBOL and the platform, and from these numbers on.
fn has_letters(id: &str) -> bool {
    let from = [("RPL-", 59), ("CPR-", 91), ("PCS-", 20)];
    is_of_old_copy(id) || is_of_platform(id) || from.iter().any(|(table, first)| id.strip_prefix(table).and_then(|n| n.get(..3)).and_then(|n| n.parse::<u32>().ok()).is_some_and(|n| n >= *first))
}

/// The output without the spaces at the end of its lines and without empty lines at its end.
fn trimmed(output: &str) -> String {
    output.trim_end().lines().map(|l| l.trim_end_matches(' ')).collect::<Vec<_>>().join("\n")
}

fn options(case: &Value) -> Vec<&str> {
    case["options"].as_array().unwrap().iter().map(|o| o.as_str().unwrap()).collect()
}

/// The description of the input for a program which was made of the case, if it has one.
fn with_input<'a>(program: &'a mut Command, folder: &Path) -> &'a mut Command {
    match folder.join("in.toml").exists() {
        true => program.env("COBALTITE_INPUT", "in.toml"),
        false => program.env_remove("COBALTITE_INPUT"),
    }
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
            o.status.code() == Some(0) && trimmed(&out) == trimmed(&lines(&case["shows"])) && is_told(case, &told)
        } else {
            o.status.code().is_some_and(|c| c != 0) && out.is_empty() && case["told"].is_string() && is_told(case, &told)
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

/// The programs of OLDCOPY, those about host variables of Pro*COBOL and COPY (GUID-0499C071), those about the platform and [`ALSO_IN_EACH_WAY`], compiled and in Java, do what the row
/// says, as with `run` in [`source_cases`]. Those with SQL statements which run get the description of the input too. What is told of a
/// program which runs, as the warning of a point, is told when it is compiled or translated, or when it runs.
#[test]
fn old_copy_compiled_and_in_java_hrcdrhcdir90() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("old-copy-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    let native = native::options();
    if let Err(why) = native {
        eprintln!("Skipped: compiled programs which run: {why}.");
    }
    let is_here = |id: &str| is_of_old_copy(id) || is_of_platform(id) || ALSO_IN_EACH_WAY.iter().any(|row| id.starts_with(row));
    let of_directive: Vec<Value> = cases().into_iter().filter(|c| is_here(text(c, "id")) && text(c, "state") == "holds").collect();
    assert!(of_directive.len() > 100, "{}", of_directive.len());
    assert!(ALSO_IN_EACH_WAY.iter().all(|row| of_directive.iter().any(|c| text(c, "id").starts_with(row))));
    let faults: Vec<Vec<String>> = parallel::each(&of_directive, || (), |_, case| {
        let folder = work.join(text(case, "id"));
        write(case, &folder);
        let shows = case["shows"].is_array();
        let command = |name: &str| {
            let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
            c.args([name, "a.cbl", "--dialect", "MF", "--preprocess", "-I", "."]).args(options(case)).current_dir(&folder).stdin(Stdio::null());
            c
        };
        let differs = |way: &str, translated: &Output, o: &Output| {
            let (out, told) = (String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
            let shown = if way == "java" && case["shows_in_java"].is_array() { &case["shows_in_java"] } else { &case["shows"] };
            let holds = match shows {
                true => o.status.code() == Some(0) && trimmed(&out) == trimmed(&lines(shown)) && is_told(case, &(String::from_utf8_lossy(&translated.stderr) + &*told)),
                false => o.status.code() == Some(1) && out.is_empty() && case["told"].is_string() && is_told(case, &told),
            };
            (!holds).then(|| format!("{} {way}: {:?}\n{out}{told}", text(case, "id"), o.status.code()))
        };
        let mut faults = Vec::new();
        if !shows || native.is_ok() {
            let made = command("compile").args(native.unwrap_or_default()).args(["-o", "made"]).output().unwrap();
            let is_made = made.status.success() && shows;
            let o = if is_made { with_input(&mut Command::new(folder.join("made")), &folder).current_dir(&folder).stdin(Stdio::null()).output().unwrap() } else { made.clone() };
            faults.extend(differs("compiled", &made, &o));
            assert!(shows || !folder.join("made").exists(), "{}: a program was made", text(case, "id"));
        }
        let java = folder.join("java");
        fs::create_dir_all(&java).unwrap();
        let translated = command("java").args(["-o", "java"]).output().unwrap();
        let mut o = translated.clone();
        let files: Vec<PathBuf> = fs::read_dir(&java).unwrap().map(|e| e.unwrap().path()).collect();
        assert!(shows || files.is_empty(), "{}: classes were made", text(case, "id"));
        if o.status.success() && shows {
            o = Command::new("javac").args(["-J-XX:TieredStopAtLevel=1", "-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", "-d", "java"]).args(&files).current_dir(&folder).output().unwrap();
            if o.status.success() {
                o = with_input(&mut Command::new("java"), &folder).args(["-XX:TieredStopAtLevel=1", "-XX:-UsePerfData", "-cp", "java", "A"]).current_dir(&folder).stdin(Stdio::null()).output().unwrap();
            }
        }
        // What Java does not do yet is refused by the translation, with these words.
        match case["java"].as_str() {
            Some(why) => {
                let told = String::from_utf8_lossy(&o.stderr);
                let holds = o.status.code() == Some(1) && files.is_empty() && told.contains(why);
                faults.extend((!holds).then(|| format!("{} java: {:?}\n{told}", text(case, "id"), o.status.code())));
            }
            None => faults.extend(differs("java", &translated, &o)),
        }
        faults
    });
    let faults: Vec<String> = faults.into_iter().flatten().collect();
    assert!(faults.is_empty(), "{} differ:\n{}", faults.len(), faults.join("\n\n"));
    let _ = fs::remove_dir_all(&work);
}

/// The rows on blocks of EXEC SQL, whose refusal the graph has among the warnings of the unit; not that of an entry.
const GRAPH_TELLS: [&str; 10] = ["PHC-102", "PHC-070", "PHC-071", "PHC-072", "PHC-073", "PHC-074a", "PHC-075", "PHC-120", "PHC-122", "PHC-125b"];

/// `check` and `lint` of the programs of OLDCOPY find nothing wrong where the program runs, and tell what refuses the others: a point
/// as a warning. The graph has the refusals of a point among the warnings of the unit, and nothing of OLDCOPY for the others.
#[test]
fn old_copy_in_check_lint_and_the_graph_hrcdrhcdir90() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("old-copy-checked-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    let of_directive: Vec<Value> = cases().into_iter().filter(|c| is_of_old_copy(text(c, "id")) && text(c, "state") == "holds").collect();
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
        // lint has no --unspecified.
        for command in ["check", "lint"].into_iter().filter(|c| *c == "check" || !options.contains(&"--unspecified")) {
            let o = cobaltite(&[&[command, "a.cbl", "--dialect", "MF", "--preprocess", "-I", "."], &options[..]].concat());
            let told = String::from_utf8_lossy(&o.stdout) + String::from_utf8_lossy(&o.stderr);
            // What `run` alone says of a COPY left in the text has other words here.
            let holds = match case["told"].as_str() {
                Some(t) if t.starts_with("something is missing here") => told.contains("Missing copybook MISSING"),
                Some(t) if id.starts_with("OLC-057") => told.contains(t) && told.contains(": warning: not supported: COPY RED with OLDCOPY"),
                Some(_) => is_told(case, &told) && (!is_of_stage || told.contains(": warning: not supported: COPY ")),
                None => is_told(case, &told) && !told.contains(": problem: ") && !told.contains(": uncertain: ") && !told.contains("with OLDCOPY"),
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
            // What Pro*COBOL does not read.
            let all = manifest["units"]["a.cbl"]["warnings"].to_string();
            let in_graph = id.starts_with("PHC-") && (all.contains("does not read") || all.contains("USR013"));
            let holds = holds && in_graph == GRAPH_TELLS.iter().any(|g| id.starts_with(g));
            faults.extend((!holds).then(|| format!("{id} analyze, {shows}: {:?} {warnings:?}\n{}", o.status.code(), String::from_utf8_lossy(&o.stderr))));
        }
        faults
    });
    let faults: Vec<String> = faults.into_iter().flatten().collect();
    assert!(faults.is_empty(), "{} differ:\n{}", faults.len(), faults.join("\n\n"));
    let _ = fs::remove_dir_all(&work);
}

/// The rows about the platform (HRLHLHCOMP0N, GUID-1A4F8633): where the program is refused for it, each command tells the refusal once and
/// nothing beside it, `check` and `lint` as uncertain with status 0, `check --for` once more for the ways, and the graph as the one warning
/// of the unit, without the note on what was read where it has both branches. Of a program which runs nothing is told.
#[test]
fn conditions_on_the_platform_in_check_lint_and_the_graph_hrlhlhcomp0n() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("platform-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    let of_platform: Vec<Value> = cases().into_iter().filter(|c| is_of_platform(text(c, "id")) && text(c, "state") == "holds").collect();
    assert!(of_platform.len() > 60, "{}", of_platform.len());
    let faults: Vec<Vec<String>> = parallel::each(&of_platform, || (), |_, case| {
        let id = text(case, "id");
        let folder = work.join(id);
        write(case, &folder);
        fs::create_dir_all(folder.join("java")).unwrap();
        let options = options(case);
        let cobaltite = |command: &[&str], more: &[&str]| Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(command).args(more).current_dir(&folder).stdin(Stdio::null()).output().unwrap();
        let ask = |command: &[&str]| cobaltite(command, &[&["a.cbl", "--dialect", "MF", "--preprocess", "-I", "."], &options[..]].concat());
        let refusal = case["told"].as_str().filter(|t| t.contains("by the platform which compiles"));
        // The missing copybook of the branch which was read is told by the preprocessing.
        let beside = usize::from(id == "MIF-080b");
        // Where both branches make a second unit side by side, the graph has it and tells of it.
        let beside_in_graph = beside + usize::from(["MIF-081c", "MIF-081d"].contains(&id));
        // A block on the platform without its end is wrong for both reasons; the parser stops a run at the first.
        let is_both = id == "MIF-083b";
        let mut faults = Vec::new();
        let mut hold = |what: &str, holds: bool, o: &Output| {
            let told = String::from_utf8_lossy(&o.stdout) + String::from_utf8_lossy(&o.stderr);
            faults.extend((!holds).then(|| format!("{id} {what}: {:?}\n{told}", o.status.code())));
        };
        let told_in = |o: &Output| -> Vec<String> {
            let all = String::from_utf8_lossy(&o.stdout).into_owned() + &String::from_utf8_lossy(&o.stderr);
            all.lines().filter(|l| [": not supported", ": warning: ", ": error: ", ": problem: ", ": uncertain: ", ": preprocessing: "].iter().any(|k| l.contains(k))).map(String::from).collect()
        };
        for command in [&["run"][..], &["compile", "-o", "made"], &["java", "-o", "java"], &["check"], &["lint"]] {
            let is_checked = matches!(command[0], "check" | "lint");
            let o = if refusal.is_some() || is_checked { ask(command) } else { continue };
            let told = told_in(&o);
            let holds = match refusal {
                Some(words) => told.iter().filter(|l| l.contains(words)).count() == 1 && told.len() == 1 + beside && o.status.code() == Some(i32::from(!is_checked)),
                // Another refusal, told in its own words.
                None if is_both && is_checked => told.len() == 2 && told.iter().any(|l| l.contains(text(case, "told"))) && told.iter().any(|l| l.contains("by the platform which compiles")),
                None if case["told"].is_string() => is_told(case, &told.join("\n")),
                None => told.is_empty() && o.status.code() == Some(0),
            };
            hold(command[0], holds, &o);
        }
        if let Some(words) = refusal {
            let o = ask(&["check", "--json", "--for", "run,compile,java"]);
            let document: Value = serde_json::from_slice(&o.stdout).unwrap_or_default();
            let found: Vec<&Value> = document["diagnostics"].as_array().into_iter().flatten().filter(|d| d["text"].as_str().is_some_and(|t| t.contains(words))).collect();
            let ids: BTreeSet<&str> = found.iter().filter_map(|d| d["id"].as_str()).collect();
            let is_placed = found.iter().all(|d| d["position"]["line"].is_u64() && d["position"]["column"] == 8);
            let holds = found.len() == 2 && is_placed && ids == BTreeSet::from(["check.unsupported.feature", "run.program.not-executable"]);
            let by_all = found.iter().any(|d| d["refused_by"] == serde_json::json!(["run", "compile", "java"]));
            hold("check --for", holds && by_all && o.status.code() == Some(1), &o);
        }
        if options.is_empty() {
            fs::write(folder.join("cobaltite.toml"), "[project]\nname = \"p\"\nsources = [\".\"]\n\n[source]\nformat = \"fixed\"\ndialect = \"mf\"\n").unwrap();
            let out = work.join(format!("graph-{id}"));
            let o = cobaltite(&["analyze", "--project", ".", "--compress", "none", "-o", out.to_str().unwrap()], &[]);
            let manifest: Value = fs::read_to_string(out.join("manifest.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
            let warnings = manifest["units"]["a.cbl"]["warnings"].as_array().cloned().unwrap_or_default();
            let of_condition: Vec<&Value> = warnings.iter().filter(|w| w["id"] == "check.unsupported.feature").collect();
            let holds = match (refusal, &of_condition[..]) {
                (Some(words), [one]) => {
                    let (words, note) = words.split_once("; read as on ").unwrap();
                    // Only where the text of both branches does not parse the graph has that of one platform.
                    let is_of_one = ["MIF-082", "MIF-084c"].contains(&id);
                    let told = one["text"].as_str().unwrap();
                    told.contains(words) && told.contains("; read as on ") == is_of_one && (!is_of_one || told.ends_with(note)) && one["position"]["end_line"].is_u64() && warnings.len() == 1 + beside_in_graph
                }
                (None, []) => !is_both,
                (None, [_]) => is_both,
                _ => false,
            };
            hold(&format!("analyze {warnings:?}"), holds && (o.status.success() || refusal.is_none()), &o);
            if let Some(shown) = case["graph"].as_array() {
                let graph = fs::read_to_string(out.join("graph.ndjson")).unwrap_or_default();
                let mut statements: Vec<String> = graph.lines().filter_map(|l| serde_json::from_str::<Value>(l).ok()).filter(|v| v["labels"][0] == "Statement").filter_map(|v| v["properties"]["text"].as_str().and_then(|t| t.strip_prefix("DISPLAY ")).map(|t| t.trim_matches('"').to_string())).collect();
                statements.sort();
                // The one of a copybook or an item is no literal of the case.
                statements.retain(|s| s != "X");
                hold(&format!("graph {statements:?}"), statements.iter().map(String::as_str).eq(shown.iter().map(|s| s.as_str().unwrap())), &o);
            }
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
    for l in table("copy-replace.tsv").lines().skip(1).chain(table("mf-oldcopy.tsv").lines().skip(1)).chain(table("procobol-copybooks.tsv").lines().skip(1)) {
        let r: Vec<&str> = l.split('\t').collect();
        let is_here = r[8] != "unsettled" && r[4] != "n/a" && !r[7].starts_with("apps/cobaltite-cli/tests/conditions.rs::") && (!has_letters(r[0]) || is_of_platform(r[0]) || r[7].contains("source_cases.rs::source_cases"));
        if is_here {
            assert!(rows.insert((r[0].to_string(), r[8] == "defect")), "{} twice", r[0]);
        }
    }
    let row_of = |id: &str| if has_letters(id) { id.trim_end_matches(|c: char| c.is_ascii_lowercase()).to_string() } else { id.to_string() };
    let ids: Vec<String> = cases().iter().map(|c| text(c, "id").to_string()).collect();
    assert_eq!(ids.iter().collect::<BTreeSet<_>>().len(), ids.len());
    let programs: BTreeSet<(String, bool)> = cases().iter().map(|c| (row_of(text(c, "id")), text(c, "state") == "wrong")).collect();
    assert_eq!(programs, rows);
}

/// The words of the refusal are told once by each command, and by `check --json --for` once by the check and once for all the ways
/// which refuse the program (`refused_by`): the rows PHC- about it (GUID-0499C071).
///
/// Of the rows on blocks and on REPLACE all which are refused.
#[test]
fn a_host_variable_partly_in_a_copybook_is_told_once_guid_0499c071() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("told-once-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    let is_refused = |c: &Value| c["told"].as_str().is_some_and(|t| t.contains("does not read") || (text(c, "id") >= "PHC-070" && text(c, "id") < "PHC-090" || ["PHC-102a", "PHC-102c", "PHC-106a", "PHC-106b", "PHC-109a", "PHC-109b", "PHC-120a", "PHC-122a", "PHC-122b", "PHC-125b", "PHC-125c"].contains(&text(c, "id"))) && !c["shows"].is_array());
    let refused: Vec<Value> = cases().into_iter().filter(|c| text(c, "id").starts_with("PHC-") && is_refused(c)).collect();
    assert!(refused.len() > 80, "{}", refused.len());
    let faults: Vec<Vec<String>> = parallel::each(&refused, || (), |_, case| {
        let folder = work.join(text(case, "id"));
        write(case, &folder);
        fs::create_dir_all(folder.join("java")).unwrap();
        let has_level = options(case).contains(&"--unspecified");
        let commands: [(&[&str], usize); 6] = [(&["run"], 1), (&["compile", "-o", "made"], 1), (&["java", "-o", "java"], 1), (&["check"], 1), (&["lint"], 1), (&["check", "--json", "--for", "run,compile,java"], 2)];
        let wrong = |(command, wanted): &(&[&str], usize)| {
            let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(*command).args(["a.cbl", "--dialect", "MF", "--preprocess", "-I", "."]).args(options(case)).current_dir(&folder).stdin(Stdio::null()).output().unwrap();
            let told = String::from_utf8_lossy(&o.stdout).into_owned() + &String::from_utf8_lossy(&o.stderr);
            // A point is one diagnostic there, with its code. `:G.P` names two items, and both are told.
            let is_point = ["USQ140", "USQ141", "USR013"].iter().any(|p| told.contains(&format!("\"id\":\"{p}\"")));
            let wanted = if is_point { &1 } else { wanted };
            let names = if text(case, "id") == "PHC-011i" { 2 } else { 1 };
            let times = told.matches(text(case, "told")).count();
            let is_of_all = !command.contains(&"--for") || told.contains("\"refused_by\":[\"run\",\"compile\",\"java\"]");
            (times != *wanted * names || !is_of_all).then(|| format!("{} {command:?}: {times} times\n{told}", text(case, "id")))
        };
        // lint has no --unspecified.
        commands.iter().filter(|(c, _)| c[0] != "lint" || !has_level).filter_map(wrong).collect()
    });
    let faults: Vec<String> = faults.into_iter().flatten().collect();
    assert!(faults.is_empty(), "{} differ:\n{}", faults.len(), faults.join("\n\n"));
    let _ = fs::remove_dir_all(&work);
}

/// The first of `files` is a program of Pro*COBOL with this class: `run`, `compile` and `java` refuse it with the words `refused` and write
/// nothing, and `check` and `lint` tell them; or it shows SMITH in each way, and nothing is told.
fn in_each_way(folder: &Path, name: &str, class: &str, files: &[(&str, &str)], refused: Option<&str>) {
    in_each_way_with(folder, name, class, files, refused.map(|r| (r, r)), &["--dialect", "MF", "--preprocess", "-I", ".", "--sql", "oracle"]);
}

/// The same with these options, and with other words of `check` and `lint`: `refused` has those of the ways which run it and theirs.
fn in_each_way_with(folder: &Path, name: &str, class: &str, files: &[(&str, &str)], refused: Option<(&str, &str)>, options: &[&str]) {
    let runs = refused.is_none();
    let native = native::options();
    if let Err(why) = native {
        eprintln!("Skipped: compiled programs which run: {why}.");
    }
    fs::create_dir_all(folder.join("java")).unwrap();
    for (file, text) in files {
        fs::write(folder.join(file), text).unwrap();
    }
    let ask = |command: &[&str]| Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(command).arg(files[0].0).args(options).current_dir(folder).stdin(Stdio::null()).output().unwrap();
    let told = |o: &Output| String::from_utf8_lossy(&o.stdout).into_owned() + &String::from_utf8_lossy(&o.stderr);
    // The page has the files without their folder.
    let here = format!("{}{}", fs::canonicalize(folder).unwrap().display(), std::path::MAIN_SEPARATOR);
    let says = |o: &Output, text: &str| told(o).replace(&here, "").contains(text);
    let is_told = |o: &Output| refused.is_some_and(|(t, _)| says(o, t));
    let mut ways = vec![("run", ask(&["run", "--input", "in.toml"]))];
    if !runs || native.is_ok() {
        let given: Vec<&str> = native.unwrap_or_default().iter().map(String::as_str).collect();
        let made = ask(&[&["compile", "-o", "made"], &given[..]].concat());
        let is_made = runs && made.status.success();
        ways.push(("compiled", if is_made { with_input(&mut Command::new(folder.join("made")), folder).current_dir(folder).stdin(Stdio::null()).output().unwrap() } else { made }));
    }
    let mut o = ask(&["java", "-o", "java"]);
    let classes: Vec<PathBuf> = fs::read_dir(folder.join("java")).unwrap().map(|e| e.unwrap().path()).collect();
    if runs && o.status.success() {
        o = Command::new("javac").args(["-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", "-d", "java"]).args(&classes).current_dir(folder).output().unwrap();
        if o.status.success() {
            o = with_input(&mut Command::new("java"), folder).args(["-XX:-UsePerfData", "-cp", "java", class]).current_dir(folder).stdin(Stdio::null()).output().unwrap();
        }
    }
    ways.push(("java", o));
    for (way, o) in &ways {
        let holds = match runs {
            true => o.status.success() && trimmed(&String::from_utf8_lossy(&o.stdout)) == "SMITH",
            false => o.status.code() == Some(1) && o.stdout.is_empty() && is_told(o),
        };
        assert!(holds, "{name} {way}: {:?} {}", o.status.code(), told(o));
    }
    assert!(runs || classes.is_empty() && !folder.join("made").exists(), "{name}: something was written");
    for command in ["check", "lint"] {
        let o = ask(&[command]);
        assert!(refused.map_or(!told(&o).contains("not supported") && !told(&o).contains("was not read"), |(_, t)| says(&o, t)), "{name} {command}: {}", told(&o));
    }
}

/// docs/using/input/procobol-options.md, "A block of which only a part is of a COPY", in each language: its program is refused with the
/// words of the page (GUID-0499C071) by each command which it names; with the block in the program, and with the member, it runs.
#[test]
fn the_guide_of_blocks_in_replacing_guid_0499c071() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("block-in-replacing-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    let pages = [
        include_str!("../../../docs/using/input/procobol-options.md"),
        include_str!("../../../docs/zh/using/input/procobol-options.md"),
        include_str!("../../../docs/ja/using/input/procobol-options.md"),
    ];
    let blocks = |page: &str| -> Vec<String> {
        let page = page.replace('\r', "");
        let part = page.split_once("<a id=\"procobol-exec-sql-in-replacing\"></a>").unwrap().1.split_once("\n| ").unwrap().0;
        part.split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1.to_string()).collect()
    };
    let shown = blocks(pages[0]);
    assert!(pages.iter().all(|p| blocks(p) == shown), "the pages have other examples");
    let [program, copybook, refused, block, include] = &shown[..] else { panic!("{shown:?}") };
    let copy = "           COPY STEP REPLACING ==ACTION== BY\n           ==EXEC SQL SELECT A INTO :AMOUNT FROM ORDERS END-EXEC==.\n";
    assert!(program.contains(copy));
    for (name, source, runs) in [("refused", program.clone(), false), ("whole", program.replace(copy, block), true), ("member", program.replace(copy, include), true)] {
        let files = [("TOTAL.cbl", source.as_str()), ("STEP.cpy", copybook), ("GETSUM.cpy", block), ("in.toml", "format = 1\n[[sql]]\nstatement = \"SELECT A ...\"\nrows = [[\"SMITH\"]]\n")];
        in_each_way(&work.join(name), name, "Total", &files, (!runs).then_some(refused.trim_end()));
    }
    let _ = fs::remove_dir_all(&work);
}

/// The rule does not depend on the dialect (GUID-0499C071): PHC-087. Db2 is not concerned, nor is EXEC CICS:
/// PHC-088.
#[test]
fn blocks_and_entries_in_each_dialect_guid_0499c071() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("blocks-dialects-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    let all = cases();
    let asked = |command: &str, id: &str, dialect: Option<&str>, sql: &str| {
        let case = all.iter().find(|c| text(c, "id") == id).unwrap();
        let folder = work.join(format!("{command}-{id}-{}-{sql}", dialect.unwrap_or("none")));
        write(case, &folder);
        fs::write(folder.join("in.toml"), "format = 1\n[[sql]]\nstatement = \"SELECT N ...\"\nrows = [[\"world\"]]\n").unwrap();
        let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        c.args([command, "a.cbl", "--preprocess", "-I", ".", "--sql", sql]).current_dir(&folder).stdin(Stdio::null());
        if command == "run" {
            c.args(["--input", "in.toml"]);
        }
        if let Some(d) = dialect {
            c.args(["--dialect", d]);
        }
        let o = c.output().unwrap();
        (case, o)
    };
    for dialect in [None, Some("MF"), Some("IBM"), Some("GC")] {
        for id in ["PHC-070a", "PHC-072a", "PHC-076a"] {
            let (case, o) = asked("run", id, dialect, "oracle");
            let told = String::from_utf8_lossy(&o.stderr);
            assert!(o.status.code() == Some(1) && o.stdout.is_empty() && is_told(case, &told), "{id} {dialect:?}: {:?} {told}", o.status.code());
        }
    }
    let (_, o) = asked("run", "PHC-070a", Some("IBM"), "db2");
    assert!(o.status.success() && trimmed(&String::from_utf8_lossy(&o.stdout)) == "world", "{}", String::from_utf8_lossy(&o.stderr));
    // The same program with a block of CICS.
    let case = all.iter().find(|c| text(c, "id") == "PHC-070a").unwrap();
    let folder = work.join("cics");
    write(case, &folder);
    let source = fs::read_to_string(folder.join("a.cbl")).unwrap();
    let block = "==EXEC SQL SELECT N INTO :P FROM T END-EXEC==";
    assert!(source.contains(block));
    fs::write(folder.join("a.cbl"), source.replace(block, "==EXEC CICS RETURN END-EXEC==")).unwrap();
    for command in ["check", "lint", "run"] {
        let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args([command, "a.cbl", "--dialect", "MF", "--preprocess", "-I", ".", "--sql", "oracle"]).current_dir(&folder).stdin(Stdio::null()).output().unwrap();
        let told = String::from_utf8_lossy(&o.stdout).into_owned() + &String::from_utf8_lossy(&o.stderr);
        assert!(!told.contains("does not read") && !told.contains("USR013"), "cics {command}: {told}");
    }
    let _ = fs::remove_dir_all(&work);
}

/// COPY and REPLACE are words of the block, not statements (PHC-105): in EXEC CICS, EXEC DLI and PL/SQL with each dialect, and LOB COPY
/// (Programmer's Guide 26, 13.4.4; 10.2, 13-9) in a project, whose graph has no missing copybook.
#[test]
fn words_of_blocks_are_no_statements_13_4_4() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("words-of-blocks-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    let head = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. A.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n           EXEC SQL INCLUDE SQLCA END-EXEC.\n       01 P PIC X(5).\n       PROCEDURE DIVISION.\n";
    let cobaltite = |folder: &Path, arguments: &[&str]| Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(arguments).current_dir(folder).stdin(Stdio::null()).output().unwrap();
    let blocks = [
        ("cics", "           EXEC CICS FROB COPY T2 END-EXEC\n"),
        ("dli", "           EXEC DLI REPLACE SEGMENT(X) FROM(P) END-EXEC\n"),
        ("plsql", "           EXEC SQL EXECUTE BEGIN\n           COPY (:P); END; END-EXEC\n"),
    ];
    for (name, block) in blocks {
        for dialect in ["MF", "IBM", "GC"] {
            let folder = work.join(format!("{name}-{dialect}"));
            fs::create_dir_all(&folder).unwrap();
            // The statement behind it is done.
            fs::write(folder.join("a.cbl"), format!("{head}{block}           COPY SHOW.\n           GOBACK.\n")).unwrap();
            fs::write(folder.join("SHOW.cpy"), "           DISPLAY NOWHERE.\n").unwrap();
            let o = cobaltite(&folder, &["check", "a.cbl", "--dialect", dialect, "--preprocess", "-I", ".", "--sql", "oracle"]);
            let told = String::from_utf8_lossy(&o.stdout).into_owned() + &String::from_utf8_lossy(&o.stderr);
            assert!(!told.contains("preprocessing") && told.contains("NOWHERE is not defined"), "{name} {dialect}: {told}");
        }
    }
    let case = cases().into_iter().find(|c| text(c, "id") == "PHC-100a").unwrap();
    let folder = work.join("project");
    write(&case, &folder);
    fs::write(folder.join("cobaltite.toml"), "[project]\nname = \"p\"\nsources = [\".\"]\n\n[source]\nformat = \"fixed\"\ndialect = \"mf\"\nsql = \"oracle\"\n").unwrap();
    let o = cobaltite(&folder, &["analyze", "--project", ".", "--compress", "none", "-o", "../graph"]);
    let manifest = fs::read_to_string(work.join("graph/manifest.json")).unwrap();
    assert!(o.status.success() && !manifest.contains("Missing copybook") && !manifest.contains("Could not parse"), "{manifest}");
    let _ = fs::remove_dir_all(&work);
}

/// PHC-120: a copybook with a whole block of LOB COPY (Programmer's Guide 26, 13.4.4), checked alone: nothing is told, as the block can be
/// read alone (docs/using/source-units.md), and COPY is a word of it.
#[test]
fn a_copybook_with_lob_copy_alone_13_4_4() {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("lob-copy-alone-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    write(&cases().into_iter().find(|c| text(c, "id") == "PHC-120b").unwrap(), &folder);
    for command in [&["check"][..], &["check", "--json"], &["lint"]] {
        let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(command).args(["--dialect", "MF", "--sql", "oracle", "--preprocess", "LOBS.cpy"]).current_dir(&folder).stdin(Stdio::null()).output().unwrap();
        let (out, err) = (String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
        assert!(o.status.code() == Some(0) && err.is_empty(), "{command:?}: {:?} {out}{err}", o.status.code());
        match command.contains(&"--json") {
            true => assert_eq!(serde_json::from_str::<Value>(&out).unwrap()["diagnostics"], serde_json::json!([]), "{out}"),
            false => assert_eq!(out, "", "{command:?}"),
        }
    }
    let _ = fs::remove_dir_all(&folder);
}

/// Without --preprocess (PHC-108): a COPY statement in a block stops the program with each precompiler, by the page of Pro*COBOL
/// (GUID-0499C071) and of Db2 (SC27-8845-02, p. 289), and else as missing, also in a block of CICS or DL/I; check and lint tell that it was not
/// read. COPY as a word or in a comment of SQL (Programmer's Guide 19, 2.2.6) runs in each way, with exactly its statement.
#[test]
fn copy_in_a_block_without_preprocessing_guid_0499c071() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("block-not-read-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    let oracle = "a.cbl: line 10 with COPY TAB. in it, which Pro*COBOL does not read";
    let missing = "something is missing here: COPY TAB. (its text is not in the program";
    for (sql, status, refused) in [("oracle", "       01 SQLSTATE PIC X(5).\n", oracle), ("openesql", "", missing), ("db2", "", "not supported: COPY TAB. in the block of EXEC SQL at a.cbl: line 9")] {
        let select = |text: &str| format!("           EXEC SQL SELECT N INTO :P FROM{text}\n           END-EXEC.\n");
        let mut blocks = vec![
            ("statement", select("\n           COPY TAB."), Some(refused)),
            ("word", select(" COPY WHERE K = 1"), None),
            ("comment", select(" T -- copy TAB."), None),
        ];
        if sql == "openesql" {
            blocks.push(("cics", "           EXEC CICS RETURN COPY TAB. END-EXEC.\n".to_string(), Some(missing)));
            blocks.push(("dli", "           EXEC DLI TERM COPY TAB. END-EXEC.\n".to_string(), Some(missing)));
        }
        for (name, block, refused) in blocks {
            let source = format!(
                "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. A.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n           EXEC SQL BEGIN DECLARE SECTION END-EXEC.\n{status}       01 P PIC X(5).\n           \
                 EXEC SQL END DECLARE SECTION END-EXEC.\n       PROCEDURE DIVISION.\n{block}           DISPLAY P.\n           GOBACK.\n"
            );
            let sent = if name == "word" { "COPY WHERE K = 1" } else { "T" };
            let input = format!("format = 1\n[[sql]]\nstatement = \"SELECT N INTO :P FROM {sent}\"\nrows = [[\"SMITH\"]]\n");
            let mut how = vec!["--dialect", "MF", "--sql", sql];
            if sql == "oracle" {
                how.extend(["--precompiler-option", "MODE=ANSI"]);
            }
            let files = [("a.cbl", source.as_str()), ("TAB.cpy", "           T\n"), ("in.toml", input.as_str())];
            in_each_way_with(&work.join(format!("{sql}-{name}")), name, "A", &files, refused.map(|r| (r, "COPY TAB. in line ")), &how);
        }
    }
    let _ = fs::remove_dir_all(&work);
}

/// PHC-127 (ours: a message tells the place of what it names; HRLHLHCOMP02): a COPY in a block which begins lines before it is told at its own line and column, by
/// check, lint, analyze, run, compile and java, without --preprocess and with a copybook which is missing.
#[test]
fn a_copy_in_a_block_is_told_at_its_own_line_hrlhlhcomp02() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("line-in-block-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    for (name, begins) in [("sql", "EXEC SQL SELECT N INTO :P"), ("cics", "EXEC CICS RETURN"), ("dli", "EXEC DLI TERM")] {
        let source = format!(
            "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. A.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 P PIC X(5).\n       PROCEDURE DIVISION.\n           {begins}\n{}\n             COPY TAB.\n           \
             END-EXEC.\n           GOBACK.\n",
            if name == "sql" { "             FROM" } else { "" }
        );
        for preprocess in [&[][..], &["--preprocess"]] {
            let folder = work.join(format!("{name}-{}", preprocess.len()));
            fs::create_dir_all(folder.join("java")).unwrap();
            fs::write(folder.join("a.cbl"), &source).unwrap();
            let ask = |command: &[&str]| {
                let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(command).args(["--dialect", "MF", "--sql", "openesql"]).args(preprocess).arg("a.cbl").current_dir(&folder).stdin(Stdio::null()).output().unwrap();
                (o.status.code(), String::from_utf8_lossy(&o.stdout).into_owned() + &String::from_utf8_lossy(&o.stderr))
            };
            for command in [&["run"][..], &["compile", "-o", "made"], &["java", "-o", "java"]] {
                let (status, told) = ask(command);
                assert!(status == Some(1) && told.contains("a.cbl:9:14: something is missing here: COPY TAB. (") && !told.contains("a.cbl:7:"), "{name} {preprocess:?} {command:?}: {status:?} {told}");
            }
            assert!(!folder.join("made").exists() && fs::read_dir(folder.join("java")).unwrap().next().is_none(), "{name}: something was written");
            // The column of the warning is told by analyze.
            if preprocess.is_empty() {
                fs::write(folder.join("cobaltite.toml"), "[project]\nname = \"p\"\nsources = [\".\"]\n\n[source]\nformat = \"fixed\"\ndialect = \"mf\"\nsql = \"openesql\"\n\n[copybooks]\nexpand = false\n").unwrap();
                let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["analyze", "--project", ".", "-o", "graph"]).current_dir(&folder).output().unwrap();
                let told = String::from_utf8_lossy(&o.stdout).into_owned() + &String::from_utf8_lossy(&o.stderr);
                assert!(o.status.success() && told.contains("a.cbl:9:14: warning: COPY TAB. in line 9 was not read"), "{name} analyze: {:?} {told}", o.status);
            }
            for command in ["check", "lint"].iter().filter(|_| preprocess.is_empty()) {
                let (status, told) = ask(&[command]);
                // lint ends with 1 for its own warnings, as SQL005 (docs/using/lint.md, "Exit code").
                assert!((command == &"lint" || status == Some(0)) && told.contains("COPY TAB. in line 9 was not read"), "{name} {command}: {status:?} {told}");
            }
        }
    }
    let _ = fs::remove_dir_all(&work);
}

/// docs/using/input/procobol-options.md, "A host variable whose entry is only partly in a copybook", in each language: its program is
/// refused with the words of the page (GUID-0499C071), by each command which it names, and nothing is written; with the entry in the
/// program, and with the member in its place, it runs in each way.
#[test]
fn the_guide_of_entries_partly_in_a_copybook_guid_0499c071() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("partly-in-copy-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    let pages = [
        include_str!("../../../docs/using/input/procobol-options.md"),
        include_str!("../../../docs/zh/using/input/procobol-options.md"),
        include_str!("../../../docs/ja/using/input/procobol-options.md"),
    ];
    let blocks = |page: &str| -> Vec<String> {
        let page = page.replace('\r', "");
        let part = page.split_once("<a id=\"procobol-host-partly-in-copy\"></a>").unwrap().1.split_once("\n| ").unwrap().0;
        part.split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1.to_string()).collect()
    };
    let shown = blocks(pages[0]);
    assert!(pages.iter().all(|p| blocks(p) == shown), "the pages have other examples");
    let [program, copybook, refused, entry, include] = &shown[..] else { panic!("{shown:?}") };
    let partly = "       01 CUST-NAME COPY NAMEPIC.\n";
    assert!(program.contains(partly));
    for (name, source, runs) in [("refused", program.clone(), false), ("whole", program.replace(partly, entry), true), ("member", program.replace(partly, include), true)] {
        let files = [("CUST.cbl", source.as_str()), ("NAMEPIC.cpy", copybook), ("CUSTNAME.cpy", entry), ("in.toml", "format = 1\n[[sql]]\nstatement = \"SELECT NAME ...\"\nrows = [[\"SMITH\"]]\n")];
        in_each_way(&work.join(name), name, "Cust", &files, (!runs).then_some(refused.trim_end()));
    }
    // The point USQ140, by the settings of each page: its `[unspecified]` in a project, and its option.
    for (n, page) in pages.iter().enumerate() {
        let page = page.replace('\r', "").replace("\n  ", "\n");
        let settings = page.split("```toml\n").map(|t| t.split("```").next().unwrap()).find(|t| t.contains("USQ140")).unwrap().to_string();
        assert!(page.contains("--unspecified USQ140=unguaranteed") && page.contains("`01 P PIC X(5) COPY VAL.`"));
        let folder = work.join(format!("point-{n}"));
        fs::create_dir_all(&folder).unwrap();
        let program = program.replace(partly, "       01 CUST-NAME PIC X(5) COPY VAL.\n");
        let project = "[project]\nname = \"p\"\nsources = [\".\"]\n\n[source]\nformat = \"fixed\"\ndialect = \"mf\"\nsql = \"oracle\"\n\n";
        for (file, text) in [("CUST.cbl", program.as_str()), ("VAL.cpy", "           VALUE \"hello\".\n"), ("in.toml", "format = 1\n[[sql]]\nstatement = \"SELECT NAME ...\"\nrows = [[\"SMITH\"]]\n")] {
            fs::write(folder.join(file), text).unwrap();
        }
        let ask = |more: &[&str]| Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["run", "--input", "in.toml"]).args(more).arg("CUST.cbl").current_dir(&folder).stdin(Stdio::null()).output().unwrap();
        let option = ["--dialect", "MF", "--preprocess", "-I", ".", "--sql", "oracle", "--unspecified", "USQ140=unguaranteed"];
        for (settings, more, runs) in [(String::new(), &["--project", "."][..], false), (settings, &["--project", "."], true), (String::new(), &option, true)] {
            fs::write(folder.join("cobaltite.toml"), format!("{project}{settings}")).unwrap();
            let o = ask(more);
            let (out, told) = (String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
            assert!(o.status.success() == runs && trimmed(&out) == if runs { "SMITH" } else { "" } && told.contains("USQ140"), "page {n} {settings}: {out}{told}");
        }
    }
    let _ = fs::remove_dir_all(&work);
}

/// The files of a case, and a command on its program.
fn told_of(folder: &Path, case: &Value, command: &[&str]) -> (Option<i32>, String) {
    write(case, folder);
    fs::create_dir_all(folder.join("java")).unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(command).args(["a.cbl", "--dialect", "MF", "--preprocess", "-I", "."]).args(options(case)).current_dir(folder).stdin(Stdio::null()).output().unwrap();
    (o.status.code(), String::from_utf8_lossy(&o.stdout).into_owned() + &String::from_utf8_lossy(&o.stderr))
}

const EACH_COMMAND: [&[&str]; 5] = [&["run"], &["compile", "-o", "made"], &["java", "-o", "java"], &["check"], &["lint"]];

/// PHC-090 (GUID-0499C071; bfc1742953038379): of a CONSTANT whose entry is partly in a copybook and which a statement sets each command tells both, each
/// once; where it is only read nothing is told of CONSTANT.
#[test]
fn a_constant_partly_in_a_copybook_is_told_for_both_guid_0499c071_bfc1742953038379() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("constant-partly-{}", std::process::id()));
    let of = |id: &str| cases().into_iter().find(|c| text(c, "id") == id).unwrap();
    for command in EACH_COMMAND {
        let (status, told) = told_of(&work.join("both"), &of("PHC-090a"), command);
        let times = ["K cannot be given a value, as it is described with CONSTANT", "whose entry is partly in the COPY at "].map(|t| told.matches(t).count());
        assert!(status == Some(1) && times == [1, 1], "{command:?}: {told}");
        let (_, told) = told_of(&work.join("read"), &of("PHC-090b"), command);
        assert!(!told.contains("CONSTANT"), "{command:?}: {told}");
    }
    fs::remove_dir_all(&work).unwrap();
}

/// PHC-092 (GUID-0499C071): a copybook which is not there is told, and not that Pro*COBOL reads a part of the entry only.
#[test]
fn a_missing_copybook_is_no_entry_partly_in_it_guid_0499c071() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("missing-partly-{}", std::process::id()));
    let case = cases().into_iter().find(|c| text(c, "id") == "PHC-092").unwrap();
    for command in EACH_COMMAND {
        let (_, told) = told_of(&work, &case, command);
        assert!(told.contains("MISSING") && !told.contains("USQ140") && !told.contains("partly in the COPY") && !told.contains("does not read"), "{command:?}: {told}");
        assert!(!work.join("made").exists() && fs::read_dir(work.join("java")).unwrap().next().is_none(), "{command:?}");
    }
    fs::remove_dir_all(&work).unwrap();
}

/// PHC-093 (ELF1742952514882 of Enterprise Developer 11.0; GUID-0499C071): the SQLDA of DESCRIBE from a copybook of COPY, with and without a colon.
#[test]
fn an_sqlda_from_a_copybook_with_and_without_a_colon_elf1742952514882_guid_0499c071() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("sqlda-of-copy-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    let copybook = "           .\n           05 SQLDAID PIC X(8).\n           05 SQLDABC PIC S9(9) COMP-5.\n           05 SQLN PIC S9(4) COMP-5.\n           05 SQLD PIC S9(4) COMP-5.\n           05 SQLVAR OCCURS 0 TO 9 DEPENDING ON SQLN.\n              10 SQLTYPE PIC S9(4) COMP-5.\n              10 SQLLEN PIC S9(4) COMP-5.\n              10 SQLDATA POINTER.\n              10 SQLIND POINTER.\n              10 SQLNAME.\n                 49 SQLNAMEL PIC S9(4) COMP-5.\n                 49 SQLNAMEC PIC X(30).\n";
    let source = |name: &str| format!("      $SET P64\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. A.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n           EXEC SQL INCLUDE SQLCA END-EXEC.\n       01 Q PIC X(30) VALUE \"SELECT N FROM T\".\n       01 DA COPY SQLDAV.\n       PROCEDURE DIVISION.\n           MOVE 3 TO SQLN.\n           EXEC SQL PREPARE S FROM :Q END-EXEC.\n           EXEC SQL DESCRIBE S INTO {name} END-EXEC.\n           IF SQLD = 1 DISPLAY \"ONE\" END-IF.\n           GOBACK.\n");
    let description = "format = 1\nother-sql = { sqlcode = 0 }\n[[sql]]\nstatement = \"SELECT N FROM T\"\ncolumns = [{ name = 'N', type = 496, length = 4 }]\nrepeat = true\n";
    let native = native::options();
    let mut wrong = Vec::new();
    for sql in ["db2", "openesql", "oracle"] {
        for name in ["DA", ":DA", "DX"] {
            let folder = work.join(format!("{sql}-{}", name.replace(':', "colon-")));
            fs::create_dir_all(folder.join("java")).unwrap();
            for (file, text) in [("a.cbl", source(name)), ("SQLDAV.cpy", copybook.to_string()), ("in.toml", description.to_string()), ("unix-mf.toml", "format = 1\nname = 'unix-mf'\nextends = ['MF']\nplatform = 'unix'\n".to_string()), ("cobaltite.toml", format!("[project]\nname = \"p\"\nsources = [\".\"]\n\n[source]\nformat = \"fixed\"\ndialect = \"mf\"\nsql = \"{sql}\"\nrules = [\"unix-mf.toml\"]\n"))] {
                fs::write(folder.join(file), text).unwrap();
            }
            let ask = |command: &[&str]| Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(command).args(["a.cbl", "--dialect", "MF", "--rules", "unix-mf.toml", "--preprocess", "-I", ".", "--sql", sql]).current_dir(&folder).stdin(Stdio::null()).output().unwrap();
            let all = |o: &Output| String::from_utf8_lossy(&o.stdout).into_owned() + &String::from_utf8_lossy(&o.stderr);
            let given: Vec<&str> = native.unwrap_or_default().iter().map(String::as_str).collect();
            let mut ways = vec![("run", ask(&["run", "--input", "in.toml"]))];
            if native.is_ok() {
                let made = ask(&[&["compile", "-o", "made"], &given[..]].concat());
                ways.push(("compiled", if made.status.success() { with_input(&mut Command::new(folder.join("made")), &folder).current_dir(&folder).stdin(Stdio::null()).output().unwrap() } else { made }));
            }
            let mut java = ask(&["java", "-o", "java"]);
            if java.status.success() {
                let files: Vec<PathBuf> = fs::read_dir(folder.join("java")).unwrap().map(|e| e.unwrap().path()).collect();
                java = Command::new("javac").args(["-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", "-d", "java"]).args(&files).current_dir(&folder).output().unwrap();
                if java.status.success() {
                    java = with_input(&mut Command::new("java"), &folder).args(["-XX:-UsePerfData", "-cp", "java", "A"]).current_dir(&folder).stdin(Stdio::null()).output().unwrap();
                }
            }
            ways.push(("java", java));
            ways.push(("check", ask(&["check"])));
            for (way, o) in &ways {
                let told = all(o);
                let holds = match (sql, name.trim_start_matches(':')) {
                    (_, "DX") => told.matches("DX is not defined").count() == 1 && !o.status.success(),
                    ("oracle", _) => (*way == "check" || !o.status.success()) && told.contains("SQLDAV.cpy: line 2), which Pro*COBOL does not read"),
                    (_, _) if *way == "check" => o.status.success() && !told.contains("SQLDAV") && !told.contains("[DAT001]") && !told.contains("[DAT003]"),
                    _ => o.status.success() && String::from_utf8_lossy(&o.stdout).replace('\r', "") == "ONE\n" && !told.contains("SQLDAV"),
                };
                if !holds {
                    wrong.push(format!("{sql} {name} {way}: {:?}\n{told}", o.status.code()));
                }
            }
            if sql != "oracle" && name.ends_with("DA") {
                let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["analyze", "--project", ".", "--compress", "none", "-o", "graph"]).current_dir(&folder).output().unwrap();
                let graph = fs::read_to_string(folder.join("graph/graph.ndjson")).unwrap_or_default();
                let uses: Vec<Value> = graph.lines().map(|l| serde_json::from_str::<Value>(l).unwrap()).filter(|v| v["label"] == "USES" && v["start"]["id"] == "statement:A//#3" && v["end"]["id"] == "data:A/DA").map(|v| v["properties"]["access"].clone()).collect();
                if uses != ["update"] {
                    wrong.push(format!("{sql} {name} graph: {uses:?}\n{}", all(&o)));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} differ:\n{}", wrong.len(), wrong.join("\n\n"));
    fs::remove_dir_all(&work).unwrap();
}

/// PHC-091 (Pro*COBOL Programmer's Guide 10.2, 8-12, 8-13; HRCDRHCDIR1R): with CASE the CALL of WHENEVER settles the letters of PROGRAM-ID sub, so CALL "SUB"
/// finds nothing, and its parameter partly in a copybook is no host variable. ON EXCEPTION is reached where the description tells that SUB is missing; Java,
/// which takes no such answer, ends there (CALLS-1358).
#[test]
fn whenever_do_call_settles_the_letters_8_12_hrcdrhcdir1r() {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("whenever-letters-{}", std::process::id()));
    fs::create_dir_all(folder.join("java")).unwrap();
    let source = r#"      $SET CASE
       IDENTIFICATION DIVISION.
       PROGRAM-ID. A.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
       01 P COPY PICM.
       PROCEDURE DIVISION.
           EXEC SQL WHENEVER SQLERROR DO CALL "sub" USING P
           END-EXEC.
           EXEC SQL DELETE FROM NO_SUCH_T END-EXEC.
           EXEC SQL WHENEVER SQLERROR CONTINUE END-EXEC.
           CALL "SUB" USING P ON EXCEPTION DISPLAY "none" END-CALL.
           GOBACK.
       END PROGRAM A.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. sub.
       DATA DIVISION.
       LINKAGE SECTION.
       01 L PIC X(5).
       PROCEDURE DIVISION USING L.
           DISPLAY L.
           EXIT PROGRAM.
       END PROGRAM sub.
"#;
    let answer = "format = 1\n[[sql]]\nstatement = \"DELETE ...\"\nsqlcode = -1\n";
    fs::write(folder.join("a.cbl"), source).unwrap();
    fs::write(folder.join("PICM.cpy"), "           PIC X(5) VALUE \"hello\".\n").unwrap();
    fs::write(folder.join("in.toml"), format!("{answer}[[calls]]\nprogram = \"SUB\"\nmissing = true\n")).unwrap();
    let ask = |command: &[&str]| Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(command).args(["a.cbl", "--dialect", "MF", "--preprocess", "-I", ".", "--sql", "oracle"]).current_dir(&folder).stdin(Stdio::null()).output().unwrap();
    let shown = |o: &Output| (o.status.code(), String::from_utf8_lossy(&o.stdout).replace('\r', ""), String::from_utf8_lossy(&o.stderr).into_owned());
    let mut ways = vec![ask(&["run", "--input", "in.toml"])];
    match native::options() {
        Ok(native) => {
            let made = ask(&[&["compile", "-o", "made"], &native.iter().map(String::as_str).collect::<Vec<_>>()[..]].concat());
            assert!(made.status.success(), "{:?}", shown(&made));
            ways.push(with_input(&mut Command::new(folder.join("made")), &folder).current_dir(&folder).stdin(Stdio::null()).output().unwrap());
        }
        Err(why) => eprintln!("Skipped: compiled programs which run: {why}."),
    }
    for o in &ways {
        let (status, out, told) = shown(o);
        assert_eq!((status, out.as_str()), (Some(0), "hello\nnone\n"), "{told}");
    }
    fs::write(folder.join("in.toml"), answer).unwrap();
    let made = ask(&["java", "-o", "java"]);
    assert!(made.status.success(), "{:?}", shown(&made));
    let files: Vec<PathBuf> = fs::read_dir(folder.join("java")).unwrap().map(|e| e.unwrap().path()).collect();
    let made = Command::new("javac").args(["-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", "-d", "java"]).args(&files).current_dir(&folder).output().unwrap();
    assert!(made.status.success(), "{:?}", shown(&made));
    let (_, out, told) = shown(&with_input(&mut Command::new("java"), &folder).args(["-XX:-UsePerfData", "-cp", "java", "A"]).current_dir(&folder).stdin(Stdio::null()).output().unwrap());
    assert!(out == "hello\n" && told.contains("there is no program \"SUB\""), "{out}{told}");
    fs::remove_dir_all(&folder).unwrap();
}

/// PHC-094, a known defect: `DESCRIBE S INTO :DX`, DX not described: `run`, `compile` and `java` tell it twice, at the colon and at the name; `INTO DX` and
/// `check` tell it once (PHC-093, DFL-877). Who corrects it writes 1 here and `ok` in the table.
#[test]
fn an_sqlda_with_a_colon_which_is_not_described_is_told_twice_elf1742952514882() {
    const TIMES: usize = 2;
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("sqlda-twice-{}", std::process::id()));
    fs::create_dir_all(work.join("java")).unwrap();
    fs::write(work.join("a.cbl"), "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. A.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n           EXEC SQL INCLUDE SQLCA END-EXEC.\n       01 Q PIC X(30) VALUE \"SELECT N FROM T\".\n       PROCEDURE DIVISION.\n           EXEC SQL PREPARE S FROM :Q END-EXEC.\n           EXEC SQL DESCRIBE S INTO :DX END-EXEC.\n           GOBACK.\n").unwrap();
    for sql in ["db2", "openesql", "oracle"] {
        for (command, times) in [(&["run"][..], TIMES), (&["compile", "-o", "made"], TIMES), (&["java", "-o", "java"], TIMES), (&["check"], 1)] {
            let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(command).args(["a.cbl", "--dialect", "MF", "--preprocess", "--sql", sql]).current_dir(&work).stdin(Stdio::null()).output().unwrap();
            let told = String::from_utf8_lossy(&o.stdout).into_owned() + &String::from_utf8_lossy(&o.stderr);
            assert_eq!(told.matches("DX is not defined").count(), times, "{sql} {command:?}: {told}");
        }
    }
    fs::remove_dir_all(&work).unwrap();
}
