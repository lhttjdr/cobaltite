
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
    let text = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/gc_comp5_characters.txt")).unwrap().replace("\r\n", "\n");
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
/// The program CONVERT of docs/using/other-results.md (the same in the three languages): the conversion of a file
/// which an earlier Cobaltite wrote, in GnuCOBOL with `run`, compiled and Java (GCX-027).
#[test]
fn the_guide_on_gc_xn_comp5() {
    let pages = [
        include_str!("../../../docs/using/other-results.md"),
        include_str!("../../../docs/zh/using/other-results.md"),
        include_str!("../../../docs/ja/using/other-results.md"),
    ];
    let pages: Vec<Vec<String>> = pages.map(|p| p.replace('\r', "").split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1.to_string()).collect()).to_vec();
    assert_eq!(pages[0], pages[1]);
    assert_eq!(pages[0], pages[2]);
    let at = pages[0].iter().position(|b| b.to_lowercase().contains("program-id. convert.")).unwrap();
    let (source, expected) = (&pages[0][at], pages[0][at + 1].as_str());
    assert_eq!(expected, "410061\n070062\n00065a\n00007b\ndone\n");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("guide-gc-xn-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    let runtimes = Runtimes::default();
    fs::create_dir_all(&work).unwrap();
    fs::write(work.join("m.cbl"), source).unwrap();
    for (way, folder) in WAYS.iter().zip(WAYS.map(|w| work.join(w))) {
        fs::create_dir_all(&folder).unwrap();
        let options = native::options();
        let done = match (*way, options) {
            ("run", _) => {
                let output = cobaltite("run", "GC", &folder).output().unwrap();
                Done { is_translated: output.status.code() != Some(1), output }
            }
            ("java", _) => in_java("GC", "Convert", &folder, &work, &runtimes),
            (_, Err(_)) => continue,
            (_, Ok(options)) => {
                let made = cobaltite("compile", "GC", &folder).args(options).args(["-o", "program"]).output().unwrap();
                match made.status.success() {
                    true => Done { output: Command::new(folder.join("program")).current_dir(&folder).stdin(Stdio::null()).output().unwrap(), is_translated: true },
                    false => Done { output: made, is_translated: false },
                }
            }
        };
        assert!(done.output.status.success() && String::from_utf8_lossy(&done.output.stdout).replace("\r\n", "\n") == expected, "{way}: {}", shown(&done.output));
    }
    fs::remove_dir_all(&work).unwrap();
}

/// Check and lint of a `PIC X(n) COMP-5` item: the remarks of `9(m) COMP-5`, and the level 88 which makes it characters (GCX-080, 081);
/// the delimiter of STRING which runs against the joined item which is refused (GCX-082).
#[test]
fn check_and_lint_of_gc_xn_comp5() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("gc-xn-check-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    let run = |command: &str, dialect: &str, source: &str, tag: &str| {
        let folder = work.join(tag);
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("m.cbl"), source).unwrap();
        let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        let (base, standard) = dialect.split_once('+').map_or((dialect, None), |(d, _)| (d, Some(dialect)));
        c.args([command, "--format", "FREE", "--dialect", base]);
        if let Some(standard) = standard {
            c.arg("--rules").arg(format!("{base},{standard}"));
        }
        let made = c.arg("m.cbl").current_dir(&folder).stdin(Stdio::null()).output().unwrap();
        (made.status.code(), format!("{}{}", String::from_utf8_lossy(&made.stdout), String::from_utf8_lossy(&made.stderr)))
    };
    let moves = |with_88: bool| {
        format!(
            "identification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n01 N pic x(2) comp-5.\n{}\nprocedure division.\nmove 'AB' to N\nmove 70000 to N\nmove high-values to N\nmove low-values to N\nmove spaces to N\nmove quote to N\nmove all 'ab' to N\ndisplay N\ngoback.\n",
            if with_88 { "   88 C5 value 5.\n" } else { "" }
        )
    };
    for command in ["check", "lint"] {
        let (code, out) = run(command, "GC", &moves(false), &format!("080-{command}"));
        if command == "check" {
            assert_eq!(code, Some(0), "{out}");
        } else {
            assert_eq!(code, Some(1), "{out}");
        }
        assert_eq!(out.matches("[DAT007]").count(), 6, "{command}: {out}");
        assert_eq!(out.matches("[DAT006]").count(), 1, "{command}: {out}");
        for what in ["'AB'", "high-values", "low-values", "spaces", "quote", "all 'ab'"] {
            assert!(out.contains(&format!("{what} is not a number, but it is moved to N, which is numeric [DAT007]")), "{command}: {what}: {out}");
        }
        assert!(out.contains("70000 loses leading digits in N [DAT006]"), "{command}: {out}");
        let (_, out) = run(command, "GC", &moves(true), &format!("081-{command}"));
        assert!(!out.contains("[DAT007]"), "{command} with 88: {out}");
        assert_eq!(out.matches("[DAT006]").count(), 1, "{command} with 88: {out}");
        assert!(out.contains("70000 does not fit in N, which has 2 characters [DAT006]"), "{command} with 88: {out}");
    }
    let joined = "identification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n01 N pic x(2) comp-5.\n01 X pic x(10).\nprocedure division.\nstring N delimited by size into X\ndisplay X\ngoback.\n";
    let (code, out) = run("check", "GC", joined, "082-joined");
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("N is binary, so it cannot be used in STRING"), "{out}");
    let delimiter = joined.replace("string N delimited by size into X", "string \"A\" delimited by N into X");
    let (code, out) = run("check", "GC", &delimiter, "082-delimiter");
    assert_eq!(code, Some(0), "{out}");
    assert!(!out.contains("N is binary"), "{out}");
    // GCX-085: X(4) COMP-X and X(4) COMP-5 are numbers in GC, GC+ACU and GC+MF, and ACU has its own refusal for "ab".
    let wide = "identification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n01 E pic x(4) comp-x.\n01 C pic x(4) comp-5.\nprocedure division.\nmove 5 to E\nmove \"ab\" to E\nif E = 5 display \"y\" end-if\nmove 5 to C\nmove \"ab\" to C\nif C = 5 display \"y\" end-if\ndisplay E C\ngoback.\n";
    for dialect in ["GC", "GC+ACU", "GC+MF"] {
        let (code, out) = run("check", dialect, wide, &format!("085-{dialect}"));
        assert_eq!(code, Some(0), "{dialect}: {out}");
        assert_eq!(out.matches("[DAT007]").count(), 2, "{dialect}: {out}");
        assert!(out.contains("\"ab\" is not a number, but it is moved to E, which is numeric [DAT007]"), "{dialect}: {out}");
        assert!(out.contains("\"ab\" is not a number, but it is moved to C, which is numeric [DAT007]"), "{dialect}: {out}");
    }
    let (code, out) = run("check", "ACU", wide, "085-ACU");
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("does not represent an integer, so zero is moved to E (HRLHLHPDFA02)"), "{out}");
    assert!(!out.contains("[DAT007]"), "{out}");
    // GCX-086: two moves to one item, CORRESPONDING and CALL: no warning on N and no CAL002.
    let corr = "identification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n01 U pic x.\n01 G1.\n 05 N pic x(2) comp-5.\n01 G2.\n 05 N pic x(2) comp-5.\nprocedure division.\nmove \"A\" to U\nmove \"B\" to U\nadd corresponding G1 to G2\ncall \"SUB\" using N of G1\ndisplay G1 G2\ngoback.\n";
    let (code, out) = run("check", "GC", corr, "086");
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains("U is given a value, but it is never used [DAT001]"), "{out}");
    assert_eq!(out.matches("[DAT001]").count(), 1, "{out}");
    assert!(!out.contains("CAL002"), "{out}");
    // GCX-083: STRING N and CALL N with a level 88 under N: N is characters, nothing is reported.
    let l88call = "identification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n01 N pic x(2) comp-5.\n    88 C5 value 5.\n01 X pic x(10).\nprocedure division.\nstring N delimited by size into X\ncall N on exception display \"x\" end-call\ndisplay X\ngoback.\n";
    for command in ["check", "lint"] {
        let (_, out) = run(command, "GC", l88call, &format!("083-{command}"));
        assert!(!out.contains("N is binary") && !out.contains("[CAL001]"), "{command}: {out}");
    }
    // GCX-084: comparisons, EVALUATE, class, INSPECT, a part, functions and arithmetic with N: nothing of N without a level 88;
    // with one N is characters and arithmetic and TIMES report it.
    let forms = |with_88: bool| {
        format!(
            "identification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n01 N pic x(2) comp-5.\n{}\n01 X pic x(10) value \"Aa\".\n01 C pic 99 value 0.\nprocedure division.\nmove 65 to N\nif N = 65 display \"y\" end-if\nif N = \"0065\" display \"y\" end-if\nevaluate N\n    when 65 display \"y\"\n    when \"0065\" display \"y\"\nend-evaluate\nif N numeric display \"y\" end-if\nif N alphabetic display \"y\" end-if\ninspect X tallying C for all \"A\"\ndisplay N (1:1)\ndisplay function ord (N)\ndisplay function length (N)\ndisplay function max (N \"A\")\nadd 1 to N\ncompute N = N + 1\nperform N times display \"z\" end-perform\ndisplay X C\ngoback.\n",
            if with_88 { "    88 C5 value 5." } else { "" }
        )
    };
    for command in ["check", "lint"] {
        let (code, out) = run(command, "GC", &forms(false), &format!("084-{command}"));
        if command == "check" {
            assert_eq!(code, Some(0), "{out}");
            assert!(!out.contains("N is ") && !out.contains("[DAT0"), "{command}: {out}");
        } else {
            assert!(!out.contains("N is ") && !out.contains("[DAT0"), "{command}: {out}");
        }
        let (code, out) = run(command, "GC", &forms(true), &format!("084-88-{command}"));
        assert_eq!(code, Some(1), "{command} with 88: {out}");
        assert_eq!(out.matches("N is alphanumeric, so it cannot be used in arithmetic").count(), 2, "{command} with 88: {out}");
        assert_eq!(out.matches("N is alphanumeric, so it cannot get the result of arithmetic").count(), 1, "{command} with 88: {out}");
        assert_eq!(out.matches("N is alphanumeric, but has to be an integer").count(), 1, "{command} with 88: {out}");
    }
    // GCX-082 / design line: only unsigned COMP-5 without decimals takes characters; signed, decimals and BINARY-INT do not.
    for (kind, source) in [
        ("signed", "01 N pic s9(4) comp-5.\n01 X pic x(4).\nprocedure division.\nstring \"A\" delimited by N into X\n"),
        ("decimals", "01 N pic 9v9 comp-5.\n01 X pic x(4).\nprocedure division.\nstring \"A\" delimited by N into X\n"),
        ("binary-int", "01 N pic 9(4) binary-int.\n01 X pic x(4).\nprocedure division.\nstring \"A\" delimited by N into X\n"),
    ] {
        let full = format!("identification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n{source}goback.\n");
        let (code, out) = run("check", "GC", &full, &format!("082-{kind}"));
        assert_eq!(code, Some(1), "{kind}: {out}");
        assert!(out.contains("N is binary, so it cannot be used in STRING"), "{kind}: {out}");
    }
    fs::remove_dir_all(&work).unwrap();
}

/// The graph of CORRESPONDING and INITIALIZE with `PIC X(n) COMP-5`: an edge for the pair of numbers, none where one has a level 88;
/// N is set by the phrase of its category (GCX-087).
#[test]
fn graph_of_gc_xn_comp5() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("gc-xn-graph-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    let project = work.join("project");
    fs::create_dir_all(&project).unwrap();
    fs::write(project.join("cobaltite.toml"), "[project]\nname = \"t\"\nsources = [\".\"]\n\n[source]\nformat = \"free\"\ndialect = \"gc\"\n").unwrap();
    fs::write(
        project.join("m.cbl"),
        "identification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n01 G1.\n 05 N pic x(2) comp-5.\n01 G2.\n 05 N pic x(2) comp-5.\n01 H1.\n 05 M pic x(2) comp-5.\n   88 C5 value 5.\n01 H2.\n 05 M pic x(2) comp-5.\n   88 C5 value 5.\nprocedure division.\nadd corresponding G1 to G2\nadd corresponding H1 to H2\ninitialize G2 replacing numeric data by 1\ninitialize H2 replacing numeric data by 1\ninitialize H2 replacing alphanumeric data by \"q\"\ndisplay G1 G2 H1 H2\ngoback.\n",
    )
    .unwrap();
    let out = work.join("out");
    let made = Command::new(env!("CARGO_BIN_EXE_cobaltite"))
        .args(["analyze", "--compress", "none", "--project"])
        .arg(&project)
        .arg("-o")
        .arg(&out)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(made.status.success(), "{}{}", String::from_utf8_lossy(&made.stdout), String::from_utf8_lossy(&made.stderr));
    let text = fs::read_to_string(out.join("graph.ndjson")).unwrap();
    let graph: Vec<serde_json::Value> = text.lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    let statements: BTreeMap<String, String> = graph
        .iter()
        .filter(|v| v["type"] == "node" && v["labels"].as_array().is_some_and(|l| l.iter().any(|x| x == "Statement")))
        .map(|v| (v["id"].as_str().unwrap().to_string(), v["properties"]["text"].as_str().unwrap_or("").to_string()))
        .collect();
    let mut uses: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    for v in graph.iter().filter(|v| v["type"] == "relationship" && v["label"] == "USES") {
        let from = v["start"]["id"].as_str().unwrap();
        let to = v["end"]["id"].as_str().unwrap().to_string();
        let access = v["properties"]["access"].as_str().unwrap_or("").to_string();
        uses.entry(statements.get(from).cloned().unwrap_or_default()).or_default().push((to, access));
    }
    let of = |what: &str| -> Vec<(String, String)> {
        let found: Vec<_> = uses.iter().filter(|(text, _)| text.contains(what)).flat_map(|(_, v)| v.clone()).collect();
        let mut all = found;
        all.sort();
        all
    };
    assert_eq!(of("add corresponding G1 to G2"), [("data:M/G1.N".to_string(), "read".to_string()), ("data:M/G2.N".to_string(), "update".to_string())]);
    assert!(of("add corresponding H1 to H2").is_empty());
    assert_eq!(of("initialize G2 replacing numeric"), [("data:M/G2.N".to_string(), "write".to_string())]);
    assert!(of("initialize H2 replacing numeric").is_empty());
    assert_eq!(of("initialize H2 replacing alphanumeric"), [("data:M/H2.M".to_string(), "write".to_string())]);
    fs::remove_dir_all(&work).unwrap();
}

/// The guide's refusals and examples for a COMP-5 number where characters are asked for: each runs and shows its message,
/// and the three languages tell the same.
#[test]
fn the_guide_on_gc_xn_comp5_refusals() {
    let pages = [
        include_str!("../../../docs/using/other-results.md"),
        include_str!("../../../docs/zh/using/other-results.md"),
        include_str!("../../../docs/ja/using/other-results.md"),
    ];
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("guide-refusals-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    let run = |source: &str, tag: &str| {
        let folder = work.join(tag);
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("m.cbl"), source).unwrap();
        let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["run", "--format", "FREE", "--dialect", "GC", "m.cbl"]).current_dir(&folder).stdin(Stdio::null()).output().unwrap();
        assert!(!o.status.success(), "{tag}: ran");
        format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
    };
    let statements = [
        ("STRING N DELIMITED BY SIZE INTO X", "N has to be an integer with USAGE DISPLAY here"),
        ("STRING N (1:1) DELIMITED BY SIZE INTO X", "N (1:1) has to be of USAGE DISPLAY here"),
        ("UNSTRING X DELIMITED BY N INTO X", "N has to be an integer with USAGE DISPLAY here"),
        ("INSPECT X TALLYING C FOR ALL N", "N has to be an integer with USAGE DISPLAY here"),
        ("DISPLAY FUNCTION HEX-TO-CHAR (N)", "N has to be an integer with USAGE DISPLAY here"),
        ("MOVE SPACES TO N", "cannot receive this constant"),
        ("DISPLAY FUNCTION TRIM (N)", "not supported: DISPLAY of TRIM of N"),
    ];
    for (n, (statement, message)) in statements.iter().enumerate() {
        for (i, page) in pages.iter().enumerate() {
            assert!(page.contains(statement), "{n} in page {i}: no {statement}");
            assert!(page.contains(message), "{n} in page {i}: no {message}");
        }
        let source = format!("identification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n01 N pic x(2) comp-5.\n01 X pic x(5).\n01 C pic 99.\nprocedure division.\nmove 65 to N\n{statement}\ngoback.\n");
        let out = run(&source, &format!("s{n}"));
        assert!(out.contains(message), "{statement}: {out}");
    }
    for (statement, message, source) in [
        ("VALUE SPACES", "a number needs a numeric VALUE", "identification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n01 N pic x(2) comp-5 value spaces.\nprocedure division.\ndisplay N\ngoback.\n"),
        ("FILE STATUS IS N", "FILE STATUS N must be USAGE DISPLAY", "identification division.\nprogram-id. M.\nenvironment division.\ninput-output section.\nfile-control.\n select F assign to \"f.dat\" file status is N.\ndata division.\nfile section.\nfd F.\n01 R pic x.\nworking-storage section.\n01 N pic x(2) comp-5.\nprocedure division.\nopen input F\ngoback.\n"),
    ] {
        for (i, page) in pages.iter().enumerate() {
            assert!(page.contains(statement), "page {i}: no {statement}");
            assert!(page.contains(message), "page {i}: no {message}");
        }
        let out = run(source, statement);
        assert!(out.contains(message), "{statement}: {out}");
    }
    for (i, page) in pages.iter().enumerate() {
        assert!(page.contains("MAX") && page.contains("ORD-MAX") && page.contains("LENGTH (N (1:1))") && page.contains("MEAN (N)"), "page {i} omits the known limits");
    }
    fs::remove_dir_all(&work).unwrap();
}
