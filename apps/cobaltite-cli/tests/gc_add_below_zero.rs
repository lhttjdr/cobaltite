//! GnuCOBOL: an arithmetic statement of one integer on a binary item, and the rules of each rule set, ADD, SUBTRACT,
//! CORRESPONDING, SET UP BY and DOWN BY and the step of PERFORM VARYING (design/move-arithmetic.md, "A single integer added
//! to a binary item, for GnuCOBOL"; rows NUM-740 to 768 of `design/cases/move-arithmetic.tsv`). Each case runs a program
//! with one rule set in `run`, as a compiled program and in Java, and compares what it shows and its status with those the
//! row names. `gc_add_below_zero.txt` has the programs and their expected results, measured with cobc 3.2 (GC dialects only).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex, OnceLock};

mod native;
mod parallel;
mod selection;

const WAYS: [&str; 3] = ["run", "compiled", "java"];

struct Case {
    at: usize,
    id: String,
    title: String,
    dialect: String,
    ways: [String; 3],
    source: String,
    out: Option<String>,
    told: Option<String>,
}

fn parse_cases() -> Vec<Case> {
    let text = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/gc_add_below_zero.txt")).unwrap().replace("\r\n", "\n");
    let mut all = Vec::new();
    for (at, block) in text.split("\n=== ").map(|b| b.strip_prefix("=== ").unwrap_or(b)).enumerate() {
        if block.trim().is_empty() {
            continue;
        }
        let (title, rest) = block.split_once('\n').unwrap();
        let (id, title) = title.split_once(' ').unwrap_or((title, ""));
        let (mut dialect, mut ways) = (String::new(), Vec::new());
        let (mut source, mut parts): (String, BTreeMap<String, Vec<String>>) = (String::new(), BTreeMap::new());
        let mut part: Option<String> = None;
        for line in rest.lines() {
            if let Some(rest) = line.strip_prefix("--- dialect ") {
                dialect = rest.trim().to_string();
            } else if let Some(rest) = line.strip_prefix("--- ways ") {
                ways = rest.split(' ').map(String::from).collect();
            } else if let Some(name) = line.strip_prefix("--- ") {
                part = Some(name.trim().to_string());
                parts.insert(name.trim().to_string(), Vec::new());
            } else if let Some(name) = &part {
                parts.get_mut(name).unwrap().push(line.to_string());
            } else {
                source.push_str(line);
                source.push('\n');
            }
        }
        let ways: Vec<String> = WAYS
            .map(|w| {
                let at = ways.iter().position(|x| x == w).unwrap_or_else(|| panic!("{id}: no {w}"));
                ways[at + 1].clone()
            })
            .into_iter()
            .collect();
        let ways: [String; 3] = ways.try_into().unwrap();
        let mut take = |name: &str| parts.remove(name).map(|l| l.join("\n").trim_end_matches('\n').to_string());
        let (out, told) = (take("out"), take("told"));
        assert!(!dialect.is_empty(), "{id}: no dialect");
        all.push(Case { at, id: id.into(), title: title.into(), dialect, ways, source: whole(&source), out, told });
    }
    all
}

fn whole(source: &str) -> String {
    if source.contains("program-id") {
        return source.to_string();
    }
    format!("identification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n{source}goback.\n")
}

fn shown(o: &Output) -> String {
    format!("{:?}\n{}{}", o.status.code(), String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

fn fits(case: &Case, o: &Output) -> bool {
    let out = String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n");
    let is_out = out.trim_end_matches('\n') == case.out.as_deref().unwrap_or("");
    is_out && o.status.success()
}

fn refused(case: &Case, is_translated: bool, o: &Output) -> bool {
    let told = case.told.as_deref().unwrap_or("");
    !is_translated && o.status.code().is_some_and(|c| c != 0) && String::from_utf8_lossy(&o.stderr).contains(told)
}

fn cobaltite(command: &str, dialect: &str, folder: &Path) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
    let (base, standard) = dialect.split_once('+').map_or((dialect, None), |(d, _)| (d, Some(dialect)));
    c.arg(command).args(["--format", "FREE", "--dialect", base, "../m.cbl"]).current_dir(folder).stdin(Stdio::null());
    if let Some(standard) = standard {
        c.arg("--rules").arg(format!("{base},{standard}"));
    }
    c
}

fn javac(folder: &Path, classes: Option<&Path>, files: &[String]) -> Output {
    let mut c = Command::new("javac");
    c.args(["-J-XX:TieredStopAtLevel=1", "-J-XX:+UseSerialGC", "-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", "-d", "."]);
    if let Some(classes) = classes {
        c.arg("-cp").arg(classes);
    }
    c.args(files).current_dir(folder).output().expect("javac has to be on the PATH")
}

#[derive(Default)]
struct Runtimes(Mutex<BTreeMap<BTreeMap<String, Vec<u8>>, Arc<OnceLock<PathBuf>>>>);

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

struct Done {
    output: Output,
    is_translated: bool,
}

/// The class which the Java translation makes for the first program of `source`: as `class_name` of cobaltite-java.
fn program_name(source: &str) -> String {
    let upper = source.to_uppercase();
    let at = upper.find("PROGRAM-ID.").map_or(source.len(), |i| i + "PROGRAM-ID.".len());
    let id = upper[at..].split_whitespace().next().map_or("M", |n| n.trim_end_matches('.'));
    let words: Vec<String> = id.split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_lowercase).collect();
    let is_number = |w: &String| w.starts_with(|c: char| c.is_ascii_digit());
    let start = words.iter().position(|w| !is_number(w)).unwrap_or(0);
    let name: String = words.iter().cycle().skip(start).take(words.len()).map(|w| {
        let mut chars = w.chars();
        chars.next().map(|c| c.to_uppercase().chain(chars).collect::<String>()).unwrap_or_default()
    }).collect();
    if name.starts_with(|c: char| c.is_alphabetic()) { name } else { format!("P{name}") }
}

fn in_java(dialect: &str, program: &str, folder: &Path, work: &Path, runtimes: &Runtimes) -> Done {
    let made = cobaltite("java", dialect, folder).args(["-o", "."]).output().unwrap();
    if !made.status.success() {
        return Done { output: made, is_translated: false };
    }
    let is_runtime =
        |name: &String| ["Cobol", "Functions.java", "HexFloat.java", "Unspecified.java", "CobolSql"].iter().any(|r| name.starts_with(r));
    let mut files: Vec<String> = fs::read_dir(folder).unwrap().flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|n| n.ends_with(".java")).collect();
    files.sort();
    let (runtime, own): (Vec<String>, Vec<String>) = files.into_iter().partition(is_runtime);
    let classes = runtimes.classes(work, folder, &runtime);
    let made = javac(folder, Some(&classes), &own);
    let compiled = made.status.success();
    let output = if compiled {
        let path = format!("{}:{}", folder.display(), classes.display());
        Command::new("java")
            .args(["-XX:TieredStopAtLevel=1", "-XX:+UseSerialGC", "-XX:-UsePerfData", "-cp"])
            .arg(path)
            .arg(program)
            .current_dir(folder)
            .stdin(Stdio::null())
            .output()
            .unwrap()
    } else {
        made
    };
    Done { output, is_translated: compiled }
}

#[test]
fn cases() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("gc-add-below-zero-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    let all = parse_cases();
    let cases = selection::selected(all, |c| &c.id);
    let options = native::options();
    if let Err(why) = options {
        eprintln!("Skipped: compiled programs: {why}.");
    }
    let runtimes = Runtimes::default();
    let wrong: Vec<String> = parallel::each(&cases, || (), |_, case| {
        let here = work.join(format!("{}-{}", case.at, case.dialect.replace(['+', ':'], "_")));
        let folders = WAYS.map(|w| here.join(w));
        folders.iter().for_each(|f| fs::create_dir_all(f).unwrap());
        fs::write(here.join("m.cbl"), &case.source).unwrap();
        let mut wrong = Vec::new();
        for (way, (folder, state)) in WAYS.iter().zip(folders.iter().zip(&case.ways)) {
            if state == "n/a" {
                continue;
            }
            let done = match (*way, options) {
                ("run", _) => {
                    let output = cobaltite("run", &case.dialect, folder).output().unwrap();
                    Some(Done { is_translated: output.status.code() != Some(1), output })
                }
                ("java", _) => Some(in_java(&case.dialect, &program_name(&case.source), folder, &work, &runtimes)),
                (_, Err(_)) => None,
                (_, Ok(options)) => {
                    let made = cobaltite("compile", &case.dialect, folder).args(options).args(["-o", "program"]).output().unwrap();
                    Some(match made.status.success() {
                        true => Done { output: Command::new(folder.join("program")).current_dir(folder).stdin(Stdio::null()).output().unwrap(), is_translated: true },
                        false => Done { output: made, is_translated: false },
                    })
                }
            };
            let Some(done) = done else { continue };
            let is_as_told = match state.as_str() {
                "right" => done.output.status.success() && fits(case, &done.output),
                "wrong" => done.is_translated && done.output.status.success() && !fits(case, &done.output),
                "refused" => refused(case, done.is_translated, &done.output),
                other => panic!("{}: way {other}", case.id),
            };
            if !is_as_told {
                wrong.push(format!("{way}, {state} in the case: {}; expected {:?}", shown(&done.output), case.out));
            }
        }
        (!wrong.is_empty()).then(|| format!("{} {} [{}]\n{}", case.id, case.title, case.dialect, wrong.join("\n")))
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(wrong.is_empty(), "{} of {} cases differ:\n{}", wrong.len(), cases.len(), wrong.join("\n\n"));
    fs::remove_dir_all(&work).unwrap();
}

/// The rows of `design/cases/move-arithmetic.tsv` which name this test are the blocks of `gc_add_below_zero.txt`.
#[test]
fn rows_match_cases() {
    let text = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../design/cases/move-arithmetic.tsv")).unwrap();
    let mut rows: Vec<String> = text.lines().filter(|l| l.contains("gc_add_below_zero.rs::cases")).map(|l| l.split('\t').next().unwrap().to_string()).collect();
    let mut ids: Vec<String> = parse_cases().into_iter().map(|c| c.id).collect();
    rows.sort();
    rows.dedup();
    ids.sort();
    ids.dedup();
    assert_eq!(rows, ids);
}
