//! The directives of Micro Focus which change what a program does, each with its values: the rows of
//! `design/cases/mf-directives.tsv` and `mf-perform-type.tsv`, each a program in `directive_cases.txt` with the page it rests on. `run`, the compiled
//! program and Java have to show the same, end with the same status of the process, tell the same where the run stops or is
//! refused, and leave the same files.
//!
//! A case starts with `=== <id> <what it is> (<pages>)`; `mdr-012` is the row MDR-012 of the table, `mdv-001` and
//! `mdv-069b` are for the rows MDV-001 and MDV-069 of `design/cases/mf-directive-values.tsv`. The line after it has the
//! status (`stops`: any but that of a program which ended well), and for `run`, compiled programs and Java `yes`, `no`
//! (refused there, not yet, with the words of `--- not yet`: `not_yet/mod.rs`) or `wrong` (a known defect, `defect` in the table: not run here; who corrects it writes `yes`).
//! For Java also `stops`: the program is translated, and its run stops where the others go on, not yet, with the words of
//! `--- not yet`. What it shows before that is the beginning of `--- out`, and the files of `--- wrote` are there as in the other ways.
//! Then the source, and lines which start with `--- `:
//! - `directives`, `arguments`: options of the command, and arguments of the program;
//! - `release`: the release of Micro Focus, as `VC-3.0`, where it is another than the latest;
//! - `unspecified <code>=<level>`: given to the three commands as `--unspecified`;
//! - `preprocess`: COPY and REPLACE are done (`--preprocess`), with the folder of the program for copybooks;
//! - `encoding`: that of the source and the data (`--encoding`);
//! - `environment <name>=<value>`: a variable of the environment of the command;
//! - `given <name>`: another file, which is there before; one ending in `.cbl` is a source of the same run;
//! - `out`: what is shown; `told`: a part of the messages, which a case with `stops` has to have;
//! - `wrote <name> <contents>`: a file afterwards, its bytes as `escape_ascii` of Rust writes them, or `there`, `absent` or `varying`, a file of
//!   records of varying length; with a text behind it, one which has this text behind its header.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

mod native;
mod not_yet;
mod parallel;
mod selection;

use not_yet::NotYet;

const RULES: &str = "format = 1\nname = 'unix-mf'\nextends = ['MF']\nplatform = 'unix'\n";

#[derive(Default)]
struct Case {
    title: String,
    status: Option<i32>,
    run: String,
    compiled: String,
    java: String,
    source: String,
    release: Option<String>,
    directives: Option<String>,
    unspecified: Option<String>,
    encoding: Option<String>,
    preprocesses: bool,
    arguments: Vec<String>,
    environment: Vec<(String, String)>,
    given: Vec<(String, String)>,
    out: String,
    told: Option<String>,
    wrote: Vec<(String, String)>,
}

fn cases() -> Vec<Case> {
    let text = not_yet::cases_of("directive_cases.txt");
    let mut all = Vec::new();
    for case in text.split("=== ").skip(1) {
        let mut parts = case.split("\n--- ");
        let mut c = Case { title: parts.next().unwrap().to_string(), ..Case::default() };
        let (facts, source) = parts.next().unwrap().split_once('\n').unwrap();
        let facts: Vec<&str> = facts.split(' ').collect();
        let fact = |name: &str| facts[facts.iter().position(|f| *f == name).unwrap_or_else(|| panic!("{}: no {name}", c.title)) + 1].to_string();
        (c.status, c.run, c.compiled, c.java) = (fact("status").parse().ok(), fact("run"), fact("compiled"), fact("java"));
        c.source = format!("{}\n", source.trim_end_matches('\n'));
        for part in parts {
            let (head, body) = part.split_once('\n').unwrap_or((part, ""));
            let (what, rest) = head.split_once(' ').unwrap_or((head, ""));
            match what {
                "release" => c.release = Some(rest.to_string()),
                "directives" => c.directives = Some(rest.to_string()),
                "unspecified" => c.unspecified = Some(rest.to_string()),
                "arguments" => c.arguments = rest.split(' ').map(str::to_string).collect(),
                "preprocess" => c.preprocesses = true,
                "encoding" => c.encoding = Some(rest.to_string()),
                "environment" => {
                    let (name, value) = rest.split_once('=').unwrap_or_else(|| panic!("{}: --- {head}: no `=`", c.title));
                    c.environment.push((name.to_string(), value.to_string()));
                }
                "given" => c.given.push((rest.to_string(), format!("{}\n", body.trim_end_matches('\n')))),
                "out" => c.out = body.trim_end_matches('\n').to_string(),
                "told" => c.told = Some(rest.to_string()),
                "wrote" => {
                    let (name, contents) = rest.split_once(' ').unwrap();
                    c.wrote.push((name.to_string(), contents.to_string()));
                }
                other => panic!("{}: --- {other}", c.title),
            }
        }
        // A program can stop for another reason than the one of the case.
        assert!(c.status.is_some() || c.told.as_ref().is_some_and(|t| !t.is_empty()), "{}: `status stops` without `--- told`", c.title);
        all.push(c);
    }
    all
}

fn shown(o: &Output) -> String {
    format!("{:?}\n{}{}", o.status.code(), String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

/// What differs from the case after a run in this folder, `None` if nothing does. `told`: a part of the messages.
fn differs(case: &Case, told: Option<&String>, o: &Output, folder: &Path) -> Option<String> {
    let is_status = match case.status {
        Some(status) => o.status.code() == Some(status),
        None => !o.status.success(),
    };
    let out = String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n");
    let is_told = told.is_none_or(|t| String::from_utf8_lossy(&o.stderr).contains(t.as_str()));
    let files = other_files(case, folder);
    (!is_status || !is_told || out.trim_end_matches('\n') != case.out || !files.is_empty()).then(|| format!("{}{}", shown(o), files.join("\n")))
}

/// The files in this folder which are not as the case has them.
fn other_files(case: &Case, folder: &Path) -> Vec<String> {
    case.wrote
        .iter()
        .filter_map(|(name, wanted)| {
            let found = fs::read(folder.join(name)).ok();
            let fits = match wanted.as_str() {
                "there" => found.is_some(),
                "absent" => found.is_none(),
                // The header of the files of Micro Focus with records of varying length: 128 bytes.
                "varying" => found.as_ref().is_some_and(|f| f.starts_with(b"0~")),
                text if text.starts_with("varying ") => {
                    let text = text["varying ".len()..].as_bytes();
                    found.as_ref().is_some_and(|f| f.starts_with(b"0~") && f.get(128..).is_some_and(|f| f.windows(text.len()).any(|w| w == text)))
                }
                text => found.as_ref().is_some_and(|f| format!("\"{}\"", f.escape_ascii()) == *text),
            };
            (!fits).then(|| format!("the file {name}: {:?}", found.map(|f| f.escape_ascii().to_string())))
        })
        .collect()
}

fn javac(folder: &Path, classes: Option<&Path>, files: &[String]) -> Output {
    let mut c = Command::new("javac");
    c.args(["-J-XX:TieredStopAtLevel=1", "-J-XX:+UseSerialGC", "-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", "-d", "."]);
    if let Some(classes) = classes {
        c.arg("-cp").arg(classes);
    }
    c.args(files).current_dir(folder).output().expect("javac has to be on the PATH")
}

/// The files of Java in a folder.
fn java_files(folder: &Path) -> Vec<String> {
    fs::read_dir(folder).unwrap().flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|n| n.ends_with(".java")).collect()
}

#[test]
fn directive_cases() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("directive-cases-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    let runtime = work.join("runtime").join("j");
    fs::create_dir_all(&runtime).unwrap();
    let rules = work.join("unix-mf.toml");
    fs::write(&rules, RULES).unwrap();
    let cases = cases();
    assert!(cases.len() > 350, "{} cases", cases.len());
    let cobaltite = |command: &str, case: &Case, folder: &Path| {
        fs::write(folder.join("m.cbl"), cobaltite_core::util::encode_with(&case.source, case.encoding.as_deref()).unwrap()).unwrap();
        for (name, text) in &case.given {
            let path = folder.join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, cobaltite_core::util::encode_with(text, case.encoding.as_deref()).unwrap()).unwrap();
        }
        let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        c.arg(command).args(["--format", "FREE", "--rules"]).arg(&rules);
        c.arg("--dialect").arg(case.release.as_ref().map_or("MF".to_string(), |r| format!("MF:{r}")));
        if let Some(directives) = &case.directives {
            c.arg("--directives").arg(directives);
        }
        if let Some(level) = &case.unspecified {
            c.arg("--unspecified").arg(level);
        }
        if case.preprocesses {
            c.args(["--preprocess", "-I", "."]);
        }
        if let Some(encoding) = &case.encoding {
            c.arg("--encoding").arg(encoding);
        }
        c.arg("m.cbl").args(case.given.iter().map(|g| &g.0).filter(|n| n.ends_with(".cbl")));
        c.envs(case.environment.iter().map(|(name, value)| (name, value)));
        c.current_dir(folder).stdin(Stdio::null());
        c
    };
    // The runtime of Java is the same for all: it is compiled once, from the first case which writes files. A part which
    // that case has no use for is compiled with the case which has it.
    let is_runtime = |name: &str| ["Cobol", "Functions.java", "HexFloat.java", "Unspecified.java"].iter().any(|r| name.starts_with(r));
    let with_files = cases.iter().find(|c| c.java == "yes" && c.source.contains("file-control")).expect("a case with files");
    let made = cobaltite("java", with_files, &runtime).args(["-o", "."]).output().unwrap();
    assert!(made.status.success(), "{}", shown(&made));
    let files: Vec<String> = java_files(&runtime).into_iter().filter(|n| is_runtime(n)).collect();
    let made = javac(&runtime, None, &files);
    assert!(made.status.success(), "{}", shown(&made));
    let not_yet = NotYet::of(&["directive_cases.txt"]);
    let options = native::options();
    if let Err(why) = options {
        eprintln!("Skipped: compiled programs: {why}.");
    }

    let cases = selection::selected(cases, |c| c.title.split(' ').next().unwrap());
    let wrong: Vec<String> = parallel::each(&cases, || (), |_, case| {
        let mut wrong = Vec::new();
        // A refusal which is what the case has is `yes`.
        let holds = |way: &str, o: &Output, folder: &Path| differs(case, case.told.as_ref(), o, folder).is_none().then(|| format!("{way}, which is no in the case, holds"));
        let here = work.join(case.title.split(' ').next().unwrap());
        let [run, compiled, java] = ["r", "c", "j"].map(|f| here.join(f));
        [&run, &compiled, &java].iter().for_each(|f| fs::create_dir_all(f).unwrap());
        if case.run == "no" {
            let ran = cobaltite("run", case, &run).output().unwrap();
            wrong.extend(not_yet.differs(case.title.split(' ').next().unwrap(), "run", &ran).or_else(|| holds("run", &ran, &run)));
        }
        if case.run == "yes" {
            let mut c = cobaltite("run", case, &run);
            if !case.arguments.is_empty() {
                c.arg("--").args(&case.arguments);
            }
            wrong.extend(differs(case, case.told.as_ref(), &c.output().unwrap(), &run).map(|d| format!("run: {d}")));
        }
        if let (Ok(options), true) = (options, case.compiled != "wrong") {
            let made = cobaltite("compile", case, &compiled).args(options).args(["-o", "program"]).output().unwrap();
            if case.compiled == "no" {
                wrong.extend(not_yet.differs(case.title.split(' ').next().unwrap(), "compiled", &made).or_else(|| holds("compiled", &made, &compiled)));
            } else {
                // What run refuses before anything is executed, compile refuses too.
                let ran = match made.status.success() {
                    true => Command::new(compiled.join("program")).args(&case.arguments).current_dir(&compiled).stdin(Stdio::null()).output().unwrap(),
                    false => made,
                };
                wrong.extend(differs(case, case.told.as_ref(), &ran, &compiled).map(|d| format!("compiled: {d}")));
            }
        }
        if case.java != "wrong" {
            let made = cobaltite("java", case, &java).args(["-o", "."]).output().unwrap();
            if case.java == "no" {
                wrong.extend(not_yet.differs(case.title.split(' ').next().unwrap(), "java", &made).or_else(|| holds("java", &made, &java)));
            } else if !made.status.success() {
                // What run refuses before anything is executed, java refuses too.
                wrong.extend(differs(case, case.told.as_ref(), &made, &java).map(|d| format!("java: {d}")));
            } else {
                let files: Vec<String> = java_files(&java).into_iter().filter(|n| !runtime.join(n).with_extension("class").exists()).collect();
                let made = javac(&java, Some(&runtime), &files);
                let ran = if made.status.success() {
                    let classes = std::env::join_paths([java.as_path(), runtime.as_path()]).unwrap();
                    let mut c = Command::new("java");
                    c.args(["-XX:TieredStopAtLevel=1", "-XX:+UseSerialGC", "-XX:-UsePerfData", "-cp"]).arg(classes).arg("M").args(&case.arguments);
                    c.current_dir(&java).stdin(Stdio::null()).output().unwrap()
                } else {
                    made
                };
                if case.java == "stops" {
                    // Not one which does not compile or does not start.
                    if !java.join("M.class").exists() {
                        wrong.push(format!("java does not stop: {}", shown(&ran)));
                    }
                    wrong.extend(not_yet.stops_otherwise(case.title.split(' ').next().unwrap(), "java", &ran));
                    wrong.extend(other_files(case, &java).iter().map(|f| format!("java, which stops: {f}")));
                } else {
                    wrong.extend(differs(case, case.told.as_ref(), &ran, &java).map(|d| format!("java: {d}")));
                }
            }
        }
        (!wrong.is_empty()).then(|| format!("{}\n{}", case.title, wrong.join("\n")))
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(wrong.is_empty(), "{} of {} cases differ:\n{}", wrong.len(), cases.len(), wrong.join("\n\n"));
    fs::remove_dir_all(&work).unwrap();
}

/// A command with a program in a folder of its own: its status, what it writes to the output and the messages.
fn command_at(name: &str, args: &[&str], source: &str, dialect: &str) -> (Option<i32>, String, String) {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let count = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("directive-{name}-{}-{count}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("m.cbl"), source).unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(args).args(["--dialect", dialect, "--format", "FREE", "m.cbl"]).current_dir(&folder).stdin(Stdio::null()).output().unwrap();
    fs::remove_dir_all(&folder).unwrap();
    (o.status.code(), String::from_utf8_lossy(&o.stdout).into_owned(), String::from_utf8_lossy(&o.stderr).into_owned())
}

/// As [`command_at`], with the default dialect `MF`.
fn command_on(name: &str, args: &[&str], source: &str) -> (Option<i32>, String, String) {
    command_at(name, args, source, "MF")
}

/// A directive which cannot be in `$SET` (HRCDRHCDIRCR, HRCDRHCDIRBL, GUID-A042F670, GUID-1DEEB8CC for JVMCLASSPATH before 11.0; PRT003),
/// the forms of LIST and PRINT (HRCDRHCDIR43, HRCDRHCDIR57) and NLS-CURRENCY-LENGTH from 2.3 (GUID-6508FD4C), with what `check` and `lint`
/// tell of each: taken in the source with one warning and status 1 of lint, also from before the program; plain LIST and NOLIST, PRINT and
/// NOPRINT without one; from outside the source without one; NLS-CURRENCY-LENGTH"3" refused behind the first line. Rows MDR-615, MDR-616,
/// MDR-618 and MDR-619.
#[test]
fn check_and_lint_tell_never_directives_and_forms_hrcdrhcdircr_hrcdrhcdir43_guid_1deeb8cc_guid_6508fd4c() {
    let (head, tail) = ("identification division.\nprogram-id. M.\nprocedure division.\ndisplay \"A\"\n", "goback.\n");
    let told = |directive: &str, page: &str| format!("the directive {directive} in the source is taken here, but its page does not let it be in $SET ({page}): leave it out, or give it with --directives");
    let mut never = vec![
        ("nodotnet", "MF", "HRCDRHCDIRCR"),
        ("noilgen", "MF", "HRCDRHCDIRBL"),
        ("nojvmgen", "MF", "GUID-A042F670"),
        ("nojvmclasspath", "MF:VC-2.3", "GUID-1DEEB8CC"),
        ("list\"a.lst\"", "MF", "HRCDRHCDIR43"),
        ("list()", "MF", "HRCDRHCDIR43"),
        ("print\"a.lst\"", "MF", "HRCDRHCDIR57"),
        ("print()", "MF", "HRCDRHCDIR57"),
    ];
    never.sort();
    for (directive, dialect, page) in never {
        for source in [format!("$set {directive}\n{head}{tail}"), format!("{head}$set {directive}\n{tail}")] {
            for (command, status) in [("check", 0), ("lint", 1)] {
                let (code, out, errors) = command_at(command, &[command], &source, dialect);
                let all = format!("{out}{errors}");
                assert_eq!(code, Some(status), "{command} {directive} {dialect}: {all}");
                assert_eq!(all.matches(&told(directive, page)).count(), 1, "{command} {directive} {dialect}: {all}");
            }
        }
        // From outside the source there is no warning (HRCDRHCDIR01).
        let (code, out, errors) = command_at("lint", &["lint", "--directives", directive], &format!("{head}{tail}"), dialect);
        assert_eq!(code, Some(0), "{directive}: {out}{errors}");
        assert!(!format!("{out}{errors}").contains("in the source is taken here"), "{directive}: {out}{errors}");
    }
    for directive in ["list", "nolist", "print", "noprint"] {
        for source in [format!("$set {directive}\n{head}{tail}"), format!("{head}$set {directive}\n{tail}")] {
            let (code, out, errors) = command_at("lint", &["lint"], &source, "MF");
            assert_eq!(code, Some(0), "{directive}: {out}{errors}");
            assert!(!format!("{out}{errors}").contains("does not let it be in $SET"), "{directive}: {out}{errors}");
        }
    }
    let nls = "nls-currency-length\"3\"";
    let late = format!("{head}$set {nls}\n{tail}");
    for command in ["check", "lint"] {
        let (code, out, errors) = command_at(command, &[command], &late, "MF:VC-2.3");
        let all = format!("{out}{errors}");
        assert!(code == Some(0) && all.contains("uncertain: not supported: the option nls-currency-length\"3\", which is not before the first line of COBOL code (GUID-6508FD4C"), "{command} {code:?}: {all}");
    }
    let top = format!("$set {nls}\n{head}{tail}");
    for command in ["check", "lint"] {
        let (code, out, errors) = command_at(command, &[command], &top, "MF:VC-2.3");
        assert_eq!(code, Some(0), "{command}: {out}{errors}");
        assert!(!format!("{out}{errors}").contains("nls-currency-length"), "{command}: {out}{errors}");
    }
}

/// REMAINDER between two DIVIDE (HRCDRHCDIR96): `cobaltite ir` tells the rule of the one which has another than the program, and nothing where all
/// have that of the program (MDR-597).
#[test]
fn the_text_of_the_ir_names_another_remainder_hrcdrhcdir96() {
    let data = "identification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n01 q pic 9.\n01 r pic s99.\nprocedure division.\n";
    let divide = "divide -7 by 2 giving q remainder r\n";
    let lines = |source: String| -> Vec<String> {
        let (status, out, errors) = command_on("ir", &["ir"], &source);
        assert_eq!(status, Some(0), "{errors}");
        out.lines().filter(|l| l.contains("divmod")).map(|l| l.trim().to_string()).collect()
    };
    let plain = "Q#4+1, R#5+2 = -7 divmod 2";
    assert_eq!(lines(format!("{data}{divide}{divide}goback.\n")), [plain, plain]);
    assert_eq!(lines(format!("$set remainder\"2\"\n{data}{divide}{divide}goback.\n")), [plain, plain]);
    let other = |quotient: &str| format!("{plain} remainder of the {quotient} quotient");
    assert_eq!(lines(format!("{data}{divide}$set remainder\"2\"\n{divide}goback.\n")), [plain.to_string(), other("whole")]);
    assert_eq!(lines(format!("$set remainder\"2\"\n{data}{divide}$set remainder\"1\"\n{divide}goback.\n")), [plain.to_string(), other("stored")]);
}

/// SWITCH-TYPE"2" between two uses of a switch (HRCDRHCDIR6V, HHBUCHCOMP08): `check --json --for` tells what run, compile and java refuse (MDR-612).
#[test]
fn check_tells_two_kinds_of_switches_hrcdrhcdir6v() {
    let source = "identification division.\nprogram-id. M.\nenvironment division.\nconfiguration section.\nspecial-names.\nswitch-1 is s1 on status is on1 off status is off1.\nprocedure division.\nset s1 to on\n$set switch-type\"2\"\nif on1 display \"A\" end-if\ngoback.\n";
    let (status, out, errors) = command_on("switch", &["check", "--json", "--for", "run,compile,java"], source);
    let document: serde_json::Value = serde_json::from_str(&out).unwrap_or_else(|e| panic!("{e}: {out} {errors}"));
    let told: Vec<&serde_json::Value> = document["diagnostics"].as_array().unwrap().iter().filter(|d| !d["refused_by"].is_null()).collect();
    assert!(status != Some(0) && told.len() == 1, "{document}");
    assert_eq!(told[0]["refused_by"], serde_json::json!(["run", "compile", "java"]), "{document}");
    let text = told[0].to_string();
    assert!(text.contains("ON1 with SWITCH-TYPE") && text.contains("as S1 in line 8 is used with SWITCH-TYPE") && text.contains("write the $SET before the first statement which uses a switch, or behind the last"), "{text}");
}

/// A directive which its page does not let be in `$SET` (INT, HRCDRHCDIR3R; NOWB, HRCDRHCDIR78), before the program and behind a statement: `check` has a
/// remark and the status 0, `lint` the warning PRT003 and the status 1, once for each directive; and a late one which has to stand first
/// (NOCOMS85, HRCDRHCDIR22) is told by both.
#[test]
fn check_and_lint_tell_what_cannot_be_in_set_hrcdrhcdir3r() {
    let (head, tail) = ("identification division.\nprogram-id. M.\nprocedure division.\ndisplay \"A\"\n", "goback.\n");
    let told = |directive: &str, page: &str| format!("the directive {directive} in the source is taken here, but its page does not let it be in $SET ({page}): leave it out, or give it with --directives");
    let set = "$set int\"x\" nowb\n";
    for source in [format!("{set}{head}{tail}"), format!("{head}{set}{tail}")] {
        for (command, status) in [("check", 0), ("lint", 1)] {
            let (code, out, errors) = command_on(command, &[command], &source);
            let all = format!("{out}{errors}");
            assert_eq!(code, Some(status), "{command}: {all}");
            for text in [told("int\"x\"", "HRCDRHCDIR3R"), told("nowb", "HRCDRHCDIR78")] {
                assert_eq!(all.matches(&text).count(), 1, "{command}: {all}");
            }
        }
    }
    let late = format!("{head}$set nocoms85\n{tail}");
    for command in ["check", "lint"] {
        let (code, out, errors) = command_on(command, &[command], &late);
        // What an option is refused for is `uncertain` there, as for each of them: `check --for run` ends with 1.
        assert!(code == Some(0) && format!("{out}{errors}").contains("uncertain: not supported: the option nocoms85, which is not before the first line of COBOL code (HRCDRHCDIR22"), "{command} {code:?}: {out}{errors}");
    }
}

const GUIDE: [&str; 3] = [
    include_str!("../../../docs/using/directive-results.md"),
    include_str!("../../../docs/zh/using/directive-results.md"),
    include_str!("../../../docs/ja/using/directive-results.md"),
];

/// The examples of docs/using/directive-results.md, the same in the three languages, and what the page tells to do: each shows
/// what is behind it, in run, compiled programs and Java (HRCDRHCDIR5S, GUID-A34A0AD2, GUID-FC6FFD2F, HRCDRHCDIR6S, HRLHLHPDF61F).
#[test]
fn the_guide_on_results_hrcdrhcdir5s_guid_a34a0ad2_guid_fc6ffd2f_hrcdrhcdir6s() {
    let [english, chinese, japanese] =
        GUIDE.map(|page| page.replace('\r', "").split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1.to_string()).collect::<Vec<_>>());
    assert_eq!(english, chinese);
    assert_eq!(english, japanese);
    let [code, code_out, by_type, by_type_out, entry, entry_out, contained, contained_out, locking, locking_out, dbspace, dbspace_out, dbspace_command] = &english[..] else { panic!("{english:?}") };
    let changed = |text: &str, old: &str, new: &str| {
        assert!(text.contains(old), "{old}: {text}");
        text.replace(old, new)
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("guide-directive-results-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    // The status, the text and a part of the messages in run and in a compiled program; `java`: those of Java, `None`
    // where it refuses the program.
    let does = |name: &str, source: &str, status: i32, out: &str, java: Option<(i32, &str)>| {
        let command = |command: &str, folder: &Path| {
            fs::create_dir_all(folder).unwrap();
            fs::write(folder.join("m.cbl"), source).unwrap();
            let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
            c.args([command, "--dialect", "MF", "m.cbl"]).current_dir(folder).stdin(Stdio::null());
            c
        };
        let fits = |way: &str, o: &Output, status: i32, out: &str| {
            let shows = String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n");
            assert!(o.status.code() == Some(status) && shows.trim_end() == out.trim_end(), "{name}, {way}: {}\n{source}", shown(o));
        };
        let here = work.join(name);
        fits("run", &command("run", &here.join("r")).output().unwrap(), status, out);
        if let Ok(options) = native::options() {
            let folder = here.join("c");
            let made = command("compile", &folder).args(options).args(["-o", "program"]).output().unwrap();
            assert!(made.status.success(), "{name}: {}", shown(&made));
            fits("compiled", &Command::new(folder.join("program")).current_dir(&folder).stdin(Stdio::null()).output().unwrap(), status, out);
        }
        let folder = here.join("j");
        let made = command("java", &folder).args(["-o", "."]).output().unwrap();
        assert_eq!(made.status.success(), java.is_some(), "{name}: {}", shown(&made));
        if let Some((status, out)) = java {
            let made = javac(&folder, None, &java_files(&folder));
            assert!(made.status.success(), "{name}: {}", shown(&made));
            fits("java", &Command::new("java").args(["-XX:-UsePerfData", "-cp", ".", "Main"]).current_dir(&folder).stdin(Stdio::null()).output().unwrap(), status, out);
        }
    };
    let same = |name: &str, source: &str, out: &str| does(name, source, 0, out, Some((0, out)));
    same("code", code, code_out);
    same("code-comp", &changed(code, "COMP-5", "COMP"), "+000000001");
    does("code-comp5", &format!("      $SET RTNCODE-TYPE\"COMP5\"\n{code}"), 0, "+0000000001", None);
    same("by-type", by_type, by_type_out);
    same("entry", entry, entry_out);
    // RETURN-CODE of a contained program is its own (HRLHLHCLANU020), and what the page tells to do.
    same("contained", contained, contained_out);
    let none = "NO ERROR BEFORE";
    let ends = |name: &str, source: &str, status: i32, out: &str| does(name, source, status, out, Some((status, out)));
    ends("contained-giving", &changed(contained, "CALL \"CHECKS\"\n", "CALL \"CHECKS\" GIVING RESULT\n"), 8, none);
    ends("contained-stop", &changed(contained, "GOBACK.", "STOP RUN GIVING 8."), 8, none);
    ends("contained-move", &changed(contained, "GOBACK.", "MOVE 8 TO RETURN-CODE\n           GOBACK."), 8, none);
    let read = changed(&changed(contained, "CALL \"CHECKS\"\n", "MOVE RETURN-CODE TO RESULT\n           CALL \"CHECKS\"\n"), "IF RETURN-CODE = 8", "IF RESULT = 8");
    ends("contained-global", &changed(&read, "01 RESULT PIC", "01 RESULT GLOBAL PIC"), 0, "AN ERROR BEFORE");
    let linkage = "PROGRAM-ID. CHECKS.\n       DATA DIVISION.\n       LINKAGE SECTION.\n       01 RESULT PIC S9(9) COMP-5.\n       PROCEDURE DIVISION USING RESULT.";
    let using = changed(&changed(&read, "PROGRAM-ID. CHECKS.\n       PROCEDURE DIVISION.", linkage), "CALL \"CHECKS\"\n", "CALL \"CHECKS\" USING RESULT\n");
    ends("contained-using", &using, 0, "AN ERROR BEFORE");
    // LOCKING IS EXCLUSIVE with MS (HRLHLHPDF61F), and what the page tells to do.
    same("locking", locking, locking_out);
    const CLAUSE: &str = "               LOCKING IS EXCLUSIVE\n";
    let both = "FIRST 00\nSECOND 00";
    let without = changed(locking, CLAUSE, "");
    same("locking-none", &without, both);
    same("locking-automatic", &changed(locking, CLAUSE, "               LOCKING IS AUTOMATIC\n"), both);
    same("locking-open", &changed(locking, "OPEN INPUT", "OPEN LOCKING IS AUTOMATIC INPUT"), both);
    same("locking-no", &changed(&without, "OPEN INPUT RATES-A", "OPEN NO LOCKING INPUT RATES-A"), locking_out);
    same("locking-closed", &changed(locking, "OPEN INPUT RATES-B", "CLOSE RATES-A\n           OPEN INPUT RATES-B"), both);
    same("locking-lines", &locking.replace("ORGANIZATION RELATIVE", "ORGANIZATION LINE SEQUENTIAL"), both);
    // An EXTERNAL file: the messages which the page quotes, and the phrase in all programs which have the file.
    let quoted: Vec<Vec<String>> = GUIDE.iter().map(|page| page.split('`').filter(|q| q.starts_with("whether it is shared") || q.starts_with("not supported in Java: the EXTERNAL")).map(str::to_string).collect()).collect();
    assert!(quoted.iter().all(|q| q.len() == 2 && *q == quoted[0]), "{quoted:?}");
    let program = |name: &str, clause: &str, procedure: &str| {
        format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. {name}.\n       ENVIRONMENT DIVISION.\n       INPUT-OUTPUT SECTION.\n       FILE-CONTROL.\n           SELECT RATES ASSIGN TO \"rates.dat\"\n               ORGANIZATION RELATIVE{clause}.\n       DATA DIVISION.\n       FILE SECTION.\n       FD RATES IS EXTERNAL.\n       01 RATE PIC X(5).\n       PROCEDURE DIVISION.\n           {procedure}\n       END PROGRAM {name}.\n")
    };
    let pair = |first: &str, second: &str| format!("      $SET MS\"2\"\n{}{}", program("MAIN", first, "OPEN OUTPUT RATES CLOSE RATES\n           CALL \"READER\"\n           STOP RUN."), program("READER", second, "OPEN INPUT RATES DISPLAY \"READ\" CLOSE RATES\n           GOBACK."));
    let clause = "\n               LOCKING IS EXCLUSIVE";
    same("locking-external", &pair(clause, clause), "READ");
    same("locking-external-none", &pair("", ""), "READ");
    let differs = pair("", clause);
    does("locking-external-differs", &differs, 3, "", None);
    for (way, words) in ["run", "java"].into_iter().zip(&quoted[0]) {
        let folder = work.join(format!("locking-message-{way}"));
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("m.cbl"), &differs).unwrap();
        let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args([way, "--dialect", "MF", "m.cbl"]).args(if way == "java" { &["-o", "."][..] } else { &[] }).current_dir(&folder).stdin(Stdio::null()).output().unwrap();
        assert!(!o.status.success() && String::from_utf8_lossy(&o.stderr).contains(words.as_str()), "{way}, {words}: {}", shown(&o));
    }
    // DBSPACE with products of level 8 and 9 (DBSPACE of the help of Microsoft COBOL 5.0, changes.1), with the command of the page, and what it tells to do.
    let words: Vec<&str> = dbspace_command.trim().strip_prefix("$ cobaltite run ").unwrap().split(' ').collect();
    assert_eq!(words[1], "MF:LEVEL-8");
    let ran = |name: &str, level: &str, more: &[&str], source: &str| {
        let folder = work.join(name);
        fs::create_dir_all(&folder).unwrap();
        let encoding = words[words.iter().position(|w| *w == "--encoding").unwrap() + 1];
        let encoding = if more.contains(&"UTF-8") { None } else { Some(encoding) };
        fs::write(folder.join("main.cbl"), cobaltite_core::util::encode_with(source, encoding).unwrap()).unwrap();
        let args = words.iter().map(|w| if *w == "MF:LEVEL-8" { level } else { w }).filter(|w| encoding.is_some() || !["--encoding", "Shift_JIS"].contains(w));
        let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg("run").args(more.iter().filter(|m| **m != "UTF-8")).args(args).current_dir(&folder).stdin(Stdio::null()).output().unwrap();
        (o.status.success(), String::from_utf8_lossy(&o.stdout).trim_end().to_string(), String::from_utf8_lossy(&o.stderr).into_owned())
    };
    let shows = |name: &str, level: &str, more: &[&str], source: &str, out: &str| {
        let (is_well, shown, errors) = ran(name, level, more, source);
        assert!(is_well && shown == out.trim_end(), "{name}: {shown} {errors}");
    };
    let (single, double) = (dbspace_out.as_str(), "DOUBLE-BYTE SPACES");
    let set = |more: &str| changed(dbspace, "$SET DBCS\"3\"", &format!("$SET DBCS\"3\" {more}"));
    shows("dbspace", "MF:LEVEL-8", &[], dbspace, single);
    shows("dbspace-9", "MF:LEVEL-9", &[], dbspace, double);
    shows("dbspace-set", "MF:LEVEL-8", &[], &set("DBSPACE"), double);
    shows("dbspace-directives", "MF:LEVEL-8", &["--directives", "DBSPACE"], dbspace, double);
    shows("dbspace-9-mf", "MF:LEVEL-9", &[], &changed(dbspace, "$SET DBCS", "$SET NODBSPACE MF\"9\" DBCS"), single);
    shows("dbspace-9-mf-7", "MF:LEVEL-9", &[], &changed(dbspace, "$SET DBCS", "$SET MF\"7\" DBCS"), double);
    shows("dbspace-9-mf-7-no", "MF:LEVEL-9", &[], &changed(dbspace, "$SET DBCS", "$SET MF\"7\" NODBSPACE DBCS"), single);
    // VSC2 and COBOL370 behind NODBSPACE, with a current product (HRCDRHCDIR76, HRCDRHCDIR8L), and the remedy.
    for set in ["VSC2", "VSC2\"4\"", "COBOL370\"1\"", "COBOL370\"2\"", "ENTCOBOL", "OS390", "MVS"] {
        let name = set.replace('"', "-");
        shows(&format!("dbspace-{name}"), "MF:VC-11.0", &[], &changed(dbspace, "$SET DBCS\"3\"", &format!("$SET NODBSPACE {set} DBCS\"3\"")), double);
        shows(&format!("dbspace-{name}-no"), "MF:VC-11.0", &[], &changed(dbspace, "$SET DBCS\"3\"", &format!("$SET {set} NODBSPACE DBCS\"3\"")), single);
    }
    // What they do to DBCS (HRCDRHCDIR2I), the messages which the page quotes, and the remedies: each behind the directive.
    let national = changed(dbspace, "PIC G(2) DISPLAY-1", "PIC N(2)");
    let refused = |name: &str, level: &str, more: &[&str], source: &str, words: &str| {
        let (is_well, shown, errors) = ran(name, level, more, source);
        assert!(!is_well && shown.is_empty() && errors.contains(words), "{name}: {shown} {errors}");
        assert!(GUIDE.iter().all(|page| page.contains(&format!("`{words}`"))), "{words}");
    };
    for set in ["VSC2", "VSC2\"4\""] {
        let with = |order: String| changed(&national, "$SET DBCS\"3\"", &order);
        refused(&format!("dbcs-{}", set.replace('"', "-")), "MF:VC-11.0", &[], &with(format!("$SET DBCS\"3\" {set}")), "as PIC N and N literals of DBCS come with DBCS\"3\"");
        shows(&format!("dbcs-{}-behind", set.replace('"', "-")), "MF:VC-11.0", &[], &with(format!("$SET {set} DBCS\"3\"")), double);
    }
    // The same where DBCS"3" is the default of the platform: Windows (HRCDRHCDIR2I), and UNIX with UDI007.
    let no_dbcs = changed(&national, "      $SET DBCS\"3\"\n", "");
    for (platform, point) in [("windows", None), ("unix", Some("UDI007=unguaranteed"))] {
        let rules = work.join(format!("{platform}.toml"));
        fs::write(&rules, format!("format = 1\nname = '{platform}-mf'\nextends = ['MF']\nplatform = '{platform}'\n")).unwrap();
        let mut more = vec!["--rules", rules.to_str().unwrap()];
        more.extend(point.iter().flat_map(|p| ["--unspecified", p]));
        let with = |sets: &str| format!("      $SET {sets}\n{no_dbcs}");
        shows(&format!("dbcs-{platform}"), "MF:VC-11.0", &more, &no_dbcs, double);
        for set in ["VSC2", "VSC2\"4\""] {
            let name = format!("dbcs-{platform}-{}", set.replace('"', "-"));
            refused(&name, "MF:VC-11.0", &more, &with(set), "as PIC N and N literals of DBCS come with DBCS\"3\"");
            shows(&format!("{name}-behind"), "MF:VC-11.0", &more, &with(&format!("{set} DBCS\"3\"")), double);
        }
    }
    // What the product does not have, and what to write in its place.
    for (level, form, words, instead) in [
        ("MF:OC-4.1", "ENTCOBOL", "which came with level 12", "NOBELL"),
        ("MF:OC-4.1", "OS390", "which came with level 12", "NOBELL"),
        ("MF:OC-4.1", "MVS", "which came with level 12", "NOBELL"),
        ("MF:LEVEL-9", "COBOL370\"2\"", "which came with level 10", "COBOL370"),
        ("MF:LEVEL-7", "VSC2\"4\"", "which came with level 8", "VSC2\"3\""),
        ("MF:LEVEL-7", "SAA\"2\"", "which came with level 8", "SAA"),
    ] {
        let name = format!("missing-{}-{}", level.replace(':', "-"), form.replace('"', "-"));
        refused(&name, level, &[], &set(form), words);
        shows(&format!("{name}-instead"), level, &[], &set(instead), double);
    }
    for level in ["MF:LEVEL-7", "MF:LEVEL-8"] {
        let name = level.replace(':', "-");
        refused(&format!("dbcs-1-{name}"), level, &[], &set("VSC2\"2\""), "as DBCS\"1\" is that of older versions of the compiler");
        shows(&format!("dbcs-1-{name}-behind"), level, &[], &changed(dbspace, "$SET DBCS\"3\"", "$SET VSC2\"2\" DBCS\"3\""), double);
        for form in ["CONVSPACE", "NOCONVSPACE"] {
            refused(&format!("{form}-{name}"), level, &[], &set(form), "which came with level 9");
        }
    }
    // The source stays as it is up to level 8, also with NODBSPACE.
    for set in ["NOBELL", "NODBSPACE", "DBSPACE"] {
        let literal = format!("      $SET {set}\n       PROGRAM-ID. MAIN.\n       PROCEDURE DIVISION.\n           DISPLAY \"A\u{3000}B\"\n           STOP RUN.\n");
        for level in ["MF:LEVEL-7", "MF:LEVEL-8"] {
            shows(&format!("dbspace-literal-{set}-{}", level.replace(':', "-")), level, &["UTF-8"], &literal, "A\u{3000}B");
        }
    }
}
