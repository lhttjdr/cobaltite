//! The programs of `library_cases.txt`: CALLs of routines of the run-time libraries which Cobaltite does not have, rows of
//! `design/cases/library-routines.tsv`. `library_routines.rs` runs them with `run` and compiled, `library_routines_java.rs`
//! in Java. Those of `library_text_cases.txt` are the same for routines which Cobaltite executes, rows of
//! `design/cases/mf-library-text-logic.tsv`; `library_byte_cases.txt` has those of `mf-library-byte-streams.tsv` and
//! `library_file_cases.txt` those of `mf-library-files.tsv`, `library_memory_cases.txt` those of `mf-library-memory.tsv`.
//! `dli_cases.txt`, with the rows of `dli.tsv`, has the same form and its own test, `dli_cases.rs`.
//!
//! Before the first case a file can have parts, `@@ <name>` and their lines: a line `@<name>` of a case stands for them.
//!
//! A case starts with `=== <id> <what it is> (<page>)`; `lib-001` is the row LIB-001. The line after it has the status
//! (`stops`: any but that of a program which ended well), the dialect, the encoding of the source if it is not UTF-8, and
//! `yes`, `no` or `refused` for Java (`no`: it needs an answer of `[[calls]]`, which Java does not take; `refused`: it is not
//! translated, for the reason of `--- java`; `stops`: only in Java it stops, for that reason, after it displayed `--- java out`).
//! `accept UCA042` runs it with `--unspecified UCA042=unguaranteed`, `accept UFI039,UFI040` with both. `compiled no`: it is refused before the run, by `compile` or by the compiled program before it
//! displays anything, for the reason of `--- told`. `rules A,B` gives these files of rules. `format`, `sql`, `preprocess yes` and `precompiler` are options of the command. Then come the source, `--- input` (the description of the input), `--- out` (what the program displays),
//! `--- warned` (the warnings before the first statement, one a line, or `nothing`), `--- told` (why the run stops) and
//! `--- java` (the same in Java). Where Windows does something else than UNIX by the page: `--- windows status` with the status, `--- windows out` and
//! `--- windows told`; `--- left` has the files which are there after each run, `<name>=<contents>` or `<name> missing`; and `--- windows has` with lines `<text> => <text>` for what its program and its description have there instead.
#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

pub mod translated;

/// What every warning of these has, and nothing else.
pub const WARNING: &str = "The run ends there if it is reached";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Java {
    Runs,
    NeedsAnswers,
    Refused,
    Stops,
}

#[derive(Clone)]
pub struct Case {
    pub title: String,
    /// Of its folder: several cases can have the ID of one row, and they run at the same time.
    place: String,
    pub ends_well: bool,
    pub dialect: String,
    pub encoding: Option<String>,
    /// FREE without a word.
    pub format: String,
    pub sql: Option<String>,
    /// The files of `--rules`.
    pub rules: Option<String>,
    pub preprocess: bool,
    /// An option of Pro*COBOL.
    pub precompiler: Option<String>,
    /// The point which is accepted.
    pub accept: Option<String>,
    pub compiled: bool,
    pub java: Java,
    pub source: String,
    pub input: Option<String>,
    pub out: String,
    pub warned: Option<String>,
    pub told: Option<String>,
    pub told_by_java: Option<String>,
    /// What it displays in Java before it stops there.
    pub out_of_java: Option<String>,
    /// The files after a run.
    pub left: Option<String>,
}

/// The files of the routines of the library.
pub const LIBRARY: &[&str] = &["library_cases.txt", "library_text_cases.txt", "library_byte_cases.txt", "library_file_cases.txt", "library_memory_cases.txt"];

/// The text of a file with cases, with its parts in their places.
fn read(file: &str) -> String {
    let text = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join(file)).unwrap().replace("\r\n", "\n");
    let Some((parts, _)) = text.split_once("=== ").filter(|(parts, _)| parts.starts_with("@@ ")) else { return text };
    let of: Vec<(String, &str)> = parts.split("@@ ").skip(1).map(|p| p.split_once('\n').unwrap()).map(|(name, lines)| (format!("@{name}"), lines.trim_end_matches('\n'))).collect();
    let cases = text[parts.len()..].lines().map(|line| of.iter().find(|(name, _)| name == line).map_or(line, |(_, lines)| lines));
    cases.flat_map(|line| [line, "\n"]).collect()
}

/// The cases of these files.
pub fn cases(files: &[&str]) -> Vec<Case> {
    let text: String = files.iter().map(|file| read(file)).collect();
    let of = |(number, case): (usize, &str)| {
        let mut parts = case.split("\n--- ");
        let title = parts.next().unwrap().to_string();
        let (facts, source) = parts.next().unwrap().split_once('\n').unwrap();
        let facts: Vec<&str> = facts.split(' ').collect();
        let fact = |name: &str| facts.iter().position(|f| *f == name).map(|i| facts[i + 1].to_string());
        let sections: Vec<(&str, &str)> = parts.map(|p| p.split_once('\n').unwrap_or((p, ""))).collect();
        let of_any = |name: &str| sections.iter().find(|(n, _)| *n == name).map(|(_, t)| t.trim_end_matches('\n').to_string());
        let of_windows = |name: &str| of_any(&format!("windows {name}")).filter(|_| cfg!(windows));
        // One which ends well on Windows is not told why it stops elsewhere.
        let section = |name: &str| match of_windows(name) {
            None if name == "told" && of_windows("status").is_some_and(|s| s == "0") => None,
            found => found.or_else(|| of_any(name)),
        };
        let own = |text: String| of_windows("has").iter().flat_map(|t| t.lines()).fold(text, |text, line| {
            let (from, to) = line.split_once(" => ").unwrap();
            assert!(text.contains(from) || section("input").is_some_and(|i| i.contains(from)), "{title}: {from}");
            text.replace(from, to)
        });
        Case {
            place: format!("{}-{number}", title.split(' ').next().unwrap()),
            ends_well: of_windows("status").or_else(|| fact("status")).unwrap() == "0",
            dialect: fact("dialect").unwrap(),
            encoding: fact("encoding"),
            format: fact("format").unwrap_or_else(|| "FREE".into()),
            sql: fact("sql"),
            rules: fact("rules"),
            preprocess: fact("preprocess").is_some(),
            precompiler: fact("precompiler"),
            accept: fact("accept"),
            compiled: fact("compiled").unwrap() == "yes",
            java: match fact("java").unwrap().as_str() {
                "yes" => Java::Runs,
                "no" => Java::NeedsAnswers,
                "refused" => Java::Refused,
                "stops" => Java::Stops,
                other => panic!("{title}: java {other}"),
            },
            source: own(format!("{source}\n")),
            input: section("input").map(own),
            out: section("out").unwrap(),
            warned: section("warned").filter(|w| w != "nothing"),
            told: section("told"),
            told_by_java: section("java").or_else(|| section("told")),
            out_of_java: section("java out"),
            left: section("left"),
            title,
        }
    };
    text.split("=== ").enumerate().skip(1).map(of).collect()
}

pub fn shown(o: &Output) -> String {
    format!("{:?}\n{}{}", o.status.code(), String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

/// `cobaltite <command>` on the program of a case, which is `m.cbl` in `folder`.
pub fn cobaltite(command: &str, case: &Case, folder: &Path) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
    c.arg(command).args(["--format", &case.format, "--dialect", &case.dialect]);
    if let Some(sql) = &case.sql {
        c.args(["--sql", sql]);
    }
    for rules in case.rules.iter().flat_map(|all| all.split(',')) {
        c.args(["--rules", rules]);
    }
    if case.preprocess {
        c.arg("--preprocess");
    }
    if let Some(option) = &case.precompiler {
        c.args(["--precompiler-option", option]);
    }
    if let Some(encoding) = &case.encoding {
        c.args(["--encoding", encoding]);
    }
    for point in case.accept.iter().flat_map(|points| points.split(',')) {
        c.args(["--unspecified", &format!("{point}=unguaranteed")]);
    }
    if folder.join(PLATFORM).exists() {
        c.args(["--rules", PLATFORM]);
    }
    c.arg("m.cbl").current_dir(folder).stdin(Stdio::null()).env_remove("COBALTITE_INPUT");
    c
}

/// The rules of a case with a LINE SEQUENTIAL file, whose lines end as those of the platform (BKFHFHORGSS005).
const PLATFORM: &str = "platform.toml";

/// A folder for a case, with its program and its description of the input.
pub fn folder(work: &Path, case: &Case) -> PathBuf {
    let here = work.join(&case.place);
    fs::create_dir_all(&here).unwrap();
    fs::write(here.join("m.cbl"), &case.source).unwrap();
    if let Some(input) = &case.input {
        fs::write(here.join("in.toml"), input).unwrap();
    }
    if case.source.contains("line sequential") {
        let platform = if cfg!(windows) { "windows" } else { "unix" };
        fs::write(here.join(PLATFORM), format!("format = 1\nname = 'platform'\nextends = ['{}']\nplatform = '{platform}'\n", case.dialect)).unwrap();
    }
    here
}

/// What is wrong with a run of the program: how it ended, what it displayed, and why it stopped.
pub fn differs(case: &Case, told: Option<&String>, o: &Output) -> bool {
    let errors = String::from_utf8_lossy(&o.stderr);
    let out = String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n");
    o.status.success() != case.ends_well || out.trim_end_matches('\n') != case.out || told.is_some_and(|t| !errors.contains(t.as_str()))
}

/// What is wrong with the files which a run left in `folder`.
pub fn wrongly_left(case: &Case, folder: &Path) -> Option<String> {
    let wrong = |line: &str| match line.split_once('=') {
        Some((name, contents)) => {
            let found = fs::read(folder.join(name)).map(|b| String::from_utf8_lossy(&b).into_owned());
            (found.as_deref().ok() != Some(contents)).then(|| format!("{line}, and there is {found:?}"))
        }
        None => folder.join(line.strip_suffix(" missing").expect("a file and its contents, or missing")).exists().then(|| format!("{line}, and it is there")),
    };
    let all: Vec<String> = case.left.iter().flat_map(|l| l.lines()).filter_map(wrong).collect();
    (!all.is_empty()).then(|| format!("left: {}", all.join("; ")))
}

/// Whether the messages of a command have the warnings of the case, each once, and no other.
pub fn warns(warned: Option<&String>, o: &Output) -> bool {
    let errors = String::from_utf8_lossy(&o.stderr);
    let all: Vec<&str> = errors.lines().filter(|l| l.contains(WARNING)).collect();
    let expected: Vec<&str> = warned.map_or(Vec::new(), |w| w.lines().collect());
    all.len() == expected.len() && expected.iter().all(|e| all.iter().filter(|l| l.contains(e)).count() == 1)
}

/// What is wrong with a case in `run` and compiled, with these options of `compile` if programs can be compiled here.
pub fn run_and_compiled(work: &Path, case: &Case, options: Result<&[String], &str>) -> Option<String> {
    let here = folder(work, case);
    let mut wrong = Vec::new();
    let mut run = cobaltite("run", case, &here);
    if case.input.is_some() {
        run.args(["--input", "in.toml"]);
    }
    let ran = run.output().unwrap();
    if differs(case, case.told.as_ref(), &ran) || !warns(case.warned.as_ref(), &ran) {
        wrong.push(format!("run: {}", shown(&ran)));
    }
    wrong.extend(wrongly_left(case, &here).map(|w| format!("run: {w}")));
    if let Ok(options) = options {
        let made = cobaltite("compile", case, &here).args(options).args(["-o", "program"]).output().unwrap();
        // The description of the input is not known when the program is compiled: the warning is there also for a CALL
        // which it answers.
        if !case.compiled {
            let why = case.told.as_ref().expect("it is told why it is refused");
            // An answer of `[[calls]]` is known only to the program: that ends before anything runs.
            let refused = if made.status.success() {
                Command::new(here.join("program")).current_dir(&here).stdin(Stdio::null()).env_remove("COBALTITE_INPUT").output().unwrap()
            } else {
                made
            };
            if refused.status.success() || !refused.stdout.is_empty() || !shown(&refused).contains(why.as_str()) {
                wrong.push(format!("compile: {}", shown(&refused)));
            }
            return (!wrong.is_empty()).then(|| format!("{}\n{}", case.title, wrong.join("\n")));
        }
        if !made.status.success() || (case.input.is_none() && !warns(case.warned.as_ref(), &made)) {
            wrong.push(format!("compile: {}", shown(&made)));
        }
        if made.status.success() {
            let mut program = Command::new(here.join("program"));
            program.current_dir(&here).stdin(Stdio::null()).env_remove("COBALTITE_INPUT");
            if case.input.is_some() {
                program.env("COBALTITE_INPUT", here.join("in.toml"));
            }
            let ran = program.output().unwrap();
            if differs(case, case.told.as_ref(), &ran) {
                wrong.push(format!("compiled: {}", shown(&ran)));
            }
            wrong.extend(wrongly_left(case, &here).map(|w| format!("compiled: {w}")));
        }
    }
    (!wrong.is_empty()).then(|| format!("{}\n{}", case.title, wrong.join("\n")))
}

/// The folder of a test, empty.
pub fn work(name: &str) -> PathBuf {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    work
}

/// A test suite (GUID-E6B7EBE0) of two test cases: the second one reaches a CALL of PC_PRINT_FILE (HRCLRHCALL5R).
pub fn suite() -> String {
    let lines = "$set case\nprogram-id. TestCases.\ndata division.\nworking-storage section.\ncopy \"mfunit.cpy\".\nprocedure division.\ngoback.\n\
                 entry MFU-TC-PREFIX & \"One\".\ndisplay \"one\"\ngoback returning MFU-PASS-RETURN-CODE.\n\
                 entry MFU-TC-PREFIX & \"Two\".\ncall \"PC_PRINT_FILE\" on exception display \"E\" end-call\ngoback returning MFU-PASS-RETURN-CODE.\n\
                 end program TestCases.\n";
    lines.lines().map(|l| if l.starts_with('$') { format!("      {l}\n") } else { format!("       {l}\n") }).collect()
}

/// What `cobaltite test` has to show of it, in each way of running it.
pub fn check_suite(out: &Output) {
    let displayed = String::from_utf8_lossy(&out.stdout);
    let all = shown(out);
    assert!(displayed.contains("MFUT_One: passed") && !displayed.contains("MFUT_Two: passed") && out.status.code() == Some(42), "{all}");
    assert!(!displayed.lines().any(|l| l == "E"), "{all}");
    assert!(warns(Some(&"CALL \"PC_PRINT_FILE\": a routine of the Micro Focus library (HRCLRHCALL5R,".to_string()), out), "{all}");
    assert!(all.contains("so ON EXCEPTION is not taken"), "{all}");
}
